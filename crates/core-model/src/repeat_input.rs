// SPDX-License-Identifier: GPL-3.0-or-later

//! Putting and taking away bar repeats (%) from the window (SCALETTA F2.22d3, ADR-0066
//! precisions R1–R10 of 2026-12-26; the composed command ADR-0026 X4 left to F2.22; the two- and
//! four-bar signs: F2.22g, precisions AG1–AG10 of 2026-12-31):
//! [`Command::RepeatBars`](crate::Command::RepeatBars), and the part of
//! [`Command::ClearBars`](crate::Command::ClearBars) that takes signs away.
//!
//! # Signs and groups
//! A one-bar sign stands in one bar. A two- or four-bar sign stands for a **group** of two or four
//! bars, drawn once on the group's middle barline. "Sign" below means the bars of one sign: one
//! bar, or one group.
//!
//! # A run, not one object per bar (R5)
//! A [`BarRepeat`] covers `count` consecutive bars and every sign of it repeats the **`span`
//! written bars before the run**. Two runs side by side would be wrong: the second one's source
//! would be bars under a sign, which hold no events, so it would play silence. New signs that touch
//! a run of the same span therefore **join** it, and whatever the order in which the user puts them,
//! a row of signs is one run whose source is the last written bars. Groups join only when they
//! line up (their first bars a whole number of spans apart); out of step they are refused (AG4).
//!
//! # Which bars a two- or four-bar sign takes (AG2, choice A)
//! A range of whole groups gives one sign per group. A **single bar** stands for the group that
//! starts there, as in MuseScore Studio (select the first blank measure), but only when the bars it
//! adds hold no notes: music that was not selected is never taken away without a word. Any
//! other range is refused ([`DocumentError::BarRepeatGroup`]).
//!
//! # What is refused (R6)
//! - Without `span` bars before it: nothing (or not enough) to repeat.
//! - A bar as long as its source is what the sign can stand for: another length would leave a hole
//!   or cut the music.
//! - A repeat barline, a volta, a marker or a jump between the source and the signs (rule 11 of
//!   `Document::validate`, checked after the command).
//! - Notes of another staff's voice drawn on this one: they belong to a hand that is not selected,
//!   so emptying the bar does not take them (ADR-0066 U6).
//! - Bars tied to a sign of another span, or to groups out of step.
//! - A forced system or page break inside a group (AG8, choice A): the sign needs its bars on one
//!   system. [`Command::SetBreak`](crate::Command::SetBreak) refuses the same from its side
//!   ([`refuse_break_inside`]). A file may still hold both: the document stays valid.
//!
//! # Taking a sign away (R8)
//! The signs **after** it in its run go too: they would otherwise repeat the rest left in its
//! place, and the music would change without a word. The bars get whole-bar rests. A group goes
//! whole, whichever of its bars is asked for.

use orchestra_core_time::BarIndex;

use crate::bar_repeat::{BarRepeat, BarRepeatSpan};
use crate::document::{Document, DocumentError};
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::id::{BarId, BarRepeatId, StaffId};
use crate::selection::{BarCell, BarRange, Selected, Selection};

impl Document {
    /// The bar repeat covering `bar` on `staff`, if any: the bar then holds no events there, and
    /// what is played is its source (ADR-0025 §6).
    ///
    /// # How
    /// An instrument keeps its repeats sorted by first bar, every staff mixed. Those of one staff
    /// never overlap, so only the last one of the staff starting at or before `bar` can cover it.
    ///
    /// # Complexity
    /// O(staves) to find the instrument, O(log n) among its n repeats, plus the repeats of its
    /// other staves stepped over.
    #[must_use]
    pub fn bar_repeat_at(&self, staff: StaffId, bar: BarIndex) -> Option<&BarRepeat> {
        let (instrument, _) = self.staff(staff)?;
        let repeats = instrument.bar_repeats();
        let after = repeats.partition_point(|r| self.bars().key(r.first()) <= bar.get());
        let nearest = repeats
            .get(..after)?
            .iter()
            .rev()
            .find(|r| r.staff() == staff)?;
        let (_, _, end) = nearest.covered(self.bars());
        (bar.get() < end).then_some(nearest)
    }

