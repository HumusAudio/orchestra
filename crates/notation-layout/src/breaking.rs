// SPDX-License-Identifier: GPL-3.0-or-later

//! # S3 — line breaking: the bars of each system, solved optimally and updated from an edit (F2.20a3a)
//!
//! A [`Breaker`] decides which bars go on each **system** of the page view (ADR-0056 EG1, S3) for
//! a given line width, and keeps that decision up to date after every edit (EG5). It reads only
//! the cells and columns of an [`Engraver`] (S1, S2) and the document; it draws nothing (the
//! systems are placed by [`crate::line::place_row`], module [`crate::page`]).
//!
//! ## A system's width under a force
//! A system of bars `i..=j` is as wide as the sum of each bar's spacing width under the
//! system's force F ([`BarColumns::width`], piecewise linear in F) plus parts that do not depend
//! on F, measured once per bar ([`BarMetrics`]): the full prefix of its first bar (clef, key, the
//! time signature where shown), the prefix of what changes at each later bar, the barlines, and at
//! the end the barline and courtesy signs a line break shows (decision P4). The **force** of the
//! system is the F at which that sum equals the line width.
//!
//! ### The force, solved exactly (EG5)
//! Each spring is `max(min, F · inv)`, so the system's width `w(F)` is a sum of convex,
//! non-decreasing, piecewise linear functions: convex and piecewise linear itself. The solve
//! (`solve`) starts at the highest threshold of the system's bars, where every spring is
//! stretched and `w` is a straight line, and if the root lies lower it follows **Newton's method
//! from the right with the left derivative** ([`BarColumns::stretch_below`]): for a convex
//! function the tangent lies below the curve, so each step lands at or right of the root, never
//! past it, and on a piecewise linear function each step either reaches the root's piece (and
//! then the root, exactly) or crosses at least one threshold. In practice two or three steps;
//! never more than the number of distinct thresholds. This replaces the prototype's bisection
//! (2.1–4.4 ms per re-breaking on the heavy score) with arithmetic that is exact up to
//! rounding. Only `+ − × ÷` and comparisons: the same bits on every platform (EG8).
//!
//! ## The best breaks: total fit (decision P1, approved by the owner on 2026-12-09)
//! Every system gets a **cost** ([`cost`], decision P2): the square of how far its force is from
//! the natural force 1 (compressing costs [`COMPRESS_WEIGHT`] times more than stretching, as
//! tight spacing is harder to read than loose), plus [`SYSTEM_PENALTY`] for each system, so that
//! fewer systems win when the spacing is otherwise alike. A system whose bars do not fit even at
//! their minimum widths is not allowed, unless it holds a single bar (which is then engraved
//! squeezed, at force 0, with [`OVERFULL_COST`]). The **last** system (decision P3, Dorico's
//! default) is stretched to the line width only when its natural width fills more than
//! [`LAST_FILL`] of it; otherwise it keeps the natural force and costs only its penalty.
//!
//! The breaks minimise the sum of the costs over the whole score, like LilyPond's optimal
//! breaker and Knuth and Plass's total fit for paragraphs: a dynamic programme **from the end**,
//! `best[i] = min over j (cost(i..=j) + best[j + 1])`, with `best[n] = 0`. Each entry keeps the
//! cost from bar `i` to the end and the length of the first system of that optimum, so the systems
//! are read by following lengths from bar 0.
//!
//! ### Why from the end: the update after an edit (EG5)
//! `best[i]` depends only on bars `i..`. When the widths of bars `e₀..=e₁` change, every
//! `best[i]` with `i > e₁` is still right, and the systems before the one holding `e₀` stay as
//! they are (EG5: no system above the caret moves while typing). So the update computes
//! `best[i]` again only from `e₁` down to `s`, the first bar of the system holding `e₀`: a handful
//! of bars, each trying the few systems that can start there (until one no longer fits). Then the
//! systems are followed from `s` with the kept entries: where the new path meets the old breaks
//! it goes on along them, which is EG5's "tail stopped when its breaks meet the old ones",
//! obtained for free. The entries before `s` may now be stale (they could reach the changed
//! bars): [`Breaker`] remembers from which bar on its entries are valid, and computes the stale
//! ones only when a later edit needs them, or when [`Breaker::reoptimise`] (the explicit full
//! re-optimisation of EG5) runs the programme from bar 0.
//!
//! ### Lengths, not indices
//! An entry stores the **number** of bars of its first system, not the index where the next one
//! starts: inserting or removing bars before an entry shifts its index but leaves its meaning,
//! so the entries after an inserted bar are moved, never recomputed.
//!
//! ## Forced breaks (F2.20a3b, ADR-0059, decision B7 approved by the owner on 2026-12-09)
//! A forced break of the document before bar `f` is a **fixed point**: no system holds both bar
//! `f − 1` and bar `f`, so a system always starts at `f`. The programme does not change: the runs
//! tried from a bar `i` stop before the first forced break after `i` (one binary search in the
//! sorted positions of the breaks), and the scores of the segments between forced breaks add up
//! as before. The system before a forced break is **justified** like any other (Dorico's and
//! MuseScore's behaviour): only the last system of the score keeps its natural spacing (P3). A
//! page break is a system break that also starts a new page: [`System::starts_page`], read by
//! the page view.
//!
//! After an edit, a break set, changed or removed before bar `f` counts as a change of the widths
//! of bars `f − 1` and `f`: the update runs exactly as for a note, from the system holding bar
//! `f − 1`, and the systems before it stay (EG5).
//!
//! ## Bars kept on one system (F2.22g, ADR-0066 precision AG7, choice A)
//! The two or four bars under one repeat sign belong together: the sign stands on the barline in
//! their middle. A system that ends inside such a group pays [`SPLIT_COST`], far more than any usual
//! spacing and less than a bar too wide for its line, so a group is cut only when it does not
//! fit on a line, or when a file holds a forced break inside it. A cost rather than a ban: the
//! programme is unchanged and always has a solution. The positions inside groups are read from
//! the document ([`bars_inside_repeat_signs`]) only when an edit touches a bar repeat or the
//! bars' order; a position gained or lost counts, like a forced break, as a change of the widths
//! of the bars on its two sides.
//!
//! ## What is measured again after an edit
//! The [`Update`] of the engraver says which bars changed. The breaking measures again
//! ([`bar_metrics`]) those bars and the bar before each (its barline and courtesy signs read the
//! next bar), every bar from the bar before the first changed meter (`meter_from`: a time
//! signature may now show), and every bar after a change of the form (barlines and repeats). A
//! bar whose measures and columns are both unchanged does not move any break: a pitch moved within
//! the same rhythm costs nothing here.
//!
//! ## Cost
//! - Opening: O(n · k) systems tried for n bars and at most k bars per system (the systems
//!   starting at a bar stop at the first one that does not fit), each solved in O(k · log s · t)
//!   for s springs per bar and t Newton steps (two or three); plus O(n · staves) to measure the
//!   bars.
//! - One edit: O(k²) systems tried around the edited system, plus the stale entries a far earlier
//!   edit needs (at most once per entry between two re-optimisations), plus O(n) to follow the
//!   systems and to compare the bar order.
//! - Memory: 16 + 24 bytes per bar (measures and entry).

