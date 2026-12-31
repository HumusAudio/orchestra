// SPDX-License-Identifier: GPL-3.0-or-later

//! # The page view: systems placed and stacked on pages (F2.20a3a)
//!
//! A [`PageView`] holds what the page view of one document shows (ADR-0056 EG10): the line
//! breaking ([`Breaker`], S3), every **system** placed by [`place_row`] (S4, the row of its bars
//! at its force, ending at a line break with its courtesy signs), and the **pages**, each a run of
//! systems with the height of each one's top line. It follows every edit with
//! [`PageView::apply`], after the engraver.
//!
//! ## The page geometry (decision P5)
//! The page size, its margins and the staff size are **inputs of the layout**, not part of the
//! document (ADR-0056 EG12): [`PageGeometry`], in millimetres. The default is an A4 page in
//! portrait, margins of 15 mm (MuseScore's default on every page size) and staves 7 mm high
//! (Dorico's default rastral size, a staff space of 1.75 mm). Gould, *Behind Bars*, gives
//! 3.7 mm as the smallest staff of a full score. The default for US Letter in en-US comes with the
//! preferences. The engraving works in staff spaces: the geometry converts.
//!
//! ## Systems placed once, kept while nothing they show changes (EG5)
//! After an edit the breaking says which systems may differ ([`BreakUpdate::first_system`]).
//! Every system is placed again only when it must be: a kept system (same bars, same force, same
//! ending) is **reused** (moved, not copied) unless the edit touched it. "Touched" means:
//! - a bar whose cells changed, and the bars on both sides of it (a tie or a slur from or to it
//!   is drawn in the neighbouring system too);
//! - every system from the bar before the first bar whose meter may have changed (`meter_from`:
//!   time signatures and their courtesy signs);
//! - every system that shows a bar between the first and the last bar of a slur, a dynamic, a
//!   hairpin, an ottava line or a tempo mark added, changed or removed, where it was and where it
//!   is: the engraver's index of drawn objects knows (F2.20a4, ADR-0056 EG3 and R65,
//!   [`Update::drawn_spans`]). Before F2.20a4 every system was placed again after such an edit:
//!   343 systems and about a quarter of a second for one dynamic on the heavy reference score;
//! - the bars whose spacing changed (F2.20b2: a bar's factor, or every bar after a change of the
//!   global spacing), through the engraver's `changed_at` like a bar whose cells changed; before
//!   F2.20b2 a spacing edit placed every system again, with unchanged widths;
//! - the first system when a full name changed, every system when a short one did, and every
//!   system whose width or force the new indentation changed (F2.22e3a);
//! - every system after an edit of the form, the instrument groups or a staff's first clef
//!   (rare edits that change the whole score's look; kept cautious on purpose).
//!
//! ## Pages (decision P6)
//! Systems fill each page in order, the first one's highest ink at the top margin, each next one
//! [`SYSTEM_GAP`] staff spaces below the previous one's lowest ink. A system that does not fit
//! below the others starts a new page, and so does a system with a forced page break before it
//! (F2.20a3b, ADR-0059: [`System::starts_page`]); a system taller than the page stands alone on its page,
//! marked [`Page::overflow`] (never split: a system is one line of music). On every page but the
//! last, when the systems fill at least [`PAGE_FILL`] of the height, the room left is shared
//! evenly between them (vertical justification, Gould); the last page starts at the top and
//! keeps its natural gaps. The heights are the systems' real ink ([`PlacedRow::ink_extent`]) for
//! a placed system, an estimate for a system a lazy view has not placed yet (below).
//!
//! ## The names of the instruments (F2.22e3a, ADR-0068 AC3–AC6)
//! The view lays out the names left of the systems ([`crate::names`]): the full ones before the
//! first, the short ones before the others. Each set indents its systems by the room it needs: the
//! breaking gets the narrower width, and a placed row's bars start that much to the right, so
//! whoever draws or clicks a row finds everything by its bars' `x` as before.
//!
//! ## Lazy systems (F2.21b, ADR-0056 EG6, owner's choices L1–L5)
//! [`PageView::new`] places every system, and after an edit every touched one: the view of
//! F2.20a3a, kept for the tests, the benchmarks and the specimen. [`PageView::new_lazy`] places
//! none: each system **waits** ([`PlacedSystem::row`] is `None`) with an **estimated height**,
//! and after an edit the touched systems wait again instead of being placed. The caller places
//! what it shows with [`PageView::place`] and the rest when it has time with
//! [`PageView::place_pending`] (the nearest to a given system first, up to a budget of cells);
//! each call stacks the pages again once. Once no system waits, the view equals the eager one,
//! system for system and page for page (the oracle checks it after every random edit).
//!
//! - **The estimate (L1)** is `line::estimate_row`: the vertical profile of the row from its
//!   cells alone, the column boxes of S1 ([`crate::cell::ColumnInk`]) at their x under the
//!   system's force, and the stems and flags one by one, spaced by the very rule of the real row
//!   (`vertical::estimate`). It leaves out what the row draws itself (beams, slurs, ties,
//!   dynamics, hairpins, ottava lines, words, tuplet brackets), so it is usually a little short:
//!   measured in F2.21b on the reference scores, 2–3 % on average on the plain scores, 4–7 % on
//!   the full ones, 15 % at worst. It costs about two fifths of placing the system: 144 million
//!   instructions for the 343 systems of the heavy plain score, against 493 million to place them
//!   (the lazy view opens at 215 million with its breaking, the eager one at 566 million).
//! - **A touched system keeps its height (L2)**: when an edit leaves a system of the same bars
//!   waiting, it keeps the ink it had (placed or estimated) rather than a new estimate, so an
//!   edit out of sight moves nothing on the pages until the system is placed again; a system of
//!   new bars gets an estimate.
//! - **When the real height arrives** the systems below it move, possibly to another page. The
//!   page view does nothing about it: keeping what the user looks at still is the view's work
//!   (the app's notation view scrolls by as much as the first system in sight moved).
//!
//! ## Cost
//! Opening: the breaking (module [`crate::breaking`]) and every system placed, or, lazy, every
//! system estimated. One edit: the breaking's update, the touched or changed systems placed again
//! (lazy: left waiting, O(1) each with the kept height), O(systems) to stack the pages. Placing:
//! one `place_row` per system, O(systems) to stack the pages once per call.

