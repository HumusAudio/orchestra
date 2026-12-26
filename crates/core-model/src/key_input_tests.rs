// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of key signatures and respelling from the window (SCALETTA F2.22d2b, ADR-0066 precisions
//! V9–V10, Q1–Q9). The random cases are step 12 of the property test of `step_input_tests`.

use orchestra_core_time::{Duration, Rational};

use crate::command::Command;
use crate::event::{BaseValue, EventBody};
use crate::id::NoteId;
use crate::marks::{Clef, KeyOverride, KeySignature, ScorePoint};
use crate::pitch::{Alteration, Interval, Key, Mode, Pitch, Quality, Step};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{
    Score, cell, chord, first_note_of, meter, p, score, score_with, show, staff_of, v,
};
use crate::test_util::d;
use crate::{MarkSpec, key_commands, respell_commands};

/// The key of `fifths` in `mode`.
fn key(fifths: i8, mode: Mode) -> Key {
    Key::traditional(fifths, mode).unwrap()
}

/// `step` with `alteration` semitones, in octave `octave`.
fn alt(step: Step, alteration: i64, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::chromatic(alteration).unwrap(), octave)
}

/// Runs `commands` in one transaction, as the window does; checks the document afterwards.
fn run(s: &mut Score, commands: &[Command]) {
    s.editor
        .transact(|tx| {
            for command in commands {
                tx.execute(command)?;
            }
            Ok(())
        })
        .unwrap();
    s.doc().validate().unwrap();
}

/// Puts `new` at bar `bar`; answers how many commands it took.
fn set_key(s: &mut Score, bar: u32, new: Key) -> usize {
    let commands = key_commands(s.doc(), s.bar(bar), new).unwrap();
    run(s, &commands);
    commands.len()
}

/// The keys in force at the start of each bar.
fn keys(s: &Score) -> Vec<Key> {
    let bars = s.doc().bars().ids();
    bars.iter()
        .map(|&bar| s.doc().key_at(bar, Duration::ZERO).unwrap())
        .collect()
}

/// Every notehead of the written voice, in score order.
fn all_notes(s: &Score) -> Vec<NoteId> {
    let mut notes = Vec::new();
    for &bar in s.doc().bars().ids() {
        for placed in s.doc().events(s.voice, bar).unwrap() {
            if let EventBody::Chord(chord) = placed.event().body() {
                notes.extend(chord.notes().map(crate::event::Note::id));
            }
        }
    }
    notes
}

/// Respells every note of the written voice; checks that none changed its sound and that a second
/// time there is nothing left to do. Answers how many were respelled.
fn respell(s: &mut Score) -> usize {
    let sounds = |s: &Score| -> Vec<Rational> {
        all_notes(s)
            .into_iter()
            .map(|n| s.doc().note(n).unwrap().1.pitch().sounding().unwrap())
            .collect()
    };
    let before = sounds(s);
    let commands = respell_commands(s.doc(), &all_notes(s)).unwrap();
    run(s, &commands);
    assert_eq!(sounds(s), before);
    assert_eq!(respell_commands(s.doc(), &all_notes(s)).unwrap(), []);
    commands.len()
}

/// `pitches` as quarters from the start of bar 0 (four to a bar).
fn write(s: &mut Score, pitches: &[Pitch]) {
    for (i, &pitch) in pitches.iter().enumerate() {
        let bar = u32::try_from(i / 4).unwrap();
        let at = d(i64::try_from(i % 4).unwrap(), 4);
        s.overwrite(bar, at, chord(v(BaseValue::Quarter), pitch));
    }
}

#[test]
fn a_key_lasts_until_the_next_change() {
    // Q2, Q3: added, changed, removed when it says nothing, nothing at all when it is already there;
    // the initial key at the first bar. Each is one undo step.
    let mut s = score(meter(&[4], 4), 4);
    let (c, g, e_flat) = (
        key(0, Mode::Major),
        key(1, Mode::Major),
        key(-3, Mode::Major),
    );
    assert_eq!(set_key(&mut s, 3, g), 1);
    assert_eq!(set_key(&mut s, 1, e_flat), 1);
    assert_eq!(keys(&s), [c, e_flat, e_flat, g]);
    assert_eq!(set_key(&mut s, 1, e_flat), 0, "already there");
    assert_eq!(
        set_key(&mut s, 2, e_flat),
        0,
        "in force from the bar before"
    );
    // Changed in place, keeping its ID.
    let id = s.doc().key_changes().as_slice()[0].id();
    assert_eq!(set_key(&mut s, 1, g), 1);
    assert_eq!(keys(&s), [c, g, g, g]);
    assert_eq!(s.doc().key_changes().as_slice()[0].id(), id);
    // Back to what was in force before: the change goes.
    assert_eq!(set_key(&mut s, 1, c), 1);
    assert_eq!(keys(&s), [c, c, c, g]);
    assert_eq!(s.doc().key_changes().len(), 1);
    // The first bar: the initial key, up to the next change.
    assert_eq!(set_key(&mut s, 0, e_flat), 1);
    assert_eq!(keys(&s), [e_flat, e_flat, e_flat, g]);
    assert_eq!(s.doc().key_changes().len(), 1);
    // The relative minor has the same signature and is another key.
    assert_eq!(set_key(&mut s, 0, key(-3, Mode::Minor)), 1);
    s.editor.undo().unwrap().unwrap();
    assert_eq!(keys(&s), [e_flat, e_flat, e_flat, g]);
}

