// SPDX-License-Identifier: GPL-3.0-or-later

//! The S1 cell (F2.18a) against the engraving rules v0 (ADR-0056, decisions S3–S9), on small
//! documents built for each rule. Every expectation is written out by hand from the rule, so a
//! changed rule shows up here as a changed table.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]
#![expect(
    clippy::float_cmp,
    reason = "item coordinates are whole multiples of 1/256 staff space: exact comparison is meant"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, Interval, Key, Metronome, Mode,
    NoteValue, Pitch, Placement, RestValue, StaffId, Step, TempoMark, Tie, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::item::{ItemKind, Shape};
use orchestra_notation_layout::smufl::Glyph;

/// A whole-note fraction as a duration.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A pitch: step, alteration in semitones, octave.
fn p(step: Step, semitones: i64, octave: i8) -> Pitch {
    Pitch::new(
        step,
        Alteration::chromatic(semitones).expect("valid"),
        octave,
    )
}

/// A one-instrument document of `bars` bars in `numerator`/`denominator`, key with `fifths`,
/// written-to-sounding `transposition`. Returns the builder's pieces to fill.
struct Doc {
    builder: DocumentBuilder,
    voice: VoiceId,
    staff: StaffId,
    bars: Vec<BarId>,
}

fn doc(numerator: u8, denominator: u16, fifths: i8, transposition: Interval) -> Doc {
    let meter = Meter::new(&[numerator], denominator).expect("valid meter");
    let map = MeterMap::new(MeterChange::new(meter)).expect("valid map");
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
    let mut builder = DocumentBuilder::new(
        map,
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
        Key::traditional(fifths, Mode::Major).expect("key"),
    )
    .expect("builder");
    let bars = (0..2).map(|_| builder.add_bar().expect("bar")).collect();
    let track = builder
        .add_instrument_track("Instrument", transposition, &[Clef::TREBLE])
        .expect("track");
    let instrument = builder.document().track(track).expect("track").instrument();
    let voice = instrument.voices().first().expect("a voice").id();
    let staff = instrument.staves().first().expect("a staff").id();
    Doc {
        builder,
        voice,
        staff,
        bars,
    }
}

/// No transposition.
fn unison() -> Interval {
    Interval::new(0, Rational::ZERO)
}

impl Doc {
    /// Adds a chord of `value` at `offset` of bar `bar`.
    fn chord(
        &mut self,
        bar: usize,
        offset: Duration,
        value: BaseValue,
        dots: u8,
        pitches: &[Pitch],
    ) -> Vec<orchestra_core_model::NoteId> {
        let at = Placement::new(self.voice, self.bars[bar], offset);
        self.builder
            .add_chord(at, NoteValue::new(value, dots).expect("value"), pitches)
            .expect("chord")
            .notes
    }

    /// Adds a rest.
    fn rest(&mut self, bar: usize, offset: Duration, value: RestValue) {
        let at = Placement::new(self.voice, self.bars[bar], offset);
        self.builder.add_rest(at, value).expect("rest");
    }

    /// Builds the document and engraves bars 0 and 1 (bar 1 with bar 0 as its previous cell).
    fn engrave(self, options: Options) -> (Document, Cell, Cell) {
        let staff = self.staff;
        let doc = self.builder.build().expect("valid document");
        let c0 = cell::context(&doc, staff, BarIndex::new(0), None, options).expect("context");
        let first = cell::engrave(&doc, staff, BarIndex::new(0), c0, options);
        let c1 =
            cell::context(&doc, staff, BarIndex::new(1), Some(&first), options).expect("context");
        let second = cell::engrave(&doc, staff, BarIndex::new(1), c1, options);
        (doc, first, second)
    }
}

/// The glyphs of a cell, in item order.
fn glyphs(cell: &Cell) -> Vec<(Glyph, f32, f32)> {
    cell.items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Glyph(g) => Some((g, i.x(), i.y())),
            Shape::GlyphUpwards(_)
            | Shape::Line { .. }
            | Shape::Beam { .. }
            | Shape::Tie { .. } => None,
        })
        .collect()
}