use std::ops::Range;

use orchestra_core_model::{
    BarFullness, BarId, BarLabel, ChangeSet, Document, IdSet, ObjectRef, bar_fullness,
};
use orchestra_core_time::BarIndex;

use crate::breaking::{BreakSetting, BreakUpdate, Breaker, System, input_of};
use crate::engraver::{Engraver, Update};
use crate::line::{BarInput, PlacedRow, PrefixGaps, RowSetting, estimate_row, place_row};
use crate::names::Names;
use crate::text::Words;

/// The smallest distance between two systems on a page, ink to ink, staff spaces: the gap of the
/// continuous view's strips (F2.20a2a2, E4). Provisional, tuned by eye.
pub const SYSTEM_GAP: f32 = 4.0;

/// A page whose systems fill at least this part of its height is justified vertically (P6).
/// Provisional, tuned by eye.
pub const PAGE_FILL: f32 = 0.6;

/// The page's margins, millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Margins {
    /// Above the first system.
    pub top: f32,
    /// Below the last system.
    pub bottom: f32,
    /// Left of the systems.
    pub left: f32,
    /// Right of the systems.
    pub right: f32,
}

/// The page's size, margins and staff size, millimetres (P5): inputs of the layout, not of the
/// document (EG12).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PageGeometry {
    /// The page's width.
    pub width: f32,
    /// The page's height.
    pub height: f32,
    /// The margins.
    pub margins: Margins,
    /// The height of a staff, bottom line to top line (the rastral size): four staff spaces.
    pub staff_height: f32,
}

impl Default for PageGeometry {
    /// A4 portrait, 15 mm margins, 7 mm staves (see the module documentation).
    fn default() -> Self {
        Self {
            width: 210.0,
            height: 297.0,
            margins: Margins {
                top: 15.0,
                bottom: 15.0,
                left: 15.0,
                right: 15.0,
            },
            staff_height: 7.0,
        }
    }
}

impl PageGeometry {
    /// One staff space, millimetres.
    #[must_use]
    pub fn space(&self) -> f32 {
        self.staff_height / 4.0
    }

    /// The width of a system, staff spaces: the page inside its left and right margins.
    #[must_use]
    pub fn line_width(&self) -> f32 {
        (self.width - self.margins.left - self.margins.right) / self.space()
    }

