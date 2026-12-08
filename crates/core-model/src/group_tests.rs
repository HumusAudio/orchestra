// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the instrument groups in the model: the rules, the commands and what the change set
//! reports (ADR-0058; SCALETTA F2.20a2b1, the owner's choices G1–G4).
//!
//! # What is checked
//! - G1: a group covers consecutive tracks from its first to its last; two brackets never share a
//!   track, every sub-bracket lies inside one bracket and two sub-brackets never share a track
//!   (rule 14 of `validate`, each refusal with its typed violation, nothing repaired).
//! - The commands: adding, changing and removing a group, with undo and redo exact; removing a
//!   bracket takes the sub-brackets inside it along, and undo brings them back.
//! - G2: a bracket keeps its barline choice through a change and the saved description.
//! - The change set reports the groups and nothing else: a group changes no sound and no cell.
//! - The builder and the loader check the same rules (a sub-bracket may be added before its
//!   bracket; an invalid description is refused).
//!
//! Every successful command goes through `execute_checked` (valid and consistent after it, undo
//! and redo exact, the saved description loads back); every refusal through `refused` (nothing
//! changed, no step recorded). The property test of `crate::command_tests` adds random group
//! commands (its `op` 24) to every other command.

use orchestra_core_time::{Meter, MeterChange, MeterMap, Rational, Tempo};

use crate::change::ChangeSet;
use crate::command::Command;
use crate::document::{Document, DocumentBuilder, DocumentError};
use crate::edit::ObjectRef;
use crate::editor::{CommandError, Editor};
use crate::editor_tests::assert_consistent;
use crate::group::{Group, GroupKind, GroupSpec};
use crate::id::TrackId;
use crate::marks::Clef;
use crate::pitch::{Interval, Key, Mode};
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;
use crate::validate::Violation;

/// A small orchestra of six one-staff tracks and a piano (two staves) in the middle, one bar of
/// 4/4, no group yet: Flute, Oboe, Horn, Piano, Violin I, Violin II, Viola, top to bottom.
/// Returns the document and its tracks in order.
fn orchestra() -> (Document, Vec<TrackId>) {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
    let initial = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let mut b =
        DocumentBuilder::new(meters, initial, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    b.add_bar().unwrap();
    let unison = Interval::new(0, Rational::ZERO);
    let mut tracks = Vec::new();
    for name in ["Flute", "Oboe", "Horn"] {
        tracks.push(
            b.add_instrument_track(name, unison, &[Clef::TREBLE])
                .unwrap(),
        );
    }
    tracks.push(
        b.add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])
            .unwrap(),
    );
    for name in ["Violin I", "Violin II", "Viola"] {
        tracks.push(
            b.add_instrument_track(name, unison, &[Clef::TREBLE])
                .unwrap(),
        );
    }
    (b.build().unwrap(), tracks)
}

/// A group description from track `first` to track `last` (indices into the tracks).
fn spec(kind: GroupKind, tracks: &[TrackId], first: usize, last: usize) -> GroupSpec {
    GroupSpec {
        kind,
        first: tracks[first],
        last: tracks[last],
    }
}

/// The groups of the document as (kind, first index, last index), in list (ID) order.
fn groups(doc: &Document, tracks: &[TrackId]) -> Vec<(GroupKind, usize, usize)> {
    let at = |id: TrackId| tracks.iter().position(|&t| t == id).unwrap();
    doc.groups()
        .iter()
        .map(|g| (g.kind(), at(g.first()), at(g.last())))
        .collect()
}

/// Executes a command, then checks the document is valid and consistent (the saved description
/// loads back), that undo gives back the document from before and redo the one after. Returns
/// what the command changed.
fn execute_checked(editor: &mut Editor, command: &Command) -> ChangeSet {
    let before = editor.document().clone();
    let changes = editor.execute(command).unwrap();
    let after = editor.document().clone();
    after.validate().unwrap();
    assert_consistent(&after);
    editor.undo().unwrap().unwrap();
    assert!(editor.document().same_content(&before), "undo differs");
    assert_consistent(editor.document());
    editor.redo().unwrap().unwrap();
    assert!(editor.document().same_content(&after), "redo differs");
    changes
}

