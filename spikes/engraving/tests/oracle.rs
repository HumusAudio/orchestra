// SPDX-License-Identifier: GPL-3.0-or-later

//! The oracle of the prototype: after every edit, the incrementally updated caches must be
//! **identical** (every cell, every column, every system, bit for bit) to a fresh engraving of the
//! edited document with the same partition into systems. If the invalidation of `ANALYSIS.md` §4
//! missed something, a cell or a system differs here.

use engraving::scenario::{clef_edit, insert_bar, middle, note_edit, score};
use engraving::{Breaking, Engraver, Params, Strategy, View};
use orchestra_core_model::{ClefSign, Command, Editor};

/// Checks the incremental engraver against the oracle, with a readable failure.
fn check(engraver: &Engraver, editor: &Editor, step: &str) {
    let fresh = engraver.rebuilt_like(editor.document());
    assert_eq!(engraver.bars, fresh.bars, "{step}: bar order");
    for (key, cell) in &fresh.cells {
        assert_eq!(engraver.cells.get(key), Some(cell), "{step}: cell {key:?}");
    }
    assert_eq!(
        engraver.cells.len(),
        fresh.cells.len(),
        "{step}: cell count"
    );
    for (key, column) in &fresh.columns {
        assert_eq!(
            engraver.columns.get(key),
            Some(column),
            "{step}: column {key:?}"
        );
    }
    assert_eq!(
        engraver.systems.len(),
        fresh.systems.len(),
        "{step}: system count"
    );
    for (k, (a, b)) in engraver.systems.iter().zip(&fresh.systems).enumerate() {
        assert_eq!(a, b, "{step}: system {k}");
    }
}

/// Runs one command, updates the engraver from its `ChangeSet`, checks.
fn run(engraver: &mut Engraver, editor: &mut Editor, command: &Command, step: &str) {
    let change = editor.execute(command).expect(step);
    engraver.apply(editor.document(), &change);
    check(engraver, editor, step);
}

/// Undoes one step, updates, checks.
fn undo(engraver: &mut Engraver, editor: &mut Editor, step: &str) {
    let change = editor.undo().expect(step).expect("something to undo");
    engraver.apply(editor.document(), &change);
    check(engraver, editor, step);
}

/// The whole sequence on one view, strategy and breaking.
fn sequence(view: View, strategy: Strategy, breaking: Breaking) {
    let mut editor = Editor::new(score(false));
    let mut engraver = Engraver::new(
        editor.document(),
        view,
        strategy,
        breaking,
        Params::default(),
    );
    check(&engraver, &editor, "initial");

    let bar = middle(editor.document());
    let command = note_edit(editor.document(), bar).expect("a chord in the middle bar");
    run(&mut engraver, &mut editor, &command, "note");
    let command = note_edit(editor.document(), 3).expect("a chord in bar 3");
    run(&mut engraver, &mut editor, &command, "note 3");
    let command = clef_edit(editor.document(), 60, ClefSign::C);
    run(&mut engraver, &mut editor, &command, "clef 60");
    let command = clef_edit(editor.document(), 10, ClefSign::F);
    run(&mut engraver, &mut editor, &command, "clef 10");
    run(&mut engraver, &mut editor, &insert_bar(0), "insert 0");
    run(&mut engraver, &mut editor, &insert_bar(37), "insert 37");
    let command = note_edit(editor.document(), 40).expect("a chord in bar 40");
    run(&mut engraver, &mut editor, &command, "note 40");
    for k in 0..7 {
        undo(&mut engraver, &mut editor, &format!("undo {k}"));
    }
    // After undoing everything, the caches equal the very first engraving's cells.
    let first = Engraver::new(
        editor.document(),
        view,
        strategy,
        breaking,
        Params::default(),
    );
    assert_eq!(engraver.cells, first.cells, "all undone: cells");
}

#[test]
fn page_optimal_tail_cells() {
    sequence(View::Page, Strategy::Cell, Breaking::OptimalTail);
}

#[test]
fn page_greedy_columns() {
    sequence(View::Page, Strategy::Column, Breaking::Greedy);
}

#[test]
fn page_optimal_full_cells() {
    sequence(View::Page, Strategy::Cell, Breaking::OptimalFull);
}

#[test]
fn continuous_cells() {
    sequence(View::Continuous, Strategy::Cell, Breaking::OptimalTail);
}

/// The deterministic log2 against the platform's, on the values the spacing uses.
#[test]
fn log2_is_close() {
    for k in 1..=4096 {
        let x = k as f32 / 64.0;
        let a = engraving::log2_det(x);
        let b = x.log2();
        assert!((a - b).abs() < 2e-6, "log2({x}): {a} vs {b}");
    }
}
