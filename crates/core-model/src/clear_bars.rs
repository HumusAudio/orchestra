// SPDX-License-Identifier: GPL-3.0-or-later

//! Emptying a range of bars (SCALETTA F2.22d1, ADR-0066 precisions U5 and U6 of 2026-12-26; the
//! "empty the bars" part of ADR-0026 X4): [`Command::ClearBars`](crate::Command::ClearBars), what
//! Delete sends on a selected range. The bars stay; the music in them goes.
//!
//! # What goes and what stays (U6)
//! - **Goes:** every note and rest of the voices that live on the range's staves (with the grace
//!   notes, slurs, ties and tuplets that need them, ADR-0026 V6), the dynamics drawn on those
//!   staves in those bars, and the hairpins drawn there that start and end inside the range.
//! - **Stays:** a hairpin that reaches outside (it says something about the music outside too),
//!   and what describes the bars rather than their notes: ottava lines, clefs, keys, meters, tempo
//!   marks, repeats, breaks.
//!
//! # What is written instead (U5)
//! The first voice of each staff gets a whole-bar rest; the others are left empty, as a staff has
//! them before anything is written in them. A cell that already held only its whole-bar rest is
//! not touched, so emptying empty bars records no undo step; a cell with nothing at all stays so.
//!
//! # Bar repeats (F2.22d3, R8)
//! A one-bar repeat sign (%) is what its bar shows, so it goes like the notes, and so do the
//! signs after it in its run, which would otherwise repeat the rest left here (module
//! `crate::repeat_input`). All those bars get whole-bar rests, also outside the range.
//!
//! # A voice belongs to its home staff
//! A chord of the left hand drawn on the right hand's staff (cross-staff notation) is music of the
//! left hand's voice: it goes when the left hand's staff is in the range. Counting it by the
//! staff it is drawn on would leave holes in a voice whose staff was not selected.

use orchestra_core_time::{BarIndex, Duration, Position};

use crate::document::{Document, DocumentError, Voice};
use crate::edit::{Edit, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::event::{EventBody, RestValue};
use crate::id::{BarId, StaffId, VoiceId};
use crate::marks::ScorePoint;
use crate::selection::BarRange;
use crate::step_input::{fill_rests, voice_rank};
use crate::tuplet_input::{Doomed, delete_doomed, span_of, top_below};

/// Executes [`Command::ClearBars`](crate::Command::ClearBars) (see the module documentation).
///
/// # Errors
/// [`DocumentError::UnknownStaff`], [`DocumentError::UnknownBar`] for a range that names what the
/// document lacks; [`DocumentError::OverwritesTuplet`] for a tuplet that reaches outside the range
/// (only a loaded score has a tuplet over a barline); the edits'.
///
/// # Complexity
/// O(events of the range's cells × tuplet depth + dynamics and hairpins of its instruments) + the
/// edits.
pub(crate) fn clear_bars(tx: &mut Transaction<'_>, range: BarRange) -> Result<(), CommandError> {
    let cuts = crate::repeat_input::cuts(tx.document(), range)?;
    empty(tx, range, Leave::Rests)?;
    for cut in cuts {
        cut_with_rests(tx, &cut)?;
    }
    Ok(())
}

/// Shortens (or removes) the bar repeat of `cut` and writes whole-bar rests, in the staff's first
/// voice, in every bar that loses its sign (R8). Shared with the paste of a range (ADR-0070 CP7).
/// O(bars that lose their sign).
///
/// # Errors
/// The lookups' and the edits'.
pub(crate) fn cut_with_rests(
    tx: &mut Transaction<'_>,
    cut: &crate::repeat_input::RepeatCut,
) -> Result<(), CommandError> {
    let edit = cut.edit(tx.document());
    tx.apply(edit)?;
    let Some(voice) = first_voice(tx.document(), cut.repeat.staff()) else {
        return Ok(());
    };
    for i in cut.from..cut.end {
        let index = BarIndex::new(i);
        let bars = tx.document().bars();
        let bar = bars.id_at(index).ok_or(DocumentError::PastLastBar)?;
        let length = tx.document().meter_map().bar_length(index)?;
        fill_rests(tx, voice, bar, Duration::ZERO, length)?;
    }
    Ok(())
}

/// The first voice living on `staff`, which holds the rests of an empty bar (U5). `None` for a
/// staff no voice lives on. O(voices of the instrument).
pub(crate) fn first_voice(doc: &Document, staff: StaffId) -> Option<VoiceId> {
    let (instrument, _) = doc.staff(staff)?;
    let mut voices = instrument.voices().iter();
    voices.find(|v| v.home_staff() == staff).map(Voice::id)
}

/// What [`empty`] leaves in the bars it empties.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Leave {
    /// A whole-bar rest in the first voice of each staff (U5).
    Rests,
    /// Nothing at all, not even the whole-bar rests that were there: the bars go under a bar
    /// repeat, which allows no event (ADR-0025 §6).
    Nothing,
}

