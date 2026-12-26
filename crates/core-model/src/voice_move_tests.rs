// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of moving notes to another voice (SCALETTA F2.22d1, ADR-0066 M7, precisions U1–U4). The
//! random cases are step 8 of the property test of `step_input_tests`; the cells are shown as
//! there (`"1/4 C4 4"` is a quarter note C4 on beat 2, `"R"` a whole-bar rest).

use orchestra_core_time::Duration;

use crate::command::{Command, EventChange, NewBody};
use crate::document::DocumentError;
use crate::editor::CommandError;
use crate::event::{BaseValue, Tie};
use crate::id::{EventId, NoteId, VoiceId};
use crate::marking::{Articulation, ArticulationSet};
use crate::pitch::{Pitch, Step};
use crate::slur::SlurPlacement;
use crate::stem::StemDirection;
use crate::step_input::staff_voice;
use crate::step_input_tests::{
    Score, cell, chord, enter_in_voice, first_note_of, meter, p, score, show, staff_of, v,
};
use crate::test_util::d;
use crate::{MarkSpec, voice_move_units};

/// A quarter chord of `pitches`.
fn quarter(pitches: Vec<Pitch>) -> NewBody {
    NewBody::Chord {
        value: v(BaseValue::Quarter),
        pitches,
        grace: None,
    }
}

/// The noteheads of `event`, lowest first.
fn heads(s: &Score, event: EventId) -> Vec<NoteId> {
    let found = s.doc().event(event).unwrap();
    found
        .event()
        .chord()
        .unwrap()
        .notes()
        .map(crate::event::Note::id)
        .collect()
}

/// Voice 2 of the written staff.
fn two(s: &Score) -> VoiceId {
    staff_voice(s.doc(), staff_of(s), 1).unwrap()
}

/// Voice 2's bar 0, shown.
fn show_two(s: &Score) -> Vec<String> {
    show(s.doc(), two(s), s.bar(0))
}

/// The written voice's bar 0, shown.
fn show_one(s: &Score) -> Vec<String> {
    show(s.doc(), s.voice, s.bar(0))
}

/// `notes` to the voice of `rank`.
fn to_voice(notes: Vec<NoteId>, rank: usize) -> Command {
    Command::MoveToVoice { notes, rank }
}

/// The refusal of a move, the document unchanged by it.
fn refused(s: &mut Score, notes: Vec<NoteId>, rank: usize) -> CommandError {
    let before = s.doc().clone();
    let error = s.editor.execute(&to_voice(notes, rank)).unwrap_err();
    assert!(s.doc().same_content(&before));
    error
}

/// A whole chord moves with its event (same ID), so its articulation, forced stem and slur follow
/// (U1); voice 2 is created with rests around the note, a rest stays in voice 1 (U3); one undo takes
/// everything back, the voice too.
#[test]
fn a_whole_chord_moves_with_what_belongs_to_it() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, d(1, 4), quarter(vec![p(Step::C, 4), p(Step::E, 4)]));
    s.overwrite(0, d(1, 2), quarter(vec![p(Step::G, 4)]));
    let (event, next) = (s.event_at(0, d(1, 4)), s.event_at(0, d(1, 2)));
    let staccato = ArticulationSet::default().with(Articulation::Staccato);
    s.run(&Command::ChangeEvent {
        event,
        change: EventChange::Articulations(staccato),
    });
    s.run(&Command::SetStem {
        events: vec![event],
        direction: Some(StemDirection::Up),
    });
    s.run(&Command::AddMark(MarkSpec::Slur {
        start: event,
        end: next,
        placement: SlurPlacement::default(),
    }));
    let before = s.doc().clone();
    let notes = heads(&s, event);
    s.run(&to_voice(notes.clone(), 1));
    assert_eq!(
        show_one(&s),
        cell(&["0 r4", "1/4 r4", "1/2 G4 4", "3/4 r4"])
    );
    assert_eq!(show_two(&s), cell(&["0 r4", "1/4 C4+E4 4", "1/2 r2"]));
    let moved = s.doc().event(event).unwrap();
    assert_eq!(moved.voice(), two(&s));
    assert_eq!(moved.event().chord().unwrap().articulations(), staccato);
    assert_eq!(heads(&s, event), notes);
    assert_eq!(s.doc().slurs_at(event).len(), 1);
    assert_eq!(s.doc().stem(event), Some(StemDirection::Up));
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// A part of a chord goes to a new chord, keeping its notehead's ID; the rest stays with its
/// markings and no rest is written. A second note then joins the chord made by the first (U2).
#[test]
fn notes_of_a_chord_split_and_join() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        quarter(vec![p(Step::C, 4), p(Step::E, 4), p(Step::G, 4)]),
    );
    let event = s.event_at(0, Duration::ZERO);
    let notes = heads(&s, event);
    s.run(&to_voice(vec![notes[0]], 1));
    assert_eq!(show_one(&s)[0], "0 E4+G4 4");
    assert_eq!(show_two(&s), cell(&["0 C4 4", "1/4 r4", "1/2 r2"]));
    s.run(&to_voice(vec![notes[1]], 1));
    assert_eq!(show_one(&s)[0], "0 G4 4");
    assert_eq!(show_two(&s)[0], "0 C4+E4 4");
    // Back to voice 1: voice 2 is left with rests alone, which go (U3).
    s.run(&to_voice(vec![notes[0], notes[1]], 0));
    assert_eq!(show_one(&s)[0], "0 C4+E4+G4 4");
    assert_eq!(show_two(&s), Vec::<String>::new());
}