#[test]
fn an_instrument_with_its_own_key_keeps_it() {
    // Q4.
    let mut s = score(meter(&[4], 4), 2);
    let instrument = s.doc().voice(s.other).unwrap().0.id();
    let own = KeySignature::Key(key(4, Mode::Major));
    s.run(&Command::AddMark(MarkSpec::KeyOverride {
        instrument,
        at: ScorePoint::start_of(s.bar(0)),
        key: KeyOverride::Signature(own),
    }));
    set_key(&mut s, 1, key(-2, Mode::Major));
    let at = s.bar(1);
    assert_eq!(
        s.doc()
            .instrument_key_at(instrument, at, Duration::ZERO)
            .unwrap(),
        own
    );
}

#[test]
fn the_key_goes_to_the_first_selected_bar() {
    let mut s = score(meter(&[4], 4), 4);
    s.overwrite(1, Duration::ZERO, chord(v(BaseValue::Whole), p(Step::C, 5)));
    s.overwrite(2, Duration::ZERO, chord(v(BaseValue::Whole), p(Step::D, 5)));
    let (one, two) = (s.event_at(1, Duration::ZERO), s.event_at(2, Duration::ZERO));
    // Whatever the order of the selection.
    let objects = Selection::Objects(vec![
        Selected::Event(two),
        Selected::Note(first_note_of(&s, one)),
    ]);
    assert_eq!(objects.key_bar(s.doc()), Some(s.bar(1)));
    // A range, its focus before its anchor.
    let staff = staff_of(&s);
    let place = |bar: u32| BarCell {
        staff,
        bar: s.bar(bar),
    };
    let range = Selection::Range(BarRange {
        anchor: place(3),
        focus: place(2),
    });
    assert_eq!(range.key_bar(s.doc()), Some(s.bar(2)));
    assert_eq!(Selection::None.key_bar(s.doc()), None);
    // A selected key change stands for its bar.
    set_key(&mut s, 3, key(2, Mode::Major));
    let raw = s.doc().key_changes().as_slice()[0].id().get();
    let change = Selection::Objects(vec![Selected::Object(
        std::num::NonZeroU64::new(raw).unwrap(),
    )]);
    assert_eq!(change.key_bar(s.doc()), Some(s.bar(3)));
}

#[test]
fn only_notes_foreign_to_the_key_are_respelled() {
    // Q6, choice B, in C major: both ordinary spellings of each chromatic sound stay.
    let mut s = score(meter(&[4], 4), 4);
    write(
        &mut s,
        &[
            alt(Step::C, 1, 5),
            alt(Step::D, -1, 5),
            alt(Step::G, -1, 5),
            alt(Step::A, 1, 5),
            // Foreign: E♯, C♭ and B♯ (each into the next octave or not), F double sharp.
            alt(Step::E, 1, 5),
            alt(Step::C, -1, 5),
            alt(Step::B, 1, 4),
            alt(Step::F, 2, 5),
            alt(Step::B, -2, 4),
            alt(Step::F, -1, 5),
        ],
    );
    assert_eq!(respell(&mut s), 6);
    let bar = |s: &Score, i: u32| show(s.doc(), s.voice, s.bar(i));
    assert_eq!(
        bar(&s, 0),
        cell(&["0 C#5 4", "1/4 Db5 4", "1/2 Gb5 4", "3/4 A#5 4"])
    );
    assert_eq!(
        bar(&s, 1),
        cell(&["0 F5 4", "1/4 B4 4", "1/2 C5 4", "3/4 G5 4"])
    );
    assert_eq!(bar(&s, 2)[..2], cell(&["0 A4 4", "1/4 E5 4"]));
}

