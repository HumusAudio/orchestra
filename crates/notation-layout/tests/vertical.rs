// SPDX-License-Identifier: GPL-3.0-or-later

//! The vertical spacing of a row's staves (step F2.20a2a2, ADR-0056 R51–R54): the distances
//! between staves (their minimums, and more when the ink needs it, column by column), what joins
//! the staves (the barlines of one instrument, the line at the row's start, the brace), and the
//! dynamics written on a piano's upper staff, which stand centred between its two staves and
//! push them apart when they do not fit.
//!
//! Pitches here are on treble staves: the top line is F5 (y = 0), each diatonic step half a staff
//! space, so A3 is at y = 6 (two ledger lines below) and E6 at y = -3 (two ledger lines above).

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, DynamicLevel, DynamicMark,
    DynamicPlacement, InstrumentId, Interval, Key, Metronome, Mode, NoteValue, Pitch, Placement,
    ScorePoint, StaffId, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::BarColumns;
use orchestra_notation_layout::dynamics::{PADDING, STAFF_GAP};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::vertical::{
    INK_MARGIN, MIN_BETWEEN_INSTRUMENTS, MIN_INSIDE_INSTRUMENT,
};

/// The comparisons' tolerance, staff spaces: item coordinates are stored in 1/256 staff space.
const EPS: f32 = 0.02;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// One staff of the test document, with the instrument it belongs to and its voice.
#[derive(Clone, Copy)]
#[expect(
    clippy::struct_field_names,
    reason = "`staff` is the staff's ID; the struct also carries its instrument and voice"
)]
struct Staff {
    /// The instrument.
    instrument: InstrumentId,
    /// The voice whose home is this staff.
    voice: VoiceId,
    /// The staff.
    staff: StaffId,
}

/// A document of two bars of 4/4, being built, with its staves top to bottom.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The bars.
    bars: Vec<BarId>,
    /// Every staff, top to bottom, instrument after instrument.
    staves: Vec<Staff>,
}

impl Doc {
    /// Empty instruments, top to bottom, each with `staves[k]` treble staves (2 for a piano).
    fn new(instruments: &[usize]) -> Self {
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
        let mut staves = Vec::new();
        for &count in instruments {
            let clefs = vec![Clef::TREBLE; count];
            let track = builder
                .add_instrument_track("Test", Interval::new(0, Rational::ZERO), &clefs)
                .expect("track");
            let instrument = builder.document().track(track).expect("track").instrument();
            // An instrument made with its voices has one per staff, in the staves' order.
            for (voice, staff) in instrument.voices().iter().zip(instrument.staves()) {
                staves.push(Staff {
                    instrument: instrument.id(),
                    voice: voice.id(),
                    staff: staff.id(),
                });
            }
        }
        Self {
            builder,
            bars,
            staves,
        }
    }

    /// Four quarters of `pitch` in bar `bar` of staff `staff`.
    fn quarters(&mut self, staff: usize, bar: usize, pitch: Pitch) {
        let voice = self.staves[staff].voice;
        for k in 0..4 {
            let at = Placement::new(voice, self.bars[bar], d(k, 4));
            self.builder
                .add_chord(at, NoteValue::plain(BaseValue::Quarter), &[pitch])
                .expect("note");
        }
    }

    /// A dynamic `level` at the start of bar `bar`, written on staff `staff`; returns its target.
    fn dynamic(&mut self, staff: usize, bar: usize, level: DynamicLevel) -> u64 {
        let Staff {
            instrument, staff, ..
        } = self.staves[staff];
        self.builder
            .add_dynamic(
                instrument,
                ScorePoint::new(self.bars[bar], Duration::ZERO),
                DynamicPlacement::instrument(staff),
                DynamicMark::Level(level),
            )
            .expect("dynamic")
            .get()
    }

