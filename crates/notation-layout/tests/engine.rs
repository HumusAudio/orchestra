// SPDX-License-Identifier: GPL-3.0-or-later

//! The incremental engine (F2.18b2a, decision E6): edits through the real `Editor` on the plain
//! reference score (100 bars × 10 staves), each followed by undo and redo. After every step the
//! engraver's caches must equal a fresh engraving of the document, cell by cell and bar by bar,
//! and the work it reports must stay local to the edit. The property-based version, with random
//! commands, is F2.18b2b.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a refused command or a missing object fails the test"
)]

use orchestra_core_model::{
    Alteration, Clef, ClefSign, Command, Editor, EventChange, Key, MarkSpec, Mode, Pitch,
    ScorePoint, Step,
};
use orchestra_core_time::BarIndex;
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::{Engraver, Update};
use orchestra_test_scores::{Instruments, Size, plain};

/// Checks that `engraver` holds exactly what a fresh engraving of the editor's document holds.
fn check(engraver: &Engraver, editor: &Editor, step: &str) {
    let doc = editor.document();
    let fresh = Engraver::new(doc, Options::default());
    assert_eq!(engraver.bars(), fresh.bars(), "{step}: bar order");
    assert_eq!(
        engraver.cell_count(),
        fresh.cell_count(),
        "{step}: cell count"
    );
    for &bar in fresh.bars() {
        for &staff in fresh.staves() {
            assert_eq!(
                engraver.cell(staff, bar),
                fresh.cell(staff, bar),
                "{step}: cell of staff {staff:?}, bar {bar:?}"
            );
        }
        assert_eq!(
            engraver.columns(bar),
            fresh.columns(bar),
            "{step}: columns of {bar:?}"
        );
    }
}

/// Runs `command`, applies its change, checks; then undo and redo, each applied and checked.
/// Returns the update of the command itself.
fn run(engraver: &mut Engraver, editor: &mut Editor, command: &Command, step: &str) -> Update {
    let change = editor.execute(command).expect(step);
    let update = engraver.apply(editor.document(), &change);
    check(engraver, editor, step);
    let undo = editor.undo().expect("undo").expect("a step to undo");
    engraver.apply(editor.document(), &undo);
    check(engraver, editor, &format!("{step}, undone"));
    let redo = editor.redo().expect("redo").expect("a step to redo");
    engraver.apply(editor.document(), &redo);
    check(engraver, editor, &format!("{step}, redone"));
    update
}

/// A fresh editor and engraver on the normal plain score.
fn setup() -> (Editor, Engraver) {
    let editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let engraver = Engraver::new(editor.document(), Options::default());
    (editor, engraver)
}

/// The first chord of the last track's first voice in bar `bar`: (event, its first note, pitch).
fn first_chord(
    editor: &Editor,
    bar: u32,
) -> (orchestra_core_model::EventId, orchestra_core_model::NoteId) {
    let tracks = editor.document().tracks();
    let voice = &tracks.last().expect("a track").instrument().voices()[0];
    let placed = voice
        .events_at(BarIndex::new(bar))
        .iter()
        .find(|p| p.event().chord().is_some())
        .expect("a chord in the bar");
    let note = placed
        .event()
        .chord()
        .and_then(|c| c.notes().next())
        .expect("a note");
    (placed.event().id(), note.id())
}

#[test]
fn one_note_recomputes_one_cell_and_one_column() {
    let (mut editor, mut engraver) = setup();
    let (event, note) = first_chord(&editor, 50);
    let pitch = Pitch::new(Step::F, Alteration::chromatic(1).expect("sharp"), 5);
    let command = Command::ChangeEvent {
        event,
        change: EventChange::Pitch { note, pitch },
    };
    let update = run(&mut engraver, &mut editor, &command, "one note");
    // The last track has one staff: one cell, its bar's columns, one context check for the next
    // bar (unchanged, so the walk stops).
    assert_eq!(update.cells, 1, "{update:?}");
    assert_eq!(update.columns, 1, "{update:?}");
    assert!(update.contexts <= 1, "{update:?}");
    assert_eq!(update.changed_bars.len(), 1);
}

#[test]
fn a_clef_change_walks_to_the_next_clef_and_stops() {
    let (mut editor, mut engraver) = setup();
    let staff = editor
        .document()
        .tracks()
        .last()
        .expect("track")
        .instrument()
        .staves()[0]
        .id();
    let at = |editor: &Editor, bar: u32| {
        ScorePoint::start_of(
            editor
                .document()
                .bars()
                .id_at(BarIndex::new(bar))
                .expect("bar"),
        )
    };
    // A clef at bar 60, then one at bar 10: the second walk stops at bar 60.
    let alto = Clef::new(ClefSign::C, 3, 0).expect("alto");
    let bass = Clef::new(ClefSign::F, 4, 0).expect("bass");
    let first = Command::AddMark(MarkSpec::Clef {
        staff,
        at: at(&editor, 60),
        clef: alto,
    });
    run(&mut engraver, &mut editor, &first, "clef at 60");
    let second = Command::AddMark(MarkSpec::Clef {
        staff,
        at: at(&editor, 10),
        clef: bass,
    });
    let update = run(&mut engraver, &mut editor, &second, "clef at 10");
    // Bars 10..59 of one staff, and one context check at bar 60 that stops the walk.
    assert_eq!(update.cells, 50, "{update:?}");
    assert!(update.contexts <= 51, "{update:?}");
}

#[test]
fn a_key_change_walks_every_staff_to_the_end() {
    let (mut editor, mut engraver) = setup();
    let bar = editor
        .document()
        .bars()
        .id_at(BarIndex::new(90))
        .expect("bar 90");
    let command = Command::AddMark(MarkSpec::Key {
        at: ScorePoint::start_of(bar),
        key: Key::traditional(-3, Mode::Major).expect("E flat"),
    });
    let update = run(&mut engraver, &mut editor, &command, "key at 90");
    // Ten staves, bars 90..99.
    assert_eq!(update.cells, 100, "{update:?}");
    assert_eq!(update.widths_from, Some(BarIndex::new(90)));
}

#[test]
fn bars_inserted_and_deleted_touch_only_the_new_bars_and_their_neighbours() {
    let (mut editor, mut engraver) = setup();
    let insert = Command::InsertBars {
        at: BarIndex::new(30),
        count: 2,
    };
    let update = run(&mut engraver, &mut editor, &insert, "insert two bars at 30");
    // Two empty bars on ten staves; the bar after them has an unchanged context.
    assert_eq!(update.cells, 20, "{update:?}");
    let delete = Command::DeleteBars {
        at: BarIndex::new(70),
        count: 3,
    };
    let update = run(
        &mut engraver,
        &mut editor,
        &delete,
        "delete three bars at 70",
    );
    // No cell is engraved again unless a context changed after the hole.
    assert!(update.cells <= 10, "{update:?}");
}
