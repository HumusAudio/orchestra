// SPDX-License-Identifier: GPL-3.0-or-later

//! Step input in the model (SCALETTA F2.22a1, ADR-0066): the **caret** that says where the next
//! event goes, the pitch a letter names, and the two composed commands behind the keys,
//! [`Command::Overwrite`](crate::Command::Overwrite) and
//! [`Command::ShiftPitch`](crate::Command::ShiftPitch).
//!
//! # Why here
//! Everything in this module reads only the document and produces either a value (a caret, a
//! pitch) or edits inside a transaction: no interface is needed to decide where a note goes,
//! which octave a letter means or which rests fill a bar. The notation view (F2.22a2) maps keys
//! to these functions, the DAW view (F3) may reuse them, and the tests run without a display
//! (CLAUDE.md §3).
//!
//! # The caret is view state
//! A [`Caret`] is a plain value (voice, bar, offset) the view keeps beside the selection
//! (ADR-0026 §3, ADR-0063): it is not stored in the document, not in the history, not saved. After
//! an undo it may point at a bar that no longer exists: [`Caret::is_valid`] says so, and the view
//! starts it again.
//!
//! # The rests are written out (ADR-0066 SI3)
//! Overwriting a long event with a short one, or entering into an empty bar, leaves part of the
//! bar without music. Step input writes **rests** there, as events with IDs, grouped by the beats
//! of the bar ([`rest_values`]): the engraver, the selection and the screen reader treat them as
//! any rest, and nothing is derived twice (ADR-0003).
//!
//! # Cost
//! Every function here works on the cells (voice, bar) it touches: O(events of those cells) plus
//! the edits of the commands it composes, the same order as [`Command::EnterEvent`]
//! (`crate::Command::EnterEvent`). The previous note of a letter is searched backwards bar by bar
//! (empty bars cost O(1) each). Measured by the `overwrite_note` benchmark.

use orchestra_core_time::{BarIndex, BarPosition, Duration, Position, Rational};

use crate::chain::push_parts;
use crate::command::{
    EventChange, NewBody, NewEvent, change_event, change_pitch, enter_event, insert_bars,
};
use crate::document::{Document, DocumentError, Instrument, Placement, Voice, is_whole_bar_rest};
use crate::edit::{Edit, Object};
use crate::editor::{CommandError, Transaction};
use crate::event::{BaseValue, Event, EventBody, NoteValue, PlacedEvent, Rest, RestValue, Tie};
use crate::id::{BarId, EventId, NoteId, StaffId, VoiceId};
use crate::marks::KeySignature;
use crate::navigate::Direction;
use crate::pitch::{Alteration, Pitch, PitchError, Step};
use crate::rewrite::write_parts;
use crate::selection::{Selected, Selection};
use crate::tuplet_input::{delete_doomed, overwritten_in};

/// The most bars one overwrite may add at the end of the score (ADR-0066 SI2): a maxima (eight
/// whole notes) in the shortest bar the commands can make still needs far fewer; the bound only
/// stops a pathological meter from adding bars without end.
const MAX_BARS_ADDED: u32 = 1024;

/// The most beats [`rest_values`] tries to join into one rest. A bar has at most a few dozen
/// beats; joining is tried from the longest run down, so the bound keeps one step O(1).
const MAX_JOINED_BEATS: usize = 16;

// ------------------------------------------------------------------------------------------------
// The caret
// ------------------------------------------------------------------------------------------------

/// Where step input writes the next event (ADR-0066 SI1): a voice, a bar and an offset in it.
///
/// Plain data, like [`Placement`]: the view keeps it, moves it with [`Caret::step`] and
/// [`Caret::after`], and turns it into the placement of a command with [`Caret::placement`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Caret {
    /// The voice written into.
    pub voice: VoiceId,
    /// The bar.
    pub bar: BarId,
    /// The distance from the start of the bar, `0 ≤ offset ≤ bar length` (the bar's length only
    /// at the end of the score, where the next event adds bars).
    pub offset: Duration,
}

impl Caret {
    /// Where step input starts (ADR-0066 SI1), from the selection's cursor (ADR-0064 KS3):
    /// - a selected event or note (the last one picked): its voice, bar and offset;
    /// - a range of bars: its first bar on the anchor's staff, at offset 0;
    /// - nothing, or an object without a cursor (a slur, a dynamic…): the bar `in_sight` (bar 0
    ///   without one) on the first staff, at offset 0.
    ///
    /// On a staff the voice is the instrument's first voice whose home staff it is. `None` only
    /// for a document without a voice or without bars.
    ///
    /// # Complexity
    /// O(1) average for an event; O(staves) for a range or from nothing.
    #[must_use]
    pub fn start(
        doc: &Document,
        selection: &Selection,
        in_sight: Option<BarIndex>,
    ) -> Option<Self> {
        // An event or a note: where it stands. A grace note's place is its main event's offset,
        // which is also where the caret should write.
        let picked = selection.objects().last().and_then(|object| match object {
            Selected::Event(event) => Some(*event),
            Selected::Note(note) => doc.note(*note).map(|(found, _)| found.event().id()),
            Selected::Object(_) | Selected::Meter(_) => None,
        });
        if let Some(event) = picked.and_then(|id| doc.event(id)) {
            return Some(Self {
                voice: event.voice(),
                bar: event.bar(),
                offset: event.offset(),
            });
        }
        // A range: its earlier bar, on the anchor's staff.
        if let Some(range) = selection.range() {
            let voice = first_voice(doc, range.anchor.staff)?;
            let anchor = doc.bars().index_of(range.anchor.bar)?;
            let focus = doc.bars().index_of(range.focus.bar)?;
            let bar = doc.bars().id_at(anchor.min(focus))?;
            return Some(Self {
                voice,
                bar,
                offset: Duration::ZERO,
            });
        }
        // Nothing: the first bar in sight, the first staff that has a voice.
        let index = in_sight.unwrap_or(BarIndex::new(0));
        let bar = doc
            .bars()
            .id_at(index)
            .or_else(|| doc.bars().id_at(BarIndex::new(0)))?;
        let voice = doc
            .tracks()
            .iter()
            .flat_map(|track| track.instrument().staves())
            .find_map(|staff| first_voice(doc, staff.id()))?;
        Some(Self {
            voice,
            bar,
            offset: Duration::ZERO,
        })
    }

    /// Whether the caret still points into the document: its voice and bar exist and its offset
    /// is within the bar (at most its end). After an undo that removed bars it may not. O(1)
    /// average.
    #[must_use]
    pub fn is_valid(&self, doc: &Document) -> bool {
        let Some(index) = doc.bars().index_of(self.bar) else {
            return false;
        };
        let Ok(length) = doc.meter_map().bar_length(index) else {
            return false;
        };
        doc.voice(self.voice).is_some() && !self.offset.is_negative() && self.offset <= length
    }

    /// The event of the caret's voice that **starts** at the caret, if any (F2.22a2a): the one the
    /// view selects when the caret moves onto it (ADR-0066 SI4: the entered event becomes the
    /// selection), so the screen reader reads it. Grace chords are skipped: a stop is a place on
    /// the beat, and a grace chord stands before it.
    ///
    /// A caret at the end of a bar (only possible in the last bar, the end of the score) looks at
    /// offset 0 of the **next** bar when there is one: that is where an overwrite at the end of
    /// the score put its event, after adding bars. So, called on the document after an entry with
    /// the caret the entry started from, it names the entered event (the first part of a tie
    /// chain across a barline).
    ///
    /// # Complexity
    /// O(log m) for the bar's length, then O(k) for the k events of the bar.
    #[must_use]
    pub fn event(&self, doc: &Document) -> Option<EventId> {
        let (_, voice) = doc.voice(self.voice)?;
        let mut index = doc.bars().index_of(self.bar)?;
        let mut offset = self.offset;
        // At the bar's end: the next bar's start, if the score goes on.
        if doc.meter_map().bar_length(index).ok()? == offset {
            index = BarIndex::new(index.get().checked_add(1)?);
            doc.bars().id_at(index)?;
            offset = Duration::ZERO;
        }
        voice
            .events_at(index)
            .iter()
            .find(|placed| placed.offset() == offset && placed.event().grace().is_none())
            .map(|placed| placed.event().id())
    }

