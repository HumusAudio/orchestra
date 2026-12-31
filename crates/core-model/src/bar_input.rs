// SPDX-License-Identifier: GPL-3.0-or-later

//! Putting bars in and taking them away from the window (SCALETTA F2.22b1, ADR-0066 precisions
//! AH1–AH4 of 2026-12-31).
//!
//! # Bars with their rests (AH2)
//! [`Command::InsertBars`](crate::Command::InsertBars) puts in bars with **nothing** in them: it is
//! the low-level edit, used by imports and by whoever fills the bars itself (ADR-0026 §6). A
//! user who inserts bars expects to see them empty as every other empty bar of the score is, with
//! a whole-bar rest on each staff. [`Command::AddBars`](crate::Command::AddBars) is that composed
//! command: the bars, then the rests ([`rest_bars`], which step input shares when it writes past
//! the end of the score). One command, so one undo step wherever it is used.
//!
//! # Which bars a selection names
//! [`Selection::bar_span`]: *before* means before the first bar that holds something selected,
//! *after* means after the last one.
//!
//! # Deleting (AH3)
//! [`Command::DeleteBars`](crate::Command::DeleteBars) already does all of it, on every staff;
//! [`delete_bars_commands`] only says which bars a selection asks to delete.

use orchestra_core_time::{BarIndex, Duration};

use crate::command::{Command, insert_bars};
use crate::document::{Document, DocumentError};
use crate::edit::{Edit, MeterEdit, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::id::VoiceId;
use crate::selection::{Selected, Selection};
use crate::step_input::{fill_rests, first_voice};

/// Executes [`Command::AddBars`](crate::Command::AddBars): `count` bars before the bar at `at`
/// (`at` = the number of bars appends them), each with a whole-bar rest in the first voice of
/// every staff.
///
/// # Errors
/// [`DocumentError::InsertInBarRepeat`] between the source and the end of a bar repeat (AH4);
/// [`DocumentError::TooManyBars`]; the edits'.
///
/// # Complexity
/// One `InsertBars` + O(`count` × staves) edits.
pub(crate) fn add_bars(
    tx: &mut Transaction<'_>,
    at: BarIndex,
    count: u32,
) -> Result<(), CommandError> {
    insert_bars(tx, at, count).map_err(|error| match error {
        // The same refusal, named for what the user asked: the reason shown is another than for a
        // sign put beside another one.
        CommandError::Document(DocumentError::InsideBarRepeat(id)) => {
            DocumentError::InsertInBarRepeat(id).into()
        }
        other => other,
    })?;
    // The old first bar kept a copy of its meter, which the new first bar says already (ADR-0026 §6,
    // as made precise in F2.22b3): the time signature would be printed twice.
    let next = tx.document().bars().id_at(BarIndex::new(count));
    if at == BarIndex::FIRST
        && count > 0
        && let Some(bar) = next
    {
        tx.apply(Edit::Meter(MeterEdit::MeterChange { bar, change: None }))?;
    }
    rest_bars(tx, at, count)
}

/// Writes a whole-bar rest into each of the `count` bars from `at` on, which are empty, for the
/// first voice of every staff (ADR-0064 KS3), in score order.
///
/// # Errors
/// [`DocumentError::PastLastBar`] for bars the score lacks; the edits'.
///
/// # Complexity
/// O(staves × voices) once, then O(`count` × staves) edits.
pub(crate) fn rest_bars(
    tx: &mut Transaction<'_>,
    at: BarIndex,
    count: u32,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let voices: Vec<VoiceId> = doc
        .instruments()
        .flat_map(crate::document::Instrument::staves)
        .filter_map(|staff| first_voice(doc, staff.id()))
        .collect();
    for i in at.get()..at.get().saturating_add(count) {
        let index = BarIndex::new(i);
        let doc = tx.document();
        let bar = doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)?;
        let length = doc.meter_map().bar_length(index)?;
        for &voice in &voices {
            fill_rests(tx, voice, bar, Duration::ZERO, length)?;
        }
    }
    Ok(())
}

impl Selection {
    /// The first and the last bar that hold something selected: the bars of a range, or those of
    /// the selected notes, chords, rests, key changes and time signatures. `None` when the selection names none of
    /// them (nothing selected, or only marks that lie over several bars).
    ///
    /// # Complexity
    /// O(selected objects), plus O(key changes) for each selected drawn object.
    #[must_use]
    pub fn bar_span(&self, doc: &Document) -> Option<(BarIndex, BarIndex)> {
        if let Some(range) = self.range() {
            return range.bars(doc).ok();
        }
        self.object_bars(doc).fold(None, |span, bar| {
            Some(
                span.map_or((bar, bar), |(low, high): (BarIndex, BarIndex)| {
                    (low.min(bar), high.max(bar))
                }),
            )
        })
    }

    /// The bar of each selected note, chord, rest, key change and time signature, in the order they were selected;
    /// nothing for the other objects, which may lie over several bars, nor for a range.
    fn object_bars<'a>(&'a self, doc: &'a Document) -> impl Iterator<Item = BarIndex> + 'a {
        self.objects().iter().filter_map(|object| {
            let bar = match *object {
                Selected::Event(id) => doc.event(id)?.bar(),
                Selected::Note(id) => doc.note(id)?.0.bar(),
                // A drawn time signature is named by its bar (F2.22b2, AH9).
                Selected::Meter(bar) => bar,
                Selected::Object(raw) => match doc.object(raw)? {
                    ObjectRef::KeyChange(id) => doc
                        .key_changes()
                        .as_slice()
                        .iter()
                        .find(|mark| mark.id() == id)?
                        .bar(),
                    _ => return None,
                },
            };
            doc.bars().index_of(bar)
        })
    }
}

/// The commands that delete every bar holding something of `selection` (AH3), on every staff: the
/// bars of a range, or those of the selected notes, chords, rests and key changes, and **not** the
/// bars between them when they are apart. One [`Command::DeleteBars`] for each run of bars next to
/// one another, the last run first, so that each one still finds its bars at the index it names.
/// Empty when the selection names no bar.
///
/// # Complexity
/// O(s log s) for s selected objects, O(1) for a range.
#[must_use]
pub fn delete_bars_commands(doc: &Document, selection: &Selection) -> Vec<Command> {
    let mut runs: Vec<(u32, u32)> = Vec::new();
    if selection.range().is_some() {
        runs.extend(
            selection
                .bar_span(doc)
                .map(|(first, last)| (first.get(), last.get())),
        );
    } else {
        let mut bars: Vec<u32> = selection.object_bars(doc).map(BarIndex::get).collect();
        bars.sort_unstable();
        for bar in bars {
            match runs.last_mut() {
                // The same bar again, or the one after it.
                Some((_, last)) if bar <= last.saturating_add(1) => *last = bar,
                _ => runs.push((bar, bar)),
            }
        }
    }
    runs.into_iter()
        .rev()
        .map(|(first, last)| Command::DeleteBars {
            at: BarIndex::new(first),
            count: last.saturating_sub(first).saturating_add(1),
        })
        .collect()
}
