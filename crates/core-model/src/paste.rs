// SPDX-License-Identifier: GPL-3.0-or-later

//! Writing a [`Fragment`] over the music that is there (SCALETTA F2C.01a, ADR-0070 CP2–CP8, CP10):
//! [`Command::Paste`](crate::Command::Paste).
//!
//! # What gives way (CP4)
//! - A **passage** overwrites its own voice only, as note input does (ADR-0066 SI2).
//! - A **range** starts at a barline and overwrites every voice living on its staves for as long
//!   as the fragment lasts, with the dynamics there, the hairpins wholly inside and the bar-repeat
//!   signs (as [`Command::ClearBars`](crate::Command::ClearBars) takes them away).
//!
//! In both, what **starts** inside the destination goes and the music after it does not move.
//!
//! # Nothing around it changes
//! A pasted dynamic, hairpin or ottava line may meet one that is already there, and two of them
//! cannot stand together. The one there gives way when it lies wholly inside the destination;
//! otherwise it also speaks about the music outside, so it stays and the pasted one is left out.
//! [`Fragment::left_out`] counts those.
//!
//! # The order of the work
//! Everything is **removed** first, then the events are **planned** (where each falls, cut at the
//! barlines, with the IDs of every part) and only then **inserted**: a tie names the notehead it
//! goes to, which may be in another voice and come later, so every ID must exist before the first
//! event is written. Rests, slurs, signs and bar repeats follow, when the events they need are
//! there. A refusal at any point leaves the document as it was: the editor reverts the edits.

use orchestra_core_time::{BarIndex, BarKind, BarPosition, Duration, IrregularBar, Position};

use crate::chain::{PartIds, chain_ids, tie_to_next};
use crate::clear_bars::first_voice;
use crate::command::{barline_parts, chord_from, current, insert_bars, replace_event};
use crate::document::{Document, DocumentError, Placement};
use crate::dynamic::{Dynamic, DynamicPlacement, DynamicScope, Hairpin};
use crate::edit::{Edit, MeterEdit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::event::{Event, EventBody, Note, NoteValue, PlacedEvent, Rest, RestValue, Tie};
use crate::fragment::{
    EventPlace, Fragment, FragmentBody, FragmentChord, FragmentEvent, FragmentKind, FragmentTie,
    FragmentVoice, VoicePlace,
};
use crate::id::{
    BarId, DynamicId, EventId, HairpinId, InstrumentId, NoteId, OttavaId, SlurId, StaffId,
    TupletId, VoiceId,
};
use crate::marking::GraceAttach;
use crate::ottava::Ottava;
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::slur::Slur;
use crate::step_input::{
    Caret, check_not_inside, fill_after, fill_before, fill_rests, locate, staff_voice_for_entry,
    voice_rank,
};
use crate::tuplet_input::{containing, delete_doomed, overwritten_in, span_of, top_below};

/// Where a fragment is pasted (CP2).
///
/// The voice is told by its staff and its rank, not by an ID, because the staff may not have it yet:
/// the paste creates it, as the first note typed in it would (ADR-0066 M2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PastePlace {
    /// The staff. A range puts its first staff here and the others on the staves below.
    pub staff: StaffId,
    /// The voice of the staff, counted from 0. Only for a passage: a range brings all its voices.
    pub rank: usize,
    /// The bar.
    pub bar: BarId,
    /// The distance from the start of the bar. A range starts at the start of the bar whatever this
    /// says, or after the bar if this is its end (the end of the score, where bars are added).
    pub offset: Duration,
}

impl PastePlace {
    /// The place where `caret` stands. `None` for a voice the document does not have.
    ///
    /// # Complexity
    /// O(voices of the instrument).
    #[must_use]
    pub fn at_caret(doc: &Document, caret: &Caret) -> Option<Self> {
        let (_, voice) = doc.voice(caret.voice)?;
        Some(Self {
            staff: voice.home_staff(),
            rank: voice_rank(doc, caret.voice)?,
            bar: caret.bar,
            offset: caret.offset,
        })
    }

    /// Where a paste starts out of note input (ADR-0070 CP2, precision AO1): the **start** of the
    /// selection, not its cursor, which is the last object picked.
    /// - Objects: the earliest of the selected notes, chords and rests, in its voice; of several at the
    ///   same time, the one on the highest staff, then in the first voice. A grace chord stands
    ///   where the event it ornaments does.
    /// - A range: its first bar, on its highest staff.
    ///
    /// `None` when nothing is selected, or only other signs: they name no place in a voice.
    ///
    /// # Complexity
    /// O(objects selected × voices of the instrument + staves of the score).
    #[must_use]
    pub fn at_selection(doc: &Document, selection: &Selection) -> Option<Self> {
        if let Some(range) = selection.range() {
            let (low, _) = range.bars(doc).ok()?;
            return Some(Self {
                staff: *range.staves(doc).ok()?.first()?,
                rank: 0,
                bar: doc.bars().id_at(low)?,
                offset: Duration::ZERO,
            });
        }
        let order = crate::navigate::staves(doc);
        selection
            .objects()
            .iter()
            .filter_map(|object| {
                let found = match *object {
                    Selected::Event(id) => doc.event(id)?,
                    Selected::Note(id) => doc.note(id)?.0,
                    Selected::Object(_) | Selected::Meter(_) => return None,
                };
                let (_, voice) = doc.voice(found.voice())?;
                let place = Self {
                    staff: voice.home_staff(),
                    rank: voice_rank(doc, voice.id())?,
                    bar: found.bar(),
                    offset: found.offset(),
                };
                let staff = order.iter().position(|staff| *staff == place.staff)?;
                let position = doc.event_position(found.event().id()).ok()?;
                Some(((position, staff, place.rank), place))
            })
            .min_by_key(|(key, _)| *key)
            .map(|(_, place)| place)
    }

    /// The place right after the music of `fragment` once it is at this one (ADR-0070 CP10): where a
    /// paste leaves the note-input caret, and where *Repeat selection* puts the copy of a selection
    /// that starts here. At a barline, the start of the bar after it; at the end of the score, the end
    /// of the last bar.
    ///
    /// # Errors
    /// The lookups'; [`DocumentError::PastLastBar`] when the music does not fit before the end of the
    /// score, so it is not there.
    ///
    /// # Complexity
    /// O(bars of the fragment + log m).
    pub fn after(&self, doc: &Document, fragment: &Fragment) -> Result<Self, DocumentError> {
        let end = self
            .start(doc, &fragment.kind)?
            .checked_add(fragment.length()?)?;
        let at = locate(doc, end)?;
        Ok(Self {
            bar: bar_id(doc, at.bar)?,
            offset: at.offset,
            ..*self
        })
    }

