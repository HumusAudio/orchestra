// SPDX-License-Identifier: GPL-3.0-or-later

//! A piece of music outside every document (SCALETTA F2C.01a, ADR-0070 CP1, CP3, CP10): what
//! *Copy* takes and [`Command::Paste`](crate::Command::Paste) writes (module `crate::paste`).
//!
//! # A value without IDs
//! A [`Fragment`] names nothing of the document it came from. Its events are told by their
//! **place** inside it (staff, voice, position in the voice's list), its tuplets by their position in
//! their voice's table, its staves by their order. So it stays valid whatever happens to that
//! document, it can be pasted many times and into another project, and it can never be mistaken
//! for the objects it was copied from: what is pasted gets new IDs (ADR-0022 §1).
//!
//! Every time in it is a [`Duration`] counted from the fragment's start, as an exact fraction. It
//! holds no barlines: the music flows over those of its destination (CP5). Only a range keeps the
//! lengths of the bars it came from, which the bar-repeat signs need (CP7).
//!
//! # Two kinds (CP1)
//! - a **passage**: a run of events of one voice, each starting where the one before ends;
//! - a **range**: whole bars of one or more staves, with every voice living on them.
//!
//! # Plain data, checked when it is used
//! The fields are public, because `orchestra-io` will write a fragment as text and build one from a
//! text that may come from anywhere (CP11). Nothing is assumed of a fragment for having this type:
//! the crate's `check` verifies its structure before a paste changes anything, and the rules of
//! the document (ties, slurs, overlaps) are verified on the result like those of every command.
//!
//! # Graces
//! A grace chord stands in the list next to the event it ornaments: before it if it is played
//! before (`Before`), right after it if it is a *Nachschlag* (`After`). That order, and not a link,
//! says whose it is, as in the document (ADR-0024 §5).

use orchestra_core_time::{BarIndex, Duration, Position, Rational};

use crate::bar_repeat::BarRepeatSpan;
use crate::change::ChangeSet;
use crate::command::graces_of;
use crate::document::{Document, DocumentError, EventRef, Voice};
use crate::dynamic::{DynamicMark, DynamicScope, HairpinShape};
use crate::edit::ObjectRef;
use crate::event::{EventBody, MAX_TUPLET_DEPTH, NoteValue, PlacedEvent, RestValue, Tie, Tuplet};
use crate::id::{BarId, EventId, IdMap, IdSet, NoteId, StaffId, TupletId};
use crate::marking::{
    Arpeggio, ArticulationSet, Fermata, Grace, GraceAttach, Ornament, PerformanceOffsets,
};
use crate::ottava::OttavaKind;
use crate::pitch::Pitch;
use crate::selection::{BarRange, Selected, Selection};
use crate::slur::SlurPlacement;
use crate::stem::StemDirection;
use crate::tuplet_input::{span_of, top_below};

// ------------------------------------------------------------------------------------------------
// The value
// ------------------------------------------------------------------------------------------------

/// A piece of music outside every document (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fragment {
    /// A passage or a range, with its length.
    pub kind: FragmentKind,
    /// The staves, top to bottom; exactly one for a passage.
    pub staves: Vec<FragmentStaff>,
    /// The slurs with both ends in the fragment.
    pub slurs: Vec<FragmentSlur>,
    /// The dynamics, by time.
    pub dynamics: Vec<FragmentDynamic>,
    /// The hairpins that start and end in the fragment.
    pub hairpins: Vec<FragmentHairpin>,
    /// The ottava lines that start and end in the fragment.
    pub ottavas: Vec<FragmentOttava>,
    /// The bar-repeat signs (only in a range).
    pub repeats: Vec<FragmentRepeat>,
}

/// What kind of selection the fragment came from, which decides how it is pasted (CP2, CP4).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FragmentKind {
    /// A run of events of one voice: pasted into one voice, from the caret.
    Passage {
        /// How long the run lasts.
        length: Duration,
    },
    /// Whole bars: pasted from the start of a bar, over every voice of the staves.
    Range {
        /// The length of each bar.
        bars: Vec<Duration>,
    },
}

/// One staff of a fragment: its voices by rank (the first one is voice 1 of the staff). A voice
/// without music between two that have some is an empty entry.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FragmentStaff {
    /// The voices whose home is this staff.
    pub voices: Vec<FragmentVoice>,
}

/// The music of one voice.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FragmentVoice {
    /// The events in score order, each grace chord beside the event it ornaments.
    pub events: Vec<FragmentEvent>,
    /// The tuplets, every one after the tuplet it is nested in.
    pub tuplets: Vec<FragmentTuplet>,
}

/// A tuplet of a voice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentTuplet {
    /// The ratio, the unit and the look. Its own `parent` link is always `None`: a link is an ID.
    pub tuplet: Tuplet,
    /// The position in the same table of the tuplet this one is nested in, lower than its own.
    pub parent: Option<usize>,
}

/// A chord or a rest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FragmentEvent {
    /// When it starts, from the fragment's start.
    pub at: Duration,
    /// How many staves below its voice's home staff it is drawn (negative: above): 0 but for
    /// cross-staff notation.
    pub staff: i32,
    /// The stem direction the user forced, if any (ADR-0067).
    pub stem: Option<StemDirection>,
    /// What it is.
    pub body: FragmentBody,
}

