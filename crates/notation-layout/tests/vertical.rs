// SPDX-License-Identifier: GPL-3.0-or-later

//! The vertical spacing of a row's staves (step F2.20a2a2, ADR-0056 R51–R54): the distances
//! between staves (their minimums, and more when the ink needs it, column by column), what joins
//! the staves (the barlines of one instrument, the line at the row's start, the brace), and the
//! dynamics written on a piano's upper staff, which stand centred between its two staves and
//! push them apart when they do not fit. Since F2.20a2b2 (ADR-0056 R55–R57): the instrument
//! groups drawn left of the row (brackets, sub-brackets, a grouped piano's brace moved out) and
//! the barlines run through a bracket.
//!
//! Pitches here are on treble staves: the top line is F5 (y = 0), each diatonic step half a staff
//! space, so A3 is at y = 6 (two ledger lines below) and E6 at y = -3 (two ledger lines above).

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, DynamicLevel, DynamicMark,
    DynamicPlacement, GroupKind, InstrumentId, Interval, Key, Metronome, Mode, NoteValue, Pitch,
    Placement, ScorePoint, StaffId, Step, TempoMark, TrackId, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::dynamics::{PADDING, STAFF_GAP};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::smufl::Glyph;
use orchestra_notation_layout::vertical::{
    BRACE_GAP, BRACKET_GAP, INK_MARGIN, MIN_BETWEEN_INSTRUMENTS, MIN_INSIDE_INSTRUMENT,
    SUB_BRACKET_GAP,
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
    /// Every instrument's track, top to bottom.
    tracks: Vec<TrackId>,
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
        let mut tracks = Vec::new();
        for &count in instruments {
            let clefs = vec![Clef::TREBLE; count];
            let track = builder
                .add_instrument_track("Test", Interval::new(0, Rational::ZERO), &clefs)
                .expect("track");
            tracks.push(track);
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
            tracks,
        }
    }

    /// A group of `kind` from instrument `first` to instrument `last` (indices, top to bottom);
    /// returns its ID, the target of what draws it.
    fn group(&mut self, kind: GroupKind, first: usize, last: usize) -> u64 {
        self.builder
            .add_group(kind, self.tracks[first], self.tracks[last])
            .expect("a valid group")
            .get()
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
                        // The last staff's start line ends at its own bottom line (`_ => 4.0`):
                        // before F2.20a2b2 it had none and the line stopped at its top line.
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

// ------------------------------------------------------------------------------------------------
// Instrument groups (F2.20a2b2, ADR-0056 R55–R57)

/// A bracket with separate barlines (a choir's).
const SEPARATE: GroupKind = GroupKind::Bracket {
    barlines_joined: false,
};

/// The left edge of the brackets' thick line, and of the sub-brackets' thin line (R55).
fn columns() -> (f32, f32) {
    let bracket = -(BRACKET_GAP + ItemKind::Bracket.thickness());
    (
        bracket,
        bracket - SUB_BRACKET_GAP - ItemKind::SubBracket.thickness(),
    )
}

/// Every item of `kind` (and glyph `glyph`, for glyphs) of staff `s` in bar `b`.
fn items_of(row: &PlacedRow, b: usize, s: usize, kind: ItemKind) -> Vec<Item> {
    row[b]
        .staff(s)
        .iter()
        .filter(|i| i.kind() == kind)
        .copied()
        .collect()
}

/// Every barline's bottom (staff-local) in staff `s`, every bar, the start line aside.
fn barline_bottoms(row: &PlacedRow, s: usize) -> Vec<f32> {
    let mut bottoms = Vec::new();
    for (b, bar) in row.iter().enumerate() {
        for item in bar.staff(s) {
            let start = b == 0 && item.x() < 0.5;
            if matches!(item.kind(), ItemKind::ThinBarline | ItemKind::ThickBarline) && !start {
                bottoms.push(item.bounds().3);
            }
        }
    }
    bottoms
}

/// The right edge of the only brace of the row (in its first bar).
fn brace_right(row: &PlacedRow) -> f32 {
    let braces: Vec<Item> = (0..row[0].staves.len())
        .flat_map(|s| items_of(row, 0, s, ItemKind::Brace))
        .collect();
    assert_eq!(braces.len(), 1);
    braces[0].bounds().2
}

/// Three one-staff instruments with quiet notes in both bars.
fn three_quiet(instruments: &[usize]) -> Doc {
    let mut doc = Doc::new(instruments);
    for s in 0..doc.staves.len() {
        for bar in 0..2 {
            doc.quarters(s, bar, natural(Step::B, 4));
        }
    }
    doc
}

#[test]
fn a_bracket_joins_its_barlines_and_hooks_its_ends() {
    // A bracket over the first two of three instruments, barlines joined (R56): its barlines run
    // through both staves, not on to the third; its thick line runs from the first staff's top
    // line to the second's bottom line, left of the start line, with Bravura's hooks on its ends
    // (R55).
    let mut doc = three_quiet(&[1, 1, 1]);
    let id = doc.group(GroupKind::BRACKET, 0, 1);
    let row = doc.row();
    let g0 = gap(&row, 0);
    assert!(
        barline_bottoms(&row, 0)
            .iter()
            .all(|b| (b - (4.0 + g0)).abs() < EPS)
    );
    assert!(
        barline_bottoms(&row, 1)
            .iter()
            .all(|b| (b - 4.0).abs() < EPS)
    );
    assert_ne!(barline_bottoms(&row, 0), Vec::<f32>::new());
    let (left, _) = columns();
    // One piece per staff, in the first bar only, targeting the group.
    let pieces: Vec<Item> = (0..3)
        .flat_map(|s| items_of(&row, 0, s, ItemKind::Bracket))
        .collect();
    assert_eq!(pieces.len(), 2);
    let (l0, t0, r0, b0) = items_of(&row, 0, 0, ItemKind::Bracket)[0].bounds();
    let (_, t1, _, b1) = items_of(&row, 0, 1, ItemKind::Bracket)[0].bounds();
    assert!(
        (l0 - left).abs() < EPS && (r0 + BRACKET_GAP).abs() < EPS,
        "{l0} {r0}"
    );
    assert!(t0.abs() < EPS && (b0 - (4.0 + g0)).abs() < EPS);
    assert!(t1.abs() < EPS && (b1 - 4.0).abs() < EPS);
    assert!(
        pieces
            .iter()
            .all(|p| p.target().map(std::num::NonZeroU64::get) == Some(id))
    );
    assert_eq!(items_of(&row, 1, 0, ItemKind::Bracket), Vec::<Item>::new());
    // The hooks: the top one above the first staff's top line, the bottom one below the second
    // staff's bottom line, both starting at the thick line's left edge.
    let glyph = |s: usize, g: Glyph| -> Vec<Item> {
        items_of(&row, 0, s, ItemKind::Glyph)
            .into_iter()
            .filter(|i| i.shape() == Shape::Glyph(g))
            .collect()
    };
    let top = glyph(0, Glyph::BracketTop);
    let bottom = glyph(1, Glyph::BracketBottom);
    assert_eq!((top.len(), bottom.len()), (1, 1));
    let (tl, tt, _, tb) = top[0].bounds();
    let (bl, bt, _, bb) = bottom[0].bounds();
    assert!((tl - left).abs() < EPS && tb.abs() < EPS && tt < -1.0);
    assert!((bl - left).abs() < EPS && (bt - 4.0).abs() < EPS && bb > 5.0);
    assert!(glyph(2, Glyph::BracketTop).is_empty() && glyph(2, Glyph::BracketBottom).is_empty());
}

#[test]
fn separate_barlines_join_only_each_instrument_and_the_brace_moves_out() {
    // A choir-like bracket (separate barlines) over a piano and a one-staff instrument: only the
    // piano's barlines run through (R56), and the piano's brace stands left of the bracket (G5).
    let mut doc = three_quiet(&[2, 1]);
    doc.group(SEPARATE, 0, 1);
    let row = doc.row();
    let g0 = gap(&row, 0);
    assert!(
        barline_bottoms(&row, 0)
            .iter()
            .all(|b| (b - (4.0 + g0)).abs() < EPS)
    );
    assert!(
        barline_bottoms(&row, 1)
            .iter()
            .all(|b| (b - 4.0).abs() < EPS)
    );
    let (bracket, _) = columns();
    let right = brace_right(&row);
    assert!((right - (bracket - BRACE_GAP)).abs() < EPS, "{right}");
}

#[test]
fn a_sub_bracket_stands_left_of_its_bracket() {
    // A bracket over everything (joined), a sub-bracket over the first two one-staff instruments,
    // then a piano: every barline runs through all four staves; the sub-bracket's thin line is
    // left of the bracket, its square hooks running right to the start line; the piano's brace
    // stands left of the sub-brackets' column, the outermost (G5).
    let mut doc = three_quiet(&[1, 1, 2]);
    doc.group(GroupKind::BRACKET, 0, 2);
    let sub = doc.group(GroupKind::SubBracket, 0, 1);
    let row = doc.row();
    for s in 0..3 {
        let g = gap(&row, s);
        assert!(
            barline_bottoms(&row, s)
                .iter()
                .all(|b| (b - (4.0 + g)).abs() < EPS)
        );
    }
    let (_, sub_left) = columns();
    let thin = ItemKind::SubBracket.thickness();
    let lines: Vec<Item> = (0..4)
        .flat_map(|s| items_of(&row, 0, s, ItemKind::SubBracket))
        .collect();
    assert_eq!(lines.len(), 2);
    assert!(
        lines
            .iter()
            .all(|l| l.target().map(std::num::NonZeroU64::get) == Some(sub))
    );
    let (l0, t0, _, _) = items_of(&row, 0, 0, ItemKind::SubBracket)[0].bounds();
    let (_, _, _, b1) = items_of(&row, 0, 1, ItemKind::SubBracket)[0].bounds();
    assert!((l0 - sub_left).abs() < EPS);
    // Half its thickness beyond the hooks: square corners.
    assert!((t0 + thin / 2.0).abs() < EPS && (b1 - (4.0 + thin / 2.0)).abs() < EPS);
    let hooks: Vec<(usize, Item)> = (0..4)
        .flat_map(|s| {
            items_of(&row, 0, s, ItemKind::SubBracketHook)
                .into_iter()
                .map(move |i| (s, i))
        })
        .collect();
    assert_eq!(hooks.len(), 2);
    for (s, hook) in hooks {
        let (left, top, right, _) = hook.bounds();
        let y = if s == 0 { 0.0 } else { 4.0 };
        assert!(s <= 1, "a hook on staff {s}");
        assert!((left - sub_left).abs() < EPS && right.abs() < EPS);
        assert!((top + thin / 2.0 - y).abs() < EPS);
    }
    let right = brace_right(&row);
    assert!((right - (sub_left - BRACE_GAP)).abs() < EPS, "{right}");
}

#[test]
fn a_brace_outside_every_bracket_stays_against_the_staves() {
    // A bracket and its sub-bracket above a piano that belongs to no group: the piano's brace
    // keeps its place next to the start line, and its barlines join only its own staves.
    let mut doc = three_quiet(&[1, 1, 2]);
    doc.group(GroupKind::BRACKET, 0, 1);
    doc.group(GroupKind::SubBracket, 0, 0);
    let row = doc.row();
    assert!((brace_right(&row) + BRACE_GAP).abs() < EPS);
    assert!(
        barline_bottoms(&row, 1)
            .iter()
            .all(|b| (b - 4.0).abs() < EPS)
    );
}

#[test]
fn groups_never_move_a_staff() {
    // The distances come from the ink before anything is drawn left of the row (R57): the same
    // music with and without groups stands at the same distances.
    let build = |grouped: bool| {
        let mut doc = Doc::new(&[1, 1, 2]);
        doc.quarters(0, 0, natural(Step::A, 3));
        doc.quarters(1, 0, natural(Step::E, 6));
        doc.quarters(2, 1, natural(Step::A, 3));
        if grouped {
            doc.group(GroupKind::BRACKET, 0, 2);
            doc.group(GroupKind::SubBracket, 0, 1);
        }
        doc.row()
    };
    assert_eq!(build(true).staff_tops, build(false).staff_tops);
}

#[test]
fn a_one_staff_row_still_shows_its_bracket() {
    // A score of one instrument in a bracket: no start line (a single staff), the bracket drawn.
    let mut doc = three_quiet(&[1]);
    doc.group(GroupKind::BRACKET, 0, 0);
    let row = doc.row();
    assert_eq!(items_of(&row, 0, 0, ItemKind::Bracket).len(), 1);
    assert!(
        row[0]
            .staff(0)
            .iter()
            .all(|i| !(i.kind() == ItemKind::ThinBarline && i.x() < 0.5))
    );
}