#[test]
fn a_new_key_then_respelling() {
    // The analysis' example: from D♭ major to D major G♭ becomes F♯ and D♭ C♯, A♭ stays.
    let mut s = score(meter(&[4], 4), 2);
    set_key(&mut s, 0, key(-5, Mode::Major));
    write(
        &mut s,
        &[
            alt(Step::G, -1, 4),
            alt(Step::D, -1, 5),
            alt(Step::A, -1, 4),
            p(Step::F, 4),
        ],
    );
    assert_eq!(respell(&mut s), 0, "at home in D flat major");
    set_key(&mut s, 0, key(2, Mode::Major));
    assert_eq!(respell(&mut s), 2);
    assert_eq!(
        show(s.doc(), s.voice, s.bar(0)),
        cell(&["0 F#4 4", "1/4 C#5 4", "1/2 Ab4 4", "3/4 F4 4"])
    );
    // F♯ major to G♭ major: the whole scale changes names.
    let mut s = score(meter(&[4], 4), 2);
    let scale: Vec<Pitch> = [
        (Step::F, 1, 4),
        (Step::G, 1, 4),
        (Step::A, 1, 4),
        (Step::B, 0, 4),
        (Step::C, 1, 5),
        (Step::D, 1, 5),
        (Step::E, 1, 5),
    ]
    .into_iter()
    .map(|(step, a, octave)| alt(step, a, octave))
    .collect();
    write(&mut s, &scale);
    set_key(&mut s, 0, key(-6, Mode::Major));
    assert_eq!(respell(&mut s), 7);
    assert_eq!(
        show(s.doc(), s.voice, s.bar(0)),
        cell(&["0 Gb4 4", "1/4 Ab4 4", "1/2 Bb4 4", "3/4 Cb5 4"])
    );
    assert_eq!(
        show(s.doc(), s.voice, s.bar(1))[..3],
        cell(&["0 Db5 4", "1/4 Eb5 4", "1/2 F5 4"])
    );
}

#[test]
fn every_foreign_spelling_becomes_an_ordinary_one() {
    // All the spellings up to a triple alteration in the fifteen keys, major and minor: `respell`
    // checks the sound and that nothing is left; the leading tone of a minor key stays a sharp.
    for fifths in -7..=7 {
        for mode in [Mode::Major, Mode::Minor] {
            let mut s = score(meter(&[4], 4), 13);
            set_key(&mut s, 0, key(fifths, mode));
            let pitches: Vec<Pitch> = Step::ALL
                .into_iter()
                .flat_map(|step| (-3..=3).map(move |a| alt(step, a, 4)))
                .collect();
            write(&mut s, &pitches);
            // 17 of the 49 places of the line of fifths are ordinary spellings.
            assert_eq!(respell(&mut s), 49 - 17, "{fifths} {mode:?}");
        }
    }
    let mut s = score(meter(&[4], 4), 1);
    set_key(&mut s, 0, key(0, Mode::Minor));
    write(&mut s, &[alt(Step::F, 3, 4)]);
    assert_eq!(respell(&mut s), 1);
    assert_eq!(
        show(s.doc(), s.voice, s.bar(0))[..1],
        cell(&["0 G#4 4"]),
        "A minor's leading tone"
    );
}

#[test]
fn a_transposing_instrument_is_respelled_as_the_player_reads() {
    // Q7: a clarinet in A (written a minor third above) in E major at concert reads G major. A
    // concert D♯ is a written F♯, of the key: it stays. A concert E♭ is a written G♭ and a concert
    // F♭ a written A double flat, both foreign: F♯ and G. A concert F is a written A♭, ordinary.
    let in_a = Interval::from_quality(Quality::Minor, 3, true).unwrap();
    let mut s = score_with(meter(&[4], 4), None, 1, 4, in_a, Clef::TREBLE);
    write(
        &mut s,
        &[
            alt(Step::D, 1, 5),
            alt(Step::E, -1, 5),
            alt(Step::F, -1, 5),
            p(Step::F, 5),
        ],
    );
    assert_eq!(respell(&mut s), 2);
    assert_eq!(
        show(s.doc(), s.voice, s.bar(0)),
        cell(&["0 D#5 4", "1/4 D#5 4", "1/2 E5 4", "3/4 F5 4"])
    );
}

#[test]
fn tied_notes_follow_the_first_and_microtones_stay() {
    // Q8: a G♭ tied over a change to D major stands in D♭ major, where it starts, so it stays, even
    // when only its second notehead is named; V10: a quarter-tone sharp is never touched.
    let mut s = score(meter(&[4], 4), 3);
    set_key(&mut s, 0, key(-5, Mode::Major));
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Whole), alt(Step::G, -1, 4)));
    set_key(&mut s, 1, key(2, Mode::Major));
    let second = first_note_of(&s, s.event_at(1, Duration::ZERO));
    assert_eq!(s.doc().ties_into(second).len(), 1);
    assert_eq!(respell_commands(s.doc(), &[second]).unwrap(), []);
    // With D major from the start the chain is one note, respelled once and whole.
    set_key(&mut s, 0, key(2, Mode::Major));
    let quarter = Alteration::new(Rational::new(5, 2).unwrap()).unwrap();
    s.overwrite(
        2,
        Duration::ZERO,
        chord(v(BaseValue::Whole), Pitch::new(Step::B, quarter, 4)),
    );
    assert_eq!(respell(&mut s), 1);
    let head = |s: &Score, bar: u32, at: Duration| {
        let note = first_note_of(s, s.event_at(bar, at));
        s.doc().note(note).unwrap().1.pitch()
    };
    assert_eq!(head(&s, 0, d(1, 2)), alt(Step::F, 1, 4));
    assert_eq!(head(&s, 1, Duration::ZERO), alt(Step::F, 1, 4));
    assert_eq!(head(&s, 2, Duration::ZERO), Pitch::new(Step::B, quarter, 4));
}
