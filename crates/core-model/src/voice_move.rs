// SPDX-License-Identifier: GPL-3.0-or-later

//! Moving written notes to another voice of their staff (SCALETTA F2.22d1, ADR-0066 M7 and the
//! owner's precisions U1–U4 of 2026-12-26): [`Command::MoveToVoice`](crate::Command::MoveToVoice),
//! what Primary+Alt+1–4 sends out of note input.
//!
//! # Units: what moves together or not at all
//! A selection may name many notes, and some of them may have no room in the target voice. The
//! others should still move (precision U2), so the window sends **one command per unit**, all in
//! one transaction, and skips the refused ones; a refused command leaves the document as it was
//! (ADR-0026 §2). [`voice_move_units`] makes the units:
//! - the selected notes of one chord are one unit;
//! - a note tied to others takes its whole **tie chain** along (U1), so the chords the chain
//!   passes through are in the same unit;
//! - the chords of one **tuplet** are one unit (U4), nested tuplets included.
//!
//! # What follows the notes (U1)
//! When every note of a chord moves, the **event itself** moves, with its ID: the slurs on it, its
//! articulations, its forced stem (all of them name the event or live inside it) and its
//! noteheads' performance offsets follow without a copy; its grace notes move with it. When only
//! some notes of a chord move, they go to a new chord of the same value and the rest of the chord
//! keeps the markings. Noteheads always keep their IDs, so ties and the selection stay valid.
//!
//! # The room in the target voice (U2)
//! Rests are replaced; what is left of the gap around the moved note is written with rests by the
//! beats (ADR-0066 SI3, M4). A chord that starts at the same place **with the same value** takes the
//! notes in. Any other chord in the way refuses the unit ([`DocumentError::VoiceOccupied`]):
//! joining chords of different values would silently change a written duration.
//!
//! # What stays behind (U3)
//! A rest of the chord's value, or for a tuplet the rests of its span by the beats. A voice other
//! than the staff's first that is left with nothing but rests in the bar loses them: a second
//! voice exists in a bar only while it says something there.

use std::collections::BTreeMap;

use orchestra_core_time::{BarIndex, BarPosition, Duration, Position};

use crate::command::{
    NewBody, NewEvent, chord_from, current, delete_events, enter_event, graces_of, replace_event,
};
use crate::document::{Document, DocumentError, Placement, Voice};
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::event::{Chord, Event, EventBody, Note, PlacedEvent, RestValue, Tie, Tuplet};
use crate::id::{BarId, EventId, IdSet, NoteId, TupletId, VoiceId};
use crate::slur::Slur;
use crate::step_input::{fill_after, fill_before, fill_rests, staff_voice_for_entry, voice_rank};
use crate::tuplet_input::{Doomed, Span, delete_doomed, offset_in, span_of, top_below};

/// The tie chains of `notes`: every notehead reached from them over the ties, in both directions,
/// each once, in the order the walk finds them. Unknown notes are left out. O(noteheads reached).
fn with_chains(doc: &Document, notes: &[NoteId]) -> Vec<NoteId> {
    let mut out: Vec<NoteId> = Vec::new();
    let mut seen: IdSet<NoteId> = IdSet::default();
    // Reversed, so that the notes are popped in the order given.
    let mut todo: Vec<NoteId> = notes.iter().rev().copied().collect();
    while let Some(note) = todo.pop() {
        let Some((_, head)) = doc.note(note) else {
            continue;
        };
        if !seen.insert(note) {
            continue;
        }
        out.push(note);
        if let Tie::To(next) = head.tie() {
            todo.push(next);
        }
        todo.extend_from_slice(doc.ties_into(note));
    }
    out
}

/// The top-level tuplet an event is in, if any: the one that moves whole (U4). O(depth).
fn top_tuplet(voice: &Voice, event: &Event) -> Option<TupletId> {
    event.tuplet().and_then(|t| top_below(voice, t, None))
}