/// The stems of a cell: (x, top, length).
fn stems(cell: &Cell) -> Vec<(f32, f32, f32)> {
    cell.items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Line {
                kind: ItemKind::Stem,
                length,
            } => Some((i.x(), i.y(), length)),
            _ => None,
        })
        .collect()
}

#[test]
fn stems_point_away_from_the_middle_line_and_down_on_it() {
    let mut t = doc(4, 4, 0, unison());
    // A4 below the middle line, B4 on it, C5 above it, then a quarter rest.
    t.chord(0, d(0, 1), BaseValue::Quarter, 0, &[p(Step::A, 0, 4)]);
    t.chord(0, d(1, 4), BaseValue::Quarter, 0, &[p(Step::B, 0, 4)]);
    t.chord(0, d(2, 4), BaseValue::Quarter, 0, &[p(Step::C, 0, 5)]);
    t.rest(
        0,
        d(3, 4),
        RestValue::Value(NoteValue::plain(BaseValue::Quarter)),
    );
    let (_, c, _) = t.engrave(Options::default());
    let s = stems(&c);
    assert_eq!(s.len(), 3);
    // A4 (y = 2.5): up, so the stem's top is above the notehead: 2.5 − 3.5 = −1.
    assert_eq!(s[0].1, -1.0);
    // B4 (y = 2): down, from the notehead to 2 + 3.5 = 5.5.
    assert!(s[1].1 > 2.0 && (s[1].1 + s[1].2 - 5.5).abs() < 0.01);
    // C5 (y = 1.5): down.
    assert!(s[2].1 > 1.5);
    // Four columns, one per offset, and the shortest duration of each is a quarter.
    assert_eq!(c.columns.len(), 4);
    assert!(c.spans.iter().all(|span| span.length == d(1, 4)));
}

#[test]
fn stems_reach_the_middle_line_from_ledger_lines() {
    let mut t = doc(4, 4, 0, unison());
    // C6 (two ledger lines above): stem down to at least the middle line.
    t.chord(0, d(0, 1), BaseValue::Whole, 0, &[p(Step::C, 0, 4)]);
    t.chord(1, d(0, 1), BaseValue::Half, 0, &[p(Step::C, 0, 6)]);
    t.chord(1, d(1, 2), BaseValue::Half, 0, &[p(Step::C, 0, 4)]);
    let (_, first, second) = t.engrave(Options::default());
    // C4 (y = 5): one ledger line at y = 5, no stem on a whole note.
    let ledgers: Vec<f32> = first
        .items
        .iter()
        .filter(|i| i.kind() == ItemKind::LedgerLine)
        .map(orchestra_notation_layout::item::Item::y)
        .collect();
    assert_eq!(ledgers, [5.0]);
    assert_eq!(stems(&first).len(), 0);
    // C6 (y = −2): ledger lines at y = −1 and −2; the stem goes down to the middle line (2).
    let s = stems(&second);
    let (_, top, length) = s[0];
    assert!(
        (top + length - 2.0).abs() < 0.01,
        "stem ends at {}",
        top + length
    );
}

#[test]
fn accidentals_follow_the_state_of_the_bar() {
    let mut t = doc(4, 4, 1, unison()); // G major: F sharp in the key
    // F♯4 (no sign), F♮4 (natural), F♮4 again (no sign), F♯4 (sharp again).
    t.chord(0, d(0, 1), BaseValue::Quarter, 0, &[p(Step::F, 1, 4)]);
    t.chord(0, d(1, 4), BaseValue::Quarter, 0, &[p(Step::F, 0, 4)]);
    t.chord(0, d(2, 4), BaseValue::Quarter, 0, &[p(Step::F, 0, 4)]);
    t.chord(0, d(3, 4), BaseValue::Quarter, 0, &[p(Step::F, 1, 4)]);
    let (_, c, _) = t.engrave(Options::default());
    let accidentals: Vec<Glyph> = glyphs(&c)
        .into_iter()
        .map(|(g, _, _)| g)
        .filter(|g| matches!(g, Glyph::AccidentalNatural | Glyph::AccidentalSharp))
        .collect();
    assert_eq!(
        accidentals,
        [Glyph::AccidentalNatural, Glyph::AccidentalSharp]
    );
}

