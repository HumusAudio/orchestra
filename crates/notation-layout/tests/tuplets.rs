// SPDX-License-Identifier: GPL-3.0-or-later

//! Tuplet numbers and brackets (step F2.19a2) against the rules chosen by the owner: on the side
//! most stems point to, beyond the staff and everything across the group; `Auto` hides the bracket
//! when one beam joins exactly the tuplet's notes; a tuplet across a barline shows its number
//! without a bracket (until F2.19b); nested tuplets stack outwards. Each test engraves a short
//! document and places its bars in a row, then reads the tuplet's items.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, Interval, Key, Metronome, Mode,
    NoteValue, Pitch, Placement, RestValue, StaffId, Step, TempoMark, Tuplet, TupletBracket,
    TupletDisplay, TupletId, TupletNumber, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PrefixGaps, place};
use orchestra_notation_layout::smufl::Glyph;
use orchestra_notation_layout::tuplet::TUPLET_PADDING;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn natural(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A one-staff document in 4/4 being built.
struct Doc {
    /// The builder.
    builder: DocumentBuilder,
    /// The only voice.
    voice: VoiceId,
    /// The only staff.
    staff: StaffId,
    /// Its bars.
    bars: Vec<BarId>,
}

impl Doc {
    /// `bars` empty bars of 4/4 in C major for one treble staff.
    fn new(bars: usize) -> Self {
        let meter = Meter::new(&[4], 4).expect("4/4");
        let map = MeterMap::new(MeterChange::new(meter)).expect("map");
        let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
        let mut builder = DocumentBuilder::new(
            map,
            TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
            Key::traditional(0, Mode::Major).expect("key"),
        )
        .expect("builder");
        let bars = (0..bars).map(|_| builder.add_bar().expect("bar")).collect();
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

    /// A tuplet `actual`:`normal` of eighths with `display`, nested in `parent`.
    fn tuplet(
        &mut self,
        actual: u8,
        normal: u8,
        display: TupletDisplay,
        parent: Option<TupletId>,
    ) -> TupletId {
        let tuplet = Tuplet::new(actual, normal, NoteValue::plain(BaseValue::Eighth))
            .expect("tuplet")
            .with_display(display);
        self.builder
            .add_tuplet(self.voice, tuplet, parent)
            .expect("add tuplet")
    }

    /// A note (or a rest without pitch) of `value` in bar `bar` at `offset`, in `tuplet`.
    fn note(
        &mut self,
        bar: usize,
        offset: Duration,
        value: BaseValue,
        pitch: Option<Pitch>,
        tuplet: Option<TupletId>,
    ) {
        let mut at = Placement::new(self.voice, self.bars[bar], offset);
        if let Some(t) = tuplet {
            at = at.in_tuplet(t);
        }
        match pitch {
            Some(p) => {
                self.builder
                    .add_chord(at, NoteValue::plain(value), &[p])
                    .expect("chord");
            }
            None => {
                self.builder
                    .add_rest(at, RestValue::Value(NoteValue::plain(value)))
                    .expect("rest");
            }
        }
    }

    /// Builds the document and places every bar in one row; returns each bar's items.
    fn row(self) -> Vec<Vec<Item>> {
        let bars: Vec<usize> = (0..self.bars.len()).collect();
        self.rows(&[&bars]).into_iter().next().unwrap_or_default()
    }

    /// Builds the document and places the given bars as rows (each a list of bar indices);
    /// returns each row's bars' items.
    fn rows(self, rows: &[&[usize]]) -> Vec<Vec<Vec<Item>>> {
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
            .enumerate()
            .map(|(b, c)| {
                let index = BarIndex::new(u32::try_from(b).expect("small"));
                BarColumns::build(
                    &[c],
                    doc.meter_map().bar_length(index).expect("length"),
                    SpacingRule::default(),
                )
            })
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
                .into_iter()
                .map(|mut bar| bar.staves.swap_remove(0))
                .collect()
            })
            .collect()
    }
}

/// The display of a tuplet.
const fn display(bracket: TupletBracket, number: TupletNumber) -> TupletDisplay {
    TupletDisplay { bracket, number }
}

/// The tuplet digits drawn in a bar, left to right, with their y.
fn numbers(items: &[Item]) -> Vec<(Glyph, f32)> {
    let mut out: Vec<(Glyph, f32, f32)> = items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) if g.name().starts_with("tuplet") => Some((g, i.x(), i.y())),
            _ => None,
        })
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out.into_iter().map(|(g, _, y)| (g, y)).collect()
}

/// The bracket lines drawn in a bar.
fn brackets(items: &[Item]) -> Vec<Item> {
    items
        .iter()
        .filter(|i| {
            matches!(
                i.kind(),
                ItemKind::BracketHorizontal | ItemKind::BracketVertical
            )
        })
        .copied()
        .collect()
}

