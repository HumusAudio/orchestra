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
//! | a clef change (inserted, moved, removed) | that staff's cells from the bar of the change on: every context compared up to the staff's next clef change (the change's **reach**), then until a context is unchanged (the **early cutoff**, EG2) |
//! | a staff's initial clef | the same, from the first bar |
//! | a key change | every staff from the change's bar, reach up to the next key change of the score, then the early cutoff |
//! | a key override | the instrument's staves from the override's bar, reach up to the instrument's next override, then the early cutoff |
//! | the initial key | every staff from the first bar, reach up to the first key change, then the early cutoff |
//! | `meter_from` | every bar from there compared with the **beat layout** kept per bar (length and [`BeatCounting`]); the bars that changed are engraved again on every staff |
//! | bars inserted or removed | new cells engraved, removed ones dropped, contexts checked from the first moved bar |
//! | an ottava line inserted, removed or moved (`ottavas_changed`) | the cells of its staff from the bar of its start to the bar of its end, before and after (F2.19c2b: the noteheads under it move) |
//! | tempo marks, form, dynamics, slurs, hairpins | nothing in S1/S2 (barlines and spanners are placed in S4); since F2.20a4 the index of drawn objects ([`DrawnIndex`]) follows slurs, dynamics, hairpins, ottava lines and tempo marks, and [`Update::drawn_spans`] names the bars where a changed one was and is, so the page view places again only those systems |
//! | instrument groups (`groups_changed`, F2.20a2b2) | nothing in S1/S2: brackets, braces and the barlines joined through a group are drawn when a row is placed (S4), which reads the groups from the document |
//! | forced breaks (`breaks_changed`, F2.20a3b) | nothing in S1/S2: they move the systems' breaks (S3, [`crate::breaking`]), never a cell |
//! | the global spacing's contrast or padding (F2.20b2) | the columns of every bar, built again from the cached cells (they shape the springs: [`crate::column`], "The document's spacing") |
//! | the global spacing's density (F2.20b2) | every bar's columns **rescaled**: O(1) a bar, no cell read |
//! | a bar's spacing factor (`ObjectRef::BarSpacing`, F2.20b2) | that bar's columns rescaled, if the bar is still there |
//!
//! ## Why a reach before the early cutoff (F2.18b2b)
//! The early cutoff stops at the first cell whose context is unchanged, assuming that nothing
//! further on can then change. The property-based oracle disproved it: a change can be **hidden**
//! in one bar and show again later. An instrument's own key (an override) hides a new initial key
//! until the instrument follows the score's key again; a key change in the middle of a bar leaves
//! that bar's context (read at its start) unchanged and changes the next one. So every clef or key
//! change now has a **reach**, the bars where it can be in force: up to the next change of the
//! same kind on the same staff, instrument or score. Inside the reach every context is compared;
//! after it, the early cutoff works as before. Beyond the reach the change cannot be in force, so
//! a later difference can only come from the chain of cells (accidentals carried by ties), which
//! the early cutoff follows correctly. The extra cost is one context comparison per hidden bar.
//!
//! ## Why the beat layout is kept per bar (F2.18b2b)
//! Beaming reads where the beats fall (the written meter, the beat counting, the shift of a pickup
//! aligned at its end): a 3/4 bar rewritten as 6/8 keeps its length and its notes, yet every beam
//! changes, and no cell is reported. A bar's own grouping or irregular length can also hide a
//! section's change in one bar and not in the next. The engraver keeps, **once per bar**, the
//! bar's length and [`BeatCounting`]: they are the same for every staff, so 72 bytes a bar (plus
//! the hash map's slot) instead of 56 more bytes in every cell's context (the owner's choice).
//! After a `meter_from` it compares every bar from there, O(bars · log m) cheap comparisons (m
//! meter segments), and engraves again the cells of the bars that differ.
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
//! one staff up to the next clef change. A meter change: one comparison per later bar, plus the
//! cells of the bars whose beats moved. Lookups are hash maps keyed by IDs: O(1) on average.

use orchestra_core_model::{
    BarId, BarRepeat, BarRepeatId, ChangeSet, ClefId, Document, EventId, IdMap, IdSet,
    InstrumentId, KeyChangeId, ObjectRef, Spacing, SpacingFactor, StaffId, StemDirection,
};

use crate::drawn::DrawnIndex;
use orchestra_core_time::{BarIndex, BeatCounting, Duration};

