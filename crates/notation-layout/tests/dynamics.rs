// SPDX-License-Identifier: GPL-3.0-or-later

//! Dynamics and hairpins (step F2.19c1) against the rules chosen by the owner: below the staff;
//! a dynamic's optical centre on its noteheads, by time between columns; one line per chain
//! (a dynamic and the hairpins touching it), clear of the staff and of everything above it;
//! hairpins from after a dynamic to before the next, before the barline when they end at a bar's
//! start, half open where a row breaks them, two lines per bar crossed; niente's circle; free
//! text and text hairpins left for the step of score text.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use std::num::NonZeroU64;

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, DynamicLevel, DynamicMark,
    DynamicPlacement, EventId, HairpinShape, HairpinStyle, InstrumentId, Interval, Key, Metronome,
    Mode, NoteValue, OtherDynamic, Pitch, Placement, ScorePoint, SlurPlacement, StaffId, Step,
    TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::dynamics::{
    BREAK_OPENING, HAIRPIN_GAP, HAIRPIN_OPENING, PADDING, STAFF_GAP, TEXT_DASH, WORD_GAP,
};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PlacedBar, PlacedRow, PrefixGaps, place};
use orchestra_notation_layout::smufl::{Anchor, Glyph};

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

    /// Four G4 quarters in every bar.
    fn filled() -> Self {
        let mut doc = Self::new();
        for bar in 0..4 {
            doc.quarters(bar, [natural(Step::G, 4); 4]);
        }
        doc
    }

    /// The point `quarters` quarters into bar `bar`.
    fn point(&self, bar: usize, quarters: i64) -> ScorePoint {
        ScorePoint::new(self.bars[bar], d(quarters, 4))
    }

    /// Adds a dynamic; returns its target (its ID as the items carry it).
    fn dynamic(&mut self, at: ScorePoint, mark: DynamicMark) -> NonZeroU64 {
        let id = self
            .builder
            .add_dynamic(
                self.instrument,
                at,
                DynamicPlacement::instrument(self.staff),
                mark,
            )
            .expect("dynamic");
        NonZeroU64::new(id.get()).expect("IDs are not zero")
    }

    /// Adds a hairpin; returns its target.
    fn hairpin(&mut self, from: ScorePoint, to: ScorePoint, shape: HairpinShape) -> NonZeroU64 {
        let id = self
            .builder
            .add_hairpin(
                self.instrument,
                from,
                to,
                DynamicPlacement::instrument(self.staff),
                shape,
            )
            .expect("hairpin");
        NonZeroU64::new(id.get()).expect("IDs are not zero")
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

/// The items of a row targeting `target`, in row coordinates.
fn targeting(row: &[PlacedBar], target: NonZeroU64) -> Vec<Item> {
    row.iter()
        .flat_map(|bar| bar.items().map(move |i| i.moved(bar.x, 0.0)))
        .filter(|i| i.target() == Some(target))
        .collect()
}

/// The glyphs of a list of items.
fn glyphs(items: &[Item]) -> Vec<(Glyph, f32, f32)> {
    items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) => Some((g, i.x(), i.y())),
            _ => None,
        })
        .collect()
}

/// The hairpin lines of a list of items: (x, y, length, rise).
fn lines(items: &[Item]) -> Vec<(f32, f32, f32, f32)> {
    items
        .iter()
        .filter(|i| i.kind() == ItemKind::HairpinLine)
        .filter_map(|i| match i.shape() {
            Shape::Beam { length, rise } => Some((i.x(), i.y(), length, rise)),
            _ => None,
        })
        .collect()
}

/// The noteheads of the row, in row coordinates: (left, right, bottom).
fn noteheads(row: &[PlacedBar]) -> Vec<(f32, f32, f32)> {
    row.iter()
        .flat_map(|bar| bar.items().map(move |i| i.moved(bar.x, 0.0)))
        .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::NoteheadBlack)))
        .map(|i| {
            let (l, _, r, b) = i.bounds();
            (l, r, b)
        })
        .collect()
}

/// The top of a glyph's ink at (x, y).
fn glyph_top(glyph: Glyph, y: f32) -> f32 {
    y - glyph.metrics().bbox.ne.y
}

/// Half an m's height: where a hairpin's centre line meets the letters, above their baseline.
fn letter_middle() -> f32 {
    Glyph::DynamicMezzo.metrics().bbox.ne.y / 2.0
}