/// A triplet of eighths at the start of bar 0 with `pitch`, then a dotted half to fill the bar.
fn triplet_of(pitch: Pitch, rest_in_middle: bool, look: TupletDisplay) -> Vec<Vec<Item>> {
    let mut doc = Doc::new(1);
    let t = doc.tuplet(3, 2, look, None);
    for k in 0..3 {
        let p = if rest_in_middle && k == 1 {
            None
        } else {
            Some(pitch)
        };
        doc.note(0, d(k, 12), BaseValue::Eighth, p, Some(t));
    }
    doc.note(0, d(1, 4), BaseValue::Half, Some(natural(Step::A, 4)), None);
    doc.note(
        0,
        d(3, 4),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        None,
    );
    doc.row()
}

#[test]
fn a_beamed_triplet_shows_its_number_and_hides_its_bracket() {
    // Three eighths under one beam: `Auto` hides the bracket, the beam shows the group.
    let row = triplet_of(
        natural(Step::E, 4),
        false,
        display(TupletBracket::Auto, TupletNumber::Actual),
    );
    let bar = &row[0];
    assert_eq!(
        numbers(bar).iter().map(|(g, _)| *g).collect::<Vec<_>>(),
        vec![Glyph::Tuplet3]
    );
    assert_eq!(brackets(bar), Vec::<Item>::new());
}

#[test]
fn a_triplet_with_a_rest_shows_its_bracket() {
    // A rest breaks the beam: `Auto` shows the bracket, two pieces around the number and two
    // hooks.
    let row = triplet_of(
        natural(Step::E, 4),
        true,
        display(TupletBracket::Auto, TupletNumber::Actual),
    );
    let lines = brackets(&row[0]);
    let horizontal = lines
        .iter()
        .filter(|i| i.kind() == ItemKind::BracketHorizontal)
        .count();
    let hooks = lines
        .iter()
        .filter(|i| i.kind() == ItemKind::BracketVertical)
        .count();
    assert_eq!((horizontal, hooks), (2, 2));
}

#[test]
fn the_number_goes_on_the_stems_side_beyond_the_staff_and_the_beam() {
    // Low notes stem up: the number is above, clear of the staff's top line and of the beam.
    let row = triplet_of(
        natural(Step::E, 4),
        false,
        display(TupletBracket::Auto, TupletNumber::Actual),
    );
    let bar = &row[0];
    let (glyph, y) = numbers(bar)[0];
    let bottom = y - glyph.metrics().bbox.sw.y;
    // The beam's top, or the staff's top line if the beam stays inside the staff.
    let clear_of = bar
        .iter()
        .filter(|i| i.kind() == ItemKind::Beam)
        .map(|i| i.bounds().1)
        .fold(0.0f32, f32::min);
    assert!(
        bottom <= clear_of - TUPLET_PADDING + 1e-2,
        "{bottom} vs {clear_of}"
    );
    // High notes stem down: the number goes below the staff (y > 4).
    let row = triplet_of(
        natural(Step::A, 5),
        false,
        display(TupletBracket::Auto, TupletNumber::Actual),
    );
    let (glyph, y) = numbers(&row[0])[0];
    let top = y - glyph.metrics().bbox.ne.y;
    assert!(top >= 4.0 + TUPLET_PADDING - 1e-2, "top {top}");
}

#[test]
fn a_ratio_writes_both_numbers_and_a_hidden_number_writes_none() {
    let row = triplet_of(
        natural(Step::E, 4),
        false,
        display(TupletBracket::Shown, TupletNumber::Ratio),
    );
    let glyphs: Vec<Glyph> = numbers(&row[0]).iter().map(|(g, _)| *g).collect();
    assert_eq!(
        glyphs,
        vec![Glyph::Tuplet3, Glyph::TupletColon, Glyph::Tuplet2]
    );
    // `Shown` draws the bracket although a beam joins exactly the notes.
    assert_ne!(brackets(&row[0]), Vec::<Item>::new());
    let row = triplet_of(
        natural(Step::E, 4),
        true,
        display(TupletBracket::Auto, TupletNumber::Hidden),
    );
    assert_eq!(numbers(&row[0]), Vec::<(Glyph, f32)>::new());
    // Without a number, the bracket is one piece.
    let horizontal = brackets(&row[0])
        .iter()
        .filter(|i| i.kind() == ItemKind::BracketHorizontal)
        .count();
    assert_eq!(horizontal, 1);
}