    /// The height the systems may use, staff spaces: the page inside its top and bottom margins.
    #[must_use]
    pub fn content_height(&self) -> f32 {
        (self.height - self.margins.top - self.margins.bottom) / self.space()
    }
}

/// One system of the page view: what the breaking decided, its bars and, once it is placed, the
/// placed row. A lazy page view (F2.21b, ADR-0056 EG6) holds systems not placed yet: their `row`
/// is `None` and their `ink` an estimate.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedSystem {
    /// The breaking's system (first bar, count, force, ending).
    pub system: System,
    /// Its bars.
    pub bars: Vec<BarId>,
    /// The placed row: its bars' items, staff by staff, and each staff's top line; `None` while
    /// the system waits to be placed (a lazy view's system out of view, F2.21b).
    pub row: Option<PlacedRow>,
    /// Its highest and lowest ink, staff spaces from its first staff's top line (y down): the
    /// real ink of the placed row, or, while the system waits, an estimate (see the module
    /// documentation, "Lazy systems").
    pub ink: (f32, f32),
    /// The number its first bar shows (F2.22b3, [`crate::numbers`]); `None` while it waits, too.
    pub number: Option<BarLabel>,
    /// Its bars that are fuller or shorter than their meter, by their place in the system, for the
    /// view to mark on the screen (ADR-0066 AH14); empty while it waits.
    pub fullness: Vec<(usize, BarFullness)>,
    /// The highest ink of the music alone, without the number.
    music_top: f32,
}

impl PlacedSystem {
    /// Writes `number` in place of the one the system shows, and follows it with the ink. Answers
    /// whether anything changed; never for a system that waits. O(items of its first bar on the first
    /// staff).
    fn renumber(&mut self, number: Option<BarLabel>, words: &mut Words) -> bool {
        let Some(row) = self.row.as_mut().filter(|_| self.number != number) else {
            return false;
        };
        let top = crate::numbers::redraw(self.number, number, row, words);
        self.ink.0 = top.map_or(self.music_top, |top| top.min(self.music_top));
        self.number = number;
        true
    }

    /// Whether the system is placed (its row is there), or waits with an estimated ink.
    #[must_use]
    pub const fn is_placed(&self) -> bool {
        self.row.is_some()
    }

    /// How many cells it shows: its bars times `staves`. The measure of the work of placing it,
    /// for [`PageView::place_pending`]'s budget. O(1).
    const fn cells(&self, staves: usize) -> usize {
        self.system
            .bars
            .saturating_mul(if staves == 0 { 1 } else { staves })
    }
}

/// One page: a run of systems and where each stands.
#[derive(Debug, Clone, PartialEq)]
pub struct Page {
    /// The systems on the page (indices into [`PageView::systems`]).
    pub systems: Range<usize>,
    /// For each of them, the y of its first staff's top line, staff spaces from the top of the
    /// page's content area (inside the top margin).
    pub tops: Vec<f32>,
    /// Whether a system on the page is taller than the page (it stands alone and overflows).
    pub overflow: bool,
}

/// What one [`PageView::apply`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageUpdate {
    /// What the breaking did.
    pub breaking: BreakUpdate,
    /// Systems placed again (none in a lazy view, which leaves them waiting: see `waiting`).
    pub placed: usize,
    /// Systems a lazy view left waiting to be placed, with an estimated ink, because the edit
    /// touched them or made them anew (F2.21b, EG6); always 0 in a view that is not lazy.
    pub waiting: usize,
    /// Which systems were placed again: their indices into [`PageView::systems`] after the
    /// update, ascending (`placed` of them). The notation view re-records exactly these systems'
    /// segments (F2.21a2, ADR-0061 NV1, ADR-0056 EG7); a kept system that only moved needs no
    /// such list, since its new rectangle already makes the interface record it again.
    pub placed_systems: Vec<usize>,
    /// Which systems were kept and only show another bar number (F2.22b3): their indices, ascending.
    /// The view records them again too.
    pub renumbered: Vec<usize>,
}

/// The page view of one document: breaking, placed systems, pages.
#[derive(Debug, Clone)]
pub struct PageView {
    /// The page geometry.
    geometry: PageGeometry,
    /// The prefix's gaps.
    gaps: PrefixGaps,
    /// The names of the instruments left of the systems, and the room they take (F2.22e3a).
    names: Names,
    /// The line breaking.
    breaker: Breaker,
    /// Every system, placed or waiting, in order.
    systems: Vec<PlacedSystem>,
    /// The pages.
    pages: Vec<Page>,
    /// Whether the view is lazy (F2.21b, EG6): it places a system only when asked
    /// ([`PageView::place`], [`PageView::place_pending`]) and gives the others an estimated ink.
    lazy: bool,
    /// How many systems wait to be placed (always 0 in a view that is not lazy).
    waiting: usize,
}