/// Splits `notes` into the units that move to voice `rank` (counted from 0) of their staff
/// together or not at all (see the module documentation), in the order of their first note. Each
/// unit is complete (tie chains followed) and is the `notes` of one
/// [`Command::MoveToVoice`](crate::Command::MoveToVoice). Left out: unknown notes, and units that
/// are already in the target voice or hold only grace notes (a grace note moves with the
/// note it ornaments, never alone).
///
/// # Complexity
/// O(n × (depth + voices of the instrument) + n × u) for the n noteheads of the chains and u
/// units met; a selection has few of either, and a long range is linear in its notes times the
/// units a chord may join, looked up through a map.
#[must_use]
pub fn voice_move_units(doc: &Document, notes: &[NoteId], rank: usize) -> Vec<Vec<NoteId>> {
    /// What two notes have in common when they must move together.
    #[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
    enum Link {
        /// The same chord.
        Event(EventId),
        /// The same top-level tuplet.
        Tuplet(TupletId),
    }
    let mut units: Vec<Vec<NoteId>> = Vec::new();
    // Which unit each chord and tuplet met so far is in. Merging two units empties the later one
    // and redirects its links.
    let mut unit_of: BTreeMap<Link, usize> = BTreeMap::new();
    let mut seen: IdSet<NoteId> = IdSet::default();
    for &note in notes {
        if seen.contains(&note) {
            continue;
        }
        let chain = with_chains(doc, &[note]);
        let mut links: Vec<Link> = Vec::new();
        for &member in &chain {
            seen.insert(member);
            let Some((found, _)) = doc.note(member) else {
                continue;
            };
            links.push(Link::Event(found.event().id()));
            if let Some((_, voice)) = doc.voice(found.voice())
                && let Some(top) = top_tuplet(voice, found.event())
            {
                links.push(Link::Tuplet(top));
            }
        }
        // The units this chain joins: the earliest takes them all.
        let mut joined: Vec<usize> = links
            .iter()
            .filter_map(|l| unit_of.get(l).copied())
            .collect();
        joined.sort_unstable();
        joined.dedup();
        let target = joined.first().copied().unwrap_or(units.len());
        if target == units.len() {
            units.push(Vec::new());
        }
        for &other in joined.iter().skip(1) {
            let moved = units.get_mut(other).map(std::mem::take).unwrap_or_default();
            if let Some(unit) = units.get_mut(target) {
                unit.extend(moved);
            }
            for unit in unit_of.values_mut().filter(|unit| **unit == other) {
                *unit = target;
            }
        }
        if let Some(unit) = units.get_mut(target) {
            unit.extend(chain);
        }
        for link in links {
            unit_of.insert(link, target);
        }
    }
    units.retain(|unit| {
        let found = || unit.iter().filter_map(|&n| doc.note(n));
        found().any(|(e, _)| e.event().grace().is_none())
            && found().any(|(e, _)| voice_rank(doc, e.voice()) != Some(rank))
    });
    units
}

