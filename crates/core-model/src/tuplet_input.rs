// SPDX-License-Identifier: GPL-3.0-or-later

//! Tuplets in step input (SCALETTA F2.22c2c1, ADR-0066 M11–M12 and the owner's precisions P1–P10
//! of 2026-12-24): where a tuplet stands, what writing over it means, and the two composed
//! commands that make and unmake one from the keyboard,
//! [`Command::OverwriteTuplet`](crate::Command::OverwriteTuplet) and
//! [`Command::ClearTuplet`](crate::Command::ClearTuplet).
//!
//! # A tuplet's span is derived, never stored
//! The document keeps a tuplet as a ratio, a unit and a parent in its voice's table
//! (ADR-0024 §3); its **members** name it. Where it stands is therefore a question about its
//! members: it starts where its earliest member starts and lasts `normal × unit`, scaled by the
//! tuplets it is nested in ([`span_of`]). Storing a start would be a second copy of what the
//! members already say (ADR-0003), and it would go stale with every edit of a member.
//!
//! # Which tuplet an entry goes into (precision P3)
//! The caret is a voice, a bar and an offset, nothing more (ADR-0066 SI1). The tuplet it stands
//! in is found from the music: the **deepest** tuplet whose span holds the caret's position
//! ([`containing`]). At a tuplet's first member that is the tuplet itself, so typing at the start
//! of a tuplet writes into it, as in MuseScore: a long note that should replace the whole tuplet
//! is written after deleting it ([`Command::ClearTuplet`](crate::Command::ClearTuplet)) or from
//! before it.
//!
//! # Covered or cut (precision P6)
//! What an entry writes over is found by [`overwritten_in`]: inside the tuplet the entry is
//! written in (the *container*, `None` outside every tuplet), the container's own members go,
//! and a tuplet nested in the container goes **whole** when the entry covers all of it; one
//! covered in part is refused ([`DocumentError::OverwritesTuplet`]), because what would be left
//! of it could not be read.
//!
//! # Rests inside a tuplet (precision P6)
//! Outside tuplets, rests are grouped by the beats of the bar (ADR-0066 SI3). Inside one the
//! beats mean nothing (a triplet eighth is not on any beat), so the rests are written in the
//! tuplet's own values, aligned to its **unit**: first plain values up to the next multiple of
//! the unit, then rests of the unit ([`tuplet_rests`]).
//!
//! # Cost
//! Everything here works on the cell (voice, bar) of the caret and, for a tuplet that started in
//! an earlier bar (a loaded score: step input never makes one), the bars it started in:
//! O(events of those cells × depth) plus the edits.

use orchestra_core_time::{BarIndex, BarPosition, Duration, Position, Rational};

use crate::command::{EventChange, NewBody, NewEvent, change_event, delete_events, enter_event};
use crate::document::{Document, DocumentError, Placement, Voice};
use crate::edit::{Edit, Object};
use crate::editor::{CommandError, Transaction};
use crate::event::{BaseValue, Event, EventBody, MAX_TUPLET_DEPTH, NoteValue, PlacedEvent, Rest};
use crate::event::{RestValue, Tuplet};
use crate::id::{BarId, EventId, TupletId, VoiceId};

// ------------------------------------------------------------------------------------------------
// Where a tuplet stands
// ------------------------------------------------------------------------------------------------

/// Where a tuplet stands in the score, derived from its members (see the module documentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    /// The tuplet.
    pub(crate) tuplet: TupletId,
    /// Where its earliest member starts, from the start of the score.
    pub(crate) start: Position,
    /// Where it ends: `start` plus `normal × unit`, scaled by the tuplets it is nested in.
    pub(crate) end: Position,
    /// The factor of its direct members: a written length times this is the metric length
    /// (2/3 for a triplet; nested tuplets multiply their factors).
    pub(crate) ratio: Rational,
    /// The value its two numbers count: the rests written inside it are aligned to it.
    pub(crate) unit: NoteValue,
}

/// The product of the ratios of `tuplet` and of every tuplet it is nested in: the factor of its
/// direct members (1 for `None`, outside every tuplet). O(depth) ≤ [`MAX_TUPLET_DEPTH`] lookups.
///
/// # Errors
/// [`DocumentError::UnknownTuplet`] for a tuplet the voice lacks; the arithmetic's.
pub(crate) fn chain_ratio(
    voice: &Voice,
    tuplet: Option<TupletId>,
) -> Result<Rational, DocumentError> {
    let mut ratio = Rational::ONE;
    let mut next = tuplet;
    // The guard bounds the walk by the maximum depth, whatever the table holds.
    for _ in 0..MAX_TUPLET_DEPTH {
        let Some(id) = next else {
            return Ok(ratio);
        };
        let found = voice.tuplet(id).ok_or(DocumentError::UnknownTuplet(id))?;
        ratio = ratio.checked_mul(found.ratio()?)?;
        next = found.parent();
    }
    match next {
        None => Ok(ratio),
        // Deeper than the bound: the document never builds such a chain.
        Some(_) => Err(DocumentError::inconsistent()),
    }
}