    /// The caret moved into `voice`, keeping its bar and offset (F2.22c2a, ADR-0066 precision
    /// M3): a voice chosen with Primary+Alt+1–4 is written at the same place in the music. When
    /// that place falls **inside** an event of the new voice, the caret moves back to the event's
    /// start, so that an entry overwrites it rather than being refused
    /// ([`DocumentError::InsideEvent`]). Grace chords take no room and are skipped.
    ///
    /// # Errors
    /// [`DocumentError::UnknownVoice`], [`DocumentError::UnknownBar`]; the arithmetic's.
    ///
    /// # Complexity
    /// O(k) for the k events of the caret's bar in `voice`.
    pub fn in_voice(&self, doc: &Document, voice: VoiceId) -> Result<Self, DocumentError> {
        let (_, found) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
        let index = doc
            .bars()
            .index_of(self.bar)
            .ok_or(DocumentError::UnknownBar(self.bar))?;
        let length = doc.meter_map().bar_length(index)?;
        let mut offset = self.offset;
        for placed in found.events_at(index) {
            if placed.event().grace().is_some() {
                continue;
            }
            let start = placed.offset();
            let end = start.checked_add(found.metric_duration(placed.event(), length)?)?;
            if start < offset && offset < end {
                offset = start;
                break;
            }
        }
        Ok(Self {
            voice,
            bar: self.bar,
            offset,
        })
    }

    /// The placement of a command entering an event at the caret (home staff, no tuplet). O(1).
    #[must_use]
    pub const fn placement(&self) -> Placement {
        Placement::new(self.voice, self.bar, self.offset)
    }

    /// The caret one **stop** back or on (ADR-0066 SI1, I10): the previous or next place where an
    /// event of its voice starts, where a gap starts, offset 0 of a bar without events, or the
    /// end of the score. `None` past the first or the last stop, or for a caret that is not
    /// valid.
    ///
    /// # Complexity
    /// O(events of the caret's bar) plus, when the move leaves the bar, O(events of the next or
    /// previous bar): every bar has at least one stop, so one bar is always enough.
    #[must_use]
    pub fn step(&self, doc: &Document, direction: Direction) -> Option<Self> {
        let (_, voice) = doc.voice(self.voice)?;
        let index = doc.bars().index_of(self.bar)?;
        let here = stops(doc, voice, index).ok()?;
        let found = match direction {
            Direction::Previous => here.iter().rev().find(|&&stop| stop < self.offset),
            Direction::Next => here.iter().find(|&&stop| stop > self.offset),
        };
        if let Some(&offset) = found {
            return Some(Self { offset, ..*self });
        }
        // Leave the bar: the previous bar's last stop, or the next bar's first.
        let other = match direction {
            Direction::Previous => BarIndex::new(index.get().checked_sub(1)?),
            Direction::Next => BarIndex::new(index.get().checked_add(1)?),
        };
        let bar = doc.bars().id_at(other)?;
        let there = stops(doc, voice, other).ok()?;
        let offset = match direction {
            Direction::Previous => there.last(),
            Direction::Next => there.first(),
        }?;
        Some(Self {
            voice: self.voice,
            bar,
            offset: *offset,
        })
    }

    /// The caret after an event of `value` was entered at this caret (ADR-0066 SI1): at the
    /// event's end, in the bar where it ends; at offset 0 of the next bar when it ends on a
    /// barline, except at the end of the score, where it stays at the last bar's end. Call it on
    /// the document **after** the command (which may have added bars or lengthened a free bar).
    ///
    /// # Inside a tuplet (fixed in F2.22c2c2)
    /// An event written inside a tuplet lasts its written length **times the tuplet's ratio**
    /// (a triplet quarter is a sixth of a whole note, not a quarter). The entered event, found at
    /// this caret with [`Self::event`], tells which tuplets it is in, and its chain's factor
    /// scales `value` (1 outside tuplets). Before this fix the caret moved by the written length
    /// and landed inside the next member, so the second note typed into a tuplet was refused
    /// ([`DocumentError::InsideEvent`]).
    ///
    /// # Errors
    /// [`DocumentError::UnknownBar`] for a caret that is not valid; the arithmetic's.
    ///
    /// # Complexity
    /// O(log m) in the meter map, O(k) for the k events of the caret's bar, O(depth) for the
    /// tuplet chain.
    pub fn after(&self, doc: &Document, value: NoteValue) -> Result<Self, DocumentError> {
        // The factor of the tuplets the entered event is in (1 outside every tuplet, and when no
        // event starts here: the caller entered nothing, or a refusal left the document as it
        // was).
        let ratio = self
            .event(doc)
            .and_then(|id| doc.event(id))
            .and_then(|found| {
                let (_, voice) = doc.voice(found.voice())?;
                crate::tuplet_input::chain_ratio(voice, found.event().tuplet()).ok()
            })
            .unwrap_or(Rational::ONE);
        let end = doc
            .bar_start(self.bar)?
            .checked_add(self.offset)?
            .checked_add(value.length()?.checked_mul(ratio)?)?;
        let at = locate(doc, end)?;
        Ok(Self {
            voice: self.voice,
            bar: doc.bars().id_at(at.bar).ok_or(DocumentError::PastLastBar)?,
            offset: at.offset,
        })
    }

    /// The pitch the letter `step` enters at the caret (ADR-0066 SI5), at **concert** pitch, as
    /// the document stores it:
    /// - the alteration of the key signature the instrument's part shows at the caret;
    /// - the octave nearest the previous note of the voice (its chord's lowest note, written),
    ///   within a fourth, or, without one, nearest the middle line of the clef in force;
    /// - the written pitch moved by the instrument's transposition.
    ///
    /// # Errors
    /// [`DocumentError::UnknownVoice`], [`DocumentError::UnknownBar`]; [`DocumentError::Pitch`]
    /// for an octave out of range or a microtonal transposition.
    ///
    /// # Complexity
    /// O(events before the caret in its bar) + O(bars walked back to the previous note).
    pub fn letter(&self, doc: &Document, step: Step) -> Result<Pitch, DocumentError> {
        let (instrument, voice) = doc
            .voice(self.voice)
            .ok_or(DocumentError::UnknownVoice(self.voice))?;
        // The reference: the previous written note, or the middle line of the clef.
        let reference = if let Some(pitch) = previous_note(doc, voice, self)? {
            instrument.written_pitch(pitch).diatonic_index()
        } else {
            let clef = doc.clef_at(voice.home_staff(), self.bar, self.offset)?;
            clef.bottom_line_index() + 4
        };
        // The index of `step` nearest the reference: the distance in steps, brought into
        // −3..=3, is unique because seven steps make an octave.
        let distance = (step.index() - reference.rem_euclid(7) + 3).rem_euclid(7) - 3;
        let index = reference + distance;
        let key = doc.written_key_at(instrument.id(), self.bar, self.offset)?;
        written_to_concert(instrument, index, key_alteration(key, step))
    }
}