    /// The bar whose music is played in `bar` on `staff`, when `bar` is under a bar repeat: the
    /// source of the sign (ADR-0025 P3). `None` for a bar without a sign. Cost of
    /// [`Self::bar_repeat_at`].
    #[must_use]
    pub fn repeated_bar(&self, staff: StaffId, bar: BarIndex) -> Option<BarId> {
        let repeat = self.bar_repeat_at(staff, bar)?;
        let (source, first, _) = repeat.covered(self.bars());
        let within = bar
            .get()
            .saturating_sub(first)
            .checked_rem(repeat.span().bars())?;
        self.bars()
            .id_at(BarIndex::new(source.saturating_add(within)))
    }

    /// The bars of the one sign covering `bar` on `staff`, as a range from its first to its last
    /// bar: one bar for the one-bar sign, the whole group for the others (AG9). `None` for a bar
    /// without a sign. Cost of [`Self::bar_repeat_at`].
    #[must_use]
    pub fn bar_repeat_sign(&self, staff: StaffId, bar: BarIndex) -> Option<BarRange> {
        let repeat = self.bar_repeat_at(staff, bar)?;
        let (_, first, _) = repeat.covered(self.bars());
        let span = repeat.span().bars();
        // `span` is 1, 2 or 4, never 0.
        let part = bar.get().saturating_sub(first).checked_rem(span)?;
        let start = bar.get().saturating_sub(part);
        let cell = |index| {
            Some(BarCell {
                staff,
                bar: self.bars().id_at(BarIndex::new(index))?,
            })
        };
        Some(BarRange {
            anchor: cell(start)?,
            focus: cell(start.saturating_add(span).saturating_sub(1))?,
        })
    }
}

impl Selection {
    /// The bars that *Repeat the previous bar* acts on (R3), as ranges for
    /// [`Command::RepeatBars`](crate::Command::RepeatBars): the selected range; or the bars of the
    /// selected notes, chords and rests, on the staff their voice lives on, neighbouring bars of
    /// a staff together, in staff and bar order. Bars between two picked ones are **not** taken:
    /// the command empties what it covers. Empty when nothing with a bar is selected.
    ///
    /// # Complexity
    /// O(n log n) for n selected objects, plus O(staves).
    #[must_use]
    pub fn repeat_ranges(&self, doc: &Document) -> Vec<BarRange> {
        if let Some(range) = self.range() {
            return vec![range];
        }
        let order = crate::navigate::staves(doc);
        let mut cells: Vec<(usize, u32)> = self
            .objects()
            .iter()
            .filter_map(|object| {
                let placed = match *object {
                    Selected::Event(id) => doc.event(id)?,
                    Selected::Note(id) => doc.note(id)?.0,
                    Selected::Object(_) | Selected::Meter(_) => return None,
                };
                let (_, voice) = doc.voice(placed.voice())?;
                let staff = order.iter().position(|s| *s == voice.home_staff())?;
                Some((staff, doc.bars().index_of(placed.bar())?.get()))
            })
            .collect();
        cells.sort_unstable();
        cells.dedup();
        // Runs of consecutive bars of one staff: (staff, first, last).
        let mut runs: Vec<(usize, u32, u32)> = Vec::new();
        for (staff, bar) in cells {
            match runs.last_mut() {
                Some((s, _, last)) if *s == staff && last.saturating_add(1) == bar => *last = bar,
                _ => runs.push((staff, bar, bar)),
            }
        }
        runs.into_iter()
            .filter_map(|(staff, first, last)| {
                let staff = *order.get(staff)?;
                let cell = |bar| {
                    Some(BarCell {
                        staff,
                        bar: doc.bars().id_at(BarIndex::new(bar))?,
                    })
                };
                Some(BarRange {
                    anchor: cell(first)?,
                    focus: cell(last)?,
                })
            })
            .collect()
    }