use std::collections::{BTreeMap, BTreeSet};

use orchestra_core_model::{
    BarId, BreakKind, ChangeSet, Document, ObjectRef, bars_inside_repeat_signs,
};
use orchestra_core_time::BarIndex;

use crate::cell::Options;
use crate::column::BarColumns;
use crate::engraver::{Engraver, Update};
use crate::line::{BarInput, BarMetrics, PrefixGaps, bar_metrics};

/// The cost of each system (P2): fewer systems win when the spacing is otherwise alike.
/// Provisional, tuned by eye on the page view (a precision of ADR-0056, R58).
pub const SYSTEM_PENALTY: f64 = 0.1;

/// How much more a compressed system costs than a stretched one by the same amount (P2): spacing
/// below the natural one crowds the notes, which reads worse than loose spacing.
pub const COMPRESS_WEIGHT: f64 = 2.0;

/// The cost of a single bar too wide for the line (it is engraved squeezed at force 0): high
/// enough that it is only chosen when nothing else is possible.
pub const OVERFULL_COST: f64 = 10_000.0;

/// The cost of a system that ends inside the group of a two- or four-bar repeat sign (AG7): above
/// any usual spacing (a system stretched to thirty times its natural force costs about 850), below
/// [`OVERFULL_COST`].
pub const SPLIT_COST: f64 = 5_000.0;

/// The cost of a system whose bars cannot stretch at all (no spring can lengthen, an empty
/// system of fixed widths): drawn at its natural width, discouraged.
pub const RIGID_COST: f64 = 100.0;

/// The last system is stretched to the line width only when its natural width fills more than
/// this part of it (P3): Dorico's default, "only justify the final system when more than 50 %
/// full".
pub const LAST_FILL: f32 = 0.5;

/// The most Newton steps of one solve: a safety bound, never reached (each step crosses a
/// threshold or lands on the root, see the module documentation).
const MAX_STEPS: usize = 64;

/// What the breaking needs besides the document and the engraver.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BreakSetting {
    /// The width of a system, staff spaces: the page's width inside its margins.
    pub line_width: f32,
    /// The width of the **first** system, staff spaces: narrower than the others when the full
    /// names of the instruments stand before it (F2.22e3a, ADR-0068 AC4). The first system is the
    /// one that starts at bar 0, so only bar 0's optimum depends on it.
    pub first_width: f32,
    /// The prefix's gaps (the same the systems are placed with).
    pub gaps: PrefixGaps,
}

impl BreakSetting {
    /// Every system of the same width, `line_width`: a score that shows no names.
    #[must_use]
    pub const fn even(line_width: f32, gaps: PrefixGaps) -> Self {
        Self {
            line_width,
            first_width: line_width,
            gaps,
        }
    }

