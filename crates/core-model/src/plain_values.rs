// SPDX-License-Identifier: GPL-3.0-or-later

//! Turning tuplets into **plain values** (SCALETTA F2.22d2a, ADR-0066 precision V8): the tuplet
//! goes, its notes and rests stay with the value they are **written** with. A triplet of eighths
//! becomes three plain eighths, which take more room than the triplet did, and overwrite what
//! follows as a lengthened note does (precision L2). A duplet in 6/8 takes less room, and the
//! space it frees is written with rests.
//!
//! # Whole tuplets, one after the other
//! - A nested tuplet has no plain values of its own (its notes are written in the time of the
//!   tuplet around it), so the command always acts on the **outermost** tuplet, with everything
//!   nested in it.
//! - Tuplets that follow one another without a gap are written as **one run**: the notes of all
//!   of them, one after the other. Turned one at a time, the first would grow over the second and
//!   be refused for cutting it. [`plain_value_runs`] groups what the user selected into such runs,
//!   and the window sends one [`Command::PlainValues`](crate::Command::PlainValues) for each.
//!
//! # What is kept
//! Every chord and rest keeps its ID, hence its noteheads, ties, performance offsets, markings,
//! slurs and the selection. One that now crosses a barline becomes a tie chain whose first part
//! keeps the IDs ([`write_parts`], the writing of every split event). Grace notes follow the event
//! they ornament.

use orchestra_core_time::{BarIndex, BarKind, Duration, IrregularBar, Position, Rational};