    /// The caret at this place; `None` while the staff does not have the voice yet. O(voices of the
    /// instrument).
    #[must_use]
    pub fn caret(&self, doc: &Document) -> Option<Caret> {
        Some(Caret {
            voice: crate::step_input::staff_voice(doc, self.staff, self.rank)?,
            bar: self.bar,
            offset: self.offset,
        })
    }

    /// The music of `fragment` just pasted here, as a selection (ADR-0070 CP10, precision AO3): of a
    /// passage its chords and rests, without the rests that fill the gaps around it and without the
    /// grace chords, which go with their note; of a range the bars it covers, all of the last one
    /// even where the music ends inside it. `None` if it is not there.
    ///
    /// # Complexity
    /// O(events of the bars covered + staves of the score).
    #[must_use]
    pub fn pasted(&self, doc: &Document, fragment: &Fragment) -> Option<Selection> {
        let start = self.start(doc, &fragment.kind).ok()?;
        let end = start.checked_add(fragment.length().ok()?).ok()?;
        let first = locate(doc, start).ok()?.bar;
        let last = end_of(doc, end).ok()?.bar;
        if matches!(fragment.kind, FragmentKind::Range { .. }) {
            let order = crate::navigate::staves(doc);
            let top = order.iter().position(|staff| *staff == self.staff)?;
            let bottom = top.checked_add(fragment.staves.len())?.checked_sub(1)?;
            return Some(Selection::Range(BarRange {
                anchor: BarCell {
                    staff: self.staff,
                    bar: bar_id(doc, first).ok()?,
                },
                focus: BarCell {
                    staff: *order.get(bottom)?,
                    bar: bar_id(doc, last).ok()?,
                },
            }));
        }
        let (_, voice) = doc.voice(self.caret(doc)?.voice)?;
        let mut objects = Vec::new();
        for i in first.get()..=last.get() {
            let index = BarIndex::new(i);
            let bar_start = doc.meter_map().bar_start(index).ok()?;
            for placed in voice.events_at(index) {
                let at = bar_start.checked_add(placed.offset()).ok()?;
                if start <= at && at < end && placed.event().grace().is_none() {
                    objects.push(Selected::Event(placed.event().id()));
                }
            }
        }
        (!objects.is_empty()).then_some(Selection::Objects(objects))
    }

    /// Where music of this `kind` starts when it is pasted here: a passage at the place itself, a range
    /// at the start of the bar, or after the bar if the place is its end (CP2). O(log m).
    ///
    /// # Errors
    /// The lookups'.
    fn start(&self, doc: &Document, kind: &FragmentKind) -> Result<Position, DocumentError> {
        let bar_start = doc.bar_start(self.bar)?;
        let into = match kind {
            FragmentKind::Passage { .. } => self.offset,
            FragmentKind::Range { .. } => {
                let length = doc.meter_map().bar_length(doc.bar_index(self.bar)?)?;
                if self.offset >= length {
                    length
                } else {
                    Duration::ZERO
                }
            }
        };
        Ok(bar_start.checked_add(into)?)
    }
}

/// Where the fragment goes, once the room is made.
struct Destination {
    /// Its first moment.
    start: Position,
    /// Its end (excluded).
    end: Position,
    /// The staff of each staff of the fragment.
    staves: Vec<StaffId>,
    /// The voice of each voice of the fragment, staff by staff.
    voices: Vec<Vec<VoiceId>>,
}

impl Destination {
    /// The document's voice for the fragment's voice at `place`. O(1).
    ///
    /// # Errors
    /// [`DocumentError::BrokenFragment`]: never after [`Fragment::check`].
    fn voice(&self, place: VoicePlace) -> Result<VoiceId, DocumentError> {
        self.voices
            .get(place.staff)
            .and_then(|staff| staff.get(place.voice))
            .copied()
            .ok_or(DocumentError::BrokenFragment)
    }

    /// The document's staff for the fragment's staff at position `staff`. O(1).
    ///
    /// # Errors
    /// As [`Self::voice`].
    fn staff(&self, staff: usize) -> Result<StaffId, DocumentError> {
        self.staves
            .get(staff)
            .copied()
            .ok_or(DocumentError::BrokenFragment)
    }

    /// Whether a sign drawn on `staff` over `from..to` lies wholly inside, so that it may give way.
    /// O(staves).
    fn holds(&self, staff: StaffId, from: Position, to: Position) -> bool {
        self.staves.contains(&staff) && self.start <= from && to <= self.end
    }
}

/// Executes [`Command::Paste`](crate::Command::Paste) (see the module documentation).
///
/// # Errors
/// [`DocumentError::BrokenFragment`]; [`DocumentError::NotEnoughStaves`];
/// [`DocumentError::PasteInFreeBar`]; [`DocumentError::InsideEvent`];
/// [`DocumentError::OverwritesTuplet`]; [`DocumentError::TupletCrossesBarline`];
/// [`DocumentError::BarRepeatLength`] and the other refusals of a bar-repeat sign
/// (`crate::repeat_input`); [`DocumentError::TooManyBars`]; the lookups' and the edits'.
///
/// # Complexity
/// O(events of the cells touched × tuplet depth + the fragment + its signs × those of the target
/// instruments), plus the edits and one `InsertBars` for the bars added.
pub(crate) fn paste(
    tx: &mut Transaction<'_>,
    at: PastePlace,
    fragment: &Fragment,
) -> Result<(), CommandError> {
    fragment.check()?;
    let to = match &fragment.kind {
        FragmentKind::Passage { length } => room_for_passage(tx, at, *length)?,
        FragmentKind::Range { bars } => room_for_range(tx, at, fragment, bars)?,
    };
    let written = write_events(tx, fragment, &to)?;
    match &fragment.kind {
        FragmentKind::Passage { .. } => {
            let voice = to.voice(VoicePlace { staff: 0, voice: 0 })?;
            let start = locate(tx.document(), to.start)?;
            let bar = bar_id(tx.document(), start.bar)?;
            fill_before(tx, Placement::new(voice, bar, start.offset))?;
            let end = locate(tx.document(), to.end)?;
            fill_after(tx, voice, end)?;
        }
        FragmentKind::Range { .. } => rests_of_range(tx, fragment, &to)?,
    }
    write_slurs(tx, fragment, &to, &written)?;
    write_signs(tx, fragment, &to)?;
    write_repeats(tx, fragment, &to)
}