/// What an event of a fragment is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FragmentBody {
    /// A chord, or a single note, or a grace chord.
    Chord(FragmentChord),
    /// A rest of a written value.
    Rest {
        /// The value.
        value: NoteValue,
        /// The position of its innermost tuplet in the voice's table.
        tuplet: Option<usize>,
        /// The fermata over it.
        fermata: Option<Fermata>,
    },
    /// A whole-bar rest. It has no written value, so it carries the length of the bar it filled:
    /// in another meter that silence is written differently (CP5).
    BarRest {
        /// How long it lasted.
        length: Duration,
        /// The fermata over it.
        fermata: Option<Fermata>,
    },
}

/// A chord of a fragment, with everything written on it (CP3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FragmentChord {
    /// The written value.
    pub value: NoteValue,
    /// The position of its innermost tuplet in the voice's table; `None` for a grace chord.
    pub tuplet: Option<usize>,
    /// `Some` for a grace chord.
    pub grace: Option<Grace>,
    /// The articulations.
    pub articulations: ArticulationSet,
    /// The ornament.
    pub ornament: Option<Ornament>,
    /// The fermata.
    pub fermata: Option<Fermata>,
    /// The arpeggio sign.
    pub arpeggio: Option<Arpeggio>,
    /// The noteheads, lowest first; never empty.
    pub notes: Vec<FragmentNote>,
}

/// One notehead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentNote {
    /// The pitch at **concert pitch**, as spelled: between transposing instruments the sound stays
    /// (CP8).
    pub pitch: Pitch,
    /// The tie that starts from it.
    pub tie: FragmentTie,
    /// How its performance departs from the written intent (ADR-0024 §10).
    pub offsets: PerformanceOffsets,
}

/// The tie of a notehead ([`Tie`], with a place instead of an ID).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FragmentTie {
    /// Not tied, or tied to a note that was not copied.
    None,
    /// Tied to this notehead.
    To(NotePlace),
    /// A laissez-vibrer tie.
    LetRing,
}

/// A voice of the fragment, by its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoicePlace {
    /// The position of its home staff.
    pub staff: usize,
    /// Its rank on that staff.
    pub voice: usize,
}

/// An event of the fragment, by its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EventPlace {
    /// Its voice.
    pub voice: VoicePlace,
    /// Its position among the voice's events.
    pub event: usize,
}

/// A notehead of the fragment, by its place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotePlace {
    /// Its chord.
    pub event: EventPlace,
    /// Its position among the chord's noteheads, the lowest being 0.
    pub note: usize,
}

/// A slur between two events of the fragment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentSlur {
    /// The event it starts on.
    pub start: EventPlace,
    /// The event it ends on.
    pub end: EventPlace,
    /// The side the user chose, if any.
    pub placement: SlurPlacement,
}

/// A dynamic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FragmentDynamic {
    /// When it stands, from the fragment's start.
    pub at: Duration,
    /// The position of the staff it is drawn on.
    pub staff: usize,
    /// The one voice it applies to, or `None` for the whole instrument.
    pub voice: Option<VoicePlace>,
    /// What it says.
    pub mark: DynamicMark,
}

/// A hairpin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentHairpin {
    /// When it starts.
    pub start: Duration,
    /// When it ends (excluded).
    pub end: Duration,
    /// The position of the staff it is drawn on.
    pub staff: usize,
    /// The one voice it applies to, or `None` for the whole instrument.
    pub voice: Option<VoicePlace>,
    /// Its direction and look.
    pub shape: HairpinShape,
}

/// An ottava line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentOttava {
    /// When it starts.
    pub start: Duration,
    /// When it ends (excluded).
    pub end: Duration,
    /// The position of its staff.
    pub staff: usize,
    /// How many octaves, and which way.
    pub kind: OttavaKind,
}

/// A run of bar-repeat signs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FragmentRepeat {
    /// The position of its staff.
    pub staff: usize,
    /// The position of the first bar under a sign.
    pub first: usize,
    /// How many bars, a positive multiple of the span's.
    pub count: usize,
    /// The sign.
    pub span: BarRepeatSpan,
}

impl FragmentEvent {
    /// The grace of the event: `Some` only for a grace chord. O(1).
    #[must_use]
    pub const fn grace(&self) -> Option<Grace> {
        match &self.body {
            FragmentBody::Chord(chord) => chord.grace,
            FragmentBody::Rest { .. } | FragmentBody::BarRest { .. } => None,
        }
    }

    /// The position of its innermost tuplet in the voice's table. O(1).
    #[must_use]
    pub const fn tuplet(&self) -> Option<usize> {
        match &self.body {
            FragmentBody::Chord(chord) => chord.tuplet,
            FragmentBody::Rest { tuplet, .. } => *tuplet,
            FragmentBody::BarRest { .. } => None,
        }
    }
}