/// Whether `tuplet` is `ancestor` or nested in it, following the parent links. O(depth).
fn within(voice: &Voice, tuplet: TupletId, ancestor: TupletId) -> bool {
    let mut next = Some(tuplet);
    for _ in 0..MAX_TUPLET_DEPTH {
        let Some(current) = next else {
            return false;
        };
        if current == ancestor {
            return true;
        }
        next = voice.tuplet(current).and_then(|t| t.parent());
    }
    false
}

/// How deep `tuplet` sits: 1 at the top level, 2 nested in one, … O(depth).
pub(crate) fn depth(voice: &Voice, tuplet: TupletId) -> usize {
    let mut depth = 0_usize;
    let mut next = Some(tuplet);
    while let Some(current) = next {
        depth = depth.saturating_add(1);
        if depth > MAX_TUPLET_DEPTH {
            break;
        }
        next = voice.tuplet(current).and_then(|t| t.parent());
    }
    depth
}

/// The tuplet on the chain from `tuplet` up whose parent is `container` (the top-level tuplet of
/// the chain for `None`): the one an entry written in `container` covers or cuts. `None` when the
/// chain does not pass through `container`. O(depth).
pub(crate) fn top_below(
    voice: &Voice,
    tuplet: TupletId,
    container: Option<TupletId>,
) -> Option<TupletId> {
    let mut current = tuplet;
    for _ in 0..MAX_TUPLET_DEPTH {
        let parent = voice.tuplet(current)?.parent();
        if parent == container {
            return Some(current);
        }
        current = parent?;
    }
    None
}

/// The span of `tuplet` of `voice`, one of whose members is in bar `index` (see the module
/// documentation); `None` when bar `index` holds none of its members. The earliest member is
/// searched from bar `index` backwards for as long as each bar holds members: a tuplet's members
/// follow one another.
///
/// # Errors
/// [`DocumentError::UnknownTuplet`]; the lookups' and the arithmetic's.
///
/// # Complexity
/// O(events of the bars holding its members × depth).
pub(crate) fn span_of(
    doc: &Document,
    voice: &Voice,
    tuplet: TupletId,
    index: BarIndex,
) -> Result<Option<Span>, DocumentError> {
    let found = *voice
        .tuplet(tuplet)
        .ok_or(DocumentError::UnknownTuplet(tuplet))?;
    let mut first: Option<Position> = None;
    let mut bar = index.get();
    loop {
        let id = doc
            .bars()
            .id_at(BarIndex::new(bar))
            .ok_or(DocumentError::PastLastBar)?;
        let bar_start = doc.bar_start(id)?;
        let mut any = false;
        for placed in voice.events_at(BarIndex::new(bar)) {
            if placed
                .event()
                .tuplet()
                .is_some_and(|t| within(voice, t, tuplet))
            {
                let at = bar_start.checked_add(placed.offset())?;
                first = Some(first.map_or(at, |f| f.min(at)));
                any = true;
            }
        }
        // A bar without members ends the search: the members before it, if any, are all found.
        if !any || bar == 0 {
            break;
        }
        bar = bar.saturating_sub(1);
    }
    let Some(start) = first else {
        return Ok(None);
    };
    let outer = chain_ratio(voice, found.parent())?;
    let end = start.checked_add(found.total()?.checked_mul(outer)?)?;
    Ok(Some(Span {
        tuplet,
        start,
        end,
        ratio: outer.checked_mul(found.ratio()?)?,
        unit: found.unit(),
    }))
}

/// The deepest tuplet of `voice` whose span holds `position` (`start ≤ position < end`), among
/// those with a member in bar `index` (the bar of `position`): the tuplet an entry at `position`
/// is written in (precision P3). `None` outside every tuplet. At a tuplet's end the position is
/// after it.
///
/// # Errors
/// The lookups' and the arithmetic's.
///
/// # Complexity
/// O(t × (events of the cell × depth)) for the t tuplets with members in the cell (a handful).
pub(crate) fn containing(
    doc: &Document,
    voice: &Voice,
    index: BarIndex,
    position: Position,
) -> Result<Option<Span>, DocumentError> {
    // Every tuplet with a member in the cell, and the tuplets those are nested in.
    let mut candidates: Vec<TupletId> = Vec::new();
    for placed in voice.events_at(index) {
        let mut next = placed.event().tuplet();
        for _ in 0..MAX_TUPLET_DEPTH {
            let Some(t) = next else { break };
            if !candidates.contains(&t) {
                candidates.push(t);
            }
            next = voice.tuplet(t).and_then(|tu| tu.parent());
        }
    }
    let mut best: Option<(usize, Span)> = None;
    for t in candidates {
        let Some(span) = span_of(doc, voice, t, index)? else {
            continue;
        };
        if span.start <= position && position < span.end {
            let d = depth(voice, t);
            if best.is_none_or(|(b, _)| d > b) {
                best = Some((d, span));
            }
        }
    }
    Ok(best.map(|(_, span)| span))
}

// ------------------------------------------------------------------------------------------------
// What an entry writes over
// ------------------------------------------------------------------------------------------------

/// What an entry deletes: events of the container, and tuplets nested in it that it covers
/// whole.
#[derive(Debug, Default)]
pub(crate) struct Doomed {
    /// The events, in score order.
    pub(crate) events: Vec<EventId>,
    /// The tuplets covered whole, in score order of their first member.
    pub(crate) tuplets: Vec<TupletId>,
}

