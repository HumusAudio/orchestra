// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of slurs and of the spelling of one note from the window (SCALETTA F2.22f2, ADR-0066
//! precisions AB7–AB10). The random cases are step 15 of the property test of `step_input_tests`.

use std::num::NonZeroU64;

use orchestra_core_time::Duration;

use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::event::BaseValue;
use crate::id::EventId;
use crate::pitch::{Alteration, Pitch, Step};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::slur::SlurPlacement;
use crate::step_input_tests::{Score, chord, first_note_of, meter, p, rest, score, staff_of, v};
use crate::test_util::d;
use crate::{next_spelling_commands, slur_between, slur_commands, slur_side_command};

/// Two bars of 4/4: C5, D5, a rest, F5 as quarters, then a whole G5.
fn phrase() -> Score {
    let mut s = score(meter(&[4], 4), 2);
    for (i, step) in [(0, Step::C), (1, Step::D)] {
        s.overwrite(0, d(i, 4), chord(v(BaseValue::Quarter), p(step, 5)));
    }
    s.overwrite(0, d(2, 4), rest(v(BaseValue::Quarter)));
    s.overwrite(0, d(3, 4), chord(v(BaseValue::Quarter), p(Step::F, 5)));
    s.overwrite(1, Duration::ZERO, chord(v(BaseValue::Whole), p(Step::G, 5)));
    s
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

/// Slurs `selection`; answers how many commands it took.
fn slur(s: &mut Score, selection: &Selection) -> usize {
    let commands = slur_commands(s.doc(), selection).unwrap();
    run(s, &commands);
    commands.len()
}

/// The ends of every slur of the score.
fn slurs(doc: &Document) -> Vec<(EventId, EventId)> {
    doc.instruments()
        .flat_map(crate::Instrument::slurs)
        .map(|slur| (slur.start(), slur.end()))
        .collect()
}

#[test]
fn selected_notes_are_slurred_from_the_first_to_the_last() {
    // AB7: whatever the order of the selection, a note for its chord; twice adds nothing.
    let mut s = phrase();
    let (c, f) = (s.event_at(0, d(0, 4)), s.event_at(0, d(3, 4)));
    let selection = Selection::Objects(vec![
        Selected::Event(f),
        Selected::Note(first_note_of(&s, c)),
        Selected::Event(s.event_at(0, d(1, 4))),
    ]);
    assert_eq!(slur(&mut s, &selection), 1);
    assert_eq!(slurs(s.doc()), [(c, f)]);
    assert_eq!(slur_commands(s.doc(), &selection).unwrap(), []);
}

#[test]
fn a_single_note_reaches_the_next_one() {
    // AB7: over the rest, and over the barline; the last note has nowhere to go.
    let mut s = phrase();
    let at = |s: &Score, bar, offset| s.event_at(bar, offset);
    let (second, f, g) = (
        at(&s, 0, d(1, 4)),
        at(&s, 0, d(3, 4)),
        at(&s, 1, Duration::ZERO),
    );
    slur(&mut s, &Selection::Objects(vec![Selected::Event(second)]));
    slur(&mut s, &Selection::Objects(vec![Selected::Event(f)]));
    assert_eq!(slurs(s.doc()), [(second, f), (f, g)]);
    // The last note, a rest alone, nothing: the same answer.
    let rest = at(&s, 0, d(2, 4));
    for objects in [
        vec![Selected::Event(g)],
        vec![Selected::Event(rest)],
        vec![],
    ] {
        assert_eq!(
            slur_commands(s.doc(), &Selection::Objects(objects)),
            Err(DocumentError::NoNoteToSlur)
        );
    }
}

#[test]
fn a_range_gives_one_slur_per_voice() {
    // AB7: the voice that has two notes; the other staff, all rests, gets none and stops nothing.
    let mut s = phrase();
    let staves: Vec<_> = s
        .doc()
        .instruments()
        .flat_map(|i| i.staves().iter().map(crate::Staff::id))
        .collect();
    let range = |s: &Score, from, to| {
        Selection::Range(BarRange {
            anchor: BarCell {
                staff: staves[0],
                bar: s.bar(from),
            },
            focus: BarCell {
                staff: *staves.last().unwrap(),
                bar: s.bar(to),
            },
        })
    };
    let both = range(&s, 0, 1);
    assert_eq!(slur(&mut s, &both), 1);
    let ends = (s.event_at(0, d(0, 4)), s.event_at(1, Duration::ZERO));
    assert_eq!(slurs(s.doc()), [ends]);
    // One note in the bar: nothing to join.
    let one = range(&s, 1, 1);
    assert_eq!(
        slur_commands(s.doc(), &one),
        Err(DocumentError::NoNoteToSlur)
    );
    assert_eq!(staff_of(&s), staves[0]);
}

#[test]
fn the_two_ends_picked_one_after_the_other() {
    // AB8: forward only, between notes; the same slur is not doubled.
    let mut s = phrase();
    let (c, rest, f) = (
        s.event_at(0, d(0, 4)),
        s.event_at(0, d(2, 4)),
        s.event_at(0, d(3, 4)),
    );
    let command = slur_between(s.doc(), c, f).unwrap().unwrap();
    run(&mut s, &[command]);
    assert_eq!(slur_between(s.doc(), c, f), Ok(None));
    for (start, end) in [(f, c), (c, c), (c, rest)] {
        assert_eq!(
            slur_between(s.doc(), start, end),
            Err(DocumentError::NoNoteToSlur)
        );
    }
}

#[test]
fn a_slur_changes_side_in_its_place() {
    // AB9: the ends and the identity stay.
    let mut s = phrase();
    let c = s.event_at(0, d(0, 4));
    slur(&mut s, &Selection::Objects(vec![Selected::Event(c)]));
    let before = *s
        .doc()
        .instruments()
        .next()
        .unwrap()
        .slurs()
        .first()
        .unwrap();
    let selected = Selection::Objects(vec![Selected::Object(
        NonZeroU64::new(before.id().get()).unwrap(),
    )]);
    assert_eq!(selected.slurs(s.doc()), [before.id()]);
    for (above, side) in [(false, SlurPlacement::Below), (true, SlurPlacement::Above)] {
        let command = slur_side_command(s.doc(), before.id(), above).unwrap();
        run(&mut s, &[command]);
        let (_, now) = s.doc().slur(before.id()).unwrap();
        assert_eq!(now.placement(), side);
        assert_eq!((now.start(), now.end()), (before.start(), before.end()));
    }
}

/// The spellings J goes through from `pitch`, until it comes back or eight presses have passed.
fn tour(pitch: Pitch) -> Vec<Pitch> {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Whole), pitch));
    let note = first_note_of(&s, s.event_at(0, Duration::ZERO));
    let sound = pitch.sounding().unwrap();
    let mut met = Vec::new();
    for _ in 0..8 {
        let commands = next_spelling_commands(s.doc(), &[note]).unwrap();
        run(&mut s, &commands);
        let now = s.doc().note(note).unwrap().1.pitch();
        assert_eq!(now.sounding().unwrap(), sound, "the sound never changes");
        met.push(now);
        if now == pitch {
            break;
        }
    }
    met
}