/// The error of a refused command, after checking it changed nothing and recorded no step.
fn refused(editor: &mut Editor, command: &Command) -> CommandError {
    let before = editor.document().clone();
    let steps = editor.undo_steps();
    let error = editor.execute(command).unwrap_err();
    assert!(
        editor.document().same_content(&before),
        "a refusal changed the document"
    );
    assert_eq!(editor.undo_steps(), steps);
    error
}

/// The violation inside a refusal, or a failure naming what came instead.
fn violation(error: CommandError) -> Violation {
    match error {
        CommandError::Document(DocumentError::Invalid(v)) => v,
        other => panic!("not a violation: {other:?}"),
    }
}

/// Woodwinds and horn in one bracket, strings in another with the violins in a sub-bracket, the
/// piano left alone: the usual layout, accepted step by step; the change sets name the new group
/// and report the groups changed, nothing else (no cell, no sound, no form).
#[test]
fn an_orchestral_layout_is_built_step_by_step() {
    let (doc, t) = orchestra();
    let mut editor = Editor::new(doc);
    let commands = [
        Command::AddGroup(spec(GroupKind::BRACKET, &t, 0, 2)),
        Command::AddGroup(spec(GroupKind::BRACKET, &t, 4, 6)),
        Command::AddGroup(spec(GroupKind::SubBracket, &t, 4, 5)),
    ];
    for command in &commands {
        let changes = execute_checked(&mut editor, command);
        assert!(changes.groups_changed());
        assert!(matches!(changes.inserted(), [ObjectRef::Group(_)]));
        assert_eq!(changes.cells(), []);
        assert_eq!(changes.dynamics_changed(), []);
        assert!(!changes.form_changed());
        assert_eq!(changes.meter_from(), None);
    }
    assert_eq!(
        groups(editor.document(), &t),
        [
            (GroupKind::BRACKET, 0, 2),
            (GroupKind::BRACKET, 4, 6),
            (GroupKind::SubBracket, 4, 5),
        ]
    );
}

/// Rule 14, brackets: one sharing a track with another is refused, whether it overlaps it, lies
/// inside it or covers it; one right below it (touching, no shared track) is accepted. A group of
/// one track is fine.
#[test]
fn brackets_never_share_a_track() {
    let (doc, t) = orchestra();
    let mut editor = Editor::new(doc);
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 1, 3)),
    );
    for (first, last) in [(0, 1), (3, 5), (2, 2), (0, 6)] {
        let error = refused(
            &mut editor,
            &Command::AddGroup(spec(GroupKind::BRACKET, &t, first, last)),
        );
        assert!(
            matches!(violation(error), Violation::GroupOverlap(_)),
            "{first}..={last}"
        );
    }
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 4, 4)),
    );
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 0, 0)),
    );
}

/// Rule 14, sub-brackets: outside every bracket, or sticking out of one (at either end), or across
/// two brackets, is refused; two sub-brackets of one bracket must not share a track; a sub-bracket
/// as large as its bracket, or of one track, is fine.
#[test]
fn sub_brackets_lie_inside_one_bracket() {
    let (doc, t) = orchestra();
    let mut editor = Editor::new(doc);
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 0, 2)),
    );
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 4, 6)),
    );
    for (first, last) in [(3, 3), (2, 3), (3, 4), (1, 5), (6, 6)] {
        if (first, last) == (6, 6) {
            // Inside: the control case.
            execute_checked(
                &mut editor,
                &Command::AddGroup(spec(GroupKind::SubBracket, &t, first, last)),
            );
            continue;
        }
        let error = refused(
            &mut editor,
            &Command::AddGroup(spec(GroupKind::SubBracket, &t, first, last)),
        );
        assert!(
            matches!(violation(error), Violation::SubBracketOutside(_)),
            "{first}..={last}"
        );
    }
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::SubBracket, &t, 0, 1)),
    );
    let error = refused(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::SubBracket, &t, 1, 2)),
    );
    assert!(matches!(violation(error), Violation::GroupOverlap(_)));
    // As large as its bracket, once the sub-bracket of the first two tracks is gone.
    let first_two = editor.document().groups()[3].id();
    execute_checked(&mut editor, &Command::RemoveGroup(first_two));
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::SubBracket, &t, 0, 2)),
    );
}

