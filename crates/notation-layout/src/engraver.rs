// SPDX-License-Identifier: GPL-3.0-or-later

//! # The incremental engine: cells and columns kept, updated from the `ChangeSet` (F2.18b2a)
//!
//! An [`Engraver`] holds the engraving caches of one document (ADR-0056 EG1–EG3): every cell (S1)
//! keyed by (`StaffId`, `BarId`) and every bar's columns (S2) keyed by `BarId`. Keys are IDs, never
//! indices, so inserting a bar shifts no cached cell. [`Engraver::new`] engraves everything once;
//! after each command, undo or redo, [`Engraver::apply`] takes the editor's `ChangeSet` and
//! recomputes only what the change can reach:
//!
//! | `ChangeSet` entry | Recomputed |
//! |---|---|
//! | a (voice, bar) cell | the cells of every staff of the voice's instrument in that bar (an event may have changed staff), then that bar's columns |
//! | a clef change (inserted, moved, removed) | that staff's cells from the bar of the change on, until the context a cell reads is unchanged (the **early cutoff**, EG2) |
//! | a key change or a key override | the cells of every staff (of the instrument, for an override) from the change's bar on, with the early cutoff |
//! | the initial key | every staff from the first bar, with the early cutoff |
//! | `meter_from` | every staff from that bar, with the early cutoff |
//! | bars inserted or removed | new cells engraved, removed ones dropped, contexts checked from the first moved bar |
//! | tempo marks, form, dynamics, slurs | nothing in S1/S2 (barlines are placed in S4; spanners come with F2.19) |
//!
//! A removed or moved clef or key change is named by ID alone in the `ChangeSet`, and the document
//! no longer says where it was: the engraver keeps an **index of what it drew** (EG3), the bar of
//! every clef and key change, to find the old place. A change of the staves (an instrument added
//! or removed) or of the options engraves everything again (EG12: "not one note").
//!
//! [`Update`] tells what was recomputed: the bars whose cells or columns changed (what S4 must
//! draw again), the first bar whose columns changed (where line breaking must start again, F2.20),
//! and counts, so tests and benchmarks can check that an edit stays local.
//!
//! ## Cost
//! One note: its instrument's cells in one bar (a handful), one column, plus one context check
//! per staff of the instrument to see that the next bar is unaffected. A clef change: the cells of
//! one staff up to the next clef change. Lookups are hash maps keyed by IDs: O(1) on average.

use orchestra_core_model::{
    BarId, ChangeSet, ClefId, Document, IdMap, IdSet, InstrumentId, KeyChangeId, ObjectRef, StaffId,
};
use orchestra_core_time::BarIndex;

use crate::cell::{self, Cell, Options};
use crate::column::BarColumns;

/// What one [`Engraver::apply`] recomputed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Update {
    /// Everything was engraved again (the staves or the bars could not be followed).
    pub rebuilt: bool,
    /// Cells engraved again.
    pub cells: usize,
    /// Contexts compared to decide whether to go on (the early cutoff's work).
    pub contexts: usize,
    /// Bars whose columns were built again.
    pub columns: usize,
    /// The bars whose cells or columns changed, in bar order: S4 draws them again.
    pub changed_bars: Vec<BarId>,
    /// The first bar whose columns changed, if any: line breaking starts again from its system.
    pub widths_from: Option<BarIndex>,
}

/// The engraving caches of one document.
#[derive(Debug, Clone)]
pub struct Engraver {
    /// The layout's options (written or concert pitch).
    options: Options,
    /// Every staff, top to bottom, when last updated.
    staves: Vec<StaffId>,
    /// The instrument of each staff, same order.
    instruments: Vec<InstrumentId>,
    /// The bar order when last updated.
    bars: Vec<BarId>,
    /// S1: one cell per (staff, bar).
    cells: IdMap<(StaffId, BarId), Cell>,
    /// S2: one entry per bar.
    columns: IdMap<BarId, BarColumns>,
    /// Where each clef change was drawn: its staff and bar (EG3).
    clef_index: IdMap<ClefId, (StaffId, BarId)>,
    /// Where each key change or key override was: its bar, and the instrument for an override.
    key_index: IdMap<KeyChangeId, (BarId, Option<InstrumentId>)>,
}

impl Engraver {
    /// Engraves `doc` from scratch: every cell, every bar's columns, the indexes.
    #[must_use]
    pub fn new(doc: &Document, options: Options) -> Self {
        let mut engraver = Self {
            options,
            staves: Vec::new(),
            instruments: Vec::new(),
            bars: Vec::new(),
            cells: IdMap::default(),
            columns: IdMap::default(),
            clef_index: IdMap::default(),
            key_index: IdMap::default(),
        };
        engraver.rebuild(doc);
        engraver
    }