const CRESCENDO: HairpinShape = HairpinShape::CRESCENDO;

#[test]
fn a_named_dynamic_is_one_glyph_with_its_optical_centre_on_the_notehead_below_the_staff() {
    let mut doc = Doc::filled();
    let at = doc.point(0, 1);
    let mf = doc.dynamic(at, DynamicMark::Level(DynamicLevel::Mf));
    let rows = doc.rows(&[&[0]]);
    let found = glyphs(&targeting(&rows[0], mf));
    assert_eq!(found.len(), 1);
    let (glyph, x, y) = found[0];
    assert_eq!(glyph, Glyph::DynamicMF);
    // The second notehead of the bar.
    let (l, r, _) = noteheads(&rows[0])[1];
    let optical = glyph
        .metrics()
        .anchor(Anchor::OpticalCenter)
        .expect("Bravura has it")
        .x;
    assert!(
        (x + optical - f32::midpoint(l, r)).abs() < 0.01,
        "optical centre {} vs notehead centre {}",
        x + optical,
        f32::midpoint(l, r)
    );
    // Below the staff, by at least the staff gap (G4 is inside the staff).
    assert!(glyph_top(glyph, y) >= 4.0 + STAFF_GAP - 0.01, "{y}");
    assert!(
        glyph_top(glyph, y) <= 4.0 + STAFF_GAP + 0.01,
        "no lower than needed: {y}"
    );
}

#[test]
fn a_dynamic_under_a_low_note_clears_it() {
    let mut doc = Doc::new();
    doc.quarters(0, [natural(Step::A, 3); 4]);
    let at = doc.point(0, 0);
    let p = doc.dynamic(at, DynamicMark::Level(DynamicLevel::P));
    let rows = doc.rows(&[&[0]]);
    let (glyph, _, y) = glyphs(&targeting(&rows[0], p))[0];
    // A3 hangs below the staff, with its stem up: the dynamic goes under its notehead.
    let (_, _, bottom) = noteheads(&rows[0])[0];
    assert!(
        bottom > 4.0 + STAFF_GAP - PADDING,
        "the note reaches low: {bottom}"
    );
    assert!(
        glyph_top(glyph, y) >= bottom + PADDING - 0.01,
        "{} under {bottom}",
        glyph_top(glyph, y)
    );
}

#[test]
fn a_chain_shares_one_line_and_its_hairpin_runs_between_its_dynamics() {
    // p on beat 1, a crescendo to f on beat 4, and a low note under the hairpin only: the whole
    // chain moves down together.
    let mut doc = Doc::new();
    doc.quarters(
        0,
        [
            natural(Step::G, 4),
            natural(Step::G, 4),
            natural(Step::A, 3),
            natural(Step::G, 4),
        ],
    );
    let (start, end) = (doc.point(0, 0), doc.point(0, 3));
    let p = doc.dynamic(start, DynamicMark::Level(DynamicLevel::P));
    let f = doc.dynamic(end, DynamicMark::Level(DynamicLevel::F));
    let cresc = doc.hairpin(start, end, CRESCENDO);
    let rows = doc.rows(&[&[0]]);
    let (pg, px, py) = glyphs(&targeting(&rows[0], p))[0];
    let (fg, fx, fy) = glyphs(&targeting(&rows[0], f))[0];
    let wedge = lines(&targeting(&rows[0], cresc));
    assert_eq!(wedge.len(), 2, "two lines in one bar");
    // One baseline for both dynamics, the hairpin's centre at the letters' middle.
    assert!((py - fy).abs() < 0.01);
    let centre = py - letter_middle();
    let (x0, y0, length, rise) = wedge[0];
    let (_, y1, _, rise1) = wedge[1];
    assert!(
        (f32::midpoint(y0, y1) - centre).abs() < 0.02,
        "closed end on the centre line"
    );
    let opening = (y1 + rise1) - (y0 + rise);
    assert!((opening - HAIRPIN_OPENING).abs() < 0.07, "{opening}");
    // From after p to before f.
    let p_right = px + pg.metrics().bbox.ne.x;
    let f_left = fx + fg.metrics().bbox.sw.x;
    assert!((x0 - (p_right + HAIRPIN_GAP)).abs() < 0.01);
    assert!((x0 + length - (f_left - HAIRPIN_GAP)).abs() < 0.01);
    // The A3 under the hairpin pushed the whole chain down.
    let (_, _, bottom) = noteheads(&rows[0])[2];
    let top = centre - HAIRPIN_OPENING / 2.0;
    assert!(top >= bottom + PADDING - 0.1, "{top} vs {bottom}");
    assert!(
        glyph_top(pg, py) > 4.0 + STAFF_GAP + 0.1,
        "lower than alone"
    );
}

