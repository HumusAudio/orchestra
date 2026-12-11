// SPDX-License-Identifier: GPL-3.0-or-later

//! A row's items kept one list per staff, each in that staff's own coordinates (step F2.20a2a1,
//! owner's option A, ADR-0056 R49–R50): the same music on two staves gives the same items on
//! each; what the row draws after the bars (ties, slurs, dynamics, ottava lines) lands in the list
//! of the staff it belongs to; every staff has its own barline and staff lines; and a row of many
//! staves, far more than ±128 staff spaces would hold one under the other, keeps every item's y
//! small.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, DynamicLevel, DynamicMark,
    DynamicPlacement, EventId, InstrumentId, Interval, Key, Metronome, Mode, NoteValue, OttavaKind,
    Pitch, Placement, ScorePoint, SlurPlacement, StaffId, Step, TempoMark, Tie, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::smufl::Glyph;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// One one-staff instrument of the test document.
#[derive(Clone, Copy)]
struct Part {
    /// The instrument.
    instrument: InstrumentId,
    /// Its voice.
    voice: VoiceId,
    /// Its staff.
    staff: StaffId,
}

/// A document of two bars of 4/4 with `count` treble-clef flutes, being built.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The bars.
    bars: Vec<BarId>,
    /// The instruments, top to bottom.
    parts: Vec<Part>,
}

impl Doc {
    /// `count` empty flutes over two bars.
    fn new(count: usize) -> Self {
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
        let parts = (0..count)
            .map(|_| {
                let track = builder
                    .add_instrument_track(
                        "Flute",
                        Interval::new(0, Rational::ZERO),
                        &[Clef::TREBLE],
                    )
                    .expect("track");
                let instrument = builder.document().track(track).expect("track").instrument();
                Part {
                    instrument: instrument.id(),
                    voice: instrument.voices().first().expect("voice").id(),
                    staff: instrument.staves().first().expect("staff").id(),
                }
            })
            .collect();
        Self {
            builder,
            bars,
            parts,
        }
    }

    /// Four quarters of `pitch` in every bar of part `part`; returns their events, in order.
    fn fill(&mut self, part: usize, pitch: Pitch) -> Vec<EventId> {
        let voice = self.parts[part].voice;
        let mut events = Vec::new();
        for bar in self.bars.clone() {
            for k in 0..4 {
                let at = Placement::new(voice, bar, d(k, 4));
                events.push(
                    self.builder
                        .add_chord(at, NoteValue::plain(BaseValue::Quarter), &[pitch])
                        .expect("note")
                        .event,
                );
            }
        }
        events
    }

    /// The point `quarters` quarters into bar `bar`.
    fn point(&self, bar: usize, quarters: i64) -> ScorePoint {
        ScorePoint::new(self.bars[bar], d(quarters, 4))
    }

    /// Builds the document and places both bars of every staff as one row.
    fn row(self) -> PlacedRow {
        let staves: Vec<StaffId> = self.parts.iter().map(|p| p.staff).collect();
        let doc: Document = self.builder.build().expect("valid document");
        place_row(&doc, &staves)
    }
}

/// Places every bar of `doc` on `staves` as one row.
fn place_row(doc: &Document, staves: &[StaffId]) -> PlacedRow {
    let options = Options::default();
    // Cells per staff, bar after bar (each bar's context follows the previous cell's).
    let cells: Vec<Vec<Cell>> = staves
        .iter()
        .map(|staff| {
            let mut row: Vec<Cell> = Vec::new();
            for b in 0..doc.bars().len() {
                let index = BarIndex::new(u32::try_from(b).expect("small"));
                let context =
                    cell::context(doc, *staff, index, row.last(), options).expect("context");
                row.push(cell::engrave(doc, *staff, index, context, options));
            }
            row
        })
        .collect();
    let columns: Vec<BarColumns> = (0..doc.bars().len())
        .map(|b| {
            let of_bar: Vec<&Cell> = cells.iter().map(|row| &row[b]).collect();
            BarColumns::build(&of_bar, d(1, 1), SpacingRule::default())
        })
        .collect();
    let inputs: Vec<BarInput<'_>> = (0..doc.bars().len())
        .map(|b| BarInput {
            bar: BarIndex::new(u32::try_from(b).expect("small")),
            cells: cells.iter().map(|row| &row[b]).collect(),
            columns: &columns[b],
        })
        .collect();
    place(
        doc,
        &mut orchestra_notation_layout::text::Words::new(
            &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
        ),
        staves,
        &inputs,
        1.0,
        PrefixGaps::default(),
        options,
    )
}

/// The noteheads of one staff's list: (x, y).
fn heads(items: &[Item]) -> Vec<(f32, f32)> {
    items
        .iter()
        .filter(|i| i.shape() == Shape::Glyph(Glyph::NoteheadBlack))
        .map(|i| (i.x(), i.y()))
        .collect()
}

/// Whether `item`, in bar `bar` of a row, is the line at the row's start that joins every staff
/// (F2.20a2a2, E2): a thin barline at the row's left edge, in its first bar.
fn is_start_line(bar: usize, item: &Item) -> bool {
    bar == 0 && item.kind() == ItemKind::ThinBarline && item.x() < 0.5
}

/// The items of one staff's list that target `target`.
fn targeting(items: &[Item], target: u64) -> usize {
    items
        .iter()
        .filter(|i| i.target().map(std::num::NonZeroU64::get) == Some(target))
        .count()
}