use crate::GraceAttach;
use crate::command::{barline_parts, graces_of};
use crate::document::{Document, DocumentError, Placement};
use crate::edit::{Edit, MeterEdit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::event::{Event, EventBody, PlacedEvent, RestValue};
use crate::id::{BarId, EventId, TupletId, VoiceId};
use crate::mark_command::{find_tuplet, remove_tuplet};
use crate::rewrite::write_parts;
use crate::step_input::{add_bars_until, fill_after, locate};
use crate::tuplet_input::{delete_doomed, depth, overwritten_in, span_of, top_below};

/// An outermost tuplet with where it starts and ends, in this order so that sorting extents puts
/// them in score order.
type Extent = (Position, Position, TupletId);

/// The tuplets holding `events`, as the runs to turn into plain values one command at a time (see
/// the module documentation): for each voice, in the order the events name them, the outermost
/// tuplets in score order, split where one does not start exactly where the one before it ends.
/// Events outside every tuplet, and unknown ones, name none. Empty when no event is in a tuplet.
///
/// # Complexity
/// O(e × events of a cell) for e events, plus sorting the tuplets found.
#[must_use]
pub fn plain_value_runs(doc: &Document, events: &[EventId]) -> Vec<Vec<TupletId>> {
    // Per voice, in first-seen order: its tuplets with their spans.
    let mut voices: Vec<(VoiceId, Vec<Extent>)> = Vec::new();
    for &id in events {
        let Some(found) = doc.event(id) else { continue };
        let (Some(tuplet), Some((_, voice))) = (found.event().tuplet(), doc.voice(found.voice()))
        else {
            continue;
        };
        let Some(top) = top_below(voice, tuplet, None) else {
            continue;
        };
        let known = voices
            .iter()
            .any(|(_, spans)| spans.iter().any(|&(_, _, t)| t == top));
        if known {
            continue;
        }
        let span = doc
            .bar_index(found.bar())
            .and_then(|index| span_of(doc, voice, top, index));
        // The event itself is a member, so there is a span; an arithmetic error names no run.
        let Ok(Some(span)) = span else { continue };
        let entry = (span.start, span.end, top);
        match voices.iter_mut().find(|(v, _)| *v == voice.id()) {
            Some((_, spans)) => spans.push(entry),
            None => voices.push((voice.id(), vec![entry])),
        }
    }
    let mut runs: Vec<Vec<TupletId>> = Vec::new();
    for (_, mut spans) in voices {
        spans.sort_unstable();
        // Where the run being built ends; `None` before the first tuplet of the voice.
        let mut end: Option<Position> = None;
        for (start, stop, tuplet) in spans {
            match runs.last_mut() {
                Some(run) if end == Some(start) => run.push(tuplet),
                _ => runs.push(vec![tuplet]),
            }
            end = Some(stop);
        }
    }
    runs
}

/// A run of tuplets as the document holds it, before anything is written.
struct Run {
    /// The voice they are in.
    voice: VoiceId,
    /// The outermost tuplets, each once.
    tops: Vec<TupletId>,
    /// Their non-grace members, nested ones included, in score order.
    members: Vec<EventId>,
    /// The bar of the first member.
    index: BarIndex,
    /// Where the run starts.
    start: Position,
    /// Where it ends.
    end: Position,
}

/// Reads the run of `tuplets` (each taken up to its outermost tuplet), `None` when they have no
/// members at all (never left by the commands). O(events of the voice × depth): a tuplet's
/// members may lie in any bar of a loaded score.
///
/// # Errors
/// [`DocumentError::UnknownTuplet`] for one that is not in the first one's voice;
/// [`DocumentError::TupletsApart`] when one does not start where the one before it ends; the
/// lookups'.
fn read_run(
    doc: &Document,
    first: TupletId,
    tuplets: &[TupletId],
) -> Result<Option<Run>, DocumentError> {
    let (voice_id, _) = find_tuplet(doc, first)?;
    let (_, voice) = doc
        .voice(voice_id)
        .ok_or(DocumentError::UnknownVoice(voice_id))?;
    let mut tops: Vec<TupletId> = Vec::with_capacity(tuplets.len());
    for &tuplet in tuplets {
        let top = top_below(voice, tuplet, None).ok_or(DocumentError::UnknownTuplet(tuplet))?;
        if !tops.contains(&top) {
            tops.push(top);
        }
    }
    let mut members: Vec<EventId> = Vec::new();
    // Each tuplet met, with the bar of its first member.
    let mut met: Vec<(TupletId, BarIndex)> = Vec::with_capacity(tops.len());
    for i in 0..doc.bars().len() {
        let index = BarIndex::new(u32::try_from(i).map_err(|_| DocumentError::TooManyBars)?);
        for placed in voice.events_at(index) {
            let Some(top) = placed
                .event()
                .tuplet()
                .and_then(|t| top_below(voice, t, None))
            else {
                continue;
            };
            if !tops.contains(&top) {
                continue;
            }
            members.push(placed.event().id());
            if met.iter().all(|(t, _)| *t != top) {
                met.push((top, index));
            }
        }
    }
    let mut run: Option<Run> = None;
    // `met` is in score order, as the members are.
    for (top, index) in met {
        let span = span_of(doc, voice, top, index)?.ok_or_else(DocumentError::inconsistent)?;
        match &mut run {
            None => {
                run = Some(Run {
                    voice: voice_id,
                    tops: Vec::new(),
                    members: Vec::new(),
                    index,
                    start: span.start,
                    end: span.end,
                });
            }
            Some(run) if run.end == span.start => run.end = span.end,
            Some(_) => return Err(DocumentError::TupletsApart),
        }
    }
    if let Some(run) = &mut run {
        run.tops = tops;
        run.members = members;
    }
    Ok(run)
}

/// Executes [`Command::PlainValues`](crate::Command::PlainValues).
///
/// # How
/// 1. The run is read ([`read_run`]) and its new length summed: the written length of every
///    member. A gap inside an incomplete tuplet (only a loaded score, or a deleted member, leaves
///    one) closes: the members follow one another.
/// 2. If it grows: bars are added at the end of the score until it fits, and the events of the
///    voice that start in the room it gains are deleted, exactly as for a lengthened note
///    (precision L2): a tuplet covered whole goes, one cut in part refuses the command. In a free
///    bar the bar grows instead (ADR-0026 V5).
/// 3. The members and their grace notes are taken out, then the tuplets, nested ones first.
/// 4. The members go back one after the other, outside every tuplet, each with its grace notes; one
///    that crosses a barline is split into tied parts.
/// 5. From the new end to the voice's next event the bar is filled with rests by the beats: what a
///    shorter run frees, or what a longer one left of an event it covered.
///
/// # Errors
/// [`read_run`]'s; [`DocumentError::OverwritesTuplet`]; the edits'.
///
/// # Complexity
/// O(events of the voice × depth) to find the members, plus the edits: a removal and an insertion
/// per member, the deletions, the rests.
pub(crate) fn plain_values(
    tx: &mut Transaction<'_>,
    tuplets: &[TupletId],
) -> Result<(), CommandError> {
    let Some(&first) = tuplets.first() else {
        return Ok(());
    };
    // Step 1.
    let Some(run) = read_run(tx.document(), first, tuplets)? else {
        // Tuplets without members have nothing to write: they only go.
        for &tuplet in tuplets {
            remove_tuplet(tx, tuplet)?;
        }
        return Ok(());
    };
    let doc = tx.document();
    let mut end = run.start;
    for &id in &run.members {
        let found = doc.event(id).ok_or(DocumentError::UnknownEvent(id))?;
        end = end.checked_add(written_length(found.event())?)?;
    }
    let free = doc.meter_map().is_free(run.index)?;
    // Step 2.
    if !free {
        add_bars_until(tx, end)?;
    }
    if end > run.end {
        let doomed = overwritten_in(
            tx.document(),
            run.voice,
            None,
            run.end,
            end,
            free.then_some(run.index),
        )?;
        delete_doomed(tx, run.voice, &doomed)?;
    }
    // Step 3. Read after the deletions, which cleared the ties into what went.
    let taken = take_out(tx, &run)?;
    // Step 4.
    let mut at = run.start;
    for (main, graces) in taken {
        let length = written_length(main.event())?;
        write_member(tx, &run, free, at, length, main.event(), &graces)?;
        at = at.checked_add(length)?;
    }
    // Step 5. A free bar has no beats to fill: it keeps its length, as after any deletion there.
    if free {
        return Ok(());
    }
    let last = locate(tx.document(), end)?;
    fill_after(tx, run.voice, last)
}

/// The length a chord or rest is written with, tuplets left out. O(1).
///
/// # Errors
/// [`DocumentError::Inconsistent`] for a whole-bar rest, which is never in a tuplet; the value's.
fn written_length(event: &Event) -> Result<Duration, DocumentError> {
    let value = match event.body() {
        EventBody::Chord(chord) => chord.value(),
        EventBody::Rest(rest) => match rest.value() {
            RestValue::Value(value) => value,
            RestValue::WholeBar => return Err(DocumentError::inconsistent()),
        },
    };
    Ok(value.length()?)
}

/// An event taken out of its tuplet, with the grace notes ornamenting it, in score order.
type Taken = (PlacedEvent, Vec<PlacedEvent>);

/// Step 3 of [`plain_values`]: the members with their grace notes, then the tuplets, taken out of
/// the document. Their slurs, stems and ties stay: they name IDs that come back in step 4, and
/// the rules are checked only after the whole command.
///
/// # Errors
/// The lookups' and the edits'.
///
/// # Complexity
/// O(members × events of a cell) + O(tuplets of the voice).
fn take_out(tx: &mut Transaction<'_>, run: &Run) -> Result<Vec<Taken>, CommandError> {
    let doc = tx.document();
    let (_, voice) = doc
        .voice(run.voice)
        .ok_or(DocumentError::UnknownVoice(run.voice))?;
    let mut taken: Vec<Taken> = Vec::with_capacity(run.members.len());
    for &id in &run.members {
        let found = doc.event(id).ok_or(DocumentError::UnknownEvent(id))?;
        let main = PlacedEvent::new(found.offset(), found.event().clone());
        let ids = graces_of(doc, id)?;
        let graces = if ids.is_empty() {
            Vec::new()
        } else {
            voice
                .events_at(doc.bar_index(found.bar())?)
                .iter()
                .filter(|placed| ids.contains(&placed.event().id()))
                .cloned()
                .collect()
        };
        taken.push((main, graces));
    }
    // The tuplets and those nested in them, deepest first: a tuplet goes only when nothing names
    // it. Sorted by ID too, so the order does not depend on the table's.
    let mut tuplets: Vec<(usize, TupletId)> = voice
        .content
        .tuplets
        .keys()
        .copied()
        .filter(|&t| top_below(voice, t, None).is_some_and(|top| run.tops.contains(&top)))
        .map(|t| (depth(voice, t), t))
        .collect();
    tuplets.sort_unstable_by(|a, b| b.cmp(a));
    for (main, graces) in &taken {
        for placed in graces.iter().chain(std::iter::once(main)) {
            tx.apply(Edit::Remove(ObjectRef::Event(placed.event().id())))?;
        }
    }
    for (_, tuplet) in tuplets {
        tx.apply(Edit::Remove(ObjectRef::Tuplet(tuplet)))?;
    }
    Ok(taken)
}

/// Step 4 of [`plain_values`] for one member: `event` written at `at` for `length`, outside every
/// tuplet, its `Before` graces at its start and its `After` graces at its end. In a free bar the
/// bar grows to hold it; elsewhere an event past its barline is split into tied parts.
///
/// # Errors
/// The lookups' and the edits'.
///
/// # Complexity
/// O(bars crossed × values per part) + the edits.
fn write_member(
    tx: &mut Transaction<'_>,
    run: &Run,
    free: bool,
    at: Position,
    length: Duration,
    event: &Event,
    graces: &[PlacedEvent],
) -> Result<(), CommandError> {
    let doc = tx.document();
    let (index, offset) = if free {
        // Everything stays in the free bar, also past its present end.
        (run.index, offset_from_bar(doc, run.index, at)?)
    } else {
        let place = locate(doc, at)?;
        (place.bar, place.offset)
    };
    let bar = bar_at(doc, index)?;
    let bar_length = doc.meter_map().bar_length(index)?;
    let stop = offset.checked_add(length)?;
    if free && stop > bar_length {
        tx.apply(Edit::Meter(MeterEdit::IrregularBar {
            bar,
            irregular: Some(IrregularBar {
                length: stop,
                kind: BarKind::Free,
            }),
        }))?;
    }
    let mut plain = event.clone();
    plain.set_tuplet(None);
    for grace in graces.iter().filter(|g| attached(g, GraceAttach::Before)) {
        insert(tx, run.voice, bar, offset, grace.event().clone())?;
    }
    insert(tx, run.voice, bar, offset, plain.clone())?;
    // Where the event ends, for its `After` graces: at a barline, the end of the bar before it.
    let (mut end_bar, mut end_offset) = (bar, stop);
    if !free && stop > bar_length {
        let parts = barline_parts(
            tx.document(),
            &Placement::new(run.voice, bar, offset),
            index,
            bar_length,
            stop,
            Rational::ONE,
        )?;
        write_parts(tx, run.voice, &plain, &parts)?;
        if let Some(&(last_bar, last_offset, value)) = parts.last() {
            end_bar = last_bar;
            end_offset = last_offset.checked_add(value.length()?)?;
        }
    }
    for grace in graces.iter().filter(|g| attached(g, GraceAttach::After)) {
        insert(tx, run.voice, end_bar, end_offset, grace.event().clone())?;
    }
    Ok(())
}

/// Whether the grace chord `placed` is attached that way. O(1).
fn attached(placed: &PlacedEvent, attach: GraceAttach) -> bool {
    placed.event().grace().is_some_and(|g| g.attach == attach)
}

/// The ID of bar `index`. O(1).
///
/// # Errors
/// [`DocumentError::PastLastBar`].
fn bar_at(doc: &Document, index: BarIndex) -> Result<BarId, DocumentError> {
    doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)
}

/// The distance of `at` from the start of bar `index`. O(log m).
///
/// # Errors
/// The lookups' and the arithmetic's.
fn offset_from_bar(
    doc: &Document,
    index: BarIndex,
    at: Position,
) -> Result<Duration, DocumentError> {
    crate::tuplet_input::offset_in(doc.bar_start(bar_at(doc, index)?)?, at)
}

/// Puts `event` into `voice` at `offset` of `bar`, after the events already at that place.
///
/// # Errors
/// The edit's.
fn insert(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    bar: BarId,
    offset: Duration,
    event: Event,
) -> Result<(), CommandError> {
    tx.apply(Edit::Insert(Object::Event {
        voice,
        bar,
        placed: PlacedEvent::new(offset, event),
        place: None,
    }))
}
