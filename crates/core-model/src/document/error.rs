// SPDX-License-Identifier: GPL-3.0-or-later

//! [`DocumentError`]: why building, querying or editing the document failed. A sub-module of
//! `document` only to keep that file readable; everything here is re-exported by it.

use std::error::Error;
use std::fmt;
use std::hash::Hash;
use std::panic::Location;

use orchestra_core_time::{MeterMapError, RationalError, TempoMapError};

use crate::bar_repeat::BarRepeatSpan;
use crate::edit::ObjectRef;
use crate::event::{MAX_TUPLET_DEPTH, NoteValueError};
use crate::form::MAX_PLAYS;
use crate::id::{
    BarId, BarRepeatId, EventId, InstrumentId, MarkerId, NoteId, SlurId, StaffId, TrackId,
    TupletId, VoiceId,
};
use crate::pitch::PitchError;
use crate::validate::Violation;

use super::{MAX_STAVES_PER_INSTRUMENT, MAX_VOICES_PER_INSTRUMENT};

/// Why building or querying the document failed.
///
/// The `Display` texts are English and meant for developers; the interface maps each variant to a
/// Fluent key, like every other user-visible text (CLAUDE.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DocumentError {
    /// The document's ID counter has handed out every `u64` value (ADR-0022 §1). Unreachable in
    /// practice; reported rather than wrapping around, which would reuse IDs.
    IdsExhausted,
    /// An instrument was requested with no staves: every instrument has at least one.
    NoStaves,
    /// An instrument was requested with more than [`MAX_STAVES_PER_INSTRUMENT`] staves.
    TooManyStaves,
    /// A voice would be the instrument's voice number [`MAX_VOICES_PER_INSTRUMENT`] + 1.
    TooManyVoices,
    /// The document already has the most bars a [`BarIndex`] can address (2³² − 1, the last index
    /// being 2³² − 2 so that the count itself fits in a `u32`).
    TooManyBars,
    /// The document already has [`MAX_TRACKS`] tracks.
    TooManyTracks,
    /// A saved ID is 0, which is never an ID (loading a saved document, ADR-0029 S4).
    ZeroId,
    /// This raw ID names two objects of a saved document: IDs are unique across every kind of
    /// object (ADR-0022 §1).
    DuplicateId(u64),
    /// This raw ID of a saved document was never handed out by its counter: it is not below the
    /// counter's next value, so a later object would receive it again (ADR-0022 §1).
    IdNotIssued(u64),
    /// A saved document lists its objects in an order the document would not keep (a chunk's
    /// events, a chord's noteheads, a list of marks): loading never reorders silently, so that a
    /// re-save gives back the same file (ADR-0029 S3, S8).
    NotCanonical,
    /// No staff of the document has this ID.
    UnknownStaff(StaffId),
    /// No bar of the document has this ID.
    UnknownBar(BarId),
    /// No voice of the document has this ID.
    UnknownVoice(VoiceId),
    /// No instrument of the document has this ID.
    UnknownInstrument(InstrumentId),
    /// No event of the document has this ID.
    UnknownEvent(EventId),
    /// No notehead of the document has this ID.
    UnknownNote(NoteId),
    /// The voice has no tuplet with this ID.
    UnknownTuplet(TupletId),
    /// No slur of the document has this ID.
    UnknownSlur(SlurId),
    /// An event's staff belongs to another instrument than its voice (ADR-0022 §2), or a
    /// dynamic's or hairpin's staff to another instrument than the dynamic.
    StaffOfAnotherInstrument(StaffId),
    /// The voice of a dynamic's or hairpin's scope belongs to another instrument (ADR-0024 §8).
    VoiceOfAnotherInstrument(VoiceId),
    /// An offset before the start of its bar: offsets are ≥ 0 (ADR-0022 §4).
    NegativeOffset,
    /// A chord was requested without any notehead.
    EmptyChord,
    /// A whole-bar rest was put in a tuplet (ADR-0024 §2).
    WholeBarRestInTuplet,
    /// A grace chord was put in a tuplet (ADR-0024 §5: graces are never tuplet members).
    GraceInTuplet,
    /// A marking that only a chord can carry (articulations, ornament, arpeggio) was set on a
    /// rest.
    NotAChord(EventId),
    /// A tuplet would be nested deeper than [`MAX_TUPLET_DEPTH`] (ADR-0024 C3).
    TupletTooDeep,
    /// A notehead was tied to itself.
    TieToItself,
    /// A slur was requested from an event to the same event.
    SlurToItself,
    /// S found no two notes to join (F2.22f2, ADR-0066 precision AB7): the last note of a voice, a
    /// range with fewer than two notes in every voice, or an end that is no later note.
    NoNoteToSlur,
    /// A clef, key or tempo change was put where one already is (or where the initial clef, key
    /// or tempo is), or a dynamic where one of the same scope already is.
    DuplicateMark,
    /// A free text (a dynamic, a tempo mark) is empty or only white space.
    EmptyText,
    /// A tempo mark has neither text nor tempo change: it would print and play nothing.
    EmptyTempoMark,
    /// The initial tempo mark does not set a tempo at once: some tempo must be in force from the
    /// very start (ADR-0024 §11, E1).
    InitialTempoNotImmediate,
    /// A hairpin does not end after it starts in score order.
    HairpinNotForward,
    /// An ottava line does not end after it starts in score order (ADR-0024 §14).
    OttavaNotForward,
    /// A pass number outside 1–[`MAX_PLAYS`] (ADR-0025 F10).
    PassOutOfRange(u8),
    /// A repeat's number of plays outside 2–[`MAX_PLAYS`] (ADR-0025 §2).
    PlaysOutOfRange(u8),
    /// A volta without any pass.
    EmptyPassSet,
    /// A volta whose last bar comes before its first.
    VoltaNotForward,
    /// No marker of the document has this ID.
    UnknownMarker(MarkerId),
    /// A bar repeat whose count is not a positive multiple of its span.
    BarRepeatCount,
    /// A pass rule that does not end after it starts in score order.
    PassRuleNotForward,
    /// A clef on a line outside 1–5 or with an octave shift outside ±2.
    ClefOutOfRange,
    /// A note value or a tuplet could not be built.
    NoteValue(NoteValueError),
    /// A pitch operation failed (sounding pitch, transposed key).
    Pitch(PitchError),
    /// Rational arithmetic overflowed (impossible within the bounds of ADR-0024, checked anyway).
    Arithmetic(RationalError),
    /// A meter map lookup failed (only reachable with absurd meters, ADR-0018).
    MeterMap(MeterMapError),
    /// The tempo map derived from the tempo marks could not be built (absurd tempi only, once the
    /// rules of the marks hold: ADR-0024 §11).
    TempoMap(TempoMapError),
    /// The document breaks a rule that needs the whole document to check ([`Document::validate`]).
    Invalid(Violation),
    /// An edit inserts an object whose ID is already in use, or was not handed out by the
    /// document's counter (ADR-0026 §1). Also reported for a notehead ID of an event.
    DuplicateObject(ObjectRef),
    /// An edit names an object the document does not have.
    UnknownObject(ObjectRef),
    /// An edit tries to remove what cannot be removed this way: a bar (removed with
    /// `RemoveBars`) or a value the document always has (the initial tempo, key, clefs, the
    /// numbering style), which can only be set.
    NotRemovable(ObjectRef),
    /// A command that changes a mark named an object of one kind and gave the new content of
    /// another (a dynamic's ID with a hairpin's content): a mark keeps its kind for its whole
    /// life, so a change of kind is a removal and an addition (ADR-0026 X5).
    MarkKindMismatch(ObjectRef),
    /// A command that works on marks was given an object that is not one: an event, a tuplet, a
    /// bar or a value the document has once (each has its own command).
    NotAMark(ObjectRef),
    /// A tuplet still used by an event or by a nested tuplet cannot be removed.
    TupletInUse(TupletId),
    /// A voice can be removed only when it is the last voice of its instrument and holds nothing:
    /// no event, no tuplet, no dynamic, hairpin or pass rule applying to it alone (F2.22c2a, ADR-0066
    /// precision M2). Only an undo removes a voice, and it always finds it so.
    VoiceNotRemovable(VoiceId),
    /// A track still named by a group or by a tolerance override cannot be removed: those go
    /// first, as `Command::RemoveInstrument` does (F2.22e1, ADR-0068).
    TrackInUse(TrackId),
    /// A track cannot be inserted at this position: the score has fewer tracks.
    TrackPositionOutOfRange(usize),
    /// A track being inserted does not have one cell per bar of the document in every voice (only
    /// an edit written by hand can ask for this).
    TrackBarsMismatch(TrackId),
    /// An event's exact place in its chunk would break the chunk's order (only an undo gives a
    /// place, and it always fits).
    PlaceOutOfOrder,
    /// The meter map data given with new bars covers another number of bars.
    BarSpanMismatch,
    /// Bars to be removed still hold an event or carry something anchored on them; the bar named
    /// is the first one found.
    BarsNotEmpty(BarId),
    /// A command enters an event that would reach past the end of the last bar (ADR-0026 W3): the
    /// bars must be added first, in the same transaction if need be.
    PastLastBar,
    /// A command enters an event starting at or after the end of its bar (at most at the end of
    /// a free bar, which it then lengthens).
    StartsPastBarline,
    /// A length that no sum of written note values can express (a remainder of a third of a
    /// beat, after a tuplet, for example): the tie chain of a note across a barline cannot be
    /// written.
    NotWritable,
    /// A command inserts bars between the source and the end of this bar repeat (ADR-0026 W6).
    InsideBarRepeat(BarRepeatId),
    /// A bar repeat asked for too near the start of the score: fewer bars than its sign repeats come
    /// before it (ADR-0066 R6).
    NothingToRepeat,
    /// A two- or four-bar repeat asked for on bars that are not whole groups of this sign, or on
    /// one bar whose group is not free: the score ends, or notes follow (ADR-0066 AG2).
    BarRepeatGroup(BarRepeatSpan),
    /// A forced break before this bar and the group of a two- or four-bar repeat sign around it
    /// exclude each other: the sign needs its bars on one system (ADR-0066 AG8).
    BreakInBarRepeat(BarId),
    /// Bars asked for between the source of this bar repeat and its end (ADR-0066 AH4): they would
    /// change what the sign repeats, or stand under it.
    InsertInBarRepeat(BarRepeatId),
    /// A meter change whose bars meet this bar repeat or its source (ADR-0026 Y5, R10): the sign
    /// would no longer repeat a bar of its own length (F2.22b2).
    MeterInBarRepeat(BarRepeatId),
    /// Another length asked for a bar this bar repeat repeats, or stands on (ADR-0026 Y5): the two
    /// would differ (F2.22b3).
    LengthInBarRepeat(BarRepeatId),
    /// A bar repeat asked for in this bar, whose length is not that of the bar it would repeat
    /// (ADR-0066 R6).
    BarRepeatLength(BarId),
    /// A bar repeat asked for where this event, of a voice living on another staff, is drawn
    /// (ADR-0066 R6).
    NotesOfAnotherStaff(EventId),
    /// A command would delete every bar: at least one bar remains (ADR-0026 §6).
    NoBarsLeft,
    /// No track has this ID.
    UnknownTrack(TrackId),
    /// An instrument's name without any visible character (ADR-0068 AC9): the lists and the screen
    /// reader need something to say. Only the renaming refuses it: an older file may hold one.
    BlankInstrumentName,
    /// A tolerance threshold of zero or less (ADR-0028 §1): it must be strictly positive.
    ToleranceNotPositive,
    /// An attempt to remove the project's tolerance threshold: only a track's override can be
    /// removed (ADR-0028 §1).
    ProjectToleranceRequired,
    /// A DAW move with a grid step of zero or less (ADR-0028 §3, Q4): there is no "no grid".
    GridNotPositive,
    /// A DAW move beyond the threshold would make a piece of the note cross a barline (ADR-0028
    /// §3, ADR-0028 Q6): a DAW move never makes a bar overfull.
    MoveCrossesBarline,
    /// A DAW move beyond the threshold of a grace note (ADR-0028 §3, Q9): grace notes are moved
    /// only by offsets, their place belongs to their main event.
    MoveOfGraceNote,
    /// A DAW move beyond the threshold of a notehead that a tie leads into (ADR-0028 §10, T1):
    /// moving it alone could leave the tie pointing backwards.
    MoveOfTiedNote,
    /// A DAW move or resize beyond the threshold of a tuplet note (ADR-0028 §10, T2; §11, U6): on
    /// the DAW grid it would leave its group.
    MoveOfTupletNote,
    /// A DAW resize whose scale of the playback rules is zero or negative (ADR-0028 §11, U1).
    ScaleNotPositive,
    /// Step input would write over the middle of this event: the caret stands after its start and
    /// before its end (ADR-0066 SI2). The caret's stops never stand there; the command checks it
    /// so that a caller with a stale caret cannot cut an event in two.
    InsideEvent(EventId),
    /// Step input would cut this tuplet: what it writes covers some of its notes and rests but
    /// not all of them (ADR-0066 SI2, precision P6 of F2.22c2c). A tuplet wholly covered is
    /// removed instead; one cut in part is refused, since what is left of it could not be read.
    OverwritesTuplet(TupletId),
    /// What step input writes inside this tuplet would end after the tuplet does (F2.22c2c,
    /// precision P6): inside a tuplet an entry, a new duration or a nested tuplet must fit in it.
    DoesNotFitTuplet(TupletId),
    /// A tuplet created by step input would cross the barline (F2.22c2c, ADR-0066 M11): refused
    /// for now, as the tuplets typed in one bar are the usual case.
    TupletCrossesBarline,
    /// [`crate::Command::ClearTuplet`] on a tuplet that still holds a note (F2.22c2c, precision
    /// P7): only a tuplet of rests alone becomes plain rests.
    TupletHasNotes(TupletId),
    /// [`crate::Command::OverwriteTuplet`] asked to keep an event as the tuplet's first member
    /// (F2.22c2c2, ADR-0066 precision T1) that does not start at the tuplet's place in its voice,
    /// is a grace chord, or whose written value is not the tuplet's unit (a whole-bar rest has
    /// none, precision T3).
    NotTupletStart(EventId),
    /// [`crate::Command::TieForward`] found no note to tie (F2.22c1, ADR-0066 precision L4): no
    /// listed notehead has a notehead of the same pitch in the event that follows its chord.
    NothingToTie,
    /// [`crate::Command::MoveToVoice`] would put a note over this chord of the target voice
    /// (F2.22d1, ADR-0066 precision U2): only a chord that starts at the same place with the same
    /// value, and without that pitch, takes the note in.
    VoiceOccupied(EventId),
    /// [`crate::Command::MoveToVoice`] found no note outside the target voice (F2.22d1).
    NothingToMove,
    /// [`crate::Command::PlainValues`] was given tuplets that do not follow one another without a
    /// gap in one voice (F2.22d2a, ADR-0066 precision V8).
    TupletsApart,
    /// An ottava line would cover this note but not a note tied to it (F2.22d2a, ADR-0066
    /// precision V4): tied notes have one pitch, so they cannot all stay in place on the staff.
    TieLeavesOttava(NoteId),
    /// *Copy* found no note, chord, rest or bar in the selection (F2C.01a, ADR-0070 CP1): nothing is
    /// selected, or only other signs, or only grace notes, which go with the note they ornament.
    NothingToCopy,
    /// The notes to copy are in several voices, or do not follow one another (ADR-0070 CP1).
    NotAPassage,
    /// This bar holds more music than it has room for, which overlaps the next bar's in time: it
    /// cannot be copied (ADR-0070 CP1).
    CopyOverfullBar(BarId),
    /// The selection holds a part of this tuplet only (ADR-0070 CP6).
    CopyPartOfTuplet(TupletId),
    /// The selection holds a part of a group of this two- or four-bar repeat only (ADR-0070 CP7).
    CopyPartOfBarRepeat(BarRepeatId),
    /// The score has fewer staves, from the one pasted on down, than the copied bars (ADR-0070
    /// CP2).
    NotEnoughStaves,
    /// Copied bars would be pasted over this free bar, which would grow and hold them all (ADR-0070
    /// CP5).
    PasteInFreeBar(BarId),
    /// The fragment to paste contradicts itself: a place it does not have, a time outside it. Never
    /// one made by [`crate::Fragment::copy`]; one read from a text can be (ADR-0070 CP10).
    BrokenFragment,
    /// A position or a derived index disagreed with the content: a bug of the model, reported
    /// instead of panicking. Never expected. Build it with [`DocumentError::inconsistent`].
    Inconsistent {
        /// Where in the source code the inconsistency was detected (file, line and column), so
        /// that a bug report names the broken check instead of a bare "inconsistent". Filled in
        /// by the compiler through `#[track_caller]`: no allocation, a pointer to static data.
        at: &'static Location<'static>,
    },
}

