// SPDX-License-Identifier: GPL-3.0-or-later

//! The engraving's numbers, identical on every platform (ADR-0056 EG8, decision M3 of F2.18c2).
//!
//! A fixed four-bar document (accidentals, a chord with a second, rests, a dotted rhythm,
//! eighths and sixteenths under beams, a tie, a clef change) is engraved through the whole
//! pipeline so far (cells, columns, a row placed with its beams), and every item is written as
//! one line of text. The text must equal `tests/golden/row.txt`, byte for byte. CI runs this test
//! on Linux, Windows and macOS: a number that differs on one platform (a transcendental function
//! from a platform library, a fused multiply-add) fails there at once.
//!
//! When a rule changes on purpose, rewrite the file with
//! `cargo test -p orchestra-notation-layout --test golden -- --ignored` and read the diff in the
//! pull request: it shows every item that moved.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a builder error in the fixed document fails the test"
)]

#[path = "common/engrave.rs"]
mod engrave;

use std::fmt::Write as _;
use std::path::PathBuf;

use orchestra_core_model::{
    Alteration, BaseValue, Clef, ClefSign, Document, DocumentBuilder, Interval, Key, Metronome,
    Mode, NoteValue, Pitch, Placement, RestValue, Step, TempoMark, Tie,
};
use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
use orchestra_notation_layout::cell::{Cell, Options};
use orchestra_notation_layout::item::Shape;
use orchestra_notation_layout::line::{BarInput, PrefixGaps, place};

/// A whole-note fraction.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A pitch from step, semitones and octave.
fn p(step: Step, semitones: i64, octave: i8) -> Pitch {
    Pitch::new(
        step,
        Alteration::chromatic(semitones).expect("valid"),
        octave,
    )
}

