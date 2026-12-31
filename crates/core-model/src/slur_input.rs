// SPDX-License-Identifier: GPL-3.0-or-later

//! Slurs from the window (SCALETTA F2.22f2, ADR-0066 precisions AB7–AB8): which notes S joins, and
//! the commands that put the slurs there.
//!
//! # Which notes (AB7)
//! - **Selected notes and chords:** one slur for each instrument, from the first to the last of
//!   them in score order: a slur never leaves its instrument (ADR-0024 §7).
//! - **A single one:** to the next note of its voice, over the rests and the grace notes between them.
//! - **A range of bars:** one slur for each voice, from its first to its last note there; a voice
//!   with fewer than two notes in the range has nothing to join and gets none.
//!
//! Rests are never an end: a slur joins notes. A slur with the same two ends is not doubled.
//!
//! The side is left to the engraver ([`SlurPlacement::Auto`]); X changes it afterwards (AB9).

use orchestra_core_time::BarIndex;

use crate::command::Command;
use crate::document::{Document, DocumentError, EventRef};
use crate::edit::ObjectRef;
use crate::id::{EventId, InstrumentId, SlurId, VoiceId};
use crate::mark_command::MarkSpec;
use crate::selection::{Selected, Selection};
use crate::slur::{Slur, SlurPlacement};

impl Selection {
    /// The selected slurs, in the selection's order: those X puts on the other side (precision
    /// AB9). O(selected objects × log slurs).
    #[must_use]
    pub fn slurs(&self, doc: &Document) -> Vec<SlurId> {
        self.objects()
            .iter()
            .filter_map(|object| match *object {
                Selected::Object(raw) => match doc.object(raw)? {
                    ObjectRef::Slur(id) => Some(id),
                    _ => None,
                },
                Selected::Note(_) | Selected::Event(_) | Selected::Meter(_) => None,
            })
            .collect()
    }
}

/// The commands that slur the notes of `selection` (precision AB7, see the module documentation),
/// for one transaction. Empty when every slur is there already.
///
/// # Errors
/// [`DocumentError::NoNoteToSlur`] when there are no two notes to join (a last note of a voice, a
/// range with at most one note in each voice, no note at all); the lookups' errors of a broken
/// document.
///
/// # Complexity
/// O(selected objects × instruments), or O(events of the range); for a single note, O(events up to
/// the next one in its voice).
pub fn slur_commands(doc: &Document, selection: &Selection) -> Result<Vec<Command>, DocumentError> {
    let pairs = if selection.range().is_some() {
        range_pairs(doc, selection)
    } else {
        object_pairs(doc, selection)?
    };
    if pairs.is_empty() {
        return Err(DocumentError::NoNoteToSlur);
    }
    Ok(pairs
        .into_iter()
        .filter_map(|(start, end)| new_slur(doc, start, end))
        .collect())
}

/// The command that slurs `start` to `end`, for S in note input, which picks the two ends one after
/// the other (precision AB8); `None` when that slur is there already.
///
/// # Errors
/// [`DocumentError::NoNoteToSlur`] when `end` is not a later note of the same instrument as
/// `start`, or one of them is gone or is a rest.
///
/// # Complexity
/// O(slurs touching `start`), plus the comparison of the two places.
pub fn slur_between(
    doc: &Document,
    start: EventId,
    end: EventId,
) -> Result<Option<Command>, DocumentError> {
    let (Some((_, from)), Some((_, to))) = (chord(doc, start), chord(doc, end)) else {
        return Err(DocumentError::NoNoteToSlur);
    };
    if from != to || !doc.comes_before(start, end)? {
        return Err(DocumentError::NoNoteToSlur);
    }
    Ok(new_slur(doc, start, end))
}

/// The command that puts a slur on the side `above`, or below (precision AB9). `None` for an
/// unknown slur. O(log slurs).
#[must_use]
pub fn slur_side_command(doc: &Document, slur: SlurId, above: bool) -> Option<Command> {
    let (_, found) = doc.slur(slur)?;
    Some(Command::ChangeMark {
        mark: ObjectRef::Slur(slur),
        to: MarkSpec::Slur {
            start: found.start(),
            end: found.end(),
            placement: if above {
                SlurPlacement::Above
            } else {
                SlurPlacement::Below
            },
        },
    })
}

