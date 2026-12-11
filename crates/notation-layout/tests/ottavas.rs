// SPDX-License-Identifier: GPL-3.0-or-later

//! Ottava lines (step F2.19c2b) against the rules chosen by the owner (P1–P7): the noteheads under
//! a line written its octaves away (grace notes too), the bar's accidentals following the written
//! pitches; the sign (8va above, 8vb below…) at the first notehead, the dashes to the last
//! notehead and the hook towards the staff; "(8)" and no hook where a row breaks the line; the line
//! clear of the staff and of everything on its side, the dynamics below the staff included.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use std::num::NonZeroU64;

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, DynamicLevel, DynamicMark,
    DynamicPlacement, Grace, GraceAttach, GraceKind, InstrumentId, Interval, Key, Metronome, Mode,
    NoteValue, OttavaKind, Pitch, Placement, ScorePoint, StaffId, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PlacedBar, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::ottava::{HOOK, PADDING, STAFF_GAP};
use orchestra_notation_layout::smufl::Glyph;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A treble-staff document of four bars of 4/4 being built.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The instrument.
    instrument: InstrumentId,
    /// The voice.
    voice: VoiceId,
    /// The staff.
    staff: StaffId,
    /// The bars.
    bars: Vec<BarId>,
}

impl Doc {
    /// Four empty bars.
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
        let bars = (0..4).map(|_| builder.add_bar().expect("bar")).collect();
        let track = builder
            .add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .expect("track");
        let instrument = builder.document().track(track).expect("track").instrument();
        let voice = instrument.voices().first().expect("voice").id();
        let staff = instrument.staves().first().expect("staff").id();
        let instrument = instrument.id();
        Self {
            builder,
            instrument,
            voice,
            staff,
            bars,
        }
    }

    /// Four quarters in bar `bar` with these pitches.
    fn quarters(&mut self, bar: usize, pitches: [Pitch; 4]) {
        for (k, p) in pitches.into_iter().enumerate() {
            let at = Placement::new(
                self.voice,
                self.bars[bar],
                d(i64::try_from(k).expect("small"), 4),
            );
            self.builder
                .add_chord(at, NoteValue::plain(BaseValue::Quarter), &[p])
                .expect("note");
        }
    }

    /// The point `quarters` quarters into bar `bar`.
    fn point(&self, bar: usize, quarters: i64) -> ScorePoint {
        ScorePoint::new(self.bars[bar], d(quarters, 4))
    }

    /// Adds an ottava line; returns its target (its ID as the items carry it).
    fn ottava(&mut self, from: ScorePoint, to: ScorePoint, kind: OttavaKind) -> NonZeroU64 {
        let id = self
            .builder
            .add_ottava(self.staff, from, to, kind)
            .expect("ottava");
        NonZeroU64::new(id.get()).expect("IDs are not zero")
    }

    /// Builds the document and engraves every cell.
    fn cells(self) -> (Document, StaffId, Vec<Cell>) {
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
        (doc, staff, cells)
    }

    /// Builds the document and places the given rows (lists of bar indices).
    fn rows(self, rows: &[&[usize]]) -> Vec<PlacedRow> {
        let (doc, staff, cells) = self.cells();
        let options = Options::default();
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

/// The y of the black noteheads of a cell, left to right.
fn head_ys(cell: &Cell) -> Vec<f32> {
    cell.items
        .iter()
        .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::NoteheadBlack)))
        .map(Item::y)
        .collect()
}

/// The items of a row, in row coordinates.
fn all(row: &[PlacedBar]) -> Vec<Item> {
    row.iter()
        .flat_map(|bar| bar.items().map(move |i| i.moved(bar.x, 0.0)))
        .collect()
}

/// The items of a row targeting `target`, in row coordinates.
fn targeting(row: &[PlacedBar], target: NonZeroU64) -> Vec<Item> {
    all(row)
        .into_iter()
        .filter(|i| i.target() == Some(target))
        .collect()
}

