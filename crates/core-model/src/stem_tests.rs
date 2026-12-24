// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the stem directions chosen by the user in the model: the command, what the change set
//! reports, the choices that go with their chords and the rule that keeps them on chords (ADR-0067;
//! SCALETTA F2.22c2b, the owner's choices M8–M10 of 2026-12-23 and N1–N7 of 2026-12-24).
//!
//! # What is checked
//! - M8: `SetStem` forces, changes and removes the choices of several chords in one undo step;
//!   chords that already have what is asked get no edit, a chord named twice counts once; asking
//!   for what is there records no step.
//! - N1: an unknown event or a rest refuses the whole command, with nothing changed.
//! - N6: the change set marks the cell of each chord whose choice changed, and nothing about sound.
//! - N1: deleting a chord (directly, by overwriting it, with its bar, with the main note of a
//!   grace chord, by removing its last notehead) deletes its choice in the same command; one undo
//!   puts both back.
//! - A chord that moves or changes pitch keeps its choice; a grace chord takes one (M9).
//! - The builder, the loader and `validate` refuse a choice on a rest or on a missing event; the
//!   saved description lists the choices by event ID.
//!
//! Every successful command goes through `execute_checked` (valid and consistent after it, the
//! saved description loads back to it, undo and redo exact); every refusal through `refused`. The
//! property test of `crate::command_tests` adds random stem commands to every other command.

use orchestra_core_time::{BarIndex, Duration, Meter, MeterChange, MeterMap, Rational, Tempo};

use crate::change::ChangeSet;
use crate::command::{Command, EventChange, NewBody, NewEvent};
use crate::document::{Document, DocumentBuilder, DocumentError, Placement};
use crate::edit::ObjectRef;
use crate::editor::{CommandError, Editor};
use crate::editor_tests::assert_consistent;
use crate::event::{BaseValue, NoteValue, RestValue};
use crate::id::{BarId, EventId, NoteId, VoiceId};
use crate::marking::{Grace, GraceAttach, GraceKind};
use crate::marks::Clef;
use crate::pitch::{Alteration, Interval, Key, Mode, Pitch, Step};
use crate::stem::StemDirection::{self, Down, Up};
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;
use crate::validate::Violation;

/// The test score: two bars of 4/4 for a flute with one voice.
///
/// Bar 1: C5 quarter (`c`), quarter rest (`rest`), a grace chord D5 (`grace`) before E5 quarter
/// (`e`), G5 quarter (`g`). Bar 2: a C5 whole note (`whole`).
struct Score {
    /// The editor holding the document.
    editor: Editor,
    /// The flute's voice.
    voice: VoiceId,
    /// The two bars.
    bars: [BarId; 2],
    /// The chord C5 on beat 1 of bar 1.
    c: EventId,
    /// Its notehead.
    c_note: NoteId,
    /// The quarter rest on beat 2.
    rest: EventId,
    /// The grace chord before `e`.
    grace: EventId,
    /// The chord E5 on beat 3.
    e: EventId,
    /// The chord G5 on beat 4.
    g: EventId,
    /// The whole note of bar 2.
    whole: EventId,
}