#[test]
fn every_staff_has_its_own_list_in_its_own_coordinates() {
    // The same G4 quarters on two staves: the same noteheads, at the same x and y, in each list.
    let mut doc = Doc::new(2);
    doc.fill(0, natural(Step::G, 4));
    doc.fill(1, natural(Step::G, 4));
    let row = doc.row();
    for bar in &row {
        assert_eq!(bar.staves.len(), 2);
        let (upper, lower) = (heads(bar.staff(0)), heads(bar.staff(1)));
        assert_eq!(upper.len(), 4);
        assert_eq!(upper, lower, "the same music, the same items");
        // G4 on the treble staff: the second line from the bottom, y = 3 from the top line.
        assert!(upper.iter().all(|(_, y)| (y - 3.0).abs() < 1e-3));
    }
}

#[test]
fn every_staff_has_its_own_barline_and_lines() {
    let mut doc = Doc::new(2);
    doc.fill(0, natural(Step::G, 4));
    doc.fill(1, natural(Step::G, 4));
    let row = doc.row();
    for (b, bar) in row.iter().enumerate() {
        for s in 0..2 {
            let items = bar.staff(s);
            // One barline, from the top line to the bottom line of this staff only: two flutes
            // are two instruments (D4). The line at the row's start joins them (E2), apart.
            let barlines: Vec<&Item> = items
                .iter()
                .filter(|i| matches!(i.kind(), ItemKind::ThinBarline | ItemKind::ThickBarline))
                .filter(|i| !is_start_line(b, i))
                .collect();
            assert!(!barlines.is_empty(), "staff {s}");
            for line in barlines {
                let (_, top, _, bottom) = line.bounds();
                assert!(top.abs() < 1e-3 && (bottom - 4.0).abs() < 1e-3, "staff {s}");
            }
            let lines = items
                .iter()
                .filter(|i| i.kind() == ItemKind::StaffLine)
                .count();
            assert_eq!(lines, 5, "staff {s}");
        }
    }
}

#[test]
fn what_the_row_draws_goes_to_its_staff() {
    // On the lower staff only: a tie across the barline, a slur, a dynamic and an 8va line. None
    // of them may appear in the upper staff's list, and each is in the lower staff's coordinates
    // (near its own five lines, not ten or more staff spaces below them).
    let mut doc = Doc::new(2);
    doc.fill(0, natural(Step::G, 4));
    let lower = doc.fill(1, natural(Step::G, 4));
    let part = doc.parts[1];
    let notes: Vec<_> = lower
        .iter()
        .map(|e| {
            let found = doc.builder.document().event(*e).expect("event");
            found
                .event()
                .chord()
                .expect("chord")
                .notes()
                .next()
                .expect("note")
                .id()
        })
        .collect();
    // The last quarter of bar 0 tied to the first of bar 1.
    doc.builder
        .set_tie(notes[3], Tie::To(notes[4]))
        .expect("tie");
    let slur = doc
        .builder
        .add_slur(lower[0], lower[2], SlurPlacement::Auto)
        .expect("slur");
    let (at, staff) = (doc.point(0, 0), part.staff);
    let dynamic = doc
        .builder
        .add_dynamic(
            part.instrument,
            at,
            DynamicPlacement::instrument(staff),
            DynamicMark::Level(DynamicLevel::F),
        )
        .expect("dynamic");
    let (from, to) = (doc.point(0, 1), doc.point(1, 2));
    let ottava = doc
        .builder
        .add_ottava(staff, from, to, OttavaKind::OttavaAlta)
        .expect("ottava");
    let row = doc.row();
    let first = &row[0];
    for (name, target) in [
        ("slur", slur.get()),
        ("dynamic", dynamic.get()),
        ("ottava", ottava.get()),
    ] {
        assert_eq!(
            targeting(first.staff(0), target),
            0,
            "{name} on the upper staff"
        );
        assert!(targeting(first.staff(1), target) > 0, "{name} missing");
        for item in first
            .staff(1)
            .iter()
            .filter(|i| i.target().map(std::num::NonZeroU64::get) == Some(target))
        {
            let (_, top, _, bottom) = item.bounds();
            assert!(top > -8.0 && bottom < 12.0, "{name} far from its staff");
        }
    }
    let ties = |items: &[Item]| {
        items
            .iter()
            .filter(|i| matches!(i.shape(), Shape::Tie { .. }))
            .count()
    };
    assert_eq!(ties(first.staff(0)), 0);
    assert_eq!(ties(first.staff(1)), 1);
}

#[test]
fn a_row_of_many_staves_keeps_every_item_near_its_staff() {
    // Forty staves: one under the other at ten staff spaces they would need 400 staff spaces from
    // the first, past the ±128 of an item's coordinates (EG9). Each list is in its own staff's
    // coordinates, so the last staff's items are as small as the first's.
    let count = 40;
    let mut doc = Doc::new(count);
    for part in 0..count {
        doc.fill(part, natural(Step::C, 6));
    }
    let row = doc.row();
    for (b, bar) in row.iter().enumerate() {
        assert_eq!(bar.staves.len(), count);
        let first = heads(bar.staff(0));
        let last = heads(bar.staff(count - 1));
        assert_eq!(first, last);
        for items in &bar.staves {
            // The line at the row's start reaches the next staff (E2, F2.20a2a2): it is the one
            // item meant to leave its staff.
            for item in items.iter().filter(|i| !is_start_line(b, i)) {
                let (_, top, _, bottom) = item.bounds();
                assert!(top > -10.0 && bottom < 10.0, "{item:?}");
            }
        }
    }
}
