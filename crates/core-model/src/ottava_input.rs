// SPDX-License-Identifier: GPL-3.0-or-later

//! Ottava lines from the window (SCALETTA F2.22d2a, ADR-0066 precisions V3–V6): where a line goes
//! for a selection, and the commands that add or remove one while the notes **stay where they are
//! on the staff**.
//!
//! # Why the notes change pitch
//! A line in the model is display only (ADR-0024 §14): the pitches are stored as they sound, and
//! under an 8va the notes are drawn an octave lower. A user who writes notes and then puts an 8va
//! over them means the opposite: the notes keep their place and sound an octave higher (V4, as in
//! MuseScore and Sibelius). So the window adds the line **and** moves the notes under it by the
//! line's octaves, two existing commands in one transaction, as ADR-0024 §14 planned; removing the
//! line does the exact reverse (V6). No new command, and nothing new in the file.
//!
//! # Which notes
//! Every note **under** the line, not only the selected ones: those the engraver writes at the
//! line's octave, i.e. starting at or after its start and before its end, drawn on its staff, in
//! any voice, grace notes included. Otherwise an unselected second voice would jump.
//!
//! # Ties reaching outside
//! Tied notes have one pitch, so they move together (ADR-0026 W2). If a tie joined a note under
//! the line to one outside it, the outer note would jump an octave on the staff: adding such a
//! line is refused ([`DocumentError::TieLeavesOttava`]), and the user selects the whole tied note.
//! When a line that a loaded score has there is **removed**, those notes keep their sound and only
//! their drawing changes: a line can always be deleted.

use orchestra_core_time::{BarIndex, Duration};

use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::edit::ObjectRef;
use crate::event::Tie;
use crate::id::{EventId, IdSet, NoteId, OttavaId, StaffId};
use crate::mark_command::MarkSpec;
use crate::marks::ScorePoint;
use crate::ottava::OttavaKind;
use crate::selection::{Selected, Selection};
use crate::step_input::{PitchShift, locate};

impl Selection {
    /// Where an ottava line over the selection goes (precision V3), one entry per staff touched:
    /// the staff, the line's start and its (exclusive) end.
    /// - Selected notes, chords and rests: on each staff they are drawn on, from the start of the
    ///   first one to the end of the last one.
    /// - A range: the whole of its bars, on each of its staves.
    ///
    /// Empty when the selection names no music. An end on a barline is given as the end of the bar
    /// before it, so that the line stays with its own bars.
    ///
    /// # Errors
    /// The lookups' and the arithmetic's.
    ///
    /// # Complexity
    /// O(selected objects × staves touched); for a range, O(staves of the score).
    pub fn ottava_spans(
        &self,
        doc: &Document,
    ) -> Result<Vec<(StaffId, ScorePoint, ScorePoint)>, DocumentError> {
        if let Some(range) = self.range() {
            let (low, high) = range.bars(doc)?;
            let start = ScorePoint::start_of(bar_id(doc, low)?);
            let end = ScorePoint::new(bar_id(doc, high)?, doc.meter_map().bar_length(high)?);
            let order = crate::navigate::staves(doc);
            let place = |staff: StaffId| {
                order
                    .iter()
                    .position(|s| *s == staff)
                    .ok_or(DocumentError::UnknownStaff(staff))
            };
            let (a, b) = (place(range.anchor.staff)?, place(range.focus.staff)?);
            return Ok(order
                .get(a.min(b)..=a.max(b))
                .unwrap_or(&[])
                .iter()
                .map(|&staff| (staff, start, end))
                .collect());
        }
        // Per staff: the first start and the last end, each with its sorting key.
        let mut spans: Vec<(StaffId, KeyedPoint, KeyedPoint)> = Vec::new();
        for object in self.objects() {
            let id = match *object {
                Selected::Event(id) => id,
                Selected::Note(note) => match doc.note(note) {
                    Some((event, _)) => event.event().id(),
                    None => continue,
                },
                Selected::Object(_) | Selected::Meter(_) => continue,
            };
            let Some(found) = doc.event(id) else { continue };
            let start = ScorePoint::new(found.bar(), found.offset());
            let end = end_of(doc, id)?;
            let first = (key(doc, start)?, start);
            let last = (key(doc, end)?, end);
            let staff = found.event().staff();
            if let Some((_, from, to)) = spans.iter_mut().find(|(s, _, _)| *s == staff) {
                if first.0 < from.0 {
                    *from = first;
                }
                if last.0 > to.0 {
                    *to = last;
                }
            } else {
                spans.push((staff, first, last));
            }
        }
        Ok(spans
            .into_iter()
            .map(|(staff, (_, start), (_, end))| (staff, start, end))
            .collect())
    }
}