    /// The width of a system starting at bar `first`. O(1).
    const fn width_from(&self, first: usize) -> f32 {
        if first == 0 {
            self.first_width
        } else {
            self.line_width
        }
    }
}

/// One system: a run of consecutive bars and the force they are spaced with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct System {
    /// The position of its first bar in the bar order.
    pub first: usize,
    /// How many bars it holds (at least one).
    pub bars: usize,
    /// The spacing force: 1 is the natural spacing, more is looser, less tighter.
    pub force: f32,
    /// Whether it ends at a line break (every system but the last one): its last bar shows the
    /// barline of a break and the courtesy signs (P4).
    pub ends_at_break: bool,
    /// Whether a forced page break stands before its first bar (ADR-0059): the page view starts
    /// a new page with it.
    pub starts_page: bool,
}

/// How a run of bars fits on one line (the result of `solve` plus the cost).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// The force the run is spaced with.
    pub force: f32,
    /// The run's cost (P2, P3).
    pub cost: f64,
    /// Whether the run does not fit even at its minimum widths (then a single bar, squeezed).
    pub overfull: bool,
}

/// The kept optimum from one bar to the end.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Entry {
    /// The least total cost of the systems from this bar to the end.
    cost: f64,
    /// How many bars the first of those systems holds.
    bars: u32,
    /// Its force.
    force: f32,
}

/// What the line width leaves to the springs: the answer of `solve`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Solved {
    /// The force at which the springs fill the room exactly.
    Fits(f32),
    /// The springs do not fit even at their minimum lengths.
    Overfull,
    /// The springs fit with room to spare but none can stretch.
    Rigid,
}

/// What one [`Breaker::apply`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BreakUpdate {
    /// Bars measured again ([`bar_metrics`]).
    pub measured: usize,
    /// Systems tried (one solve each).
    pub tried: usize,
    /// The index of the first system that may differ from before, or `None` if the systems are
    /// unchanged. The systems before it are the same as before (EG5).
    pub first_system: Option<usize>,
}

/// The line breaking of one document (S3): the measures of every bar, the kept optima, the
/// systems.
#[derive(Debug, Clone)]
pub struct Breaker {
    /// The line width and the prefix's gaps.
    setting: BreakSetting,
    /// The layout's options (written or concert pitch), as the engraver's.
    options: Options,
    /// The bar order when last updated.
    bars: Vec<BarId>,
    /// The measures of each bar, same order.
    metrics: Vec<BarMetrics>,
    /// The kept optimum from each bar to the end, same order.
    entries: Vec<Entry>,
    /// The entries from this position on are valid; those before may be stale (module docs).
    valid_from: usize,
    /// The systems, in order.
    systems: Vec<System>,
    /// The bar of every clef change, key change and key override: a removed one is named by ID
    /// alone, and the bars around where it was must be measured again (its prefix, the barline
    /// before it, the courtesy signs). Found by the oracle: a key change to the key already in
    /// force changes no cell, yet the barline before it becomes double. A `BTreeMap` because
    /// `ObjectRef` is ordered; a few dozen marks in a score.
    marks: BTreeMap<ObjectRef, BarId>,
    /// The forced breaks of the document (ADR-0059) as (position of the bar they stand before,
    /// kind), sorted by position: read from the document at every update, O(k log n) for k
    /// breaks, a handful.
    forced: Vec<(usize, BreakKind)>,
    /// The positions of the bars that should not start a system, sorted: those inside the group of
    /// a two- or four-bar repeat sign (AG7). Empty for most scores.
    held: Vec<usize>,
}

impl Breaker {
    /// Breaks the whole document optimally from bar 0.
    #[must_use]
    pub fn new(doc: &Document, engraver: &Engraver, setting: BreakSetting) -> Self {
        let mut breaker = Self {
            setting,
            options: engraver.options(),
            bars: Vec::new(),
            metrics: Vec::new(),
            entries: Vec::new(),
            valid_from: 0,
            systems: Vec::new(),
            marks: BTreeMap::new(),
            forced: Vec::new(),
            held: Vec::new(),
        };
        breaker.rebuild(doc, engraver);
        breaker
    }

    /// The systems, in order.
    #[must_use]
    pub fn systems(&self) -> &[System] {
        &self.systems
    }

    /// The setting the breaking uses.
    #[must_use]
    pub const fn setting(&self) -> BreakSetting {
        self.setting
    }

    /// The bar order when last updated.
    #[must_use]
    pub fn bars(&self) -> &[BarId] {
        &self.bars
    }

    /// The measures of each bar, in bar order (for the tests: they must equal a fresh measure).
    #[must_use]
    pub fn metrics(&self) -> &[BarMetrics] {
        &self.metrics
    }

    /// From which bar on the kept optima are valid (for the tests: they must equal a fresh
    /// breaking's from there on).
    #[must_use]
    pub const fn valid_from(&self) -> usize {
        self.valid_from
    }