/// Executes [`Command::MoveToVoice`](crate::Command::MoveToVoice).
///
/// # How
/// 1. The notes are completed with their tie chains and grouped by chord; the grace chords are
///    left to the chord they ornament, and chords already in the target voice stay where they are.
/// 2. The chords of a tuplet are taken out of the group: every chord of the tuplet must be named
///    whole ([`DocumentError::OverwritesTuplet`] otherwise: a part would cut it), and the tuplet
///    moves as one ([`move_tuplet`]).
/// 3. Every other chord moves by itself, in score order ([`move_chord`]).
///
/// The target voice is found, or created with those before it, for each chord on the home staff of
/// its voice ([`staff_voice_for_entry`], ADR-0066 M2).
///
/// # Errors
/// [`DocumentError::UnknownNote`]; [`DocumentError::NothingToMove`] when no named note is in
/// another voice; [`DocumentError::VoiceOccupied`]; [`DocumentError::OverwritesTuplet`];
/// [`DocumentError::TupletCrossesBarline`] for a tuplet over a barline (only a loaded score has
/// one); the lookups' and the edits'.
///
/// # Complexity
/// O(events of the cells touched) per chord, plus its edits.
pub(crate) fn move_to_voice(
    tx: &mut Transaction<'_>,
    notes: &[NoteId],
    rank: usize,
) -> Result<(), CommandError> {
    let doc = tx.document();
    if let Some(&unknown) = notes.iter().find(|&&n| doc.note(n).is_none()) {
        return Err(DocumentError::UnknownNote(unknown).into());
    }
    // Step 1: the chords, each with its named notes, in score order.
    let mut chords: Vec<(Position, EventId, Vec<NoteId>)> = Vec::new();
    let mut place_of: BTreeMap<EventId, usize> = BTreeMap::new();
    for note in with_chains(doc, notes) {
        let (found, _) = doc.note(note).ok_or(DocumentError::UnknownNote(note))?;
        if found.event().grace().is_some() || voice_rank(doc, found.voice()) == Some(rank) {
            continue;
        }
        let event = found.event().id();
        if let Some((_, _, list)) = place_of.get(&event).and_then(|&i| chords.get_mut(i)) {
            list.push(note);
        } else {
            let at = doc.bar_start(found.bar())?.checked_add(found.offset())?;
            place_of.insert(event, chords.len());
            chords.push((at, event, vec![note]));
        }
    }
    if chords.is_empty() {
        return Err(DocumentError::NothingToMove.into());
    }
    chords.sort_by_key(|&(at, event, _)| (at, event));
    // Step 2: the tuplets among them, each once, with where one of its members is.
    let mut tuplets: Vec<(VoiceId, TupletId, BarIndex)> = Vec::new();
    let mut plain: Vec<(EventId, Vec<NoteId>)> = Vec::new();
    for (_, event, named) in &chords {
        let found = doc
            .event(*event)
            .ok_or(DocumentError::UnknownEvent(*event))?;
        let (_, voice) = doc
            .voice(found.voice())
            .ok_or(DocumentError::UnknownVoice(found.voice()))?;
        match top_tuplet(voice, found.event()) {
            None => plain.push((*event, named.clone())),
            Some(top) => {
                if !tuplets.iter().any(|&(_, t, _)| t == top) {
                    tuplets.push((found.voice(), top, doc.bar_index(found.bar())?));
                }
            }
        }
    }
    // Every named notehead, to ask whether a tuplet is named whole.
    let all_named: IdSet<NoteId> = chords
        .iter()
        .flat_map(|(_, _, named)| named.iter().copied())
        .collect();
    let mut wholes: Vec<(VoiceId, Span, Vec<EventId>)> = Vec::new();
    for (voice_id, top, index) in tuplets {
        let (_, voice) = doc
            .voice(voice_id)
            .ok_or(DocumentError::UnknownVoice(voice_id))?;
        let span = span_of(doc, voice, top, index)?.ok_or_else(DocumentError::inconsistent)?;
        let bar = doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)?;
        let bar_start = doc.bar_start(bar)?;
        let bar_end = bar_start.checked_add(doc.meter_map().bar_length(index)?)?;
        if span.start < bar_start || span.end > bar_end {
            return Err(DocumentError::TupletCrossesBarline.into());
        }
        let members: Vec<&Event> = voice
            .events_at(index)
            .iter()
            .map(PlacedEvent::event)
            .filter(|event| event.grace().is_none() && top_tuplet(voice, event) == Some(top))
            .collect();
        let whole = members
            .iter()
            .filter_map(|event| event.chord())
            .flat_map(Chord::notes)
            .all(|note| all_named.contains(&note.id()));
        if !whole {
            return Err(DocumentError::OverwritesTuplet(top).into());
        }
        let members = members.into_iter().map(Event::id).collect();
        wholes.push((voice_id, span, members));
    }
    // Step 3: the moves.
    for (voice, span, members) in wholes {
        move_tuplet(tx, voice, span, &members, rank)?;
    }
    for (event, named) in plain {
        move_chord(tx, event, &named, rank)?;
    }
    Ok(())
}

/// The target voice of a move from `source`: voice `rank` of the source's home staff, created if
/// the staff lacks it. O(voices), plus O(bars) per voice created.
///
/// # Errors
/// As [`staff_voice_for_entry`].
fn target_voice(
    tx: &mut Transaction<'_>,
    source: VoiceId,
    rank: usize,
) -> Result<VoiceId, CommandError> {
    let (_, voice) = tx
        .document()
        .voice(source)
        .ok_or(DocumentError::UnknownVoice(source))?;
    let staff = voice.home_staff();
    staff_voice_for_entry(tx, staff, rank)
}