use crate::cell::{self, Cell, Options};
use crate::column::{BarColumns, SpacingRule, scale_of};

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
    /// Bars whose columns were only rescaled, and whose scale changed: a change of the density or
    /// of their spacing factor (F2.20b2). Their widths changed, their cells and springs did not.
    pub rescaled: usize,
    /// The bars whose cells or columns changed, in bar order: S4 draws them again.
    pub changed_bars: Vec<BarId>,
    /// The first bar whose columns changed, if any: line breaking starts again from its system.
    pub widths_from: Option<BarIndex>,
    /// The positions of `changed_bars` in the bar order after the change, same order (F2.20a3a):
    /// the breaking measures again the prefixes and barlines of these bars and of the bars before
    /// them without searching the bar list.
    pub changed_at: Vec<BarIndex>,
    /// The positions of the bars whose columns differ from before, ascending (F2.20a3a): their
    /// widths changed, so the breaking solves again from the systems holding them (EG5). A bar
    /// whose cells changed but whose columns are equal (a pitch moved within the same rhythm)
    /// is not listed: its system keeps its width.
    pub widths_changed: Vec<BarIndex>,
    /// The spans of bar positions (first, last, both included, in the bar order after the
    /// change) where an object drawn by S4 was or is now: a slur, a dynamic, a hairpin, an ottava
    /// line, a tempo mark added, changed or removed, or a slur whose event moved (F2.20a4, ADR-0056
    /// R65). The page view places again the systems that show any of these bars. A bar removed by
    /// the change is taken at the first moved position, where the bars after it now stand.
    pub drawn_spans: Vec<(BarIndex, BarIndex)>,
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
    /// The document's global spacing when last updated (F2.20b2): compared after every change,
    /// O(1), to see whether the density, the contrast or the padding changed.
    spacing: Spacing,
    /// The contrast and padding of [`Self::spacing`], as given to [`BarColumns::build`].
    rule: SpacingRule,
    /// S1: one cell per (staff, bar).
    cells: IdMap<(StaffId, BarId), Cell>,
    /// S2: one entry per bar.
    columns: IdMap<BarId, BarColumns>,
    /// Where each clef change was drawn: its staff and bar (EG3).
    clef_index: IdMap<ClefId, (StaffId, BarId)>,
    /// Where each key change or key override was: its bar, and the instrument for an override.
    key_index: IdMap<KeyChangeId, (BarId, Option<InstrumentId>)>,
    /// Where each bar repeat was: its staff, its first and its last bar (F2.22d3). A removed run is
    /// no longer in the document to say which cells lose their sign.
    repeat_index: IdMap<BarRepeatId, (StaffId, BarId, BarId)>,
    /// The beat layout of every bar when last engraved: what beaming and the columns read from
    /// the meter map. Kept once per bar, not in every cell's context (the same for every staff).
    meters: IdMap<BarId, BarMeter>,
    /// Where every object drawn by S4 is (slurs, dynamics, hairpins, ottava lines, tempo marks),
    /// and which slurs start or end in each bar (F2.20a4, EG3).
    drawn: DrawnIndex,
}

/// What a bar's cells read from the meter map besides the events: its actual length and where its
/// beats fall. Two bars with equal values engrave alike (for the same events and context).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct BarMeter {
    /// The bar's actual length.
    length: Duration,
    /// The written meter, the beat counting and the pickup's shift.
    counting: BeatCounting,
}

/// One cell asked by [`Engraver::drawn_stems`]: its staff and bar, and the directions drawn for
/// its chords (`true` for up), as [`cell::drawn_stems`] gives them.
type AskedCell = ((StaffId, BarIndex), Vec<(EventId, bool)>);