#[test]
fn j_goes_through_every_spelling() {
    // AB10, choice A: at most two signs, the simplest first, sharps before flats; back to the start.
    let alt = |step, alteration, octave| {
        Pitch::new(step, Alteration::chromatic(alteration).unwrap(), octave)
    };
    assert_eq!(
        tour(alt(Step::C, 0, 5)),
        [alt(Step::B, 1, 4), alt(Step::D, -2, 5), alt(Step::C, 0, 5)]
    );
    assert_eq!(
        tour(alt(Step::C, 1, 5)),
        [alt(Step::D, -1, 5), alt(Step::B, 2, 4), alt(Step::C, 1, 5)]
    );
    // G♯ and A♭ have no third name.
    assert_eq!(
        tour(alt(Step::G, 1, 4)),
        [alt(Step::A, -1, 4), alt(Step::G, 1, 4)]
    );
    // From three sharps, which only a file can hold, to the simplest name and never back.
    let from_file = tour(alt(Step::C, 3, 4));
    assert_eq!(from_file[0], alt(Step::D, 1, 4));
    assert!(!from_file.contains(&alt(Step::C, 3, 4)));
}

#[test]
fn j_changes_a_tied_note_as_one() {
    // AB10: whichever notehead is named, and both named is one press.
    let mut s = score(meter(&[4], 4), 2);
    let sharp = Pitch::new(Step::C, Alteration::chromatic(1).unwrap(), 5);
    // Six quarters from the third beat cross the barline: tied noteheads.
    s.overwrite(0, d(2, 4), chord(v(BaseValue::Whole), sharp));
    let (a, b) = (s.event_at(0, d(2, 4)), s.event_at(1, Duration::ZERO));
    let notes = [first_note_of(&s, a), first_note_of(&s, b)];
    let commands = next_spelling_commands(s.doc(), &notes).unwrap();
    assert_eq!(commands.len(), 1);
    run(&mut s, &commands);
    for note in notes {
        let pitch = s.doc().note(note).unwrap().1.pitch();
        assert_eq!(pitch.step(), Step::D);
    }
}