/// Moves the notes `named` of the chord `id`, outside every tuplet, to voice `rank` (see the module
/// documentation): into the chord of the same value standing at the same place, or into the room
/// left by rests; then writes what stays behind.
///
/// # Errors
/// [`DocumentError::VoiceOccupied`]; the lookups' and the edits'.
///
/// # Complexity
/// O(events of the two cells + slurs on the chord) + the edits.
fn move_chord(
    tx: &mut Transaction<'_>,
    id: EventId,
    named: &[NoteId],
    rank: usize,
) -> Result<(), CommandError> {
    let (source, bar, placed) = current(tx.document(), id)?;
    let target = target_voice(tx, source, rank)?;
    let doc = tx.document();
    let chord = placed.event().chord().ok_or(DocumentError::NotAChord(id))?;
    let value = chord.value();
    let offset = placed.offset();
    let end = offset.checked_add(value.length()?)?;
    let (moving, staying): (Vec<Note>, Vec<Note>) =
        chord.notes().partition(|note| named.contains(&note.id()));
    let whole = staying.is_empty();
    // The grace notes go with the whole chord only: what stays of a split chord keeps them.
    let graces = if whole {
        graces_of(doc, id)?
    } else {
        Vec::new()
    };
    // The chord of the same value at the same place, which takes the notes in.
    let host = doc
        .events(target, bar)?
        .iter()
        .find(|p| {
            p.offset() == offset
                && p.event().grace().is_none()
                && p.event().tuplet().is_none()
                && p.event().chord().is_some_and(|c| c.value() == value)
        })
        .cloned();

    if let Some(host) = host {
        let host_id = host.event().id();
        let host_chord = host
            .event()
            .chord()
            .ok_or(DocumentError::NotAChord(host_id))?;
        // Two noteheads of one pitch in one chord would be one written note sounding twice.
        if moving
            .iter()
            .any(|note| host_chord.notes().any(|n| n.pitch() == note.pitch()))
        {
            return Err(DocumentError::VoiceOccupied(host_id).into());
        }
        // The notes leave first: a notehead is in one chord at a time.
        if whole {
            join_slurs(tx, id, host_id)?;
            tx.apply(Edit::Remove(ObjectRef::Event(id)))?;
        } else {
            keep_notes(tx, source, bar, &placed, staying)?;
        }
        let mut all: Vec<Note> = host_chord.notes().copied().collect();
        all.extend(moving);
        let mut joined = chord_from(value, None, None, all, Some(host_chord))?;
        if whole {
            // The marks of the chord that goes, where the chord that stays has none.
            joined.set_articulations(
                host_chord
                    .articulations()
                    .iter()
                    .chain(chord.articulations().iter())
                    .collect(),
            );
            joined.set_ornament(host_chord.ornament().or(chord.ornament()));
            joined.set_arpeggio(host_chord.arpeggio().or(chord.arpeggio()));
            joined.set_fermata(host_chord.fermata().or(chord.fermata()));
        }
        let event = Event::new(host_id, host.event().staff(), EventBody::Chord(joined));
        replace_event(tx, target, bar, PlacedEvent::new(offset, event))?;
        move_graces(tx, &graces, target)?;
    } else {
        make_room(tx, target, bar, offset, end)?;
        fill_before(tx, Placement::new(target, bar, offset))?;
        if whole {
            replace_event(tx, target, bar, placed.clone())?;
        } else {
            keep_notes(tx, source, bar, &placed, staying)?;
            let new = EventId::from_counter(tx.new_id()?);
            let split = chord_from(value, None, None, moving, None)?;
            let event = Event::new(new, placed.event().staff(), EventBody::Chord(split));
            tx.apply(Edit::Insert(Object::Event {
                voice: target,
                bar,
                placed: PlacedEvent::new(offset, event),
                place: None,
            }))?;
        }
        move_graces(tx, &graces, target)?;
        let index = tx.document().bar_index(bar)?;
        fill_after(
            tx,
            target,
            BarPosition {
                bar: index,
                offset: end,
            },
        )?;
    }
    if whole {
        // U3: a rest of the chord's value where it stood.
        enter_event(
            tx,
            &NewEvent {
                at: Placement::new(source, bar, offset),
                body: NewBody::Rest(RestValue::Value(value)),
            },
        )?;
        drop_lone_rests(tx, source, bar)?;
    }
    Ok(())
}