impl DocumentError {
    /// The [`DocumentError::Inconsistent`] error, located at the **caller's** line
    /// (`#[track_caller]`): write `.ok_or(DocumentError::inconsistent())` at the check itself.
    ///
    /// Pass it as a value (`ok_or`), not as a function (`ok_or_else(DocumentError::inconsistent)`):
    /// called through a function pointer, the location would be the standard library's, not the
    /// check's. Building it eagerly costs nothing measurable: it is one pointer to static data.
    ///
    /// # Complexity
    /// O(1).
    #[track_caller]
    #[must_use]
    pub const fn inconsistent() -> Self {
        Self::Inconsistent {
            at: Location::caller(),
        }
    }
}

impl fmt::Display for DocumentError {
    /// Writes a short English description of the error, for developers (see the type's docs).
    #[expect(
        clippy::too_many_lines,
        reason = "one short arm per error: splitting the match would only scatter it"
    )]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IdsExhausted => f.write_str("the document's ID counter is exhausted"),
            Self::NoStaves => f.write_str("an instrument needs at least one staff"),
            Self::TooManyStaves => write!(
                f,
                "an instrument can have at most {MAX_STAVES_PER_INSTRUMENT} staves"
            ),
            Self::TooManyVoices => write!(
                f,
                "an instrument can have at most {MAX_VOICES_PER_INSTRUMENT} voices"
            ),
            Self::TooManyBars => f.write_str("the document has the most bars it can address"),
            Self::TooManyTracks => f.write_str("the document has the most tracks it can hold"),
            Self::ZeroId => f.write_str("a saved ID is 0, which is never an ID"),
            Self::DuplicateId(raw) => write!(f, "the saved ID {raw} names two objects"),
            Self::IdNotIssued(raw) => write!(
                f,
                "the saved ID {raw} was never handed out by the document's counter"
            ),
            Self::NotCanonical => f.write_str(
                "the saved document lists its objects in an order the document would not keep",
            ),
            Self::UnknownStaff(id) => write!(f, "no staff has the ID {}", id.get()),
            Self::UnknownBar(id) => write!(f, "no bar has the ID {}", id.get()),
            Self::UnknownVoice(id) => write!(f, "no voice has the ID {}", id.get()),
            Self::UnknownInstrument(id) => write!(f, "no instrument has the ID {}", id.get()),
            Self::UnknownEvent(id) => write!(f, "no event has the ID {}", id.get()),
            Self::UnknownNote(id) => write!(f, "no notehead has the ID {}", id.get()),
            Self::UnknownTuplet(id) => {
                write!(f, "the voice has no tuplet with the ID {}", id.get())
            }
            Self::UnknownSlur(id) => write!(f, "no slur has the ID {}", id.get()),
            Self::StaffOfAnotherInstrument(id) => write!(
                f,
                "the staff {} belongs to another instrument than the voice",
                id.get()
            ),
            Self::VoiceOfAnotherInstrument(id) => write!(
                f,
                "the voice {} belongs to another instrument than the dynamic",
                id.get()
            ),
            Self::NegativeOffset => f.write_str("an offset in a bar cannot be negative"),
            Self::EmptyChord => f.write_str("a chord needs at least one notehead"),
            Self::WholeBarRestInTuplet => f.write_str("a whole-bar rest cannot be in a tuplet"),
            Self::GraceInTuplet => f.write_str("a grace chord cannot be in a tuplet"),
            Self::NotAChord(id) => write!(
                f,
                "event {} is a rest: only a chord carries articulations, ornaments and arpeggios",
                id.get()
            ),
            Self::TupletTooDeep => {
                write!(f, "tuplets can be nested at most {MAX_TUPLET_DEPTH} deep")
            }
            Self::TieToItself => f.write_str("a notehead cannot be tied to itself"),
            Self::NoNoteToSlur => f.write_str("there are no two notes to slur here"),
            Self::SlurToItself => f.write_str("a slur cannot start and end on the same event"),
            Self::DuplicateMark => f.write_str("there is already a change at that point"),
            Self::EmptyText => f.write_str("a text cannot be empty"),
            Self::EmptyTempoMark => f.write_str("a tempo mark needs a text or a tempo change"),
            Self::InitialTempoNotImmediate => {
                f.write_str("the initial tempo mark must set a tempo at once")
            }
            Self::HairpinNotForward => {
                f.write_str("a hairpin must end after it starts in score order")
            }
            Self::OttavaNotForward => {
                f.write_str("an ottava line must end after it starts in score order")
            }
            Self::PassOutOfRange(p) => write!(f, "pass {p} is outside 1 to {MAX_PLAYS}"),
            Self::PlaysOutOfRange(n) => {
                write!(f, "a section is played 2 to {MAX_PLAYS} times, not {n}")
            }
            Self::EmptyPassSet => f.write_str("a volta needs at least one pass"),
            Self::VoltaNotForward => f.write_str("a volta's last bar cannot come before its first"),
            Self::UnknownMarker(id) => write!(f, "no marker has the ID {}", id.get()),
            Self::BarRepeatCount => {
                f.write_str("a bar repeat covers a positive multiple of its span of bars")
            }
            Self::PassRuleNotForward => {
                f.write_str("a pass rule must end after it starts in score order")
            }
            Self::ClefOutOfRange => {
                f.write_str("a clef sits on lines 1 to 5 with an octave shift of at most 2")
            }
            Self::NoteValue(e) => write!(f, "note value: {e}"),
            Self::Pitch(e) => write!(f, "pitch: {e}"),
            Self::Arithmetic(e) => write!(f, "arithmetic: {e}"),
            Self::MeterMap(e) => write!(f, "meter map: {e}"),
            Self::TempoMap(e) => write!(f, "tempo map: {e}"),
            Self::Invalid(v) => write!(f, "invalid document: {v}"),
            Self::DuplicateObject(o) => write!(f, "{o:?} is already in use or was never issued"),
            Self::UnknownObject(o) => write!(f, "the document has no {o:?}"),
            Self::NotRemovable(o) => write!(f, "{o:?} cannot be removed, only set or moved"),
            Self::MarkKindMismatch(o) => {
                write!(f, "{o:?} cannot become a mark of another kind")
            }
            Self::NotAMark(o) => write!(f, "{o:?} is not a mark: it has commands of its own"),
            Self::TupletInUse(id) => write!(f, "tuplet {} is still in use", id.get()),
            Self::TrackInUse(id) => write!(
                f,
                "track {} is still named by a group or a tolerance",
                id.get()
            ),
            Self::TrackPositionOutOfRange(at) => {
                write!(f, "no track can be inserted at position {at}")
            }
            Self::TrackBarsMismatch(id) => write!(
                f,
                "track {} does not have one cell per bar of the document",
                id.get()
            ),
            Self::VoiceNotRemovable(id) => write!(
                f,
                "voice {} is not the last of its instrument or is not empty",
                id.get()
            ),
            Self::PlaceOutOfOrder => f.write_str("that place would break the order of the chunk"),
            Self::BarSpanMismatch => {
                f.write_str("the meter data of the new bars covers another number of bars")
            }
            Self::BarsNotEmpty(id) => {
                write!(
                    f,
                    "bar {} still holds something and cannot be removed",
                    id.get()
                )
            }
            Self::PastLastBar => f.write_str("the event would reach past the last bar"),
            Self::StartsPastBarline => f.write_str("the event would start after its bar ends"),
            Self::NotWritable => f.write_str("no written note values add up to that length"),
            Self::InsideBarRepeat(id) => write!(
                f,
                "bars cannot be inserted inside bar repeat {} and its source",
                id.get()
            ),
            Self::NothingToRepeat => {
                f.write_str("not enough bars come before the first one to be repeated")
            }
            Self::BarRepeatGroup(span) => write!(
                f,
                "a repeat sign of {} bars needs whole groups of them, or a bar followed by free ones",
                span.bars()
            ),
            Self::LengthInBarRepeat(id) => {
                write!(
                    f,
                    "a bar of bar repeat {} cannot change its length",
                    id.get()
                )
            }
            Self::MeterInBarRepeat(id) => {
                write!(f, "the meter cannot change over bar repeat {}", id.get())
            }
            Self::InsertInBarRepeat(id) => {
                write!(f, "bars cannot be inserted inside bar repeat {}", id.get())
            }
            Self::BreakInBarRepeat(id) => write!(
                f,
                "a break before bar {} would cut the group of a bar repeat",
                id.get()
            ),
            Self::BarRepeatLength(id) => write!(
                f,
                "bar {} is not as long as the bar it would repeat",
                id.get()
            ),
            Self::NotesOfAnotherStaff(id) => write!(
                f,
                "event {} of another staff's voice is drawn in the bar",
                id.get()
            ),
            Self::NoBarsLeft => f.write_str("at least one bar must remain"),
            Self::UnknownTrack(id) => write!(f, "no track has the ID {}", id.get()),
            Self::BlankInstrumentName => f.write_str("an instrument must have a name"),
            Self::ToleranceNotPositive => {
                f.write_str("a tolerance threshold must be strictly positive")
            }
            Self::ProjectToleranceRequired => {
                f.write_str("the project's tolerance threshold cannot be removed")
            }
            Self::GridNotPositive => f.write_str("the grid step of a move must be positive"),
            Self::MoveCrossesBarline => {
                f.write_str("the moved note would cross a barline (a DAW move never splits it)")
            }
            Self::MoveOfGraceNote => {
                f.write_str("a grace note is moved only by a performance offset")
            }
            Self::MoveOfTiedNote => {
                f.write_str("a notehead that a tie leads into cannot be moved alone")
            }
            Self::MoveOfTupletNote => {
                f.write_str("a tuplet note is moved or resized only by a performance offset")
            }
            Self::ScaleNotPositive => {
                f.write_str("the scale of the playback rules must be strictly positive")
            }
            Self::InsideEvent(id) => write!(
                f,
                "step input cannot start inside event {}: it would cut the event in two",
                id.get()
            ),
            Self::OverwritesTuplet(id) => write!(
                f,
                "step input would cut tuplet {}: it covers part of it, not all of it",
                id.get()
            ),
            Self::DoesNotFitTuplet(id) => write!(
                f,
                "what step input writes would not fit in tuplet {}: it would end after the tuplet",
                id.get()
            ),
            Self::TupletCrossesBarline => f.write_str("the tuplet would cross the barline"),
            Self::NotTupletStart(id) => write!(
                f,
                "event {} cannot become the tuplet's first member: it must start where the \
                 tuplet starts, in its voice, with the tuplet's unit as its value",
                id.get()
            ),
            Self::TupletHasNotes(id) => write!(
                f,
                "tuplet {} still holds notes: only a tuplet of rests becomes plain rests",
                id.get()
            ),
            Self::NothingToTie => {
                f.write_str("no note has a note of the same pitch right after it to be tied to")
            }
            Self::VoiceOccupied(id) => write!(
                f,
                "chord {} of the target voice is in the way: only a chord of the same place and \
                 value, without the same pitch, takes the note in",
                id.get()
            ),
            Self::NothingToMove => f.write_str("no note is outside the target voice"),
            Self::TupletsApart => {
                f.write_str("the tuplets do not follow one another without a gap in one voice")
            }
            Self::TieLeavesOttava(id) => write!(
                f,
                "note {} is tied to a note outside the ottava line",
                id.get()
            ),
            Self::NothingToCopy => {
                f.write_str("the selection holds no note, chord, rest or bar to copy")
            }
            Self::NotAPassage => {
                f.write_str("the selected notes do not follow one another in one voice")
            }
            Self::CopyOverfullBar(id) => write!(
                f,
                "bar {} holds more music than it has room for and cannot be copied",
                id.get()
            ),
            Self::CopyPartOfTuplet(id) => {
                write!(f, "only a part of tuplet {} is selected", id.get())
            }
            Self::CopyPartOfBarRepeat(id) => write!(
                f,
                "only a part of a group of bar repeat {} is selected",
                id.get()
            ),
            Self::NotEnoughStaves => {
                f.write_str("there are fewer staves from here down than the copied ones")
            }
            Self::PasteInFreeBar(id) => write!(
                f,
                "copied bars cannot be pasted over bar {}, whose length is free",
                id.get()
            ),
            Self::BrokenFragment => f.write_str("the music to paste contradicts itself"),
            Self::Inconsistent { at } => write!(
                f,
                "the document is inconsistent (a bug of the model, detected at {}:{})",
                at.file(),
                at.line()
            ),
        }
    }
}

impl Error for DocumentError {
    /// The underlying error, if any.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NoteValue(e) => Some(e),
            Self::Pitch(e) => Some(e),
            Self::Arithmetic(e) => Some(e),
            Self::MeterMap(e) => Some(e),
            Self::TempoMap(e) => Some(e),
            Self::Invalid(e) => Some(e),
            _ => None,
        }
    }
}

impl From<MeterMapError> for DocumentError {
    /// Wraps a meter map error, so that `?` works on `core-time` lookups.
    fn from(e: MeterMapError) -> Self {
        Self::MeterMap(e)
    }
}

impl From<RationalError> for DocumentError {
    /// Wraps an arithmetic error, so that `?` works on rational operations.
    fn from(e: RationalError) -> Self {
        Self::Arithmetic(e)
    }
}

impl From<PitchError> for DocumentError {
    /// Wraps a pitch error, so that `?` works on pitch operations.
    fn from(e: PitchError) -> Self {
        Self::Pitch(e)
    }
}

impl From<NoteValueError> for DocumentError {
    /// Wraps a note value error, so that `?` works on note value and tuplet constructors.
    fn from(e: NoteValueError) -> Self {
        Self::NoteValue(e)
    }
}