/// The fixed document: four bars of 4/4 in G major for one treble instrument.
fn document() -> Document {
    let meter = Meter::new(&[4], 4).expect("4/4");
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
    let mut b = DocumentBuilder::new(
        MeterMap::new(MeterChange::new(meter)).expect("map"),
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
        Key::traditional(1, Mode::Major).expect("key"),
    )
    .expect("builder");
    let bars: Vec<_> = (0..4).map(|_| b.add_bar().expect("bar")).collect();
    let track = b
        .add_instrument_track("I", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
        .expect("track");
    let instrument = b.document().track(track).expect("track").instrument();
    let voice = instrument.voices().first().expect("voice").id();
    let staff = instrument.staves().first().expect("staff").id();
    let mut chord = |bar: usize, at: Duration, value: BaseValue, dots: u8, pitches: &[Pitch]| {
        b.add_chord(
            Placement::new(voice, bars[bar], at),
            NoteValue::new(value, dots).expect("value"),
            pitches,
        )
        .expect("chord")
        .notes
    };
    // Bar 1: an accidental, a chord with a second, then a rest (added below).
    chord(0, d(0, 1), BaseValue::Quarter, 0, &[p(Step::C, 1, 5)]);
    chord(
        0,
        d(1, 4),
        BaseValue::Half,
        0,
        &[p(Step::C, 0, 5), p(Step::D, 0, 5)],
    );
    // Bar 2: eight eighths, two half-bar beams.
    let line = [
        (Step::D, 5),
        (Step::C, 5),
        (Step::B, 4),
        (Step::A, 4),
        (Step::G, 4),
        (Step::F, 4),
        (Step::G, 4),
        (Step::A, 4),
    ];
    for (k, (step, octave)) in (0..8).zip(line) {
        chord(
            1,
            d(k, 8),
            BaseValue::Eighth,
            0,
            &[p(step, i64::from(step == Step::F), octave)],
        );
    }
    // Bar 3: four sixteenths, a dotted eighth and a sixteenth, a half note tied into bar 4.
    for k in 0..4 {
        chord(2, d(k, 16), BaseValue::Sixteenth, 0, &[p(Step::E, 0, 5)]);
    }
    chord(2, d(1, 4), BaseValue::Eighth, 1, &[p(Step::A, 0, 4)]);
    chord(2, d(7, 16), BaseValue::Sixteenth, 0, &[p(Step::B, 0, 4)]);
    let tied = chord(2, d(1, 2), BaseValue::Half, 0, &[p(Step::G, 0, 4)]);
    // Bar 4: the tied note, then a bass clef and low notes.
    let into = chord(3, d(0, 1), BaseValue::Half, 0, &[p(Step::G, 0, 4)]);
    b.add_rest(
        Placement::new(voice, bars[0], d(3, 4)),
        RestValue::Value(NoteValue::plain(BaseValue::Quarter)),
    )
    .expect("rest");
    b.set_tie(tied[0], Tie::To(into[0])).expect("tie");
    b.add_clef_change(
        staff,
        bars[3],
        d(1, 2),
        Clef::new(ClefSign::F, 4, 0).expect("bass clef"),
    )
    .expect("clef change");
    b.add_chord(
        Placement::new(voice, bars[3], d(1, 2)),
        NoteValue::plain(BaseValue::Half),
        &[p(Step::G, 0, 2), p(Step::D, 0, 3)],
    )
    .expect("chord");
    b.build().expect("valid document")
}

/// The whole document engraved and placed in one row, as text: one line per bar, then one line
/// per item (`kind x y` and what the shape adds, target ID), numbers printed with `{:?}` (the
/// shortest text that reads back as the same `f32`, the same on every platform).
fn engraved_text() -> String {
    let doc = document();
    let staves = engrave::staves(&doc);
    let cells = engrave::cells(&doc, &staves);
    let columns = engrave::columns(&doc, &cells);
    let inputs: Vec<BarInput<'_>> = (0..doc.bars().len())
        .filter_map(|b| {
            Some(BarInput {
                bar: BarIndex::new(u32::try_from(b).ok()?),
                cells: cells
                    .iter()
                    .filter_map(|row| row.get(b))
                    .collect::<Vec<&Cell>>(),
                columns: columns.get(b)?,
            })
        })
        .collect();
    let row = place(
        &doc,
        &mut orchestra_notation_layout::text::Words::new(
            &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
        ),
        &staves,
        &inputs,
        1.0,
        PrefixGaps::default(),
        Options::default(),
    );
    let mut out = String::new();
    for bar in &row {
        let _ = writeln!(out, "bar x {:?} width {:?}", bar.x, bar.width);
        for item in bar.items() {
            let target = item.target().map_or(0, std::num::NonZeroU64::get);
            let shape = match item.shape() {
                Shape::Glyph(g) => format!("glyph {}", g.name()),
                Shape::GlyphUpwards(g) => format!("glyph upwards {}", g.name()),
                Shape::Line { kind, length } => format!("{kind:?} length {length:?}"),
                Shape::Beam { length, rise } => format!("beam length {length:?} rise {rise:?}"),
                Shape::Tie {
                    above,
                    length,
                    rise,
                } => format!("tie above {above} length {length:?} rise {rise:?}"),
                Shape::Slur {
                    above,
                    length,
                    rise,
                } => format!("slur above {above} length {length:?} rise {rise:?}"),
                Shape::SlurPeak => "slur peak".to_owned(),
                Shape::TextGlyph { id, advance, .. } => {
                    format!("text glyph {id} advance {advance:?}")
                }
                Shape::Brace { height, .. } => format!("brace height {height:?}"),
            };
            let _ = writeln!(
                out,
                "  {shape} at {:?} {:?} target {target}",
                item.x(),
                item.y()
            );
        }
    }
    out
}

/// The committed golden file.
fn golden_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join("row.txt")
}

#[test]
fn the_engraving_gives_the_same_numbers_everywhere() {
    let expected = std::fs::read_to_string(golden_path()).expect("tests/golden/row.txt exists");
    let actual = engraved_text();
    assert!(
        actual == expected,
        "the engraving differs from tests/golden/row.txt; if a rule changed on purpose, rewrite \
         it with `cargo test -p orchestra-notation-layout --test golden -- --ignored`"
    );
}

#[test]
#[ignore = "rewrites tests/golden/row.txt: run by hand after an intended change of the rules"]
fn write_golden() {
    std::fs::write(golden_path(), engraved_text()).expect("tests/golden is writable");
}