#[test]
fn a_hairpin_ending_at_a_bars_start_stops_before_the_barline() {
    let mut doc = Doc::filled();
    let (start, end) = (doc.point(0, 1), doc.point(1, 0));
    let cresc = doc.hairpin(start, end, CRESCENDO);
    let rows = doc.rows(&[&[0, 1]]);
    let wedge = lines(&targeting(&rows[0], cresc));
    let (x0, _, length, _) = wedge[0];
    let barline = rows[0][0].x + rows[0][0].width;
    assert!(x0 + length < barline - HAIRPIN_GAP + 0.01);
    assert!(x0 + length > barline - HAIRPIN_GAP - 0.5);
    // The bar after the row: it still ends at the row's last barline, fully open.
    let mut doc = Doc::filled();
    let (start, end) = (doc.point(0, 1), doc.point(1, 0));
    let cresc = doc.hairpin(start, end, CRESCENDO);
    let rows = doc.rows(&[&[0], &[1]]);
    let wedge = lines(&targeting(&rows[0], cresc));
    let (_, y0, _, r0) = wedge[0];
    let (_, y1, _, r1) = wedge[1];
    assert!(((y1 + r1) - (y0 + r0) - HAIRPIN_OPENING).abs() < 0.07);
    assert!(
        targeting(&rows[1], cresc).is_empty(),
        "nothing in the next row"
    );
    // With a dynamic on the next bar's first note: still before the barline, not up to the f.
    let mut doc = Doc::filled();
    let (start, end) = (doc.point(0, 1), doc.point(1, 0));
    let cresc = doc.hairpin(start, end, CRESCENDO);
    let f = doc.dynamic(end, DynamicMark::Level(DynamicLevel::F));
    let rows = doc.rows(&[&[0, 1]]);
    let (x0, _, length, _) = lines(&targeting(&rows[0], cresc))[0];
    let barline = rows[0][0].x + rows[0][0].width;
    assert!(x0 + length < barline - HAIRPIN_GAP + 0.01);
    let (_, fx, _) = glyphs(&targeting(&rows[0], f))[0];
    assert!(fx > barline, "the f stands after the barline");
}

#[test]
fn a_hairpin_over_bars_is_two_lines_per_bar_meeting_end_to_end() {
    let mut doc = Doc::filled();
    let (start, end) = (doc.point(0, 0), doc.point(2, 2));
    let dim = doc.hairpin(start, end, HairpinShape::DIMINUENDO);
    let rows = doc.rows(&[&[0, 1, 2]]);
    for (k, bar) in rows[0].iter().enumerate() {
        let here = bar.items().filter(|i| i.target() == Some(dim)).count();
        assert_eq!(here, 2, "bar {k}");
    }
    let wedge = lines(&targeting(&rows[0], dim));
    // Upper lines are the even items, lower the odd ones; each starts where the previous ended.
    for side in 0..2 {
        let mine: Vec<_> = wedge.iter().skip(side).step_by(2).collect();
        for pair in mine.windows(2) {
            let (x, y, length, rise) = *pair[0];
            let (nx, ny, _, _) = *pair[1];
            assert!((x + length - nx).abs() < 0.01, "x continuous");
            assert!((y + rise - ny).abs() < 0.01, "y continuous");
        }
    }
    // A diminuendo: open at the start, closed at the end.
    let (_, first_up, _, _) = wedge[0];
    let (_, first_down, _, _) = wedge[1];
    assert!((first_down - first_up - HAIRPIN_OPENING).abs() < 0.02);
    let (_, last_up, _, last_rise_up) = wedge[wedge.len() - 2];
    let (_, last_down, _, last_rise_down) = wedge[wedge.len() - 1];
    assert!(((last_down + last_rise_down) - (last_up + last_rise_up)).abs() < 0.07);
}