/// The pitch Shift+letter adds to the chord `event` (ADR-0066 SI5): the nearest note of `step`
/// **strictly above** its highest note (an octave above for the same step), with the alteration
/// of the written key at the chord, at concert pitch.
///
/// # Errors
/// [`DocumentError::UnknownEvent`], [`DocumentError::NotAChord`]; [`DocumentError::Pitch`].
///
/// # Complexity
/// O(noteheads) to find the highest; O(log k) for the key.
pub fn note_above(doc: &Document, event: EventId, step: Step) -> Result<Pitch, DocumentError> {
    let (instrument, top, bar, offset) = highest_note(doc, event)?;
    let written = instrument.written_pitch(top).diatonic_index();
    // The first index above the top with this step: 1..=7 steps up.
    let up = (step.index() - written.rem_euclid(7) - 1).rem_euclid(7) + 1;
    let key = doc.written_key_at(instrument.id(), bar, offset)?;
    written_to_concert(instrument, written + up, key_alteration(key, step))
}

/// The pitch Alt+`number` adds to the chord `event` (ADR-0066 SI5): the diatonic interval
/// `number` (2 = a second … 9 = a ninth) above its highest written note, with the alteration of
/// the written key; an octave keeps the highest note's alteration. At concert pitch.
///
/// # Errors
/// [`DocumentError::Pitch`] with [`PitchError::InvalidQuality`] for a number outside 2–9 (a
/// unison adds nothing); as [`note_above`].
///
/// # Complexity
/// As [`note_above`].
pub fn interval_above(doc: &Document, event: EventId, number: u8) -> Result<Pitch, DocumentError> {
    if !(2..=9).contains(&number) {
        return Err(PitchError::InvalidQuality.into());
    }
    let (instrument, top, bar, offset) = highest_note(doc, event)?;
    let written = instrument.written_pitch(top);
    let index = written.diatonic_index() + i64::from(number) - 1;
    let step = Step::from_index(index.rem_euclid(7));
    let alteration = if number == 8 {
        written.alteration()
    } else {
        key_alteration(doc.written_key_at(instrument.id(), bar, offset)?, step)
    };
    written_to_concert(instrument, index, alteration)
}

/// The instrument of `event`'s voice, its highest notehead's pitch (concert), and where it
/// stands. Chords keep their noteheads lowest first, so the highest is the last. O(noteheads).
fn highest_note(
    doc: &Document,
    event: EventId,
) -> Result<(&Instrument, Pitch, BarId, Duration), DocumentError> {
    let found = doc.event(event).ok_or(DocumentError::UnknownEvent(event))?;
    let chord = found
        .event()
        .chord()
        .ok_or(DocumentError::NotAChord(event))?;
    let top = chord
        .notes()
        .last()
        .ok_or(DocumentError::EmptyChord)?
        .pitch();
    let (instrument, _) = doc
        .voice(found.voice())
        .ok_or(DocumentError::UnknownVoice(found.voice()))?;
    Ok((instrument, top, found.bar(), found.offset()))
}

/// The concert pitch of the written note at diatonic `index` (7 × octave + step) with
/// `alteration`, on `instrument`'s part: the written pitch moved by the instrument's
/// transposition (ADR-0023 §7). O(1).
///
/// # Errors
/// [`DocumentError::Pitch`] for an octave outside `i8` or a transposition that overflows.
fn written_to_concert(
    instrument: &Instrument,
    index: i64,
    alteration: Alteration,
) -> Result<Pitch, DocumentError> {
    let octave = i8::try_from(index.div_euclid(7)).map_err(|_| PitchError::OctaveOutOfRange)?;
    let written = Pitch::new(Step::from_index(index.rem_euclid(7)), alteration, octave);
    Ok(written.transposed(instrument.transposition())?)
}

/// The alteration a key signature gives to `step`; natural without a signature. O(1).
fn key_alteration(key: KeySignature, step: Step) -> Alteration {
    match key {
        KeySignature::Key(key) => key.alteration_of(step),
        KeySignature::NoSignature => Alteration::NATURAL,
    }
}

/// The lowest note (concert) of the last chord of `voice` before the caret: in the caret's bar
/// before its offset, then in the bars before it. Grace chords count too: they are notes the user
/// just wrote. `None` if the voice has no chord before the caret.
///
/// # Complexity
/// O(events before the caret in its bar + bars walked back); an empty bar costs O(1).
fn previous_note(
    doc: &Document,
    voice: &Voice,
    caret: &Caret,
) -> Result<Option<Pitch>, DocumentError> {
    let index = doc
        .bars()
        .index_of(caret.bar)
        .ok_or(DocumentError::UnknownBar(caret.bar))?;
    let lowest = |placed: &PlacedEvent| {
        placed
            .event()
            .chord()
            .and_then(|chord| chord.notes().next())
            .map(crate::event::Note::pitch)
    };
    // The caret's own bar: the chords strictly before the caret, the last one first.
    let here = voice
        .events_at(index)
        .iter()
        .rev()
        .filter(|placed| placed.offset() < caret.offset)
        .find_map(lowest);
    if here.is_some() {
        return Ok(here);
    }
    // The bars before, the nearest first.
    let mut bar = index.get();
    while let Some(earlier) = bar.checked_sub(1) {
        bar = earlier;
        if let Some(pitch) = voice
            .events_at(BarIndex::new(bar))
            .iter()
            .rev()
            .find_map(lowest)
        {
            return Ok(Some(pitch));
        }
    }
    Ok(None)
}

/// The instrument's first voice whose home staff is `staff` (ADR-0064 KS3). O(staves + voices
/// of the instrument).
pub(crate) fn first_voice(doc: &Document, staff: StaffId) -> Option<VoiceId> {
    staff_voice(doc, staff, 0)
}

/// The voice that the user calls "voice `rank + 1`" of `staff` (F2.22c2a, ADR-0066 precision M1):
/// the `rank`-th voice (counted from 0) of the staff's instrument whose **home staff** is
/// `staff`, in the instrument's order. `None` for an unknown staff, or when the staff has no such
/// voice yet ([`staff_voice_for_entry`] creates it).
///
/// # Why "home staff" and the instrument's order
/// A voice belongs to its instrument, not to a staff (ADR-0022 §2), so "voice 2 of the right
/// hand" has to be counted among the voices that live there. The instrument's order is the order
/// the engraver gives the stems in (the first and third voices up, ADR-0056 V2), so voice 1 is
/// the one drawn with stems up, as in MuseScore and Dorico.
///
/// # Complexity
/// O(staves + voices of the instrument).
#[must_use]
pub fn staff_voice(doc: &Document, staff: StaffId, rank: usize) -> Option<VoiceId> {
    let (instrument, _) = doc.staff(staff)?;
    instrument
        .voices()
        .iter()
        .filter(|voice| voice.home_staff() == staff)
        .nth(rank)
        .map(Voice::id)
}

/// The rank of `voice` on its home staff, counted from 0 (voice 1 is 0): the inverse of
/// [`staff_voice`] (F2.22c2a). `None` for an unknown voice.
///
/// # Complexity
/// O(voices of the instrument).
#[must_use]
pub fn voice_rank(doc: &Document, voice: VoiceId) -> Option<usize> {
    let (instrument, found) = doc.voice(voice)?;
    let staff = found.home_staff();
    instrument
        .voices()
        .iter()
        .filter(|v| v.home_staff() == staff)
        .position(|v| v.id() == voice)
}