#[test]
fn a_tie_carries_its_accidental_into_the_next_bar() {
    let mut t = doc(4, 4, 0, unison());
    let first = t.chord(0, d(0, 1), BaseValue::Whole, 0, &[p(Step::C, 1, 5)]);
    let second = t.chord(1, d(0, 1), BaseValue::Whole, 0, &[p(Step::C, 1, 5)]);
    t.builder
        .set_tie(first[0], Tie::To(second[0]))
        .expect("tie");
    let (_, a, b) = t.engrave(Options::default());
    let sharps = |c: &Cell| {
        glyphs(c)
            .iter()
            .filter(|(g, _, _)| *g == Glyph::AccidentalSharp)
            .count()
    };
    assert_eq!(sharps(&a), 1);
    assert_eq!(a.carried_out.len(), 1);
    assert_eq!(sharps(&b), 0, "the tied C♯ needs no new sharp");
}

#[test]
fn a_second_moves_one_notehead_to_the_other_side_of_the_stem() {
    let mut t = doc(4, 4, 0, unison());
    // C5 + D5, both above the middle line: stem down; the lower note moves left of the stem.
    t.chord(
        0,
        d(0, 1),
        BaseValue::Whole,
        0,
        &[p(Step::C, 0, 5), p(Step::D, 0, 5)],
    );
    t.chord(
        1,
        d(0, 1),
        BaseValue::Half,
        0,
        &[p(Step::C, 0, 5), p(Step::D, 0, 5)],
    );
    t.chord(
        1,
        d(1, 2),
        BaseValue::Half,
        0,
        &[p(Step::E, 0, 4), p(Step::F, 0, 4)],
    );
    let (_, _, c) = t.engrave(Options::default());
    let heads: Vec<(f32, f32)> = glyphs(&c)
        .into_iter()
        .filter(|(g, _, _)| *g == Glyph::NoteheadHalf)
        .map(|(_, x, y)| (x, y))
        .collect();
    // Stem down: D5 (y = 1) stays, C5 (y = 1.5) moves left.
    assert!(heads.iter().any(|&(x, y)| y == 1.0 && x == 0.0));
    assert!(heads.iter().any(|&(x, y)| y == 1.5 && x < 0.0));
    // Stem up (E4, F4 below the middle line): E4 stays, F4 moves right.
    assert!(heads.iter().any(|&(x, y)| y == 4.0 && x == 0.0));
    assert!(heads.iter().any(|&(x, y)| y == 3.5 && x > 0.0));
    // The column of the moved-left chord needs room on the left.
    assert!(c.columns[0].left > 0.0);
}

#[test]
fn eighths_are_beamed_by_beat_and_by_half_bar_in_four_four() {
    let eighths = |numerator: u8, denominator: u16, count: i64| {
        let mut t = doc(numerator, denominator, 0, unison());
        for k in 0..count {
            t.chord(0, d(k, 8), BaseValue::Eighth, 0, &[p(Step::G, 0, 4)]);
        }
        t.engrave(Options::default()).1
    };
    let sizes = |c: &Cell| c.beams.iter().map(|b| b.stems.len()).collect::<Vec<_>>();
    // 4/4: two half bars of four.
    assert_eq!(sizes(&eighths(4, 4, 8)), [4, 4]);
    // 3/4: three beats of two.
    assert_eq!(sizes(&eighths(3, 4, 6)), [2, 2, 2]);
    // 6/8: two dotted-quarter beats of three (ADR-0019's default grouping).
    assert_eq!(sizes(&eighths(6, 8, 6)), [3, 3]);
    // Beamed chords have no flags.
    assert!(
        !glyphs(&eighths(4, 4, 8))
            .iter()
            .any(|(g, _, _)| *g == Glyph::Flag8thUp)
    );
}