    /// The kept optimum from bar `i` to the end: (cost, bars of its first system, force), if `i`
    /// is a bar. Valid only from [`Self::valid_from`] on.
    #[must_use]
    pub fn optimum(&self, i: usize) -> Option<(f64, usize, f32)> {
        self.entries
            .get(i)
            .map(|e| (e.cost, e.bars as usize, e.force))
    }

    /// The systems the kept optima give from bar `start` to the end. O(systems).
    #[must_use]
    pub fn path_from(&self, start: usize) -> Vec<System> {
        let mut out = Vec::new();
        self.follow(start, &mut out);
        out
    }

    /// How bars `first..first + bars` fit on one line now, from the kept measures and the
    /// engraver's columns: what the systems were solved with. `None` for a run of several bars
    /// that does not fit, or past the end. For the tests (a kept system must still be the fit
    /// of its bars) and the tools that check a breaking by hand. O(bars · log s · t).
    #[must_use]
    pub fn fit_of(&self, engraver: &Engraver, first: usize, bars: usize) -> Option<Fit> {
        let mut columns = Vec::with_capacity(bars);
        let mut out = None;
        for j in first..first.checked_add(bars)? {
            out = Some(self.fit_run(engraver, first, j, &mut columns)?);
        }
        out
    }

    /// Measures every bar and runs the whole programme.
    fn rebuild(&mut self, doc: &Document, engraver: &Engraver) {
        self.marks = marks_of(doc);
        self.forced = forced_of(doc);
        self.held = held_of(doc);
        self.bars = engraver.bars().to_vec();
        self.metrics = (0..self.bars.len())
            .map(|b| self.measure(doc, engraver, b))
            .collect();
        self.entries = vec![
            Entry {
                cost: 0.0,
                bars: 1,
                force: 1.0,
            };
            self.bars.len()
        ];
        self.valid_from = self.bars.len();
        let mut tried = 0;
        self.solve_down(engraver, self.bars.len().saturating_sub(1), 0, &mut tried);
        self.systems.clear();
        let mut systems = Vec::new();
        self.follow(0, &mut systems);
        self.systems = systems;
    }

    /// Changes the width of the first system and of the others (F2.22e3a: the names left of the
    /// systems changed). Answers whether either did. The optima that depended on a changed width are
    /// stale from now on: all of them, or bar 0's alone when only the first system's changed. The
    /// systems follow at the next [`Self::reoptimise`], which the caller runs after
    /// [`Self::apply`]. O(1).
    pub(crate) fn set_widths(&mut self, first_width: f32, line_width: f32) -> bool {
        let same = |a: f32, b: f32| a.to_bits() == b.to_bits();
        let line_same = same(self.setting.line_width, line_width);
        if line_same && same(self.setting.first_width, first_width) {
            return false;
        }
        self.setting.line_width = line_width;
        self.setting.first_width = first_width;
        let n = self.bars.len();
        self.valid_from = if line_same {
            self.valid_from.max(1).min(n)
        } else {
            n
        };
        true
    }

    /// Runs the whole programme again from bar 0 and follows the optimum from there: the
    /// explicit full re-optimisation of EG5 (systems above the edit may move). O(n · k) systems
    /// tried for the stale entries only.
    pub fn reoptimise(&mut self, engraver: &Engraver) -> BreakUpdate {
        let mut update = BreakUpdate::default();
        if self.valid_from > 0 {
            self.solve_down(engraver, self.valid_from - 1, 0, &mut update.tried);
        }
        let mut systems = Vec::new();
        self.follow(0, &mut systems);
        let first = self
            .systems
            .iter()
            .zip(&systems)
            .take_while(|(a, b)| a == b)
            .count();
        if first < self.systems.len().max(systems.len()) {
            update.first_system = Some(first);
        }
        self.systems = systems;
        update
    }

    /// Reads the bars held to the one before them ([`held_of`]) again, and adds to `moved` those
    /// that began or ceased to be held, each with the bar before it: the cost of ending a system
    /// between the two changed. `splice` is the run of bars replaced, if any: its start, its end in
    /// the old order and its end in the new one. O(held bars × log).
    fn follow_held(
        &mut self,
        doc: &Document,
        splice: Option<(usize, usize, usize)>,
        moved: &mut Vec<usize>,
    ) {
        let now = held_of(doc);
        // The old positions as they are now: those after the spliced run moved with it; those
        // inside it are gone, and its bars are already among the moved ones.
        let was: BTreeSet<usize> = std::mem::take(&mut self.held)
            .into_iter()
            .filter_map(|b| match splice {
                Some((head, old_end, new_end)) if b >= head => {
                    b.checked_sub(old_end)?.checked_add(new_end)
                }
                _ => Some(b),
            })
            .collect();
        // Gained or lost: in exactly one of the two lists.
        let is: BTreeSet<usize> = now.iter().copied().collect();
        for &b in was.symmetric_difference(&is) {
            moved.push(b);
            moved.extend(b.checked_sub(1));
        }
        self.held = now;
    }