// ------------------------------------------------------------------------------------------------
// Making room
// ------------------------------------------------------------------------------------------------

/// The ID of bar `index`. O(1).
///
/// # Errors
/// [`DocumentError::PastLastBar`].
fn bar_id(doc: &Document, index: BarIndex) -> Result<BarId, DocumentError> {
    doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)
}

/// The last bar that music ending at `end` is in, and where in it the music ends: at a barline, the
/// end of the bar before it, not the start of the next. That is also where a *Nachschlag* of that
/// music stands (ADR-0026 R5). O(log m).
///
/// # Errors
/// As [`locate`].
fn end_of(doc: &Document, end: Position) -> Result<BarPosition, DocumentError> {
    let at = locate(doc, end)?;
    if !at.offset.is_zero() {
        return Ok(at);
    }
    let Some(before) = at.bar.get().checked_sub(1).map(BarIndex::new) else {
        return Ok(at);
    };
    Ok(BarPosition {
        bar: before,
        offset: doc.meter_map().bar_length(before)?,
    })
}

/// Adds bars at the end of the score until `end` is inside it, each with its whole-bar rests, as note
/// input does (ADR-0026 W3). The first one alone, to learn how long the bars after the last one are
/// (the last one may be irregular), then all the others at once: a fragment may hold many bars, and
/// each insertion costs a walk over the score.
///
/// # Errors
/// [`DocumentError::TooManyBars`]; `InsertBars`' errors.
///
/// # Complexity
/// At most three insertions, plus O(bars added × staves).
fn add_bars_until(tx: &mut Transaction<'_>, end: Position) -> Result<(), CommandError> {
    let mut added = false;
    loop {
        let doc = tx.document();
        let count = u32::try_from(doc.bars().len()).map_err(|_| DocumentError::TooManyBars)?;
        let last = BarIndex::new(count.checked_sub(1).ok_or(DocumentError::NoBarsLeft)?);
        let length = doc.meter_map().bar_length(last)?;
        let score_end = doc.meter_map().bar_start(last)?.checked_add(length)?;
        if end <= score_end {
            return Ok(());
        }
        let more = if added {
            let missing = end.checked_duration_since(score_end)?;
            u32::try_from(missing.checked_ratio(length)?.ceil())
                .map_err(|_| DocumentError::TooManyBars)?
        } else {
            1
        };
        added = true;
        insert_bars(tx, BarIndex::new(count), more)?;
        crate::bar_input::rest_bars(tx, BarIndex::new(count), more)?;
    }
}

/// Makes room for a passage of `length` in its voice: the voice created if missing, a free bar
/// lengthened (ADR-0026 V5) or bars added at the end, what starts inside the span deleted.
///
/// # Errors
/// [`DocumentError::InsideEvent`], [`DocumentError::OverwritesTuplet`],
/// [`DocumentError::StartsPastBarline`]; the lookups' and the edits'.
///
/// # Complexity
/// O(events of the cells of the span × depth) + the edits.
fn room_for_passage(
    tx: &mut Transaction<'_>,
    at: PastePlace,
    length: Duration,
) -> Result<Destination, CommandError> {
    let voice_id = staff_voice_for_entry(tx, at.staff, at.rank)?;
    let doc = tx.document();
    let index = doc.bar_index(at.bar)?;
    if at.offset.is_negative() {
        return Err(DocumentError::NegativeOffset.into());
    }
    let bar_length = doc.meter_map().bar_length(index)?;
    if at.offset > bar_length {
        return Err(DocumentError::StartsPastBarline.into());
    }
    let (_, voice) = doc
        .voice(voice_id)
        .ok_or(DocumentError::UnknownVoice(voice_id))?;
    check_not_inside(doc, voice, index, at.offset)?;
    let start = doc.bar_start(at.bar)?.checked_add(at.offset)?;
    // Inside a tuplet that started earlier the passage would cut it. At its very start the passage
    // may cover it whole, which `overwritten_in` decides.
    if let Some(span) = containing(doc, voice, index, start)? {
        let top = top_below(voice, span.tuplet, None).ok_or(DocumentError::inconsistent())?;
        let outer = span_of(doc, voice, top, index)?.ok_or(DocumentError::inconsistent())?;
        if outer.start < start {
            return Err(DocumentError::OverwritesTuplet(top).into());
        }
    }
    let end = start.checked_add(length)?;
    let free = doc.meter_map().is_free(index)?;
    if free {
        let needed = at.offset.checked_add(length)?;
        if needed > bar_length {
            tx.apply(Edit::Meter(MeterEdit::IrregularBar {
                bar: at.bar,
                irregular: Some(IrregularBar {
                    length: needed,
                    kind: BarKind::Free,
                }),
            }))?;
        }
    } else {
        add_bars_until(tx, end)?;
    }
    let only = free.then_some(index);
    let doomed = overwritten_in(tx.document(), voice_id, None, start, end, only)?;
    delete_doomed(tx, voice_id, &doomed)?;
    Ok(Destination {
        start,
        end,
        staves: vec![at.staff],
        voices: vec![vec![voice_id]],
    })
}