    /// Builds the document and places both bars of every staff as one row.
    fn row(self) -> PlacedRow {
        let staves: Vec<StaffId> = self.staves.iter().map(|s| s.staff).collect();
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
            BarColumns::build(&of_bar, d(1, 1))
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

/// The distance from the bottom line of staff `k` to the top line of staff `k + 1`.
fn gap(row: &PlacedRow, k: usize) -> f32 {
    row.staff_tops[k + 1] - row.staff_tops[k] - 4.0
}

/// Whether `item` is drawn inside its staff anyway (staff lines, barlines): the profiles skip it.
fn inside_staff(item: &Item) -> bool {
    matches!(
        item.kind(),
        ItemKind::StaffLine | ItemKind::ThinBarline | ItemKind::ThickBarline | ItemKind::Brace
    )
}

/// The least vertical distance between the ink of staff `k` and that of staff `k + 1` wherever
/// they overlap sideways, in the row's coordinates (staff lines and barlines aside).
fn closest_ink(row: &PlacedRow, k: usize) -> f32 {
    let mut least = f32::INFINITY;
    for bar in row {
        for upper in bar.staff(k).iter().filter(|i| !inside_staff(i)) {
            let (l0, _, r0, b0) = upper.bounds();
            for lower in bar.staff(k + 1).iter().filter(|i| !inside_staff(i)) {
                let (l1, t1, r1, _) = lower.bounds();
                if l0 < r1 && l1 < r0 {
                    least = least.min((row.staff_tops[k + 1] + t1) - (row.staff_tops[k] + b0));
                }
            }
        }
    }
    least
}

#[test]
fn quiet_staves_stand_at_their_minimum_distances() {
    // A one-staff instrument over a piano: 6 staff spaces between instruments, 5 between the
    // piano's staves (D2), the same for the whole row (D3).
    let mut doc = Doc::new(&[1, 2]);
    for s in 0..3 {
        for bar in 0..2 {
            doc.quarters(s, bar, natural(Step::B, 4));
        }
    }
    let row = doc.row();
    assert!((gap(&row, 0) - MIN_BETWEEN_INSTRUMENTS).abs() < EPS);
    assert!((gap(&row, 1) - MIN_INSIDE_INSTRUMENT).abs() < EPS);
    assert_eq!(row.staff_tops.len(), 3);
    assert!(row.staff_tops[0].abs() < EPS);
}

#[test]
fn a_single_staff_stands_alone() {
    let mut doc = Doc::new(&[1]);
    doc.quarters(0, 0, natural(Step::E, 6));
    let row = doc.row();
    assert_eq!(row.staff_tops, vec![0.0]);
    // Nothing joins a lone staff: no brace, no line at the row's start.
    for item in row[0].staff(0) {
        assert_ne!(item.kind(), ItemKind::Brace);
        assert!(!(item.kind() == ItemKind::ThinBarline && item.x() < 0.5));
    }
    // Its ink reaches up to the E6 (its notehead half a staff space above y = -3).
    let (top, bottom) = row.ink_extent();
    assert!(top < -3.4 && bottom >= 4.0, "{top} {bottom}");
}

#[test]
fn ink_in_the_same_columns_pushes_staves_apart() {
    // Low notes on the upper staff and high notes on the lower one, in the same bar: the gap
    // grows past the minimum to keep the margin between their ink.
    let mut doc = Doc::new(&[1, 1]);
    doc.quarters(0, 0, natural(Step::A, 3));
    doc.quarters(1, 0, natural(Step::E, 6));
    let row = doc.row();
    assert!(
        gap(&row, 0) > MIN_BETWEEN_INSTRUMENTS + 1.0,
        "{}",
        gap(&row, 0)
    );
    assert!(
        closest_ink(&row, 0) >= INK_MARGIN - EPS,
        "{}",
        closest_ink(&row, 0)
    );
}

#[test]
fn ink_in_different_columns_does_not() {
    // The same notes in different bars: the profile by columns (D1) lets the high notes of the
    // lower staff stand under the quiet bar of the upper one, so the minimum holds. A single box
    // per staff would have pushed them apart as in the test above.
    let mut doc = Doc::new(&[1, 1]);
    doc.quarters(0, 0, natural(Step::A, 3));
    doc.quarters(1, 1, natural(Step::E, 6));
    let row = doc.row();
    assert!(
        (gap(&row, 0) - MIN_BETWEEN_INSTRUMENTS).abs() < EPS,
        "{}",
        gap(&row, 0)
    );
}

#[test]
fn barlines_join_the_staves_of_one_instrument_only() {
    // A piano over a one-staff instrument: the piano's barlines run from its upper staff's top
    // line to its lower staff's (D4); the other instrument's stay on its own staff; the line at
    // the row's start joins all three (E2); one brace spans the piano (E1).
    let mut doc = Doc::new(&[2, 1]);
    for s in 0..3 {
        doc.quarters(s, 0, natural(Step::B, 4));
        doc.quarters(s, 1, natural(Step::B, 4));
    }
    let row = doc.row();
    let (g0, g1) = (gap(&row, 0), gap(&row, 1));
    let mut braces = 0;
    for (b, bar) in row.iter().enumerate() {
        for s in 0..3 {
            for item in bar.staff(s) {
                let (left, top, right, bottom) = item.bounds();
                match item.kind() {
                    ItemKind::ThinBarline | ItemKind::ThickBarline => {
                        let start = b == 0 && item.x() < 0.5;
                        let expected = match (s, start) {
                            // The piano's barlines and its start line reach its lower staff's
                            // top line, where that staff's own barline goes on.
                            (0, _) => 4.0 + g0,
                            // The start line goes on from the piano to the last staff.
                            (1, true) => 4.0 + g1,
                            _ => 4.0,
                        };
                        assert!(top.abs() < EPS, "staff {s} bar {b}");
                        assert!(
                            (bottom - expected).abs() < EPS,
                            "staff {s} bar {b}: {bottom} for {expected}"
                        );
                        // The last staff has no start line: nothing below it to join.
                        assert!(!(s == 2 && start), "a start line under the last staff");
                    }
                    ItemKind::Brace => {
                        braces += 1;
                        assert_eq!((b, s), (0, 0), "the brace starts the piano's first bar");
                        assert!(top.abs() < EPS && (bottom - (8.0 + g0)).abs() < EPS);
                        // Left of the start line, about a quarter of a staff space wide.
                        assert!(right < 0.0 && left < right && right - left < 1.0);
                        assert!(matches!(item.shape(), Shape::Brace { .. }));
                    }
                    _ => {}
                }
            }
        }
    }
    assert_eq!(braces, 1);
    assert!((row.staff_tops[2] - (8.0 + g0 + g1)).abs() < EPS);
}

#[test]
fn a_piano_dynamic_stands_centred_between_its_staves() {
    // An mf written on the piano's upper staff, over quiet notes (G4: stems up, nothing leaves
    // either staff towards the other): it stands between the two staves, centred in the space
    // between them, in the upper staff's list (E3).
    let mut doc = Doc::new(&[2]);
    for s in 0..2 {
        doc.quarters(s, 0, natural(Step::G, 4));
    }
    let target = doc.dynamic(0, 0, DynamicLevel::Mf);
    let row = doc.row();
    let g = gap(&row, 0);
    assert!((g - MIN_INSIDE_INSTRUMENT).abs() < EPS, "{g}");
    let of = |items: &[Item]| -> Vec<(f32, f32, f32, f32)> {
        items
            .iter()
            .filter(|i| i.target().map(std::num::NonZeroU64::get) == Some(target))
            .map(Item::bounds)
            .collect()
    };
    assert!(
        of(row[0].staff(1)).is_empty(),
        "the dynamic went to the lower staff"
    );
    let glyphs = of(row[0].staff(0));
    assert!(!glyphs.is_empty(), "the dynamic is missing");
    let top = glyphs.iter().map(|g| g.1).fold(f32::INFINITY, f32::min);
    let bottom = glyphs.iter().map(|g| g.3).fold(f32::NEG_INFINITY, f32::max);
    let middle = 4.0 + g / 2.0;
    assert!(
        (f32::midpoint(top, bottom) - middle).abs() < EPS,
        "centred at {} rather than {middle}",
        f32::midpoint(top, bottom)
    );
    assert!(top >= 4.0 + STAFF_GAP - EPS && bottom <= 4.0 + g - STAFF_GAP + EPS);
}

#[test]
fn a_piano_dynamic_that_does_not_fit_widens_the_gap() {
    // Low notes on the upper staff and high notes on the lower one leave less room than an f
    // needs with its padding on both sides: the gap grows, and the f clears both staves' ink.
    let build = |with_dynamic: bool| {
        let mut doc = Doc::new(&[2]);
        doc.quarters(0, 0, natural(Step::A, 3));
        doc.quarters(1, 0, natural(Step::E, 6));
        let target = with_dynamic.then(|| doc.dynamic(0, 0, DynamicLevel::F));
        (doc.row(), target)
    };
    let (plain, _) = build(false);
    let (row, target) = build(true);
    let target = target.expect("the dynamic's target");
    let g = gap(&row, 0);
    assert!(g > gap(&plain, 0) + 0.2, "{g} after {}", gap(&plain, 0));
    // The f's ink against the notes' ink of both staves, in the upper staff's coordinates.
    let f: Vec<(f32, f32, f32, f32)> = row[0]
        .staff(0)
        .iter()
        .filter(|i| i.target().map(std::num::NonZeroU64::get) == Some(target))
        .map(Item::bounds)
        .collect();
    assert!(!f.is_empty(), "the dynamic is missing");
    let notes_low = row[0]
        .staff(0)
        .iter()
        .filter(|i| !inside_staff(i) && i.target().map(std::num::NonZeroU64::get) != Some(target))
        .map(|i| i.bounds().3)
        .fold(f32::NEG_INFINITY, f32::max);
    let notes_high = row[0]
        .staff(1)
        .iter()
        .filter(|i| !inside_staff(i))
        .map(|i| i.bounds().1 + 4.0 + g)
        .fold(f32::INFINITY, f32::min);
    for (_, top, _, bottom) in f {
        assert!(top >= notes_low + PADDING - EPS, "{top} under {notes_low}");
        assert!(
            bottom <= notes_high - PADDING + EPS,
            "{bottom} over {notes_high}"
        );
    }
}