    /// Follows one `ChangeSet` (after the engraver has: `update` is its answer). See the module
    /// documentation.
    pub fn apply(
        &mut self,
        doc: &Document,
        engraver: &Engraver,
        change: &ChangeSet,
        update: &Update,
    ) -> BreakUpdate {
        let mut out = BreakUpdate::default();
        if update.rebuilt || engraver.options() != self.options {
            self.options = engraver.options();
            self.rebuild(doc, engraver);
            out.measured = self.bars.len();
            out.first_system = Some(0);
            return out;
        }
        // 1. The bar order: the common head and tail of the old and new orders; what lies between
        //    was inserted or removed (or both) and is measured afresh.
        let old_len = self.bars.len();
        let (spliced, head, new_middle_end) = self.follow_bars(engraver);
        let n = self.bars.len();
        // 2. The bars to measure again: the changed bars and the bar before each, the spliced
        //    run and the bar before it, every bar from the bar before `meter_from`, everything
        //    after a change of the form.
        let mut dirty: Vec<usize> = Vec::with_capacity(update.changed_at.len() * 2 + 2);
        for at in &update.changed_at {
            let b = at.get() as usize;
            dirty.push(b);
            if let Some(p) = b.checked_sub(1) {
                dirty.push(p);
            }
        }
        if spliced {
            dirty.extend(head.saturating_sub(1)..new_middle_end.min(n));
        }
        let mut from_all = change
            .meter_from()
            .map(|m| (m.get() as usize).saturating_sub(1));
        if change.form_changed() {
            from_all = Some(0);
        }
        if let Some(from) = from_all {
            dirty.extend(from..n);
        }
        // The clef and key marks touched: the bars around where each was and where it is now.
        self.mark_dirty(doc, change, &mut dirty);
        // The forced breaks, read again (a handful); positions may have moved with the bars.
        self.forced = forced_of(doc);
        dirty.sort_unstable();
        dirty.dedup();
        dirty.retain(|&b| b < n);
        // 3. Measure them; the bars whose measures or widths changed move the breaks.
        let mut moved: Vec<usize> = Vec::new();
        for &b in &dirty {
            let now = self.measure(doc, engraver, b);
            out.measured += 1;
            let in_splice = spliced && (head..new_middle_end).contains(&b);
            if let Some(slot) = self.metrics.get_mut(b)
                && (*slot != now || in_splice)
            {
                *slot = now;
                moved.push(b);
            }
        }
        moved.extend(update.widths_changed.iter().map(|b| b.get() as usize));
        // Bars came or went: `follow_bars` dropped the systems from there on, so they are broken
        // again from the bar now at that place (or the last one, when the end went) and the one
        // before it, whatever the measures say. Among bars all alike a deletion changes none of
        // them, and the systems would be lost: a blank page (F2.22b1, the owner's hand test). At
        // the start of the score it is the first system's width that counts too.
        if spliced {
            let at = head.min(n.saturating_sub(1));
            moved.push(at);
            moved.extend(at.checked_sub(1));
        }
        // A forced break set, changed or removed before bar `f`: as if bars `f − 1` and `f`
        // changed width (module docs, "Forced breaks"). A bar gone with its break was spliced.
        for bar in change.breaks_changed() {
            if let Some(at) = doc.bars().index_of(*bar) {
                let f = at.get() as usize;
                moved.push(f);
                if let Some(before) = f.checked_sub(1) {
                    moved.push(before);
                }
            }
        }
        // The groups of the bar-repeat signs, read again when one of them or the bars changed.
        if spliced || touches_repeats(change) {
            let old_end = new_middle_end.saturating_add(old_len).saturating_sub(n);
            let splice = spliced.then_some((head, old_end, new_middle_end));
            self.follow_held(doc, splice, &mut moved);
        }
        moved.retain(|&b| b < n);
        let (Some(&low), Some(&high)) = (moved.iter().min(), moved.iter().max()) else {
            return out;
        };
        // 4. The first bar of the system holding the lowest moved bar: everything before stays.
        let keep = self
            .systems
            .partition_point(|s| s.first <= low)
            .saturating_sub(1);
        let start = self.systems.get(keep).map_or(0, |s| s.first.min(low));
        // 5. The optima from the highest moved bar (or the stale ones, if they reach further)
        //    down to `start`.
        let top = high
            .max(self.valid_from.saturating_sub(1))
            .min(n.saturating_sub(1));
        self.solve_down(engraver, top, start, &mut out.tried);
        // 6. The systems: the kept ones, then the optimum from `start`.
        let mut systems: Vec<System> = self.systems.get(..keep).unwrap_or_default().to_vec();
        self.follow(start, &mut systems);
        let first = self
            .systems
            .iter()
            .zip(&systems)
            .take_while(|(a, b)| a == b)
            .count();
        if first < self.systems.len().max(systems.len()) {
            out.first_system = Some(first);
        }
        self.systems = systems;
        out
    }