/// Makes room for a range of `bars` bars: the staves found, bars added at the end, the bar-repeat
/// signs, the music and the signs of the destination taken away, the voices created.
///
/// # Errors
/// [`DocumentError::NotEnoughStaves`], [`DocumentError::PasteInFreeBar`],
/// [`DocumentError::BarRepeatLength`], [`DocumentError::OverwritesTuplet`]; the lookups' and the
/// edits'.
///
/// # Complexity
/// O(staves of the score + events of the cells × depth + signs of the instruments) + the edits.
fn room_for_range(
    tx: &mut Transaction<'_>,
    at: PastePlace,
    fragment: &Fragment,
    bars: &[Duration],
) -> Result<Destination, CommandError> {
    let doc = tx.document();
    let order = crate::navigate::staves(doc);
    let top = order
        .iter()
        .position(|staff| *staff == at.staff)
        .ok_or(DocumentError::UnknownStaff(at.staff))?;
    let staves: Vec<StaffId> = order
        .into_iter()
        .skip(top)
        .take(fragment.staves.len())
        .collect();
    let (Some(&first_staff), Some(&last_staff)) = (staves.first(), staves.last()) else {
        return Err(DocumentError::BrokenFragment.into());
    };
    if staves.len() < fragment.staves.len() {
        return Err(DocumentError::NotEnoughStaves.into());
    }
    let start = at.start(doc, &fragment.kind)?;
    let end = start.checked_add(fragment.length()?)?;
    add_bars_until(tx, end)?;
    let doc = tx.document();
    let (low, high) = (locate(doc, start)?.bar, end_of(doc, end)?.bar);
    for i in low.get()..=high.get() {
        let index = BarIndex::new(i);
        if doc.meter_map().is_free(index)? {
            return Err(DocumentError::PasteInFreeBar(bar_id(doc, index)?).into());
        }
    }
    if !fragment.repeats.is_empty() {
        same_lengths(doc, low, bars)?;
    }
    cut_repeats(
        tx,
        BarRange {
            anchor: BarCell {
                staff: first_staff,
                bar: bar_id(tx.document(), low)?,
            },
            focus: BarCell {
                staff: last_staff,
                bar: bar_id(tx.document(), high)?,
            },
        },
    )?;
    // Every voice living on the staves, also those the fragment has nothing for.
    let living: Vec<VoiceId> = tx
        .document()
        .instruments()
        .flat_map(crate::document::Instrument::voices)
        .filter(|voice| staves.contains(&voice.home_staff()))
        .map(crate::document::Voice::id)
        .collect();
    for voice in living {
        let doomed = overwritten_in(tx.document(), voice, None, start, end, None)?;
        delete_doomed(tx, voice, &doomed)?;
    }
    let mut to = Destination {
        start,
        end,
        staves,
        voices: Vec::with_capacity(fragment.staves.len()),
    };
    for mark in signs_inside(tx.document(), &to)? {
        tx.apply(Edit::Remove(mark))?;
    }
    for (staff, &target) in fragment.staves.iter().zip(&to.staves) {
        let mut voices = Vec::with_capacity(staff.voices.len());
        for rank in 0..staff.voices.len() {
            voices.push(staff_voice_for_entry(tx, target, rank)?);
        }
        to.voices.push(voices);
    }
    Ok(to)
}

/// Refuses the signs of a range over bars of other lengths than those they come from (CP7): a sign
/// fills whole bars, so it cannot flow over other barlines as notes do. O(bars × log m).
///
/// # Errors
/// [`DocumentError::BarRepeatLength`], naming the first bar that differs.
fn same_lengths(doc: &Document, low: BarIndex, bars: &[Duration]) -> Result<(), DocumentError> {
    for (i, &length) in (low.get()..).zip(bars) {
        let index = BarIndex::new(i);
        if doc.meter_map().bar_length(index)? != length {
            return Err(DocumentError::BarRepeatLength(bar_id(doc, index)?));
        }
    }
    Ok(())
}

/// Takes the bar-repeat signs of `range` away, with those after them in their run (ADR-0066 R8), and
/// writes whole-bar rests in all their bars: those inside the range are overwritten next, those after
/// it stay. Errors and cost of [`crate::clear_bars::clear_bars`] on the signs alone.
fn cut_repeats(tx: &mut Transaction<'_>, range: BarRange) -> Result<(), CommandError> {
    for cut in crate::repeat_input::cuts(tx.document(), range)? {
        crate::clear_bars::cut_with_rests(tx, &cut)?;
    }
    Ok(())
}

/// The dynamics and the hairpins wholly inside the destination of a range, which go with its music
/// (ADR-0066 U6). O(signs of the instruments × staves).
///
/// # Errors
/// The lookups'.
fn signs_inside(doc: &Document, to: &Destination) -> Result<Vec<ObjectRef>, DocumentError> {
    let mut out = Vec::new();
    for instrument in doc.instruments() {
        if !instrument
            .staves()
            .iter()
            .any(|s| to.staves.contains(&s.id()))
        {
            continue;
        }
        for dynamic in instrument.dynamics() {
            let at = doc.point_position(dynamic.at())?;
            // A point at the very end belongs to the music after.
            if at < to.end && to.holds(dynamic.placement().staff, at, at) {
                out.push(ObjectRef::Dynamic(dynamic.id()));
            }
        }
        for hairpin in instrument.hairpins() {
            let from = doc.point_position(hairpin.start())?;
            let until = doc.point_position(hairpin.end())?;
            if to.holds(hairpin.placement().staff, from, until) {
                out.push(ObjectRef::Hairpin(hairpin.id()));
            }
        }
    }
    Ok(out)
}

// ------------------------------------------------------------------------------------------------
// The events
// ------------------------------------------------------------------------------------------------

/// Where one event of the fragment goes.
enum Plan {
    /// A chord, a rest of a written value or a grace chord: its parts, more than one when it crosses
    /// a barline (ADR-0026 V3), and their IDs.
    Parts {
        /// Each part: its bar, its offset and its value.
        parts: Vec<(BarId, Duration, NoteValue)>,
        /// The IDs of each part: the event's and its noteheads'.
        ids: Vec<PartIds>,
    },
    /// A whole-bar rest, written as the destination's bars ask: no ID until then.
    BarRest,
}

/// The first and the last event written for each event of the fragment, by staff, voice and position:
/// where its slurs start and end. `None` for a whole-bar rest's place without a rest (never met).
type Written = Vec<Vec<Vec<Option<(EventId, EventId)>>>>;