/// The glyphs of a list of items.
fn glyphs(items: &[Item]) -> Vec<Glyph> {
    items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) => Some(g),
            _ => None,
        })
        .collect()
}

/// The items of a kind.
fn of_kind(items: &[Item], kind: ItemKind) -> Vec<Item> {
    items.iter().copied().filter(|i| i.kind() == kind).collect()
}

/// The ink of a list of items: (left, top, right, bottom).
fn ink(items: &[Item]) -> (f32, f32, f32, f32) {
    items.iter().map(Item::bounds).fold(
        (f32::MAX, f32::MAX, f32::MIN, f32::MIN),
        |(l, t, r, b), (il, it, ir, ib)| (l.min(il), t.min(it), r.max(ir), b.max(ib)),
    )
}

/// Every kind moves the noteheads under it by its octaves: bar 1 holds the pitches of bar 0 moved
/// by the line's octaves, so with the line its noteheads stand exactly where bar 0's do.
#[test]
fn noteheads_move_by_the_line_octaves() {
    for kind in OttavaKind::ALL {
        let mut doc = Doc::new();
        let written = [
            natural(Step::G, 4),
            natural(Step::B, 4),
            natural(Step::D, 5),
            natural(Step::F, 5),
        ];
        doc.quarters(0, written);
        let octaves = kind.octaves();
        let sounding = written.map(|p| Pitch::new(p.step(), p.alteration(), p.octave() + octaves));
        doc.quarters(1, sounding);
        let (from, to) = (doc.point(1, 0), doc.point(2, 0));
        doc.ottava(from, to, kind);
        let (_, _, cells) = doc.cells();
        assert_eq!(head_ys(&cells[1]), head_ys(&cells[0]), "{kind:?}");
    }
}

/// A line starting in the middle of a bar moves only the notes from its start on, and one ending
/// in the middle of a bar only those before its end.
#[test]
fn a_line_inside_a_bar_moves_only_its_notes() {
    let mut doc = Doc::new();
    doc.quarters(0, [natural(Step::G, 5); 4]);
    doc.quarters(1, [natural(Step::G, 5); 4]);
    let (from, to) = (doc.point(0, 2), doc.point(1, 1));
    doc.ottava(from, to, OttavaKind::OttavaAlta);
    let (_, _, cells) = doc.cells();
    let (high, low) = {
        let ys = head_ys(&cells[0]);
        (ys[0], ys[2])
    };
    // G5 sits 3.5 staff spaces above G4: an octave is seven staff positions.
    assert!((low - high - 3.5).abs() < 1e-3, "{high} {low}");
    assert_eq!(head_ys(&cells[0]), [high, high, low, low]);
    assert_eq!(head_ys(&cells[1]), [low, high, high, high]);
}

/// A grace note under a line moves with it (it is gathered like every other chord).
#[test]
fn grace_notes_under_a_line_move_too() {
    let mut doc = Doc::new();
    doc.quarters(0, [natural(Step::G, 4); 4]);
    doc.quarters(1, [natural(Step::G, 5); 4]);
    let grace = Grace {
        kind: GraceKind::Appoggiatura,
        attach: GraceAttach::Before,
    };
    for bar in [0, 1] {
        let octave = if bar == 0 { 4 } else { 5 };
        let at = Placement::new(doc.voice, doc.bars[bar], d(1, 4));
        doc.builder
            .add_grace_chord(
                at,
                grace,
                NoteValue::plain(BaseValue::Eighth),
                &[natural(Step::A, octave)],
            )
            .expect("grace");
    }
    let (from, to) = (doc.point(1, 0), doc.point(2, 0));
    doc.ottava(from, to, OttavaKind::OttavaAlta);
    let (_, _, cells) = doc.cells();
    // The grace note's small notehead: the same y in both bars.
    let small = |cell: &Cell| -> Vec<f32> {
        cell.items
            .iter()
            .filter(|i| i.scale() < 1.0 && matches!(i.shape(), Shape::Glyph(Glyph::NoteheadBlack)))
            .map(Item::y)
            .collect()
    };
    assert_eq!(small(&cells[1]), small(&cells[0]));
    assert_eq!(small(&cells[0]).len(), 1);
}