/// The non-grace events of `voice` that start in `start..end` (absolute positions) and the
/// tuplets an entry written there covers (see the module documentation), bar after bar from the
/// bar holding `start`; in a free bar (`free` = its index) only that bar, which the entry
/// lengthens. `container` is the tuplet the entry is written in (`None` outside every tuplet).
///
/// # Errors
/// [`DocumentError::OverwritesTuplet`] for a tuplet covered in part;
/// [`DocumentError::DoesNotFitTuplet`] for an event outside the container inside the span (the
/// span reaches past the container); the lookups'.
///
/// # Complexity
/// O(events of the bars the span covers × depth), plus a span per tuplet met.
pub(crate) fn overwritten_in(
    doc: &Document,
    voice_id: VoiceId,
    container: Option<TupletId>,
    start: Position,
    end: Position,
    free: Option<BarIndex>,
) -> Result<Doomed, DocumentError> {
    let (_, voice) = doc
        .voice(voice_id)
        .ok_or(DocumentError::UnknownVoice(voice_id))?;
    let mut index = match free {
        Some(index) => index,
        None => crate::step_input::locate(doc, start)?.bar,
    };
    let mut doomed = Doomed::default();
    while let Some(bar) = doc.bars().id_at(index) {
        let bar_start = doc.bar_start(bar)?;
        if bar_start >= end && free.is_none() {
            break;
        }
        for placed in voice.events_at(index) {
            if placed.event().grace().is_some() {
                continue;
            }
            let at = bar_start.checked_add(placed.offset())?;
            if at < start || at >= end {
                continue;
            }
            match placed.event().tuplet() {
                // A member of the container itself (or, outside tuplets, a plain event).
                t if t == container => doomed.events.push(placed.event().id()),
                Some(t) => {
                    let Some(top) = top_below(voice, t, container) else {
                        // Not inside the container: the entry would leave it.
                        return Err(match container {
                            Some(c) => DocumentError::DoesNotFitTuplet(c),
                            None => DocumentError::inconsistent(),
                        });
                    };
                    if doomed.tuplets.contains(&top) {
                        continue;
                    }
                    let span =
                        span_of(doc, voice, top, index)?.ok_or_else(DocumentError::inconsistent)?;
                    if span.start < start || span.end > end {
                        return Err(DocumentError::OverwritesTuplet(top));
                    }
                    doomed.tuplets.push(top);
                }
                // A plain event inside the container's span: never in a document whose tuplets
                // are complete, refused all the same.
                None => {
                    return Err(match container {
                        Some(c) => DocumentError::DoesNotFitTuplet(c),
                        None => DocumentError::inconsistent(),
                    });
                }
            }
        }
        if free.is_some() {
            break;
        }
        index = BarIndex::new(
            index
                .get()
                .checked_add(1)
                .ok_or(DocumentError::PastLastBar)?,
        );
    }
    Ok(doomed)
}