#[test]
fn a_nested_tuplet_stands_nearer_the_notes_than_its_parent() {
    // A 3:2 of quarters holding, as its first third, a 3:2 of eighths (sixths of a beat): the
    // inner number is nearer the notes (lower, above stems up) than the outer one.
    let mut doc = Doc::new(1);
    let outer_look = display(TupletBracket::Shown, TupletNumber::Actual);
    let quarter = NoteValue::plain(BaseValue::Quarter);
    let outer = Tuplet::new(3, 2, quarter)
        .expect("tuplet")
        .with_display(outer_look);
    let voice = doc.voice;
    let outer = doc
        .builder
        .add_tuplet(voice, outer, None)
        .expect("outer tuplet");
    let inner = doc.tuplet(
        3,
        2,
        display(TupletBracket::Shown, TupletNumber::Actual),
        Some(outer),
    );
    // The inner triplet's eighths: 1/8 × 2/3 × 2/3 = 1/18 each, filling the outer's first third.
    for k in 0..3 {
        doc.note(
            0,
            d(k, 18),
            BaseValue::Eighth,
            Some(natural(Step::E, 4)),
            Some(inner),
        );
    }
    // The outer's other two thirds: two quarters of 1/6 each.
    doc.note(
        0,
        d(1, 6),
        BaseValue::Quarter,
        Some(natural(Step::E, 4)),
        Some(outer),
    );
    doc.note(
        0,
        d(2, 6),
        BaseValue::Quarter,
        Some(natural(Step::E, 4)),
        Some(outer),
    );
    doc.note(0, d(1, 2), BaseValue::Half, Some(natural(Step::A, 4)), None);
    let row = doc.row();
    let ys: Vec<f32> = numbers(&row[0]).iter().map(|(_, y)| *y).collect();
    assert_eq!(ys.len(), 2, "two numbers");
    // Left to right: the inner one (over the first third) then the outer one (centred); the
    // outer is higher (smaller y).
    assert!(ys[1] < ys[0], "outer {} above inner {}", ys[1], ys[0]);
}

#[test]
fn a_tuplet_across_a_barline_has_one_bracket_and_one_number() {
    // A 3:2 of quarters starting on beat 4 of bar 0: its first third in bar 0, the rest in bar 1
    // (ADR-0024 X2). In one row: one bracket from its first note to its last, across the barline,
    // with one number (F2.19b2, ADR-0056 R22).
    let mut doc = Doc::new(2);
    let voice = doc.voice;
    let t = Tuplet::new(3, 2, NoteValue::plain(BaseValue::Quarter))
        .expect("tuplet")
        .with_display(display(TupletBracket::Shown, TupletNumber::Actual));
    let t = doc.builder.add_tuplet(voice, t, None).expect("tuplet");
    doc.note(0, d(0, 1), BaseValue::Half, Some(natural(Step::A, 4)), None);
    doc.note(
        0,
        d(1, 2),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        None,
    );
    // The tuplet's first quarter (1/6 long) on beat 4 of bar 0, its other two at the start of
    // bar 1: one tuplet with members on both sides of the barline.
    doc.note(
        0,
        d(3, 4),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        Some(t),
    );
    doc.note(
        1,
        d(0, 1),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        Some(t),
    );
    doc.note(
        1,
        d(1, 6),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        Some(t),
    );
    let row = doc.row();
    let numbers_total: usize = row.iter().map(|bar| numbers(bar).len()).sum();
    assert_eq!(numbers_total, 1, "one number for the whole tuplet");
    let lines = brackets(&row[0]);
    let hooks = lines
        .iter()
        .filter(|i| i.kind() == ItemKind::BracketVertical)
        .count();
    assert_eq!(hooks, 2, "hooks at both ends");
    // The bracket reaches into bar 1: its right end is beyond bar 0's barline.
    let right = lines.iter().map(|i| i.bounds().2).fold(f32::MIN, f32::max);
    let barline = row[0]
        .iter()
        .filter(|i| i.kind() == ItemKind::ThinBarline)
        .map(Item::x)
        .fold(f32::MIN, f32::max);
    assert!(right > barline, "{right} vs the barline at {barline}");
    assert_eq!(brackets(&row[1]), Vec::<Item>::new());
}

#[test]
fn a_tuplet_split_by_a_row_end_is_open_there() {
    // The same tuplet with its two bars in two rows: the first row's piece has its number and a
    // hook on the left only (open towards the row's end); the second row's piece has no number
    // and a hook on the right only.
    let mut doc = Doc::new(2);
    let voice = doc.voice;
    let t = Tuplet::new(3, 2, NoteValue::plain(BaseValue::Quarter))
        .expect("tuplet")
        .with_display(display(TupletBracket::Shown, TupletNumber::Actual));
    let t = doc.builder.add_tuplet(voice, t, None).expect("tuplet");
    doc.note(0, d(0, 1), BaseValue::Half, Some(natural(Step::A, 4)), None);
    doc.note(
        0,
        d(1, 2),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        None,
    );
    doc.note(
        0,
        d(3, 4),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        Some(t),
    );
    doc.note(
        1,
        d(0, 1),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        Some(t),
    );
    doc.note(
        1,
        d(1, 6),
        BaseValue::Quarter,
        Some(natural(Step::A, 4)),
        Some(t),
    );
    let rows = doc.rows(&[&[0], &[1]]);
    let hooks = |bar: &[Item]| -> Vec<f32> {
        brackets(bar)
            .iter()
            .filter(|i| i.kind() == ItemKind::BracketVertical)
            .map(Item::x)
            .collect()
    };
    let (first, second) = (&rows[0][0], &rows[1][0]);
    assert_eq!(numbers(first).len(), 1);
    assert_eq!(hooks(first).len(), 1, "open on the right");
    assert_eq!(numbers(second).len(), 0, "the number is on the first piece");
    assert_eq!(hooks(second).len(), 1, "open on the left");
}