/// Writes the events of every voice with their tuplets, ties, stems and graces (see the module
/// documentation for why they are planned first).
///
/// # Errors
/// [`DocumentError::TupletCrossesBarline`]; the lookups' and the edits'.
///
/// # Complexity
/// O(events × (depth + parts × noteheads)) + the edits.
fn write_events(
    tx: &mut Transaction<'_>,
    fragment: &Fragment,
    to: &Destination,
) -> Result<Written, CommandError> {
    let mut plans: Vec<Vec<Vec<Plan>>> = Vec::with_capacity(fragment.staves.len());
    let mut tables: Vec<Vec<Vec<TupletId>>> = Vec::with_capacity(fragment.staves.len());
    for (s, staff) in fragment.staves.iter().enumerate() {
        let mut staff_plans = Vec::with_capacity(staff.voices.len());
        let mut staff_tables = Vec::with_capacity(staff.voices.len());
        for (v, voice) in staff.voices.iter().enumerate() {
            let target = to.voice(VoicePlace { staff: s, voice: v })?;
            staff_tables.push(write_tuplets(tx, voice, target, to)?);
            let mut out = Vec::with_capacity(voice.events.len());
            for event in &voice.events {
                out.push(plan(tx, voice, event, target, to)?);
            }
            staff_plans.push(out);
        }
        plans.push(staff_plans);
        tables.push(staff_tables);
    }
    let mut written: Written = Vec::with_capacity(plans.len());
    for (s, staff) in fragment.staves.iter().enumerate() {
        let mut staff_written = Vec::with_capacity(staff.voices.len());
        for (v, voice) in staff.voices.iter().enumerate() {
            let target = to.voice(VoicePlace { staff: s, voice: v })?;
            let table = tables
                .get(s)
                .and_then(|staff| staff.get(v))
                .ok_or(DocumentError::inconsistent())?;
            let mut out = Vec::with_capacity(voice.events.len());
            for (e, event) in voice.events.iter().enumerate() {
                let plan = plans
                    .get(s)
                    .and_then(|staff| staff.get(v))
                    .and_then(|voice| voice.get(e))
                    .ok_or(DocumentError::inconsistent())?;
                out.push(match plan {
                    Plan::Parts { parts, ids } => {
                        write_parts(tx, event, target, table, (parts, ids), &plans, to)?
                    }
                    Plan::BarRest => write_bar_rest(tx, event, target, to)?,
                });
            }
            staff_written.push(out);
        }
        written.push(staff_written);
    }
    Ok(written)
}

/// Adds the tuplets of a voice, outermost first, and answers their IDs in the table's order. Refused
/// when one would fall across a barline (CP6). O(events × depth + tuplets) + the edits.
///
/// # Errors
/// [`DocumentError::TupletCrossesBarline`]; the lookups' and the edits'.
fn write_tuplets(
    tx: &mut Transaction<'_>,
    voice: &FragmentVoice,
    target: VoiceId,
    to: &Destination,
) -> Result<Vec<TupletId>, CommandError> {
    for (from, until) in voice.tuplet_spans()? {
        let doc = tx.document();
        let first = locate(doc, to.start.checked_add(from)?)?.bar;
        let last = end_of(doc, to.start.checked_add(until)?)?.bar;
        if first != last {
            return Err(DocumentError::TupletCrossesBarline.into());
        }
    }
    let mut ids: Vec<TupletId> = Vec::with_capacity(voice.tuplets.len());
    for tuplet in &voice.tuplets {
        let id = TupletId::from_counter(tx.new_id()?);
        // A parent comes before its children (`Fragment::check`), so its ID is there.
        let parent = match tuplet.parent {
            None => None,
            Some(position) => Some(*ids.get(position).ok_or(DocumentError::BrokenFragment)?),
        };
        tx.apply(Edit::Insert(Object::Tuplet {
            voice: target,
            id,
            tuplet: tuplet.tuplet.with_parent(parent),
        }))?;
        ids.push(id);
    }
    Ok(ids)
}

/// Plans one event: where its parts fall and their IDs (see [`Plan`]). O(log m + parts × noteheads).
///
/// # Errors
/// The lookups'; [`DocumentError::NotWritable`] for a part no value can write.
fn plan(
    tx: &mut Transaction<'_>,
    voice: &FragmentVoice,
    event: &FragmentEvent,
    target: VoiceId,
    to: &Destination,
) -> Result<Plan, CommandError> {
    let (value, noteheads) = match &event.body {
        FragmentBody::Chord(chord) => (chord.value, chord.notes.len()),
        FragmentBody::Rest { value, .. } => (*value, 0),
        FragmentBody::BarRest { .. } => return Ok(Plan::BarRest),
    };
    let doc = tx.document();
    let position = to.start.checked_add(event.at)?;
    // A Nachschlag stands where its event ends, in that event's bar also at a barline.
    let at = match event.grace() {
        Some(grace) if grace.attach == GraceAttach::After => end_of(doc, position)?,
        _ => locate(doc, position)?,
    };
    let bar = bar_id(doc, at.bar)?;
    let end = at.offset.checked_add(voice.duration(event)?)?;
    let bar_length = doc.meter_map().bar_length(at.bar)?;
    let parts = if end <= bar_length {
        vec![(bar, at.offset, value)]
    } else {
        // Never in a tuplet, which does not cross a barline: the values keep their plain lengths.
        let place = Placement::new(target, bar, at.offset);
        let ratio = voice.ratio(event.tuplet())?;
        barline_parts(doc, &place, at.bar, bar_length, end, ratio)?
    };
    let ids = chain_ids(tx, parts.len(), noteheads, &[])?;
    Ok(Plan::Parts { parts, ids })
}

/// Inserts the `parts` of a chord or a rest. The first one keeps what is written on the event and its
/// performance offsets, the others are plain; the noteheads are tied from part to part, and the
/// event's own ties go on from the last (ADR-0026 R5). Answers the first and the last event.
///
/// # Errors
/// The lookups' and the edits'.
///
/// # Complexity
/// O(parts × (noteheads + staves of the instrument)) + the edits.
fn write_parts(
    tx: &mut Transaction<'_>,
    event: &FragmentEvent,
    target: VoiceId,
    tuplets: &[TupletId],
    (parts, ids): (&[(BarId, Duration, NoteValue)], &[PartIds]),
    plans: &[Vec<Vec<Plan>>],
    to: &Destination,
) -> Result<Option<(EventId, EventId)>, CommandError> {
    let tuplet = match event.tuplet() {
        None => None,
        Some(position) => Some(*tuplets.get(position).ok_or(DocumentError::BrokenFragment)?),
    };
    let staff = staff_of(tx.document(), target, event.staff)?;
    for (j, (&(bar, offset, value), (id, notes))) in parts.iter().zip(ids).enumerate() {
        let first = j == 0;
        let body = match &event.body {
            FragmentBody::Chord(chord) => {
                let mut made = Vec::with_capacity(notes.len());
                for (k, (&note, source)) in notes.iter().zip(&chord.notes).enumerate() {
                    let last = own_tie(tx.document(), source.tie, target, plans, to)?;
                    let mut new = Note::new(note, source.pitch);
                    new.set_tie(tie_to_next(ids, j, k, last));
                    if first {
                        new.set_offsets(source.offsets);
                    }
                    made.push(new);
                }
                let mut new = chord_from(value, tuplet, chord.grace, made, None)?;
                if first {
                    write_markings(&mut new, chord);
                }
                EventBody::Chord(new)
            }
            FragmentBody::Rest { fermata, .. } => {
                let fermata = fermata.filter(|_| first);
                EventBody::Rest(Rest::new(RestValue::Value(value), tuplet).with_fermata(fermata))
            }
            // Planned apart.
            FragmentBody::BarRest { .. } => return Err(DocumentError::inconsistent().into()),
        };
        tx.apply(Edit::Insert(Object::Event {
            voice: target,
            bar,
            placed: PlacedEvent::new(offset, Event::new(*id, staff, body)),
            place: None,
        }))?;
        if first && let (Some(direction), FragmentBody::Chord(_)) = (event.stem, &event.body) {
            tx.apply(Edit::Insert(Object::Stem {
                event: *id,
                direction,
            }))?;
        }
    }
    Ok(ids
        .first()
        .zip(ids.last())
        .map(|((first, _), (last, _))| (*first, *last)))
}