/// A group whose first track comes after its last is refused with its own violation, and a track
/// the document does not have with `UnknownTrack`, before any ID is spent.
#[test]
fn tracks_in_order_and_known() {
    let (doc, t) = orchestra();
    let mut editor = Editor::new(doc);
    let error = refused(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 3, 1)),
    );
    assert!(matches!(
        violation(error),
        Violation::GroupTracksReversed(_)
    ));
    let stranger = TrackId::from_raw(u64::MAX).unwrap();
    let next = editor.document().ids.next_value();
    let error = refused(
        &mut editor,
        &Command::AddGroup(GroupSpec {
            kind: GroupKind::BRACKET,
            first: t[0],
            last: stranger,
        }),
    );
    assert_eq!(
        error,
        CommandError::Document(DocumentError::UnknownTrack(stranger))
    );
    assert_eq!(editor.document().ids.next_value(), next);
}

/// Changing a group keeps its ID; a change that would leave a sub-bracket outside its bracket (the
/// bracket shrunk, or made a sub-bracket itself) is refused, never repaired; the barline choice
/// of a bracket is changed like the rest.
#[test]
fn changes_keep_the_id_and_the_rules() {
    let (doc, t) = orchestra();
    let mut editor = Editor::new(doc);
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::BRACKET, &t, 4, 6)),
    );
    execute_checked(
        &mut editor,
        &Command::AddGroup(spec(GroupKind::SubBracket, &t, 4, 5)),
    );
    let [bracket, sub] = [0, 1].map(|i| editor.document().groups()[i].id());
    // Shrunk: the sub-bracket sticks out of it.
    let error = refused(
        &mut editor,
        &Command::ChangeGroup {
            group: bracket,
            to: spec(GroupKind::BRACKET, &t, 5, 6),
        },
    );
    assert!(matches!(violation(error), Violation::SubBracketOutside(_)));
    // Made a sub-bracket: it now shares tracks with the other sub-bracket, the first rule found
    // (the overlaps are checked before the containment).
    let error = refused(
        &mut editor,
        &Command::ChangeGroup {
            group: bracket,
            to: spec(GroupKind::SubBracket, &t, 4, 6),
        },
    );
    assert!(matches!(violation(error), Violation::GroupOverlap(_)));
    let separate = GroupKind::Bracket {
        barlines_joined: false,
    };
    let changes = execute_checked(
        &mut editor,
        &Command::ChangeGroup {
            group: bracket,
            to: spec(separate, &t, 3, 6),
        },
    );
    assert_eq!(changes.replaced(), [ObjectRef::Group(bracket)]);
    assert!(changes.groups_changed());
    assert_eq!(
        editor.document().group(bracket),
        Some(&Group::new(bracket, separate, t[3], t[6]))
    );
    // The sub-bracket moves down within its bracket.
    execute_checked(
        &mut editor,
        &Command::ChangeGroup {
            group: sub,
            to: spec(GroupKind::SubBracket, &t, 5, 6),
        },
    );
    let error = refused(
        &mut editor,
        &Command::ChangeGroup {
            group: sub,
            to: spec(GroupKind::SubBracket, &t, 2, 6),
        },
    );
    assert!(matches!(violation(error), Violation::SubBracketOutside(_)));
}