/// The bar's accidentals follow the written pitches (P7): an F♯6 under an 8va is written F♯5,
/// so an F♯5 after the line in the same bar needs no sharp of its own.
#[test]
fn accidentals_follow_the_written_pitches() {
    let mut doc = Doc::new();
    let sharp = |octave| Pitch::new(Step::F, Alteration::SHARP, octave);
    doc.quarters(
        0,
        [sharp(6), sharp(5), natural(Step::G, 4), natural(Step::G, 4)],
    );
    let (from, to) = (doc.point(0, 0), doc.point(0, 1));
    doc.ottava(from, to, OttavaKind::OttavaAlta);
    let (_, _, cells) = doc.cells();
    let sharps = cells[0]
        .items
        .iter()
        .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::AccidentalSharp)))
        .count();
    assert_eq!(sharps, 1);
}

/// An 8va over bar 1 (P1–P4): the sign above the staff, starting at the first notehead's left
/// edge, at least `STAFF_GAP` above the top line; dashes after it at one height, the last one ending
/// at the last notehead's right edge, where the hook goes down `HOOK` from the line.
#[test]
fn an_ottava_alta_stands_above_with_its_hook() {
    let mut doc = Doc::new();
    for bar in 0..4 {
        doc.quarters(bar, [natural(Step::G, 4); 4]);
    }
    let (from, to) = (doc.point(1, 0), doc.point(2, 0));
    let target = doc.ottava(from, to, OttavaKind::OttavaAlta);
    let rows = doc.rows(&[&[0, 1, 2, 3]]);
    let row = &rows[0];
    let items = targeting(row, target);
    assert_eq!(glyphs(&items), [Glyph::OttavaAlta]);
    let heads: Vec<(f32, f32)> = all(row)
        .iter()
        .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::NoteheadBlack)))
        .map(|i| {
            let (l, _, r, _) = i.bounds();
            (l, r)
        })
        .collect();
    let (first_left, last_right) = (heads[4].0, heads[7].1);
    let sign = items
        .iter()
        .find(|i| matches!(i.shape(), Shape::Glyph(_)))
        .expect("sign");
    let (sign_left, _, sign_right, sign_bottom) = sign.bounds();
    assert!(
        (sign_left - first_left).abs() < 0.01,
        "{sign_left} {first_left}"
    );
    assert!(sign_bottom <= -STAFF_GAP + 0.01, "{sign_bottom}");
    let dashes = of_kind(&items, ItemKind::OttavaDash);
    assert!(dashes.len() >= 3, "{}", dashes.len());
    let y = dashes[0].y();
    assert!(dashes.iter().all(|i| (i.y() - y).abs() < 0.01));
    assert!(dashes[0].x() > sign_right);
    let hooks = of_kind(&items, ItemKind::OttavaHook);
    assert_eq!(hooks.len(), 1);
    let hook = hooks[0];
    assert!(
        (hook.x() - last_right).abs() < 0.01,
        "{} {last_right}",
        hook.x()
    );
    assert!((hook.y() - y).abs() < 0.01);
    let (_, hook_top, _, hook_bottom) = hook.bounds();
    assert!((hook_bottom - hook_top - HOOK).abs() < 0.01);
    assert!(hook_bottom <= -STAFF_GAP + 0.01, "{hook_bottom}");
    let last_dash_end = dashes.iter().map(|i| i.bounds().2).fold(f32::MIN, f32::max);
    assert!(last_dash_end <= last_right + 0.01);
}