    /// The layout's options.
    #[must_use]
    pub const fn options(&self) -> Options {
        self.options
    }

    /// Every staff, top to bottom.
    #[must_use]
    pub fn staves(&self) -> &[StaffId] {
        &self.staves
    }

    /// The bars in order.
    #[must_use]
    pub fn bars(&self) -> &[BarId] {
        &self.bars
    }

    /// The cell of (`staff`, `bar`). O(1) on average.
    #[must_use]
    pub fn cell(&self, staff: StaffId, bar: BarId) -> Option<&Cell> {
        self.cells.get(&(staff, bar))
    }

    /// The columns of `bar`. O(1) on average.
    #[must_use]
    pub fn columns(&self, bar: BarId) -> Option<&BarColumns> {
        self.columns.get(&bar)
    }

    /// How many cells are cached.
    #[must_use]
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// Engraves everything again (used by `new` and when a change cannot be followed).
    fn rebuild(&mut self, doc: &Document) {
        self.staves.clear();
        self.instruments.clear();
        for track in doc.tracks() {
            let instrument = track.instrument();
            for staff in instrument.staves() {
                self.staves.push(staff.id());
                self.instruments.push(instrument.id());
            }
        }
        self.bars = doc.bars().ids().to_vec();
        self.cells.clear();
        self.columns.clear();
        for s in 0..self.staves.len() {
            for b in 0..self.bars.len() {
                self.engrave_cell(doc, s, b);
            }
        }
        for b in 0..self.bars.len() {
            self.build_columns(doc, b);
        }
        self.rebuild_indexes(doc);
    }

