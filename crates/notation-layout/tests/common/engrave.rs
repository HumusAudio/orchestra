// SPDX-License-Identifier: GPL-3.0-or-later

//! Engraving a whole document from scratch, for the measurements of F2.18c2: every cell (S1) of
//! every staff, each with the context its previous cell passes on, then every bar's columns (S2).
//! Shared by the memory test, the golden test and the benchmarks (included with `#[path]`); the
//! incremental engine of F2.18b2 will do the same with caches.

use orchestra_core_model::{Document, StaffId};
use orchestra_core_time::{BarIndex, Duration};
use orchestra_notation_layout::cell::{self, Cell, Options};
use orchestra_notation_layout::column::{BarColumns, SpacingRule};

/// Every staff of the document, top to bottom.
pub(crate) fn staves(doc: &Document) -> Vec<StaffId> {
    doc.tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
        })
        .collect()
}

/// Every cell, `[staff][bar]`.
pub(crate) fn cells(doc: &Document, staves: &[StaffId]) -> Vec<Vec<Cell>> {
    let options = Options::default();
    staves
        .iter()
        .map(|&staff| {
            let mut row: Vec<Cell> = Vec::with_capacity(doc.bars().len());
            for index in 0..doc.bars().len() {
                let bar = BarIndex::new(u32::try_from(index).unwrap_or(u32::MAX));
                let Some(ctx) = cell::context(doc, staff, bar, row.last(), options) else {
                    break;
                };
                row.push(cell::engrave(doc, staff, bar, ctx, options));
            }
            row
        })
        .collect()
}

/// Every bar's columns, from the cells of [`cells`].
pub(crate) fn columns(doc: &Document, cells: &[Vec<Cell>]) -> Vec<BarColumns> {
    (0..doc.bars().len())
        .map(|b| {
            let bar_cells: Vec<&Cell> = cells.iter().filter_map(|row| row.get(b)).collect();
            let length = u32::try_from(b)
                .ok()
                .and_then(|i| doc.meter_map().bar_length(BarIndex::new(i)).ok())
                .unwrap_or(Duration::ZERO);
            BarColumns::build(&bar_cells, length, SpacingRule::default())
        })
        .collect()
}