/// Puts on `new` what is written on the fragment's `chord`. O(1).
const fn write_markings(new: &mut crate::event::Chord, chord: &FragmentChord) {
    new.set_articulations(chord.articulations);
    new.set_ornament(chord.ornament);
    new.set_arpeggio(chord.arpeggio);
    new.set_fermata(chord.fermata);
}

/// The tie that the fragment gives a notehead of voice `source`, as a tie of the document: to the
/// first part of the chord it goes to. None when that chord is now in another instrument (two staves
/// of a piano pasted on two instruments): a tie joins notes of one player. O(voices).
///
/// # Errors
/// [`DocumentError::BrokenFragment`]; the lookups'.
fn own_tie(
    doc: &Document,
    tie: FragmentTie,
    source: VoiceId,
    plans: &[Vec<Vec<Plan>>],
    to: &Destination,
) -> Result<Tie, DocumentError> {
    let place = match tie {
        FragmentTie::None => return Ok(Tie::None),
        FragmentTie::LetRing => return Ok(Tie::LetRing),
        FragmentTie::To(place) => place,
    };
    let EventPlace { voice, event } = place.event;
    if instrument_of(doc, source)? != instrument_of(doc, to.voice(voice)?)? {
        return Ok(Tie::None);
    }
    let plan = plans
        .get(voice.staff)
        .and_then(|staff| staff.get(voice.voice))
        .and_then(|voice| voice.get(event))
        .ok_or(DocumentError::BrokenFragment)?;
    let note: Option<NoteId> = match plan {
        Plan::Parts { ids, .. } => ids
            .first()
            .and_then(|(_, notes)| notes.get(place.note))
            .copied(),
        Plan::BarRest => None,
    };
    note.map(Tie::To).ok_or(DocumentError::BrokenFragment)
}

/// The instrument playing `voice`. O(1) average.
///
/// # Errors
/// [`DocumentError::UnknownVoice`].
fn instrument_of(doc: &Document, voice: VoiceId) -> Result<InstrumentId, DocumentError> {
    doc.voice(voice)
        .map(|(instrument, _)| instrument.id())
        .ok_or(DocumentError::UnknownVoice(voice))
}

/// The staff `below` staves under the home staff of `voice` (negative: above), or the home staff
/// itself where its instrument has no such staff (CP3). O(staves of the instrument).
///
/// # Errors
/// [`DocumentError::UnknownVoice`].
fn staff_of(doc: &Document, voice: VoiceId, below: i32) -> Result<StaffId, DocumentError> {
    let (instrument, found) = doc.voice(voice).ok_or(DocumentError::UnknownVoice(voice))?;
    let home = found.home_staff();
    let staves = instrument.staves();
    let drawn = staves
        .iter()
        .position(|s| s.id() == home)
        .zip(isize::try_from(below).ok())
        .and_then(|(at, below)| at.checked_add_signed(below))
        .and_then(|at| staves.get(at));
    Ok(drawn.map_or(home, crate::document::Staff::id))
}

/// Writes the silence of a whole-bar rest (CP5): bar by bar of the destination, a whole-bar rest where
/// it fills one, otherwise rests by the beats. Its fermata goes on the first. Answers the first and the
/// last rest written.
///
/// # Errors
/// [`DocumentError::NotWritable`] for a silence no rest can write; the lookups' and the edits'.
///
/// # Complexity
/// O(bars covered × (events of the cell + rests)).
fn write_bar_rest(
    tx: &mut Transaction<'_>,
    event: &FragmentEvent,
    voice: VoiceId,
    to: &Destination,
) -> Result<Option<(EventId, EventId)>, CommandError> {
    let FragmentBody::BarRest { length, fermata } = &event.body else {
        return Err(DocumentError::inconsistent().into());
    };
    let mut at = to.start.checked_add(event.at)?;
    let end = at.checked_add(*length)?;
    let mut ends: Option<(EventId, EventId)> = None;
    while at < end {
        let doc = tx.document();
        let here = locate(doc, at)?;
        let bar = bar_id(doc, here.bar)?;
        let bar_start = doc.bar_start(bar)?;
        let bar_end = bar_start.checked_add(doc.meter_map().bar_length(here.bar)?)?;
        let until = end.min(bar_end);
        let limit = until.checked_duration_since(bar_start)?;
        fill_rests(tx, voice, bar, here.offset, limit)?;
        // The rests just written: nothing else starts in this stretch.
        for placed in tx.document().events(voice, bar)? {
            let inside = here.offset <= placed.offset() && placed.offset() < limit;
            if inside && placed.event().grace().is_none() {
                let id = placed.event().id();
                ends = Some(ends.map_or((id, id), |(first, _)| (first, id)));
            }
        }
        at = until;
    }
    if let (Some(fermata), Some((first, _))) = (fermata, ends) {
        let (voice, bar, mut placed) = current(tx.document(), first)?;
        placed.event_mut().set_fermata(Some(*fermata));
        replace_event(tx, voice, bar, placed)?;
    }
    Ok(ends)
}