#[test]
fn a_hairpin_across_rows_is_half_open_at_the_break_and_drawn_through_a_whole_row() {
    let mut doc = Doc::filled();
    let (start, end) = (doc.point(0, 1), doc.point(2, 2));
    let cresc = doc.hairpin(start, end, CRESCENDO);
    let rows = doc.rows(&[&[0], &[1], &[2]]);
    let opening = |w: &[(f32, f32, f32, f32)], at_end: bool| {
        let (_, y0, _, r0) = w[0];
        let (_, y1, _, r1) = w[1];
        if at_end {
            (y1 + r1) - (y0 + r0)
        } else {
            y1 - y0
        }
    };
    let first = lines(&targeting(&rows[0], cresc));
    let middle = lines(&targeting(&rows[1], cresc));
    let last = lines(&targeting(&rows[2], cresc));
    assert_eq!((first.len(), middle.len(), last.len()), (2, 2, 2));
    let half = BREAK_OPENING * HAIRPIN_OPENING;
    assert!(opening(&first, false).abs() < 0.07, "closed at its start");
    assert!(
        (opening(&first, true) - half).abs() < 0.07,
        "half open at the break"
    );
    assert!(
        (opening(&last, false) - half).abs() < 0.07,
        "half open after the prefix"
    );
    assert!((opening(&last, true) - HAIRPIN_OPENING).abs() < 0.07);
    // Through the middle row: still growing.
    assert!(opening(&middle, true) > opening(&middle, false) + 0.1);
    // The next row's part starts after its prefix.
    assert!(last[0].0 >= rows[2][0].prefix_end);
}

#[test]
fn niente_puts_a_circle_at_the_closed_end() {
    let mut doc = Doc::filled();
    let (start, end) = (doc.point(0, 0), doc.point(0, 3));
    let shape = HairpinShape {
        niente: true,
        ..CRESCENDO
    };
    let cresc = doc.hairpin(start, end, shape);
    let rows = doc.rows(&[&[0]]);
    let items = targeting(&rows[0], cresc);
    let circle = glyphs(&items);
    assert_eq!(circle.len(), 1);
    assert_eq!(circle[0].0, Glyph::DynamicNienteForHairpin);
    let box_right = circle[0].1 + Glyph::DynamicNienteForHairpin.metrics().bbox.ne.x;
    let (x0, _, _, _) = lines(&items)[0];
    assert!(
        (x0 - box_right).abs() < 0.02,
        "the lines start at the circle's edge"
    );
}

/// The text glyphs of a list of items: (x, y, advance).
fn text_glyphs(items: &[Item]) -> Vec<(f32, f32, f32)> {
    items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::TextGlyph { advance, .. } => Some((i.x(), i.y(), advance)),
            _ => None,
        })
        .collect()
}

/// The dashes after a cresc. or dim.: (x, y, length).
fn dashes(items: &[Item]) -> Vec<(f32, f32, f32)> {
    items
        .iter()
        .filter(|i| i.kind() == ItemKind::HairpinDash)
        .filter_map(|i| match i.shape() {
            Shape::Line { length, .. } => Some((i.x(), i.y(), length)),
            _ => None,
        })
        .collect()
}

/// Free text (F2.19d1, choice T5): a word of dynamic letters is composed from Bravura's letters,
/// advance after advance on one baseline; any other word is set in the score's text face, on the
/// same baseline, and the letters' optical centre stands on the noteheads ("più **f**").
#[test]
fn letters_compose_free_text_and_words_use_the_text_face() {
    let mut doc = Doc::filled();
    let (first, third) = (doc.point(0, 0), doc.point(0, 2));
    let letters = doc.dynamic(
        first,
        DynamicMark::Other(OtherDynamic::new("sfffz", None).expect("text")),
    );
    let text = doc.dynamic(
        third,
        DynamicMark::Other(OtherDynamic::new("più f", None).expect("text")),
    );
    let rows = doc.rows(&[&[0, 1]]);
    let composed = glyphs(&targeting(&rows[0], letters));
    assert_eq!(
        composed.iter().map(|g| g.0).collect::<Vec<_>>(),
        [
            Glyph::DynamicSforzando,
            Glyph::DynamicForte,
            Glyph::DynamicForte,
            Glyph::DynamicForte,
            Glyph::DynamicZ
        ]
    );
    // Advance after advance, on one baseline.
    for pair in composed.windows(2) {
        let (glyph, left, baseline) = pair[0];
        assert!((left + glyph.metrics().advance - pair[1].1).abs() < 0.01);
        assert!((baseline - pair[1].2).abs() < 0.001);
    }
    let items = targeting(&rows[0], text);
    let words = text_glyphs(&items);
    let f = glyphs(&items);
    assert_eq!(words.len(), 3, "p, i, ù");
    assert_eq!(f.len(), 1);
    assert_eq!(f[0].0, Glyph::DynamicForte);
    // One baseline; the word before the letter.
    assert!(words.iter().all(|(_, y, _)| (y - f[0].2).abs() < 0.01));
    assert!(words.iter().all(|(x, _, a)| x + a <= f[0].1 + 0.01));
    // The f's optical centre on the third note.
    let heads = noteheads(&rows[0]);
    let centre = f32::midpoint(heads[2].0, heads[2].1);
    let optical = Glyph::DynamicForte
        .metrics()
        .anchor(Anchor::OpticalCenter)
        .expect("anchor")
        .x;
    assert!((f[0].1 + optical - centre).abs() < 0.01);
}

