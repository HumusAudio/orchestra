// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the instruments' kinds and of the commands that add and remove an instrument
//! (ADR-0068, SCALETTA F2.22e1).
//!
//! # What is checked
//! - The table of kinds: score order, families in one block each, names of the intervals; every
//!   kind makes an instrument the document accepts.
//! - The place a new instrument takes in the score (Z6), tracks of unknown kind included.
//! - Adding: the rests (Z2), the change set, one edit in the history, refusals that spend no ID,
//!   the groups around the position (ADR-0058 GR7).
//! - Removing: groups shrunk and removed, tolerance, stem choices, everything back after undo; a
//!   track the raw edit layer refuses to take away while something names it.
//!
//! Every successful command goes through `execute_checked` (valid and consistent after it, undo
//! and redo exact, the saved description loads back). The property test of
//! `crate::command_tests` adds these commands (its `op` 28) to all the others.

use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};

use crate::change::ChangeSet;
use crate::command::Command;
use crate::document::{Document, DocumentBuilder, DocumentError};
use crate::edit::{Edit, ObjectRef};
use crate::editor::{CommandError, Editor};
use crate::editor_tests::{assert_consistent, rich};
use crate::event::{EventBody, RestValue};
use crate::group::{GroupKind, GroupSpec};
use crate::id::{EventId, TrackId};
use crate::instrument::{InstrumentKind, NewInstrument};
use crate::marks::Clef;
use crate::pitch::{Interval, Key, Mode, Quality};
use crate::stem::StemDirection;
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;
use crate::tolerance::Tolerance;