    /// The sign selected, from its first to its last bar, when the selection lies on one staff
    /// within one bar-repeat sign: how a sign is selected (R9, AG9), since it is all its bars show.
    /// A part of a group (a range shrunk by the keyboard) names the whole sign. Cost of
    /// [`Document::bar_repeat_at`].
    #[must_use]
    pub fn bar_repeat_sign(&self, doc: &Document) -> Option<BarRange> {
        let range = self.range().filter(|r| r.anchor.staff == r.focus.staff)?;
        let anchor = doc.bars().index_of(range.anchor.bar)?;
        let focus = doc.bars().index_of(range.focus.bar)?;
        let sign = doc.bar_repeat_sign(range.anchor.staff, anchor)?;
        // The other end in the same sign: the bars between are then in it too.
        (doc.bar_repeat_sign(range.focus.staff, focus)? == sign).then_some(sign)
    }

    /// Selects the bar `cell` as a click on it does: its bar, or, when a bar-repeat sign covers it,
    /// every bar of that sign (AG9). Cost of [`Document::bar_repeat_at`].
    pub fn select_bar_or_sign(&mut self, doc: &Document, cell: BarCell) {
        let sign = doc
            .bars()
            .index_of(cell.bar)
            .and_then(|bar| doc.bar_repeat_sign(cell.staff, bar));
        match sign {
            Some(sign) => *self = Self::Range(sign),
            None => self.select_bar(cell),
        }
    }
}

impl BarRange {
    /// How many cells the range has: its bars times its staves. 0 for a range the document does
    /// not have. O(staves of the document).
    #[must_use]
    pub fn cells(&self, doc: &Document) -> u32 {
        let (Ok(staves), Ok((low, high))) = (self.staves(doc), self.bars(doc)) else {
            return 0;
        };
        let bars = high.get().saturating_sub(low.get()).saturating_add(1);
        u32::try_from(staves.len())
            .unwrap_or(u32::MAX)
            .saturating_mul(bars)
    }

    /// The bars that signs of `span` asked for on this range take (AG2, module documentation): the
    /// range itself, in bar order, when it holds whole groups; from a single bar, the group that
    /// starts there, if the bars added hold no notes on the range's staves.
    ///
    /// # Errors
    /// [`DocumentError::BarRepeatGroup`] for any other range, or a group past the end of the score;
    /// [`DocumentError::UnknownStaff`], [`DocumentError::UnknownBar`].
    ///
    /// # Complexity
    /// O(staves + events of the bars added).
    pub fn for_bar_repeats(
        &self,
        doc: &Document,
        span: BarRepeatSpan,
    ) -> Result<Self, DocumentError> {
        let (low, high) = self.bars(doc)?;
        let bars = high.get().saturating_sub(low.get()).saturating_add(1);
        // `span` is 1, 2 or 4, never 0.
        let whole = bars.checked_rem(span.bars()) == Some(0);
        let end = if whole {
            high
        } else if bars == 1 {
            BarIndex::new(low.get().saturating_add(span.bars()).saturating_sub(1))
        } else {
            return Err(DocumentError::BarRepeatGroup(span));
        };
        let refused = || DocumentError::BarRepeatGroup(span);
        let first = doc.bars().id_at(low).ok_or_else(refused)?;
        let last = doc.bars().id_at(end).ok_or_else(refused)?;
        if !whole {
            for staff in self.staves(doc)? {
                if has_notes(doc, staff, high.get().saturating_add(1), end.get()) {
                    return Err(refused());
                }
            }
        }
        Ok(Self {
            anchor: BarCell {
                staff: self.anchor.staff,
                bar: first,
            },
            focus: BarCell {
                staff: self.focus.staff,
                bar: last,
            },
        })
    }

    /// How many signs [`Command::ClearBars`](crate::Command::ClearBars) takes away over this
    /// range (R8): those in it and those after them in their runs, on every staff. For the
    /// sentence of the screen reader. 0 for a range the document does not have.
    ///
    /// # Complexity
    /// O(staves × bar repeats of an instrument).
    #[must_use]
    pub fn bar_repeats_cleared(&self, doc: &Document) -> u32 {
        cuts(doc, *self)
            .unwrap_or_default()
            .iter()
            .map(|cut| cut.end.saturating_sub(cut.from) / cut.repeat.span().bars())
            .fold(0, u32::saturating_add)
    }
}

