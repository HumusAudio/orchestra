// SPDX-License-Identifier: GPL-3.0-or-later

//! Slurs (step F2.19b2) against the rules chosen by the owner: two items each (the curve, then
//! its peak); `Auto` on the noteheads' side when every stem points one way, above when they are
//! mixed (Gould); an end on its stem's side at the stem's tip; high enough to clear what lies
//! under it; split in two halves where a row ends.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, EventId, Interval, Key,
    Metronome, Mode, NoteValue, Pitch, Placement, SlurPlacement, StaffId, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PlacedBar, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::slur::{MAX_HEIGHT, SLUR_PADDING, slur_height};

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A treble-staff document of two bars of 4/4 being built.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The voice.
    voice: VoiceId,
    /// The staff.
    staff: StaffId,
    /// The bars.
    bars: Vec<BarId>,
}

impl Doc {
    /// Two empty bars.
    fn new() -> Self {
        let meter = Meter::new(&[4], 4).expect("4/4");
        let map = MeterMap::new(MeterChange::new(meter)).expect("map");
        let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
        let mut builder = DocumentBuilder::new(
            map,
            TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
            Key::traditional(0, Mode::Major).expect("key"),
        )
        .expect("builder");
        let bars = (0..2).map(|_| builder.add_bar().expect("bar")).collect();
        let track = builder
            .add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .expect("track");
        let instrument = builder.document().track(track).expect("track").instrument();
        let voice = instrument.voices().first().expect("voice").id();
        let staff = instrument.staves().first().expect("staff").id();
        Self {
            builder,
            voice,
            staff,
            bars,
        }
    }

    /// Four quarters in bar `bar` with these pitches; returns their events.
    fn quarters(&mut self, bar: usize, pitches: [Pitch; 4]) -> Vec<EventId> {
        pitches
            .into_iter()
            .enumerate()
            .map(|(k, p)| {
                let at = Placement::new(
                    self.voice,
                    self.bars[bar],
                    d(i64::try_from(k).expect("small"), 4),
                );
                self.builder
                    .add_chord(at, NoteValue::plain(BaseValue::Quarter), &[p])
                    .expect("note")
                    .event
            })
            .collect()
    }

    /// Builds the document and places the given rows (lists of bar indices).
    fn rows(self, rows: &[&[usize]]) -> Vec<PlacedRow> {
        let staff = self.staff;
        let doc: Document = self.builder.build().expect("valid document");
        let options = Options::default();
        let mut cells: Vec<Cell> = Vec::new();
        for b in 0..doc.bars().len() {
            let index = BarIndex::new(u32::try_from(b).expect("small"));
            let context =
                cell::context(&doc, staff, index, cells.last(), options).expect("context");
            cells.push(cell::engrave(&doc, staff, index, context, options));
        }
        let columns: Vec<BarColumns> = cells
            .iter()
            .map(|c| BarColumns::build(&[c], d(1, 1), SpacingRule::default()))
            .collect();
        rows.iter()
            .map(|bars| {
                let inputs: Vec<BarInput<'_>> = bars
                    .iter()
                    .map(|&b| BarInput {
                        bar: BarIndex::new(u32::try_from(b).expect("small")),
                        cells: vec![&cells[b]],
                        columns: &columns[b],
                    })
                    .collect();
                place(
                    &doc,
                    &mut orchestra_notation_layout::text::Words::new(
                        &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
                    ),
                    &[staff],
                    &inputs,
                    1.0,
                    PrefixGaps::default(),
                    options,
                )
            })
            .collect()
    }
}

/// A placed slur: (above, start, length, rise, peak).
type Found = (bool, (f32, f32), f32, f32, (f32, f32));

/// The slurs of a placed bar.
fn slurs(bar: &PlacedBar) -> Vec<Found> {
    let items = bar.staff(0);
    items
        .iter()
        .enumerate()
        .filter_map(|(k, i)| match i.shape() {
            Shape::Slur {
                above,
                length,
                rise,
            } => {
                let peak = items.get(k + 1)?;
                assert_eq!(peak.kind(), ItemKind::SlurPeak, "a slur's peak follows it");
                Some((above, (i.x(), i.y()), length, rise, (peak.x(), peak.y())))
            }
            _ => None,
        })
        .collect()
}