/// The voice `rank` of `staff` ([`staff_voice`]) for an entry inside the transaction `tx`,
/// creating the voices the staff lacks up to it, empty, with `staff` as their home (F2.22c2a,
/// ADR-0066 precision M2): the first note of voice 2 creates it in the same transaction, so one
/// undo takes away the note and the voice. Asking for voice 3 of a staff with one voice creates
/// voices 2 and 3; voice 2 stays empty, which draws and plays nothing.
///
/// # Errors
/// [`DocumentError::UnknownStaff`]; [`DocumentError::TooManyVoices`] when the instrument has
/// [`MAX_VOICES_PER_INSTRUMENT`](crate::MAX_VOICES_PER_INSTRUMENT) voices;
/// [`DocumentError::IdsExhausted`].
///
/// # Complexity
/// O(staves + voices of the instrument) for each voice checked, plus O(bars) for each voice
/// added (its empty chunks). `rank` is at most 3 from the keys.
pub fn staff_voice_for_entry(
    tx: &mut Transaction<'_>,
    staff: StaffId,
    rank: usize,
) -> Result<VoiceId, CommandError> {
    loop {
        if let Some(voice) = staff_voice(tx.document(), staff, rank) {
            return Ok(voice);
        }
        if tx.document().staff(staff).is_none() {
            return Err(DocumentError::UnknownStaff(staff).into());
        }
        // One more voice on the staff; the loop ends after at most `rank + 1` of them, because
        // each pass adds one voice with this home staff or fails (too many voices).
        let id = VoiceId::from_counter(tx.new_id()?);
        tx.apply(Edit::Insert(Object::Voice {
            id,
            home_staff: staff,
        }))?;
    }
}