/// Moves the top-level tuplet of `span`, whose non-grace members are `members` (all in one bar),
/// from `source` to voice `rank`: the tuplet and those nested in it keep their IDs, and so do the
/// events. The tuplets are keyed by voice, so they are taken out of one table and put into the
/// other: members out, tuplets out (nested first), tuplets in (parents first), members in.
///
/// # Errors
/// As [`move_chord`].
///
/// # Complexity
/// O(events of the two cells × depth + tuplets of the voice) + the edits.
fn move_tuplet(
    tx: &mut Transaction<'_>,
    source: VoiceId,
    span: Span,
    members: &[EventId],
    rank: usize,
) -> Result<(), CommandError> {
    let target = target_voice(tx, source, rank)?;
    let doc = tx.document();
    let first = members.first().ok_or_else(DocumentError::inconsistent)?;
    let bar = doc
        .event(*first)
        .ok_or(DocumentError::UnknownEvent(*first))?
        .bar();
    let bar_start = doc.bar_start(bar)?;
    let from = offset_in(bar_start, span.start)?;
    let to = offset_in(bar_start, span.end)?;
    make_room(tx, target, bar, from, to)?;
    fill_before(tx, Placement::new(target, bar, from))?;
    let doc = tx.document();
    let (_, voice) = doc
        .voice(source)
        .ok_or(DocumentError::UnknownVoice(source))?;
    // The tuplet and those nested in it, parents first: by their depth below the top one.
    let mut tuplets: Vec<(usize, TupletId, Tuplet)> = Vec::new();
    for (&id, &tuplet) in &voice.content.tuplets {
        if let Some(depth) = depth_below(voice, id, span.tuplet) {
            tuplets.push((depth, id, tuplet));
        }
    }
    tuplets.sort_by_key(|&(depth, id, _)| (depth, id));
    // The members and their grace notes, in score order.
    let mut events: Vec<PlacedEvent> = Vec::new();
    let mut graces: Vec<EventId> = Vec::new();
    for &member in members {
        graces.extend(graces_of(doc, member)?);
    }
    for placed in voice.events_at(doc.bar_index(bar)?) {
        let id = placed.event().id();
        if members.contains(&id) || graces.contains(&id) {
            events.push(placed.clone());
        }
    }
    for placed in &events {
        tx.apply(Edit::Remove(ObjectRef::Event(placed.event().id())))?;
    }
    for &(_, id, _) in tuplets.iter().rev() {
        tx.apply(Edit::Remove(ObjectRef::Tuplet(id)))?;
    }
    for &(_, id, tuplet) in &tuplets {
        tx.apply(Edit::Insert(Object::Tuplet {
            voice: target,
            id,
            tuplet,
        }))?;
    }
    for placed in events {
        tx.apply(Edit::Insert(Object::Event {
            voice: target,
            bar,
            placed,
            place: None,
        }))?;
    }
    let index = tx.document().bar_index(bar)?;
    fill_after(
        tx,
        target,
        BarPosition {
            bar: index,
            offset: to,
        },
    )?;
    // U3: the span left behind, by the beats.
    fill_rests(tx, source, bar, from, to)?;
    drop_lone_rests(tx, source, bar)
}

/// How far `tuplet` is nested below `top`: 0 for `top` itself, `None` outside it. O(depth), bounded
/// by the table's links, which never loop.
fn depth_below(voice: &Voice, tuplet: TupletId, top: TupletId) -> Option<usize> {
    let mut current = tuplet;
    for depth in 0..=crate::event::MAX_TUPLET_DEPTH {
        if current == top {
            return Some(depth);
        }
        current = voice.tuplet(current)?.parent()?;
    }
    None
}

/// Leaves only `staying` in the chord `placed` of `voice`: the notes that move away are taken out
/// without touching their ties, which follow them. O(noteheads).
///
/// # Errors
/// The chord's and the edit's.
fn keep_notes(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    bar: BarId,
    placed: &PlacedEvent,
    staying: Vec<Note>,
) -> Result<(), CommandError> {
    let id = placed.event().id();
    let chord = placed.event().chord().ok_or(DocumentError::NotAChord(id))?;
    let kept = chord_from(
        chord.value(),
        chord.tuplet(),
        chord.grace(),
        staying,
        Some(chord),
    )?;
    let event = Event::new(id, placed.event().staff(), EventBody::Chord(kept));
    replace_event(tx, voice, bar, PlacedEvent::new(placed.offset(), event))
}

