// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the forced system and page breaks in the model: the rules, the command, what the
//! change set reports and what happens to a break when its bar goes (ADR-0059; SCALETTA F2.20a3b,
//! the owner's choices B1–B5).
//!
//! # What is checked
//! - B4: `SetBreak` puts, changes and removes a break, keeping its ID through a change; asking for
//!   what is already there records no step.
//! - Rule 15: never on the first bar, at most one per bar; each refusal with its typed violation,
//!   nothing changed.
//! - B2: a break stays with its bar when bars are inserted before it.
//! - B5: deleting bars deletes the breaks on them, and the break on the bar that becomes the first
//!   one; a meter rewrite that needs fewer bars deletes the breaks of the bars it drops.
//! - The change set reports the bar of the break and nothing about sound or cells (B9).
//! - The builder and the loader check the same rules.
//!
//! Every successful command goes through `execute_checked` (valid and consistent after it, undo
//! and redo exact); every refusal through `refused` (nothing changed, no step recorded). The
//! property test of `crate::command_tests` adds random break commands to every other command.

use orchestra_core_time::{BarIndex, Meter, MeterChange, MeterMap, Rational, Tempo};

use crate::breaks::{BreakKind, SystemBreak};
use crate::change::ChangeSet;
use crate::command::Command;
use crate::document::{Document, DocumentBuilder, DocumentError};
use crate::edit::ObjectRef;
use crate::editor::{CommandError, Editor};
use crate::editor_tests::assert_consistent;
use crate::id::{BarId, BreakId};
use crate::marks::Clef;
use crate::meter_command::MeterMode;
use crate::pitch::{Interval, Key, Mode};
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;
use crate::validate::Violation;