impl FragmentVoice {
    /// The product of the ratios of the tuplet at position `tuplet` and of those it is nested in
    /// (1 outside every tuplet): how much a written value lasts there. O(depth).
    ///
    /// # Errors
    /// [`DocumentError::BrokenFragment`] for a position the table lacks or a nesting deeper than
    /// [`MAX_TUPLET_DEPTH`] (so a loop of links ends too); the arithmetic's.
    pub(crate) fn ratio(&self, tuplet: Option<usize>) -> Result<Rational, DocumentError> {
        let mut ratio = Rational::ONE;
        let mut next = tuplet;
        for _ in 0..MAX_TUPLET_DEPTH {
            let Some(position) = next else {
                return Ok(ratio);
            };
            let found = self
                .tuplets
                .get(position)
                .ok_or(DocumentError::BrokenFragment)?;
            ratio = ratio.checked_mul(found.tuplet.ratio()?)?;
            next = found.parent;
        }
        match next {
            None => Ok(ratio),
            Some(_) => Err(DocumentError::BrokenFragment),
        }
    }

    /// How long `event` lasts: its written value in the time of its tuplets, zero for a grace
    /// chord, the bar it filled for a whole-bar rest. O(depth).
    ///
    /// # Errors
    /// As [`Self::ratio`].
    pub(crate) fn duration(&self, event: &FragmentEvent) -> Result<Duration, DocumentError> {
        let value = match &event.body {
            FragmentBody::Chord(chord) if chord.grace.is_some() => return Ok(Duration::ZERO),
            FragmentBody::Chord(chord) => chord.value,
            FragmentBody::Rest { value, .. } => *value,
            FragmentBody::BarRest { length, .. } => return Ok(*length),
        };
        Ok(value.length()?.checked_mul(self.ratio(event.tuplet())?)?)
    }

    /// The outermost tuplet of `event`, by its position. O(depth).
    ///
    /// # Errors
    /// As [`Self::ratio`].
    fn top(&self, event: &FragmentEvent) -> Result<Option<usize>, DocumentError> {
        let Some(mut position) = event.tuplet() else {
            return Ok(None);
        };
        for _ in 0..MAX_TUPLET_DEPTH {
            let found = self
                .tuplets
                .get(position)
                .ok_or(DocumentError::BrokenFragment)?;
            match found.parent {
                None => return Ok(Some(position)),
                Some(parent) => position = parent,
            }
        }
        Err(DocumentError::BrokenFragment)
    }

    /// The span of each outermost tuplet, from its first member for its whole length, in score
    /// order: what must not fall across a barline (CP6). O(events × depth).
    ///
    /// # Errors
    /// As [`Self::ratio`].
    pub(crate) fn tuplet_spans(&self) -> Result<Vec<(Duration, Duration)>, DocumentError> {
        let mut seen = vec![false; self.tuplets.len()];
        let mut out = Vec::new();
        for event in &self.events {
            let Some(top) = self.top(event)? else {
                continue;
            };
            let (Some(met), Some(found)) = (seen.get_mut(top), self.tuplets.get(top)) else {
                return Err(DocumentError::BrokenFragment);
            };
            if !std::mem::replace(met, true) {
                out.push((event.at, event.at.checked_add(found.tuplet.total()?)?));
            }
        }
        Ok(out)
    }
}

impl Fragment {
    /// How long the fragment lasts. O(bars).
    ///
    /// # Errors
    /// The arithmetic's (absurd lengths only).
    pub fn length(&self) -> Result<Duration, DocumentError> {
        match &self.kind {
            FragmentKind::Passage { length } => Ok(*length),
            FragmentKind::Range { bars } => {
                let mut total = Duration::ZERO;
                for bar in bars {
                    total = total.checked_add(*bar)?;
                }
                Ok(total)
            }
        }
    }

    /// How many signs beside the notes it holds: dynamics, hairpins and ottava lines. A paste may
    /// leave some out (CP4): [`Self::left_out`]. O(1).
    #[must_use]
    pub const fn signs(&self) -> usize {
        // Three lengths of lists in memory: their sum cannot overflow.
        self.dynamics
            .len()
            .saturating_add(self.hairpins.len())
            .saturating_add(self.ottavas.len())
    }

    /// How many of its [signs](Self::signs) the paste that made `change` left out, because one that
    /// reaches out of the destination was in the way (CP4). O(objects inserted).
    #[must_use]
    pub fn left_out(&self, change: &ChangeSet) -> usize {
        let pasted = change
            .inserted()
            .iter()
            .filter(|object| {
                matches!(
                    object,
                    ObjectRef::Dynamic(_) | ObjectRef::Hairpin(_) | ObjectRef::Ottava(_)
                )
            })
            .count();
        self.signs().saturating_sub(pasted)
    }

    /// How many bars a range holds; `None` for a passage. O(1).
    #[must_use]
    pub const fn bars(&self) -> Option<usize> {
        match &self.kind {
            FragmentKind::Passage { .. } => None,
            FragmentKind::Range { bars } => Some(bars.len()),
        }
    }

    /// How many chords and rests it holds, in every voice, without the grace chords. O(events).
    #[must_use]
    pub fn events(&self) -> usize {
        self.staves
            .iter()
            .flat_map(|staff| &staff.voices)
            .flat_map(|voice| &voice.events)
            .filter(|event| event.grace().is_none())
            .count()
    }

    /// The voice at `place`, if the fragment has it. O(1).
    #[must_use]
    pub fn voice(&self, place: VoicePlace) -> Option<&FragmentVoice> {
        self.staves.get(place.staff)?.voices.get(place.voice)
    }
}

// ------------------------------------------------------------------------------------------------
// The structure checked
// ------------------------------------------------------------------------------------------------