/// Removing a bracket takes the sub-brackets inside it along (and only those), in one step that
/// undo reverses whole; removing a sub-bracket leaves its bracket. An unknown group is refused.
#[test]
fn removing_a_bracket_takes_its_sub_brackets() {
    let (doc, t) = orchestra();
    let mut editor = Editor::new(doc);
    for command in [
        Command::AddGroup(spec(GroupKind::BRACKET, &t, 0, 2)),
        Command::AddGroup(spec(GroupKind::SubBracket, &t, 1, 2)),
        Command::AddGroup(spec(GroupKind::BRACKET, &t, 4, 6)),
        Command::AddGroup(spec(GroupKind::SubBracket, &t, 4, 4)),
        Command::AddGroup(spec(GroupKind::SubBracket, &t, 5, 6)),
    ] {
        execute_checked(&mut editor, &command);
    }
    let ids: Vec<_> = editor.document().groups().iter().map(Group::id).collect();
    let changes = execute_checked(&mut editor, &Command::RemoveGroup(ids[2]));
    assert_eq!(
        changes.removed(),
        [
            ObjectRef::Group(ids[2]),
            ObjectRef::Group(ids[3]),
            ObjectRef::Group(ids[4]),
        ]
    );
    assert_eq!(
        groups(editor.document(), &t),
        [(GroupKind::BRACKET, 0, 2), (GroupKind::SubBracket, 1, 2)]
    );
    execute_checked(&mut editor, &Command::RemoveGroup(ids[1]));
    assert_eq!(groups(editor.document(), &t), [(GroupKind::BRACKET, 0, 2)]);
    let error = refused(&mut editor, &Command::RemoveGroup(ids[4]));
    assert_eq!(
        error,
        CommandError::Document(DocumentError::UnknownObject(ObjectRef::Group(ids[4])))
    );
}

/// The builder accepts the groups in any order (a sub-bracket before its bracket) and checks the
/// rules when it builds; the loader refuses a description whose groups break them, with the same
/// violation, and one naming a track the document does not have.
#[test]
fn builder_and_loader_check_the_same_rules() {
    let (doc, t) = orchestra();
    let mut parts = doc.to_parts();
    let mut b = DocumentBuilder::new(
        doc.meter_map().clone(),
        doc.initial_tempo().1.clone(),
        doc.initial_key(),
    )
    .unwrap();
    // A fresh builder gives fresh IDs: rebuild the tracks there.
    b.add_bar().unwrap();
    let unison = Interval::new(0, Rational::ZERO);
    let flute = b
        .add_instrument_track("Flute", unison, &[Clef::TREBLE])
        .unwrap();
    let oboe = b
        .add_instrument_track("Oboe", unison, &[Clef::TREBLE])
        .unwrap();
    b.add_group(GroupKind::SubBracket, oboe, oboe).unwrap();
    b.add_group(GroupKind::BRACKET, flute, oboe).unwrap();
    assert_eq!(b.build().unwrap().groups().len(), 2);

    // The loader: a valid description with groups loads; two overlapping brackets do not.
    let next = parts.next_id.unwrap().get();
    let id = |raw: u64| crate::id::GroupId::from_raw(raw).unwrap();
    parts.next_id = core::num::NonZeroU64::new(next + 3);
    parts.groups = vec![
        Group::new(id(next), GroupKind::BRACKET, t[0], t[2]),
        Group::new(id(next + 1), GroupKind::SubBracket, t[0], t[0]),
    ];
    let loaded = Document::from_parts(&parts).unwrap();
    assert_eq!(loaded.groups(), parts.groups);
    parts
        .groups
        .push(Group::new(id(next + 2), GroupKind::BRACKET, t[2], t[3]));
    assert_eq!(
        Document::from_parts(&parts).unwrap_err(),
        DocumentError::Invalid(Violation::GroupOverlap(id(next + 2)))
    );
    let stranger = TrackId::from_raw(u64::MAX).unwrap();
    parts.groups.truncate(1);
    parts.groups[0] = Group::new(id(next), GroupKind::BRACKET, t[0], stranger);
    assert_eq!(
        Document::from_parts(&parts).unwrap_err(),
        DocumentError::UnknownTrack(stranger)
    );
}
