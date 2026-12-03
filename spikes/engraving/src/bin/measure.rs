// SPDX-License-Identifier: GPL-3.0-or-later

//! Wall-clock times (on the development machine, an Intel N150, which the ROADMAP records as
//! weaker than the reference laptop of ADR-0007: these times are an upper bound), memory of the caches and the amount of recomputation of
//! every measurement of `ANALYSIS.md` §12. Instruction counts, the deterministic measure, come
//! from the Gungraun benchmark (`benches/engraving.rs`).
//!
//! Run with `cargo run --release -p engraving --bin measure`.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use engraving::scenario::{clef_edit, editor_with_clef_at, insert_bar, middle, note_edit, score};
use engraving::{
    Breaking, Column, Engraver, Params, Stats, Strategy, View, break_greedy, break_optimal,
};
use orchestra_core_model::{ClefSign, Command, Editor};

/// A global allocator that keeps the number of live heap bytes, to weigh the caches.
struct Counting;

/// Live heap bytes.
static LIVE: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards every call to the system allocator unchanged, only counting sizes.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size(), Ordering::Relaxed);
        // SAFETY: same contract as the caller's.
        unsafe { System.alloc(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size(), Ordering::Relaxed);
        // SAFETY: same contract as the caller's.
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// Milliseconds since `t`.
fn ms(t: Instant) -> f64 {
    t.elapsed().as_secs_f64() * 1000.0
}

/// The median of some timings.
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).expect("no NaN"));
    v[v.len() / 2]
}

/// Runs `command` then undoes it, `rounds` times, timing only `Engraver::apply` for both; returns
/// the median time of the edit, of the undo, and the stats of the first edit.
fn edit_and_undo(
    engraver: &mut Engraver,
    editor: &mut Editor,
    command: &dyn Fn(&Editor) -> Command,
    rounds: usize,
) -> (f64, f64, Stats) {
    let mut doing = Vec::new();
    let mut undoing = Vec::new();
    let mut first = None;
    for _ in 0..rounds {
        let c = command(editor);
        let change = editor.execute(&c).expect("edit accepted");
        let t = Instant::now();
        let stats = engraver.apply(editor.document(), &change);
        doing.push(ms(t));
        first.get_or_insert(stats);
        let change = editor.undo().expect("undo").expect("a step");
        let t = Instant::now();
        engraver.apply(editor.document(), &change);
        undoing.push(ms(t));
    }
    (
        median(doing),
        median(undoing),
        first.expect("at least one round"),
    )
}

/// One line of the report.
fn report(name: &str, (edit, undo, s): (f64, f64, Stats)) {
    println!(
        "  {name:<34} edit {edit:>7.3} ms  undo {undo:>7.3} ms | contexts {:>5} cells {:>5} columns {:>4} rebroken from {:>5} systems built {:>3} reused {:>3}",
        s.contexts_checked,
        s.cells,
        s.columns,
        s.rebroken_from.map_or("-".to_string(), |b| b.to_string()),
        s.systems,
        s.systems_reused
    );
}