impl PageView {
    /// Breaks, places and stacks the whole document: every system placed at once, and after
    /// every edit every touched system placed again (the view of F2.20a3a, which the tests and
    /// the benchmarks compare with).
    #[must_use]
    pub fn new(
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        geometry: PageGeometry,
        gaps: PrefixGaps,
    ) -> Self {
        Self::build(doc, engraver, words, geometry, gaps, false)
    }

    /// Breaks the whole document and stacks it with **no system placed** (F2.21b, ADR-0056
    /// EG6): every system waits with an estimated ink, and so does, after an edit, every system
    /// the edit touched. The caller places the systems it shows ([`Self::place`]) and the others
    /// when it has time ([`Self::place_pending`]); once none waits, the view equals the one
    /// [`Self::new`] builds (the oracle holds it).
    #[must_use]
    pub fn new_lazy(
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        geometry: PageGeometry,
        gaps: PrefixGaps,
    ) -> Self {
        Self::build(doc, engraver, words, geometry, gaps, true)
    }

    /// [`Self::new`] or, when `lazy`, [`Self::new_lazy`].
    fn build(
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        geometry: PageGeometry,
        gaps: PrefixGaps,
        lazy: bool,
    ) -> Self {
        let names = Names::new(doc, engraver.staves(), words, geometry.line_width());
        let breaker = Breaker::new(
            doc,
            engraver,
            BreakSetting {
                line_width: geometry.line_width() - names.rest().indent(),
                first_width: geometry.line_width() - names.first().indent(),
                gaps,
            },
        );
        let mut view = Self {
            geometry,
            gaps,
            names,
            breaker,
            systems: Vec::new(),
            pages: Vec::new(),
            lazy,
            waiting: 0,
        };
        let systems: Vec<System> = view.breaker.systems().to_vec();
        view.systems = systems
            .iter()
            .map(|s| {
                if lazy {
                    Self::estimate(doc, engraver, *s, None)
                } else {
                    view.place_system(doc, engraver, words, *s)
                }
            })
            .collect();
        view.waiting = if lazy { view.systems.len() } else { 0 };
        view.stack();
        view
    }

    /// The page geometry.
    #[must_use]
    pub const fn geometry(&self) -> PageGeometry {
        self.geometry
    }

    /// The names of the instruments left of the systems.
    #[must_use]
    pub const fn names(&self) -> &Names {
        &self.names
    }

    /// The line breaking.
    #[must_use]
    pub const fn breaker(&self) -> &Breaker {
        &self.breaker
    }

    /// Every system, in order: placed, or waiting with an estimated ink in a lazy view.
    #[must_use]
    pub fn systems(&self) -> &[PlacedSystem] {
        &self.systems
    }

    /// Whether the view is lazy ([`Self::new_lazy`]).
    #[must_use]
    pub const fn is_lazy(&self) -> bool {
        self.lazy
    }

    /// How many systems wait to be placed (always 0 in a view that is not lazy). O(1).
    #[must_use]
    pub const fn waiting(&self) -> usize {
        self.waiting
    }

    /// Places the systems of `indices` (into [`Self::systems`]) that wait, then stacks the pages
    /// again if any was placed: their real ink replaces the estimate, so systems may move, even
    /// from one page to another (the caller keeps what the user looks at still, F2.21b L2).
    /// Indices out of range and systems already placed are skipped. Answers the systems placed,
    /// in the order of `indices`.
    ///
    /// # Cost
    /// One `place_row` per system placed, then O(systems) to stack the pages, once.
    pub fn place(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        indices: impl IntoIterator<Item = usize>,
    ) -> Vec<usize> {
        let mut placed = Vec::new();
        for index in indices {
            if self.systems.get(index).is_some_and(|s| !s.is_placed()) {
                self.place_at(doc, engraver, words, index);
                placed.push(index);
            }
        }
        if !placed.is_empty() {
            self.stack();
        }
        placed
    }