    /// Brings the bar order, the measures and the entries in line with the engraver's bars.
    /// Returns whether bars were inserted or removed, the length of the common head, and where
    /// the new middle run ends (exclusive). The measures of the new middle run are placeholders,
    /// measured by the caller; the entries after it are moved (module docs, "lengths, not
    /// indices"); `valid_from` follows. O(n) comparisons of IDs.
    fn follow_bars(&mut self, engraver: &Engraver) -> (bool, usize, usize) {
        let now = engraver.bars();
        if now == self.bars.as_slice() {
            return (false, 0, 0);
        }
        let old_len = self.bars.len();
        let head = self
            .bars
            .iter()
            .zip(now)
            .take_while(|(a, b)| a == b)
            .count();
        let room = old_len.min(now.len()) - head;
        let tail = self
            .bars
            .iter()
            .rev()
            .zip(now.iter().rev())
            .take(room)
            .take_while(|(a, b)| a == b)
            .count();
        let old_end = old_len - tail;
        let new_end = now.len() - tail;
        let blank = BarMetrics {
            line_start: 0.0,
            inside: 0.0,
            barline: 0.0,
            at_break: 0.0,
        };
        let stale = Entry {
            cost: 0.0,
            bars: 1,
            force: 1.0,
        };
        self.metrics
            .splice(head..old_end, std::iter::repeat_n(blank, new_end - head));
        self.entries
            .splice(head..old_end, std::iter::repeat_n(stale, new_end - head));
        self.bars = now.to_vec();
        // The valid entries after the spliced run moved with it; inside it nothing is valid.
        self.valid_from = if self.valid_from >= old_end {
            self.valid_from - old_end + new_end
        } else {
            self.valid_from.max(new_end)
        };
        // Only the optimum of bar 0 is solved with the first system's width (F2.22e3a). When bars
        // came or went at the very start, the old bar 0 now lies at `new_end` (nothing was removed
        // before it), or the bar at `new_end` = 0 has just become the first: either way that one
        // entry was solved with the other width.
        if head == 0 && (old_end == 0 || new_end == 0) {
            self.valid_from = self
                .valid_from
                .max(new_end.saturating_add(1))
                .min(now.len());
        }
        // The systems reaching past the head are dropped here; the caller breaks the bars from there
        // again (it always counts the bar at `head` among the moved ones); the kept systems lie
        // before it and keep their positions.
        self.systems.retain(|s| s.first + s.bars <= head);
        if let Some(last) = self.systems.last_mut() {
            // A kept system's last bar may no longer end the document: it stays as it was, its
            // ending is decided again when the optimum is followed.
            last.ends_at_break = true;
        }
        (true, head, new_end)
    }

    /// Adds to `dirty` the bars around every clef change, key change and key override the
    /// change inserted, removed or replaced: where it was (the kept index) and where it is now
    /// (the document), each with the bars before and after it (the barline and courtesy signs
    /// before it, the key read at the next bar's start after a change inside its bar), and for a
    /// key mark (or the initial key) the bars around every key mark too. Then updates the index. O(marks touched · (marks + bars)) lookups: an edit of a mark is not
    /// "one note".
    fn mark_dirty(&mut self, doc: &Document, change: &ChangeSet, dirty: &mut Vec<usize>) {
        let touched: Vec<ObjectRef> = change
            .inserted()
            .iter()
            .chain(change.removed())
            .chain(change.replaced())
            .copied()
            .filter(|o| {
                matches!(
                    o,
                    ObjectRef::ClefChange(_)
                        | ObjectRef::KeyChange(_)
                        | ObjectRef::KeyOverride(_)
                        | ObjectRef::InitialKey
                )
            })
            .collect();
        if touched.is_empty() {
            return;
        }
        let now = marks_of(doc);
        let mut bars: Vec<BarId> = touched
            .iter()
            .flat_map(|object| [self.marks.get(object), now.get(object)])
            .flatten()
            .copied()
            .collect();
        // A key mark also changes the key **before** every later key mark: the naturals and the
        // courtesy signs of those changes read it, while their cells (which read the key after
        // them) stay equal. Found by the oracle. Every key mark's bar then, a few in a score.
        if touched.iter().any(|o| {
            matches!(
                o,
                ObjectRef::KeyChange(_) | ObjectRef::KeyOverride(_) | ObjectRef::InitialKey
            )
        }) {
            bars.extend(now.iter().filter_map(|(object, bar)| {
                matches!(object, ObjectRef::KeyChange(_) | ObjectRef::KeyOverride(_))
                    .then_some(*bar)
            }));
        }
        for bar in &bars {
            if let Some(b) = self.bars.iter().position(|x| x == bar) {
                dirty.extend(b.saturating_sub(1)..=b.saturating_add(1));
            }
        }
        dirty.sort_unstable();
        dirty.dedup();
        dirty.retain(|&b| b < self.bars.len());
        self.marks = now;
    }

    /// The measures of bar `b` now.
    fn measure(&self, doc: &Document, engraver: &Engraver, b: usize) -> BarMetrics {
        let blank = BarMetrics {
            line_start: 0.0,
            inside: 0.0,
            barline: 0.0,
            at_break: 0.0,
        };
        let Some(input) = input_of(engraver, b) else {
            return blank;
        };
        bar_metrics(
            doc,
            engraver.staves(),
            &input,
            self.setting.gaps,
            self.options,
        )
    }