/// A document of `bars` empty bars of 4/4 with one flute. Returns it with its bar IDs.
fn score(bars: usize) -> (Document, Vec<BarId>) {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
    let initial = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let mut b =
        DocumentBuilder::new(meters, initial, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    for _ in 0..bars {
        b.add_bar().unwrap();
    }
    b.add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
        .unwrap();
    let doc = b.build().unwrap();
    let ids = doc.bars().ids().to_vec();
    (doc, ids)
}

/// The command that sets (or with `None` removes) the break before `bar`.
const fn set(bar: BarId, kind: Option<BreakKind>) -> Command {
    Command::SetBreak { bar, kind }
}

/// The breaks of the document as (bar position, kind), in bar order.
fn breaks(doc: &Document) -> Vec<(u32, BreakKind)> {
    let mut list: Vec<(u32, BreakKind)> = doc
        .breaks()
        .iter()
        .map(|b| (doc.bar_index(b.bar()).unwrap().get(), b.kind()))
        .collect();
    list.sort_unstable();
    list
}

/// Executes a command, then checks the document is valid and consistent, that undo gives back the
/// document from before and redo the one after. Returns what the command changed.
fn execute_checked(editor: &mut Editor, command: &Command) -> ChangeSet {
    let before = editor.document().clone();
    let changes = editor.execute(command).unwrap();
    let after = editor.document().clone();
    after.validate().unwrap();
    assert_consistent(&after);
    // The saved description loads back to the same document.
    assert!(
        Document::from_parts(&after.to_parts())
            .unwrap()
            .same_content(&after)
    );
    editor.undo().unwrap().unwrap();
    assert!(editor.document().same_content(&before), "undo differs");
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

/// Setting, changing and removing a break: one edit each, the ID kept through a change, the bar
/// reported by the change set and nothing else that engraving or playback would redo.
#[test]
fn a_break_is_set_changed_and_removed() {
    let (doc, bars) = score(6);
    let mut editor = Editor::new(doc);

    let changes = execute_checked(&mut editor, &set(bars[3], Some(BreakKind::System)));
    assert_eq!(breaks(editor.document()), [(3, BreakKind::System)]);
    let id = editor.document().breaks()[0].id();
    assert_eq!(changes.inserted(), [ObjectRef::Break(id)]);
    assert_eq!(changes.breaks_changed(), [bars[3]]);
    // B9: nothing about sound, cells, the form or the meter.
    assert_eq!(changes.cells(), []);
    assert_eq!(changes.dynamics_changed(), []);
    assert!(!changes.form_changed());
    assert_eq!(changes.meter_from(), None);
    assert_eq!(changes.tempo_from(), None);

    // A page break on the same bar replaces the system break, keeping its ID.
    let changes = execute_checked(&mut editor, &set(bars[3], Some(BreakKind::Page)));
    assert_eq!(changes.replaced(), [ObjectRef::Break(id)]);
    assert_eq!(breaks(editor.document()), [(3, BreakKind::Page)]);
    assert_eq!(editor.document().break_at(bars[3]).unwrap().id(), id);

    // Asking for what is there changes nothing and records no step.
    let steps = editor.undo_steps();
    let changes = editor
        .execute(&set(bars[3], Some(BreakKind::Page)))
        .unwrap();
    assert!(changes.is_empty());
    assert_eq!(editor.undo_steps(), steps);
    let changes = editor.execute(&set(bars[2], None)).unwrap();
    assert!(changes.is_empty());

    // Removing it.
    let changes = execute_checked(&mut editor, &set(bars[3], None));
    assert_eq!(changes.removed(), [ObjectRef::Break(id)]);
    assert_eq!(changes.breaks_changed(), [bars[3]]);
    assert_eq!(editor.document().breaks(), []);
}

/// Rule 15: never on the first bar, never on a bar the document does not have.
#[test]
fn never_on_the_first_bar() {
    let (doc, bars) = score(3);
    let mut editor = Editor::new(doc);
    assert_eq!(
        refused(&mut editor, &set(bars[0], Some(BreakKind::Page))),
        CommandError::Document(DocumentError::Invalid(Violation::BreakOnFirstBar(bars[0])))
    );
    let stranger = BarId::from_raw(u64::MAX).unwrap();
    assert_eq!(
        refused(&mut editor, &set(stranger, Some(BreakKind::System))),
        CommandError::Document(DocumentError::UnknownBar(stranger))
    );
    // Removing a break from the first bar, where there is none, is no refusal: nothing to do.
    assert!(editor.execute(&set(bars[0], None)).unwrap().is_empty());
}

/// B2: inserting bars before a break leaves it on its bar (by ID), now further on; inserting bars
/// at the very start leaves it alone too.
#[test]
fn a_break_stays_with_its_bar() {
    let (doc, bars) = score(4);
    let mut editor = Editor::new(doc);
    execute_checked(&mut editor, &set(bars[2], Some(BreakKind::System)));
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(1),
            count: 2,
        },
    );
    assert_eq!(breaks(editor.document()), [(4, BreakKind::System)]);
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(0),
            count: 1,
        },
    );
    assert_eq!(breaks(editor.document()), [(5, BreakKind::System)]);
    assert_eq!(editor.document().breaks()[0].bar(), bars[2]);
}

/// B5: deleting a run of bars deletes the breaks on it, keeps the others (moved back), and
/// deletes the break of the bar that becomes the first one when the run starts the score.
#[test]
fn a_break_goes_with_its_bar() {
    let (doc, bars) = score(8);
    let mut editor = Editor::new(doc);
    for (bar, kind) in [
        (2, BreakKind::System),
        (3, BreakKind::Page),
        (5, BreakKind::System),
    ] {
        execute_checked(&mut editor, &set(bars[bar], Some(kind)));
    }
    let gone = editor.document().break_at(bars[3]).unwrap().id();
    let changes = execute_checked(
        &mut editor,
        &Command::DeleteBars {
            at: BarIndex::new(3),
            count: 2,
        },
    );
    assert!(changes.removed().contains(&ObjectRef::Break(gone)));
    assert!(changes.breaks_changed().contains(&bars[3]));
    assert_eq!(
        breaks(editor.document()),
        [(2, BreakKind::System), (3, BreakKind::System)]
    );

    // Deleting the first two bars brings the bar of the first break to the start: it goes.
    let changes = execute_checked(
        &mut editor,
        &Command::DeleteBars {
            at: BarIndex::new(0),
            count: 2,
        },
    );
    assert!(changes.breaks_changed().contains(&bars[2]));
    assert_eq!(breaks(editor.document()), [(1, BreakKind::System)]);
}