/// A bar repeat that loses its bars from `from` on (R8).
#[derive(Debug, Clone, Copy)]
pub(crate) struct RepeatCut {
    /// The repeat, as it is before the command.
    pub(crate) repeat: BarRepeat,
    /// The first bar that loses its sign: a whole number of spans from the repeat's first bar.
    pub(crate) from: u32,
    /// The end of the repeat (excluded): every bar of `from..end` gets a rest.
    pub(crate) end: u32,
}

impl RepeatCut {
    /// The edit that shortens the repeat, or removes it when nothing is left. O(1).
    pub(crate) fn edit(&self, doc: &Document) -> Edit {
        let (_, first, _) = self.repeat.covered(doc.bars());
        let left = self.from.saturating_sub(first);
        if left == 0 {
            Edit::Remove(ObjectRef::BarRepeat(self.repeat.id()))
        } else {
            Edit::Replace(Object::BarRepeat(
                self.repeat.with_bars(self.repeat.first(), left),
            ))
        }
    }
}

/// The repeats with a sign in `range`, each cut from the first of its signs there (R8).
/// O(staves × bar repeats of an instrument).
///
/// # Errors
/// [`DocumentError::UnknownStaff`], [`DocumentError::UnknownBar`].
pub(crate) fn cuts(doc: &Document, range: BarRange) -> Result<Vec<RepeatCut>, DocumentError> {
    let staves = range.staves(doc)?;
    let (low, high) = range.bars(doc)?;
    let mut out = Vec::new();
    for repeat in doc
        .instruments()
        .flat_map(crate::document::Instrument::bar_repeats)
        .filter(|r| staves.contains(&r.staff()))
    {
        let (_, first, end) = repeat.covered(doc.bars());
        if high.get() < first || end <= low.get() {
            continue;
        }
        // Whole signs only: a two-bar sign cannot lose its second half alone.
        let kept = low.get().saturating_sub(first);
        let span = repeat.span().bars();
        out.push(RepeatCut {
            repeat: *repeat,
            from: first.saturating_add(kept.saturating_sub(kept % span)),
            end,
        });
    }
    Ok(out)
}

/// What the signs of one staff become: decided on the document before anything changes.
struct Plan {
    /// The staff.
    staff: StaffId,
    /// The first bar under a sign.
    first: u32,
    /// How many bars, the runs joined included.
    count: u32,
    /// The runs that are joined, in bar order: the first one stays (with its ID), grown.
    joined: Vec<BarRepeat>,
}