/// Moves the grace notes `graces` to `target`, at the places they have. Their order at one place
/// is kept, because each goes after those already there: they are moved in score order.
/// O(graces × events of the cell).
///
/// # Errors
/// The lookups' and the edits'.
fn move_graces(
    tx: &mut Transaction<'_>,
    graces: &[EventId],
    target: VoiceId,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let mut ordered: Vec<EventId> = Vec::with_capacity(graces.len());
    if let Some(&first) = graces.first() {
        let found = doc.event(first).ok_or(DocumentError::UnknownEvent(first))?;
        ordered.extend(
            doc.events(found.voice(), found.bar())?
                .iter()
                .map(|p| p.event().id())
                .filter(|id| graces.contains(id)),
        );
    }
    for grace in ordered {
        let (_, bar, placed) = current(tx.document(), grace)?;
        replace_event(tx, target, bar, placed)?;
    }
    Ok(())
}

/// The slurs of the chord `from`, which is about to join the chord `into`, now start or end there;
/// one that would start and end on the same chord goes. O(slurs of the chord).
///
/// # Errors
/// The lookups' and the edits'.
fn join_slurs(tx: &mut Transaction<'_>, from: EventId, into: EventId) -> Result<(), CommandError> {
    let slurs = tx.document().slurs_at(from).to_vec();
    for id in slurs {
        let (instrument, slur) = tx
            .document()
            .slur(id)
            .ok_or_else(DocumentError::inconsistent)?;
        let instrument = instrument.id();
        let end_of = |event: EventId| if event == from { into } else { event };
        let (start, end) = (end_of(slur.start()), end_of(slur.end()));
        let changed = Slur::new(id, start, end, slur.placement());
        tx.apply(if start == end {
            Edit::Remove(ObjectRef::Slur(id))
        } else {
            Edit::Replace(Object::Slur {
                instrument,
                slur: changed,
            })
        })?;
    }
    Ok(())
}

/// Frees `from..to` (offsets in `bar`) in `voice`: the rests that overlap it are deleted, tuplets
/// holding only rests go whole when they lie inside it (U2). What a deleted rest covered outside
/// the span is written again by the callers' [`fill_before`] and [`fill_after`].
///
/// # Errors
/// [`DocumentError::VoiceOccupied`] for a chord that overlaps the span;
/// [`DocumentError::OverwritesTuplet`] for a tuplet it would cut; the lookups' and the edits'.
///
/// # Complexity
/// O(events of the cell × depth) + the deletions.
fn make_room(
    tx: &mut Transaction<'_>,
    voice_id: VoiceId,
    bar: BarId,
    from: Duration,
    to: Duration,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let (_, voice) = doc
        .voice(voice_id)
        .ok_or(DocumentError::UnknownVoice(voice_id))?;
    let index = doc.bar_index(bar)?;
    let bar_length = doc.meter_map().bar_length(index)?;
    let bar_start = doc.bar_start(bar)?;
    let mut doomed = Doomed::default();
    for placed in voice.events_at(index) {
        let event = placed.event();
        if event.grace().is_some() {
            continue;
        }
        let start = placed.offset();
        let end = start.checked_add(voice.metric_duration(event, bar_length)?)?;
        if start >= to || end <= from {
            continue;
        }
        if event.chord().is_some() {
            return Err(DocumentError::VoiceOccupied(event.id()).into());
        }
        let Some(top) = top_tuplet(voice, event) else {
            doomed.events.push(event.id());
            continue;
        };
        if doomed.tuplets.contains(&top) {
            continue;
        }
        let span = span_of(doc, voice, top, index)?.ok_or_else(DocumentError::inconsistent)?;
        if span.start < bar_start.checked_add(from)? || span.end > bar_start.checked_add(to)? {
            return Err(DocumentError::OverwritesTuplet(top).into());
        }
        doomed.tuplets.push(top);
    }
    delete_doomed(tx, voice_id, &doomed)
}

/// Deletes the rests of `voice` in `bar` when it is not the first voice of its staff and nothing
/// but plain rests is left there (U3). A tuplet of rests keeps them all: it was written on purpose
/// and Delete takes it away (ADR-0066 P7). O(events of the cell).
///
/// # Errors
/// The lookups' and the deletions'.
fn drop_lone_rests(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    bar: BarId,
) -> Result<(), CommandError> {
    let doc = tx.document();
    if voice_rank(doc, voice) == Some(0) {
        return Ok(());
    }
    let events = doc.events(voice, bar)?;
    if events
        .iter()
        .any(|p| p.event().chord().is_some() || p.event().tuplet().is_some())
    {
        return Ok(());
    }
    let rests: Vec<EventId> = events.iter().map(|p| p.event().id()).collect();
    delete_events(tx, &rests)
}
