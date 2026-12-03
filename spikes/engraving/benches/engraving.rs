// SPDX-License-Identifier: GPL-3.0-or-later

//! Instruction counts (Gungraun, Callgrind; ADR-0016) of the measurements of `ANALYSIS.md` §12:
//! the deterministic twin of `src/bin/measure.rs`.
//!
//! Each case's argument expression builds the score, the editor, the engraver and runs the
//! command (so the `ChangeSet` is the real one) outside the measured region; only
//! `Engraver::apply` (or the full engraving) is counted. The engraver is returned so that its drop
//! is not counted either. These are single operations, not batches (ADR-0017 §4 asks for batches
//! in the product benchmarks; a spike measures the operation itself).

use std::hint::black_box;

use engraving::scenario::{clef_edit, editor_with_clef_at, insert_bar, middle, note_edit, score};
use engraving::{Breaking, Engraver, Params, Strategy, View};
use gungraun::prelude::*;
use orchestra_core_model::{ChangeSet, ClefSign, Command, Document, Editor};

/// Which edit a case measures.
#[derive(Clone, Copy)]
enum Edit {
    NoteMiddle,
    InsertBarStart,
    ClefWalk,
}

/// Everything `apply` needs, prepared outside the measured region.
struct Input {
    engraver: Engraver,
    editor: Editor,
    change: ChangeSet,
}

/// Builds the case: score, engraver, then the command through the editor.
fn setup(heavy: bool, view: View, strategy: Strategy, edit: Edit) -> Input {
    let mut editor = match edit {
        Edit::ClefWalk => {
            let e = Editor::new(score(heavy));
            let bar = middle(e.document());
            editor_with_clef_at(heavy, bar)
        }
        _ => Editor::new(score(heavy)),
    };
    let engraver = Engraver::new(
        editor.document(),
        view,
        strategy,
        Breaking::OptimalTail,
        Params::default(),
    );
    let command: Command = match edit {
        Edit::NoteMiddle => {
            let bar = middle(editor.document());
            note_edit(editor.document(), bar).expect("chord")
        }
        Edit::InsertBarStart => insert_bar(0),
        Edit::ClefWalk => clef_edit(editor.document(), 1, ClefSign::F),
    };
    let change = editor.execute(&command).expect("accepted");
    Input {
        engraver,
        editor,
        change,
    }
}

#[library_benchmark]
#[bench::note_page_cell_normal(setup(false, View::Page, Strategy::Cell, Edit::NoteMiddle))]
#[bench::note_page_column_normal(setup(false, View::Page, Strategy::Column, Edit::NoteMiddle))]
#[bench::note_continuous_normal(setup(false, View::Continuous, Strategy::Cell, Edit::NoteMiddle))]
#[bench::insert_page_normal(setup(false, View::Page, Strategy::Cell, Edit::InsertBarStart))]
#[bench::clef_page_normal(setup(false, View::Page, Strategy::Cell, Edit::ClefWalk))]
#[bench::note_page_cell_heavy(setup(true, View::Page, Strategy::Cell, Edit::NoteMiddle))]
#[bench::note_page_column_heavy(setup(true, View::Page, Strategy::Column, Edit::NoteMiddle))]
#[bench::note_continuous_heavy(setup(true, View::Continuous, Strategy::Cell, Edit::NoteMiddle))]
#[bench::insert_page_heavy(setup(true, View::Page, Strategy::Cell, Edit::InsertBarStart))]
#[bench::insert_continuous_heavy(setup(
    true,
    View::Continuous,
    Strategy::Cell,
    Edit::InsertBarStart
))]
#[bench::clef_page_heavy(setup(true, View::Page, Strategy::Cell, Edit::ClefWalk))]
fn apply(mut input: Input) -> Input {
    let stats = input
        .engraver
        .apply(input.editor.document(), black_box(&input.change));
    black_box(stats);
    input
}

#[library_benchmark]
#[bench::normal(score(false))]
#[bench::heavy(score(true))]
fn full(doc: Document) -> (Document, Engraver) {
    let engraver = Engraver::new(
        black_box(&doc),
        View::Page,
        Strategy::Cell,
        Breaking::OptimalTail,
        Params::default(),
    );
    (doc, engraver)
}

library_benchmark_group!(name = pipeline, benchmarks = [apply, full]);

main!(library_benchmark_groups = pipeline);