// ------------------------------------------------------------------------------------------------
// The rests of a range
// ------------------------------------------------------------------------------------------------

/// The rests that complete the voices of a pasted range (CP4, CP5). The **first voice** of each staff
/// always says something, so its gaps are written with rests, but for the bars under a repeat sign.
/// The other voices keep the gaps they had where they were copied; only where their music reached the
/// fragment's end in the middle of a bar is the silence up to what follows written.
///
/// # Errors
/// The lookups' and the edits'.
///
/// # Complexity
/// O(staves × events of the destination's bars) + the rests.
fn rests_of_range(
    tx: &mut Transaction<'_>,
    fragment: &Fragment,
    to: &Destination,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let low = locate(doc, to.start)?.bar;
    let last = end_of(doc, to.end)?;
    for (s, &staff) in to.staves.iter().enumerate() {
        let Some(voice) = first_voice(tx.document(), staff) else {
            continue;
        };
        for (n, i) in (low.get()..=last.bar.get()).enumerate() {
            let signed = fragment
                .repeats
                .iter()
                .any(|r| r.staff == s && r.first <= n && n < r.first.saturating_add(r.count));
            if signed {
                continue;
            }
            let index = BarIndex::new(i);
            let limit = (index == last.bar).then_some(last.offset);
            fill_gaps(tx, voice, index, limit)?;
        }
    }
    let end = locate(tx.document(), to.end)?;
    for (s, staff) in fragment.staves.iter().enumerate() {
        for (v, voice) in staff.voices.iter().enumerate().skip(1) {
            let reached = match voice.events.iter().rfind(|e| e.grace().is_none()) {
                Some(event) => event.at.checked_add(voice.duration(event)?)?,
                None => continue,
            };
            if to.start.checked_add(reached)? == to.end {
                fill_after(tx, to.voice(VoicePlace { staff: s, voice: v })?, end)?;
            }
        }
    }
    Ok(())
}

