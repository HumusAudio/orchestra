// SPDX-License-Identifier: GPL-3.0-or-later

//! The **empty piano** (SCALETTA F2.22a2a): a grand staff with nothing written, for the tests of
//! note input and its check by hand (owner's choice A of F2.22a2: until the instruments arrive in
//! F2.22e, a score to write into comes from here).
//!
//! 4/4, ♩ = 120 not printed, C major, as the program's *New* document, with one piano (treble and
//! bass staves, one voice each) and `bars` bars without events: the caret's first stop in each bar
//! is its start, and every entry writes the rests the bar needs (ADR-0066 SI3).

use orchestra_core_model::{
    Clef, Document, DocumentBuilder, Interval, Key, Metronome, Mode, TempoMark,
};
use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};

/// The empty piano of `bars` bars (at least one: zero gives one bar, a score has at least one).
///
/// # Panics
/// Only if this generator is wrong: its constants are valid (ADR-0031 §5).
#[must_use]
pub fn empty_piano(bars: u32) -> Document {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(
        Duration::from_rational(Rational::new(1, 4).unwrap()),
        Rational::from_integer(120).unwrap(),
    )
    .unwrap();
    // Not printed, as the program's new document (`orchestra_app::new_document`).
    let mark = TempoMark::immediate(
        None,
        Metronome {
            tempo,
            shown: false,
        },
    )
    .unwrap();
    let mut b =
        DocumentBuilder::new(meters, mark, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    for _ in 0..bars.max(1) {
        let _ = b.add_bar().unwrap();
    }
    let unison = Interval::new(0, Rational::ZERO);
    let _ = b
        .add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])
        .unwrap();
    b.build().unwrap()
}