/// A slur over four quarters of bar 0 with these pitches; its one placed slur.
fn slur_over(pitches: [Pitch; 4]) -> Found {
    let mut doc = Doc::new();
    let events = doc.quarters(0, pitches);
    doc.builder
        .add_slur(events[0], events[3], SlurPlacement::Auto)
        .expect("slur");
    let rows = doc.rows(&[&[0]]);
    let found = slurs(&rows[0][0]);
    assert_eq!(found.len(), 1);
    found[0]
}

#[test]
fn a_slurs_default_height_grows_with_its_length_up_to_two_staff_spaces() {
    assert!(slur_height(2.0) < slur_height(8.0));
    assert!(slur_height(1000.0) <= 2.0);
    assert!(MAX_HEIGHT >= slur_height(1000.0));
}

#[test]
fn auto_takes_the_noteheads_side_of_stems_pointing_one_way_else_above() {
    let low = [Step::E, Step::F, Step::G, Step::F].map(|s| natural(s, 4));
    let high = [Step::C, Step::D, Step::E, Step::D].map(|s| natural(s, 5));
    let mixed = [
        natural(Step::E, 4),
        natural(Step::G, 4),
        natural(Step::D, 5),
        natural(Step::E, 5),
    ];
    assert!(!slur_over(low).0, "stems up: below");
    assert!(slur_over(high).0, "stems down: above");
    assert!(slur_over(mixed).0, "mixed stems: above");
}

#[test]
fn an_end_on_its_stems_side_starts_at_the_stem_tip() {
    // Mixed stems: the slur is above; its first note (E4) has its stem up, so the slur starts
    // above the stem's tip, far above the notehead (E4's top at y = 3.5).
    let mixed = [
        natural(Step::E, 4),
        natural(Step::G, 4),
        natural(Step::D, 5),
        natural(Step::E, 5),
    ];
    let (_, (_, y), _, _, _) = slur_over(mixed);
    assert!(y < 1.0, "the start is above the stem's tip: {y}");
}

#[test]
fn a_slur_clears_a_high_note_under_it() {
    // C5 A5 A5 C5, stems down: the slur is above, and its centre line passes over the A5s
    // (their tops at y = −1.0) by the padding.
    let (above, (x0, y0), length, rise, peak) = slur_over([
        natural(Step::C, 5),
        natural(Step::A, 5),
        natural(Step::A, 5),
        natural(Step::C, 5),
    ]);
    assert!(above);
    let chord_middle = y0 + rise / 2.0;
    let height = chord_middle - peak.1;
    assert!(height > 0.0);
    // At a quarter and three quarters of the length the curve stands 3/4 of its height above the
    // chord: there it must be above the A5s' tops.
    let quarter_y = y0 + rise / 4.0 - 0.75 * height;
    assert!(quarter_y <= -1.0 - SLUR_PADDING + 0.2, "{quarter_y}");
    assert!((peak.0 - (x0 + length / 2.0)).abs() < 0.01);
}

#[test]
fn a_slur_across_rows_is_drawn_as_two_halves() {
    let mut doc = Doc::new();
    let first = doc.quarters(
        0,
        [Step::C, Step::D, Step::E, Step::F].map(|s| natural(s, 5)),
    );
    let second = doc.quarters(
        1,
        [Step::C, Step::D, Step::E, Step::F].map(|s| natural(s, 5)),
    );
    doc.builder
        .add_slur(first[2], second[1], SlurPlacement::Auto)
        .expect("slur");
    let rows = doc.rows(&[&[0], &[1]]);
    let out = slurs(&rows[0][0]);
    let into = slurs(&rows[1][0]);
    assert_eq!((out.len(), into.len()), (1, 1));
    // The first half runs to the first row's end, the second starts after the second row's
    // prefix.
    let (_, (x, _), length, _, _) = out[0];
    assert!(x + length > rows[0][0].width - 1.0);
    let (_, (x, _), _, _, _) = into[0];
    assert!(x >= rows[1][0].prefix_end);
}

#[test]
fn a_slurs_two_items_move_together() {
    let (_, start, _, _, peak) =
        slur_over([Step::C, Step::D, Step::E, Step::D].map(|s| natural(s, 5)));
    let curve = Item::slur(true, start, (4.0, 0.0), peak, None);
    let moved = curve.map(|i| i.moved(10.0, 5.0));
    assert!((moved[0].x() - start.0 - 10.0).abs() < 0.01);
    assert!((moved[1].y() - peak.1 - 5.0).abs() < 0.01);
}
