// SPDX-License-Identifier: GPL-3.0-or-later

//! Putting and taking away one-bar repeats (%) from the window (SCALETTA F2.22d3, ADR-0066
//! precisions R1–R10 of 2026-12-26; the composed command ADR-0026 X4 left to F2.22):
//! [`Command::RepeatBars`](crate::Command::RepeatBars), and the part of
//! [`Command::ClearBars`](crate::Command::ClearBars) that takes signs away.
//!
//! # A run, not one object per bar (R5)
//! A [`BarRepeat`] of the one-bar span covers `count` consecutive bars and all of them repeat the
//! **one written bar before the run**. Two runs side by side would be wrong: the second one's
//! source would be a bar under a sign, which holds no events, so it would play silence. New signs
//! that touch a run therefore **join** it, and whatever the order in which the user puts them, a
//! row of signs is one run whose source is the last written bar.
//!
//! # What is refused (R6)
//! - The first bar of the score: nothing comes before it.
//! - A bar as long as its source is what the sign can stand for: another length would leave a hole
//!   or cut the music.
//! - A repeat barline, a volta, a marker or a jump between the source and the signs (rule 11 of
//!   `Document::validate`, checked after the command).
//! - Notes of another staff's voice drawn on this one: they belong to a hand that is not selected,
//!   so emptying the bar does not take them (ADR-0066 U6).
//! - Bars tied to a two- or four-bar sign (only a file can hold one).
//!
//! # Taking a sign away (R8)
//! The signs **after** it in its run go too: they would otherwise repeat the rest left in its
//! place, and the music would change without a word. The bars get whole-bar rests.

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
                    Selected::Object(_) => return None,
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

    /// The staff and bar of the sign selected, when the selection is exactly one bar of one staff
    /// under a bar repeat: how a sign is selected (R9), since it is all its bar shows. Cost of
    /// [`Document::bar_repeat_at`].
    #[must_use]
    pub fn bar_repeat_cell(&self, doc: &Document) -> Option<BarCell> {
        let range = self.range().filter(|r| r.anchor == r.focus)?;
        let index = doc.bars().index_of(range.anchor.bar)?;
        doc.bar_repeat_at(range.anchor.staff, index)?;
        Some(range.anchor)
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

/// Decides the run that signs on `low..=high` of `staff` give (R5), or `None` when every bar
/// already has its sign. O(bar repeats of the instrument + bars of the run × log m).
///
/// # Errors
/// [`DocumentError::NothingToRepeat`] at the start of the score; [`DocumentError::InsideBarRepeat`]
/// near a two- or four-bar sign; [`DocumentError::BarRepeatLength`] for a bar of another length.
fn plan(
    doc: &Document,
    staff: StaffId,
    low: BarIndex,
    high: BarIndex,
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
        if repeat.span() != BarRepeatSpan::One {
            // Touching its source or its bars, or right after it (its last bar has no events to
            // repeat).
            if source < end && low.get() <= run_end {
                return Err(DocumentError::InsideBarRepeat(repeat.id()));
            }
        } else if run_first <= end && low.get() <= run_end {
            if run_first <= low.get() && high.get() < run_end {
                return Ok(None);
            }
            first = first.min(run_first);
            end = end.max(run_end);
            joined.push(*repeat);
        }
    }
    let source = first.checked_sub(1).ok_or(DocumentError::NothingToRepeat)?;
    let length = |bar: u32| doc.meter_map().bar_length(BarIndex::new(bar));
    let wanted = length(source)?;
    for bar in first..end {
        if length(bar)? != wanted {
            let id = doc.bars().id_at(BarIndex::new(bar));
            return Err(DocumentError::BarRepeatLength(
                id.ok_or(DocumentError::PastLastBar)?,
            ));
        }
    }
    Ok(Some(Plan {
        staff,
        first,
        count: end.saturating_sub(first),
        joined,
    }))
}

/// Executes [`Command::RepeatBars`](crate::Command::RepeatBars) (see the module documentation).
///
/// # Errors
/// Those of [`plan`], and [`DocumentError::NotesOfAnotherStaff`]; the emptying's
/// ([`DocumentError::OverwritesTuplet`]); the edits'.
///
/// # Complexity
/// That of emptying the bars, plus O(staves × (bar repeats + bars × voices)).
pub(crate) fn repeat_bars(tx: &mut Transaction<'_>, range: BarRange) -> Result<(), CommandError> {
    let doc = tx.document();
    let (low, high) = range.bars(doc)?;
    let mut plans = Vec::new();
    for staff in range.staves(doc)? {
        plans.extend(plan(doc, staff, low, high)?);
    }
    if plans.is_empty() {
        return Ok(());
    }
    crate::clear_bars::empty(tx, range, crate::clear_bars::Leave::Nothing)?;
    for plan in plans {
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
                id,
                plan.staff,
                first,
                plan.count,
                BarRepeatSpan::One,
            )))
        };
        tx.apply(edit)?;
    }
    Ok(())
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