    /// Places waiting systems, the nearest to system `near` first (by index: `near`, then
    /// `near + 1`, `near − 1`, `near + 2`…), until they show at least `budget` cells (bars times
    /// staves: the work of placing them) or none waits; at least one when any waits. Stacks the
    /// pages again once at the end, like [`Self::place`]. Answers the systems placed, in the
    /// order they were placed.
    ///
    /// This is the work a lazy view does when the interface is idle (F2.21b L4): the caller
    /// chooses the budget so that one call stays well under a frame, and calls again while
    /// [`Self::waiting`] is not 0.
    ///
    /// # Cost
    /// O(systems) to walk outwards from `near` (a few hundred steps on the heavy score), one
    /// `place_row` per system placed, O(systems) to stack the pages.
    pub fn place_pending(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        near: usize,
        budget: usize,
    ) -> Vec<usize> {
        let mut placed = Vec::new();
        let count = self.systems.len();
        if self.waiting == 0 || count == 0 {
            return placed;
        }
        let staves = engraver.staves().len();
        let near = near.min(count - 1);
        let mut spent = 0_usize;
        // Distance 0, then, at each distance, the system below `near` and the one above; an
        // index out of range is skipped.
        'outwards: for distance in 0..count {
            let below = near.checked_add(distance);
            let above = if distance == 0 {
                None
            } else {
                near.checked_sub(distance)
            };
            for index in [below, above].into_iter().flatten() {
                if self.systems.get(index).is_none_or(PlacedSystem::is_placed) {
                    continue;
                }
                spent = spent.saturating_add(
                    self.systems
                        .get(index)
                        .map_or(0, |system| system.cells(staves)),
                );
                self.place_at(doc, engraver, words, index);
                placed.push(index);
                if spent >= budget || self.waiting == 0 {
                    break 'outwards;
                }
            }
        }
        if !placed.is_empty() {
            self.stack();
        }
        placed
    }

    /// Places the waiting system at `index` (the callers checked that it waits), without
    /// stacking the pages. O(one `place_row`).
    fn place_at(&mut self, doc: &Document, engraver: &Engraver, words: &mut Words, index: usize) {
        let Some(system) = self.systems.get(index).map(|s| s.system) else {
            return;
        };
        let placed = self.place_system(doc, engraver, words, system);
        if let Some(slot) = self.systems.get_mut(index) {
            *slot = placed;
            self.waiting = self.waiting.saturating_sub(1);
        }
    }

    /// The pages, in order.
    #[must_use]
    pub fn pages(&self) -> &[Page] {
        &self.pages
    }

    /// Follows one `ChangeSet`, after the engraver (`update` is its answer). See the module
    /// documentation.
    pub fn apply(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        change: &ChangeSet,
        update: &Update,
    ) -> PageUpdate {
        let mut touched = Touched::new(change, update, engraver.bars());
        let resized = self.follow_names(doc, engraver, words, change, &mut touched);
        let mut breaking = self.breaker.apply(doc, engraver, change, update);
        if resized {
            // The lines have another width: every optimum the width touches, from bar 0 (a
            // rebuilt breaking already used the new widths, and finds nothing left to solve).
            let again = self.breaker.reoptimise(engraver);
            breaking.tried = breaking.tried.saturating_add(again.tried);
            breaking.first_system = match (breaking.first_system, again.first_system) {
                (Some(a), Some(b)) => Some(a.min(b)),
                (a, b) => a.or(b),
            };
        }
        self.replace(doc, engraver, words, breaking, &touched)
    }

    /// Lays out the names again when `change` may have touched them (a name, a track, or a group,
    /// whose brackets the names stand left of), and marks in `touched` the systems that show
    /// other names: the first alone, or all of them. Tells the breaking the new widths and answers
    /// whether they changed. O(1) for every other edit; else O(tracks + text of the names).
    fn follow_names(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        change: &ChangeSet,
        touched: &mut Touched,
    ) -> bool {
        if !(change.names_changed() || change.tracks_changed() || change.groups_changed()) {
            return false;
        }
        let line = self.geometry.line_width();
        let names = Names::new(doc, engraver.staves(), words, line);
        if names.rest() != self.names.rest() {
            touched.all = true;
        } else if names.first() != self.names.first()
            && let Some(bar) = engraver.bars().first()
        {
            touched.bars.insert(*bar);
        }
        self.names = names;
        self.breaker.set_widths(
            line - self.names.first().indent(),
            line - self.names.rest().indent(),
        )
    }

    /// Runs the explicit full re-optimisation of the breaking (EG5) and places what changed.
    pub fn reoptimise(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
    ) -> PageUpdate {
        let breaking = self.breaker.reoptimise(engraver);
        self.replace(doc, engraver, words, breaking, &Touched::default())
    }

    /// Brings the placed systems in line with the breaking's, reusing every system that is the
    /// same and untouched, then stacks the pages again.
    fn replace(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        breaking: BreakUpdate,
        touched: &Touched,
    ) -> PageUpdate {
        let mut out = PageUpdate {
            breaking,
            placed: 0,
            waiting: 0,
            placed_systems: Vec::new(),
            renumbered: Vec::new(),
        };
        let old = std::mem::take(&mut self.systems);
        // The old systems by their first bar, to find a system that only moved down the list.
        let mut by_first: Vec<(BarId, usize)> = old
            .iter()
            .enumerate()
            .filter_map(|(k, s)| s.bars.first().map(|b| (*b, k)))
            .collect();
        by_first.sort_unstable_by_key(|(bar, _)| bar.get());
        let mut old: Vec<Option<PlacedSystem>> = old.into_iter().map(Some).collect();
        let systems: Vec<System> = self.breaker.systems().to_vec();
        let bars = self.breaker.bars();
        let mut placed = Vec::with_capacity(systems.len());
        for system in systems {
            let ids = bars
                .get(system.first..system.first + system.bars)
                .unwrap_or_default();
            let found = ids.first().and_then(|first| {
                by_first
                    .binary_search_by_key(&first.get(), |(bar, _)| bar.get())
                    .ok()
                    .and_then(|i| by_first.get(i))
                    .map(|(_, k)| *k)
            });
            let reusable = found.and_then(|k| old.get_mut(k)).and_then(|slot| {
                let same = slot.as_ref().is_some_and(|s| {
                    s.bars == ids
                        && s.system.force.to_bits() == system.force.to_bits()
                        && s.system.ends_at_break == system.ends_at_break
                        // The first system shows other names than the rest (F2.22e3a).
                        && (s.system.first == 0) == (system.first == 0)
                        && !touched.any(ids, system.first)
                });
                if same { slot.take() } else { None }
            });
            if let Some(mut kept) = reusable {
                kept.system = system;
                // Bars put in or deleted before it change its number and nothing else.
                if touched.numbers
                    && let Some(bar) = ids.first()
                    && kept.renumber(crate::numbers::of_system(doc, system.first, *bar), words)
                {
                    out.renumbered.push(placed.len());
                }
                placed.push(kept);
            } else if self.lazy {
                // A lazy view leaves the system waiting (EG6). A system of the same bars keeps
                // the height it had (its old ink, placed or estimated), so that an edit out of
                // view moves nothing until the system is placed again; a new one is estimated.
                let same_bars = found
                    .and_then(|k| old.get(k))
                    .and_then(Option::as_ref)
                    .filter(|s| s.bars == ids)
                    .map(|s| s.ink);
                out.waiting += 1;
                placed.push(Self::estimate(doc, engraver, system, same_bars));
            } else {
                out.placed += 1;
                // Its index once pushed: `placed` grows in the breaking's order, so the list
                // stays ascending without a sort.
                out.placed_systems.push(placed.len());
                placed.push(self.place_system(doc, engraver, words, system));
            }
        }
        self.systems = placed;
        self.waiting = self.systems.iter().filter(|s| !s.is_placed()).count();
        self.stack();
        out
    }

    /// Places one system.
    fn place_system(
        &self,
        doc: &Document,
        engraver: &Engraver,
        words: &mut Words,
        system: System,
    ) -> PlacedSystem {
        let inputs: Vec<BarInput<'_>> = (system.first..system.first + system.bars)
            .filter_map(|b| input_of(engraver, b))
            .collect();
        let mut row = place_row(
            doc,
            words,
            engraver.staves(),
            &inputs,
            system.force,
            RowSetting {
                gaps: self.gaps,
                options: engraver.options(),
                ends_system: system.ends_at_break,
                // The slurs of the system's bars from the engraver's index (F2.20a4).
                drawn: Some(engraver.drawn()),
            },
        );
        self.names.of_system(system.first).draw(&mut row);
        let bars: Vec<BarId> = row.bars.iter().map(|b| b.bar).collect();
        let fullness = (0..bars.len())
            .filter_map(|k| {
                let index = u32::try_from(system.first + k).ok()?;
                Some((k, bar_fullness(doc, BarIndex::new(index))?))
            })
            .collect();
        let ink = row.ink_extent();
        let mut placed = PlacedSystem {
            system,
            row: Some(row),
            ink,
            number: None,
            fullness,
            music_top: ink.0,
            bars,
        };
        // Above everything else, so last.
        let number = placed
            .bars
            .first()
            .and_then(|bar| crate::numbers::of_system(doc, system.first, *bar));
        placed.renumber(number, words);
        placed
    }

    /// A system left waiting (F2.21b, EG6): its bars and an ink, `kept` when the caller has one
    /// (the old height of a system of the same bars), else estimated from its cells
    /// ([`estimate_row`]). O(the estimate: the columns and the stems of its cells).
    fn estimate(
        doc: &Document,
        engraver: &Engraver,
        system: System,
        kept: Option<(f32, f32)>,
    ) -> PlacedSystem {
        let inputs: Vec<BarInput<'_>> = (system.first..system.first + system.bars)
            .filter_map(|b| input_of(engraver, b))
            .collect();
        let bars: Vec<BarId> = inputs
            .iter()
            .filter_map(|input| doc.bars().id_at(input.bar))
            .collect();
        let ink = kept.unwrap_or_else(|| {
            let ink = estimate_row(doc, engraver.staves(), &inputs, system.force);
            let numbered = bars
                .first()
                .and_then(|bar| crate::numbers::of_system(doc, system.first, *bar))
                .is_some();
            let top = if numbered {
                ink.0.min(crate::numbers::USUAL_TOP)
            } else {
                ink.0
            };
            (top, ink.1)
        });
        PlacedSystem {
            system,
            bars,
            row: None,
            ink,
            number: None,
            fullness: Vec::new(),
            music_top: ink.0,
        }
    }

    /// Stacks the systems on pages (module docs, "Pages"). O(systems).
    fn stack(&mut self) {
        let height = self.geometry.content_height();
        let mut pages: Vec<Page> = Vec::new();
        // The page being filled: its first system, the y of each system's highest ink, and the
        // lowest ink so far.
        let mut first = 0;
        let mut ink_tops: Vec<f32> = Vec::new();
        let mut bottom = 0.0_f32;
        for (k, system) in self.systems.iter().enumerate() {
            let tall = system.ink.1 - system.ink.0;
            let y = if ink_tops.is_empty() {
                0.0
            } else {
                bottom + SYSTEM_GAP
            };
            // A system that does not fit below the others starts a new page, and so does one
            // with a forced page break before it (ADR-0059).
            let new_page = system.system.starts_page || y + tall > height;
            if !ink_tops.is_empty() && new_page {
                pages.push(Self::page(
                    &self.systems,
                    first..k,
                    &ink_tops,
                    bottom,
                    height,
                    false,
                ));
                first = k;
                ink_tops.clear();
                ink_tops.push(0.0);
                bottom = tall;
            } else {
                ink_tops.push(y);
                bottom = y + tall;
            }
        }
        if !ink_tops.is_empty() {
            let end = self.systems.len();
            pages.push(Self::page(
                &self.systems,
                first..end,
                &ink_tops,
                bottom,
                height,
                true,
            ));
        }
        self.pages = pages;
    }

    /// One page of `systems[range]`, whose highest inks stand at `ink_tops` and whose lowest ink
    /// ends at `bottom`, in a content area `height` high; justified unless it is the `last`.
    fn page(
        systems: &[PlacedSystem],
        range: Range<usize>,
        ink_tops: &[f32],
        bottom: f32,
        height: f32,
        last: bool,
    ) -> Page {
        let count = range.len();
        // The room shared between the gaps: only on a full enough page that is not the last.
        let share = if !last && count > 1 && bottom >= PAGE_FILL * height && bottom < height {
            #[expect(
                clippy::cast_precision_loss,
                reason = "a page holds a few dozen systems at most: exact in f32"
            )]
            let gaps = (count - 1) as f32;
            (height - bottom) / gaps
        } else {
            0.0
        };
        let tops = systems
            .get(range.clone())
            .unwrap_or_default()
            .iter()
            .zip(ink_tops)
            .enumerate()
            .map(|(k, (system, ink_top))| {
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a page holds a few dozen systems at most: exact in f32"
                )]
                let extra = share * k as f32;
                // The top line stands below the system's highest ink by `-ink.0`.
                ink_top + extra - system.ink.0
            })
            .collect();
        Page {
            systems: range,
            tops,
            overflow: bottom > height,
        }
    }
}