fn main() {
    println!(
        "sizes: Item {} B, Placed {} B, Cell {} B (+ vectors), Column {} B (+ vectors), System {} B",
        std::mem::size_of::<engraving::Item>(),
        std::mem::size_of::<engraving::Placed>(),
        std::mem::size_of::<engraving::Cell>(),
        std::mem::size_of::<Column>(),
        std::mem::size_of::<engraving::System>()
    );
    let rounds = 11;
    for heavy in [false, true] {
        let label = if heavy {
            "HEAVY (1000 bars x 30 staves)"
        } else {
            "NORMAL (100 bars x 10 staves)"
        };
        println!("\n=== {label} ===");
        for (view, strategy, breaking) in [
            (View::Page, Strategy::Cell, Breaking::OptimalTail),
            (View::Page, Strategy::Column, Breaking::OptimalTail),
            (View::Page, Strategy::Cell, Breaking::Greedy),
            (View::Page, Strategy::Cell, Breaking::OptimalFull),
            (View::Continuous, Strategy::Cell, Breaking::OptimalTail),
        ] {
            println!("\n{view:?} / {strategy:?} / {breaking:?}");
            let doc = score(heavy);
            let before = LIVE.load(Ordering::Relaxed);
            let t = Instant::now();
            let engraver = Engraver::new(&doc, view, strategy, breaking, Params::default());
            let full = ms(t);
            let bytes = LIVE.load(Ordering::Relaxed) - before;
            let cells = engraver.cells.len();
            println!(
                "  full engraving {full:>9.2} ms | caches {:>7.1} MB ({:>5} bytes per cell, {cells} cells) | {} systems, {} placed items, {} cell items",
                bytes as f64 / 1e6,
                bytes / cells,
                engraver.systems.len(),
                engraver.placed_items(),
                engraver
                    .cells
                    .values()
                    .map(|c| c.items.len())
                    .sum::<usize>(),
            );
            drop(doc);

            let mut editor = Editor::new(score(heavy));
            let mut engraver = Engraver::new(
                editor.document(),
                view,
                strategy,
                breaking,
                Params::default(),
            );
            let bar = middle(editor.document());
            report(
                "one note, middle bar",
                edit_and_undo(
                    &mut engraver,
                    &mut editor,
                    &|e| note_edit(e.document(), bar).expect("chord"),
                    rounds,
                ),
            );
            report(
                "one note, bar 2",
                edit_and_undo(
                    &mut engraver,
                    &mut editor,
                    &|e| note_edit(e.document(), 2).expect("chord"),
                    rounds,
                ),
            );
            report(
                "insert a bar at the start",
                edit_and_undo(&mut engraver, &mut editor, &|_| insert_bar(0), rounds),
            );
            report(
                "insert a bar in the middle",
                edit_and_undo(&mut engraver, &mut editor, &|_| insert_bar(bar), rounds),
            );
            // Early cutoff: a clef at bar 1, with another clef already at the middle bar.
            let mut editor = editor_with_clef_at(heavy, bar);
            let mut engraver = Engraver::new(
                editor.document(),
                view,
                strategy,
                breaking,
                Params::default(),
            );
            report(
                "clef at bar 1, next clef mid-score",
                edit_and_undo(
                    &mut engraver,
                    &mut editor,
                    &|e| clef_edit(e.document(), 1, ClefSign::F),
                    rounds,
                ),
            );
        }

        // Where the time of a full engraving goes.
        for view in [View::Page, View::Continuous] {
            let doc = score(heavy);
            let mut sum = [0.0; 4];
            for _ in 0..3 {
                let (_, t) = Engraver::new_timed(&doc, view, Params::default());
                for k in 0..4 {
                    sum[k] += t[k] / 3.0;
                }
            }
            println!(
                "\nfull engraving by stage, {view:?}: S1 cells {:.2} ms, S2 columns {:.2} ms, S3 breaking {:.2} ms, S4 systems {:.2} ms",
                sum[0], sum[1], sum[2], sum[3]
            );
        }

        // Breaking alone, on the columns of the score.
        let doc = score(heavy);
        let engraver = Engraver::new(
            &doc,
            View::Page,
            Strategy::Cell,
            Breaking::OptimalTail,
            Params::default(),
        );
        let cols: Vec<&Column> = engraver.bars.iter().map(|b| &engraver.columns[b]).collect();
        let p = Params::default();
        let time = |f: &dyn Fn() -> Vec<usize>| {
            let mut v = Vec::new();
            let mut out = Vec::new();
            for _ in 0..rounds {
                let t = Instant::now();
                out = f();
                v.push(ms(t));
            }
            (median(v), out.len())
        };
        let n = cols.len();
        println!("\nbreaking only ({n} bars):");
        let (t, k) = time(&|| break_greedy(&cols, 0, &p));
        println!("  greedy from bar 0          {t:>8.3} ms, {k} systems");
        let (t, k) = time(&|| break_optimal(&cols, 0, &p));
        println!("  optimal from bar 0         {t:>8.3} ms, {k} systems");
        let (t, k) = time(&|| break_optimal(&cols, n / 2, &p));
        println!("  optimal from the middle    {t:>8.3} ms, {k} systems");
        let (t, k) = time(&|| break_optimal(&cols, n.saturating_sub(20), &p));
        println!("  optimal, last 20 bars      {t:>8.3} ms, {k} systems");
    }
}