/// The "bassa" kinds stand below the staff with their own signs (8vb, 15mb, 22mb), the hook going
/// up to the line.
#[test]
fn the_bassa_kinds_stand_below() {
    for (kind, sign) in [
        (OttavaKind::OttavaBassa, Glyph::OttavaBassaVb),
        (OttavaKind::QuindicesimaBassa, Glyph::QuindicesimaBassaMb),
        (OttavaKind::VentiduesimaBassa, Glyph::VentiduesimaBassaMb),
    ] {
        let mut doc = Doc::new();
        for bar in 0..4 {
            doc.quarters(bar, [natural(Step::G, 4); 4]);
        }
        let (from, to) = (doc.point(1, 0), doc.point(2, 0));
        let target = doc.ottava(from, to, kind);
        let rows = doc.rows(&[&[0, 1, 2, 3]]);
        let items = targeting(&rows[0], target);
        assert_eq!(glyphs(&items), [sign], "{kind:?}");
        let (_, top, _, _) = ink(&items);
        assert!(top >= 4.0 + STAFF_GAP - 0.01, "{kind:?}: {top}");
        let y = of_kind(&items, ItemKind::OttavaDash)[0].y();
        let hook = of_kind(&items, ItemKind::OttavaHook)[0];
        let (_, hook_top, _, hook_bottom) = hook.bounds();
        assert!((hook_bottom - y).abs() < 0.01 && (y - hook_top - HOOK).abs() < 0.01);
    }
}

/// The 15ma and 22ma signs are their own glyphs.
#[test]
fn every_alta_kind_has_its_sign() {
    for (kind, sign) in [
        (OttavaKind::QuindicesimaAlta, Glyph::QuindicesimaAlta),
        (OttavaKind::VentiduesimaAlta, Glyph::VentiduesimaAlta),
    ] {
        let mut doc = Doc::new();
        doc.quarters(0, [natural(Step::G, 4); 4]);
        let (from, to) = (doc.point(0, 0), doc.point(1, 0));
        let target = doc.ottava(from, to, kind);
        let rows = doc.rows(&[&[0]]);
        assert_eq!(glyphs(&targeting(&rows[0], target)), [sign]);
    }
}

/// A line across two rows (P5): the first row has its sign and dashes up to near its end, without
/// a hook; the second starts again with "(8)" after its prefix and ends with the hook.
#[test]
fn a_row_break_continues_the_line_with_its_number() {
    let mut doc = Doc::new();
    for bar in 0..4 {
        doc.quarters(bar, [natural(Step::G, 4); 4]);
    }
    let (from, to) = (doc.point(0, 2), doc.point(3, 2));
    let target = doc.ottava(from, to, OttavaKind::OttavaAlta);
    let rows = doc.rows(&[&[0, 1], &[2, 3]]);
    let first = targeting(&rows[0], target);
    let second = targeting(&rows[1], target);
    assert_eq!(glyphs(&first), [Glyph::OttavaAlta]);
    assert_eq!(of_kind(&first, ItemKind::OttavaHook).len(), 0);
    let row_end = rows[0].last().map(|b| b.x + b.width).expect("bars");
    let (_, _, right, _) = ink(&first);
    assert!(right < row_end, "{right} {row_end}");
    assert_eq!(
        glyphs(&second),
        [
            Glyph::OctaveParensLeft,
            Glyph::Ottava,
            Glyph::OctaveParensRight
        ]
    );
    assert_eq!(of_kind(&second, ItemKind::OttavaHook).len(), 1);
    // After the second row's prefix (its clef and key).
    let prefix_end = rows[1][0].x + rows[1][0].prefix_end;
    let (left, _, _, _) = ink(&second);
    assert!(left > prefix_end, "{left} {prefix_end}");
}