/// The chord `event` with its instrument; `None` for a rest or an unknown event. O(1) average.
fn chord(doc: &Document, event: EventId) -> Option<(EventRef<'_>, InstrumentId)> {
    let found = doc.event(event)?;
    found.event().chord()?;
    let (instrument, _) = doc.voice(found.voice())?;
    Some((found, instrument.id()))
}

/// The slur from `start` to `end`, unless there is one with these ends. O(slurs touching `start`).
fn new_slur(doc: &Document, start: EventId, end: EventId) -> Option<Command> {
    let same = |slur: &Slur| slur.start() == start && slur.end() == end;
    let there = doc
        .slurs_at(start)
        .iter()
        .any(|&id| doc.slur(id).is_some_and(|(_, slur)| same(slur)));
    (!there).then_some(Command::AddMark(MarkSpec::Slur {
        start,
        end,
        placement: SlurPlacement::Auto,
    }))
}

/// The ends of the slurs of a range: the first and the last chord of each voice, where they are
/// two. [`Selection::range_events`] lists voice after voice, in score order. O(events of the range).
fn range_pairs(doc: &Document, selection: &Selection) -> Vec<(EventId, EventId)> {
    let mut voices: Vec<(VoiceId, EventId, EventId)> = Vec::new();
    for event in selection.range_events(doc) {
        let Some((found, _)) = chord(doc, event) else {
            continue;
        };
        match voices.iter_mut().find(|(v, _, _)| *v == found.voice()) {
            Some((_, _, last)) => *last = event,
            None => voices.push((found.voice(), event, event)),
        }
    }
    voices
        .into_iter()
        .filter(|(_, first, last)| first != last)
        .map(|(_, first, last)| (first, last))
        .collect()
}

/// The ends of the slurs of selected objects: for each instrument its first and last selected
/// chord, or the only one and the next of its voice. O(selected objects × instruments).
fn object_pairs(
    doc: &Document,
    selection: &Selection,
) -> Result<Vec<(EventId, EventId)>, DocumentError> {
    let mut spans: Vec<(InstrumentId, EventId, EventId)> = Vec::new();
    for object in selection.objects() {
        let event = match *object {
            Selected::Event(id) => Some(id),
            Selected::Note(id) => doc.note(id).map(|(event, _)| event.event().id()),
            Selected::Object(_) | Selected::Meter(_) => None,
        };
        let Some((event, (_, instrument))) = event.and_then(|e| Some((e, chord(doc, e)?))) else {
            continue;
        };
        match spans.iter_mut().find(|(i, _, _)| *i == instrument) {
            Some((_, first, last)) => {
                if doc.comes_before(event, *first)? {
                    *first = event;
                }
                if doc.comes_before(*last, event)? {
                    *last = event;
                }
            }
            None => spans.push((instrument, event, event)),
        }
    }
    let mut pairs = Vec::with_capacity(spans.len());
    for (_, first, last) in spans {
        // One chord, or chords of several voices at one moment, which no slur can join.
        if doc.comes_before(first, last)? {
            pairs.push((first, last));
        } else if let Some(next) = next_chord(doc, first) {
            pairs.push((first, next));
        }
    }
    Ok(pairs)
}

/// The first chord after `event` in its voice, whatever rests and grace notes stand between (after a
/// grace note, its main note). O(events up to it).
fn next_chord(doc: &Document, event: EventId) -> Option<EventId> {
    let found = doc.event(event)?;
    let (_, voice) = doc.voice(found.voice())?;
    let first = doc.bars().index_of(found.bar())?;
    let mut passed = false;
    for bar in first.get()..u32::try_from(doc.bars().len()).unwrap_or(u32::MAX) {
        for placed in voice.events_at(BarIndex::new(bar)) {
            let id = placed.event().id();
            let main = placed.event().grace().is_none();
            if passed && main && placed.event().chord().is_some() {
                return Some(id);
            }
            passed |= id == event;
        }
    }
    None
}
