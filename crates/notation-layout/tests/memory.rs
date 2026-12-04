// SPDX-License-Identifier: GPL-3.0-or-later

//! Memory of the engraving caches per cell (F2.18c2, decision M2; ADR-0056 EG9).
//!
//! The prototype of F2.16 kept about 3.5 KB per (staff, bar) cell, 107 MB for the heavy score,
//! with 40-byte items stored twice. This test engraves the plain reference scores (ADR-0031) from
//! scratch, cells and columns, and measures the live heap they hold, per cell, with the allocation
//! counter of `orchestra-test-support` (ADR-0016): bytes allocated minus bytes freed on this
//! thread while the caches are built, with the caches still alive. It prints where the bytes go
//! (run with `--nocapture`) and fails above [`CEILING`].
//!
//! Measured on 2026-12-03: 1 397 bytes per cell on the normal score, 1 340 on the heavy one (about
//! 40 MB for its 30 000 cells): items 352, columns 365, event spans 221, the cell itself 176. After
//! the compaction of F2.18b2a (columns 64 → 40 bytes, spans 32 → 24): 1 203 and 1 148 (about 34 MB
//! heavy). F2.19a1 and F2.19a2 added a vector to beam groups and one to cells (1 250 and 1 192);
//! F2.19a2b turned every vector of a cell and of its beam groups into a boxed slice (16 bytes
//! instead of 24; the cell itself 200 → 144 bytes): 1 157 and 1 105 (about 33 MB heavy).

#[path = "common/engrave.rs"]
mod engrave;

use orchestra_notation_layout::cell::{Cell, Column};
use orchestra_notation_layout::item::Item;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_test_support::thread_stats;

orchestra_test_support::install_counting_allocator!();

/// The most bytes per cell the caches may hold: 1 500 approved by the owner in F2.18c2; lowered
/// to 1 300 after the compaction of F2.18b2a (measured 1 203 and 1 148); lowered to 1 250 after
/// F2.19a2b (measured 1 157 and 1 105), approved by the owner.
const CEILING: i128 = 1_250;

/// What one measurement found.
struct Measured {
    /// Cells engraved.
    cells: usize,
    /// Live heap bytes per cell.
    per_cell: i128,
    /// Total items, columns and event spans, for the breakdown.
    items: usize,
    columns: usize,
    spans: usize,
}

/// Engraves a plain score of `size` from scratch and measures its caches.
fn measure(size: Size) -> Measured {
    let doc = plain(size, Instruments::Plain);
    let staves = engrave::staves(&doc);
    let before = thread_stats();
    let cells = engrave::cells(&doc, &staves);
    let columns = engrave::columns(&doc, &cells);
    let grown = thread_stats().since(&before).net_bytes();
    let all = || cells.iter().flatten();
    let count: usize = all().count();
    let measured = Measured {
        cells: count,
        per_cell: grown / i128::try_from(count.max(1)).unwrap_or(1),
        items: all().map(|c: &Cell| c.items.len()).sum(),
        columns: all().map(|c: &Cell| c.columns.len()).sum(),
        spans: all().map(|c: &Cell| c.spans.len()).sum(),
    };
    // The caches stay alive until here, so the measurement counts them.
    drop((cells, columns));
    measured
}

#[test]
fn the_caches_stay_small_per_cell() {
    for size in [Size::Normal, Size::Heavy] {
        let m = measure(size);
        let per = |n: usize| n / m.cells.max(1);
        println!(
            "{size:?}: {} cells, {} bytes per cell; per cell about {} items × {} B, {} columns × \
             {} B, {} spans × {} B, the cell itself {} B",
            m.cells,
            m.per_cell,
            per(m.items),
            size_of::<Item>(),
            per(m.columns),
            size_of::<Column>(),
            per(m.spans),
            size_of::<orchestra_notation_layout::cell::Span>(),
            size_of::<Cell>(),
        );
        assert!(
            m.per_cell <= CEILING,
            "{size:?}: {} bytes per cell, above the ceiling of {CEILING}",
            m.per_cell
        );
    }
}