    /// The staves of `doc` in order, to detect a change of instruments.
    fn staves_of(doc: &Document) -> Vec<StaffId> {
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

    /// The bar index of position `b` as the model's type.
    fn index(b: usize) -> BarIndex {
        BarIndex::new(orchestra_invariant::convert_or(b, u32::MAX))
    }

    /// The context the cell (staff `s`, bar `b`) would read now.
    fn context_at(&self, doc: &Document, s: usize, b: usize) -> Option<cell::Context> {
        let staff = *self.staves.get(s)?;
        let previous = b
            .checked_sub(1)
            .and_then(|p| self.bars.get(p))
            .and_then(|bar| self.cells.get(&(staff, *bar)));
        cell::context(doc, staff, Self::index(b), previous, self.options)
    }

    /// Engraves the cell (staff `s`, bar `b`) from its current context.
    fn engrave_cell(&mut self, doc: &Document, s: usize, b: usize) {
        let (Some(&staff), Some(&bar)) = (self.staves.get(s), self.bars.get(b)) else {
            return;
        };
        let Some(context) = self.context_at(doc, s, b) else {
            return;
        };
        let cell = cell::engrave(doc, staff, Self::index(b), context, self.options);
        self.cells.insert((staff, bar), cell);
    }

    /// Builds the columns of bar `b` from its cells; returns whether they differ from before.
    fn build_columns(&mut self, doc: &Document, b: usize) -> bool {
        let Some(&bar) = self.bars.get(b) else {
            return false;
        };
        let cells: Vec<&Cell> = self
            .staves
            .iter()
            .filter_map(|s| self.cells.get(&(*s, bar)))
            .collect();
        let length = doc
            .meter_map()
            .bar_length(Self::index(b))
            .unwrap_or(orchestra_core_time::Duration::ZERO);
        let columns = BarColumns::build(&cells, length);
        let changed = self.columns.get(&bar) != Some(&columns);
        self.columns.insert(bar, columns);
        changed
    }

    /// Rebuilds the index of drawn clef and key changes from the document. O(staves + changes).
    fn rebuild_indexes(&mut self, doc: &Document) {
        self.clef_index.clear();
        self.key_index.clear();
        for track in doc.tracks() {
            let instrument = track.instrument();
            for staff in instrument.staves() {
                for mark in staff.clef_changes().as_slice() {
                    self.clef_index.insert(mark.id(), (staff.id(), mark.bar()));
                }
            }
            for mark in instrument.key_overrides().as_slice() {
                self.key_index
                    .insert(mark.id(), (mark.bar(), Some(instrument.id())));
            }
        }
        for mark in doc.key_changes().as_slice() {
            self.key_index.insert(mark.id(), (mark.bar(), None));
        }
    }

    /// Applies one `ChangeSet` (from a transaction, an undo or a redo) to the caches.
    pub fn apply(&mut self, doc: &Document, change: &ChangeSet) -> Update {
        let mut update = Update::default();
        if Self::staves_of(doc) != self.staves {
            self.rebuild(doc);
            update.rebuilt = true;
            update.cells = self.cells.len();
            update.columns = self.columns.len();
            update.changed_bars.clone_from(&self.bars);
            update.widths_from = Some(BarIndex::new(0));
            return update;
        }
        let mut plan = Plan::new(self.staves.len());
        let structural = self.follow_bars(doc, change, &mut plan);
        let position: IdMap<BarId, usize> =
            self.bars.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        self.mark_cells(doc, change, &position, &mut plan);
        let marks_touched = self.mark_marks(doc, change, &position, &mut plan);
        if let Some(bar) = change.meter_from() {
            plan.walk_all(usize::try_from(bar.get()).unwrap_or(usize::MAX));
        }
        let column_dirty = self.walk(doc, plan, &mut update);
        self.update_columns(doc, &column_dirty, &mut update);
        if structural || marks_touched {
            self.rebuild_indexes(doc);
        }
        update
    }

    /// Follows bars inserted or removed: drops the removed bars' caches, plans the new bars'
    /// cells, and plans context checks from the first moved bar. Returns whether bars moved.
    fn follow_bars(&mut self, doc: &Document, change: &ChangeSet, plan: &mut Plan) -> bool {
        let structural = change
            .inserted()
            .iter()
            .chain(change.removed())
            .any(|o| matches!(o, ObjectRef::Bar(_)));
        if !structural {
            return false;
        }
        let old = std::mem::replace(&mut self.bars, doc.bars().ids().to_vec());
        let same = old
            .iter()
            .zip(&self.bars)
            .take_while(|(a, b)| a == b)
            .count();
        let now: IdSet<BarId> = self.bars.iter().copied().collect();
        for bar in old.iter().filter(|b| !now.contains(*b)) {
            self.columns.remove(bar);
            for staff in &self.staves {
                self.cells.remove(&(*staff, *bar));
            }
        }
        for (b, bar) in self.bars.iter().enumerate().skip(same) {
            if !self.columns.contains_key(bar) {
                for s in 0..self.staves.len() {
                    plan.dirty(s, b);
                }
            }
        }
        plan.walk_all(same);
        true
    }

    /// Plans the cells whose events changed: every staff of the voice's instrument in that bar.
    fn mark_cells(
        &self,
        doc: &Document,
        change: &ChangeSet,
        position: &IdMap<BarId, usize>,
        plan: &mut Plan,
    ) {
        for (voice, bar) in change.cells() {
            let (Some(&b), Some((instrument, _))) = (position.get(bar), doc.voice(*voice)) else {
                continue;
            };
            for (s, owner) in self.instruments.iter().enumerate() {
                if *owner == instrument.id() {
                    plan.dirty(s, b);
                }
            }
        }
    }

    /// Plans the walks caused by clef and key changes, from where they were (the index) and where
    /// they are (the document). Returns whether any was touched (the index is then rebuilt).
    fn mark_marks(
        &self,
        doc: &Document,
        change: &ChangeSet,
        position: &IdMap<BarId, usize>,
        plan: &mut Plan,
    ) -> bool {
        let mut touched = false;
        for object in change
            .inserted()
            .iter()
            .chain(change.replaced())
            .chain(change.removed())
        {
            match object {
                ObjectRef::ClefChange(id) => {
                    touched = true;
                    let places = self
                        .clef_index
                        .get(id)
                        .copied()
                        .into_iter()
                        .chain(Self::clef_place(doc, *id));
                    for (staff, bar) in places {
                        if let (Some(s), Some(&b)) = (
                            self.staves.iter().position(|x| *x == staff),
                            position.get(&bar),
                        ) {
                            plan.dirty(s, b);
                            plan.walk_from(s, b);
                        }
                    }
                }
                ObjectRef::KeyChange(id) | ObjectRef::KeyOverride(id) => {
                    touched = true;
                    let places = self
                        .key_index
                        .get(id)
                        .copied()
                        .into_iter()
                        .chain(Self::key_place(doc, *id));
                    for (bar, instrument) in places {
                        let Some(&b) = position.get(&bar) else {
                            continue;
                        };
                        for (s, owner) in self.instruments.iter().enumerate() {
                            if instrument.is_none_or(|i| i == *owner) {
                                plan.walk_from(s, b);
                            }
                        }
                    }
                }
                ObjectRef::InitialKey => plan.walk_all(0),
                _ => {}
            }
        }
        touched
    }

    /// S1: engraves the planned cells of each staff, walking on while the next cell's context has
    /// changed (the early cutoff). Returns the bars whose cells were engraved again.
    fn walk(&mut self, doc: &Document, plan: Plan, update: &mut Update) -> Vec<usize> {
        let mut column_dirty: Vec<usize> = Vec::new();
        for (s, (mut pending, walk)) in plan.dirty.into_iter().zip(plan.walk).enumerate() {
            pending.sort_unstable();
            pending.dedup();
            let start = match (pending.first().copied(), walk) {
                (Some(a), Some(w)) => a.min(w),
                (Some(a), None) => a,
                (None, Some(w)) => w,
                (None, None) => continue,
            };
            let last_pending = pending.last().copied().unwrap_or(0);
            let mut b = start;
            while b < self.bars.len() {
                let forced = pending.binary_search(&b).is_ok();
                let needed = forced || {
                    update.contexts += 1;
                    let current = self.context_at(doc, s, b);
                    let cached = self
                        .staves
                        .get(s)
                        .zip(self.bars.get(b))
                        .and_then(|(staff, bar)| self.cells.get(&(*staff, *bar)));
                    cached.map(|c| &c.context) != current.as_ref()
                };
                if needed {
                    self.engrave_cell(doc, s, b);
                    update.cells += 1;
                    column_dirty.push(b);
                    b += 1;
                } else if b >= last_pending {
                    // Early cutoff: the context is unchanged and nothing later is pending.
                    break;
                } else {
                    // Jump to the next pending bar.
                    b = pending
                        .iter()
                        .copied()
                        .find(|&p| p > b)
                        .unwrap_or(self.bars.len());
                }
            }
        }
        column_dirty.sort_unstable();
        column_dirty.dedup();
        column_dirty
    }

    /// S2: builds again the columns of the bars whose cells changed, and records what changed.
    fn update_columns(&mut self, doc: &Document, bars: &[usize], update: &mut Update) {
        for &b in bars {
            update.columns += 1;
            if self.build_columns(doc, b) && update.widths_from.is_none() {
                // `bars` is ascending: the first changed bar is the earliest.
                update.widths_from = Some(Self::index(b));
            }
        }
        update.changed_bars = bars
            .iter()
            .filter_map(|&b| self.bars.get(b).copied())
            .collect();
    }

    /// Where a clef change is now in the document: its staff and bar.
    fn clef_place(doc: &Document, id: ClefId) -> Option<(StaffId, BarId)> {
        doc.tracks().iter().find_map(|t| {
            t.instrument().staves().iter().find_map(|staff| {
                staff
                    .clef_changes()
                    .as_slice()
                    .iter()
                    .find(|m| m.id() == id)
                    .map(|m| (staff.id(), m.bar()))
            })
        })
    }

    /// Where a key change or key override is now: its bar, and the instrument of an override.
    fn key_place(doc: &Document, id: KeyChangeId) -> Option<(BarId, Option<InstrumentId>)> {
        doc.key_changes()
            .as_slice()
            .iter()
            .find(|m| m.id() == id)
            .map(|m| (m.bar(), None))
            .or_else(|| {
                doc.tracks().iter().find_map(|t| {
                    let instrument = t.instrument();
                    instrument
                        .key_overrides()
                        .as_slice()
                        .iter()
                        .find(|m| m.id() == id)
                        .map(|m| (m.bar(), Some(instrument.id())))
                })
            })
    }
}

/// The work one `apply` plans before doing it: per staff, the bars to engrave again and the first
/// bar from which contexts must be checked.
struct Plan {
    /// Bars to engrave again, per staff (unsorted, may repeat).
    dirty: Vec<Vec<usize>>,
    /// The first bar to check, per staff.
    walk: Vec<Option<usize>>,
}

impl Plan {
    /// An empty plan for `staves` staves.
    fn new(staves: usize) -> Self {
        Self {
            dirty: vec![Vec::new(); staves],
            walk: vec![None; staves],
        }
    }

    /// Bar `b` of staff `s` must be engraved again.
    fn dirty(&mut self, s: usize, b: usize) {
        if let Some(d) = self.dirty.get_mut(s) {
            d.push(b);
        }
    }

    /// Contexts of staff `s` must be checked from bar `b`.
    fn walk_from(&mut self, s: usize, b: usize) {
        if let Some(w) = self.walk.get_mut(s) {
            *w = Some(w.map_or(b, |x| x.min(b)));
        }
    }

    /// Contexts of every staff must be checked from bar `b`.
    fn walk_all(&mut self, b: usize) {
        for s in 0..self.walk.len() {
            self.walk_from(s, b);
        }
    }
}