/// A free text without dynamic letters starts at the noteheads' left edge (choice T5).
#[test]
fn words_alone_start_at_the_notehead() {
    let mut doc = Doc::filled();
    let at = doc.point(0, 1);
    let target = doc.dynamic(
        at,
        DynamicMark::Other(OtherDynamic::new("dolce", None).expect("text")),
    );
    let rows = doc.rows(&[&[0]]);
    let words = text_glyphs(&targeting(&rows[0], target));
    assert_eq!(words.len(), 5);
    let heads = noteheads(&rows[0]);
    assert!(
        (words[0].0 - heads[1].0).abs() < 0.01,
        "{} {}",
        words[0].0,
        heads[1].0
    );
}

/// A hairpin written as text (choice T4): cresc. (dim. for a diminuendo) where the wedge would
/// start, then dashes on the chain's centre line from `WORD_GAP` after the word to where the wedge
/// would end; across a row break the next row has dashes only.
#[test]
fn text_hairpins_are_a_word_and_dashes() {
    let mut doc = Doc::filled();
    let (from, to) = (doc.point(0, 0), doc.point(0, 3));
    let cresc = doc.hairpin(
        from,
        to,
        HairpinShape {
            style: HairpinStyle::Text,
            ..CRESCENDO
        },
    );
    let (from, to) = (doc.point(1, 1), doc.point(3, 2));
    let dim = doc.hairpin(
        from,
        to,
        HairpinShape {
            kind: orchestra_core_model::HairpinKind::Diminuendo,
            style: HairpinStyle::Text,
            niente: false,
        },
    );
    let rows = doc.rows(&[&[0, 1], &[2, 3]]);
    let items = targeting(&rows[0], cresc);
    let word = text_glyphs(&items);
    assert_eq!(word.len(), 6, "c r e s c .");
    let line = dashes(&items);
    assert!(line.len() >= 2, "{}", line.len());
    let word_end = word.last().map(|(x, _, a)| x + a).expect("glyphs");
    // The stored advances are rounded to 1/16 of a staff space: up to 1/32 off per glyph's end.
    assert!(
        line[0].0 >= word_end + WORD_GAP - 0.05,
        "{} {word_end}",
        line[0].0
    );
    assert!(
        line.iter()
            .all(|(_, y, l)| (y - line[0].1).abs() < 0.01 && *l <= TEXT_DASH + 0.01)
    );
    // The line runs above the baseline, through the letters' middle.
    assert!(line[0].1 < word[0].1);
    let heads = noteheads(&rows[0]);
    let last_dash_end = line.last().map(|(x, _, l)| x + l).expect("dashes");
    assert!(
        last_dash_end <= heads[3].0,
        "{last_dash_end} {}",
        heads[3].0
    );
    // The diminuendo: "dim." in the first row, dashes only in the second.
    let first = targeting(&rows[0], dim);
    assert_eq!(text_glyphs(&first).len(), 4, "d i m .");
    let second = targeting(&rows[1], dim);
    assert_eq!(text_glyphs(&second).len(), 0);
    assert_ne!(dashes(&second), []);
}

