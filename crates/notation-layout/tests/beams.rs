// SPDX-License-Identifier: GPL-3.0-or-later

//! Beams (F2.18c1, rules B2–B5 of the engraving rules v0) through the placement of a row of
//! bars, on one-bar documents built for each rule.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in a fixed test document fails the test"
)]

use orchestra_core_model::{
    Alteration, BarId, BaseValue, Clef, Document, DocumentBuilder, Interval, Key, Metronome, Mode,
    NoteValue, Pitch, Placement, StaffId, Step, TempoMark, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};
use orchestra_notation_layout::item::{ItemKind, Shape};
use orchestra_notation_layout::line::{BarInput, PrefixGaps, place};

/// A whole-note fraction.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A natural pitch.
fn p(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A one-bar 4/4 document with one treble instrument, filled with `(offset, value, dots, pitch)`.
fn one_bar(notes: &[(Duration, BaseValue, u8, Pitch)]) -> (Document, StaffId) {
    let meter = Meter::new(&[4], 4).expect("4/4");
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
    let mut b = DocumentBuilder::new(
        MeterMap::new(MeterChange::new(meter)).expect("map"),
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
        Key::traditional(0, Mode::Major).expect("key"),
    )
    .expect("builder");
    let bar: BarId = b.add_bar().expect("bar");
    let track = b
        .add_instrument_track("I", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
        .expect("track");
    let instrument = b.document().track(track).expect("track").instrument();
    let voice: VoiceId = instrument.voices().first().expect("voice").id();
    let staff = instrument.staves().first().expect("staff").id();
    for &(at, value, dots, pitch) in notes {
        b.add_chord(
            Placement::new(voice, bar, at),
            NoteValue::new(value, dots).expect("value"),
            &[pitch],
        )
        .expect("chord");
    }
    (b.build().expect("doc"), staff)
}

/// The placed items of the document's only bar: (stems as (x, top, bottom), beams as (x, y,
/// length, rise)).
#[expect(clippy::type_complexity, reason = "a test's plain tuple of results")]
fn engrave(doc: &Document, staff: StaffId) -> (Vec<(f32, f32, f32)>, Vec<(f32, f32, f32, f32)>) {
    let ctx = cell::context(doc, staff, BarIndex::new(0), None, Options::default()).expect("ctx");
    let c: Cell = cell::engrave(doc, staff, BarIndex::new(0), ctx, Options::default());
    let columns = BarColumns::build(&[&c], d(1, 1), SpacingRule::default());
    let input = BarInput {
        bar: BarIndex::new(0),
        cells: vec![&c],
        columns: &columns,
    };
    let row = place(
        doc,
        &mut orchestra_notation_layout::text::Words::new(
            &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
        ),
        &[staff],
        &[input],
        1.0,
        PrefixGaps::default(),
        Options::default(),
    );
    let items = row.first().expect("one bar").staff(0);
    let stems = items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Line {
                kind: ItemKind::Stem,
                length,
            } => Some((i.x(), i.y(), i.y() + length)),
            _ => None,
        })
        .collect();
    let beams = items
        .iter()
        .filter_map(|i| match i.shape() {
            Shape::Beam { length, rise } => Some((i.x(), i.y(), length, rise)),
            _ => None,
        })
        .collect();
    (stems, beams)
}

/// Four eighths of one half bar.
fn four_eighths(pitches: [Pitch; 4]) -> Vec<(Duration, BaseValue, u8, Pitch)> {
    (0..4)
        .zip(pitches)
        .map(|(k, pitch)| (d(k, 8), BaseValue::Eighth, 0, pitch))
        .collect()
}