impl Fragment {
    /// Checks what every fragment made by [`Fragment::copy`] is by construction, and one read from a
    /// text may not be (CP10): places that exist, times inside the fragment and in order, graces
    /// beside their event, a passage without gaps.
    ///
    /// It does not check what the document's own rules say of the result (a tie between two
    /// pitches, overlapping hairpins): those are verified after the paste, as for every command.
    ///
    /// # Errors
    /// [`DocumentError::BrokenFragment`]; the arithmetic's.
    ///
    /// # Complexity
    /// O(everything in the fragment × tuplet depth).
    pub(crate) fn check(&self) -> Result<(), DocumentError> {
        let broken = Err(DocumentError::BrokenFragment);
        let length = self.length()?;
        if !length.is_positive() {
            return broken;
        }
        match &self.kind {
            FragmentKind::Passage { .. } => {
                let one_voice = matches!(self.staves.as_slice(),
                    [staff] if matches!(staff.voices.as_slice(), [_]));
                if !one_voice || !self.repeats.is_empty() {
                    return broken;
                }
            }
            FragmentKind::Range { bars } => {
                if self.staves.is_empty() || bars.iter().any(|bar| !bar.is_positive()) {
                    return broken;
                }
                for repeat in &self.repeats {
                    let span = usize::try_from(repeat.span.bars()).unwrap_or(usize::MAX);
                    let whole = repeat.count.checked_rem(span) == Some(0) && repeat.count > 0;
                    let end = repeat.first.checked_add(repeat.count);
                    if !whole || end.is_none_or(|end| end > bars.len()) {
                        return broken;
                    }
                }
            }
        }
        let passage = matches!(self.kind, FragmentKind::Passage { .. });
        for voice in self.staves.iter().flat_map(|staff| &staff.voices) {
            check_voice(voice, length, passage)?;
        }
        self.check_places(length)
    }

    /// The part of [`Self::check`] about the places named by ties, slurs and signs, and the times of
    /// the signs. O(noteheads + slurs + signs).
    fn check_places(&self, length: Duration) -> Result<(), DocumentError> {
        let event = |place: EventPlace| self.voice(place.voice)?.events.get(place.event);
        let notes = self
            .staves
            .iter()
            .flat_map(|staff| &staff.voices)
            .flat_map(|voice| &voice.events)
            .filter_map(|event| match &event.body {
                FragmentBody::Chord(chord) => Some(&chord.notes),
                FragmentBody::Rest { .. } | FragmentBody::BarRest { .. } => None,
            })
            .flatten();
        for note in notes {
            if let FragmentTie::To(target) = note.tie {
                let found = event(target.event).and_then(|e| match &e.body {
                    FragmentBody::Chord(chord) => chord.notes.get(target.note),
                    FragmentBody::Rest { .. } | FragmentBody::BarRest { .. } => None,
                });
                if found.is_none() {
                    return Err(DocumentError::BrokenFragment);
                }
            }
        }
        let slurs = self
            .slurs
            .iter()
            .all(|slur| event(slur.start).is_some() && event(slur.end).is_some());
        // A sign: its staff, its voice, and a time from the start to the end, not backwards.
        let sign = |staff: usize, voice: Option<VoicePlace>, start: Duration, end: Duration| {
            staff < self.staves.len()
                && voice.is_none_or(|place| self.voice(place).is_some())
                && !start.is_negative()
                && start < end
                && end <= length
        };
        let dynamics = self.dynamics.iter().all(|d| {
            // A point: it stands before the end.
            sign(d.staff, d.voice, d.at, length)
        });
        let hairpins = self
            .hairpins
            .iter()
            .all(|h| sign(h.staff, h.voice, h.start, h.end));
        let ottavas = self
            .ottavas
            .iter()
            .all(|o| sign(o.staff, None, o.start, o.end));
        let repeats = self.repeats.iter().all(|r| r.staff < self.staves.len());
        if slurs && dynamics && hairpins && ottavas && repeats {
            Ok(())
        } else {
            Err(DocumentError::BrokenFragment)
        }
    }
}