/// Takes away the music of `range` and its marks (U6), leaving `leave` in its bars. Bar repeats
/// are the caller's. Errors and cost of [`clear_bars`].
pub(crate) fn empty(
    tx: &mut Transaction<'_>,
    range: BarRange,
    leave: Leave,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let staves = range.staves(doc)?;
    let (low, high) = range.bars(doc)?;
    let start = position(doc, low, Duration::ZERO)?;
    let end = position(doc, high, doc.meter_map().bar_length(high)?)?;
    // The marks: read first, removed one by one.
    let mut marks: Vec<ObjectRef> = Vec::new();
    for instrument in doc.instruments() {
        if !instrument.staves().iter().any(|s| staves.contains(&s.id())) {
            continue;
        }
        let inside = |point: ScorePoint| -> Result<bool, DocumentError> {
            let index = doc.bar_index(point.bar)?;
            Ok(low <= index && index <= high)
        };
        for dynamic in instrument.dynamics() {
            if staves.contains(&dynamic.placement().staff) && inside(dynamic.at())? {
                marks.push(ObjectRef::Dynamic(dynamic.id()));
            }
        }
        for hairpin in instrument.hairpins() {
            // The end is exclusive: a hairpin up to the barline that closes the range ends inside
            // it, whichever of the two bars its end names.
            let ends = absolute(doc, hairpin.end())?;
            if staves.contains(&hairpin.placement().staff)
                && absolute(doc, hairpin.start())? >= start
                && ends <= end
            {
                marks.push(ObjectRef::Hairpin(hairpin.id()));
            }
        }
    }
    // The voices living on the staves, and what each holds in the range.
    let mut work: Vec<(VoiceId, Doomed, Vec<BarId>)> = Vec::new();
    for voice in doc
        .instruments()
        .flat_map(crate::document::Instrument::voices)
        .filter(|voice| staves.contains(&voice.home_staff()))
    {
        let first = leave == Leave::Rests && voice_rank(doc, voice.id()) == Some(0);
        let (doomed, bars) = contents(doc, voice, low, high, (start, end), first)?;
        if !bars.is_empty() {
            work.push((voice.id(), doomed, if first { bars } else { Vec::new() }));
        }
    }
    for mark in marks {
        tx.apply(Edit::Remove(mark))?;
    }
    for (voice, doomed, bars) in work {
        delete_doomed(tx, voice, &doomed)?;
        for bar in bars {
            let index = tx.document().bar_index(bar)?;
            let length = tx.document().meter_map().bar_length(index)?;
            fill_rests(tx, voice, bar, Duration::ZERO, length)?;
        }
    }
    Ok(())
}

/// What `voice` holds in the bars `low..=high`, and the bars where it holds anything to delete. A
/// lone whole-bar rest counts as nothing in the staff's `first` voice, which would get it back.
/// `limits` are the range's start and end. O(events of the cells × depth).
///
/// # Errors
/// [`DocumentError::OverwritesTuplet`] for a tuplet reaching outside `limits`; the lookups'.
fn contents(
    doc: &Document,
    voice: &Voice,
    low: BarIndex,
    high: BarIndex,
    limits: (Position, Position),
    first: bool,
) -> Result<(Doomed, Vec<BarId>), DocumentError> {
    let mut doomed = Doomed::default();
    let mut bars: Vec<BarId> = Vec::new();
    for i in low.get()..=high.get() {
        let index = BarIndex::new(i);
        let events = voice.events_at(index);
        let already_empty = match events {
            [] => true,
            [only] => {
                first
                    && matches!(only.event().body(),
                        EventBody::Rest(rest) if rest.value() == RestValue::WholeBar)
            }
            _ => false,
        };
        if already_empty {
            continue;
        }
        bars.push(doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)?);
        for placed in events {
            let event = placed.event();
            let Some(tuplet) = event.tuplet() else {
                // Grace notes too: naming one that its main note takes along is harmless.
                doomed.events.push(event.id());
                continue;
            };
            let top = top_below(voice, tuplet, None).ok_or_else(DocumentError::inconsistent)?;
            if doomed.tuplets.contains(&top) {
                continue;
            }
            let span = span_of(doc, voice, top, index)?.ok_or_else(DocumentError::inconsistent)?;
            if span.start < limits.0 || span.end > limits.1 {
                return Err(DocumentError::OverwritesTuplet(top));
            }
            doomed.tuplets.push(top);
        }
    }
    Ok((doomed, bars))
}

/// The absolute position of `offset` in bar `index`. O(log m).
///
/// # Errors
/// The meter map's and the arithmetic's.
fn position(doc: &Document, index: BarIndex, offset: Duration) -> Result<Position, DocumentError> {
    Ok(doc.meter_map().bar_start(index)?.checked_add(offset)?)
}

/// The absolute position of a point of the score. O(log m).
///
/// # Errors
/// As [`position`]; an unknown bar.
fn absolute(doc: &Document, point: ScorePoint) -> Result<Position, DocumentError> {
    position(doc, doc.bar_index(point.bar)?, point.offset)
}

impl BarRange {
    /// The staves from the anchor's to the focus's, in score order. O(staves of the document).
    ///
    /// # Errors
    /// [`DocumentError::UnknownStaff`].
    pub(crate) fn staves(&self, doc: &Document) -> Result<Vec<StaffId>, DocumentError> {
        let order = crate::navigate::staves(doc);
        let place = |staff: StaffId| {
            order
                .iter()
                .position(|s| *s == staff)
                .ok_or(DocumentError::UnknownStaff(staff))
        };
        let (a, b) = (place(self.anchor.staff)?, place(self.focus.staff)?);
        Ok(order.get(a.min(b)..=a.max(b)).unwrap_or(&[]).to_vec())
    }

    /// The bars the range spans, lowest first, as indices. O(1) average.
    ///
    /// # Errors
    /// [`DocumentError::UnknownBar`].
    pub(crate) fn bars(&self, doc: &Document) -> Result<(BarIndex, BarIndex), DocumentError> {
        let a = doc.bar_index(self.anchor.bar)?;
        let b = doc.bar_index(self.focus.bar)?;
        Ok(if a <= b { (a, b) } else { (b, a) })
    }
}