    /// Computes the entries from `top` down to `bottom` (both included), each from the entries
    /// after it, which must be valid (the caller chooses `top` at or above the last stale entry);
    /// then everything from `bottom` on is valid, and nothing before it is known to be (an entry
    /// before `bottom` may lead to a bar whose entry just changed). O((top − bottom + 1) · k)
    /// systems tried.
    fn solve_down(&mut self, engraver: &Engraver, top: usize, bottom: usize, tried: &mut usize) {
        let n = self.bars.len();
        if n == 0 {
            self.valid_from = 0;
            return;
        }
        let mut columns: Vec<&BarColumns> = Vec::new();
        for i in (bottom..=top.min(n - 1)).rev() {
            let mut best: Option<Entry> = None;
            columns.clear();
            // A run from `i` stops before the first forced break after `i` (module docs).
            let end = self.segment_end(i);
            for j in i..end {
                let Some(fit) = self.fit_run(engraver, i, j, &mut columns) else {
                    break;
                };
                *tried += 1;
                let rest = if j + 1 == n {
                    0.0
                } else {
                    self.entries.get(j + 1).map_or(0.0, |e| e.cost)
                };
                // A system ending here would cut the group of a repeat sign (AG7).
                let split = if self.held.binary_search(&(j + 1)).is_ok() {
                    SPLIT_COST
                } else {
                    0.0
                };
                let total = fit.cost + rest + split;
                if best.is_none_or(|b| total < b.cost) {
                    best = Some(Entry {
                        cost: total,
                        bars: u32::try_from(j - i + 1).unwrap_or(u32::MAX),
                        force: fit.force,
                    });
                }
                // A run that does not fit stops the search: longer runs fit even less.
                if fit.overfull {
                    break;
                }
            }
            if let (Some(best), Some(slot)) = (best, self.entries.get_mut(i)) {
                *slot = best;
            }
        }
        // The entries below `bottom` may read the ones just computed: from here on only these
        // and the ones after them are known to be right.
        self.valid_from = bottom;
    }

    /// The end (exclusive) of the segment holding bar `i`: the position of the first forced break
    /// after `i`, or the number of bars. O(log k) for k forced breaks.
    fn segment_end(&self, i: usize) -> usize {
        let next = self.forced.partition_point(|&(f, _)| f <= i);
        self.forced.get(next).map_or(self.bars.len(), |&(f, _)| f)
    }

    /// How bars `i..=j` fit on one line, given the columns of `i..j` already in `columns` (the
    /// caller grows the run one bar at a time; this pushes bar `j`'s). `None` when bar `j` has
    /// no columns, or when a run of several bars does not fit (it is never chosen).
    fn fit_run<'e>(
        &self,
        engraver: &'e Engraver,
        i: usize,
        j: usize,
        columns: &mut Vec<&'e BarColumns>,
    ) -> Option<Fit> {
        let bar = *self.bars.get(j)?;
        columns.push(engraver.columns(bar)?);
        let last = j + 1 == self.bars.len();
        let width = self.run_constant(i, j, last);
        let line = self.setting.width_from(i);
        let fit = fit(columns, line - width, line, last);
        (!fit.overfull || i == j).then_some(fit)
    }

    /// The part of the width of bars `i..=j` on one line that does not depend on the force: the
    /// first bar's full prefix, the other bars' own prefixes, the barlines inside, and the end
    /// (the final barline, or the barline and courtesy signs of a break). O(j − i).
    fn run_constant(&self, i: usize, j: usize, last: bool) -> f32 {
        let mut width = 0.0;
        for (k, m) in self.metrics.iter().enumerate().take(j + 1).skip(i) {
            width += if k == i { m.line_start } else { m.inside };
            // Inside the run a bar ends with its barline; the last bar too when the run ends
            // the score, otherwise with what a break shows.
            width += if k < j || last { m.barline } else { m.at_break };
        }
        width
    }

    /// Appends the systems the kept optima give from `start` to the end.
    fn follow(&self, start: usize, out: &mut Vec<System>) {
        let n = self.bars.len();
        let mut i = start;
        while i < n {
            let Some(entry) = self.entries.get(i) else {
                break;
            };
            let bars = (entry.bars as usize).clamp(1, n - i);
            let starts_page = self
                .forced
                .binary_search_by_key(&i, |&(f, _)| f)
                .ok()
                .and_then(|k| self.forced.get(k))
                .is_some_and(|&(_, kind)| kind == BreakKind::Page);
            out.push(System {
                first: i,
                bars,
                force: entry.force,
                ends_at_break: i + bars < n,
                starts_page,
            });
            i += bars;
        }
    }
}

/// The forced breaks of `doc` as (position of their bar, kind), sorted by position (module docs,
/// "Forced breaks"). A break whose bar the document does not have is skipped (a valid document
/// has none). O(k log k) for k breaks (each bar's position by the bar table's hash map).
fn forced_of(doc: &Document) -> Vec<(usize, BreakKind)> {
    let mut out: Vec<(usize, BreakKind)> = doc
        .breaks()
        .iter()
        .filter_map(|b| {
            doc.bars()
                .index_of(b.bar())
                .map(|at| (at.get() as usize, b.kind()))
        })
        .collect();
    out.sort_unstable();
    out
}