#[test]
fn a_rising_group_gets_a_rising_beam_of_half_the_interval_at_most_one_space() {
    // C5 D5 E5 F5, stems down: the ends rise by 1.5 staff spaces, the beam by 0.75.
    let (doc, staff) = one_bar(&four_eighths([
        p(Step::C, 5),
        p(Step::D, 5),
        p(Step::E, 5),
        p(Step::F, 5),
    ]));
    let (_, beams) = engrave(&doc, staff);
    assert_eq!(beams.len(), 1);
    assert!((beams[0].3 - -0.75).abs() < 1e-6, "rise {}", beams[0].3);
    // A wide leap (C5 to C6) is capped at one staff space.
    let (doc, staff) = one_bar(&four_eighths([
        p(Step::C, 5),
        p(Step::E, 5),
        p(Step::G, 5),
        p(Step::C, 6),
    ]));
    let (_, beams) = engrave(&doc, staff);
    assert!((beams[0].3 - -1.0).abs() < 1e-6, "rise {}", beams[0].3);
}

#[test]
fn a_concave_group_gets_a_horizontal_beam() {
    // E5 C5 C5 D5 with stems down: the ends alone would give a rise of 0.25 (E5 to D5), but the
    // inner C5s reach farther down than both outer ends, so the beam stays horizontal.
    let (doc, staff) = one_bar(&four_eighths([
        p(Step::E, 5),
        p(Step::C, 5),
        p(Step::C, 5),
        p(Step::D, 5),
    ]));
    let (_, beams) = engrave(&doc, staff);
    assert_eq!(beams[0].3, 0.0);
}

#[test]
fn every_stem_meets_the_beam_and_keeps_its_minimum_length() {
    let (doc, staff) = one_bar(&four_eighths([
        p(Step::G, 4),
        p(Step::B, 4),
        p(Step::D, 5),
        p(Step::A, 4),
    ]));
    let (stems, beams) = engrave(&doc, staff);
    let (bx, by, length, rise) = beams[0];
    let half = 0.25; // half of Bravura's beam thickness
    for &(x, top, bottom) in &stems {
        // The beam's centre at this stem's x.
        let centre = by + rise * (x - bx) / length;
        // Every stem ends on the primary beam's centre line, inside the beam, so no corner shows
        // past a sloped edge (F2.18c1, after the owner's look at the continuous view).
        let touches = (top - centre).abs() < 0.01 || (bottom - centre).abs() < 0.01;
        assert!(
            touches,
            "stem at {x} ({top}..{bottom}) misses the beam (centre {centre})"
        );
        // Measured to the beam's outer edge, half a beam past the stem's end.
        assert!(
            bottom - top + half >= 3.26 - 0.01,
            "stem too short: {}",
            bottom - top
        );
    }
}

#[test]
fn sixteenths_get_a_second_beam_and_a_dotted_rhythm_a_beamlet_pointing_back() {
    // Four sixteenths: two beams across the group.
    let sixteenths: Vec<_> = (0..4)
        .map(|k| (d(k, 16), BaseValue::Sixteenth, 0, p(Step::A, 4)))
        .collect();
    let (doc, staff) = one_bar(&sixteenths);
    let (_, beams) = engrave(&doc, staff);
    assert_eq!(beams.len(), 2);
    assert!(
        (beams[0].2 - beams[1].2).abs() < 0.01,
        "both levels span the group"
    );
    // A dotted eighth and a sixteenth: one full beam and a stub on the sixteenth, pointing left,
    // at most 1.1 staff spaces long.
    let dotted = vec![
        (d(0, 1), BaseValue::Eighth, 1, p(Step::A, 4)),
        (d(3, 16), BaseValue::Sixteenth, 0, p(Step::A, 4)),
    ];
    let (doc, staff) = one_bar(&dotted);
    let (stems, beams) = engrave(&doc, staff);
    assert_eq!(beams.len(), 2);
    let stub = beams[1];
    let last_stem_x = stems[1].0;
    // It ends at the sixteenth's stem (its right edge, half a stem past its centre) and reaches
    // left from there.
    assert!(
        (stub.0 + stub.2 - (last_stem_x + 0.06)).abs() < 0.02,
        "the stub must end at the sixteenth's stem: {stub:?}, stem at {last_stem_x}"
    );
    assert!(stub.0 < last_stem_x - 0.5, "the stub points left: {stub:?}");
    assert!(stub.2 <= 1.1 + 0.07, "stub length {}", stub.2);
}