/// A pitch of the C major scale in octave `octave`.
fn pitch(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A plain note value.
fn value(base: BaseValue) -> NoteValue {
    NoteValue::plain(base)
}

/// Builds the test score (see [`Score`]).
fn score() -> Score {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
    let initial = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let mut b =
        DocumentBuilder::new(meters, initial, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    let first = b.add_bar().unwrap();
    let second = b.add_bar().unwrap();
    b.add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
        .unwrap();
    let voice = b.document().instruments().next().unwrap().voices()[0].id();
    let at = |bar, quarters: i64| Placement::new(voice, bar, d(quarters, 4));
    let quarter = value(BaseValue::Quarter);
    let c = b
        .add_chord(at(first, 0), quarter, &[pitch(Step::C, 5)])
        .unwrap();
    let rest = b.add_rest(at(first, 1), RestValue::Value(quarter)).unwrap();
    let grace = b
        .add_grace_chord(
            at(first, 2),
            Grace {
                kind: GraceKind::Acciaccatura,
                attach: GraceAttach::Before,
            },
            value(BaseValue::Eighth),
            &[pitch(Step::D, 5)],
        )
        .unwrap()
        .event;
    let e = b
        .add_chord(at(first, 2), quarter, &[pitch(Step::E, 5)])
        .unwrap()
        .event;
    let g = b
        .add_chord(at(first, 3), quarter, &[pitch(Step::G, 5)])
        .unwrap()
        .event;
    let whole = b
        .add_chord(at(second, 0), value(BaseValue::Whole), &[pitch(Step::C, 5)])
        .unwrap()
        .event;
    Score {
        editor: Editor::new(b.build().unwrap()),
        voice,
        bars: [first, second],
        c: c.event,
        c_note: c.notes[0],
        rest,
        grace,
        e,
        g,
        whole,
    }
}

impl Score {
    /// The document.
    fn doc(&self) -> &Document {
        self.editor.document()
    }

    /// The choices of the document, by event ID.
    fn stems(&self) -> Vec<(EventId, StemDirection)> {
        self.doc().stems()
    }
}

/// The command that forces `events` to `direction`, or makes them automatic with `None`.
fn set(events: &[EventId], direction: Option<StemDirection>) -> Command {
    Command::SetStem {
        events: events.to_vec(),
        direction,
    }
}

/// Executes a command, then checks the document is valid and consistent, that its saved
/// description loads back to it, that undo gives back the document from before and redo the one
/// after. Returns what the command changed.
fn execute_checked(editor: &mut Editor, command: &Command) -> ChangeSet {
    let before = editor.document().clone();
    let changes = editor.execute(command).unwrap();
    let after = editor.document().clone();
    after.validate().unwrap();
    assert_consistent(&after);
    assert!(
        Document::from_parts(&after.to_parts())
            .unwrap()
            .same_content(&after)
    );
    editor.undo().unwrap().unwrap();
    assert!(editor.document().same_content(&before), "undo differs");
    editor.document().validate().unwrap();
    editor.redo().unwrap().unwrap();
    assert!(editor.document().same_content(&after), "redo differs");
    changes
}

/// The error of a refused command, after checking it changed nothing and recorded no step.
fn refused(editor: &mut Editor, command: &Command) -> CommandError {
    let before = editor.document().clone();
    let steps = editor.undo_steps();
    let error = editor.execute(command).unwrap_err();
    assert!(editor.document().same_content(&before));
    assert_eq!(editor.undo_steps(), steps);
    error
}

/// M8: several chords forced at once, one undo step; a change and a removal keep to the chords
/// named; asking for what is there records nothing; a chord named twice counts once.
#[test]
fn set_stem_forces_changes_and_removes_in_one_step() {
    let mut s = score();
    let (c, e, g) = (s.c, s.e, s.g);
    assert_eq!(s.stems(), Vec::new());
    execute_checked(&mut s.editor, &set(&[g, c, c], Some(Down)));
    assert_eq!(s.stems(), vec![(c, Down), (g, Down)]);
    assert_eq!(s.editor.undo_steps(), 1);
    // A change of one, a new one: still one step.
    execute_checked(&mut s.editor, &set(&[c, e], Some(Up)));
    assert_eq!(s.stems(), vec![(c, Up), (e, Up), (g, Down)]);
    assert_eq!(s.doc().stem(c), Some(Up));
    assert_eq!(s.doc().stem(s.whole), None);
    // What is already there: no edit, no step.
    let steps = s.editor.undo_steps();
    let changes = s.editor.execute(&set(&[c, e], Some(Up))).unwrap();
    assert_eq!(changes, ChangeSet::default());
    assert_eq!(s.editor.undo_steps(), steps);
    // Automatic again, for a chord that has a choice and one that has none.
    execute_checked(&mut s.editor, &set(&[g, s.whole], None));
    assert_eq!(s.stems(), vec![(c, Up), (e, Up)]);
}

/// N1: an unknown event or a rest refuses the whole command, even after chords that would be
/// fine, and nothing changes.
#[test]
fn unknown_events_and_rests_refuse_the_whole_command() {
    let mut s = score();
    let (c, rest) = (s.c, s.rest);
    assert_eq!(
        refused(&mut s.editor, &set(&[c, rest], Some(Up))),
        CommandError::Document(DocumentError::Invalid(Violation::StemOnRest(rest)))
    );
    let unknown = EventId::from_counter(std::num::NonZeroU64::new(9_999).unwrap());
    assert_eq!(
        refused(&mut s.editor, &set(&[c, unknown], None)),
        CommandError::Document(DocumentError::UnknownEvent(unknown))
    );
    assert_eq!(s.stems(), Vec::new());
}

/// N6: the change set names each choice by its chord and marks the chord's cell; nothing about
/// sound, meters or the form.
#[test]
fn the_change_set_marks_the_cells_of_the_chords() {
    let mut s = score();
    let (c, whole) = (s.c, s.whole);
    let changes = execute_checked(&mut s.editor, &set(&[c, whole], Some(Down)));
    let mut inserted = changes.inserted().to_vec();
    inserted.sort_unstable();
    assert_eq!(inserted, vec![ObjectRef::Stem(c), ObjectRef::Stem(whole)]);
    assert_eq!(
        changes.cells(),
        [(s.voice, s.bars[0]), (s.voice, s.bars[1])]
    );
    assert!(changes.meter_from().is_none());
    assert!(!changes.form_changed());
    assert_eq!(changes.dynamics_changed(), &[]);
    assert!(changes.tempo_from().is_none());
    // Removing a choice marks the cell too.
    let changes = execute_checked(&mut s.editor, &set(&[whole], None));
    assert_eq!(changes.removed(), [ObjectRef::Stem(whole)]);
    assert_eq!(changes.cells(), [(s.voice, s.bars[1])]);
}

/// N1: deleting a chord deletes its choice in the same command, and one undo puts both back
/// (`execute_checked` checks the undo); the choices of other chords stay.
#[test]
fn deleting_a_chord_deletes_its_choice() {
    let mut s = score();
    let (c, g) = (s.c, s.g);
    s.editor.execute(&set(&[c, g], Some(Down))).unwrap();
    let changes = execute_checked(&mut s.editor, &Command::DeleteEvent(c));
    assert!(changes.removed().contains(&ObjectRef::Stem(c)));
    assert_eq!(s.stems(), vec![(g, Down)]);
}

/// N1: removing the last notehead of a chord deletes the chord, and with it its choice.
#[test]
fn removing_the_last_notehead_deletes_the_choice() {
    let mut s = score();
    let (c, note) = (s.c, s.c_note);
    s.editor.execute(&set(&[c], Some(Up))).unwrap();
    execute_checked(
        &mut s.editor,
        &Command::ChangeEvent {
            event: c,
            change: EventChange::RemoveNote(note),
        },
    );
    assert_eq!(s.stems(), Vec::new());
}

/// M9 and N1: a grace chord takes a choice of its own; deleting its main chord deletes the grace
/// chord and both choices.
#[test]
fn grace_chords_take_a_choice_and_go_with_their_main_chord() {
    let mut s = score();
    let (grace, e) = (s.grace, s.e);
    execute_checked(&mut s.editor, &set(&[grace], Some(Down)));
    execute_checked(&mut s.editor, &set(&[e], Some(Up)));
    assert_eq!(s.stems(), vec![(grace, Down), (e, Up)]);
    execute_checked(&mut s.editor, &Command::DeleteEvent(e));
    assert_eq!(s.stems(), Vec::new());
}

/// N1: an overwrite that replaces a forced chord with a rest, and deleting a bar, delete the
/// choices of the chords they take away.
#[test]
fn overwriting_and_deleting_bars_delete_the_choices() {
    let mut s = score();
    let (c, g, whole) = (s.c, s.g, s.whole);
    s.editor.execute(&set(&[c, g, whole], Some(Up))).unwrap();
    let rest = Command::Overwrite(NewEvent {
        at: Placement::new(s.voice, s.bars[0], Duration::ZERO),
        body: NewBody::Rest(RestValue::Value(value(BaseValue::Quarter))),
    });
    execute_checked(&mut s.editor, &rest);
    assert_eq!(s.stems(), vec![(g, Up), (whole, Up)]);
    execute_checked(
        &mut s.editor,
        &Command::DeleteBars {
            at: BarIndex::new(1),
            count: 1,
        },
    );
    assert_eq!(s.stems(), vec![(g, Up)]);
}

/// A chord that moves, or whose pitch changes, keeps its choice: it belongs to the event.
#[test]
fn a_moved_or_changed_chord_keeps_its_choice() {
    let mut s = score();
    let (g, whole) = (s.g, s.whole);
    let note = s
        .doc()
        .event(whole)
        .unwrap()
        .event()
        .chord()
        .unwrap()
        .notes()
        .next()
        .unwrap()
        .id();
    s.editor.execute(&set(&[g, whole], Some(Down))).unwrap();
    execute_checked(
        &mut s.editor,
        &Command::ChangeEvent {
            event: whole,
            change: EventChange::Pitch {
                note,
                pitch: pitch(Step::A, 4),
            },
        },
    );
    // G moves to beat 2, where the rest was.
    let rest = s.rest;
    s.editor.execute(&Command::DeleteEvent(rest)).unwrap();
    execute_checked(
        &mut s.editor,
        &Command::ChangeEvent {
            event: g,
            change: EventChange::Move {
                bar: s.bars[0],
                offset: d(1, 4),
            },
        },
    );
    assert_eq!(s.stems(), vec![(g, Down), (whole, Down)]);
}

/// Rule 17 in the builder, the loader and `validate`: a choice on a rest is refused, a choice on a
/// missing event too, and the description lists the choices by event ID.
#[test]
fn the_builder_and_the_loader_keep_the_choices_on_chords() {
    let s = score();
    let mut parts = s.doc().to_parts();
    assert_eq!(parts.stems, Vec::new());
    // Two choices, by event ID: loads, and saves back the same.
    parts.stems = vec![(s.c, Up), (s.g, Down)];
    let doc = Document::from_parts(&parts).unwrap();
    assert_eq!(doc.stems(), parts.stems);
    assert_eq!(doc.to_parts(), parts);
    // Out of ID order: not canonical.
    let mut reversed = parts.clone();
    reversed.stems.reverse();
    assert_eq!(
        Document::from_parts(&reversed).unwrap_err(),
        DocumentError::NotCanonical
    );
    // On a rest, and on an event that does not exist.
    let mut on_rest = parts.clone();
    on_rest.stems = vec![(s.rest, Up)];
    assert_eq!(
        Document::from_parts(&on_rest).unwrap_err(),
        DocumentError::Invalid(Violation::StemOnRest(s.rest))
    );
    let mut missing = parts;
    let unknown = EventId::from_counter(std::num::NonZeroU64::new(9_999).unwrap());
    missing.stems = vec![(unknown, Down)];
    assert_eq!(
        Document::from_parts(&missing).unwrap_err(),
        DocumentError::UnknownEvent(unknown)
    );
    // `validate` sees a dangling choice too (only a raw edit could leave one).
    let mut dangling = s.doc().clone();
    dangling.stems.insert(s.rest, Up);
    assert_eq!(
        dangling.validate(),
        Err(DocumentError::Invalid(Violation::StemOnRest(s.rest)))
    );
}

/// The direction's helpers: flipped, and the conversions to and from the engraver's "up?".
#[test]
fn directions_flip_and_convert() {
    assert_eq!(Up.flipped(), Down);
    assert_eq!(Down.flipped(), Up);
    assert!(Up.is_up());
    assert!(!Down.is_up());
    assert_eq!(StemDirection::from_up(true), Up);
    assert_eq!(StemDirection::from_up(false), Down);
}