#[test]
fn a_dynamic_between_notes_is_placed_by_time() {
    // Two half notes; a dynamic on the second quarter stands halfway between them.
    let mut doc = Doc::new();
    for (k, offset) in [(0, 0), (1, 2)] {
        let at = Placement::new(doc.voice, doc.bars[0], d(offset, 4));
        let _ = k;
        doc.builder
            .add_chord(
                at,
                NoteValue::plain(BaseValue::Half),
                &[natural(Step::G, 4)],
            )
            .expect("note");
    }
    let at = doc.point(0, 1);
    let p = doc.dynamic(at, DynamicMark::Level(DynamicLevel::P));
    let rows = doc.rows(&[&[0]]);
    let heads: Vec<(f32, f32, f32)> = rows[0]
        .iter()
        .flat_map(|bar| bar.items().map(move |i| i.moved(bar.x, 0.0)))
        .filter(|i| matches!(i.shape(), Shape::Glyph(Glyph::NoteheadHalf)))
        .map(|i| {
            let (l, _, r, b) = i.bounds();
            (l, r, b)
        })
        .collect();
    let (glyph, x, _) = glyphs(&targeting(&rows[0], p))[0];
    let centre = x + glyph
        .metrics()
        .anchor(Anchor::OpticalCenter)
        .expect("anchor")
        .x;
    let first = f32::midpoint(heads[0].0, heads[0].1);
    let second = f32::midpoint(heads[1].0, heads[1].1);
    let expected = f32::midpoint(first, second);
    assert!((centre - expected).abs() < 0.15, "{centre} vs {expected}");
}

#[test]
fn a_dynamic_under_a_slur_below_clears_its_curve() {
    // Stems up under a slur: the slur is below the notes. A dynamic under its middle goes below
    // the slur's curve.
    let mut doc = Doc::new();
    let events = doc.quarters(
        0,
        [
            natural(Step::E, 4),
            natural(Step::F, 4),
            natural(Step::G, 4),
            natural(Step::F, 4),
        ],
    );
    doc.builder
        .add_slur(events[0], events[3], SlurPlacement::Below)
        .expect("slur");
    let at = doc.point(0, 2);
    let p = doc.dynamic(at, DynamicMark::Level(DynamicLevel::P));
    let rows = doc.rows(&[&[0]]);
    let peak = rows[0]
        .iter()
        .flat_map(|b| b.items().map(move |i| i.moved(b.x, 0.0)))
        .find(|i| i.kind() == ItemKind::SlurPeak)
        .expect("a slur");
    let (glyph, _, y) = glyphs(&targeting(&rows[0], p))[0];
    assert!(
        glyph_top(glyph, y) >= peak.y() + PADDING - 0.01,
        "{} under the slur's lowest point {}",
        glyph_top(glyph, y),
        peak.y()
    );
}

/// Expressions are free-text dynamics (ADR-0024 §15, F2.19d2): "espress." alone, without a level,
/// is set in the text face from the noteheads' left edge, with no Bravura glyph; "p dolce" draws
/// the p from Bravura, its optical centre on the notes, and "dolce" after it on the same baseline.
#[test]
fn expressions_are_free_text_dynamics() {
    let mut doc = Doc::filled();
    let (first, third) = (doc.point(0, 0), doc.point(0, 2));
    let espress = doc.dynamic(
        first,
        DynamicMark::Other(OtherDynamic::new("espress.", None).expect("text")),
    );
    let p_dolce = doc.dynamic(
        third,
        DynamicMark::Other(OtherDynamic::new("p dolce", Some(DynamicLevel::P)).expect("text")),
    );
    let rows = doc.rows(&[&[0, 1]]);
    let heads = noteheads(&rows[0]);
    // "espress.": eight glyphs of the text face, none of Bravura, from the first note's left edge.
    let alone = targeting(&rows[0], espress);
    assert_eq!(glyphs(&alone), []);
    let words = text_glyphs(&alone);
    assert_eq!(words.len(), 8, "e s p r e s s .");
    assert!((words[0].0 - heads[0].0).abs() < 0.01);
    // "p dolce": the p first, centred on the third note, then the word on its baseline.
    let both = targeting(&rows[0], p_dolce);
    let p = glyphs(&both);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].0, Glyph::DynamicPiano);
    let optical = Glyph::DynamicPiano
        .metrics()
        .anchor(Anchor::OpticalCenter)
        .expect("anchor")
        .x;
    let centre = f32::midpoint(heads[2].0, heads[2].1);
    assert!((p[0].1 + optical - centre).abs() < 0.01);
    let dolce = text_glyphs(&both);
    assert_eq!(dolce.len(), 5);
    assert!(
        dolce
            .iter()
            .all(|(x, y, _)| *x > p[0].1 && (y - p[0].2).abs() < 0.01)
    );
}