/// Above the staff the line clears everything of its staff under it by `PADDING`: high notes with
/// stems and ledger lines push it up.
#[test]
fn the_line_clears_the_notes_above_the_staff() {
    let mut doc = Doc::new();
    doc.quarters(0, [natural(Step::G, 4); 4]);
    // Under a 15ma, written two octaves lower: still high, with ledger lines.
    doc.quarters(1, [natural(Step::E, 8); 4]);
    let (from, to) = (doc.point(1, 0), doc.point(2, 0));
    let target = doc.ottava(from, to, OttavaKind::QuindicesimaAlta);
    let rows = doc.rows(&[&[0, 1, 2]]);
    let row = &rows[0];
    let items = targeting(row, target);
    let (left, _, right, line_bottom) = ink(&items);
    let highest = all(row)
        .iter()
        .filter(|i| i.target() != Some(target))
        .map(Item::bounds)
        .filter(|(l, _, r, _)| *r > left && *l < right)
        .map(|(_, t, _, _)| t)
        .fold(f32::MAX, f32::min);
    assert!(
        highest < -1.0,
        "the notes should reach above the staff: {highest}"
    );
    assert!(
        line_bottom <= highest - PADDING + 0.01,
        "{line_bottom} {highest}"
    );
}

/// Below the staff the line stands outside the dynamics (P3).
#[test]
fn an_ottava_bassa_stands_outside_the_dynamics() {
    let mut doc = Doc::new();
    for bar in 0..4 {
        doc.quarters(bar, [natural(Step::G, 4); 4]);
    }
    let at = doc.point(1, 0);
    let dynamic = doc
        .builder
        .add_dynamic(
            doc.instrument,
            at,
            DynamicPlacement::instrument(doc.staff),
            DynamicMark::Level(DynamicLevel::Ff),
        )
        .expect("dynamic");
    let dynamic = NonZeroU64::new(dynamic.get()).expect("not zero");
    let (from, to) = (doc.point(1, 0), doc.point(2, 0));
    let target = doc.ottava(from, to, OttavaKind::OttavaBassa);
    let rows = doc.rows(&[&[0, 1, 2, 3]]);
    let (_, _, _, dynamic_bottom) = ink(&targeting(&rows[0], dynamic));
    let (_, line_top, _, _) = ink(&targeting(&rows[0], target));
    assert!(
        line_top >= dynamic_bottom + PADDING - 0.01,
        "{line_top} {dynamic_bottom}"
    );
}

/// A row with no line draws nothing more than before: no item of the new kinds.
#[test]
fn a_row_without_lines_draws_none() {
    let mut doc = Doc::new();
    for bar in 0..4 {
        doc.quarters(bar, [natural(Step::G, 4); 4]);
    }
    let rows = doc.rows(&[&[0, 1, 2, 3]]);
    let items = all(&rows[0]);
    assert!(
        items
            .iter()
            .all(|i| !matches!(i.kind(), ItemKind::OttavaDash | ItemKind::OttavaHook))
    );
}

/// Grace notes at a line's start are under it, so its sign starts at the first of them, not at
/// the main note (found on the continuous view).
#[test]
fn the_sign_starts_at_the_grace_notes() {
    let mut doc = Doc::new();
    for bar in 0..4 {
        doc.quarters(bar, [natural(Step::G, 4); 4]);
    }
    let at = Placement::new(doc.voice, doc.bars[1], d(0, 4));
    let grace = Grace {
        kind: GraceKind::Acciaccatura,
        attach: GraceAttach::Before,
    };
    doc.builder
        .add_grace_chord(
            at,
            grace,
            NoteValue::plain(BaseValue::Eighth),
            &[natural(Step::A, 4)],
        )
        .expect("grace");
    let (from, to) = (doc.point(1, 0), doc.point(2, 0));
    let target = doc.ottava(from, to, OttavaKind::OttavaAlta);
    let rows = doc.rows(&[&[0, 1, 2]]);
    let small_left = all(&rows[0])
        .iter()
        .filter(|i| i.scale() < 1.0 && matches!(i.shape(), Shape::Glyph(Glyph::NoteheadBlack)))
        .map(|i| i.bounds().0)
        .fold(f32::MAX, f32::min);
    let (sign_left, _, _, _) = ink(&targeting(&rows[0], target));
    assert!(
        (sign_left - small_left).abs() < 0.01,
        "{sign_left} {small_left}"
    );
}
