// SPDX-License-Identifier: GPL-3.0-or-later

//! S2 (F2.18b1): springs from Gourlay's rule, rods across staves, the space–force function, on
//! small documents of one or two instruments built for each case.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BaseValue, Clef, Document, DocumentBuilder, Interval, Key, Metronome, Mode,
    NoteValue, Pitch, Placement, RestValue, StaffId, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule, space};

/// A whole-note fraction.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn p(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// One bar of 4/4, C major, `instruments` treble instruments; returns the builder, the voices and
/// the staves.
fn setup(
    instruments: usize,
) -> (
    DocumentBuilder,
    Vec<VoiceId>,
    Vec<StaffId>,
    orchestra_core_model::BarId,
) {
    let meter = Meter::new(&[4], 4).expect("4/4");
    let map = MeterMap::new(MeterChange::new(meter)).expect("map");
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
    let mut b = DocumentBuilder::new(
        map,
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
        Key::traditional(0, Mode::Major).expect("key"),
    )
    .expect("builder");
    let bar = b.add_bar().expect("bar");
    let mut voices = Vec::new();
    let mut staves = Vec::new();
    for _ in 0..instruments {
        let track = b
            .add_instrument_track("I", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .expect("track");
        let instrument = b.document().track(track).expect("track").instrument();
        voices.push(instrument.voices().first().expect("voice").id());
        staves.push(instrument.staves().first().expect("staff").id());
    }
    (b, voices, staves, bar)
}

/// Fills a voice with `count` notes of `value` (each `length` long) from offset 0.
fn notes(
    b: &mut DocumentBuilder,
    voice: VoiceId,
    bar: orchestra_core_model::BarId,
    value: BaseValue,
    length: Duration,
    count: i64,
    pitches: &[Pitch],
) {
    let mut at = Duration::ZERO;
    for _ in 0..count {
        b.add_chord(
            Placement::new(voice, bar, at),
            NoteValue::plain(value),
            pitches,
        )
        .expect("chord");
        at = at.checked_add(length).expect("small");
    }
}

/// Engraves bar 0 of every staff and builds its columns.
fn columns(doc: &Document, staves: &[StaffId]) -> (Vec<Cell>, BarColumns) {
    let cells: Vec<Cell> = staves
        .iter()
        .map(|&s| {
            let ctx =
                cell::context(doc, s, BarIndex::new(0), None, Options::default()).expect("context");
            cell::engrave(doc, s, BarIndex::new(0), ctx, Options::default())
        })
        .collect();
    let refs: Vec<&Cell> = cells.iter().collect();
    let columns = BarColumns::build(&refs, d(1, 1), SpacingRule::default());
    (cells, columns)
}

#[test]
fn gourlays_space_grows_by_a_constant_for_each_doubling() {
    // s₀ = 2.0 for an eighth; each doubling adds a · s₀ = 0.7 · 2.0 = 1.4 (values tuned by the
    // owner).
    assert!((space(d(1, 8), SpacingRule::default().contrast) - 2.0).abs() < 1e-5);
    assert!((space(d(1, 4), SpacingRule::default().contrast) - 3.4).abs() < 1e-5);
    assert!((space(d(1, 2), SpacingRule::default().contrast) - 4.8).abs() < 1e-5);
    // A 16th gets less than an eighth, never less than the floor.
    assert!(space(d(1, 16), SpacingRule::default().contrast) < 2.0);
    assert!(space(d(1, 1024), SpacingRule::default().contrast) > 0.0);
}

#[test]
fn four_quarters_get_four_equal_springs() {
    let (mut b, voices, staves, bar) = setup(1);
    notes(
        &mut b,
        voices[0],
        bar,
        BaseValue::Quarter,
        d(1, 4),
        4,
        &[p(Step::G, 4)],
    );
    let doc = b.build().expect("doc");
    let (_, c) = columns(&doc, &staves);
    assert_eq!(c.offsets.len(), 4);
    for spring in &c.springs {
        assert!((spring.inv - 3.4).abs() < 1e-4, "inv {}", spring.inv);
    }
}

#[test]
fn a_held_note_and_a_faster_staff_share_the_faster_springs() {
    // Staff 1: a whole note; staff 2: eight eighths. Every spring is governed by an eighth
    // (Gourlay: the shortest sounding), so all eight are equal, 2.0 at force 1.
    let (mut b, voices, staves, bar) = setup(2);
    notes(
        &mut b,
        voices[0],
        bar,
        BaseValue::Whole,
        d(1, 1),
        1,
        &[p(Step::G, 4)],
    );
    notes(
        &mut b,
        voices[1],
        bar,
        BaseValue::Eighth,
        d(1, 8),
        8,
        &[p(Step::G, 4)],
    );
    let doc = b.build().expect("doc");
    let (_, c) = columns(&doc, &staves);
    assert_eq!(c.offsets.len(), 8);
    for spring in &c.springs {
        assert!((spring.inv - 2.0).abs() < 1e-4, "inv {}", spring.inv);
    }
}

#[test]
fn a_rod_across_springs_keeps_a_staffs_columns_apart() {
    // Staff 1: two half notes, the second a dense chord with an accidental (wide on the left);
    // staff 2: four quarters. Staff 1's rod from offset 0 to 1/2 spans two springs.
    let (mut b, voices, staves, bar) = setup(2);
    b.add_chord(
        Placement::new(voices[0], bar, Duration::ZERO),
        NoteValue::plain(BaseValue::Half),
        &[p(Step::G, 4)],
    )
    .expect("chord");
    let sharp = Pitch::new(Step::F, Alteration::chromatic(1).expect("sharp"), 4);
    b.add_chord(
        Placement::new(voices[0], bar, d(1, 2)),
        NoteValue::plain(BaseValue::Half),
        &[sharp, p(Step::A, 4), p(Step::C, 5)],
    )
    .expect("chord");
    notes(
        &mut b,
        voices[1],
        bar,
        BaseValue::Quarter,
        d(1, 4),
        4,
        &[p(Step::G, 4)],
    );
    let doc = b.build().expect("doc");
    let (cells, c) = columns(&doc, &staves);
    // At every force the two springs between staff 1's columns hold its rod.
    let first = &cells[0].columns[0];
    let second = &cells[0].columns[1];
    let rod = first.right + second.left + SpacingRule::default().padding;
    for force in [0.0, 0.1, 0.5, 1.0, 2.0] {
        let chain: f32 = c.springs[0..2].iter().map(|s| s.length(force)).sum();
        assert!(chain + 1e-4 >= rod, "force {force}: {chain} < {rod}");
    }
}

#[test]
fn width_and_column_positions_agree_at_every_force() {
    let (mut b, voices, staves, bar) = setup(2);
    notes(
        &mut b,
        voices[0],
        bar,
        BaseValue::Quarter,
        d(1, 4),
        4,
        &[p(Step::C, 4), p(Step::D, 4)],
    );
    notes(
        &mut b,
        voices[1],
        bar,
        BaseValue::Sixteenth,
        d(1, 16),
        16,
        &[p(Step::B, 5)],
    );
    let doc = b.build().expect("doc");
    let (_, c) = columns(&doc, &staves);
    let mut xs = Vec::new();
    let mut previous = 0.0;
    for force in [0.0, 0.05, 0.3, 0.7, 1.0, 1.5, 4.0] {
        c.column_x(force, &mut xs);
        let by_springs = c.lead + c.springs.iter().map(|s| s.length(force)).sum::<f32>();
        assert!((c.width(force) - by_springs).abs() < 1e-3, "force {force}");
        assert!(c.width(force) >= previous, "width grows with the force");
        previous = c.width(force);
        // Columns move left to right.
        assert!(xs.windows(2).all(|w| w[0] < w[1]));
    }
}

#[test]
fn a_whole_bar_rest_is_centred() {
    let (mut b, voices, staves, bar) = setup(1);
    b.add_rest(
        Placement::new(voices[0], bar, Duration::ZERO),
        RestValue::WholeBar,
    )
    .expect("rest");
    let doc = b.build().expect("doc");
    let (_, c) = columns(&doc, &staves);
    assert!(c.centred.is_some());
}