/// Which systems an edit touched (module docs, "Systems placed once").
#[derive(Debug, Default)]
struct Touched {
    /// Every system is touched (an S4 object changed).
    all: bool,
    /// The bars whose cells changed and their neighbours.
    bars: IdSet<BarId>,
    /// The spans of positions (first, last, included) of the objects drawn by S4 that the edit
    /// touched (F2.20a4).
    spans: Vec<(usize, usize)>,
    /// Every system ending at or after this position is touched: the bar before the first bar
    /// whose meter may have changed (a time signature and the courtesy signs before it; found
    /// by the oracle: a meter change that rewrote no cell of a system still changed what it
    /// shows).
    from: Option<usize>,
    /// Bars were put in or deleted: the bar numbers after them may be others.
    numbers: bool,
}

impl Touched {
    /// Reads the `ChangeSet` and the engraver's update; `bars` is the bar order now.
    fn new(change: &ChangeSet, update: &Update, bars: &[BarId]) -> Self {
        let s4 = |o: &ObjectRef| {
            !matches!(
                o,
                ObjectRef::Bar(_)
                    | ObjectRef::Event(_)
                    | ObjectRef::Tuplet(_)
                    | ObjectRef::ClefChange(_)
                    | ObjectRef::KeyChange(_)
                    | ObjectRef::KeyOverride(_)
                    // A forced break draws nothing inside a system: the systems whose bars or
                    // ending it changes differ from the old ones and are placed again anyway.
                    | ObjectRef::Break(_)
                    // Followed by the engraver's index of drawn objects (F2.20a4): only the
                    // systems of their bars, in `drawn_spans`.
                    | ObjectRef::Slur(_)
                    | ObjectRef::Dynamic(_)
                    | ObjectRef::Hairpin(_)
                    | ObjectRef::Ottava(_)
                    | ObjectRef::TempoMark(_)
                    // The spacing (F2.20b2): the engraver reports the bars whose widths it
                    // changed in `changed_at`, so only their systems (and those whose force or
                    // bars the breaking changed) are placed again.
                    | ObjectRef::Spacing
                    | ObjectRef::BarSpacing(_)
                    // A voice (F2.22c2a) is inserted and removed empty: it draws nothing, and the
                    // events entered into it are followed as cells.
                    | ObjectRef::Voice(_)
                    // A stem choice (F2.22c2b, ADR-0067) marks its chord's cell, which is
                    // followed as a cell: only the systems of that bar are placed again.
                    | ObjectRef::Stem(_)
            )
        };
        let all = update.rebuilt
            || change.form_changed()
            || change.groups_changed()
            || change
                .inserted()
                .iter()
                .chain(change.removed())
                .chain(change.replaced())
                .any(s4);
        // Each changed bar and the bars on both sides of it.
        let mut touched = IdSet::default();
        for at in &update.changed_at {
            let b = at.get() as usize;
            for k in [b.checked_sub(1), Some(b), b.checked_add(1)]
                .into_iter()
                .flatten()
            {
                if let Some(bar) = bars.get(k) {
                    touched.insert(*bar);
                }
            }
        }
        let from = change
            .meter_from()
            .map(|m| (m.get() as usize).saturating_sub(1));
        let spans = update
            .drawn_spans
            .iter()
            .map(|(a, b)| (a.get() as usize, b.get() as usize))
            .collect();
        Self {
            all,
            bars: touched,
            spans,
            from,
            numbers: change
                .inserted()
                .iter()
                .chain(change.removed())
                .any(|o| matches!(o, ObjectRef::Bar(_))),
        }
    }

    /// Whether a system of these bars, starting at position `first`, was touched: everything
    /// is, it ends at or after [`Self::from`], one of its bars is, or it overlaps the span of a
    /// drawn object that changed. O(bars of the system + spans).
    fn any(&self, bars: &[BarId], first: usize) -> bool {
        let end = first + bars.len();
        self.all
            || self.from.is_some_and(|from| end > from)
            || self.spans.iter().any(|&(a, b)| a < end && b >= first)
            || bars.iter().any(|b| self.bars.contains(b))
    }
}