/// The part of [`Fragment::check`] about one voice: tuplets after their parents, events in order
/// inside `length` without overlaps (without gaps either in a `passage`), graces beside the event
/// they ornament. O(events × depth).
///
/// # Errors
/// [`DocumentError::BrokenFragment`]; the arithmetic's.
fn check_voice(
    voice: &FragmentVoice,
    length: Duration,
    passage: bool,
) -> Result<(), DocumentError> {
    let broken = Err(DocumentError::BrokenFragment);
    for (position, tuplet) in voice.tuplets.iter().enumerate() {
        if tuplet.parent.is_some_and(|parent| parent >= position)
            || tuplet.tuplet.parent().is_some()
        {
            return broken;
        }
        // Refuses a nesting too deep.
        voice.ratio(Some(position))?;
    }
    // Where the music so far ends, whether a main event was met (an `After` grace needs one), and
    // the `Before` graces waiting for theirs.
    let mut reached = Duration::ZERO;
    let mut any = false;
    let mut waiting: Option<Duration> = None;
    for event in &voice.events {
        if let FragmentBody::Chord(chord) = &event.body
            && (chord.notes.is_empty() || (chord.grace.is_some() && chord.tuplet.is_some()))
        {
            return broken;
        }
        match event.grace() {
            Some(grace) if grace.attach == GraceAttach::After => {
                if !any || waiting.is_some() || event.at != reached {
                    return broken;
                }
            }
            Some(_) => {
                if event.at < reached || waiting.is_some_and(|at| at != event.at) {
                    return broken;
                }
                waiting = Some(event.at);
            }
            None => {
                let duration = voice.duration(event)?;
                let gap = event.at > reached;
                if event.at < reached
                    || (passage && gap)
                    || waiting.is_some_and(|at| at != event.at)
                    || !duration.is_positive()
                {
                    return broken;
                }
                waiting = None;
                any = true;
                reached = event.at.checked_add(duration)?;
            }
        }
    }
    // Every tuplet inside the fragment, also one whose last members are missing.
    let tuplets_fit = voice.tuplet_spans()?.iter().all(|&(_, end)| end <= length);
    if waiting.is_some() || reached > length || (passage && reached != length) || !tuplets_fit {
        return broken;
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// Copying
// ------------------------------------------------------------------------------------------------

impl Fragment {
    /// The fragment that *Copy* takes from `selection` (CP1, CP3).
    ///
    /// # Errors
    /// - [`DocumentError::NothingToCopy`]: no chord, note, rest or bar is selected (nothing at all,
    ///   only other signs, or only grace notes);
    /// - [`DocumentError::NotAPassage`]: the selected events are in several voices or do not follow
    ///   one another;
    /// - [`DocumentError::CopyPartOfTuplet`], [`DocumentError::CopyPartOfBarRepeat`]: a part of one;
    /// - [`DocumentError::CopyOverfullBar`]: a bar with more music than it can hold;
    /// - the lookups' and the arithmetic's.
    ///
    /// # Complexity
    /// O(e × (events of a bar + depth) + signs of the instruments touched) for the e events copied.
    pub fn copy(doc: &Document, selection: &Selection) -> Result<Self, DocumentError> {
        match selection {
            Selection::None => Err(DocumentError::NothingToCopy),
            Selection::Range(range) => copy_range(doc, *range),
            Selection::Objects(objects) => copy_passage(doc, objects),
        }
    }
}

/// A copy being made: the fragment so far and where each copied object went.
struct Copier<'a> {
    /// The document copied from.
    doc: &'a Document,
    /// Where the fragment starts in the document.
    start: Position,
    /// Where it ends (excluded).
    end: Position,
    /// What is copied so far.
    fragment: Fragment,
    /// The copied events, in the order they were copied.
    order: Vec<EventId>,
    /// The place of each.
    events: IdMap<EventId, EventPlace>,
    /// The place of each copied notehead.
    notes: IdMap<NoteId, NotePlace>,
    /// The ties to resolve when every note has its place: from a notehead to another.
    ties: Vec<(NotePlace, NoteId)>,
}

impl<'a> Copier<'a> {
    /// A copy of `start..end` with nothing in it yet. O(1).
    fn new(doc: &'a Document, start: Position, end: Position, kind: FragmentKind) -> Self {
        Self {
            doc,
            start,
            end,
            fragment: Fragment {
                kind,
                staves: Vec::new(),
                slurs: Vec::new(),
                dynamics: Vec::new(),
                hairpins: Vec::new(),
                ottavas: Vec::new(),
                repeats: Vec::new(),
            },
            order: Vec::new(),
            events: IdMap::default(),
            notes: IdMap::default(),
            ties: Vec::new(),
        }
    }

    /// A position of the document as a time of the fragment. O(1).
    fn time(&self, position: Position) -> Result<Duration, DocumentError> {
        Ok(position.checked_duration_since(self.start)?)
    }

    /// Copies `events` of `voice`, given in score order, each with the bar holding it, as the voice
    /// at `place`. With `only`, just those noteheads of each chord.
    ///
    /// # Errors
    /// [`DocumentError::CopyPartOfTuplet`], [`DocumentError::CopyOverfullBar`]; the lookups'.
    ///
    /// # Complexity
    /// O(events × depth), plus a span per outermost tuplet.
    fn voice(
        &mut self,
        voice: &Voice,
        place: VoicePlace,
        events: &[(BarIndex, &PlacedEvent)],
        only: Option<&IdSet<NoteId>>,
    ) -> Result<FragmentVoice, DocumentError> {
        let doc = self.doc;
        let mut out = FragmentVoice::default();
        let mut tuplets: IdMap<TupletId, usize> = IdMap::default();
        let staves = doc
            .voice(voice.id())
            .map(|(instrument, _)| instrument.staves())
            .ok_or(DocumentError::UnknownVoice(voice.id()))?;
        let order = |staff: StaffId| staves.iter().position(|s| s.id() == staff);
        let home = order(voice.home_staff()).and_then(|s| i32::try_from(s).ok());
        for &(index, placed) in events {
            let event = placed.event();
            let bar = doc.bars().id_at(index).ok_or(DocumentError::PastLastBar)?;
            let bar_length = doc.meter_map().bar_length(index)?;
            let last = placed
                .offset()
                .checked_add(voice.metric_duration(event, bar_length)?)?;
            if last > bar_length {
                return Err(DocumentError::CopyOverfullBar(bar));
            }
            let tuplet = match event.tuplet() {
                None => None,
                Some(id) => Some(self.tuplet(voice, id, index, &mut tuplets, &mut out.tuplets)?),
            };
            let here = EventPlace {
                voice: place,
                event: out.events.len(),
            };
            let body = match event.body() {
                EventBody::Rest(rest) => match rest.value() {
                    RestValue::WholeBar => FragmentBody::BarRest {
                        length: bar_length,
                        fermata: rest.fermata(),
                    },
                    RestValue::Value(value) => FragmentBody::Rest {
                        value,
                        tuplet,
                        fermata: rest.fermata(),
                    },
                },
                EventBody::Chord(chord) => {
                    let mut notes = Vec::with_capacity(chord.len());
                    for note in chord.notes() {
                        if only.is_some_and(|only| !only.contains(&note.id())) {
                            continue;
                        }
                        let at = NotePlace {
                            event: here,
                            note: notes.len(),
                        };
                        self.notes.insert(note.id(), at);
                        let tie = match note.tie() {
                            Tie::LetRing => FragmentTie::LetRing,
                            Tie::None => FragmentTie::None,
                            Tie::To(target) => {
                                self.ties.push((at, target));
                                FragmentTie::None
                            }
                        };
                        notes.push(FragmentNote {
                            pitch: note.pitch(),
                            tie,
                            offsets: note.offsets(),
                        });
                    }
                    FragmentBody::Chord(FragmentChord {
                        value: chord.value(),
                        tuplet,
                        grace: chord.grace(),
                        articulations: chord.articulations(),
                        ornament: chord.ornament(),
                        fermata: chord.fermata(),
                        arpeggio: chord.arpeggio(),
                        notes,
                    })
                }
            };
            let drawn = order(event.staff()).and_then(|s| i32::try_from(s).ok());
            let staff = match (drawn, home) {
                (Some(drawn), Some(home)) => drawn.saturating_sub(home),
                // A staff outside the instrument: never in a valid document.
                _ => return Err(DocumentError::inconsistent()),
            };
            self.events.insert(event.id(), here);
            self.order.push(event.id());
            out.events.push(FragmentEvent {
                at: self.time(doc.bar_start(bar)?.checked_add(placed.offset())?)?,
                staff,
                stem: doc.stem(event.id()),
                body,
            });
        }
        Ok(out)
    }

    /// The position in `table` of the tuplet `id`, added with those it is nested in (outermost first)
    /// when it is not there yet. An outermost tuplet reaching out of the fragment is refused: a part
    /// of it means nothing alone (CP6).
    ///
    /// # Errors
    /// [`DocumentError::CopyPartOfTuplet`]; the lookups'.
    ///
    /// # Complexity
    /// O(depth), plus one span for a new outermost tuplet.
    fn tuplet(
        &self,
        voice: &Voice,
        id: TupletId,
        index: BarIndex,
        known: &mut IdMap<TupletId, usize>,
        table: &mut Vec<FragmentTuplet>,
    ) -> Result<usize, DocumentError> {
        if let Some(&position) = known.get(&id) {
            return Ok(position);
        }
        let top = top_below(voice, id, None).ok_or(DocumentError::inconsistent())?;
        if !known.contains_key(&top) {
            let span = span_of(self.doc, voice, top, index)?.ok_or(DocumentError::inconsistent())?;
            if span.start < self.start || span.end > self.end {
                return Err(DocumentError::CopyPartOfTuplet(top));
            }
        }
        // From the tuplet up to the first one already in the table, then added in reverse.
        let mut chain: Vec<(TupletId, Tuplet)> = Vec::new();
        let mut next = Some(id);
        while let Some(t) = next.filter(|t| !known.contains_key(t)) {
            let found = *voice.tuplet(t).ok_or(DocumentError::UnknownTuplet(t))?;
            chain.push((t, found));
            next = found.parent();
        }
        let mut position = next.and_then(|t| known.get(&t).copied());
        for (t, found) in chain.into_iter().rev() {
            table.push(FragmentTuplet {
                tuplet: found.with_parent(None),
                parent: position,
            });
            let here = table.len().saturating_sub(1);
            known.insert(t, here);
            position = Some(here);
        }
        position.ok_or(DocumentError::inconsistent())
    }

    /// The ties between copied notes and the slurs between copied events (CP3): those with one end
    /// outside are dropped. Called once every voice is copied. O(ties + slurs of the events).
    fn links(&mut self) {
        for (from, target) in std::mem::take(&mut self.ties) {
            let Some(&to) = self.notes.get(&target) else {
                continue;
            };
            let EventPlace { voice, event } = from.event;
            let chord = self
                .fragment
                .staves
                .get_mut(voice.staff)
                .and_then(|staff| staff.voices.get_mut(voice.voice))
                .and_then(|voice| voice.events.get_mut(event));
            if let Some(FragmentEvent {
                body: FragmentBody::Chord(chord),
                ..
            }) = chord
                && let Some(note) = chord.notes.get_mut(from.note)
            {
                note.tie = FragmentTie::To(to);
            }
        }
        for &id in &self.order {
            for &slur in self.doc.slurs_at(id) {
                let Some((_, slur)) = self.doc.slur(slur) else {
                    continue;
                };
                // Met at both of its ends: taken at the first.
                if slur.start() != id {
                    continue;
                }
                if let (Some(&start), Some(&end)) =
                    (self.events.get(&id), self.events.get(&slur.end()))
                {
                    self.fragment.slurs.push(FragmentSlur {
                        start,
                        end,
                        placement: slur.placement(),
                    });
                }
            }
        }
    }

    /// The dynamics, and the hairpins and ottava lines wholly inside, drawn on `staves` (the
    /// fragment's, in order; CP3). `voice_at` says where a voice they apply to alone is in the
    /// fragment; a sign of a voice that was not copied is left.
    ///
    /// # Errors
    /// The lookups'.
    ///
    /// # Complexity
    /// O(signs of the instruments × staves).
    fn signs(
        &mut self,
        staves: &[StaffId],
        voice_at: impl Fn(crate::id::VoiceId) -> Option<VoicePlace>,
    ) -> Result<(), DocumentError> {
        let doc = self.doc;
        let place = |staff: StaffId| staves.iter().position(|s| *s == staff);
        // `None`: not copied. `Some(None)`: the whole instrument.
        let scope = |scope: DynamicScope| match scope {
            DynamicScope::Instrument => Some(None),
            DynamicScope::Voice(voice) => voice_at(voice).map(Some),
        };
        for instrument in doc.instruments() {
            if !instrument.staves().iter().any(|s| staves.contains(&s.id())) {
                continue;
            }
            for dynamic in instrument.dynamics() {
                let at = doc.point_position(dynamic.at())?;
                let placement = dynamic.placement();
                if let (Some(staff), Some(voice)) = (place(placement.staff), scope(placement.scope))
                    && self.start <= at
                    && at < self.end
                {
                    self.fragment.dynamics.push(FragmentDynamic {
                        at: self.time(at)?,
                        staff,
                        voice,
                        mark: dynamic.mark().clone(),
                    });
                }
            }
            for hairpin in instrument.hairpins() {
                let start = doc.point_position(hairpin.start())?;
                let end = doc.point_position(hairpin.end())?;
                let placement = hairpin.placement();
                if let (Some(staff), Some(voice)) = (place(placement.staff), scope(placement.scope))
                    && self.start <= start
                    && end <= self.end
                {
                    self.fragment.hairpins.push(FragmentHairpin {
                        start: self.time(start)?,
                        end: self.time(end)?,
                        staff,
                        voice,
                        shape: hairpin.shape(),
                    });
                }
            }
            for ottava in instrument.ottavas() {
                let start = doc.point_position(ottava.start())?;
                let end = doc.point_position(ottava.end())?;
                if let Some(staff) = place(ottava.staff())
                    && self.start <= start
                    && end <= self.end
                {
                    self.fragment.ottavas.push(FragmentOttava {
                        start: self.time(start)?,
                        end: self.time(end)?,
                        staff,
                        kind: ottava.kind(),
                    });
                }
            }
        }
        Ok(())
    }
}

/// [`Fragment::copy`] of a range of bars: every voice living on its staves, and the bar repeats.
///
/// # Errors
/// [`DocumentError::CopyPartOfBarRepeat`]; those of [`Copier::voice`].
///
/// # Complexity
/// O(events of the range × depth + signs and bar repeats of its instruments).
fn copy_range(doc: &Document, range: BarRange) -> Result<Fragment, DocumentError> {
    let staves = range.staves(doc)?;
    let (low, high) = range.bars(doc)?;
    let mut bars = Vec::new();
    let start = doc.meter_map().bar_start(low)?;
    let mut end = start;
    for i in low.get()..=high.get() {
        let length = doc.meter_map().bar_length(BarIndex::new(i))?;
        end = end.checked_add(length)?;
        bars.push(length);
    }
    let mut copier = Copier::new(doc, start, end, FragmentKind::Range { bars });
    let mut places: IdMap<crate::id::VoiceId, VoicePlace> = IdMap::default();
    for (s, &staff) in staves.iter().enumerate() {
        let (instrument, _) = doc.staff(staff).ok_or(DocumentError::UnknownStaff(staff))?;
        let mut out = FragmentStaff::default();
        let living = instrument
            .voices()
            .iter()
            .filter(|voice| voice.home_staff() == staff);
        for (rank, voice) in living.enumerate() {
            let place = VoicePlace {
                staff: s,
                voice: rank,
            };
            let events: Vec<(BarIndex, &PlacedEvent)> = (low.get()..=high.get())
                .map(BarIndex::new)
                .flat_map(|index| voice.events_at(index).iter().map(move |p| (index, p)))
                .collect();
            out.voices.push(copier.voice(voice, place, &events, None)?);
            places.insert(voice.id(), place);
        }
        copier.fragment.staves.push(out);
        for repeat in instrument
            .bar_repeats()
            .iter()
            .filter(|r| r.staff() == staff)
        {
            let (_, first, last) = repeat.covered(doc.bars());
            let from = first.max(low.get());
            let to = last.min(high.get().saturating_add(1));
            if from >= to {
                continue;
            }
            // Whole signs only: both cuts must fall between two of them.
            let span = repeat.span().bars();
            let whole = |bar: u32| bar.saturating_sub(first).checked_rem(span) == Some(0);
            if !whole(from) || !whole(to) {
                return Err(DocumentError::CopyPartOfBarRepeat(repeat.id()));
            }
            let size = |n: u32| usize::try_from(n).map_err(|_| DocumentError::TooManyBars);
            copier.fragment.repeats.push(FragmentRepeat {
                staff: s,
                first: size(from.saturating_sub(low.get()))?,
                count: size(to.saturating_sub(from))?,
                span: repeat.span(),
            });
        }
    }
    copier.links();
    copier.signs(&staves, |voice| places.get(&voice).copied())?;
    let mut fragment = copier.fragment;
    // The voices after the last one that says something here, a note or a sign of its own, would
    // only be created empty where they are pasted.
    for (s, staff) in fragment.staves.iter_mut().enumerate() {
        let named = fragment
            .dynamics
            .iter()
            .filter_map(|d| d.voice)
            .chain(fragment.hairpins.iter().filter_map(|h| h.voice))
            .filter(|place| place.staff == s)
            .map(|place| place.voice.saturating_add(1))
            .max()
            .unwrap_or(0);
        while staff.voices.len() > named && staff.voices.last().is_some_and(|v| v.events.is_empty())
        {
            staff.voices.pop();
        }
    }
    Ok(fragment)
}

/// [`Fragment::copy`] of selected objects: the events they name, which must be a run of one voice
/// (CP1). A notehead selected alone copies its chord with the selected noteheads only; a grace chord
/// goes with the event it ornaments, whether it is selected or not.
///
/// # Errors
/// [`DocumentError::NothingToCopy`], [`DocumentError::NotAPassage`]; those of [`Copier::voice`].
///
/// # Complexity
/// O(n log n + n × events of a bar) for n objects.
fn copy_passage(doc: &Document, objects: &[Selected]) -> Result<Fragment, DocumentError> {
    // The selected events, each once, and which of them are selected whole.
    let mut chosen: IdMap<EventId, bool> = IdMap::default();
    let mut notes: IdSet<NoteId> = IdSet::default();
    for object in objects {
        match *object {
            Selected::Event(id) => {
                chosen.insert(id, true);
            }
            Selected::Note(id) => {
                let (event, _) = doc.note(id).ok_or(DocumentError::UnknownNote(id))?;
                chosen.entry(event.event().id()).or_insert(false);
                notes.insert(id);
            }
            Selected::Object(_) | Selected::Meter(_) => {}
        }
    }
    let mut mains: Vec<(Position, Position, EventRef<'_>)> = Vec::new();
    for (&id, &whole) in &chosen {
        let found = doc.event(id).ok_or(DocumentError::UnknownEvent(id))?;
        if found.event().grace().is_some() {
            continue;
        }
        if whole && let Some(chord) = found.event().chord() {
            notes.extend(chord.notes().map(crate::event::Note::id));
        }
        let start = doc.event_position(id)?;
        mains.push((start, start.checked_add(doc.metric_duration(id)?)?, found));
    }
    // By time, then by ID: two events at one time are in two voices and refused below, whichever
    // comes first (the map's own order must not show).
    mains.sort_by_key(|(start, _, found)| (*start, found.event().id()));
    let (Some(&(start, _, first)), Some(&(_, end, _))) = (mains.first(), mains.last()) else {
        return Err(DocumentError::NothingToCopy);
    };
    let one_voice = mains
        .iter()
        .all(|(_, _, found)| found.voice() == first.voice());
    let in_a_row = mains
        .iter()
        .zip(mains.iter().skip(1))
        .all(|((_, end, _), (next, _, _))| end == next);
    let (_, voice) = doc
        .voice(first.voice())
        .ok_or(DocumentError::UnknownVoice(first.voice()))?;
    // An event past its barline overlaps the next bar's in time: say that, rather than "not a run".
    for (_, _, found) in &mains {
        let index = doc.bar_index(found.bar())?;
        let bar_length = doc.meter_map().bar_length(index)?;
        let last = found
            .offset()
            .checked_add(voice.metric_duration(found.event(), bar_length)?)?;
        if found.voice() == first.voice() && last > bar_length {
            return Err(DocumentError::CopyOverfullBar(found.bar()));
        }
    }
    if !one_voice || !in_a_row {
        return Err(DocumentError::NotAPassage);
    }
    // Every event with its graces, in the order its bar holds them.
    let mut taken: IdSet<EventId> = IdSet::default();
    let mut bars: Vec<BarId> = Vec::new();
    for (_, _, found) in &mains {
        let id = found.event().id();
        taken.insert(id);
        for grace in graces_of(doc, id)? {
            if let Some(chord) = doc.event(grace).and_then(|e| e.event().chord()) {
                notes.extend(chord.notes().map(crate::event::Note::id));
            }
            taken.insert(grace);
        }
        if bars.last() != Some(&found.bar()) {
            bars.push(found.bar());
        }
    }
    let mut events: Vec<(BarIndex, &PlacedEvent)> = Vec::new();
    for bar in bars {
        let index = doc.bar_index(bar)?;
        events.extend(
            voice
                .events_at(index)
                .iter()
                .filter(|placed| taken.contains(&placed.event().id()))
                .map(|placed| (index, placed)),
        );
    }
    let length = end.checked_duration_since(start)?;
    let mut copier = Copier::new(doc, start, end, FragmentKind::Passage { length });
    let place = VoicePlace { staff: 0, voice: 0 };
    let copied = copier.voice(voice, place, &events, Some(&notes))?;
    copier.fragment.staves.push(FragmentStaff {
        voices: vec![copied],
    });
    copier.links();
    copier.signs(&[voice.home_staff()], |id| {
        (id == voice.id()).then_some(place)
    })?;
    Ok(copier.fragment)
}