/// A score of three bars of 4/4 with one track per entry of `kinds` (`None`: of unknown kind).
fn score(kinds: &[Option<InstrumentKind>]) -> Document {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(120).unwrap()).unwrap();
    let mark = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let mut b =
        DocumentBuilder::new(meters, mark, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    for _ in 0..3 {
        b.add_bar().unwrap();
    }
    for &kind in kinds {
        let track = b
            .add_instrument_track("Part", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
            .unwrap();
        b.set_instrument_kind(track, kind).unwrap();
    }
    b.build().unwrap()
}

/// The command adding an instrument of `kind` at `at`.
fn add(kind: InstrumentKind, at: usize) -> Command {
    Command::AddInstrument {
        instrument: NewInstrument::of_kind(kind, "New").unwrap(),
        at,
    }
}

/// The track IDs, top to bottom.
fn tracks(doc: &Document) -> Vec<TrackId> {
    doc.tracks()
        .iter()
        .map(crate::document::Track::id)
        .collect()
}

/// The groups as (first position, last position).
fn spans(doc: &Document) -> Vec<(usize, usize)> {
    doc.groups()
        .iter()
        .map(|g| {
            (
                doc.track_position(g.first()).unwrap(),
                doc.track_position(g.last()).unwrap(),
            )
        })
        .collect()
}

/// Executes a command, then checks the document is valid and consistent, that undo gives back the
/// document from before and redo the one after. Returns what the command changed.
fn execute_checked(editor: &mut Editor, command: &Command) -> ChangeSet {
    let before = editor.document().clone();
    let changes = editor.execute(command).unwrap();
    let after = editor.document().clone();
    after.validate().unwrap();
    assert_consistent(&after);
    let undone = editor.undo().unwrap().unwrap();
    assert!(undone.tracks_changed());
    assert!(editor.document().same_content(&before), "undo differs");
    assert_consistent(editor.document());
    let redone = editor.redo().unwrap().unwrap();
    assert!(redone.tracks_changed());
    assert!(editor.document().same_content(&after), "redo differs");
    changes
}

// ------------------------------------------------------------------------------------------------
// The table
// ------------------------------------------------------------------------------------------------

/// The list is strictly in score order (so without repetitions), and each family is one block.
#[test]
fn the_kinds_are_in_score_order() {
    for pair in InstrumentKind::ALL.windows(2) {
        assert!(pair[0] < pair[1], "{pair:?}");
        assert!(pair[0].family() <= pair[1].family(), "{pair:?}");
    }
}

/// The transpositions are the intervals musicians name, not merely some pair of numbers: steps and
/// semitones that disagree would give another quality.
#[test]
fn the_transpositions_have_their_names() {
    for (kind, quality, number, descending) in [
        (InstrumentKind::Piccolo, Quality::Perfect, 8, false),
        (InstrumentKind::EnglishHorn, Quality::Perfect, 5, true),
        (InstrumentKind::Clarinet, Quality::Major, 2, true),
        (InstrumentKind::BassClarinet, Quality::Major, 9, true),
        (InstrumentKind::AltoSaxophone, Quality::Major, 6, true),
        (InstrumentKind::TenorSaxophone, Quality::Major, 9, true),
        (InstrumentKind::BaritoneSaxophone, Quality::Major, 13, true),
        (InstrumentKind::Horn, Quality::Perfect, 5, true),
        (InstrumentKind::Trumpet, Quality::Major, 2, true),
        (InstrumentKind::DoubleBass, Quality::Perfect, 8, true),
        (InstrumentKind::Tenor, Quality::Perfect, 1, false),
    ] {
        assert_eq!(
            kind.transposition().unwrap(),
            Interval::from_quality(quality, number, descending).unwrap(),
            "{kind:?}"
        );
    }
}

/// Every kind can be added, one after the other at the place the score's order gives it, whatever
/// the order of adding: the score comes out in the list's order.
#[test]
fn every_kind_finds_its_place() {
    let mut editor = Editor::new(score(&[]));
    // 7 and 30 have no common factor: every kind once, far from the list's order.
    for i in 0..InstrumentKind::ALL.len() {
        let kind = InstrumentKind::ALL[i * 7 % InstrumentKind::ALL.len()];
        let at = kind.score_position(editor.document());
        editor.execute(&add(kind, at)).unwrap();
        let doc = editor.document();
        assert_eq!(doc.tracks()[at].instrument().kind(), Some(kind));
        assert_eq!(
            doc.tracks()[at].instrument().staves().len(),
            kind.clefs().len()
        );
    }
    editor.document().validate().unwrap();
    assert_consistent(editor.document());
    let kinds: Vec<_> = editor
        .document()
        .tracks()
        .iter()
        .map(|t| t.instrument().kind().unwrap())
        .collect();
    assert_eq!(kinds, InstrumentKind::ALL);
}

/// The place among tracks some of which the program does not know (Z6).
#[test]
fn unknown_instruments_are_passed_over() {
    use InstrumentKind::{Cello, Flute, Oboe, Piano, Violin};
    // Nothing known: at the end.
    assert_eq!(Violin.score_position(&score(&[])), 0);
    assert_eq!(Violin.score_position(&score(&[None, None])), 2);
    let doc = score(&[None, Some(Oboe), None, Some(Violin), None]);
    // Before the first that comes later; right after the last that comes no later.
    assert_eq!(Flute.score_position(&doc), 1);
    assert_eq!(Piano.score_position(&doc), 2);
    assert_eq!(Violin.score_position(&doc), 4);
    assert_eq!(Cello.score_position(&doc), 4);
}

// ------------------------------------------------------------------------------------------------
// Adding
// ------------------------------------------------------------------------------------------------

/// A piano added between two instruments: a whole-bar rest in every bar of each staff, one object
/// in the change set, the tracks below moved.
#[test]
fn a_new_instrument_starts_with_rests() {
    let mut editor = Editor::new(score(&[None, None]));
    let old = tracks(editor.document());
    let changes = execute_checked(&mut editor, &add(InstrumentKind::Piano, 1));
    let doc = editor.document();
    let now = tracks(doc);
    assert_eq!((now[0], now[2]), (old[0], old[1]));
    assert_eq!(changes.inserted(), [ObjectRef::Track(now[1])]);
    assert!(changes.removed().is_empty() && changes.cells().is_empty());
    assert!(!changes.form_changed() && !changes.groups_changed());
    let piano = doc.tracks()[1].instrument();
    assert_eq!(piano.voices().len(), 2);
    for voice in piano.voices() {
        for &bar in doc.bars().ids() {
            let [rest] = doc.events(voice.id(), bar).unwrap() else {
                panic!("one rest per bar");
            };
            assert_eq!(rest.offset(), Duration::ZERO);
            assert_eq!(rest.event().staff(), voice.home_staff());
            assert!(matches!(
                rest.event().body(),
                EventBody::Rest(r) if r.value() == RestValue::WholeBar
            ));
        }
    }
}

/// Refusals change nothing and spend no ID: past the end, no staff, too many staves.
#[test]
fn a_refused_instrument_spends_nothing() {
    let mut editor = Editor::new(score(&[None]));
    let next = editor.document().to_parts().next_id;
    let mut none = NewInstrument::of_kind(InstrumentKind::Violin, "New").unwrap();
    none.clefs.clear();
    let mut many = none.clone();
    many.clefs = vec![Clef::TREBLE; crate::MAX_STAVES_PER_INSTRUMENT + 1];
    for (command, error) in [
        (
            add(InstrumentKind::Violin, 2),
            DocumentError::TrackPositionOutOfRange(2),
        ),
        (
            Command::AddInstrument {
                instrument: none,
                at: 0,
            },
            DocumentError::NoStaves,
        ),
        (
            Command::AddInstrument {
                instrument: many,
                at: 0,
            },
            DocumentError::TooManyStaves,
        ),
    ] {
        assert_eq!(
            editor.execute(&command).unwrap_err(),
            CommandError::Document(error)
        );
    }
    assert_eq!(editor.document().to_parts().next_id, next);
    assert_eq!(editor.undo_steps(), 0);
}

// ------------------------------------------------------------------------------------------------
// Groups (ADR-0058 GR7)
// ------------------------------------------------------------------------------------------------

/// Four tracks: a bracket over the first three with a sub-bracket over the first two.
fn grouped() -> Editor {
    let mut editor = Editor::new(score(&[None; 4]));
    let t = tracks(editor.document());
    for (kind, last) in [(GroupKind::BRACKET, t[2]), (GroupKind::SubBracket, t[1])] {
        editor
            .execute(&Command::AddGroup(GroupSpec {
                kind,
                first: t[0],
                last,
            }))
            .unwrap();
    }
    editor
}

/// Inside a group's range the new track joins it; at its edge it stays outside.
#[test]
fn a_new_instrument_joins_the_group_around_it() {
    for (at, expected) in [
        (0, [(1, 3), (1, 2)]),
        (1, [(0, 3), (0, 2)]),
        // Between the sub-bracket and the bracket's last track: in the bracket alone.
        (2, [(0, 3), (0, 1)]),
        (3, [(0, 2), (0, 1)]),
    ] {
        let mut editor = grouped();
        execute_checked(&mut editor, &add(InstrumentKind::Flute, at));
        assert_eq!(spans(editor.document()), expected, "at {at}");
    }
}

/// Removing tracks from the top: both groups shrink to what remains, then go when nothing does;
/// the last instrument of the score can go too, and undoing everything restores it all.
#[test]
fn groups_shrink_and_go_with_their_tracks() {
    let mut editor = grouped();
    let original = editor.document().clone();
    for expected in [vec![(0, 1), (0, 0)], vec![(0, 0)], vec![], vec![]] {
        let first = tracks(editor.document())[0];
        execute_checked(&mut editor, &Command::RemoveInstrument(first));
        assert_eq!(spans(editor.document()), expected);
    }
    assert_eq!(editor.document().tracks().len(), 0);
    for _ in 0..4 {
        editor.undo().unwrap().unwrap();
    }
    assert!(editor.document().same_content(&original));
}

/// Removing a group's last track, and one in its middle, which no group names.
#[test]
fn a_group_loses_its_last_or_a_middle_track() {
    let mut editor = grouped();
    let t = tracks(editor.document());
    execute_checked(&mut editor, &Command::RemoveInstrument(t[1]));
    assert_eq!(spans(editor.document()), [(0, 1), (0, 0)]);
    execute_checked(&mut editor, &Command::RemoveInstrument(t[2]));
    assert_eq!(spans(editor.document()), [(0, 0), (0, 0)]);
}

// ------------------------------------------------------------------------------------------------
// Removing
// ------------------------------------------------------------------------------------------------

/// The chords of the first track of `doc`.
fn chords_of_first(doc: &Document) -> Vec<EventId> {
    let instrument = doc.tracks()[0].instrument();
    instrument
        .voices()
        .iter()
        .flat_map(|v| {
            doc.bars()
                .ids()
                .iter()
                .flat_map(|bar| doc.events(v.id(), *bar).unwrap())
        })
        .filter(|p| p.event().chord().is_some())
        .map(|p| p.event().id())
        .collect()
}

/// Every instrument of the rich document (ties, slurs, tuplets, graces, offsets, a bar repeat…)
/// can go, with a tolerance and a stem choice on the first, and comes back whole.
#[test]
fn a_rich_instrument_goes_and_comes_back() {
    let mut editor = Editor::new(rich());
    let first = tracks(editor.document())[0];
    let chord = chords_of_first(editor.document())[0];
    editor
        .execute(&Command::SetStem {
            events: vec![chord],
            direction: Some(StemDirection::Down),
        })
        .unwrap();
    editor
        .execute(&Command::SetTolerance {
            track: Some(first),
            tolerance: Some(Tolerance::Millis(20)),
        })
        .unwrap();
    let original = editor.document().clone();
    let steps = editor.undo_steps();
    let mut form = false;
    for track in tracks(&original) {
        let changes = execute_checked(&mut editor, &Command::RemoveInstrument(track));
        assert!(changes.removed().contains(&ObjectRef::Track(track)));
        form |= changes.form_changed();
    }
    // The flute's bar repeat is a form marking: the unrolled path must be told.
    assert!(form);
    let empty = editor.document();
    assert_eq!(empty.tracks().len(), 0);
    assert_eq!(empty.stems(), []);
    assert_eq!(empty.tolerance().per_track(), []);
    assert_eq!(editor.undo_steps(), steps + original.tracks().len());
    while editor.undo_steps() > steps {
        editor.undo().unwrap();
    }
    assert!(editor.document().same_content(&original));
}

/// One transaction that removes an instrument and adds another leaves as many tracks as before,
/// and still says that the tracks changed.
#[test]
fn a_replaced_instrument_is_reported() {
    let mut editor = Editor::new(score(&[None, None]));
    let first = tracks(editor.document())[0];
    let changes = editor
        .transact(|tx| {
            tx.execute(&Command::RemoveInstrument(first))?;
            tx.execute(&add(InstrumentKind::Flute, 0))
        })
        .unwrap();
    assert!(changes.tracks_changed());
    assert_eq!(editor.document().tracks().len(), 2);
    assert_eq!(editor.undo_steps(), 1);
}

/// The edit layer refuses to take away a track a group or a tolerance still names (undo would not
/// be able to put those back), and an unknown track.
#[test]
fn the_edit_refuses_a_track_in_use() {
    let remove = |editor: &mut Editor, track| {
        editor
            .transact(|tx| tx.apply(Edit::Remove(ObjectRef::Track(track))))
            .unwrap_err()
    };
    let mut editor = grouped();
    let t = tracks(editor.document());
    let in_use = CommandError::Document(DocumentError::TrackInUse(t[0]));
    assert_eq!(remove(&mut editor, t[0]), in_use);
    editor
        .execute(&Command::SetTolerance {
            track: Some(t[3]),
            tolerance: Some(Tolerance::Millis(20)),
        })
        .unwrap();
    let in_use = CommandError::Document(DocumentError::TrackInUse(t[3]));
    assert_eq!(remove(&mut editor, t[3]), in_use);
    editor.execute(&Command::RemoveInstrument(t[3])).unwrap();
    assert_eq!(
        editor
            .execute(&Command::RemoveInstrument(t[3]))
            .unwrap_err(),
        CommandError::Document(DocumentError::UnknownTrack(t[3]))
    );
}

/// A removed track inserted a second time (possible only with a raw edit) is refused, whole.
#[test]
fn a_track_is_never_there_twice() {
    let mut editor = Editor::new(rich());
    let track = editor.document().tracks()[0].clone();
    let insert = Edit::Insert(crate::edit::Object::Track {
        at: 0,
        track: Box::new(track.clone()),
    });
    assert_eq!(
        editor.transact(|tx| tx.apply(insert)).unwrap_err(),
        CommandError::Document(DocumentError::DuplicateObject(ObjectRef::Track(track.id())))
    );
}

// ------------------------------------------------------------------------------------------------
// The names (F2.22e3a, ADR-0068 AC1, AC8, AC9)
// ------------------------------------------------------------------------------------------------

/// A renaming changes the two texts and nothing else, is one step of undo, and says so in the change
/// set without claiming that a track came or went. The same texts again make no step.
#[test]
fn a_renaming_is_one_step_and_touches_only_the_names() {
    let mut editor = Editor::new(score(&[Some(InstrumentKind::Violin)]));
    let before = editor.document().clone();
    let track = tracks(&before)[0];
    let rename = Command::RenameInstrument {
        track,
        name: "Violino 1".to_owned(),
        abbreviation: "Vl. 1".to_owned(),
    };
    let changes = editor.execute(&rename).unwrap();
    assert!(changes.names_changed() && !changes.tracks_changed() && !changes.is_empty());
    assert!(changes.cells().is_empty() && changes.replaced().is_empty());
    let instrument = editor.document().tracks()[0].instrument();
    assert_eq!(
        (instrument.name(), instrument.abbreviation()),
        ("Violino 1", "Vl. 1")
    );
    assert_eq!(instrument.kind(), Some(InstrumentKind::Violin));
    // The same again: nothing changes, and undo goes straight back to before the first renaming.
    assert!(editor.execute(&rename).unwrap().is_empty());
    assert!(editor.undo().unwrap().unwrap().names_changed());
    assert!(editor.document().same_content(&before));
    assert!(editor.redo().unwrap().unwrap().names_changed());
    assert_eq!(
        editor.document().tracks()[0].instrument().name(),
        "Violino 1"
    );
}

/// A blank name is refused and changes nothing; an empty short name is allowed (AC9).
#[test]
fn a_name_is_required_and_a_short_name_is_not() {
    let mut editor = Editor::new(score(&[Some(InstrumentKind::Violin)]));
    let before = editor.document().clone();
    let track = tracks(&before)[0];
    for blank in ["", " ", "\u{a0}\t"] {
        assert_eq!(
            editor.execute(&Command::RenameInstrument {
                track,
                name: blank.to_owned(),
                abbreviation: "Vl.".to_owned(),
            }),
            Err(CommandError::Document(DocumentError::BlankInstrumentName))
        );
        assert!(editor.document().same_content(&before));
    }
    editor
        .execute(&Command::RenameInstrument {
            track,
            name: "Violin".to_owned(),
            abbreviation: String::new(),
        })
        .unwrap();
    assert_eq!(
        editor.document().tracks()[0].instrument().abbreviation(),
        ""
    );
}