/// A chord of another value, one that overlaps, and one already holding the pitch are in the way
/// (U2): refused, nothing changed.
#[test]
fn an_occupied_place_refuses() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, d(1, 4), quarter(vec![p(Step::C, 5)]));
    s.overwrite(0, d(1, 2), quarter(vec![p(Step::D, 5)]));
    enter_in_voice(
        &mut s,
        1,
        0,
        Duration::ZERO,
        chord(v(BaseValue::Half), p(Step::C, 4)),
    );
    enter_in_voice(&mut s, 1, 0, d(1, 2), quarter(vec![p(Step::D, 5)]));
    for offset in [d(1, 4), d(1, 2)] {
        let notes = heads(&s, s.event_at(0, offset));
        assert!(matches!(
            refused(&mut s, notes, 1),
            CommandError::Document(DocumentError::VoiceOccupied(_))
        ));
    }
    // Already in voice 1: nothing to move.
    let notes = heads(&s, s.event_at(0, d(1, 4)));
    assert_eq!(
        refused(&mut s, notes, 0),
        CommandError::Document(DocumentError::NothingToMove)
    );
}

/// One note of a tie chain takes the whole chain across the barline (U1), still tied.
#[test]
fn a_tie_chain_moves_whole() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(3, 4), chord(v(BaseValue::Half), p(Step::G, 4)));
    let first = first_note_of(&s, s.event_at(0, d(3, 4)));
    let units = voice_move_units(s.doc(), &[first], 1);
    assert_eq!(units.len(), 1);
    assert_eq!(units[0].len(), 2);
    s.run(&to_voice(vec![first], 1));
    let voice = two(&s);
    assert_eq!(
        show(s.doc(), voice, s.bar(0)),
        cell(&["0 r2.", "3/4 G4 4~"])
    );
    assert_eq!(
        show(s.doc(), voice, s.bar(1)),
        cell(&["0 G4 4", "1/4 r4", "1/2 r2"])
    );
    let (_, head) = s.doc().note(first).unwrap();
    assert!(matches!(head.tie(), Tie::To(_)));
}

/// A triplet named whole moves as one, its rests too, and leaves rests by the beats; one of its
/// notes alone is refused (U4). The units say the same: its notes are one unit.
#[test]
fn a_tuplet_moves_only_whole() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&Command::OverwriteTuplet {
        at: crate::Placement::new(s.voice, s.bar(0), Duration::ZERO),
        tuplet: crate::Tuplet::new(3, 2, v(BaseValue::Eighth)).unwrap(),
        keep: None,
    });
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::C, 5)),
    );
    s.overwrite(0, d(1, 12), chord(v(BaseValue::Eighth), p(Step::D, 5)));
    let c = first_note_of(&s, s.event_at(0, Duration::ZERO));
    let e = first_note_of(&s, s.event_at(0, d(1, 12)));
    assert!(matches!(
        refused(&mut s, vec![c], 1),
        CommandError::Document(DocumentError::OverwritesTuplet(_))
    ));
    assert_eq!(voice_move_units(s.doc(), &[c, e], 1), vec![vec![c, e]]);
    s.run(&to_voice(vec![c, e], 1));
    assert_eq!(show_one(&s), cell(&["0 r4", "1/4 r4", "1/2 r2"]));
    assert_eq!(
        show_two(&s),
        cell(&["0 C5 8", "1/12 D5 8", "1/6 r8", "1/4 r4", "1/2 r2"])
    );
    let (_, voice) = s.doc().voice(two(&s)).unwrap();
    assert_eq!(voice.content.tuplets.len(), 1);
    let (_, voice) = s.doc().voice(s.voice).unwrap();
    assert!(voice.content.tuplets.is_empty());
}

/// Two chords are two units, so the window can move one when the other has no room.
#[test]
fn separate_chords_are_separate_units() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, Duration::ZERO, quarter(vec![p(Step::C, 4)]));
    s.overwrite(0, d(1, 4), quarter(vec![p(Step::D, 4), p(Step::F, 4)]));
    let first = heads(&s, s.event_at(0, Duration::ZERO));
    let second = heads(&s, s.event_at(0, d(1, 4)));
    let all = [first.clone(), second.clone()].concat();
    assert_eq!(voice_move_units(s.doc(), &all, 1), vec![first, second]);
    // Voice 1 is where they are: no unit.
    assert_eq!(
        voice_move_units(s.doc(), &all, 0),
        Vec::<Vec<NoteId>>::new()
    );
}