impl Engraver {
    /// Engraves `doc` from scratch: every cell, every bar's columns, the indexes.
    #[must_use]
    pub fn new(doc: &Document, options: Options) -> Self {
        let mut engraver = Self {
            options,
            staves: Vec::new(),
            instruments: Vec::new(),
            bars: Vec::new(),
            spacing: doc.spacing(),
            rule: SpacingRule::of(doc.spacing()),
            cells: IdMap::default(),
            columns: IdMap::default(),
            clef_index: IdMap::default(),
            key_index: IdMap::default(),
            repeat_index: IdMap::default(),
            meters: IdMap::default(),
            drawn: DrawnIndex::default(),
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

    /// The index of what S4 draws (F2.20a4): where each slur, dynamic, hairpin, ottava line and
    /// tempo mark is, and the slurs of each bar. O(1).
    #[must_use]
    pub const fn drawn(&self) -> &DrawnIndex {
        &self.drawn
    }

    /// How many cells are cached.
    #[must_use]
    pub fn cell_count(&self) -> usize {
        self.cells.len()
    }

    /// The stem direction drawn for each chord of `events` that the document has (ADR-0067,
    /// ADR-0066 M10): what X flips. Rests and unknown events are left out; the answer follows the
    /// order of `events`, each event once.
    ///
    /// # How
    /// Each chord's cell (its staff, its bar) is asked once, however many of the chords stand in
    /// it ([`cell::drawn_stems`]), with this engraver's options, so the answer is the direction on
    /// screen (concert or written pitch changes an automatic direction).
    ///
    /// # Complexity
    /// O(n) lookups for the n events, plus O(e log e) for each distinct cell of e events. Asked only
    /// when the user flips stems, never while drawing.
    #[must_use]
    pub fn drawn_stems(&self, doc: &Document, events: &[EventId]) -> Vec<(EventId, StemDirection)> {
        // The cells already asked, with their answers: a selection usually spans few cells.
        let mut asked: Vec<AskedCell> = Vec::new();
        let mut out = Vec::with_capacity(events.len());
        let mut seen = IdSet::<EventId>::default();
        for &event in events {
            if !seen.insert(event) {
                continue;
            }
            let Some(found) = doc.event(event) else {
                continue;
            };
            let Some(bar) = doc.bars().index_of(found.bar()) else {
                continue;
            };
            let key = (found.event().staff(), bar);
            let index = if let Some(i) = asked.iter().position(|(k, _)| *k == key) {
                i
            } else {
                asked.push((key, cell::drawn_stems(doc, key.0, key.1, self.options)));
                asked.len() - 1
            };
            let up = asked
                .get(index)
                .and_then(|(_, stems)| stems.iter().find(|(e, _)| *e == event))
                .map(|(_, up)| *up);
            if let Some(up) = up {
                out.push((event, StemDirection::from_up(up)));
            }
        }
        out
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
        // The spacing first: `build_columns` below reads it.
        self.spacing = doc.spacing();
        self.rule = SpacingRule::of(self.spacing);
        self.cells.clear();
        self.columns.clear();
        self.meters.clear();
        self.drawn = DrawnIndex::new(doc);
        // Fills the beat layout of every bar; what it reports changed does not matter here, since
        // every cell is engraved below.
        let _ = self.refresh_meters(doc, 0);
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
            .unwrap_or(Duration::ZERO);
        let mut columns = BarColumns::build(&cells, length, self.rule);
        // The density and the bar's factor: a scale read by every width (module `column`).
        let _ = columns.set_scale(self.scale_at(doc, bar));
        let changed = self.columns.get(&bar) != Some(&columns);
        self.columns.insert(bar, columns);
        changed
    }

    /// The scale of `bar`'s springs now: the kept density times the bar's factor in `doc` (none:
    /// 1.00). O(1) on average (a hash lookup).
    fn scale_at(&self, doc: &Document, bar: BarId) -> f32 {
        let factor = doc.bar_spacing(bar).unwrap_or(SpacingFactor::NEUTRAL);
        scale_of(self.spacing.density(), factor)
    }

    /// Follows a change of the spacing (F2.20b2): returns whether the contrast or the padding
    /// changed (every bar's columns must be built again) and the positions, ascending, of the bars
    /// to rescale: every bar after a change of the density, else the bars named by an
    /// `ObjectRef::BarSpacing` of the change that are still in the document. Updates the kept
    /// spacing. O(1) for the global spacing (one comparison, not a search of the `ChangeSet`),
    /// O(entries of the change set) for the factors, plus O(bars) when the density changed.
    fn follow_spacing(
        &mut self,
        doc: &Document,
        change: &ChangeSet,
        position: &IdMap<BarId, usize>,
    ) -> (bool, Vec<usize>) {
        let now = doc.spacing();
        let mut rule_changed = false;
        if now != self.spacing {
            let rule = SpacingRule::of(now);
            rule_changed = rule != self.rule;
            let density_changed = now.density() != self.spacing.density();
            self.spacing = now;
            self.rule = rule;
            if density_changed {
                return (rule_changed, (0..self.bars.len()).collect());
            }
        }
        let mut rescale: Vec<usize> = change
            .inserted()
            .iter()
            .chain(change.removed())
            .chain(change.replaced())
            .filter_map(|o| match o {
                // A removed bar's factor names a bar that is gone: no position, nothing to do.
                ObjectRef::BarSpacing(bar) => position.get(bar).copied(),
                _ => None,
            })
            .collect();
        rescale.sort_unstable();
        rescale.dedup();
        (rule_changed, rescale)
    }

    /// The beat layout of bar `b` in `doc`, or `None` if the map has no such bar (never for a bar
    /// of the document).
    fn bar_meter(doc: &Document, b: usize) -> Option<BarMeter> {
        let map = doc.meter_map();
        Some(BarMeter {
            length: map.bar_length(Self::index(b)).ok()?,
            counting: map.beat_counting(Self::index(b)).ok()?,
        })
    }

    /// Compares the beat layout of every bar from position `from` on with the one kept, stores the
    /// new one, and returns the positions of the bars that differ (or had none: a new bar), in
    /// ascending order.
    ///
    /// Every bar is compared, with no early stop: a bar's own grouping or irregular length can
    /// hide a section's change in one bar and not in the next (see the module documentation).
    ///
    /// # Complexity
    /// O((bars − from) · log m) for m meter segments; each comparison is a few integers.
    fn refresh_meters(&mut self, doc: &Document, from: usize) -> Vec<usize> {
        let mut changed = Vec::new();
        for (b, bar) in self.bars.iter().enumerate().skip(from) {
            let Some(now) = Self::bar_meter(doc, b) else {
                continue;
            };
            // `insert` returns the value kept before: a differing or missing one means the bar's
            // cells read something new from the meter map.
            if self.meters.insert(*bar, now) != Some(now) {
                changed.push(b);
            }
        }
        changed
    }

    /// The end (exclusive) of the reach of a change at position `from`: one past the first bar
    /// after `from` that holds a later change of the same kind (`later`, the positions of every
    /// change of that kind), or the number of bars if there is none.
    ///
    /// # Why one **past** the next change?
    /// Cells read clefs and keys at the start of their bar. A next change in the middle of its bar
    /// leaves that bar's start still under `from`'s change, so that bar is inside the reach too.
    /// Counting one bar more than needed only costs one comparison.
    ///
    /// # Complexity
    /// O(changes of that kind).
    fn reach_end(&self, from: usize, later: impl Iterator<Item = usize>) -> usize {
        later
            .filter(|&b| b > from)
            .min()
            .map_or(self.bars.len(), |b| {
                b.saturating_add(1).min(self.bars.len())
            })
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
        self.repeat_index.clear();
        for track in doc.tracks() {
            for repeat in track.instrument().bar_repeats() {
                if let Some(place) = Self::repeat_place(doc, repeat) {
                    self.repeat_index.insert(repeat.id(), place);
                }
            }
        }
    }

    /// Where a bar repeat is: its staff, its first and its last bar. O(1) average.
    fn repeat_place(doc: &Document, repeat: &BarRepeat) -> Option<(StaffId, BarId, BarId)> {
        let first = doc.bars().index_of(repeat.first())?.get();
        let last = first.checked_add(repeat.count())?.checked_sub(1)?;
        let last = doc.bars().id_at(BarIndex::new(last))?;
        Some((repeat.staff(), repeat.first(), last))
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
            update.changed_at = (0..self.bars.len()).map(Self::index).collect();
            update.widths_changed.clone_from(&update.changed_at);
            return update;
        }
        let mut plan = Plan::new(self.staves.len());
        // `first_moved`: the first position whose bar changed (inserted, removed or shifted), if
        // bars moved at all.
        let first_moved = self.follow_bars(doc, change, &mut plan);
        let structural = first_moved.is_some();
        let position: IdMap<BarId, usize> =
            self.bars.iter().enumerate().map(|(i, b)| (*b, i)).collect();
        self.mark_cells(doc, change, &position, &mut plan);
        self.mark_ottavas(change, &position, first_moved, &mut plan);
        let marks_touched = self.mark_marks(doc, change, &position, first_moved, &mut plan);
        // The beat layout: from the first bar the meter map may have changed at, or from the
        // first moved bar (bars that shift take another bar's place in the map).
        let meter_from = change
            .meter_from()
            .map(|bar| usize::try_from(bar.get()).unwrap_or(usize::MAX));
        if let Some(from) = [meter_from, first_moved].into_iter().flatten().min() {
            for b in self.refresh_meters(doc, from) {
                plan.dirty_all(b);
            }
        }
        let mut column_dirty = self.walk(doc, plan, &mut update);
        // The spacing (F2.20b2): a new contrast or padding builds every bar's columns again from
        // the cells; a new density or bar factor only rescales.
        let (rule_changed, rescale) = self.follow_spacing(doc, change, &position);
        if rule_changed {
            column_dirty = (0..self.bars.len()).collect();
        }
        self.update_columns(doc, &column_dirty, &rescale, &mut update);
        if structural || marks_touched {
            self.rebuild_indexes(doc);
        }
        // The objects drawn by S4 (F2.20a4): where the changed ones were and are, as positions in
        // the bar order now. A bar that is gone stands at the first moved position (bars removed
        // together with the object); without one, which cannot happen, the whole score.
        let at = |bar: &BarId| position.get(bar).copied().or(first_moved);
        let last = self.bars.len().saturating_sub(1);
        for (first, end) in self.drawn.apply(doc, change) {
            let (a, b) = match (at(&first), at(&end)) {
                (Some(a), Some(b)) => (a.min(b), a.max(b).min(last)),
                _ => (0, last),
            };
            update.drawn_spans.push((Self::index(a), Self::index(b)));
        }
        update
    }

    /// Follows bars inserted or removed: drops the removed bars' caches, plans the new bars'
    /// cells, and plans context checks from the first moved bar. Returns that first moved
    /// position, or `None` if no bar came or went.
    fn follow_bars(
        &mut self,
        doc: &Document,
        change: &ChangeSet,
        plan: &mut Plan,
    ) -> Option<usize> {
        let structural = change
            .inserted()
            .iter()
            .chain(change.removed())
            .any(|o| matches!(o, ObjectRef::Bar(_)));
        if !structural {
            return None;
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
            self.meters.remove(bar);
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
        // The bars on both sides of the inserted or removed run now have another neighbour. A
        // cell's tuplets depend on its neighbours (a tuplet across a barline shows no bracket,
        // ADR-0056 R22, as in `mark_cells`), so a neighbour holding tuplets is engraved again.
        // Found by the oracle (F2.20a3a): a bar inserted after a bar whose tuplet ran into the
        // next one left that bar's tuplet marked as crossing. Only then: plain bars stay as
        // they are.
        let after = self
            .bars
            .iter()
            .enumerate()
            .skip(same)
            .find(|(_, bar)| self.columns.contains_key(*bar))
            .map(|(b, _)| b);
        for b in [same.checked_sub(1), after].into_iter().flatten() {
            let Some(bar) = self.bars.get(b) else {
                continue;
            };
            let tuplets = self.staves.iter().any(|staff| {
                self.cells
                    .get(&(*staff, *bar))
                    .is_some_and(|c| !c.tuplets.is_empty())
            });
            if tuplets {
                for s in 0..self.staves.len() {
                    plan.dirty(s, b);
                }
            }
        }
        plan.walk_all(same);
        Some(same)
    }

    /// Plans the cells whose events changed: every staff of the voice's instrument in that bar.
    ///
    /// A cell whose voice the document no longer has (F2.22c2a: an undo took away the events of
    /// a voice created by note input, then the voice itself, ADR-0066 precision M2) cannot name
    /// its instrument any more: that bar is engraved again on every staff, with its neighbours
    /// (the removed events may have been in a tuplet across a barline). Rare and bounded: one
    /// undo of the first note of a voice, O(staves) per such cell.
    fn mark_cells(
        &self,
        doc: &Document,
        change: &ChangeSet,
        position: &IdMap<BarId, usize>,
        plan: &mut Plan,
    ) {
        for (voice, bar) in change.cells() {
            let Some(&b) = position.get(bar) else {
                continue;
            };
            let Some((instrument, voice_ref)) = doc.voice(*voice) else {
                let around = [
                    b.checked_sub(1),
                    Some(b),
                    b.checked_add(1).filter(|&n| n < self.bars.len()),
                ];
                for s in 0..self.staves.len() {
                    for n in around.into_iter().flatten() {
                        plan.dirty(s, n);
                    }
                }
                continue;
            };
            // A tuplet across a barline shows no bracket (ADR-0056 R22): a cell's tuplets depend
            // on the bars beside it. When the edited bar holds tuplets, before the edit (the
            // cached cells) or after it (the document), its neighbours are engraved again too.
            // Found by the oracle (F2.19a3): a tuplet note entered in the next bar left this
            // bar's bracket. Only then: a plain note edit stays one bar.
            let had = self
                .instruments
                .iter()
                .zip(&self.staves)
                .any(|(owner, staff)| {
                    *owner == instrument.id()
                        && self
                            .cells
                            .get(&(*staff, *bar))
                            .is_some_and(|c| !c.tuplets.is_empty())
                });
            let has = voice_ref
                .events_at(BarIndex::new(orchestra_invariant::convert_or(b, u32::MAX)))
                .iter()
                .any(|p| p.event().tuplet().is_some());
            let neighbours = if had || has {
                [
                    b.checked_sub(1),
                    b.checked_add(1).filter(|&n| n < self.bars.len()),
                ]
            } else {
                [None, None]
            };
            for (s, owner) in self.instruments.iter().enumerate() {
                if *owner == instrument.id() {
                    plan.dirty(s, b);
                    for n in neighbours.into_iter().flatten() {
                        plan.dirty(s, n);
                    }
                }
            }
        }
    }

    /// Plans the cells under the ottava lines that changed (F2.19c2b): every bar of the staff from
    /// the bar of each passage's start to the bar of its end (the change set gives the passage
    /// before and after a move, so both are engraved again). A bar that is gone (removed with the
    /// line's end in the same command) is taken at `first_moved`, where the bars after it now
    /// stand; a passage whose bars are both unknown is skipped (its cells went with its bars).
    /// O(bars of the passages).
    fn mark_ottavas(
        &self,
        change: &ChangeSet,
        position: &IdMap<BarId, usize>,
        first_moved: Option<usize>,
        plan: &mut Plan,
    ) {
        let last = self.bars.len().saturating_sub(1);
        for reach in change.ottavas_changed() {
            let Some(s) = self.staves.iter().position(|x| *x == reach.staff) else {
                continue;
            };
            let at = |bar: &BarId| position.get(bar).copied().or(first_moved);
            let (Some(a), Some(b)) = (at(&reach.first), at(&reach.last)) else {
                continue;
            };
            let (from, to) = (a.min(b), a.max(b).min(last));
            for bar in from..=to {
                plan.dirty(s, bar);
            }
        }
    }

    /// Plans the walks caused by clef and key changes, from where they were (the index) and where
    /// they are (the document), each with its reach (see the module documentation). Returns
    /// whether any was touched (the index is then rebuilt).
    ///
    /// A place whose bar is gone (removed together with its bar) is taken at `first_moved`, where
    /// the bars after it now stand.
    fn mark_marks(
        &self,
        doc: &Document,
        change: &ChangeSet,
        position: &IdMap<BarId, usize>,
        first_moved: Option<usize>,
        plan: &mut Plan,
    ) -> bool {
        // The position of a bar now, or the first moved position for a bar that is gone.
        let at = |bar: &BarId| position.get(bar).copied().or(first_moved);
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
                        if let (Some(s), Some(b)) =
                            (self.staves.iter().position(|x| *x == staff), at(&bar))
                        {
                            // The bar of the change itself is engraved again: a clef in the middle
                            // of a bar changes the notes after it, not the bar's context.
                            plan.dirty(s, b);
                            plan.walk(s, b, self.clef_reach(doc, staff, b, position));
                        }
                    }
                }
                ObjectRef::InitialClef(staff) => {
                    // A staff's first clef: that staff from bar 0, up to its first clef change.
                    // It was missing before F2.18b2b: the oracle found it.
                    touched = true;
                    if let Some(s) = self.staves.iter().position(|x| x == staff) {
                        plan.walk(s, 0, self.clef_reach(doc, *staff, 0, position));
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
                        let Some(b) = at(&bar) else {
                            continue;
                        };
                        // The bar of a key change is engraved again: a change in the middle of the
                        // bar is drawn in its cell (F2.19a1), not in the bar's prefix.
                        self.plan_key(doc, b, instrument, position, plan);
                        for (s, owner) in self.instruments.iter().enumerate() {
                            if instrument.is_none_or(|i| i == *owner) {
                                plan.dirty(s, b);
                            }
                        }
                    }
                }
                ObjectRef::BarRepeat(id) => {
                    // Its cells before and now: their events may not have changed (a run that
                    // only grows or shrinks), but their sign did. A bar that is gone is taken
                    // where the bars after it now stand.
                    touched = true;
                    let now = doc
                        .tracks()
                        .iter()
                        .flat_map(|track| track.instrument().bar_repeats())
                        .find(|r| r.id() == *id)
                        .and_then(|r| Self::repeat_place(doc, r));
                    for (staff, first, last) in
                        self.repeat_index.get(id).copied().into_iter().chain(now)
                    {
                        if let (Some(s), Some(a), Some(b)) = (
                            self.staves.iter().position(|x| *x == staff),
                            at(&first),
                            at(&last),
                        ) {
                            for bar in a.min(b)..=a.max(b).min(self.bars.len().saturating_sub(1)) {
                                plan.dirty(s, bar);
                            }
                        }
                    }
                }
                ObjectRef::InitialKey => self.plan_key(doc, 0, None, position, plan),
                _ => {}
            }
        }
        touched
    }

    /// The reach of a clef change of `staff` at position `b`: up to the staff's next clef change.
    fn clef_reach(
        &self,
        doc: &Document,
        staff: StaffId,
        b: usize,
        position: &IdMap<BarId, usize>,
    ) -> usize {
        let later = doc
            .staff(staff)
            .into_iter()
            .flat_map(|(_, s)| s.clef_changes().as_slice())
            .filter_map(|m| position.get(&m.bar()).copied());
        self.reach_end(b, later)
    }

    /// Plans the walk of a key change at position `b`: of the score (`instrument` is `None`: every
    /// staff, reach up to the score's next key change) or an instrument's override (its staves,
    /// reach up to its next override). Inside the reach, the bars holding a key change in their
    /// middle are engraved again outright: their cells draw that change, which depends on the key
    /// before it (F2.19a1).
    ///
    /// O(staves + key changes of the score and the instruments).
    fn plan_key(
        &self,
        doc: &Document,
        b: usize,
        instrument: Option<InstrumentId>,
        position: &IdMap<BarId, usize>,
        plan: &mut Plan,
    ) {
        let reach = match instrument {
            None => {
                let later = doc
                    .key_changes()
                    .as_slice()
                    .iter()
                    .filter_map(|m| position.get(&m.bar()).copied());
                self.reach_end(b, later)
            }
            Some(id) => {
                let later = doc
                    .tracks()
                    .iter()
                    .map(orchestra_core_model::Track::instrument)
                    .filter(|i| i.id() == id)
                    .flat_map(|i| i.key_overrides().as_slice())
                    .filter_map(|m| position.get(&m.bar()).copied());
                self.reach_end(b, later)
            }
        };
        // The score's key changes in the middle of a bar inside the reach: what they draw depends on
        // the key before them, which this change may alter while the bar's own context (read at
        // its start) stays the same (F2.18b2b's oracle, with F2.19a1's changes in the bar).
        let score_inside: Vec<usize> = doc
            .key_changes()
            .as_slice()
            .iter()
            .filter(|m| !m.offset().is_zero())
            .filter_map(|m| position.get(&m.bar()).copied())
            .filter(|&p| p >= b && p < reach)
            .collect();
        for track in doc.tracks() {
            let owner = track.instrument();
            if instrument.is_some_and(|i| i != owner.id()) {
                continue;
            }
            // The same for this instrument's own key changes in the middle of a bar.
            let own_inside = owner
                .key_overrides()
                .as_slice()
                .iter()
                .filter(|m| !m.offset().is_zero())
                .filter_map(|m| position.get(&m.bar()).copied())
                .filter(|&p| p >= b && p < reach);
            let inside: Vec<usize> = score_inside.iter().copied().chain(own_inside).collect();
            for (s, staff_owner) in self.instruments.iter().enumerate() {
                if *staff_owner == owner.id() {
                    plan.walk(s, b, reach);
                    for &p in &inside {
                        plan.dirty(s, p);
                    }
                }
            }
        }
    }

    /// S1: engraves the planned cells of each staff, walking on while the next cell's context has
    /// changed (the early cutoff). Returns the bars whose cells were engraved again.
    fn walk(&mut self, doc: &Document, plan: Plan, update: &mut Update) -> Vec<usize> {
        let mut column_dirty: Vec<usize> = Vec::new();
        let staves = plan.dirty.into_iter().zip(plan.walk).zip(plan.reach);
        for (s, ((mut pending, walk), reach)) in staves.enumerate() {
            pending.sort_unstable();
            pending.dedup();
            let start = match (pending.first().copied(), walk) {
                (Some(a), Some(w)) => a.min(w),
                (Some(a), None) => a,
                (None, Some(w)) => w,
                (None, None) => continue,
            };
            let last_pending = pending.last().copied().unwrap_or(0);
            // Where the context checks of the plan's walk begin (bars inserted or removed, a clef
            // or key change): the walk must reach it even when it starts earlier, at a pending
            // bar. Found by the oracle (F2.20a2a2): a bar engraved again before a deleted one
            // (a tie into the deleted bar removed) let the early cutoff stop there, so the bar
            // that came after the deleted one kept the accidentals carried out of it.
            let walk_from = walk.unwrap_or(0);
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
                } else if b + 1 < reach {
                    // Inside a change's reach: an unchanged context here proves nothing about the
                    // next bar (the change may be hidden here only), so compare that one too.
                    b += 1;
                } else if b >= last_pending && b >= walk_from {
                    // Early cutoff: the context is unchanged, past every reach, past the walk's
                    // start, and nothing later is pending.
                    break;
                } else {
                    // Jump to the next pending bar, or to the walk's start if it comes first.
                    let next_pending = pending
                        .iter()
                        .copied()
                        .find(|&p| p > b)
                        .unwrap_or(self.bars.len());
                    b = if walk_from > b {
                        next_pending.min(walk_from)
                    } else {
                        next_pending
                    };
                }
            }
        }
        column_dirty.sort_unstable();
        column_dirty.dedup();
        column_dirty
    }

    /// S2: builds again the columns of the bars in `rebuild` (their cells changed, or the spacing
    /// rule did), rescales those in `rescale` that are not rebuilt (F2.20b2), and records what
    /// changed. Both lists are positions, ascending and without repeats; the update's lists come
    /// out ascending too (one merge of the two). A rescaled bar whose scale is unchanged is not
    /// reported: nothing of it moved. O(rebuilt bars · build + rescaled bars).
    fn update_columns(
        &mut self,
        doc: &Document,
        rebuild: &[usize],
        rescale: &[usize],
        update: &mut Update,
    ) {
        // Merge the two ascending lists: (position, rebuilt?).
        let mut merged: Vec<(usize, bool)> = Vec::with_capacity(rebuild.len() + rescale.len());
        let (mut i, mut j) = (0, 0);
        loop {
            match (rebuild.get(i), rescale.get(j)) {
                (Some(&a), Some(&b)) if a <= b => {
                    merged.push((a, true));
                    i += 1;
                    // A bar in both lists is rebuilt, which reads its scale too.
                    if a == b {
                        j += 1;
                    }
                }
                (_, Some(&b)) => {
                    merged.push((b, false));
                    j += 1;
                }
                (Some(&a), None) => {
                    merged.push((a, true));
                    i += 1;
                }
                (None, None) => break,
            }
        }
        update.changed_bars.clear();
        update.changed_at.clear();
        for (b, rebuilt) in merged {
            let widths_changed = if rebuilt {
                update.columns += 1;
                self.build_columns(doc, b)
            } else {
                let Some(&bar) = self.bars.get(b) else {
                    continue;
                };
                let scale = self.scale_at(doc, bar);
                let changed = self
                    .columns
                    .get_mut(&bar)
                    .is_some_and(|c| c.set_scale(scale));
                if !changed {
                    continue;
                }
                update.rescaled += 1;
                true
            };
            if widths_changed {
                if update.widths_from.is_none() {
                    // `merged` is ascending: the first changed bar is the earliest.
                    update.widths_from = Some(Self::index(b));
                }
                update.widths_changed.push(Self::index(b));
            }
            if let Some(&bar) = self.bars.get(b) {
                update.changed_bars.push(bar);
                update.changed_at.push(Self::index(b));
            }
        }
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

/// The work one `apply` plans before doing it: per staff, the bars to engrave again, the first
/// bar from which contexts must be checked, and the end of the reach of the changes (contexts are
/// compared without early cutoff before it).
struct Plan {
    /// Bars to engrave again, per staff (unsorted, may repeat).
    dirty: Vec<Vec<usize>>,
    /// The first bar to check, per staff.
    walk: Vec<Option<usize>>,
    /// Per staff, the end (exclusive) of the bars whose contexts are all compared; 0 for none.
    reach: Vec<usize>,
}

impl Plan {
    /// An empty plan for `staves` staves.
    fn new(staves: usize) -> Self {
        Self {
            dirty: vec![Vec::new(); staves],
            walk: vec![None; staves],
            reach: vec![0; staves],
        }
    }

    /// Bar `b` of staff `s` must be engraved again.
    fn dirty(&mut self, s: usize, b: usize) {
        if let Some(d) = self.dirty.get_mut(s) {
            d.push(b);
        }
    }

    /// Bar `b` of every staff must be engraved again.
    fn dirty_all(&mut self, b: usize) {
        for d in &mut self.dirty {
            d.push(b);
        }
    }

    /// Contexts of staff `s` must be checked from bar `b`, each of them before `reach`.
    ///
    /// Two changes on one staff merge into one walk from the earliest bar to the furthest reach:
    /// it may compare a few contexts more than two separate walks, never fewer.
    fn walk(&mut self, s: usize, b: usize, reach: usize) {
        if let Some(w) = self.walk.get_mut(s) {
            *w = Some(w.map_or(b, |x| x.min(b)));
        }
        if let Some(r) = self.reach.get_mut(s) {
            *r = (*r).max(reach);
        }
    }

    /// Contexts of every staff must be checked from bar `b` (with the early cutoff at once).
    fn walk_all(&mut self, b: usize) {
        for s in 0..self.walk.len() {
            self.walk(s, b, 0);
        }
    }
}