/// Deletes what [`overwritten_in`] found: the events as
/// [`Command::DeleteEvent`](crate::Command::DeleteEvent) deletes them (ADR-0026 V6), then each
/// tuplet covered whole with everything in it
/// ([`Command::RemoveTuplet`](crate::Command::RemoveTuplet)), unless the deletion of its last
/// members already took it. O(the deletions).
///
/// # Errors
/// The deletions'.
pub(crate) fn delete_doomed(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    doomed: &Doomed,
) -> Result<(), CommandError> {
    delete_events(tx, &doomed.events)?;
    for &tuplet in &doomed.tuplets {
        let still = tx
            .document()
            .voice(voice)
            .is_some_and(|(_, v)| v.tuplet(tuplet).is_some());
        if still {
            crate::mark_command::remove_tuplet(tx, tuplet)?;
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// Rests inside a tuplet (precision P6)
// ------------------------------------------------------------------------------------------------

/// The rests that write the gap from `from` to `to` (offsets in the bar starting at
/// `bar_start`) inside the tuplet of `span`, as (offset, written value), in order: plain values
/// aligned to the unit up to its next multiple, counted from the tuplet's start, then rests of the
/// unit, then plain values for what is left (precision P6).
///
/// # Errors
/// [`DocumentError::NotWritable`] for a gap no written value fills (never for gaps that step
/// input leaves); the arithmetic's.
///
/// # Complexity
/// O(rests) × O(14) values tried.
pub(crate) fn tuplet_rests(
    span: &Span,
    bar_start: Position,
    from: Duration,
    to: Duration,
) -> Result<Vec<(Duration, NoteValue)>, DocumentError> {
    let mut out = Vec::new();
    let unit = span.unit.length()?;
    let mut at = from;
    while at < to {
        // Where we are, in the tuplet's written time, from its start; and how much is left.
        let metric = bar_start
            .checked_add(at)?
            .checked_duration_since(span.start)?;
        let written = metric.checked_div(span.ratio)?;
        let room = to.checked_sub(at)?.checked_div(span.ratio)?;
        // The start of the current unit, and how far into it we are.
        let units = written.checked_ratio(unit)?.floor();
        let unit_start = unit.checked_mul(Rational::from_integer(units)?)?;
        let into = written.checked_sub(unit_start)?;
        let value = if into.is_zero() && unit <= room {
            span.unit
        } else {
            // Up to the end of this unit (or of the gap), aligned plain values.
            let limit = unit.checked_sub(into)?.min(room);
            aligned_plain(into, limit)?
        };
        out.push((at, value));
        at = at.checked_add(value.length()?.checked_mul(span.ratio)?)?;
    }
    Ok(out)
}

/// The longest plain value that fits in `room` and starts on a multiple of itself counted from
/// `relative` = 0 (the unit's start), as the beats' rests are aligned (Gould). O(14).
///
/// # Errors
/// [`DocumentError::NotWritable`] when none does; the arithmetic's.
fn aligned_plain(relative: Duration, room: Duration) -> Result<NoteValue, DocumentError> {
    for base in BaseValue::ALL {
        let value = NoteValue::plain(base);
        let length = value.length()?;
        if length <= room && relative.checked_ratio(length)?.is_integer() {
            return Ok(value);
        }
    }
    Err(DocumentError::NotWritable)
}

/// Writes the rests of [`tuplet_rests`] into the tuplet of `span`, in bar `bar` of `voice`, on
/// the voice's home staff. Nothing for an empty gap. O(rests) edits.
///
/// # Errors
/// As [`tuplet_rests`]; the edits'.
pub(crate) fn fill_tuplet(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    bar: BarId,
    span: &Span,
    from: Duration,
    to: Duration,
) -> Result<(), CommandError> {
    if from >= to {
        return Ok(());
    }
    let doc = tx.document();
    let (_, found) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
    let staff = found.home_staff();
    let rests = tuplet_rests(span, doc.bar_start(bar)?, from, to)?;
    for (offset, value) in rests {
        let id = EventId::from_counter(tx.new_id()?);
        let rest = Rest::new(RestValue::Value(value), Some(span.tuplet));
        tx.apply(Edit::Insert(Object::Event {
            voice,
            bar,
            placed: PlacedEvent::new(offset, Event::new(id, staff, EventBody::Rest(rest))),
            place: None,
        }))?;
    }
    Ok(())
}

/// The offset, in bar `index` of `voice`, where the voice's next non-grace event at or after
/// `from` starts, or the bar's length without one. O(events of the cell).
fn next_start(voice: &Voice, index: BarIndex, from: Duration, bar_length: Duration) -> Duration {
    voice
        .events_at(index)
        .iter()
        .filter(|placed| placed.event().grace().is_none() && placed.offset() >= from)
        .map(PlacedEvent::offset)
        .min()
        .unwrap_or(bar_length)
        .min(bar_length)
}

/// The offset of `position` in a bar that starts at `bar_start`. O(1).
///
/// # Errors
/// The arithmetic's (a position before the bar).
pub(crate) fn offset_in(
    bar_start: Position,
    position: Position,
) -> Result<Duration, DocumentError> {
    Ok(position.checked_duration_since(bar_start)?)
}

// ------------------------------------------------------------------------------------------------
// Writing inside a tuplet (precision P6)
// ------------------------------------------------------------------------------------------------

/// [`Command::Overwrite`](crate::Command::Overwrite) at a caret inside the tuplet of `span`
/// (precision P6): the event is written in the tuplet's time, must end by the tuplet's end
/// ([`DocumentError::DoesNotFitTuplet`]), overwrites the tuplet's members and the nested tuplets
/// it covers whole (a nested tuplet cut in part refuses), and the rest of the gap up to the
/// voice's next event or the tuplet's end is written with [`tuplet_rests`].
///
/// The event is entered **before** what it overwrites is deleted: deleting every member of the
/// tuplet first would take the emptied tuplet away with them (ADR-0026 V6) and leave the entry
/// nowhere to go. The local check at the end of the command sees only the final state.
///
/// # Errors
/// [`DocumentError::DoesNotFitTuplet`], [`DocumentError::OverwritesTuplet`]; the lookups', the
/// edits'.
///
/// # Complexity
/// O(events of the cell × depth) + the edits.
pub(crate) fn overwrite_in_tuplet(
    tx: &mut Transaction<'_>,
    new: &NewEvent,
    value: NoteValue,
    span: &Span,
) -> Result<(), CommandError> {
    let at = new.at;
    let doc = tx.document();
    let index = doc
        .bars()
        .index_of(at.bar)
        .ok_or(DocumentError::UnknownBar(at.bar))?;
    let bar_start = doc.bar_start(at.bar)?;
    let start = bar_start.checked_add(at.offset)?;
    let end = start.checked_add(value.length()?.checked_mul(span.ratio)?)?;
    if end > span.end {
        return Err(DocumentError::DoesNotFitTuplet(span.tuplet).into());
    }
    let doomed = overwritten_in(doc, at.voice, Some(span.tuplet), start, end, None)?;
    enter_event(
        tx,
        &NewEvent {
            at: Placement {
                tuplet: Some(span.tuplet),
                ..at
            },
            body: new.body.clone(),
        },
    )?;
    delete_doomed(tx, at.voice, &doomed)?;
    fill_after_in(tx, at.voice, at.bar, index, span, end)
}

/// Writes rests inside the tuplet of `span` from `end` (an absolute position in bar `bar`, of
/// index `index`) up to the voice's next event, the tuplet's end or the bar's end, whichever comes
/// first ([`fill_tuplet`]). O(events of the cell) + the rests.
///
/// # Errors
/// [`fill_tuplet`]'s; the lookups'.
fn fill_after_in(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    bar: BarId,
    index: BarIndex,
    span: &Span,
    end: Position,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let (_, found) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
    let bar_start = doc.bar_start(bar)?;
    let bar_length = doc.meter_map().bar_length(index)?;
    let from = offset_in(bar_start, end)?;
    if from >= bar_length {
        return Ok(());
    }
    let tuplet_end = offset_in(bar_start, span.end)?.min(bar_length);
    let to = next_start(found, index, from, bar_length).min(tuplet_end);
    fill_tuplet(tx, voice, bar, span, from, to)
}

/// [`Command::ChangeDuration`](crate::Command::ChangeDuration) for a member of the tuplet of
/// `span` (precision P8): the new value is measured in the tuplet's time and must end by the
/// tuplet's end ([`DocumentError::DoesNotFitTuplet`]). Shorter, the value changes and the space
/// it freed is written with rests inside the tuplet; longer, what it now covers is overwritten
/// as [`overwrite_in_tuplet`] does, then the rest of the gap up to the next event is written with
/// rests. The event keeps its ID, noteheads and markings.
///
/// # Errors
/// [`DocumentError::DoesNotFitTuplet`], [`DocumentError::OverwritesTuplet`]; the lookups', the
/// edits'.
///
/// # Complexity
/// O(events of the cell × depth) + the edits.
pub(crate) fn change_duration_in_tuplet(
    tx: &mut Transaction<'_>,
    id: EventId,
    value: NoteValue,
    span: &Span,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let found = doc.event(id).ok_or(DocumentError::UnknownEvent(id))?;
    let (voice, bar, offset) = (found.voice(), found.bar(), found.offset());
    let old = match found.event().body() {
        EventBody::Chord(chord) => chord.value(),
        EventBody::Rest(rest) => match rest.value() {
            RestValue::Value(v) => v,
            // A whole-bar rest is never in a tuplet.
            RestValue::WholeBar => return Err(DocumentError::WholeBarRestInTuplet.into()),
        },
    };
    let index = doc
        .bars()
        .index_of(bar)
        .ok_or(DocumentError::UnknownBar(bar))?;
    let bar_start = doc.bar_start(bar)?;
    let start = bar_start.checked_add(offset)?;
    let old_end = start.checked_add(old.length()?.checked_mul(span.ratio)?)?;
    let new_end = start.checked_add(value.length()?.checked_mul(span.ratio)?)?;
    if new_end > span.end {
        return Err(DocumentError::DoesNotFitTuplet(span.tuplet).into());
    }
    if new_end <= old_end {
        change_event(tx, id, EventChange::Value(value))?;
        let from = offset_in(bar_start, new_end)?;
        let to = offset_in(bar_start, old_end)?;
        return fill_tuplet(tx, voice, bar, span, from, to);
    }
    // Longer: everything else starting inside the new span goes (the event itself stays).
    let mut doomed = overwritten_in(doc, voice, Some(span.tuplet), start, new_end, None)?;
    doomed.events.retain(|&e| e != id);
    change_event(tx, id, EventChange::Value(value))?;
    delete_doomed(tx, voice, &doomed)?;
    fill_after_in(tx, voice, bar, index, span, new_end)
}

// ------------------------------------------------------------------------------------------------
// Making a tuplet (ADR-0066 M11, precisions P2, P4, P5)
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::OverwriteTuplet`](crate::Command::OverwriteTuplet): a tuplet of rests of
/// its unit written at `at`, over what was there.
///
/// # How
/// 1. Refused when `at` stands inside an event of the voice ([`DocumentError::InsideEvent`]).
/// 2. The tuplet `at` stands in, if any, becomes the new tuplet's parent (precision P4: nested);
///    the new one lasts `normal × unit` scaled by its parent's chain, and must end by the
///    parent's end ([`DocumentError::DoesNotFitTuplet`]); the edit refuses a nesting deeper than
///    [`MAX_TUPLET_DEPTH`] ([`DocumentError::TupletTooDeep`]).
/// 3. Outside tuplets: bars are added at the end of the score until it fits, and a caret at the
///    end of the score moves into the first new bar, as for an entry (ADR-0066 SI2 step 3); a
///    tuplet that would cross the barline of a metered bar is refused
///    ([`DocumentError::TupletCrossesBarline`], ADR-0066 M11).
/// 4. What it covers is overwritten ([`overwritten_in`]: whole tuplets go, a tuplet cut in part
///    refuses).
/// 5. Outside tuplets the gap before `at` in its bar is written with rests (precision M4).
/// 6. The tuplet is added, then `actual` rests of its unit inside it.
/// 7. The rest of the gap after it, up to the voice's next event (or the parent's end, inside
///    one), is written with rests: by the beats outside tuplets, aligned to the parent's unit
///    inside one.
///
/// Inside a parent the new tuplet and its rests are written **before** what they cover is deleted,
/// for the reason [`overwrite_in_tuplet`] gives. One step of undo.
///
/// # Keeping the event at `at` (precision T1)
/// With `keep`, the event starting at `at` is spared in step 4 and, in step 6, moved into the new
/// tuplet in place of its first rest ([`check_keep`] first makes sure it is a plain event of the
/// voice starting there with the tuplet's unit). It keeps its ID, so everything the document
/// attaches to that ID (its stem choice, ADR-0067; its noteheads' ties and offsets; the grace
/// notes ornamenting it) and the window's selection survive. Recreating the chord instead would
/// have lost those, and copying each of them by hand would be a second list of "what an event
/// carries" to keep in step with the model.
///
/// # Errors
/// As listed; [`DocumentError::NotTupletStart`] for a `keep` that does not qualify;
/// [`DocumentError::UnknownVoice`], [`DocumentError::UnknownBar`],
/// [`DocumentError::NegativeOffset`]; the edits'.
///
/// # Complexity
/// O(events of the cells of the span × depth) + the edits (deletions, `actual` rests, the rests
/// after it), plus `InsertBars` for each bar added.
pub(crate) fn overwrite_tuplet(
    tx: &mut Transaction<'_>,
    at: Placement,
    tuplet: Tuplet,
    keep: Option<EventId>,
) -> Result<(), CommandError> {
    let mut at = Placement {
        staff: None,
        tuplet: None,
        ..at
    };
    if at.offset.is_negative() {
        return Err(DocumentError::NegativeOffset.into());
    }
    let doc = tx.document();
    let (_, voice) = doc
        .voice(at.voice)
        .ok_or(DocumentError::UnknownVoice(at.voice))?;
    let mut index = doc
        .bars()
        .index_of(at.bar)
        .ok_or(DocumentError::UnknownBar(at.bar))?;
    // Step 1.
    crate::step_input::check_not_inside(doc, voice, index, at.offset)?;
    if let Some(kept) = keep {
        check_keep(voice, index, at.offset, kept, tuplet.unit())?;
    }
    // Step 2: the parent, and the length.
    let position = doc.bar_start(at.bar)?.checked_add(at.offset)?;
    let parent = containing(doc, voice, index, position)?;
    let outer = match &parent {
        Some(span) => span.ratio,
        None => Rational::ONE,
    };
    let length = tuplet.total()?.checked_mul(outer)?;
    let free = doc.meter_map().is_free(index)?;
    if let Some(span) = &parent {
        if position.checked_add(length)? > span.end {
            return Err(DocumentError::DoesNotFitTuplet(span.tuplet).into());
        }
        // A parent that crosses the barline (only a loaded score has one): the new tuplet still
        // stays in its bar.
        if at.offset.checked_add(length)? > doc.meter_map().bar_length(index)? {
            return Err(DocumentError::TupletCrossesBarline.into());
        }
    } else if !free {
        // Step 3.
        let before = at;
        (at, index) = room_at_the_top(tx, at, index, position, length)?;
        // The caret moves into a new bar only from the very end of the score, where no event
        // starts: a kept event that "starts" there would be one of an overfull bar, and it would
        // be left behind.
        if let Some(kept) = keep
            && at != before
        {
            return Err(DocumentError::NotTupletStart(kept).into());
        }
    }
    let doc = tx.document();
    let start = doc.bar_start(at.bar)?.checked_add(at.offset)?;
    let end = start.checked_add(length)?;
    // Step 4.
    let mut doomed = overwritten_in(
        doc,
        at.voice,
        parent.map(|s| s.tuplet),
        start,
        end,
        free.then_some(index),
    )?;
    // The kept event starts at `at`, so `overwritten_in` listed it with the container's members:
    // it is spared (precision T1).
    if let Some(kept) = keep {
        doomed.events.retain(|&e| e != kept);
    }
    if parent.is_none() {
        delete_doomed(tx, at.voice, &doomed)?;
        // Step 5.
        crate::step_input::fill_before(tx, at)?;
    }
    // Step 6.
    write_tuplet(tx, at, tuplet, parent.map(|s| s.tuplet), outer, keep)?;
    // Step 7.
    match &parent {
        Some(span) => {
            delete_doomed(tx, at.voice, &doomed)?;
            fill_after_in(tx, at.voice, at.bar, index, span, end)
        }
        None if free => Ok(()),
        None => {
            let last = BarPosition {
                bar: index,
                offset: at.offset.checked_add(length)?,
            };
            crate::step_input::fill_after(tx, at.voice, last)
        }
    }
}

/// Whether `kept` may become the first member of a tuplet of `unit` starting at `offset` in bar
/// `index` of `voice` (precision T1): it must be a non-grace event of that cell starting exactly
/// there, whose written value is `unit` (a whole-bar rest has no written value to compare, so it
/// never qualifies: precision T3, as MuseScore). O(events of the cell).
///
/// # Errors
/// [`DocumentError::NotTupletStart`] when it does not qualify.
fn check_keep(
    voice: &Voice,
    index: BarIndex,
    offset: Duration,
    kept: EventId,
    unit: NoteValue,
) -> Result<(), DocumentError> {
    let fits = voice.events_at(index).iter().any(|placed| {
        let event = placed.event();
        event.id() == kept
            && placed.offset() == offset
            && event.grace().is_none()
            && match event.body() {
                EventBody::Chord(chord) => chord.value() == unit,
                EventBody::Rest(rest) => rest.value() == RestValue::Value(unit),
            }
    });
    if fits {
        Ok(())
    } else {
        Err(DocumentError::NotTupletStart(kept))
    }
}

/// Step 3 of [`overwrite_tuplet`], outside every tuplet in a metered bar: bars are added at the
/// end of the score until a tuplet of `length` from `position` fits, a caret at the end of the
/// score moves into the first new bar, and a tuplet that would cross the barline is refused.
/// Returns the caret and its bar's index, moved or not.
///
/// # Errors
/// [`DocumentError::TupletCrossesBarline`], [`DocumentError::StartsPastBarline`]; `InsertBars`'
/// and the lookups'.
///
/// # Complexity
/// O(bars added × (`InsertBars` + staves)).
fn room_at_the_top(
    tx: &mut Transaction<'_>,
    at: Placement,
    index: BarIndex,
    position: Position,
    length: Duration,
) -> Result<(Placement, BarIndex), CommandError> {
    let (mut at, mut index) = (at, index);
    crate::step_input::add_bars_until(tx, position.checked_add(length)?)?;
    let bar_length = tx.document().meter_map().bar_length(index)?;
    if at.offset >= bar_length {
        if at.offset > bar_length {
            return Err(DocumentError::StartsPastBarline.into());
        }
        index = BarIndex::new(
            index
                .get()
                .checked_add(1)
                .ok_or(DocumentError::PastLastBar)?,
        );
        at.bar = tx
            .document()
            .bars()
            .id_at(index)
            .ok_or(DocumentError::PastLastBar)?;
        at.offset = Duration::ZERO;
    }
    let bar_length = tx.document().meter_map().bar_length(index)?;
    if at.offset.checked_add(length)? > bar_length {
        return Err(DocumentError::TupletCrossesBarline.into());
    }
    Ok((at, index))
}

/// Step 6 of [`overwrite_tuplet`]: the tuplet added to `at`'s voice, nested in `parent` (whose
/// chain's factor is `outer`, 1 at the top level), then `actual` rests of its unit inside it,
/// one after the other from `at`. Entered one by one with
/// [`Command::EnterEvent`](crate::Command::EnterEvent)'s code, so that a free bar grows to hold
/// them. With `kept` (precision T1, already checked by [`check_keep`]) that event takes the first
/// rest's place: it only changes tuplet, keeping its offset and everything else, by an
/// [`Edit::Replace`]. O(actual) edits.
///
/// # Errors
/// The edits' ([`DocumentError::TupletTooDeep`] past [`MAX_TUPLET_DEPTH`]); the arithmetic's.
fn write_tuplet(
    tx: &mut Transaction<'_>,
    at: Placement,
    tuplet: Tuplet,
    parent: Option<TupletId>,
    outer: Rational,
    kept: Option<EventId>,
) -> Result<(), CommandError> {
    let mut new = tuplet;
    new.set_parent(parent);
    let id = TupletId::from_counter(tx.new_id()?);
    tx.apply(Edit::Insert(Object::Tuplet {
        voice: at.voice,
        id,
        tuplet: new,
    }))?;
    let step = tuplet
        .unit()
        .length()?
        .checked_mul(outer.checked_mul(tuplet.ratio()?)?)?;
    let mut offset = at.offset;
    let mut count = tuplet.actual();
    if let Some(event) = kept {
        // The kept event becomes the first member: the same placed event, with the new tuplet.
        // A free bar needs no growing for it: the rests after it end later and grow the bar.
        let doc = tx.document();
        let found = doc.event(event).ok_or(DocumentError::UnknownEvent(event))?;
        let mut moved = found.event().clone();
        moved.set_tuplet(Some(id));
        crate::command::replace_event(tx, at.voice, at.bar, PlacedEvent::new(offset, moved))?;
        offset = offset.checked_add(step)?;
        count = count.saturating_sub(1);
    }
    for _ in 0..count {
        enter_event(
            tx,
            &NewEvent {
                at: Placement {
                    offset,
                    tuplet: Some(id),
                    ..at
                },
                body: NewBody::Rest(RestValue::Value(tuplet.unit())),
            },
        )?;
        offset = offset.checked_add(step)?;
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// Unmaking a tuplet of rests (precision P7)
// ------------------------------------------------------------------------------------------------

/// Whether `id` is a tuplet whose members, its nested tuplets' included, are all rests
/// (F2.22c2c2, ADR-0066 precision T6): what Delete on one of its rests asks before it sends
/// [`Command::ClearTuplet`](crate::Command::ClearTuplet). The window asks the document **before**
/// the Delete's own edits, so that a Delete turning a tuplet's last chords into rests leaves the
/// tuplet for the next Delete (precision P7). `false` for an unknown tuplet. An empty tuplet
/// (never left by the commands) counts as one of rests.
///
/// # Complexity
/// O(voices) to find the tuplet's voice, then O(events of that voice × depth): a tuplet's members
/// may lie in any bar of a loaded score, so every bar is looked at, as `clear_tuplet` does.
#[must_use]
pub fn holds_only_rests(doc: &Document, id: TupletId) -> bool {
    let Some(voice) = doc
        .instruments()
        .flat_map(crate::document::Instrument::voices)
        .find(|voice| voice.tuplet(id).is_some())
    else {
        return false;
    };
    (0..doc.bars().len()).all(|i| {
        let Ok(i) = u32::try_from(i) else {
            return false;
        };
        voice.events_at(BarIndex::new(i)).iter().all(|placed| {
            placed.event().chord().is_none()
                || !placed
                    .event()
                    .tuplet()
                    .is_some_and(|t| within(voice, t, id))
        })
    })
}

/// Executes [`Command::ClearTuplet`](crate::Command::ClearTuplet): a tuplet holding only rests
/// (its nested tuplets included) becomes plain rests over the same span, so that the second
/// Delete on a tuplet whose notes became rests takes the tuplet away (precision P7).
///
/// # How
/// 1. Every member must be a rest ([`DocumentError::TupletHasNotes`]), and the span must lie in
///    one bar ([`DocumentError::TupletCrossesBarline`]: only a loaded score has such a tuplet).
/// 2. The new rests are written first: inside the parent tuplet, aligned to its unit
///    ([`tuplet_rests`]); at the top level by the beats ([`crate::step_input::rest_values`]), or a
///    whole-bar rest when the tuplet filled the bar alone. Written first, they keep the parent from
///    being emptied (ADR-0026 V6) when the tuplet is removed.
/// 3. The tuplet goes with its members and nested tuplets
///    ([`Command::RemoveTuplet`](crate::Command::RemoveTuplet)). One step of undo.
///
/// # Errors
/// As listed; [`DocumentError::UnknownTuplet`]; the edits'.
///
/// # Complexity
/// O(events of the voice) to find the tuplet's voice and members + the edits.
pub(crate) fn clear_tuplet(tx: &mut Transaction<'_>, id: TupletId) -> Result<(), CommandError> {
    let doc = tx.document();
    // The voice, and the bars of the members.
    let mut place: Option<(VoiceId, BarIndex)> = None;
    let mut known = false;
    'voices: for voice in doc
        .instruments()
        .flat_map(crate::document::Instrument::voices)
    {
        if voice.tuplet(id).is_none() {
            continue;
        }
        known = true;
        for i in 0..doc.bars().len() {
            let index = BarIndex::new(u32::try_from(i).map_err(|_| DocumentError::TooManyBars)?);
            for placed in voice.events_at(index) {
                let member = placed
                    .event()
                    .tuplet()
                    .is_some_and(|t| within(voice, t, id));
                if member {
                    if placed.event().chord().is_some() {
                        return Err(DocumentError::TupletHasNotes(id).into());
                    }
                    if place.is_none() {
                        place = Some((voice.id(), index));
                    }
                }
            }
        }
        break 'voices;
    }
    let Some((voice_id, index)) = place else {
        // An empty tuplet has nothing to write in its place: it only goes.
        return if known {
            crate::mark_command::remove_tuplet(tx, id)
        } else {
            Err(DocumentError::UnknownTuplet(id).into())
        };
    };
    let (_, voice) = doc
        .voice(voice_id)
        .ok_or(DocumentError::UnknownVoice(voice_id))?;
    let span = span_of(doc, voice, id, index)?.ok_or_else(DocumentError::inconsistent)?;
    let bar = doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)?;
    let bar_start = doc.bar_start(bar)?;
    let bar_length = doc.meter_map().bar_length(index)?;
    let from = offset_in(bar_start, span.start)?;
    let to = offset_in(bar_start, span.end)?;
    if to > bar_length {
        return Err(DocumentError::TupletCrossesBarline.into());
    }
    let parent = voice.tuplet(id).and_then(|t| t.parent());
    let staff = voice.home_staff();
    // Step 2: the rests, as (offset, rest).
    let rests: Vec<(Duration, Rest)> = if let Some(p) = parent {
        let outer = span_of(doc, voice, p, index)?.ok_or_else(DocumentError::inconsistent)?;
        tuplet_rests(&outer, bar_start, from, to)?
            .into_iter()
            .map(|(o, v)| (o, Rest::new(RestValue::Value(v), Some(p))))
            .collect()
    } else {
        // The rests of an empty bar when the tuplet was the bar's only music in this voice.
        let alone = from.is_zero()
            && to == bar_length
            && !doc.meter_map().is_free(index)?
            && voice.events_at(index).iter().all(|placed| {
                placed.event().grace().is_some()
                    || placed
                        .event()
                        .tuplet()
                        .is_some_and(|t| within(voice, t, id))
            });
        if alone {
            crate::step_input::empty_bar_rests(doc, index)?
                .into_iter()
                .map(|(o, v)| (o, Rest::new(v, None)))
                .collect()
        } else {
            crate::step_input::rest_values(doc, index, from, to)?
                .into_iter()
                .map(|(o, v)| (o, Rest::new(RestValue::Value(v), None)))
                .collect()
        }
    };
    for (offset, rest) in rests {
        let event = EventId::from_counter(tx.new_id()?);
        tx.apply(Edit::Insert(Object::Event {
            voice: voice_id,
            bar,
            placed: PlacedEvent::new(offset, Event::new(event, staff, EventBody::Rest(rest))),
            place: None,
        }))?;
    }
    // Step 3.
    crate::mark_command::remove_tuplet(tx, id)
}