/// B5 in a meter rewrite: four bars of 4/4 rewritten as 8/4 need two bars; the break of a bar
/// that stays is kept, the break of a bar dropped goes.
#[test]
fn a_rewrite_drops_the_breaks_of_the_bars_it_drops() {
    let (doc, bars) = score(4);
    let mut editor = Editor::new(doc);
    execute_checked(&mut editor, &set(bars[1], Some(BreakKind::System)));
    execute_checked(&mut editor, &set(bars[3], Some(BreakKind::Page)));
    execute_checked(
        &mut editor,
        &Command::ChangeMeter {
            bar: bars[0],
            change: Some(MeterChange::new(Meter::new(&[8], 4).unwrap())),
            mode: MeterMode::Rewrite,
        },
    );
    let doc = editor.document();
    assert_eq!(doc.bars().len(), 2);
    assert_eq!(breaks(doc), [(1, BreakKind::System)]);
}

/// The builder accepts breaks and checks rule 15 when it builds; the loader refuses a description
/// with two breaks on one bar, one on the first bar, or one naming a bar it does not have.
#[test]
fn builder_and_loader_check_the_same_rules() {
    let (doc, bars) = score(4);
    let mut parts = doc.to_parts();
    let next = parts.next_id.unwrap().get();
    let id = |raw: u64| BreakId::from_raw(raw).unwrap();
    parts.next_id = core::num::NonZeroU64::new(next + 2);
    parts.breaks = vec![
        SystemBreak::new(id(next), bars[1], BreakKind::System),
        SystemBreak::new(id(next + 1), bars[3], BreakKind::Page),
    ];
    let loaded = Document::from_parts(&parts).unwrap();
    assert_eq!(loaded.breaks(), parts.breaks);

    parts.breaks[1] = SystemBreak::new(id(next + 1), bars[1], BreakKind::Page);
    assert_eq!(
        Document::from_parts(&parts).unwrap_err(),
        DocumentError::Invalid(Violation::TwoBreaksOnBar(bars[1]))
    );
    parts.breaks[1] = SystemBreak::new(id(next + 1), bars[0], BreakKind::Page);
    assert_eq!(
        Document::from_parts(&parts).unwrap_err(),
        DocumentError::Invalid(Violation::BreakOnFirstBar(bars[0]))
    );
    let stranger = BarId::from_raw(u64::MAX).unwrap();
    parts.breaks[1] = SystemBreak::new(id(next + 1), stranger, BreakKind::Page);
    assert_eq!(
        Document::from_parts(&parts).unwrap_err(),
        DocumentError::UnknownBar(stranger)
    );

    // The builder: rule 15 at the end.
    let (doc, _) = score(1);
    let mut b = DocumentBuilder::new(
        doc.meter_map().clone(),
        doc.initial_tempo().1.clone(),
        doc.initial_key(),
    )
    .unwrap();
    let first = b.add_bar().unwrap();
    let second = b.add_bar().unwrap();
    b.add_break(second, BreakKind::System).unwrap();
    assert_eq!(b.build().unwrap().breaks().len(), 1);
    let mut b = DocumentBuilder::new(
        doc.meter_map().clone(),
        doc.initial_tempo().1.clone(),
        doc.initial_key(),
    )
    .unwrap();
    let first_again = b.add_bar().unwrap();
    b.add_bar().unwrap();
    b.add_break(first_again, BreakKind::System).unwrap();
    assert_eq!(
        b.build().unwrap_err(),
        DocumentError::Invalid(Violation::BreakOnFirstBar(first_again))
    );
    let _ = first;
}