#[test]
fn a_lone_eighth_has_a_flag() {
    let mut t = doc(4, 4, 0, unison());
    t.chord(0, d(0, 1), BaseValue::Eighth, 0, &[p(Step::G, 0, 4)]);
    t.rest(
        0,
        d(1, 8),
        RestValue::Value(NoteValue::plain(BaseValue::Eighth)),
    );
    let (_, c, _) = t.engrave(Options::default());
    assert_eq!(c.beams.len(), 0);
    assert!(glyphs(&c).iter().any(|(g, _, _)| *g == Glyph::Flag8thUp));
}

#[test]
fn rests_and_dots_sit_where_engravers_put_them() {
    let mut t = doc(4, 4, 0, unison());
    t.rest(
        0,
        d(0, 1),
        RestValue::Value(NoteValue::plain(BaseValue::Half)),
    );
    // A dotted quarter on E4 (bottom line): its dot in the first space (y = 3.5).
    t.chord(0, d(1, 2), BaseValue::Quarter, 1, &[p(Step::E, 0, 4)]);
    t.rest(
        0,
        d(7, 8),
        RestValue::Value(NoteValue::plain(BaseValue::Eighth)),
    );
    t.rest(1, d(0, 1), RestValue::WholeBar);
    let (_, a, b) = t.engrave(Options::default());
    let g = glyphs(&a);
    assert!(g.contains(&(Glyph::RestHalf, 0.0, 2.0)));
    assert!(
        g.iter()
            .any(|(gl, _, y)| *gl == Glyph::AugmentationDot && *y == 3.5)
    );
    // The whole-bar rest hangs from the fourth line, in a column S2 will centre.
    assert!(glyphs(&b).contains(&(Glyph::RestWhole, 0.0, 1.0)));
    assert!(b.columns[0].centred);
}

#[test]
fn a_transposing_instrument_shows_written_pitches_by_default() {
    // B♭ clarinet: sounds a major second lower than written.
    let clarinet = Interval::new(-1, Rational::from_integer(-2).expect("-2"));
    let mut t = doc(4, 4, 0, clarinet);
    // Concert B♭4 is written C5 (y = 1.5), in D major's written key (no sign on C).
    t.chord(0, d(0, 1), BaseValue::Whole, 0, &[p(Step::B, -1, 4)]);
    t.chord(1, d(0, 1), BaseValue::Whole, 0, &[p(Step::B, -1, 4)]);
    let (_, written, _) = t.engrave(Options::default());
    let heads = |c: &Cell| {
        glyphs(c)
            .into_iter()
            .filter(|(g, _, _)| *g == Glyph::NoteheadWhole)
            .map(|(_, _, y)| y)
            .collect::<Vec<_>>()
    };
    assert_eq!(heads(&written), [1.5]);
    assert!(
        !glyphs(&written)
            .iter()
            .any(|(g, _, _)| *g == Glyph::AccidentalFlat),
        "written C5 has no flat"
    );
    // At concert pitch: B♭4 on the middle line, with a flat (C major).
    let mut t = doc(4, 4, 0, clarinet);
    t.chord(0, d(0, 1), BaseValue::Whole, 0, &[p(Step::B, -1, 4)]);
    t.chord(1, d(0, 1), BaseValue::Whole, 0, &[p(Step::B, -1, 4)]);
    let (_, concert, _) = t.engrave(Options {
        concert_pitch: true,
    });
    assert_eq!(heads(&concert), [2.0]);
    assert!(
        glyphs(&concert)
            .iter()
            .any(|(g, _, _)| *g == Glyph::AccidentalFlat)
    );
}