/// The commands that put an ottava line of `kind` on `staff` from `start` to `end` (exclusive) and
/// leave the notes under it where they are on the staff (precision V4): the line, then its octaves
/// added to those notes. To run in **one transaction**. The line comes first, so that an overlap
/// with another line is refused before anything moves (precision V5).
///
/// # Errors
/// [`DocumentError::TieLeavesOttava`] (see the module documentation); the lookups'.
///
/// # Complexity
/// O(events of the staff's instrument in the bars of the line + ties of the notes).
pub fn add_ottava_commands(
    doc: &Document,
    staff: StaffId,
    start: ScorePoint,
    end: ScorePoint,
    kind: OttavaKind,
) -> Result<Vec<Command>, DocumentError> {
    let notes = notes_under(doc, staff, start, end)?;
    let under: IdSet<NoteId> = notes.iter().copied().collect();
    if let Some(&note) = notes.iter().find(|&&note| ties_out(doc, note, &under)) {
        return Err(DocumentError::TieLeavesOttava(note));
    }
    let mut commands = vec![Command::AddMark(MarkSpec::Ottava {
        staff,
        start,
        end,
        kind,
    })];
    commands.extend(shifts(notes, kind.octaves()));
    Ok(commands)
}

/// The commands that remove the ottava line `id` and leave the notes under it where they are on
/// the staff (precision V6), the exact reverse of [`add_ottava_commands`]: its octaves taken from
/// those notes, then the line removed. To run in one transaction. A tie chain that reaches outside
/// the line keeps its sound.
///
/// # Errors
/// [`DocumentError::UnknownObject`] for a line the document does not have; the lookups'.
///
/// # Complexity
/// As [`add_ottava_commands`], plus O(lines) to find it and, for a chain reaching outside, its
/// length.
pub fn remove_ottava_commands(doc: &Document, id: OttavaId) -> Result<Vec<Command>, DocumentError> {
    let name = ObjectRef::Ottava(id);
    let line = doc
        .instruments()
        .find_map(|i| i.ottavas().iter().find(|o| o.id() == id))
        .ok_or(DocumentError::UnknownObject(name))?;
    let mut notes = notes_under(doc, line.staff(), line.start(), line.end())?;
    let under: IdSet<NoteId> = notes.iter().copied().collect();
    // The notes whose tie chain leaves the line, found from the note that is tied out and followed
    // along the chain inside the line.
    let mut crossing: IdSet<NoteId> = IdSet::default();
    let mut todo: Vec<NoteId> = notes
        .iter()
        .copied()
        .filter(|&note| ties_out(doc, note, &under))
        .collect();
    while let Some(note) = todo.pop() {
        if under.contains(&note) && crossing.insert(note) {
            todo.extend(tied_to(doc, note));
        }
    }
    notes.retain(|note| !crossing.contains(note));
    let mut commands = shifts(notes, line.kind().octaves().saturating_neg());
    commands.push(Command::RemoveMark(name));
    Ok(commands)
}