/// The caret's stops in bar `index` of `voice`, sorted (ADR-0066 SI1): the starts of its non-grace
/// events, the starts of its gaps (an event's end inside the bar that no event follows at once,
/// and offset 0 when the first event starts later), offset 0 of a bar without events, and in the
/// last bar its end (the end of the score).
///
/// # Complexity
/// O(k log k) for the k events of the bar (the list is sorted and deduplicated).
fn stops(doc: &Document, voice: &Voice, index: BarIndex) -> Result<Vec<Duration>, DocumentError> {
    let length = doc.meter_map().bar_length(index)?;
    let mut out: Vec<Duration> = Vec::new();
    let mut previous_end: Option<Duration> = None;
    for placed in voice.events_at(index) {
        if placed.event().grace().is_some() {
            continue;
        }
        let start = placed.offset();
        // A gap before this event: at the bar's start, or after the previous event's end.
        let gap = previous_end.unwrap_or(Duration::ZERO);
        if gap < start {
            out.push(gap);
        }
        out.push(start);
        let end = start.checked_add(voice.metric_duration(placed.event(), length)?)?;
        previous_end = Some(previous_end.map_or(end, |e| e.max(end)));
    }
    match previous_end {
        // No event: the bar's start.
        None => out.push(Duration::ZERO),
        // A gap after the last event, inside the bar.
        Some(end) if end < length => out.push(end),
        Some(_) => {}
    }
    // The end of the score.
    if index
        .get()
        .checked_add(1)
        .and_then(|n| usize::try_from(n).ok())
        == Some(doc.bars().len())
    {
        out.push(length);
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

/// The bar and offset of `position`; the end of the score (exactly the last bar's end) is the
/// last bar at its length, never a bar past the last. O(log m).
///
/// # Errors
/// [`DocumentError::PastLastBar`] past the end of the score; the meter map's.
pub(crate) fn locate(doc: &Document, position: Position) -> Result<BarPosition, DocumentError> {
    let count = u32::try_from(doc.bars().len()).map_err(|_| DocumentError::TooManyBars)?;
    let last = BarIndex::new(count.checked_sub(1).ok_or(DocumentError::NoBarsLeft)?);
    let end = doc
        .meter_map()
        .bar_start(last)?
        .checked_add(doc.meter_map().bar_length(last)?)?;
    if position == end {
        return Ok(BarPosition {
            bar: last,
            offset: doc.meter_map().bar_length(last)?,
        });
    }
    if position > end {
        return Err(DocumentError::PastLastBar);
    }
    Ok(doc.meter_map().locate(position)?)
}

// ------------------------------------------------------------------------------------------------
// Rests (ADR-0066 SI3)
// ------------------------------------------------------------------------------------------------

/// The rests that write the gap from `from` to `to` of bar `index`, as (offset, value), in order
/// (ADR-0066 SI3). A whole-bar rest is the caller's case (it depends on the voice's other events),
/// not this function's.
///
/// - In a **free bar** (no beats): the written values of the gap, longest first.
/// - Otherwise beat by beat: a **part of a beat** with plain values aligned to the beat (at each
///   point the longest value that starts on a multiple of itself, counted from the beat's start,
///   and fits); **whole beats** joined into one rest of one written value (at most one dot) that
///   starts, counted from the bar's nominal start, on a multiple of its length, the longest run
///   first; **one whole beat** a single rest when one value has its length.
///
/// # Errors
/// [`DocumentError::NotWritable`] for a length no value can write (a third of a beat left by a
/// tuplet); the meter map's and the arithmetic's.
///
/// # Complexity
/// O(beats of the gap × (joined beats + 42)): a handful of beats per gap.
pub(crate) fn rest_values(
    doc: &Document,
    index: BarIndex,
    from: Duration,
    to: Duration,
) -> Result<Vec<(Duration, NoteValue)>, DocumentError> {
    let map = doc.meter_map();
    let mut out: Vec<(Duration, NoteValue)> = Vec::new();
    if from >= to {
        return Ok(out);
    }
    if map.is_free(index)? {
        // No beats: the longest values first (ADR-0026 V3's palette), one after the other.
        let mut at = from;
        for value in crate::command::written_values(to.checked_sub(from)?)? {
            out.push((at, value));
            at = at.checked_add(value.length()?)?;
        }
        return Ok(out);
    }
    let mut at = from;
    while at < to {
        let beat = map
            .beat_of(BarPosition {
                bar: index,
                offset: at,
            })?
            .ok_or(DocumentError::NotWritable)?;
        let length = map
            .beat_length(index, beat.beat)?
            .ok_or(DocumentError::NotWritable)?;
        let beat_start = at.checked_sub(beat.offset)?;
        let beat_end = beat_start.checked_add(length)?;
        if beat.offset.is_zero() && beat_end <= to {
            // Whole beats from here: join the longest run that makes one aligned value.
            if let Some((value, joined)) = joined_beats(doc, index, beat.beat, at, to)? {
                out.push((at, value));
                at = at.checked_add(joined)?;
                continue;
            }
        }
        // A part of a beat (or a beat no single value writes): aligned plain values up to the
        // beat's end or the gap's end.
        let limit = beat_end.min(to);
        while at < limit {
            let value = aligned_value(at.checked_sub(beat_start)?, limit.checked_sub(at)?)?;
            out.push((at, value));
            at = at.checked_add(value.length()?)?;
        }
    }
    Ok(out)
}

/// For whole beats starting with beat `first` at offset `at` (a beat's start) and ending no later
/// than `to`: the rest that joins the longest run of them, as (value, length), or `None` when no
/// run, not even the single beat, is one written value. A run of two or more must start, counted
/// from the bar's nominal start, on a multiple of its length (ADR-0066 SI3: in 4/4 a half rest on
/// beat 1 or 3, never on beat 2).
///
/// # Complexity
/// O(first + run) beat lengths read, run ≤ [`MAX_JOINED_BEATS`].
fn joined_beats(
    doc: &Document,
    index: BarIndex,
    first: u32,
    at: Duration,
    to: Duration,
) -> Result<Option<(NoteValue, Duration)>, DocumentError> {
    let map = doc.meter_map();
    // The lengths of the whole beats of the gap, from `first` on.
    let mut runs: Vec<Duration> = Vec::new();
    let mut total = Duration::ZERO;
    let mut beat = first;
    while runs.len() < MAX_JOINED_BEATS {
        let Some(length) = map.beat_length(index, beat)? else {
            break;
        };
        let end = at.checked_add(total)?.checked_add(length)?;
        if end > to {
            break;
        }
        total = total.checked_add(length)?;
        runs.push(total);
        beat = beat.checked_add(1).ok_or(DocumentError::NotWritable)?;
    }
    // Where the first beat starts counted from the bar's nominal start: the sum of the beats
    // before it (a pickup's beats are numbered from the nominal start, ADR-0019 §4).
    let mut nominal = Duration::ZERO;
    for earlier in 0..first {
        let length = map
            .beat_length(index, earlier)?
            .ok_or(DocumentError::NotWritable)?;
        nominal = nominal.checked_add(length)?;
    }
    for (k, &length) in runs.iter().enumerate().rev() {
        let Some(value) = single_value(length)? else {
            continue;
        };
        // One beat is always a rest of its own; a run must be aligned to its length.
        if k == 0 || nominal.checked_ratio(length)?.is_integer() {
            return Ok(Some((value, length)));
        }
    }
    Ok(None)
}

/// The written value of exactly `length` with at most one dot, if any (a dotted rest stands for a
/// beat of compound time; double-dotted rests are not written, Gould). O(42).
///
/// # Errors
/// The arithmetic's (never for real lengths).
fn single_value(length: Duration) -> Result<Option<NoteValue>, DocumentError> {
    for base in BaseValue::ALL {
        for dots in 0..=1 {
            let value = NoteValue::new(base, dots)?;
            if value.length()? == length {
                return Ok(Some(value));
            }
        }
    }
    Ok(None)
}

/// The plain value for a rest at `relative` (its distance from the beat's start) with `room` left:
/// the longest one that fits and starts on a multiple of itself, so that a sixteenth comes before
/// an eighth after a sixteenth note (Gould). O(14).
///
/// # Errors
/// [`DocumentError::NotWritable`] when none does (a remainder of a tuplet); the arithmetic's.
fn aligned_value(relative: Duration, room: Duration) -> Result<NoteValue, DocumentError> {
    for base in BaseValue::ALL {
        let value = NoteValue::plain(base);
        let length = value.length()?;
        if length <= room && relative.checked_ratio(length)?.is_integer() {
            return Ok(value);
        }
    }
    Err(DocumentError::NotWritable)
}

/// The rests of a voice with nothing else in bar `index`: one whole-bar rest, or, in a **pickup**,
/// rests as long as the pickup (the owner's choice of 2026-12-31, ADR-0066): a quarter rest in a
/// pickup of a quarter, since the whole-bar sign would read as a full bar of silence. A pickup whose
/// length no values write (a third of a whole note) keeps the whole-bar rest.
///
/// # Errors
/// Those of [`rest_values`], but [`DocumentError::NotWritable`].
///
/// # Complexity
/// O(log m) for the kind of the bar, plus [`rest_values`] in a pickup.
pub(crate) fn empty_bar_rests(
    doc: &Document,
    index: BarIndex,
) -> Result<Vec<(Duration, RestValue)>, DocumentError> {
    if crate::bar_properties::is_pickup(doc, index) {
        let length = doc.meter_map().bar_length(index)?;
        match rest_values(doc, index, Duration::ZERO, length) {
            Ok(values) => {
                return Ok(values
                    .into_iter()
                    .map(|(offset, value)| (offset, RestValue::Value(value)))
                    .collect());
            }
            Err(DocumentError::NotWritable) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(vec![(Duration::ZERO, RestValue::WholeBar)])
}

/// Writes rests over the gap from `from` to `to` of `voice` in bar `bar` (ADR-0066 SI3): those of an
/// empty bar ([`empty_bar_rests`]) when the gap is the whole bar and the voice has no other event there, otherwise
/// the rests of [`rest_values`], on the voice's home staff, outside any tuplet. Nothing for an
/// empty gap.
///
/// # Errors
/// As [`rest_values`]; the edits'.
///
/// # Complexity
/// O(events of the cell) + O(rests written) edits.
pub(crate) fn fill_rests(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    bar: BarId,
    from: Duration,
    to: Duration,
) -> Result<(), CommandError> {
    if from >= to {
        return Ok(());
    }
    let doc = tx.document();
    let (_, found) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
    let staff = found.home_staff();
    let index = doc
        .bars()
        .index_of(bar)
        .ok_or(DocumentError::UnknownBar(bar))?;
    let length = doc.meter_map().bar_length(index)?;
    let whole = from.is_zero()
        && to == length
        && found
            .events_at(index)
            .iter()
            .all(|placed| placed.event().grace().is_some());
    let rests = if whole {
        empty_bar_rests(doc, index)?
    } else {
        rest_values(doc, index, from, to)?
            .into_iter()
            .map(|(offset, value)| (offset, RestValue::Value(value)))
            .collect()
    };
    for (offset, value) in rests {
        let id = EventId::from_counter(tx.new_id()?);
        let event = Event::new(id, staff, EventBody::Rest(Rest::new(value, None)));
        tx.apply(Edit::Insert(Object::Event {
            voice,
            bar,
            placed: PlacedEvent::new(offset, event),
            place: None,
        }))?;
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// Overwriting (ADR-0066 SI2)
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::Overwrite`](crate::Command::Overwrite) (ADR-0066 SI2): the composed
/// command of ADR-0026 V2, "delete the range, then enter".
///
/// # How
/// 1. A grace chord, and an event placed in a tuplet by the caller (`at.tuplet`), are entered as
///    [`Command::EnterEvent`](crate::Command::EnterEvent) does (into free space): grace notes take
///    no room, and a caller naming the tuplet takes care of its room.
/// 2. Refused when the caret stands inside an event of the voice
///    ([`DocumentError::InsideEvent`]). A caret inside a tuplet writes into it, in its time
///    (F2.22c2c, precisions P3 and P6: [`crate::tuplet_input::overwrite_in_tuplet`]); the steps
///    below are those outside every tuplet.
/// 3. Bars are added at the end until the event fits (ADR-0026 W3), each with a whole-bar rest in
///    the first voice of every staff; a caret at the end of the score moves into the first new
///    bar. A free bar grows instead (ADR-0026 V5).
/// 4. Every non-grace event of the voice that **starts** inside the event's span is deleted, with
///    its grace notes, slurs and ties (ADR-0026 V6); a tuplet wholly inside the span goes with
///    everything in it, one cut in part refuses the command ([`DocumentError::OverwritesTuplet`],
///    precision P6; [`crate::tuplet_input::overwritten_in`]). A whole-bar rest is removed in the
///    same way.
/// 5. The gap of the voice before the caret in its bar, if any, is filled with rests (precision
///    M4, [`fill_before`]): a voice entered in the middle of a bar starts with rests.
/// 6. The event is entered (a tie chain across barlines, ADR-0026 V3).
/// 7. The rest of its last bar, up to the voice's next event or the bar's end, is filled with
///    rests ([`fill_rests`]).
///
/// # Complexity
/// O(events of the cells of the span) + the edits: deletions, the chain, the rests; plus
/// `InsertBars` for each bar added.
pub(crate) fn overwrite(tx: &mut Transaction<'_>, new: &NewEvent) -> Result<(), CommandError> {
    // Step 1: what is not overwritten.
    let value = match &new.body {
        NewBody::Chord {
            value, grace: None, ..
        }
        | NewBody::Rest(RestValue::Value(value)) => *value,
        NewBody::Rest(RestValue::WholeBar) => {
            // A whole-bar rest overwrites its whole bar: from the bar's start, for its length.
            return overwrite_bar(tx, new);
        }
        NewBody::Chord { grace: Some(_), .. } => return enter_event(tx, new),
    };
    if new.at.tuplet.is_some() {
        return enter_event(tx, new);
    }
    let length = value.length()?;
    let mut at = new.at;
    let doc = tx.document();
    let (_, voice) = doc
        .voice(at.voice)
        .ok_or(DocumentError::UnknownVoice(at.voice))?;
    let index = doc
        .bars()
        .index_of(at.bar)
        .ok_or(DocumentError::UnknownBar(at.bar))?;
    if at.offset.is_negative() {
        return Err(DocumentError::NegativeOffset.into());
    }
    // Step 2: not inside an event.
    check_not_inside(doc, voice, index, at.offset)?;
    let free = doc.meter_map().is_free(index)?;
    let start = doc.bar_start(at.bar)?.checked_add(at.offset)?;
    // Step 2b (F2.22c2c, precision P3): a caret inside a tuplet writes into it, in its time.
    if let Some(span) = crate::tuplet_input::containing(doc, voice, index, start)? {
        return crate::tuplet_input::overwrite_in_tuplet(tx, new, value, &span);
    }
    let end = start.checked_add(length)?;

    // Step 3: bars at the end, and a caret at the end of the score into the first new one.
    if !free {
        add_bars_until(tx, end)?;
        let bar_length = tx.document().meter_map().bar_length(index)?;
        if at.offset >= bar_length {
            if at.offset > bar_length {
                return Err(DocumentError::StartsPastBarline.into());
            }
            let next = BarIndex::new(
                index
                    .get()
                    .checked_add(1)
                    .ok_or(DocumentError::PastLastBar)?,
            );
            at.bar = tx
                .document()
                .bars()
                .id_at(next)
                .ok_or(DocumentError::PastLastBar)?;
            at.offset = Duration::ZERO;
        }
    }

    // Step 4: what the span overwrites (whole tuplets go, a tuplet cut in part refuses).
    let doomed = overwritten_in(
        tx.document(),
        at.voice,
        None,
        start,
        end,
        free.then_some(index),
    )?;
    delete_doomed(tx, at.voice, &doomed)?;

    // Step 5 (precision M4): the gap of the voice before the caret, in its bar, written with
    // rests, so that a voice entered in the middle of a bar does not start with nothing.
    fill_before(tx, at)?;

    // Step 6: the event.
    enter_event(
        tx,
        &NewEvent {
            at,
            body: new.body.clone(),
        },
    )?;

    // Step 7: the rest of the last bar. In a free bar the event's end is inside its (grown) bar.
    let last = if free {
        BarPosition {
            bar: index,
            offset: at.offset.checked_add(length)?,
        }
    } else {
        locate(tx.document(), end)?
    };
    fill_after(tx, at.voice, last)
}

/// Step 2 of [`overwrite`], shared with [`Command::OverwriteTuplet`](crate::Command::OverwriteTuplet):
/// refuses a caret at `offset` of bar `index` that stands after the start and before the end of a
/// non-grace event of `voice` ([`DocumentError::InsideEvent`]). O(events of the cell).
///
/// # Errors
/// [`DocumentError::InsideEvent`]; the meter map's and the arithmetic's.
pub(crate) fn check_not_inside(
    doc: &Document,
    voice: &Voice,
    index: BarIndex,
    offset: Duration,
) -> Result<(), DocumentError> {
    let bar_length = doc.meter_map().bar_length(index)?;
    for placed in voice.events_at(index) {
        if placed.event().grace().is_some() {
            continue;
        }
        let start = placed.offset();
        let end = start.checked_add(voice.metric_duration(placed.event(), bar_length)?)?;
        if start < offset && offset < end {
            return Err(DocumentError::InsideEvent(placed.event().id()));
        }
    }
    Ok(())
}

/// Fills with rests ([`fill_rests`]) the gap of the voice that ends at the caret `at`, inside its
/// bar: from the end of the voice's last non-grace event before the caret (or from the bar's
/// start, without one) to the caret (F2.22c2a, ADR-0066 precision M4). Nothing when the caret
/// follows an event at once, or stands at the bar's start.
///
/// # Why
/// The caret's stops (SI1) put it at the start of a gap, so in a voice that already has music
/// this rarely does anything. It matters when the caret changes voice and keeps its place
/// (precision M3): the second voice of a bar entered on beat 3 gets rests on beats 1–2, as in
/// MuseScore, and the voice reads as a complete line.
///
/// # Errors
/// The lookups', [`fill_rests`]'.
///
/// # Complexity
/// O(events of the cell) + the rests written.
pub(crate) fn fill_before(tx: &mut Transaction<'_>, at: Placement) -> Result<(), CommandError> {
    if at.offset.is_zero() {
        return Ok(());
    }
    let doc = tx.document();
    let (_, found) = doc
        .voice(at.voice)
        .ok_or(DocumentError::UnknownVoice(at.voice))?;
    let index = doc
        .bars()
        .index_of(at.bar)
        .ok_or(DocumentError::UnknownBar(at.bar))?;
    let bar_length = doc.meter_map().bar_length(index)?;
    // The end of the music before the caret: the latest end of the events that start before it
    // (step 2 already refused a caret inside one, so none ends after the caret).
    let mut from = Duration::ZERO;
    for placed in found.events_at(index) {
        if placed.event().grace().is_some() || placed.offset() >= at.offset {
            continue;
        }
        let end = placed
            .offset()
            .checked_add(found.metric_duration(placed.event(), bar_length)?)?;
        from = from.max(end);
    }
    fill_rests(tx, at.voice, at.bar, from, at.offset)
}

/// Fills with rests ([`fill_rests`]) the space of `voice` from `last` (where an entered or
/// lengthened event now ends) to the voice's next non-grace event in that bar, or to the bar's
/// end: step 7 of [`overwrite`], shared with [`change_duration`]. Nothing when `last` is a
/// barline (offset zero, or the bar's end).
///
/// # Errors
/// The lookups', [`fill_rests`]'.
///
/// # Complexity
/// O(events of the cell) + the rests written.
pub(crate) fn fill_after(
    tx: &mut Transaction<'_>,
    voice: VoiceId,
    last: BarPosition,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let last_bar = doc
        .bars()
        .id_at(last.bar)
        .ok_or(DocumentError::PastLastBar)?;
    let last_length = doc.meter_map().bar_length(last.bar)?;
    if last.offset.is_zero() || last.offset >= last_length {
        return Ok(());
    }
    let (_, found) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
    let next = found
        .events_at(last.bar)
        .iter()
        .filter(|placed| placed.event().grace().is_none() && placed.offset() >= last.offset)
        .map(PlacedEvent::offset)
        .min()
        .unwrap_or(last_length)
        .min(last_length);
    fill_rests(tx, voice, last_bar, last.offset, next)
}

/// Step 3 of [`overwrite`]: adds bars at the end of the score, one `InsertBars` at a time, until
/// `end` is not past its end, and writes a whole-bar rest into each new bar for the first voice of
/// every staff. Nothing when `end` already fits.
///
/// # Errors
/// [`DocumentError::PastLastBar`] past [`MAX_BARS_ADDED`] bars; `InsertBars`' errors.
///
/// # Complexity
/// O(bars added × (`InsertBars` + staves)).
pub(crate) fn add_bars_until(tx: &mut Transaction<'_>, end: Position) -> Result<(), CommandError> {
    for _ in 0..MAX_BARS_ADDED {
        let doc = tx.document();
        let count = u32::try_from(doc.bars().len()).map_err(|_| DocumentError::TooManyBars)?;
        let last = BarIndex::new(count.checked_sub(1).ok_or(DocumentError::NoBarsLeft)?);
        let score_end = doc
            .meter_map()
            .bar_start(last)?
            .checked_add(doc.meter_map().bar_length(last)?)?;
        if end <= score_end {
            return Ok(());
        }
        insert_bars(tx, BarIndex::new(count), 1)?;
        crate::bar_input::rest_bars(tx, BarIndex::new(count), 1)?;
    }
    Err(DocumentError::PastLastBar.into())
}

/// [`overwrite`] for a whole-bar rest: every non-grace event of the voice in the bar is deleted
/// (the tuplets with them; one crossing the barline refuses), then the rest is entered at the
/// bar's start. O(events of the cell).
///
/// # Errors
/// [`DocumentError::OverwritesTuplet`]; the lookups' and the edits'.
fn overwrite_bar(tx: &mut Transaction<'_>, new: &NewEvent) -> Result<(), CommandError> {
    let at = Placement {
        offset: Duration::ZERO,
        ..new.at
    };
    let doc = tx.document();
    let start = doc.bar_start(at.bar)?;
    let index = doc
        .bars()
        .index_of(at.bar)
        .ok_or(DocumentError::UnknownBar(at.bar))?;
    let end = start.checked_add(doc.meter_map().bar_length(index)?)?;
    let doomed = overwritten_in(doc, at.voice, None, start, end, None)?;
    delete_doomed(tx, at.voice, &doomed)?;
    enter_event(
        tx,
        &NewEvent {
            at,
            body: new.body.clone(),
        },
    )
}

// ------------------------------------------------------------------------------------------------
// A new duration (F2.22c1, ADR-0066 precision L2)
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::ChangeDuration`](crate::Command::ChangeDuration): the event `id` takes the
/// written value `value` where it stands, keeping its IDs (so the selection and the screen
/// reader keep following it).
///
/// # How
/// 1. A grace chord, and an event of a free bar (which grows with it, ADR-0026 V5), only take the
///    value ([`EventChange::Value`](crate::EventChange::Value)); a tuplet member changes inside its
///    tuplet, in its time (F2.22c2c, precision P8:
///    [`crate::tuplet_input::change_duration_in_tuplet`]).
/// 2. **Shorter or equal**: the value changes, then the space it freed, up to its old end, is
///    written with rests grouped by the beats ([`fill_rests`], ADR-0066 SI3). A whole-bar rest
///    counts as long as its bar.
/// 3. **Longer**: as [`overwrite`]: bars added at the end of the score until it fits
///    ([`add_bars_until`]), the other non-grace events of the voice starting inside the new span
///    deleted ([`crate::tuplet_input::overwritten_in`]: whole tuplets go, a tuplet cut in part
///    refuses), then the event written again: inside
///    its bar by its new value alone; across barlines as a tie chain whose first part keeps the
///    event's IDs, noteheads and markings ([`crate::rewrite::write_parts`], the meter change's
///    own writing of a split event). Finally the rest of the last bar up to the voice's next
///    event is filled with rests ([`fill_after`]).
///
/// # Errors
/// [`DocumentError::UnknownEvent`], [`DocumentError::OverwritesTuplet`]; the value's, the
/// lookups' and the edits'.
///
/// # Complexity
/// O(events of the cells of the span) + the edits (deletions, the parts, the rests), plus
/// `InsertBars` for each bar added.
pub(crate) fn change_duration(
    tx: &mut Transaction<'_>,
    id: EventId,
    value: NoteValue,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let found = doc.event(id).ok_or(DocumentError::UnknownEvent(id))?;
    let (voice, bar, offset) = (found.voice(), found.bar(), found.offset());
    // Step 1: what only takes the value, and what is refused.
    if found.event().grace().is_some() {
        return change_event(tx, id, EventChange::Value(value));
    }
    let index = doc
        .bars()
        .index_of(bar)
        .ok_or(DocumentError::UnknownBar(bar))?;
    // A tuplet member (F2.22c2c, precision P8): in the tuplet's time, inside the tuplet.
    if let Some(tuplet) = found.event().tuplet() {
        let (_, content) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
        let span = crate::tuplet_input::span_of(doc, content, tuplet, index)?
            .ok_or_else(DocumentError::inconsistent)?;
        return crate::tuplet_input::change_duration_in_tuplet(tx, id, value, &span);
    }
    if doc.meter_map().is_free(index)? {
        return change_event(tx, id, EventChange::Value(value));
    }
    let bar_length = doc.meter_map().bar_length(index)?;
    let (_, content) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
    let old_length = if is_whole_bar_rest(found.event()) {
        bar_length
    } else {
        content.metric_duration(found.event(), bar_length)?
    };
    let new_length = value.length()?;

    // Step 2: shorter or equal, rests over what it frees.
    if new_length <= old_length {
        change_event(tx, id, EventChange::Value(value))?;
        let from = offset.checked_add(new_length)?;
        let to = offset.checked_add(old_length)?;
        return fill_rests(tx, voice, bar, from, to);
    }

    // Step 3: longer, what it now covers is overwritten.
    let start = doc.bar_start(bar)?.checked_add(offset)?;
    let end = start.checked_add(new_length)?;
    add_bars_until(tx, end)?;
    let mut doomed = overwritten_in(tx.document(), voice, None, start, end, None)?;
    doomed.events.retain(|doomed| *doomed != id);
    delete_doomed(tx, voice, &doomed)?;
    if offset.checked_add(new_length)? <= bar_length {
        // Inside its bar: the value alone.
        change_event(tx, id, EventChange::Value(value))?;
    } else {
        // Across barlines: the parts, bar by bar, the first keeping the event's IDs. The event is
        // read again, after the deletions cleared the ties that led into what went.
        let doc = tx.document();
        let event = doc
            .event(id)
            .ok_or(DocumentError::UnknownEvent(id))?
            .event()
            .clone();
        let last = locate(doc, end)?;
        let mut parts: Vec<(BarId, Duration, NoteValue)> = Vec::new();
        let mut at = index;
        let mut from = offset;
        loop {
            let id_here = doc.bars().id_at(at).ok_or(DocumentError::PastLastBar)?;
            let length_here = doc.meter_map().bar_length(at)?;
            let to = if at == last.bar {
                last.offset
            } else {
                length_here
            };
            if to > from {
                push_parts(
                    &mut parts,
                    id_here,
                    from,
                    to.checked_sub(from)?,
                    Rational::ONE,
                )?;
            }
            if at == last.bar {
                break;
            }
            at = BarIndex::new(at.get().checked_add(1).ok_or(DocumentError::PastLastBar)?);
            from = Duration::ZERO;
        }
        write_parts(tx, voice, &event, &parts)?;
    }
    let last = locate(tx.document(), end)?;
    fill_after(tx, voice, last)
}

// ------------------------------------------------------------------------------------------------
// Ties forward (F2.22c1, ADR-0066 precision L4)
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::TieForward`](crate::Command::TieForward): each listed notehead is tied
/// to the notehead of the same (written as concert) pitch in the event of its voice that starts
/// where its chord ends ([`tie_target`]). If none can gain a tie (each is already tied there, or
/// has no such neighbour) the ties of those already tied there are removed instead, so the `+`
/// key toggles. One [`EventChange::Tie`](crate::EventChange::Tie) per notehead changed, all in
/// the command's transaction.
///
/// # Errors
/// [`DocumentError::UnknownNote`]; [`DocumentError::NothingToTie`] when nothing changes; the
/// lookups' and the edits'.
///
/// # Complexity
/// O(n × events of a cell) for n noteheads.
pub(crate) fn tie_forward(tx: &mut Transaction<'_>, notes: &[NoteId]) -> Result<(), CommandError> {
    let doc = tx.document();
    // (event, notehead, its tie now, the notehead it would be tied to), each notehead once.
    let mut found: Vec<(EventId, NoteId, Tie, Option<NoteId>)> = Vec::with_capacity(notes.len());
    for &note in notes {
        if found.iter().any(|(_, n, _, _)| *n == note) {
            continue;
        }
        let (event, head) = doc.note(note).ok_or(DocumentError::UnknownNote(note))?;
        let target = tie_target(doc, event.event().id(), head.pitch())?;
        found.push((event.event().id(), note, head.tie(), target));
    }
    let to_tie: Vec<(EventId, NoteId, NoteId)> = found
        .iter()
        .filter_map(|&(event, note, tie, target)| {
            let target = target?;
            (tie != Tie::To(target)).then_some((event, note, target))
        })
        .collect();
    if !to_tie.is_empty() {
        for (event, note, target) in to_tie {
            change_event(
                tx,
                event,
                EventChange::Tie {
                    note,
                    tie: Tie::To(target),
                },
            )?;
        }
        return Ok(());
    }
    // Nothing to tie: `+` again unties what is tied forward.
    let to_untie: Vec<(EventId, NoteId)> = found
        .iter()
        .filter(|&&(_, _, tie, target)| target.is_some_and(|t| tie == Tie::To(t)))
        .map(|&(event, note, _, _)| (event, note))
        .collect();
    if to_untie.is_empty() {
        return Err(DocumentError::NothingToTie.into());
    }
    for (event, note) in to_untie {
        change_event(
            tx,
            event,
            EventChange::Tie {
                note,
                tie: Tie::None,
            },
        )?;
    }
    Ok(())
}

/// The notehead a notehead of pitch `pitch` in event `event` is tied to by `+`: the notehead of
/// exactly that pitch in the non-grace chord of the same voice that starts where `event` ends
/// (in the next bar when it ends on the barline). `None` at the end of the score, before a rest
/// or a gap, or without that pitch.
///
/// # Errors
/// The lookups'.
///
/// # Complexity
/// O(log m) to locate the end, O(events of the cell) to find the chord.
fn tie_target(
    doc: &Document,
    event: EventId,
    pitch: Pitch,
) -> Result<Option<NoteId>, DocumentError> {
    let found = doc.event(event).ok_or(DocumentError::UnknownEvent(event))?;
    let (_, voice) = doc
        .voice(found.voice())
        .ok_or(DocumentError::UnknownVoice(found.voice()))?;
    let index = doc
        .bars()
        .index_of(found.bar())
        .ok_or(DocumentError::UnknownBar(found.bar()))?;
    let bar_length = doc.meter_map().bar_length(index)?;
    let end = doc
        .bar_start(found.bar())?
        .checked_add(found.offset())?
        .checked_add(voice.metric_duration(found.event(), bar_length)?)?;
    let at = locate(doc, end)?;
    if at.offset >= doc.meter_map().bar_length(at.bar)? {
        // The end of the score: nothing follows.
        return Ok(None);
    }
    Ok(voice
        .events_at(at.bar)
        .iter()
        .filter(|placed| placed.offset() == at.offset && placed.event().grace().is_none())
        .find_map(|placed| placed.event().chord())
        .and_then(|chord| chord.notes().find(|n| n.pitch() == pitch))
        .map(crate::event::Note::id))
}

// ------------------------------------------------------------------------------------------------
// A semitone, an octave (ADR-0066 SI6)
// ------------------------------------------------------------------------------------------------

/// How [`Command::ShiftPitch`](crate::Command::ShiftPitch) moves notes (ADR-0066 SI6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PitchShift {
    /// A semitone up, spelled by the written key (↑).
    SemitoneUp,
    /// A semitone down, spelled by the written key (↓).
    SemitoneDown,
    /// An octave up, same spelling (Primary+↑).
    OctaveUp,
    /// An octave down, same spelling (Primary+↓).
    OctaveDown,
}

/// Executes [`Command::ShiftPitch`](crate::Command::ShiftPitch): every target is computed on the
/// document as it was, from the note's **written** pitch and the written key at its chord, then
/// set with the pitch change of ADR-0026 W2 (a tie chain moves whole). A note that already has its
/// target (another note of its chain moved it) is left alone, so a chain moves once.
///
/// # Errors
/// [`DocumentError::UnknownNote`]; [`DocumentError::Pitch`] beyond a triple sharp or flat, or out
/// of the octaves; the pitch change's.
///
/// # Complexity
/// O(n) targets for n notes, each O(log k) for the key, then the pitch changes (O(chain) each).
pub(crate) fn shift_pitch(
    tx: &mut Transaction<'_>,
    notes: &[NoteId],
    shift: PitchShift,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let mut plan: Vec<(NoteId, Pitch)> = Vec::with_capacity(notes.len());
    for &note in notes {
        let (found, head) = doc.note(note).ok_or(DocumentError::UnknownNote(note))?;
        let (instrument, _) = doc
            .voice(found.voice())
            .ok_or(DocumentError::UnknownVoice(found.voice()))?;
        let written = instrument.written_pitch(head.pitch());
        let key = doc.written_key_at(instrument.id(), found.bar(), found.offset())?;
        let moved = shifted(written, key, shift)?;
        let concert = moved
            .transposed(instrument.transposition())
            .map_err(DocumentError::from)?;
        plan.push((note, concert));
    }
    for (note, pitch) in plan {
        let now = tx
            .document()
            .note(note)
            .map(|(_, head)| head.pitch())
            .ok_or(DocumentError::UnknownNote(note))?;
        if now != pitch {
            change_pitch(tx, note, pitch)?;
        }
    }
    Ok(())
}

/// `written` moved by `shift` in the written key `key` (ADR-0066 SI6). O(7).
///
/// - Octave: the same step and alteration, an octave away.
/// - Semitone, chromatic alteration: the note of the key that sounds the target, if any;
///   otherwise up raises the key's note a semitone below, down lowers the key's note a semitone
///   above. A key note always lies on one side of a chromatic note in a diatonic key; if none
///   does, the note keeps its step and its alteration moves.
/// - Semitone, microtonal alteration: the step stays, the alteration moves by one.
///
/// # Errors
/// [`DocumentError::Pitch`] beyond a triple sharp or flat, or out of the octaves.
fn shifted(written: Pitch, key: KeySignature, shift: PitchShift) -> Result<Pitch, DocumentError> {
    let octave = |delta: i8| -> Result<Pitch, DocumentError> {
        let octave = written
            .octave()
            .checked_add(delta)
            .ok_or(PitchError::OctaveOutOfRange)?;
        Ok(Pitch::new(written.step(), written.alteration(), octave))
    };
    let up = match shift {
        PitchShift::OctaveUp => return octave(1),
        PitchShift::OctaveDown => return octave(-1),
        PitchShift::SemitoneUp => true,
        PitchShift::SemitoneDown => false,
    };
    let delta: i64 = if up { 1 } else { -1 };
    let semitones = written.alteration().semitones();
    if !written.alteration().is_chromatic() {
        // A microtonal note: same step, the alteration one semitone further.
        let moved = semitones.checked_add(Rational::from_integer(delta)?)?;
        return Ok(Pitch::new(
            written.step(),
            Alteration::new(moved)?,
            written.octave(),
        ));
    }
    // The chromatic key number of the written note (C4 = 60), then the target.
    let number = 12 * (i64::from(written.octave()) + 1)
        + written.step().natural_semitones()
        + semitones.numerator();
    let target = number + delta;
    // The key's alteration of a step, in whole semitones (a traditional key is chromatic).
    let in_key = |step: Step| key_alteration(key, step).semitones().numerator();
    // A spelling of `sound` as the key's note of some step, with `extra` semitones on top.
    let spell = |sound: i64, extra: i64| -> Result<Option<Pitch>, DocumentError> {
        for step in Step::ALL {
            let base = step.natural_semitones() + in_key(step);
            let rest = sound - base;
            if rest.rem_euclid(12) == 0 {
                let octave = i8::try_from(rest.div_euclid(12) - 1)
                    .map_err(|_| PitchError::OctaveOutOfRange)?;
                let alteration = Alteration::chromatic(in_key(step) + extra)?;
                return Ok(Some(Pitch::new(step, alteration, octave)));
            }
        }
        Ok(None)
    };
    if let Some(pitch) = spell(target, 0)? {
        return Ok(pitch);
    }
    // Up: the key's note below, raised; down: the key's note above, lowered.
    if let Some(pitch) = spell(target - delta, delta)? {
        return Ok(pitch);
    }
    Ok(Pitch::new(
        written.step(),
        Alteration::chromatic(semitones.numerator() + delta)?,
        written.octave(),
    ))
}