/// Writes with rests the gaps of `voice` in bar `index` that start no later than `limit` (the
/// fragment's end; `None` for a bar it fills): a gap further on was there before. One that no rest can
/// write (beside a tuplet left incomplete where it was copied) stays a gap, as it was.
///
/// # Errors
/// The lookups' and the edits'.
///
/// # Complexity
/// O(events of the cell) per gap + the rests.
fn fill_gaps(
    tx: &mut Transaction<'_>,
    voice_id: VoiceId,
    index: BarIndex,
    limit: Option<Duration>,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let bar = bar_id(doc, index)?;
    let bar_length = doc.meter_map().bar_length(index)?;
    let (_, voice) = doc
        .voice(voice_id)
        .ok_or(DocumentError::UnknownVoice(voice_id))?;
    let mut gaps: Vec<(Duration, Duration)> = Vec::new();
    let mut reached = Duration::ZERO;
    for placed in voice.events_at(index) {
        if placed.event().grace().is_some() {
            continue;
        }
        if reached < placed.offset() {
            gaps.push((reached, placed.offset()));
        }
        let end = placed
            .offset()
            .checked_add(voice.metric_duration(placed.event(), bar_length)?)?;
        reached = reached.max(end);
    }
    if reached < bar_length {
        gaps.push((reached, bar_length));
    }
    for (from, until) in gaps {
        if limit.is_some_and(|limit| from > limit) {
            continue;
        }
        match fill_rests(tx, voice_id, bar, from, until) {
            // Known before the first rest is written, so nothing is left half done.
            Ok(()) | Err(CommandError::Document(DocumentError::NotWritable)) => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// Slurs, signs, bar repeats
// ------------------------------------------------------------------------------------------------

/// Writes the slurs: from the first part of the event they start on to the last part of the one they
/// end on (ADR-0026 R5). One whose ends are now in two instruments is left out, as a tie is.
/// O(slurs) + the edits.
///
/// # Errors
/// The lookups' and the edits'.
fn write_slurs(
    tx: &mut Transaction<'_>,
    fragment: &Fragment,
    to: &Destination,
    written: &Written,
) -> Result<(), CommandError> {
    let ends = |place: EventPlace| {
        written
            .get(place.voice.staff)
            .and_then(|staff| staff.get(place.voice.voice))
            .and_then(|voice| voice.get(place.event))
            .copied()
            .flatten()
    };
    for slur in &fragment.slurs {
        let doc = tx.document();
        let instrument = instrument_of(doc, to.voice(slur.start.voice)?)?;
        if instrument != instrument_of(doc, to.voice(slur.end.voice)?)? {
            continue;
        }
        let (Some((start, _)), Some((_, end))) = (ends(slur.start), ends(slur.end)) else {
            continue;
        };
        let id = SlurId::from_counter(tx.new_id()?);
        tx.apply(Edit::Insert(Object::Slur {
            instrument,
            slur: Slur::new(id, start, end, slur.placement),
        }))?;
    }
    Ok(())
}

/// What stands where a sign is to be pasted.
#[derive(Default)]
struct InTheWay {
    /// The signs it cannot stand with that give way.
    go: Vec<ObjectRef>,
    /// Whether one of them stays, so that the pasted sign is left out.
    stays: bool,
}

impl InTheWay {
    /// Notes the sign `mark`, which gives way only when `may_go`. O(1).
    fn meet(&mut self, mark: ObjectRef, may_go: bool) {
        if may_go {
            self.go.push(mark);
        } else {
            self.stays = true;
        }
    }
}

/// Writes the dynamics, the hairpins and the ottava lines, each in the place of those it cannot stand
/// with, or not at all (see the module documentation). A sign pasted a moment ago never gives way:
/// two staves of two instruments pasted on a piano may bring two dynamics for the one player, and
/// the upper one is kept.
///
/// # Errors
/// The lookups' and the edits'.
///
/// # Complexity
/// O(signs of the fragment × signs of the target instruments) + the edits.
fn write_signs(
    tx: &mut Transaction<'_>,
    fragment: &Fragment,
    to: &Destination,
) -> Result<(), CommandError> {
    let mut pasted: Vec<ObjectRef> = Vec::new();
    for dynamic in &fragment.dynamics {
        let Some((instrument, placement)) =
            sign_place(tx.document(), dynamic.staff, dynamic.voice, to)?
        else {
            continue;
        };
        let doc = tx.document();
        let at = to.start.checked_add(dynamic.at)?;
        let mut way = InTheWay::default();
        for other in owner(doc, instrument)?.dynamics() {
            if other.placement().scope == placement.scope && doc.point_position(other.at())? == at {
                let name = ObjectRef::Dynamic(other.id());
                let inside = to.holds(other.placement().staff, at, at);
                way.meet(name, inside && !pasted.contains(&name));
            }
        }
        if way.stays {
            continue;
        }
        let point = point_at(doc, at)?;
        let id = DynamicId::from_counter(tx.new_id()?);
        pasted.push(ObjectRef::Dynamic(id));
        let dynamic = Dynamic::new(id, point, placement, dynamic.mark.clone());
        put(
            tx,
            way.go,
            Object::Dynamic {
                instrument,
                dynamic,
            },
        )?;
    }
    for hairpin in &fragment.hairpins {
        let Some((instrument, placement)) =
            sign_place(tx.document(), hairpin.staff, hairpin.voice, to)?
        else {
            continue;
        };
        let doc = tx.document();
        let from = to.start.checked_add(hairpin.start)?;
        let until = to.start.checked_add(hairpin.end)?;
        let mut way = InTheWay::default();
        for other in owner(doc, instrument)?.hairpins() {
            let (a, b) = (
                doc.point_position(other.start())?,
                doc.point_position(other.end())?,
            );
            if other.placement().scope == placement.scope && a < until && from < b {
                let name = ObjectRef::Hairpin(other.id());
                let inside = to.holds(other.placement().staff, a, b);
                way.meet(name, inside && !pasted.contains(&name));
            }
        }
        if way.stays {
            continue;
        }
        let (start, end) = (point_at(doc, from)?, point_at(doc, until)?);
        let id = HairpinId::from_counter(tx.new_id()?);
        pasted.push(ObjectRef::Hairpin(id));
        let hairpin = Hairpin::new(id, start, end, placement, hairpin.shape);
        put(
            tx,
            way.go,
            Object::Hairpin {
                instrument,
                hairpin,
            },
        )?;
    }
    for ottava in &fragment.ottavas {
        let doc = tx.document();
        let staff = to.staff(ottava.staff)?;
        let (instrument, _) = doc.staff(staff).ok_or(DocumentError::UnknownStaff(staff))?;
        let from = to.start.checked_add(ottava.start)?;
        let until = to.start.checked_add(ottava.end)?;
        let mut way = InTheWay::default();
        for other in instrument.ottavas().iter().filter(|o| o.staff() == staff) {
            let (a, b) = (
                doc.point_position(other.start())?,
                doc.point_position(other.end())?,
            );
            if a < until && from < b {
                let name = ObjectRef::Ottava(other.id());
                way.meet(name, to.holds(staff, a, b) && !pasted.contains(&name));
            }
        }
        if way.stays {
            continue;
        }
        let (start, end) = (point_at(doc, from)?, point_at(doc, until)?);
        let id = OttavaId::from_counter(tx.new_id()?);
        pasted.push(ObjectRef::Ottava(id));
        let line = Ottava::new(id, start, end, staff, ottava.kind);
        put(tx, way.go, Object::Ottava(line))?;
    }
    Ok(())
}

/// Removes `go`, then inserts `sign`. O(go) edits.
///
/// # Errors
/// The edits'.
fn put(tx: &mut Transaction<'_>, go: Vec<ObjectRef>, sign: Object) -> Result<(), CommandError> {
    for name in go {
        tx.apply(Edit::Remove(name))?;
    }
    tx.apply(Edit::Insert(sign))
}

/// The instrument and the placement of a dynamic or a hairpin of the fragment: on its staff, for the
/// whole instrument or for the one voice at `voice`. `None` when that voice is now in another
/// instrument than the staff: the sign has nobody to speak to, and is left out. O(voices).
///
/// # Errors
/// [`DocumentError::BrokenFragment`]; the lookups'.
fn sign_place(
    doc: &Document,
    staff: usize,
    voice: Option<VoicePlace>,
    to: &Destination,
) -> Result<Option<(InstrumentId, DynamicPlacement)>, DocumentError> {
    let staff = to.staff(staff)?;
    let (instrument, _) = doc.staff(staff).ok_or(DocumentError::UnknownStaff(staff))?;
    let instrument = instrument.id();
    let scope = match voice {
        None => DynamicScope::Instrument,
        Some(place) => {
            let voice = to.voice(place)?;
            if instrument_of(doc, voice)? != instrument {
                return Ok(None);
            }
            DynamicScope::Voice(voice)
        }
    };
    Ok(Some((instrument, DynamicPlacement { scope, staff })))
}

/// The instrument `id`. O(tracks).
///
/// # Errors
/// [`DocumentError::UnknownInstrument`].
fn owner(doc: &Document, id: InstrumentId) -> Result<&crate::document::Instrument, DocumentError> {
    doc.instrument(id)
        .ok_or(DocumentError::UnknownInstrument(id))
}

/// The point of the score at `position`: at a barline, the start of the bar after it, but at the end
/// of the score. O(log m).
///
/// # Errors
/// As [`locate`].
fn point_at(doc: &Document, position: Position) -> Result<crate::marks::ScorePoint, DocumentError> {
    let at = locate(doc, position)?;
    Ok(crate::marks::ScorePoint::new(
        bar_id(doc, at.bar)?,
        at.offset,
    ))
}

/// Puts the bar-repeat signs of a range (CP7), by the rules of
/// [`Command::RepeatBars`](crate::Command::RepeatBars): a sign beside others of its kind joins their
/// run. The bars are empty: nothing was written in them. O(signs × bar repeats of the staff).
///
/// # Errors
/// Those of [`crate::repeat_input::put_signs`].
fn write_repeats(
    tx: &mut Transaction<'_>,
    fragment: &Fragment,
    to: &Destination,
) -> Result<(), CommandError> {
    for repeat in &fragment.repeats {
        let staff = to.staff(repeat.staff)?;
        let low = locate(tx.document(), to.start)?.bar.get();
        let size = |n: usize| u32::try_from(n).map_err(|_| DocumentError::TooManyBars);
        let first = low.saturating_add(size(repeat.first)?);
        let last = first.saturating_add(size(repeat.count)?).saturating_sub(1);
        crate::repeat_input::put_signs(
            tx,
            staff,
            BarIndex::new(first),
            BarIndex::new(last),
            repeat.span,
        )?;
    }
    Ok(())
}