/// `notes` moved by `octaves`: one [`Command::ShiftPitch`] per octave, none without notes. O(1)
/// commands (at most three).
fn shifts(notes: Vec<NoteId>, octaves: i8) -> Vec<Command> {
    if notes.is_empty() {
        return Vec::new();
    }
    let shift = if octaves > 0 {
        PitchShift::OctaveUp
    } else {
        PitchShift::OctaveDown
    };
    let count = usize::from(octaves.unsigned_abs());
    vec![Command::ShiftPitch { notes, shift }; count]
}

/// A point's sorting key: its bar, then its offset, the order of the lists of marks (ADR-0022 §4:
/// an offset may lie past the end of an overfull bar, so points are never compared as absolute
/// positions).
type Key = (BarIndex, Duration);

/// A point with its sorting key, computed once.
type KeyedPoint = (Key, ScorePoint);

/// The sorting key of `point`. O(1) average.
///
/// # Errors
/// [`DocumentError::UnknownBar`].
fn key(doc: &Document, point: ScorePoint) -> Result<Key, DocumentError> {
    Ok((doc.bar_index(point.bar)?, point.offset))
}

/// The ID of bar `index`. O(1).
///
/// # Errors
/// [`DocumentError::PastLastBar`].
fn bar_id(doc: &Document, index: BarIndex) -> Result<crate::id::BarId, DocumentError> {
    doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)
}

/// Where the event `id` ends: in its own bar, the barline included; a tuplet's member that crosses
/// the barline (only in a loaded score) ends in a later bar. O(log m).
///
/// # Errors
/// The lookups' and the arithmetic's.
fn end_of(doc: &Document, id: EventId) -> Result<ScorePoint, DocumentError> {
    let found = doc.event(id).ok_or(DocumentError::UnknownEvent(id))?;
    let end = found.offset().checked_add(doc.metric_duration(id)?)?;
    let length = doc.meter_map().bar_length(doc.bar_index(found.bar())?)?;
    if end > length
        && let Ok(place) = locate(doc, doc.bar_start(found.bar())?.checked_add(end)?)
    {
        return Ok(ScorePoint::new(bar_id(doc, place.bar)?, place.offset));
    }
    // Inside its bar, or overfull in the last bar.
    Ok(ScorePoint::new(found.bar(), end))
}

/// The notes under a line of `staff` from `start` to `end` (see the module documentation), voice
/// after voice and in score order. O(events of the instrument in those bars).
///
/// # Errors
/// [`DocumentError::UnknownStaff`]; the lookups'.
fn notes_under(
    doc: &Document,
    staff: StaffId,
    start: ScorePoint,
    end: ScorePoint,
) -> Result<Vec<NoteId>, DocumentError> {
    let (instrument, _) = doc.staff(staff).ok_or(DocumentError::UnknownStaff(staff))?;
    let (from, to) = (key(doc, start)?, key(doc, end)?);
    let mut notes = Vec::new();
    for voice in instrument.voices() {
        for index in from.0.get()..=to.0.get() {
            let index = BarIndex::new(index);
            for placed in voice.events_at(index) {
                let at = (index, placed.offset());
                if placed.event().staff() != staff || at < from || at >= to {
                    continue;
                }
                let chord = placed.event().chord().into_iter();
                notes.extend(
                    chord
                        .flat_map(crate::event::Chord::notes)
                        .map(crate::event::Note::id),
                );
            }
        }
    }
    Ok(notes)
}

/// The notes `note` is tied to, in both directions. O(ties of the note).
fn tied_to(doc: &Document, note: NoteId) -> Vec<NoteId> {
    let mut out = doc.ties_into(note).to_vec();
    if let Some((_, head)) = doc.note(note)
        && let Tie::To(next) = head.tie()
    {
        out.push(next);
    }
    out
}

/// Whether a tie joins `note` to a note not in `under`. O(ties of the note).
fn ties_out(doc: &Document, note: NoteId, under: &IdSet<NoteId>) -> bool {
    tied_to(doc, note)
        .iter()
        .any(|other| !under.contains(other))
}