/// The positions of the bars inside the groups of repeat signs, sorted ([`Breaker::held`]).
/// O(bar repeats).
fn held_of(doc: &Document) -> Vec<usize> {
    bars_inside_repeat_signs(doc)
        .into_iter()
        .map(|at| at as usize)
        .collect()
}

/// Whether `change` adds, removes or changes a bar repeat. O(objects of the change).
fn touches_repeats(change: &ChangeSet) -> bool {
    change
        .inserted()
        .iter()
        .chain(change.removed())
        .chain(change.replaced())
        .any(|object| matches!(object, ObjectRef::BarRepeat(_)))
}

/// The bar of every clef change, key change and key override of `doc`. O(marks).
fn marks_of(doc: &Document) -> BTreeMap<ObjectRef, BarId> {
    let mut out = BTreeMap::new();
    for mark in doc.key_changes().as_slice() {
        out.insert(ObjectRef::KeyChange(mark.id()), mark.bar());
    }
    for track in doc.tracks() {
        let instrument = track.instrument();
        for mark in instrument.key_overrides().as_slice() {
            out.insert(ObjectRef::KeyOverride(mark.id()), mark.bar());
        }
        for staff in instrument.staves() {
            for mark in staff.clef_changes().as_slice() {
                out.insert(ObjectRef::ClefChange(mark.id()), mark.bar());
            }
        }
    }
    out
}

/// The bar input of position `b` from the engraver's caches.
pub(crate) fn input_of(engraver: &Engraver, b: usize) -> Option<BarInput<'_>> {
    let bar = *engraver.bars().get(b)?;
    Some(BarInput {
        bar: BarIndex::new(u32::try_from(b).ok()?),
        cells: engraver
            .staves()
            .iter()
            .filter_map(|s| engraver.cell(*s, bar))
            .collect(),
        columns: engraver.columns(bar)?,
    })
}

/// How a run of bars with these `columns` fits in `room` (the line width minus the run's
/// constant part), for a line `line_width` wide; `last` when the run ends the score (P3).
#[must_use]
pub fn fit(columns: &[&BarColumns], room: f32, line_width: f32, last: bool) -> Fit {
    let natural: f32 = columns.iter().map(|c| c.width(1.0)).sum();
    // The last system keeps its natural spacing unless it is fuller than `LAST_FILL` (P3).
    if last && natural <= room && (line_width - room + natural) <= LAST_FILL * line_width {
        return Fit {
            force: 1.0,
            cost: SYSTEM_PENALTY,
            overfull: false,
        };
    }
    match solve(columns, room) {
        Solved::Fits(force) => Fit {
            force,
            cost: cost(force),
            overfull: false,
        },
        Solved::Overfull => Fit {
            force: 0.0,
            cost: OVERFULL_COST,
            overfull: true,
        },
        Solved::Rigid => Fit {
            force: 1.0,
            cost: RIGID_COST,
            overfull: false,
        },
    }
}

/// The cost of a system spaced with `force` (P2): the square of its distance from the natural
/// force, compression weighted by [`COMPRESS_WEIGHT`], plus [`SYSTEM_PENALTY`].
#[must_use]
pub fn cost(force: f32) -> f64 {
    let d = f64::from(force) - 1.0;
    let weight = if d < 0.0 { COMPRESS_WEIGHT } else { 1.0 };
    weight * d * d + SYSTEM_PENALTY
}

/// The force at which the spacing widths of `columns` add up to `room` (module docs, "the force,
/// solved exactly"). O(b · log s · t) for b bars, s springs a bar, t Newton steps.
fn solve(columns: &[&BarColumns], room: f32) -> Solved {
    let width = |f: f32| -> f32 { columns.iter().map(|c| c.width(f)).sum() };
    if width(0.0) > room {
        return Solved::Overfull;
    }
    // Above the highest threshold every spring that can stretch does: a straight line.
    let top = columns
        .iter()
        .map(|c| c.last_threshold())
        .fold(0.0_f32, f32::max);
    let at_top = width(top);
    if at_top <= room {
        let slope: f32 = columns.iter().map(|c| c.stretch_total()).sum();
        if slope <= 0.0 {
            return Solved::Rigid;
        }
        return Solved::Fits(top + (room - at_top) / slope);
    }
    // Newton from the right with the left derivative: each step lands at or right of the root.
    let mut force = top;
    let mut w = at_top;
    for _ in 0..MAX_STEPS {
        let slope: f32 = columns.iter().map(|c| c.stretch_below(force)).sum();
        if slope <= 0.0 {
            break;
        }
        let next = (force - (w - room) / slope).max(0.0);
        if next >= force {
            break;
        }
        force = next;
        w = width(force);
        if w <= room {
            break;
        }
    }
    Solved::Fits(force)
}