/// Decides the run that signs of `span` on `low..=high` of `staff` (whole groups) give (R5), or
/// `None` when every bar already has its sign. O(bar repeats of the instrument + bars of the run ×
/// log m + breaks of the document × log bars).
///
/// # Errors
/// [`DocumentError::NothingToRepeat`] at the start of the score; [`DocumentError::InsideBarRepeat`]
/// near a sign of another span or groups out of step; [`DocumentError::BarRepeatLength`] for a bar
/// of another length than the one it repeats; [`DocumentError::BreakInBarRepeat`] for a forced break
/// inside a group.
fn plan(
    doc: &Document,
    staff: StaffId,
    low: BarIndex,
    high: BarIndex,
    span: BarRepeatSpan,
) -> Result<Option<Plan>, DocumentError> {
    let (instrument, _) = doc.staff(staff).ok_or(DocumentError::UnknownStaff(staff))?;
    let (mut first, mut end) = (low.get(), high.get().saturating_add(1));
    let mut joined = Vec::new();
    // Sorted by first bar, so a run joined at the left is met before those on the right.
    for repeat in instrument
        .bar_repeats()
        .iter()
        .filter(|r| r.staff() == staff)
    {
        let (source, run_first, run_end) = repeat.covered(doc.bars());
        // Same sign and in step: whole groups lie between the two first bars.
        let in_step = repeat.span() == span
            && run_first.abs_diff(low.get()).checked_rem(span.bars()) == Some(0);
        if in_step {
            if run_first <= end && low.get() <= run_end {
                if run_first <= low.get() && high.get() < run_end {
                    return Ok(None);
                }
                first = first.min(run_first);
                end = end.max(run_end);
                joined.push(*repeat);
            }
        } else if source < end && low.get() < run_end.saturating_add(span.bars()) {
            // The new signs would cover its source or its bars, or repeat bars of it, which hold
            // no events (the new source is the `span` bars before `low`).
            return Err(DocumentError::InsideBarRepeat(repeat.id()));
        }
    }
    let bars = span.bars();
    // The source: `span` written bars before the first sign.
    let source = first
        .checked_sub(bars)
        .ok_or(DocumentError::NothingToRepeat)?;
    let length = |bar: u32| doc.meter_map().bar_length(BarIndex::new(bar));
    for bar in first..end {
        // Its bar of the source, `first - source` being one whole span.
        let part = bar.saturating_sub(first).checked_rem(bars).unwrap_or(0);
        if length(bar)? != length(source.saturating_add(part))? {
            let id = doc.bars().id_at(BarIndex::new(bar));
            return Err(DocumentError::BarRepeatLength(
                id.ok_or(DocumentError::PastLastBar)?,
            ));
        }
    }
    for b in doc.breaks() {
        let at = doc.bar_index(b.bar())?.get();
        if splits_group(at, (first, end), bars) {
            return Err(DocumentError::BreakInBarRepeat(b.bar()));
        }
    }
    Ok(Some(Plan {
        staff,
        first,
        count: end.saturating_sub(first),
        joined,
    }))
}

/// Whether a new system starting at bar `at` would cut a sign of the run `first..end` of signs of
/// `span` bars: strictly inside a group, not between two of them. Always false for one-bar signs.
/// O(1).
fn splits_group(at: u32, run: (u32, u32), span: u32) -> bool {
    let (first, end) = run;
    first < at && at < end && at.saturating_sub(first).checked_rem(span) != Some(0)
}

/// The bars that must not start a system, as positions in ascending order without duplicates: those
/// strictly inside the group of a two- or four-bar sign, on any staff (AG7). The line breaking reads
/// them. Empty, without allocating, for a score without such signs.
///
/// # Complexity
/// O(bar repeats of the document + p log p) for p such positions.
#[must_use]
pub fn bars_inside_repeat_signs(doc: &Document) -> Vec<u32> {
    let mut out = Vec::new();
    for repeat in doc
        .instruments()
        .flat_map(crate::document::Instrument::bar_repeats)
        .filter(|r| r.span() != BarRepeatSpan::One)
    {
        let (_, first, end) = repeat.covered(doc.bars());
        out.extend((first..end).filter(|&at| splits_group(at, (first, end), repeat.span().bars())));
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// Refuses a forced break before the bar at `at` when it would cut the group of a two- or four-bar
/// sign (AG8, choice A). O(bar repeats of the document).
///
/// # Errors
/// [`DocumentError::BreakInBarRepeat`], naming `bar`.
pub(crate) fn refuse_break_inside(
    doc: &Document,
    bar: BarId,
    at: BarIndex,
) -> Result<(), DocumentError> {
    let cut = doc
        .instruments()
        .flat_map(crate::document::Instrument::bar_repeats)
        .any(|repeat| {
            let (_, first, end) = repeat.covered(doc.bars());
            splits_group(at.get(), (first, end), repeat.span().bars())
        });
    if cut {
        return Err(DocumentError::BreakInBarRepeat(bar));
    }
    Ok(())
}

/// Whether a chord is drawn on `staff` in the bars `low..=high`, whatever its voice. O(voices of the
/// instrument × bars + events there).
fn has_notes(doc: &Document, staff: StaffId, low: u32, high: u32) -> bool {
    doc.staff(staff).is_some_and(|(instrument, _)| {
        instrument.voices().iter().any(|voice| {
            (low..=high).any(|bar| {
                voice
                    .events_at(BarIndex::new(bar))
                    .iter()
                    .any(|p| p.event().staff() == staff && p.event().chord().is_some())
            })
        })
    })
}

/// Executes [`Command::RepeatBars`](crate::Command::RepeatBars) (see the module documentation).
///
/// # Errors
/// Those of [`BarRange::for_bar_repeats`] and [`plan`], and [`DocumentError::NotesOfAnotherStaff`]; the emptying's
/// ([`DocumentError::OverwritesTuplet`]); the edits'.
///
/// # Complexity
/// That of emptying the bars, plus O(staves × (bar repeats + bars × voices)).
pub(crate) fn repeat_bars(
    tx: &mut Transaction<'_>,
    range: BarRange,
    span: BarRepeatSpan,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let range = range.for_bar_repeats(doc, span)?;
    let (low, high) = range.bars(doc)?;
    let mut plans = Vec::new();
    for staff in range.staves(doc)? {
        plans.extend(plan(doc, staff, low, high, span)?);
    }
    if plans.is_empty() {
        return Ok(());
    }
    crate::clear_bars::empty(tx, range, crate::clear_bars::Leave::Nothing)?;
    for plan in plans {
        put_plan(tx, &plan, low, high, span)?;
    }
    Ok(())
}

/// Puts signs of `span` on `low..=high` of `staff`, whole groups whose bars are already empty: what the
/// paste of a range does after writing its music (F2C.01a, ADR-0070 CP7). Nothing when every bar
/// has its sign.
///
/// # Errors
/// Those of [`plan`]; [`DocumentError::NotesOfAnotherStaff`]; the edits'.
///
/// # Complexity
/// That of [`plan`], plus O(voices of the instrument × bars).
pub(crate) fn put_signs(
    tx: &mut Transaction<'_>,
    staff: StaffId,
    low: BarIndex,
    high: BarIndex,
    span: BarRepeatSpan,
) -> Result<(), CommandError> {
    match plan(tx.document(), staff, low, high, span)? {
        Some(plan) => put_plan(tx, &plan, low, high, span),
        None => Ok(()),
    }
}

/// Writes the run that `plan` decided for signs of `span` on the bars `low..=high`, which hold no music
/// any more: the runs it joins become one. O(runs joined + voices × bars + events there).
///
/// # Errors
/// [`DocumentError::NotesOfAnotherStaff`]; the edits'.
fn put_plan(
    tx: &mut Transaction<'_>,
    plan: &Plan,
    low: BarIndex,
    high: BarIndex,
    span: BarRepeatSpan,
) -> Result<(), CommandError> {
    let doc = tx.document();
    if let Some(event) = drawn_there(doc, plan.staff, low, high) {
        return Err(DocumentError::NotesOfAnotherStaff(event).into());
    }
    let first = doc
        .bars()
        .id_at(BarIndex::new(plan.first))
        .ok_or(DocumentError::PastLastBar)?;
    // The other runs before the first one grows over them.
    for run in plan.joined.iter().skip(1) {
        tx.apply(Edit::Remove(ObjectRef::BarRepeat(run.id())))?;
    }
    let edit = if let Some(run) = plan.joined.first() {
        Edit::Replace(Object::BarRepeat(run.with_bars(first, plan.count)))
    } else {
        let id = BarRepeatId::from_counter(tx.new_id()?);
        Edit::Insert(Object::BarRepeat(BarRepeat::new(
            id, plan.staff, first, plan.count, span,
        )))
    };
    tx.apply(edit)
}

/// The first event drawn on `staff` in the bars `low..=high`, whatever its voice: after the
/// emptying, only one of a voice living on another staff can be left. O(voices × bars + events).
fn drawn_there(
    doc: &Document,
    staff: StaffId,
    low: BarIndex,
    high: BarIndex,
) -> Option<crate::id::EventId> {
    let (instrument, _) = doc.staff(staff)?;
    instrument.voices().iter().find_map(|voice| {
        (low.get()..=high.get()).find_map(|bar| {
            voice
                .events_at(BarIndex::new(bar))
                .iter()
                .find(|placed| placed.event().staff() == staff)
                .map(|placed| placed.event().id())
        })
    })
}
