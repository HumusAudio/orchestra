// SPDX-License-Identifier: GPL-3.0-or-later

//! Primitive edits: the smallest changes the document knows, each returning its exact inverse
//! (ADR-0026 §1, SCALETTA F1.11b).
//!
//! # The vocabulary
//! Three verbs over one enum of object kinds ([`Object`], named by an [`ObjectRef`]), plus the bar
//! and meter operations and the values every document has once ([`Initial`]):
//!
//! ```text
//! Edit = Insert(Object) | Remove(ObjectRef) | Replace(Object)
//!      | InsertBars { at, ids, meter } | RemoveBars { at, count }
//!      | Meter(MeterEdit) | SetInitial(Initial)
//!      | SetPassOffsets { instrument, note, pass, offsets } | SetTolerance { track, tolerance }
//!      | SetNames { track, name, abbreviation }
//! ```
//!
//! Applying an edit returns the edit that undoes it: an `Insert` gives the `Remove` of the same
//! ID, a `Remove` gives the `Insert` of the whole removed object (with its exact place), a
//! `Replace` gives a `Replace` with the old content, `InsertBars` gives `RemoveBars` and back. So
//! undo is "apply the inverses in reverse order", and what undo returns is exactly the redo: one
//! mechanism, no second code path to keep in step (the history lives in `crate::editor`).
//!
//! # What an edit checks, and what it does not
//! An edit keeps the **structure** consistent: every object is in the right container, every list
//! stays sorted, the derived indices (event → location, note → event, slur → events) stay in step,
//! IDs are unique and were handed out by the document's counter. It fails, changing nothing, when
//! that would break.
//!
//! The **musical** invariants (a voice without overlaps, ties to the same pitch, a valid form, a
//! slur whose ends exist…) are the commands' job (F1.11b part 2, ADR-0026 §1) and are checked by
//! [`Document::validate`] in the tests. That is deliberate: a transaction may pass through
//! states that are musically invalid (a slur removed after its end event), and only the end
//! result must be valid.
//!
//! One rule follows, and every check below respects it: **an `Insert` checks only what no other
//! edit can take away**. Undoing a transaction applies its inverses in reverse order; if inserting
//! an object back could fail because of something a later edit of the same transaction removed,
//! undo itself could fail. So an event checks that its voice, bar, staff and tuplet exist (bars
//! are only removed when nothing refers to them, tuplets only when no event uses them, a voice
//! only when it is the last of its instrument and nothing refers to it, staves only with their
//! whole track, which nothing outside may still name), but a slur does not check that its events exist, nor a jump that its markers do.
//!
//! # Sort orders that do not depend on history
//! Where a list may hold several objects at one point (dynamics, hairpins, ottava lines, voltas,
//! bar repeats, pass rules), they are sorted by (point, ID). The builder already produced that order (IDs only
//! grow), and keeping it for edits means a list is a pure function of its objects: removing an
//! object and inserting it back gives an identical list, as undo needs. Events are the exception,
//! because their order at one (offset, slot) is musical (three grace notes in a row): a removed
//! event remembers its exact place in the chunk ([`Object::Event`]'s `place`).

use orchestra_invariant::SomeOr;
use std::mem::size_of;
use std::num::NonZeroU64;

use orchestra_core_time::{
    BarIndex, BarSpan, BeatGrouping, Duration, IrregularBar, MeterChange, MeterMap,
};

use crate::bar_repeat::{BarRepeat, PassRule};
use crate::breaks::SystemBreak;
use crate::change::{ChangeSet, OttavaReach};
use crate::content::{Chunk, VoiceContent};
use crate::document::{
    Document, DocumentError, EventLocation, Track, index_slur, index_tie, unindex_slur, unindex_tie,
};
use crate::dynamic::{Dynamic, DynamicPlacement, DynamicScope, Hairpin};
use crate::event::{Chord, MAX_TUPLET_DEPTH, Note, PlacedEvent, Tie, Tuplet};
use crate::form::{BarNumbering, MAX_PLAYS, RepeatEnd, RepeatStart, Volta};
use crate::group::Group;
use crate::id::{
    BarId, BarRepeatId, BreakId, ClefId, DynamicId, EventId, GroupId, HairpinId, IdSet,
    InstrumentId, JumpId, KeyChangeId, MarkerId, NoteId, OttavaId, PassRuleId, RepeatId, SlurId,
    StaffId, TempoMarkId, TrackId, TupletId, VoiceId, VoltaId,
};
use crate::jump::{Jump, Marker};
use crate::marking::PerformanceOffsets;
use crate::marks::{Clef, KeyOverride, Mark, ScorePoint, point_key};
use crate::ottava::Ottava;
use crate::pitch::Key;
use crate::slur::Slur;
use crate::spacing::{Spacing, SpacingFactor};
use crate::stem::StemDirection;
use crate::tempo_mark::{TempoMark, TempoMarkChange};
use crate::tolerance::Tolerance;
use crate::validate::Violation;

// ------------------------------------------------------------------------------------------------
// The vocabulary
// ------------------------------------------------------------------------------------------------

/// The name of an object of the document: its kind and its ID, or one of the values the document
/// has exactly once. What [`Edit::Remove`] takes, and what a [`ChangeSet`] lists.
///
/// Ordered (by kind, then ID) so that change sets can be sorted and deduplicated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ObjectRef {
    /// A bar (only in change sets: bars are inserted and removed with [`Edit::InsertBars`] and
    /// [`Edit::RemoveBars`]).
    Bar(BarId),
    /// A voice of an instrument (F2.22c2a, ADR-0066 precision M2): inserted only as the last voice
    /// of its instrument, removed only when it is the last one and holds nothing.
    Voice(VoiceId),
    /// A track with its instrument and everything the instrument holds (F2.22e1, ADR-0068).
    Track(TrackId),
    /// An event (a chord or a rest) with its noteheads.
    Event(EventId),
    /// A tuplet of a voice.
    Tuplet(TupletId),
    /// A slur of an instrument.
    Slur(SlurId),
    /// A dynamic of an instrument.
    Dynamic(DynamicId),
    /// A hairpin of an instrument.
    Hairpin(HairpinId),
    /// An ottava line of a staff.
    Ottava(OttavaId),
    /// A tempo mark after the start of the score.
    TempoMark(TempoMarkId),
    /// A clef change of a staff.
    ClefChange(ClefId),
    /// A key change of the whole score.
    KeyChange(KeyChangeId),
    /// A key override of an instrument.
    KeyOverride(KeyChangeId),
    /// A start repeat barline.
    RepeatStart(RepeatId),
    /// An end repeat barline.
    RepeatEnd(RepeatId),
    /// A volta.
    Volta(VoltaId),
    /// A segno, coda, Fine or "To Coda".
    Marker(MarkerId),
    /// A jump (D.C., D.S. and their variants).
    Jump(JumpId),
    /// A bar repeat (%) on a staff.
    BarRepeat(BarRepeatId),
    /// A pass rule of an instrument.
    PassRule(PassRuleId),
    /// An instrument group: a bracket or a sub-bracket over consecutive tracks (ADR-0058).
    Group(GroupId),
    /// A forced system or page break (ADR-0059).
    Break(BreakId),
    /// The spacing factor of a bar (ADR-0060): a property of the bar, named by the bar since it
    /// has no ID of its own (option 1 of 2026-12-10).
    BarSpacing(BarId),
    /// The stem direction forced on a chord (ADR-0067): a property of the chord, named by its
    /// event since it has no ID of its own, like a bar's spacing factor.
    Stem(EventId),
    /// The global spacing (ADR-0060): density, contrast, padding.
    Spacing,
    /// The tempo mark at the very start of the score.
    InitialTempo,
    /// The key at the very start of the score.
    InitialKey,
    /// The clef at the very start of a staff.
    InitialClef(StaffId),
    /// The bar-numbering style of the form.
    Numbering,
}

impl ObjectRef {
    /// Whether this names a **marking of the form**: a repeat sign, a volta, a marker, a jump, a
    /// bar repeat or a pass rule. The one list of them, read by the change set (the unrolled path
    /// must be recomputed) and by the local check (the rules of the form must be checked again).
    /// O(1).
    pub(crate) const fn is_form_marking(self) -> bool {
        matches!(
            self,
            Self::RepeatStart(_)
                | Self::RepeatEnd(_)
                | Self::Volta(_)
                | Self::Marker(_)
                | Self::Jump(_)
                | Self::BarRepeat(_)
                | Self::PassRule(_)
        )
    }

    /// The raw ID of the object named, or `None` for the values a document has exactly once
    /// (the initial tempo, key and clefs, the numbering style), which have no ID. O(1).
    ///
    /// The one table from names to IDs, used by `check_new` and by `mark_command::mark_id`.
    pub(crate) const fn raw_id(self) -> Option<u64> {
        match self {
            Self::Bar(id) => Some(id.get()),
            Self::Voice(id) => Some(id.get()),
            Self::Track(id) => Some(id.get()),
            Self::Event(id) => Some(id.get()),
            Self::Tuplet(id) => Some(id.get()),
            Self::Slur(id) => Some(id.get()),
            Self::Dynamic(id) => Some(id.get()),
            Self::Hairpin(id) => Some(id.get()),
            Self::Ottava(id) => Some(id.get()),
            Self::TempoMark(id) => Some(id.get()),
            Self::ClefChange(id) => Some(id.get()),
            // A key change and a key override share the ID type (ADR-0023 §5), as do the two ends
            // of a repeat: one arm each.
            Self::KeyChange(id) | Self::KeyOverride(id) => Some(id.get()),
            Self::RepeatStart(id) | Self::RepeatEnd(id) => Some(id.get()),
            Self::Volta(id) => Some(id.get()),
            Self::Marker(id) => Some(id.get()),
            Self::Jump(id) => Some(id.get()),
            Self::BarRepeat(id) => Some(id.get()),
            Self::PassRule(id) => Some(id.get()),
            Self::Group(id) => Some(id.get()),
            Self::Break(id) => Some(id.get()),
            // A bar's factor is named by its bar and has no ID of its own (ADR-0060).
            Self::BarSpacing(_)
            // A chord's stem choice is named by its event, with no ID of its own (ADR-0067).
            | Self::Stem(_)
            | Self::Spacing
            | Self::InitialTempo
            | Self::InitialKey
            | Self::InitialClef(_)
            | Self::Numbering => None,
        }
    }
}

/// An object with everything needed to put it in its place: what [`Edit::Insert`] and
/// [`Edit::Replace`] take, and what [`Edit::Remove`]'s inverse carries.
///
/// The container of each object (its voice, staff or instrument) is part of the variant, so that
/// inserting never has to guess where an object goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Object {
    /// An event in the chunk of `voice` for `bar`, at the offset `placed` carries.
    Event {
        /// The voice holding it.
        voice: VoiceId,
        /// The bar whose chunk holds it.
        bar: BarId,
        /// The event with its offset.
        placed: PlacedEvent,
        /// Its exact place in the chunk, or `None` for "after the events with the same (offset,
        /// slot)", the place of a newly entered event. A removed event reports its place here, so
        /// that its inverse puts it back between the same neighbours (see the module docs).
        place: Option<u32>,
    },
    /// A tuplet in the table of `voice`.
    Tuplet {
        /// The voice whose table holds it.
        voice: VoiceId,
        /// Its ID (tuplets are keyed by ID in the table, they do not carry it).
        id: TupletId,
        /// The tuplet, with its parent.
        tuplet: Tuplet,
    },
    /// A slur in the table of `instrument`.
    Slur {
        /// The instrument holding it.
        instrument: InstrumentId,
        /// The slur.
        slur: Slur,
    },
    /// A dynamic of `instrument`.
    Dynamic {
        /// The instrument holding it.
        instrument: InstrumentId,
        /// The dynamic.
        dynamic: Dynamic,
    },
    /// A hairpin of `instrument`.
    Hairpin {
        /// The instrument holding it.
        instrument: InstrumentId,
        /// The hairpin.
        hairpin: Hairpin,
    },
    /// An ottava line; its staff names its instrument, as for a bar repeat.
    Ottava(Ottava),
    /// A tempo mark of the document.
    TempoMark(Mark<TempoMarkId, TempoMark>),
    /// A clef change of `staff`.
    ClefChange {
        /// The staff holding it.
        staff: StaffId,
        /// The change.
        mark: Mark<ClefId, Clef>,
    },
    /// A key change of the document.
    KeyChange(Mark<KeyChangeId, Key>),
    /// A key override of `instrument`.
    KeyOverride {
        /// The instrument holding it.
        instrument: InstrumentId,
        /// The override.
        mark: Mark<KeyChangeId, KeyOverride>,
    },
    /// A start repeat barline.
    RepeatStart(RepeatStart),
    /// An end repeat barline.
    RepeatEnd(RepeatEnd),
    /// A volta.
    Volta(Volta),
    /// A marker.
    Marker(Marker),
    /// A jump.
    Jump(Jump),
    /// A bar repeat; its staff names its instrument.
    BarRepeat(BarRepeat),
    /// A pass rule of `instrument`.
    PassRule {
        /// The instrument holding it.
        instrument: InstrumentId,
        /// The rule.
        rule: PassRule,
    },
    /// An instrument group of the document (ADR-0058); its tracks are named inside it.
    Group(Group),
    /// A forced system or page break (ADR-0059); its bar is named inside it.
    Break(SystemBreak),
    /// The spacing factor of a bar (ADR-0060).
    BarSpacing {
        /// The bar.
        bar: BarId,
        /// Its factor.
        factor: SpacingFactor,
    },
    /// The stem direction forced on a chord (ADR-0067). The edit layer accepts it even while its
    /// event is missing (the undo of a command that deleted the chord puts the choice back before
    /// the chord: see `crate::stem`); the local check of every command and `validate` refuse a
    /// choice still dangling when a command ends (rule 17).
    Stem {
        /// The chord's event.
        event: EventId,
        /// The direction its stem is forced to.
        direction: StemDirection,
    },
    /// An empty voice, appended to the voices of the instrument that owns `home_staff`
    /// (F2.22c2a, ADR-0066 precision M2). Its content is never carried: a voice is inserted
    /// empty and removed only when empty, so the inverse of either edit needs nothing but these
    /// two IDs.
    Voice {
        /// The voice's identity.
        id: VoiceId,
        /// The staff its events are drawn on by default, which also names its instrument.
        home_staff: StaffId,
    },
    /// A whole track: its instrument with its staves, voices, music and marks (F2.22e1, ADR-0068
    /// IN2). Made by [`Command::AddInstrument`](crate::Command::AddInstrument), or by removing a
    /// track.
    Track {
        /// Its position among the tracks, counted from 0 at the top.
        at: u32,
        /// The track. Boxed, so that this rare edit does not make every other one larger.
        track: Box<Track>,
    },
}

impl Object {
    /// The name of this object. O(1).
    #[must_use]
    pub const fn reference(&self) -> ObjectRef {
        match self {
            Self::Event { placed, .. } => ObjectRef::Event(placed.event().id()),
            Self::Tuplet { id, .. } => ObjectRef::Tuplet(*id),
            Self::Slur { slur, .. } => ObjectRef::Slur(slur.id()),
            Self::Dynamic { dynamic, .. } => ObjectRef::Dynamic(dynamic.id()),
            Self::Hairpin { hairpin, .. } => ObjectRef::Hairpin(hairpin.id()),
            Self::Ottava(ottava) => ObjectRef::Ottava(ottava.id()),
            Self::TempoMark(mark) => ObjectRef::TempoMark(mark.id()),
            Self::ClefChange { mark, .. } => ObjectRef::ClefChange(mark.id()),
            Self::KeyChange(mark) => ObjectRef::KeyChange(mark.id()),
            Self::KeyOverride { mark, .. } => ObjectRef::KeyOverride(mark.id()),
            Self::RepeatStart(r) => ObjectRef::RepeatStart(r.id()),
            Self::RepeatEnd(r) => ObjectRef::RepeatEnd(r.id()),
            Self::Volta(v) => ObjectRef::Volta(v.id()),
            Self::Marker(m) => ObjectRef::Marker(m.id()),
            Self::Jump(j) => ObjectRef::Jump(j.id()),
            Self::BarRepeat(r) => ObjectRef::BarRepeat(r.id()),
            Self::PassRule { rule, .. } => ObjectRef::PassRule(rule.id()),
            Self::Group(group) => ObjectRef::Group(group.id()),
            Self::Break(b) => ObjectRef::Break(b.id()),
            Self::BarSpacing { bar, .. } => ObjectRef::BarSpacing(*bar),
            Self::Stem { event, .. } => ObjectRef::Stem(*event),
            Self::Voice { id, .. } => ObjectRef::Voice(*id),
            Self::Track { track, .. } => ObjectRef::Track(track.id()),
        }
    }

    /// The instrument whose dynamics or hairpins this object is, if it is one: inserting or
    /// removing it changes how loud that instrument plays, which the change set reports so that
    /// playback can recompute only that instrument's velocities (ADR-0027 §14, H11). A removed
    /// dynamic is no longer in the document to say where it was, so this is read from the object
    /// itself. O(1).
    const fn loudness_instrument(&self) -> Option<InstrumentId> {
        match self {
            Self::Dynamic { instrument, .. } | Self::Hairpin { instrument, .. } => {
                Some(*instrument)
            }
            _ => None,
        }
    }

    /// The passage of a staff this object covers, if it is an ottava line: inserting, removing or
    /// moving it changes how the notes there are drawn, which the change set reports so that
    /// engraving draws those cells again (ADR-0024 §14, F2.19c2a O6). Read from the object itself,
    /// like [`loudness_instrument`](Self::loudness_instrument), because a removed line is no
    /// longer in the document. O(1).
    const fn ottava_reach(&self) -> Option<OttavaReach> {
        match self {
            Self::Ottava(ottava) => Some(OttavaReach {
                staff: ottava.staff(),
                first: ottava.start().bar,
                last: ottava.end().bar,
            }),
            _ => None,
        }
    }

    /// The bar whose forced break this object is, if it is one: setting, changing or removing a
    /// break changes where the systems start, which the change set reports so that engraving
    /// breaks the lines again from there (ADR-0059). Read from the object itself, like
    /// [`ottava_reach`](Self::ottava_reach), because a removed break is no longer in the
    /// document. O(1).
    const fn break_bar(&self) -> Option<BarId> {
        match self {
            Self::Break(b) => Some(b.bar()),
            _ => None,
        }
    }

    /// An estimate of the heap memory the object owns beyond its own size, in bytes: the extra
    /// noteheads of a chord (the first one is inline). Texts (tens of bytes) are not counted. Used
    /// to bound the history by memory (ADR-0026 §3). O(noteheads).
    fn heap_bytes(&self) -> usize {
        match self {
            Self::Event { placed, .. } => placed.event().chord().map_or(0, |chord| {
                chord
                    .notes()
                    .count()
                    .saturating_sub(1)
                    .saturating_mul(size_of::<Note>())
            }),
            Self::Track { track, .. } => track.heap_bytes(),
            _ => 0,
        }
    }
}

/// An edit of the meter map's source data, at a bar named by its ID (ADR-0018, ADR-0019). `None`
/// (or `false`) removes the entry. Each returns the previous value as its inverse.
///
/// Not `Copy` since [`Span`](Self::Span) carries a [`BarSpan`] (vectors).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeterEdit {
    /// The meter change at a bar (never `None` at the first bar: some meter is always in force).
    MeterChange {
        /// The bar.
        bar: BarId,
        /// The change, or `None` to remove it.
        change: Option<MeterChange>,
    },
    /// The irregular length of a bar.
    IrregularBar {
        /// The bar.
        bar: BarId,
        /// The irregular length and kind, or `None` for a regular bar.
        irregular: Option<IrregularBar>,
    },
    /// The beat grouping of one bar.
    BarGrouping {
        /// The bar.
        bar: BarId,
        /// The grouping, or `None` for the section's counting.
        grouping: Option<BeatGrouping>,
    },
    /// Whether a bar is left out of the displayed numbering.
    Uncounted {
        /// The bar.
        bar: BarId,
        /// `true` to leave it uncounted.
        uncounted: bool,
    },
    /// A restart of the displayed numbering at a bar.
    NumberingRestart {
        /// The bar.
        bar: BarId,
        /// The number it restarts with, or `None` to remove the restart.
        number: Option<u32>,
    },
    /// The whole source data of the `span.count()` bars from `bar` on, replaced at once
    /// (`MeterMap::replace_span`, ADR-0026 §11 Z1): what the meter change that rewrites the
    /// music needs, since its bars change together and may pass through states that are not
    /// valid one bar at a time. Its inverse is the same edit with the data the bars had.
    Span {
        /// The first bar of the run.
        bar: BarId,
        /// The new data of the run's bars, at bars relative to it.
        span: BarSpan,
    },
}

impl MeterEdit {
    /// The bar every kind of meter edit names (the first bar, for a span). O(1).
    const fn bar(&self) -> BarId {
        match self {
            Self::MeterChange { bar, .. }
            | Self::IrregularBar { bar, .. }
            | Self::BarGrouping { bar, .. }
            | Self::Uncounted { bar, .. }
            | Self::NumberingRestart { bar, .. }
            | Self::Span { bar, .. } => *bar,
        }
    }
}

/// A value the document has exactly once (or once per staff), set by [`Edit::SetInitial`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Initial {
    /// The tempo mark at the start of the score; it must set a tempo at once (ADR-0024 §11, E1).
    Tempo(TempoMark),
    /// The key at the start of the score, at concert pitch.
    Key(Key),
    /// The clef at the start of a staff.
    Clef {
        /// The staff.
        staff: StaffId,
        /// The clef.
        clef: Clef,
    },
    /// The bar-numbering style (ADR-0025 F9).
    Numbering(BarNumbering),
    /// The global spacing (ADR-0060).
    Spacing(Spacing),
}

/// A primitive edit (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Edit {
    /// Puts a new object in its place. Its ID must have been handed out by the document's counter
    /// and must not be in use.
    Insert(Object),
    /// Takes an object out.
    Remove(ObjectRef),
    /// Gives an existing object (the same ID) a new content or a new place.
    Replace(Object),
    /// Inserts empty bars before the bar at `at` (`at` = the number of bars appends them), with
    /// these new IDs and the meter map data of `meter` (whose count must be `ids.len()`). Every
    /// voice gains an empty chunk per bar.
    InsertBars {
        /// Where the new bars go.
        at: BarIndex,
        /// Their IDs, in order.
        ids: Vec<BarId>,
        /// Their meter map data (an empty span for plain new bars).
        meter: BarSpan,
    },
    /// Removes the `count` bars from `at` on. They must carry nothing: no event in any voice, and
    /// no mark, spanner end or form marking anchored on them (the command that deletes bars first
    /// removes or moves what is there, ADR-0026 §6).
    RemoveBars {
        /// The first bar removed.
        at: BarIndex,
        /// How many bars are removed.
        count: u32,
    },
    /// Edits the meter map's source data.
    Meter(MeterEdit),
    /// Sets one of the values the document has once.
    SetInitial(Initial),
    /// Sets the offsets of `note` in one pass in the table of `instrument` (ADR-0028 §5);
    /// [`PerformanceOffsets::NONE`] removes the entry. Its inverse sets the previous value.
    ///
    /// Only the instrument is checked (its table goes and comes back with its track). The note is not: following the rule
    /// "an insertion checks only what no other edit can take away" (module docs), the undo of a
    /// command that deleted a note puts the note back first and then its entries, while a
    /// transaction may set an entry before inserting the note in raw edits. The commands keep
    /// the entries attached to existing notes, and `Document::validate` checks it.
    SetPassOffsets {
        /// The instrument whose table holds the entry.
        instrument: InstrumentId,
        /// The notehead.
        note: NoteId,
        /// The pass index of its notes.
        pass: u32,
        /// The new offsets, or `NONE` to remove the entry.
        offsets: PerformanceOffsets,
    },
    /// Sets the project's tolerance threshold (`track: None`) or a track's override, or removes the
    /// override (`tolerance: None`) (ADR-0028 §1). Its inverse sets the previous value.
    SetTolerance {
        /// The track, or `None` for the project value.
        track: Option<TrackId>,
        /// The threshold, or `None` to remove a track's override.
        tolerance: Option<Tolerance>,
    },
    /// Sets the name and the short name of a track's instrument (ADR-0068 AC1, AC8), both at once:
    /// they are changed together in one dialog, and one edit keeps them one step. Its inverse sets
    /// the previous two.
    SetNames {
        /// The track.
        track: TrackId,
        /// The full name.
        name: Box<str>,
        /// The short name; empty for none.
        abbreviation: Box<str>,
    },
}

impl Edit {
    /// An estimate of the memory this edit holds, in bytes: its own size plus what it owns on the
    /// heap. The history adds these up to stay within its memory limit (ADR-0026 §3). O(size of
    /// the edit's data).
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        let owned = match self {
            Self::Insert(object) | Self::Replace(object) => object.heap_bytes(),
            Self::InsertBars { ids, meter, .. } => {
                ids.len().saturating_mul(size_of::<BarId>()).saturating_add(
                    span_entries(meter).saturating_mul(size_of::<(BarIndex, MeterChange)>()),
                )
            }
            Self::Meter(MeterEdit::Span { span, .. }) => {
                span_entries(span).saturating_mul(size_of::<(BarIndex, MeterChange)>())
            }
            Self::SetNames {
                name, abbreviation, ..
            } => name.len().saturating_add(abbreviation.len()),
            Self::Remove(_)
            | Self::RemoveBars { .. }
            | Self::Meter(_)
            | Self::SetInitial(_)
            | Self::SetPassOffsets { .. }
            | Self::SetTolerance { .. } => 0,
        };
        size_of::<Self>().saturating_add(owned)
    }
}

/// How many source entries a span holds, of every kind: what its vectors cost in the history's
/// estimate (each entry is counted at the size of the largest kind, a meter change). O(1).
fn span_entries(span: &BarSpan) -> usize {
    span.meter_changes()
        .len()
        .saturating_add(span.irregular_bars().len())
        .saturating_add(span.bar_groupings().len())
        .saturating_add(span.uncounted_bars().len())
        .saturating_add(span.numbering_restarts().len())
}

// ------------------------------------------------------------------------------------------------
// Applying an edit
// ------------------------------------------------------------------------------------------------

/// Inserts `item` into a list kept sorted by `key`, before the first element with a larger or
/// equal key. The keys used here all end with the object's ID, so they are unique and the result
/// does not depend on the order of the insertions. O(log n) comparisons, O(n) to shift.
fn insert_sorted<T, K: Ord>(list: &mut Vec<T>, item: T, key: impl Fn(&T) -> K) {
    let k = key(&item);
    let at = list.partition_point(|x| key(x) < k);
    list.insert(at, item);
}

/// The ties that start from the noteheads of an event, as (source, target) pairs: what the
/// backward tie index (`Document::tie_index`) records for it. O(noteheads); allocates only for an
/// event with ties (most events have none, and an empty `Vec` does not allocate).
fn outgoing_ties(placed: &PlacedEvent) -> Vec<(NoteId, NoteId)> {
    placed
        .event()
        .chord()
        .into_iter()
        .flat_map(Chord::notes)
        .filter_map(|note| match note.tie() {
            Tie::To(target) => Some((note.id(), target)),
            Tie::None | Tie::LetRing => None,
        })
        .collect()
}

impl Document {
    /// Applies one primitive edit, records what it changed in `changes`, and returns its inverse.
    /// On error nothing changed. See the module documentation for what is checked.
    ///
    /// # Complexity
    /// Events: O(1) average for the indices + O(voices) + O(k) for the chunk (k events in it).
    /// Marks and spanners: O(n) in their list (tens to hundreds). Bars: O(B × V) pointer moves for
    /// B bars and V voices, plus the meter map's O(m log m) rebuild. Never O(events of the score).
    ///
    /// # Errors
    /// The typed [`DocumentError`] of the first check that fails.
    pub(crate) fn apply_edit(
        &mut self,
        edit: Edit,
        changes: &mut ChangeSet,
    ) -> Result<Edit, DocumentError> {
        match edit {
            Edit::Insert(object) => {
                let name = object.reference();
                self.insert_object(object, changes)?;
                Ok(Edit::Remove(name))
            }
            Edit::Remove(name) => Ok(Edit::Insert(self.remove_object(name, changes)?)),
            Edit::Replace(object) => Ok(Edit::Replace(self.replace_object(object, changes)?)),
            Edit::InsertBars { at, ids, meter } => {
                self.insert_bars(at, &ids, &meter, changes)?;
                let count = u32::try_from(ids.len()).map_err(|_| DocumentError::TooManyBars)?;
                Ok(Edit::RemoveBars { at, count })
            }
            Edit::RemoveBars { at, count } => {
                let (ids, meter) = self.remove_bars(at, count, changes)?;
                Ok(Edit::InsertBars { at, ids, meter })
            }
            Edit::Meter(edit) => Ok(Edit::Meter(self.edit_meter(edit, changes)?)),
            Edit::SetInitial(initial) => Ok(Edit::SetInitial(self.set_initial(initial, changes)?)),
            Edit::SetPassOffsets {
                instrument,
                note,
                pass,
                offsets,
            } => {
                let previous = self.set_pass_offsets(instrument, note, pass, offsets, changes)?;
                Ok(Edit::SetPassOffsets {
                    instrument,
                    note,
                    pass,
                    offsets: previous,
                })
            }
            Edit::SetTolerance { track, tolerance } => {
                if let Some(id) = track
                    && self.track(id).is_none()
                {
                    return Err(DocumentError::UnknownTrack(id));
                }
                let previous = self.tolerance.set(track, tolerance)?;
                changes.tolerance();
                Ok(Edit::SetTolerance {
                    track,
                    tolerance: previous,
                })
            }
            Edit::SetNames {
                track,
                name,
                abbreviation,
            } => {
                let instrument = self
                    .tracks
                    .iter_mut()
                    .find(|t| t.id == track)
                    .map(|t| &mut t.instrument)
                    .ok_or(DocumentError::UnknownTrack(track))?;
                let name = std::mem::replace(&mut instrument.name, name.into());
                let abbreviation =
                    std::mem::replace(&mut instrument.abbreviation, abbreviation.into());
                changes.names();
                Ok(Edit::SetNames {
                    track,
                    name: name.into(),
                    abbreviation: abbreviation.into(),
                })
            }
        }
    }

    // --------------------------------------------------------------------------------------------
    // Finding objects
    // --------------------------------------------------------------------------------------------

    /// The track position of an instrument. O(tracks).
    fn track_of_instrument(&self, id: InstrumentId) -> Result<usize, DocumentError> {
        self.tracks
            .iter()
            .position(|t| t.instrument.id == id)
            .ok_or(DocumentError::UnknownInstrument(id))
    }

    /// The track position of the instrument owning a staff, and the staff's position in it.
    /// O(staves of the document).
    fn position_of_staff(&self, id: StaffId) -> Result<(usize, usize), DocumentError> {
        self.tracks
            .iter()
            .enumerate()
            .find_map(|(t, track)| {
                track
                    .instrument
                    .staves
                    .iter()
                    .position(|s| s.id == id)
                    .map(|s| (t, s))
            })
            .ok_or(DocumentError::UnknownStaff(id))
    }

    /// The track position of the instrument owning a voice, and the voice's position in it.
    /// O(1) average.
    pub(crate) fn position_of_voice(&self, id: VoiceId) -> Result<(usize, usize), DocumentError> {
        // The voice index (`Document::voice_index`): one hash lookup instead of a scan.
        self.voice_index
            .get(&id)
            .copied()
            .ok_or(DocumentError::UnknownVoice(id))
    }

    /// The position in its instrument's list of the object found by `find`, with the track
    /// position. O(objects of that kind in the document).
    fn find_in_instruments(
        &self,
        find: impl Fn(&crate::document::Instrument) -> Option<usize>,
    ) -> Option<(usize, usize)> {
        self.tracks
            .iter()
            .enumerate()
            .find_map(|(t, track)| find(&track.instrument).map(|i| (t, i)))
    }

    /// The object that holds the raw ID `raw`, by its kind, or `None` if no object of the document
    /// has it (F2.21c2b2b, ADR-0065 RD9): what a click on a drawn clef change, dynamic, barline…
    /// selected, as [`Selected::Object`](crate::Selected::Object) keeps it.
    ///
    /// # Why one function that tries every kind
    /// Every ID comes from the document's one counter, so a raw value names **at most one**
    /// object, whatever its kind: the first kind that holds it is the answer. The view keeps only
    /// the raw value of an item it drew (an `Item`'s target), so it cannot say which kind to ask.
    ///
    /// Events and notes are answered by [`Document::selectable`](crate::Document::selectable)
    /// before this is ever asked; they are still recognised here (`Event`), so the answer is
    /// complete. A notehead is not an [`ObjectRef`]: its raw value answers `None`.
    ///
    /// # Complexity
    /// O(objects of the document that have an ID): each kind is checked with
    /// [`contains`](Self::contains), whose lists are sorted by score position, not by ID, so a
    /// scan; O(1) average for bars, events and the first answers. Asked once per change of the
    /// selection (the screen reader's sentence), never while drawing. A derived index from raw
    /// ID to kind was rejected: it would duplicate what the lists already say, for a cost of
    /// microseconds once per click (the benchmark `object_lookup` measures it).
    #[must_use]
    pub fn object(&self, raw: NonZeroU64) -> Option<ObjectRef> {
        // Every typed ID is made from the raw value inside the crate; each candidate below names
        // the same raw value as a different kind, and `contains` says which kind really holds it.
        let candidates = [
            ObjectRef::Bar(BarId::from_counter(raw)),
            ObjectRef::Event(EventId::from_counter(raw)),
            ObjectRef::ClefChange(ClefId::from_counter(raw)),
            ObjectRef::Slur(SlurId::from_counter(raw)),
            ObjectRef::Dynamic(DynamicId::from_counter(raw)),
            ObjectRef::Hairpin(HairpinId::from_counter(raw)),
            ObjectRef::Ottava(OttavaId::from_counter(raw)),
            ObjectRef::Group(GroupId::from_counter(raw)),
            ObjectRef::TempoMark(TempoMarkId::from_counter(raw)),
            ObjectRef::Tuplet(TupletId::from_counter(raw)),
            ObjectRef::Volta(VoltaId::from_counter(raw)),
            ObjectRef::Marker(MarkerId::from_counter(raw)),
            ObjectRef::Jump(JumpId::from_counter(raw)),
            ObjectRef::BarRepeat(BarRepeatId::from_counter(raw)),
            ObjectRef::PassRule(PassRuleId::from_counter(raw)),
            ObjectRef::Break(BreakId::from_counter(raw)),
            ObjectRef::Voice(VoiceId::from_counter(raw)),
            ObjectRef::Track(TrackId::from_counter(raw)),
        ];
        if let Some(found) = candidates.into_iter().find(|name| self.contains(*name)) {
            return Some(found);
        }
        // Two kinds of ID name two kinds of object each: `contains` answers for both, so the
        // lists are asked directly to tell them apart.
        let key = KeyChangeId::from_counter(raw);
        if self.key_changes.as_slice().iter().any(|m| m.id() == key) {
            return Some(ObjectRef::KeyChange(key));
        }
        if self
            .instruments()
            .any(|i| i.key_overrides.as_slice().iter().any(|m| m.id() == key))
        {
            return Some(ObjectRef::KeyOverride(key));
        }
        let repeat = RepeatId::from_counter(raw);
        if self.form.repeat_starts.iter().any(|r| r.id() == repeat) {
            return Some(ObjectRef::RepeatStart(repeat));
        }
        if self.form.repeat_ends.iter().any(|r| r.id() == repeat) {
            return Some(ObjectRef::RepeatEnd(repeat));
        }
        None
    }

    /// Whether an object with this name exists. Used to refuse a duplicate ID. O(objects of that
    /// kind in the document) at worst; O(1) average for events.
    fn contains(&self, name: ObjectRef) -> bool {
        match name {
            ObjectRef::Bar(id) => self.bars.index_of(id).is_some(),
            ObjectRef::Voice(id) => self.voice_index.contains_key(&id),
            ObjectRef::Track(id) => self.track(id).is_some(),
            ObjectRef::Event(id) => self.events.contains_key(&id),
            ObjectRef::Tuplet(id) => self
                .instruments()
                .flat_map(|i| i.voices.iter())
                .any(|v| v.content.tuplets.contains_key(&id)),
            ObjectRef::Slur(id) => self.slur(id).is_some(),
            ObjectRef::Dynamic(id) => self
                .find_in_instruments(|i| i.dynamics.iter().position(|d| d.id() == id))
                .is_some(),
            ObjectRef::Hairpin(id) => self
                .find_in_instruments(|i| i.hairpins.iter().position(|h| h.id() == id))
                .is_some(),
            ObjectRef::Ottava(id) => self
                .find_in_instruments(|i| i.ottavas.iter().position(|o| o.id() == id))
                .is_some(),
            ObjectRef::TempoMark(id) => {
                self.initial_tempo.0 == id
                    || self.tempo_marks.as_slice().iter().any(|m| m.id() == id)
            }
            ObjectRef::ClefChange(id) => self
                .instruments()
                .flat_map(|i| i.staves.iter())
                .any(|s| s.clef_changes.as_slice().iter().any(|m| m.id() == id)),
            // Key changes and key overrides share their kind of ID.
            ObjectRef::KeyChange(id) | ObjectRef::KeyOverride(id) => {
                self.key_changes.as_slice().iter().any(|m| m.id() == id)
                    || self
                        .instruments()
                        .any(|i| i.key_overrides.as_slice().iter().any(|m| m.id() == id))
            }
            // Start and end repeats share their kind of ID.
            ObjectRef::RepeatStart(id) | ObjectRef::RepeatEnd(id) => {
                self.form.repeat_starts.iter().any(|r| r.id() == id)
                    || self.form.repeat_ends.iter().any(|r| r.id() == id)
            }
            ObjectRef::Volta(id) => self.form.voltas.iter().any(|v| v.id() == id),
            ObjectRef::Marker(id) => self.form.markers.iter().any(|m| m.id() == id),
            ObjectRef::Jump(id) => self.form.jumps.iter().any(|j| j.id() == id),
            ObjectRef::BarRepeat(id) => self
                .find_in_instruments(|i| i.bar_repeats.iter().position(|r| r.id() == id))
                .is_some(),
            ObjectRef::PassRule(id) => self
                .find_in_instruments(|i| i.pass_rules.iter().position(|r| r.id() == id))
                .is_some(),
            ObjectRef::Group(id) => self.group(id).is_some(),
            ObjectRef::Break(id) => self.breaks.iter().any(|b| b.id() == id),
            ObjectRef::BarSpacing(bar) => self.bar_spacing.contains_key(&bar),
            ObjectRef::Stem(event) => self.stems.contains_key(&event),
            ObjectRef::Spacing
            | ObjectRef::InitialTempo
            | ObjectRef::InitialKey
            | ObjectRef::InitialClef(_)
            | ObjectRef::Numbering => true,
        }
    }

    /// Checks that an object's ID was handed out by the counter and is not in use. O(as
    /// [`contains`](Self::contains)).
    fn check_new(&self, name: ObjectRef) -> Result<(), DocumentError> {
        // A bar's spacing factor has no ID: it is new when its bar has none (ADR-0060). A chord's
        // stem choice likewise, when its chord has none (ADR-0067).
        if let ObjectRef::BarSpacing(_) | ObjectRef::Stem(_) = name {
            return if self.contains(name) {
                Err(DocumentError::DuplicateObject(name))
            } else {
                Ok(())
            };
        }
        let raw = name.raw_id();
        // An ID the counter has not handed out yet would collide with a future object.
        if raw.is_none_or(|raw| !self.ids.has_issued(raw)) || self.contains(name) {
            return Err(DocumentError::DuplicateObject(name));
        }
        Ok(())
    }

    /// Records the cell (voice, bar) of `event` as changed, if the event is in the document: what
    /// an edit of the event's stem choice changes for engraving (ADR-0067). O(1) on average.
    fn mark_cell_of(&self, event: EventId, changes: &mut ChangeSet) {
        if let Some(location) = self.events.get(&event) {
            changes.cell(location.voice, location.bar);
        }
    }

    /// Checks a (bar, offset) point: the bar exists and the offset is not negative. Returns the
    /// bar's index. O(1) average.
    pub(crate) fn check_point(&self, point: ScorePoint) -> Result<BarIndex, DocumentError> {
        let index = self.bar_index(point.bar)?;
        if point.offset.is_negative() {
            return Err(DocumentError::NegativeOffset);
        }
        Ok(index)
    }

    /// Checks a dynamic's (or hairpin's) placement against its instrument: the staff and the voice
    /// of the scope belong to it. O(staves + voices).
    fn check_placement(&self, t: usize, placement: DynamicPlacement) -> Result<(), DocumentError> {
        let instrument = &self
            .tracks
            .get(t)
            .ok_or(DocumentError::inconsistent())?
            .instrument;
        if instrument.staff(placement.staff).is_none() {
            return Err(DocumentError::StaffOfAnotherInstrument(placement.staff));
        }
        if let DynamicScope::Voice(voice) = placement.scope
            && instrument.voice(voice).is_none()
        {
            return Err(DocumentError::VoiceOfAnotherInstrument(voice));
        }
        Ok(())
    }

    // --------------------------------------------------------------------------------------------
    // Insert
    // --------------------------------------------------------------------------------------------

    /// Puts an object in its place (see [`Edit::Insert`]), after checking that its ID was handed
    /// out by the counter and names nothing yet. On error nothing changed.
    fn insert_object(
        &mut self,
        object: Object,
        changes: &mut ChangeSet,
    ) -> Result<(), DocumentError> {
        self.check_new(object.reference())?;
        self.place_object(object, changes)
    }

    /// [`insert_object`](Self::insert_object) without the check that the object's ID was handed
    /// out and is not in use: for the builder, whose objects get IDs it has just taken from the
    /// counter, so they are new by construction (and the check would cost a scan of the
    /// object's list for every dynamic, hairpin or mark of a document being built). Every other
    /// rule of the edit layer applies: the builder and the commands share them.
    /// On error nothing changed.
    pub(crate) fn place_object(
        &mut self,
        object: Object,
        changes: &mut ChangeSet,
    ) -> Result<(), DocumentError> {
        let name = object.reference();
        // The instrument whose loudness changes, for playback (ADR-0027 §14 H11): read before the
        // object is moved into the document.
        let loudness = object.loudness_instrument();
        // The passage of an ottava line, for engraving (F2.19c2a O6), read for the same reason.
        let reach = object.ottava_reach();
        // The bar of a forced break, for engraving (ADR-0059), read for the same reason.
        let broken = object.break_bar();
        match object {
            Object::Event {
                voice,
                bar,
                placed,
                place,
            } => self.insert_event(voice, bar, placed, place, changes)?,
            Object::Tuplet { voice, id, tuplet } => self.place_tuplet(voice, id, tuplet)?,
            Object::Slur { instrument, slur } => self.place_slur(instrument, slur)?,
            Object::Dynamic {
                instrument,
                dynamic,
            } => self.place_dynamic(instrument, dynamic)?,
            Object::Hairpin {
                instrument,
                hairpin,
            } => self.place_hairpin(instrument, hairpin)?,
            Object::Ottava(ottava) => self.place_ottava(ottava)?,
            Object::TempoMark(mark) => self.place_tempo_mark(mark)?,
            Object::ClefChange { staff, mark } => self.place_clef_change(staff, mark)?,
            Object::KeyChange(mark) => self.place_key_change(mark)?,
            Object::KeyOverride { instrument, mark } => {
                self.place_key_override(instrument, mark)?;
            }
            Object::RepeatStart(repeat) => self.place_repeat_start(repeat)?,
            Object::RepeatEnd(repeat) => self.place_repeat_end(repeat)?,
            Object::Volta(volta) => self.place_volta(volta)?,
            Object::Marker(marker) => self.place_marker(marker)?,
            Object::Jump(jump) => self.place_jump(jump)?,
            Object::BarRepeat(repeat) => self.place_bar_repeat(repeat)?,
            Object::PassRule { instrument, rule } => self.place_pass_rule(instrument, rule)?,
            Object::Group(group) => self.place_group(group)?,
            Object::Break(b) => self.place_break(b)?,
            Object::BarSpacing { bar, factor } => {
                if self.bars.index_of(bar).is_none() {
                    return Err(DocumentError::UnknownBar(bar));
                }
                self.bar_spacing.insert(bar, factor);
            }
            Object::Stem { event, direction } => {
                // The chord's cell is drawn again with the new direction. A missing event marks
                // nothing: this is the undo of a command that deleted the chord, and putting the
                // chord back marks its cell (see the variant's documentation).
                self.mark_cell_of(event, changes);
                self.stems.insert(event, direction);
            }
            Object::Voice { id, home_staff } => self.place_voice(id, home_staff)?,
            Object::Track { at, track } => self.place_track(at, *track, changes)?,
        }
        if let Some(instrument) = loudness {
            changes.dynamics(instrument);
        }
        if let Some(reach) = reach {
            changes.ottava(reach);
        }
        if let Some(bar) = broken {
            changes.break_at(bar);
        }
        changes.insert(name);
        Ok(())
    }

    /// Places a tuplet in `voice`: its parent, if any, must exist and the nesting stay within
    /// [`MAX_TUPLET_DEPTH`]. Part of [`place_object`](Self::place_object). O(voices) to find the
    /// voice, O(depth) for the nesting, O(1) average for the insertion in the tuplet table.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_tuplet(
        &mut self,
        voice: VoiceId,
        id: TupletId,
        tuplet: Tuplet,
    ) -> Result<(), DocumentError> {
        let (t, v) = self.position_of_voice(voice)?;
        let content = &self.voice_at(t, v)?.content;
        if let Some(parent) = tuplet.parent() {
            if !content.tuplets.contains_key(&parent) {
                return Err(DocumentError::UnknownTuplet(parent));
            }
            if content.depth_of(parent) >= MAX_TUPLET_DEPTH {
                return Err(DocumentError::TupletTooDeep);
            }
        }
        self.voice_at_mut(t, v)?.content.tuplets.insert(id, tuplet);
        Ok(())
    }

    /// Places a slur of `instrument` (never from an event to itself) and indexes both its ends.
    /// Part of [`place_object`](Self::place_object). O(log n) to find the place in the n slurs of
    /// the instrument, O(n) to shift the later ones; O(1) average for the index of its two ends.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_slur(&mut self, instrument: InstrumentId, slur: Slur) -> Result<(), DocumentError> {
        if slur.start() == slur.end() {
            return Err(DocumentError::SlurToItself);
        }
        let t = self.track_of_instrument(instrument)?;
        let slurs = &mut self.track_at_mut(t)?.instrument.slurs;
        insert_sorted(slurs, slur, Slur::id);
        for end in [slur.start(), slur.end()] {
            index_slur(&mut self.slur_index, end, slur.id());
        }
        Ok(())
    }

    /// Places a dynamic of `instrument`, at most one of a scope at one point (ADR-0024 §8). Part of
    /// [`place_object`](Self::place_object). O(log n + d) for the duplicate check (a binary search,
    /// then the d dynamics at that point), O(n) to shift the later ones in the n dynamics of the
    /// instrument.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_dynamic(
        &mut self,
        instrument: InstrumentId,
        dynamic: Dynamic,
    ) -> Result<(), DocumentError> {
        self.check_point(dynamic.at())?;
        let t = self.track_of_instrument(instrument)?;
        self.check_placement(t, dynamic.placement())?;
        let Self { bars, tracks, .. } = self;
        let list = &mut tracks
            .get_mut(t)
            .ok_or(DocumentError::UnknownInstrument(instrument))?
            .instrument
            .dynamics;
        let at = point_key(bars, dynamic.at());
        // At most one dynamic of a scope at one point (rule of the builder, ADR-0024 §8). The list
        // is sorted by point (`insert_sorted` below), so a binary search finds the dynamics at
        // `at` and only those are compared: O(log n + d) for d dynamics at that point, instead of
        // a scan of the whole list with a bar lookup per dynamic (the benchmark gate measured that
        // scan as the largest cost of `add_dynamic`, second codebase review, 2026-11-09).
        let first = list.partition_point(|d| point_key(bars, d.at()) < at);
        if list
            .iter()
            .skip(first)
            .take_while(|d| point_key(bars, d.at()) == at)
            .any(|d| d.placement().scope == dynamic.placement().scope)
        {
            return Err(DocumentError::DuplicateMark);
        }
        insert_sorted(list, dynamic, |d| (point_key(bars, d.at()), d.id()));
        Ok(())
    }

    /// Places a hairpin of `instrument`, which must go forwards in score order. Part of
    /// [`place_object`](Self::place_object). O(log n) to find the place in the n hairpins of the
    /// instrument, O(n) to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_hairpin(
        &mut self,
        instrument: InstrumentId,
        hairpin: Hairpin,
    ) -> Result<(), DocumentError> {
        self.check_point(hairpin.start())?;
        self.check_point(hairpin.end())?;
        if point_key(&self.bars, hairpin.end()) <= point_key(&self.bars, hairpin.start()) {
            return Err(DocumentError::HairpinNotForward);
        }
        let t = self.track_of_instrument(instrument)?;
        self.check_placement(t, hairpin.placement())?;
        let Self { bars, tracks, .. } = self;
        let list = &mut tracks
            .get_mut(t)
            .ok_or(DocumentError::UnknownInstrument(instrument))?
            .instrument
            .hairpins;
        insert_sorted(list, hairpin, |h| (point_key(bars, h.start()), h.id()));
        Ok(())
    }

    /// Places an ottava line in the list of the instrument owning its staff; it must go forwards
    /// in score order. That it does not overlap another line of its staff is a musical rule,
    /// checked by the local check of the command and by `validate` (rule 6b), not here: a
    /// transaction may pass through an overlap (two lines moved one after the other), see the
    /// module documentation. Part of [`place_object`](Self::place_object). O(staves of the
    /// document) to find the staff, O(log n) to find the place in the n lines of the instrument,
    /// O(n) to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_ottava(&mut self, ottava: Ottava) -> Result<(), DocumentError> {
        self.check_point(ottava.start())?;
        self.check_point(ottava.end())?;
        if point_key(&self.bars, ottava.end()) <= point_key(&self.bars, ottava.start()) {
            return Err(DocumentError::OttavaNotForward);
        }
        let (t, _) = self.position_of_staff(ottava.staff())?;
        let Self { bars, tracks, .. } = self;
        let list = &mut tracks
            .get_mut(t)
            .ok_or(DocumentError::UnknownStaff(ottava.staff()))?
            .instrument
            .ottavas;
        insert_sorted(list, ottava, |o| (point_key(bars, o.start()), o.id()));
        Ok(())
    }

    /// Places a tempo mark; the start of the score holds the initial tempo, not a mark. Part of
    /// [`place_object`](Self::place_object). O(log n) to find the place in the n tempo marks, O(n)
    /// to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_tempo_mark(
        &mut self,
        mark: Mark<TempoMarkId, TempoMark>,
    ) -> Result<(), DocumentError> {
        let index = self.check_point(mark.point())?;
        if let Some(TempoMarkChange::Gradual(gradual)) = mark.value().change() {
            self.check_point(gradual.end)?;
        }
        if index == BarIndex::FIRST && mark.offset().is_zero() {
            return Err(DocumentError::DuplicateMark);
        }
        let Self {
            bars, tempo_marks, ..
        } = self;
        tempo_marks.insert(mark, bars)?;
        Ok(())
    }

    /// Places a clef change on `staff`; the start of the score holds the initial clef. Part of
    /// [`place_object`](Self::place_object). O(staves) to find the staff, O(log n) to find the
    /// place in its n clef changes, O(n) to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_clef_change(
        &mut self,
        staff: StaffId,
        mark: Mark<ClefId, Clef>,
    ) -> Result<(), DocumentError> {
        let index = self.check_point(mark.point())?;
        if index == BarIndex::FIRST && mark.offset().is_zero() {
            return Err(DocumentError::DuplicateMark);
        }
        let (t, s) = self.position_of_staff(staff)?;
        let Self { bars, tracks, .. } = self;
        tracks
            .get_mut(t)
            .and_then(|track| track.instrument.staves.get_mut(s))
            .ok_or(DocumentError::UnknownStaff(staff))?
            .clef_changes
            .insert(mark, bars)?;
        Ok(())
    }

    /// Places a key change; the start of the score holds the initial key. Part of
    /// [`place_object`](Self::place_object). O(log n) to find the place in the n key changes, O(n)
    /// to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_key_change(&mut self, mark: Mark<KeyChangeId, Key>) -> Result<(), DocumentError> {
        let index = self.check_point(mark.point())?;
        if index == BarIndex::FIRST && mark.offset().is_zero() {
            return Err(DocumentError::DuplicateMark);
        }
        let Self {
            bars, key_changes, ..
        } = self;
        key_changes.insert(mark, bars)?;
        Ok(())
    }

    /// Places a key override of `instrument`. Part of [`place_object`](Self::place_object). O(log
    /// n) to find the place in the n key overrides of the instrument, O(n) to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_key_override(
        &mut self,
        instrument: InstrumentId,
        mark: Mark<KeyChangeId, KeyOverride>,
    ) -> Result<(), DocumentError> {
        self.check_point(mark.point())?;
        let t = self.track_of_instrument(instrument)?;
        let Self { bars, tracks, .. } = self;
        tracks
            .get_mut(t)
            .ok_or(DocumentError::UnknownInstrument(instrument))?
            .instrument
            .key_overrides
            .insert(mark, bars)?;
        Ok(())
    }

    /// Places a repeat start, at most one per bar. Part of [`place_object`](Self::place_object).
    /// O(f) for the duplicate scan and the insertion in the f repeat starts (a handful).
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_repeat_start(&mut self, repeat: RepeatStart) -> Result<(), DocumentError> {
        let at = self.bar_index(repeat.bar())?.get();
        let Self { bars, form, .. } = self;
        if form.repeat_starts.iter().any(|r| bars.key(r.bar()) == at) {
            return Err(DocumentError::DuplicateMark);
        }
        insert_sorted(&mut form.repeat_starts, repeat, |r| bars.key(r.bar()));
        Ok(())
    }

    /// Places a repeat end, at most one per bar, played 2 ..= [`MAX_PLAYS`] times. Part of
    /// [`place_object`](Self::place_object). O(f) for the duplicate scan and the insertion in the f
    /// repeat ends (a handful).
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_repeat_end(&mut self, repeat: RepeatEnd) -> Result<(), DocumentError> {
        if !(2..=MAX_PLAYS).contains(&repeat.times()) {
            return Err(DocumentError::PlaysOutOfRange(repeat.times()));
        }
        let at = self.bar_index(repeat.bar())?.get();
        let Self { bars, form, .. } = self;
        if form.repeat_ends.iter().any(|r| bars.key(r.bar()) == at) {
            return Err(DocumentError::DuplicateMark);
        }
        insert_sorted(&mut form.repeat_ends, repeat, |r| bars.key(r.bar()));
        Ok(())
    }

    /// Places a volta over a forward run of bars, for at least one pass. Part of
    /// [`place_object`](Self::place_object). O(log v) to find the place in the v voltas, O(v) to
    /// shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_volta(&mut self, volta: Volta) -> Result<(), DocumentError> {
        let first = self.bar_index(volta.first())?;
        let last = self.bar_index(volta.last())?;
        if last < first {
            return Err(DocumentError::VoltaNotForward);
        }
        if volta.passes().is_empty() {
            return Err(DocumentError::EmptyPassSet);
        }
        let Self { bars, form, .. } = self;
        insert_sorted(&mut form.voltas, volta, |v| (bars.key(v.first()), v.id()));
        Ok(())
    }

    /// Places a marker, at most one per bar and side (start or end). Part of
    /// [`place_object`](Self::place_object). O(f) for the duplicate scan and the insertion in the f
    /// markers (a handful).
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_marker(&mut self, marker: Marker) -> Result<(), DocumentError> {
        let at = self.bar_index(marker.bar())?.get();
        let Self { bars, form, .. } = self;
        // Score order of markers: bar, then the start side before the end side.
        let key = |m: &Marker| (bars.key(m.bar()), u8::from(!m.kind().at_start()));
        let own = (at, u8::from(!marker.kind().at_start()));
        if form.markers.iter().any(|m| key(m) == own) {
            return Err(DocumentError::DuplicateMark);
        }
        insert_sorted(&mut form.markers, marker, key);
        Ok(())
    }

    /// Places a forced break (ADR-0059) in the document's list, sorted by ID. Part of
    /// [`place_object`](Self::place_object).
    ///
    /// # What it checks
    /// Only that its bar exists, so that no break ever names a bar the document does not have
    /// (bars are removed only by `RemoveBars`, which refuses bars that still carry a break). That
    /// the bar is not the first and has no other break are the rules of the command and of
    /// `validate` (rule 15), checked when the transaction ends.
    ///
    /// # Complexity
    /// O(log bars) for the bar, O(k) to insert among the k breaks (a handful).
    ///
    /// # Errors
    /// [`DocumentError::UnknownBar`]; on error nothing changed.
    fn place_break(&mut self, b: SystemBreak) -> Result<(), DocumentError> {
        if self.bars.index_of(b.bar()).is_none() {
            return Err(DocumentError::UnknownBar(b.bar()));
        }
        insert_sorted(&mut self.breaks, b, SystemBreak::id);
        Ok(())
    }

    /// Places an instrument group (ADR-0058) in the document's list, sorted by ID. Part of
    /// [`place_object`](Self::place_object).
    ///
    /// # What it checks
    /// Only that both tracks exist: a track is removed only when no group starts or ends on it
    /// ([`take_track`](Self::take_track)), so by the module's rule an insertion may rely on them,
    /// and undo can always put a group back. Whether the first track comes before the last, and whether the
    /// group overlaps another one, are musical rules of the commands and of `validate` (rule 14):
    /// a transaction may pass through a state where two groups overlap (a bracket moved down
    /// before its neighbour is moved too), and only its end must be valid.
    ///
    /// # Complexity
    /// O(tracks) to find the two tracks, O(g) to insert among the g groups (a handful).
    ///
    /// # Errors
    /// [`DocumentError::UnknownTrack`]; on error nothing changed.
    fn place_group(&mut self, group: Group) -> Result<(), DocumentError> {
        for track in [group.first(), group.last()] {
            if self.track(track).is_none() {
                return Err(DocumentError::UnknownTrack(track));
            }
        }
        // IDs only grow, so a new group usually goes at the end; a group put back by undo goes
        // back between the same neighbours, since the key is its ID.
        insert_sorted(&mut self.groups, group, Group::id);
        Ok(())
    }

    /// Appends an empty voice `id` to the instrument owning `home_staff` (F2.22c2a, ADR-0066
    /// precision M2), with one empty chunk per bar, and records it in the voice index. Part of
    /// [`place_object`](Self::place_object).
    ///
    /// # Why only at the end, and only empty
    /// The voice index (`Document::voice_index`) stores each voice's position in its instrument,
    /// and the engraver orders the voices sharing a staff by that position (stems up for the
    /// first, third…). Appending never moves a voice that already exists, so nothing derived
    /// from the old positions goes stale; and an empty voice draws and plays nothing, so the edit
    /// itself changes no cell. Its inverse, [`take_voice`](Self::take_voice), removes only the
    /// last voice and only when empty: undo always meets the voice in that state, because the
    /// edits that filled it are undone first.
    ///
    /// # Complexity
    /// O(staves of the document) to find the instrument, O(bars) for the empty chunks (pointer
    /// copies, one allocation), O(1) average for the index.
    ///
    /// # Errors
    /// [`DocumentError::UnknownStaff`], [`DocumentError::TooManyVoices`]; on error nothing
    /// changed.
    fn place_voice(&mut self, id: VoiceId, home_staff: StaffId) -> Result<(), DocumentError> {
        let (t, _) = self.position_of_staff(home_staff)?;
        let bars = self.bars.len();
        let voices = &mut self.track_at_mut(t)?.instrument.voices;
        if voices.len() >= crate::document::MAX_VOICES_PER_INSTRUMENT {
            return Err(DocumentError::TooManyVoices);
        }
        let v = voices.len();
        voices.push(crate::document::Voice {
            id,
            home_staff,
            content: VoiceContent::with_bars(bars),
        });
        self.voice_index.insert(id, (t, v));
        Ok(())
    }

    /// Removes the voice `id`, the inverse of [`place_voice`](Self::place_voice), and returns it
    /// as an [`Object::Voice`]. Part of [`remove_object`](Self::remove_object).
    ///
    /// Refused unless it is the **last** voice of its instrument (the positions of the others
    /// must not move) and **empty**: no event in any chunk, no tuplet, and no dynamic, hairpin
    /// or pass rule that applies to it alone, since those name it and inserting them back (an undo) checks that
    /// it exists. That keeps the module's rule: what an insertion relies on is never taken away
    /// by another edit.
    ///
    /// # Complexity
    /// O(bars) to check the chunks, O(dynamics + hairpins + pass rules of the instrument) for
    /// their scopes.
    ///
    /// # Errors
    /// [`DocumentError::UnknownObject`]; [`DocumentError::VoiceNotRemovable`] for a voice that is
    /// not the last of its instrument or is not empty. On error nothing changed.
    fn take_voice(&mut self, id: VoiceId) -> Result<Object, DocumentError> {
        let (t, v) = self
            .voice_index
            .get(&id)
            .copied()
            .ok_or(DocumentError::UnknownObject(ObjectRef::Voice(id)))?;
        let instrument = &self.track_at(t)?.instrument;
        let voice = self.voice_at(t, v)?;
        let last = v.checked_add(1) == Some(instrument.voices.len());
        let empty = voice.content.tuplets.is_empty()
            && voice.content.chunks.iter().all(|c| c.events().is_empty());
        let named = |scope: DynamicScope| scope == DynamicScope::Voice(id);
        let unnamed = !instrument
            .dynamics
            .iter()
            .any(|d| named(d.placement().scope))
            && !instrument
                .hairpins
                .iter()
                .any(|h| named(h.placement().scope))
            && !instrument.pass_rules.iter().any(|r| named(r.scope()));
        if !(last && empty && unnamed) {
            return Err(DocumentError::VoiceNotRemovable(id));
        }
        let home_staff = voice.home_staff;
        self.track_at_mut(t)?.instrument.voices.pop();
        self.voice_index.remove(&id);
        Ok(Object::Voice { id, home_staff })
    }

    /// Checks that a track may be inserted at position `at`: at most one past the last, with room
    /// for one more track. O(1).
    ///
    /// # Errors
    /// [`DocumentError::TooManyTracks`], [`DocumentError::TrackPositionOutOfRange`].
    pub(crate) fn check_track_position(&self, at: usize) -> Result<(), DocumentError> {
        if self.tracks.len() >= crate::document::MAX_TRACKS {
            return Err(DocumentError::TooManyTracks);
        }
        if at > self.tracks.len() {
            return Err(DocumentError::TrackPositionOutOfRange(at));
        }
        Ok(())
    }

    /// Inserts a whole track at position `at` (F2.22e1, ADR-0068 IN2), moving the tracks from
    /// there on down by one, and records what it holds in the derived indices. Part of
    /// [`place_object`](Self::place_object).
    ///
    /// # What it checks
    /// The position, the number of tracks, one chunk per bar in every voice, and that none of its
    /// instrument, voices, events and noteheads is in the document already. What its music says is
    /// not looked at: the command that builds a new track writes rests only, and undo brings back a
    /// track that was valid when it went.
    ///
    /// # The voice index
    /// It stores the position of each voice's track, so every voice of the tracks below moves by
    /// one ([`reindex_voices_from`](Self::reindex_voices_from)).
    ///
    /// # Complexity
    /// O(objects of the track) average for the indices, O(tracks) pointer moves, O(voices of the
    /// tracks below).
    ///
    /// # Errors
    /// As [`check_track_position`](Self::check_track_position);
    /// [`DocumentError::DuplicateObject`]; [`DocumentError::TrackBarsMismatch`]. On error nothing
    /// changed.
    fn place_track(
        &mut self,
        at: u32,
        track: Track,
        changes: &mut ChangeSet,
    ) -> Result<(), DocumentError> {
        let t = usize::try_from(at).map_err(|_| DocumentError::TooManyTracks)?;
        self.check_track_position(t)?;
        let bars = self.bars.len();
        let instrument = &track.instrument;
        // Every check first, so that an error changes nothing.
        let duplicate = Err(DocumentError::DuplicateObject(ObjectRef::Track(track.id)));
        if self.instruments().any(|i| i.id == instrument.id) {
            return duplicate;
        }
        for voice in &instrument.voices {
            if voice.content.chunks.len() != bars {
                return Err(DocumentError::TrackBarsMismatch(track.id));
            }
            if self.voice_index.contains_key(&voice.id) {
                return duplicate;
            }
            for placed in voice.content.chunks.iter().flat_map(Chunk::events) {
                let event = placed.event();
                let known = |note: &Note| self.notes.contains_key(&note.id());
                if self.events.contains_key(&event.id())
                    || event.chord().is_some_and(|c| c.notes().any(known))
                {
                    return duplicate;
                }
            }
        }
        // Nothing can fail from here on.
        for voice in &instrument.voices {
            for (bar, chunk) in self.bars.order.iter().zip(&voice.content.chunks) {
                for placed in chunk.events() {
                    let id = placed.event().id();
                    self.events.insert(
                        id,
                        EventLocation {
                            voice: voice.id,
                            bar: *bar,
                        },
                    );
                    for note in placed.event().chord().into_iter().flat_map(Chord::notes) {
                        self.notes.insert(note.id(), id);
                    }
                    for (source, target) in outgoing_ties(placed) {
                        index_tie(&mut self.tie_index, source, target);
                    }
                }
            }
        }
        for slur in &instrument.slurs {
            for end in [slur.start(), slur.end()] {
                index_slur(&mut self.slur_index, end, slur.id());
            }
        }
        Self::note_track_form(&track, changes);
        self.tracks.insert(t, track);
        self.reindex_voices_from(t);
        Ok(())
    }

    /// Takes a whole track out, the inverse of [`place_track`](Self::place_track), and returns it
    /// as an [`Object::Track`] with its position. Part of [`remove_object`](Self::remove_object).
    ///
    /// Refused while a group starts or ends on it or it has a tolerance override: inserting those
    /// back checks that the track exists, so by the module's rule they must go first
    /// ([`Command::RemoveInstrument`](crate::Command::RemoveInstrument) sees to it). Its chords'
    /// stem choices are not checked, because inserting one never relies on its chord; the command
    /// removes them too, and rule 17 of `validate` would find one left behind.
    ///
    /// # Complexity
    /// O(objects of the track) average for the indices, O(groups), O(tracks) pointer moves,
    /// O(voices of the tracks below). The music itself is moved, never copied.
    ///
    /// # Errors
    /// [`DocumentError::UnknownObject`], [`DocumentError::TrackInUse`]; on error nothing changed.
    fn take_track(
        &mut self,
        id: TrackId,
        changes: &mut ChangeSet,
    ) -> Result<Object, DocumentError> {
        let t = self
            .track_position(id)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Track(id)))?;
        let grouped = self
            .groups
            .iter()
            .any(|g| g.first() == id || g.last() == id);
        if grouped || self.tolerance.track_override(id).is_some() {
            return Err(DocumentError::TrackInUse(id));
        }
        let at = u32::try_from(t).map_err(|_| DocumentError::TooManyTracks)?;
        let track = self.tracks.remove(t);
        for voice in &track.instrument.voices {
            self.voice_index.remove(&voice.id);
            for placed in voice.content.chunks.iter().flat_map(Chunk::events) {
                self.events.remove(&placed.event().id());
                for note in placed.event().chord().into_iter().flat_map(Chord::notes) {
                    self.notes.remove(&note.id());
                }
                for (source, target) in outgoing_ties(placed) {
                    unindex_tie(&mut self.tie_index, source, target);
                }
            }
        }
        for slur in &track.instrument.slurs {
            for end in [slur.start(), slur.end()] {
                unindex_slur(&mut self.slur_index, end, slur.id());
            }
        }
        Self::note_track_form(&track, changes);
        self.reindex_voices_from(t);
        Ok(Object::Track {
            at,
            track: Box::new(track),
        })
    }

    /// Reports the form as changed when `track` holds bar repeats or pass rules: they are form
    /// markings (ADR-0025 §6–7), kept in the instrument, and the unrolled path reads them, so
    /// they come and go with the track as if each had been inserted or removed. O(1).
    const fn note_track_form(track: &Track, changes: &mut ChangeSet) {
        if !track.instrument.bar_repeats.is_empty() || !track.instrument.pass_rules.is_empty() {
            changes.form();
        }
    }

    /// Records again where the voices of every track from position `from` on are, after a track
    /// was inserted or removed there. O(voices of those tracks) average.
    fn reindex_voices_from(&mut self, from: usize) {
        for (t, track) in self.tracks.iter().enumerate().skip(from) {
            for (v, voice) in track.instrument.voices.iter().enumerate() {
                self.voice_index.insert(voice.id, (t, v));
            }
        }
    }

    /// Places a jump, at most one per bar. Part of [`place_object`](Self::place_object). O(f) for
    /// the duplicate scan and the insertion in the f jumps (a handful).
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_jump(&mut self, jump: Jump) -> Result<(), DocumentError> {
        let at = self.bar_index(jump.bar())?.get();
        let Self { bars, form, .. } = self;
        if form.jumps.iter().any(|j| bars.key(j.bar()) == at) {
            return Err(DocumentError::DuplicateMark);
        }
        insert_sorted(&mut form.jumps, jump, |j| bars.key(j.bar()));
        Ok(())
    }

    /// Places a bar repeat on its staff: its count must be a whole number of its span. Part of
    /// [`place_object`](Self::place_object). O(staves) to find the staff, O(log n) to find the
    /// place in the n bar repeats of the instrument, O(n) to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_bar_repeat(&mut self, repeat: BarRepeat) -> Result<(), DocumentError> {
        self.bar_index(repeat.first())?;
        if repeat.count() == 0 || !repeat.count().is_multiple_of(repeat.span().bars()) {
            return Err(DocumentError::BarRepeatCount);
        }
        let (t, _) = self.position_of_staff(repeat.staff())?;
        let Self { bars, tracks, .. } = self;
        let list = &mut tracks
            .get_mut(t)
            .ok_or(DocumentError::UnknownStaff(repeat.staff()))?
            .instrument
            .bar_repeats;
        insert_sorted(list, repeat, |r| (bars.key(r.first()), r.id()));
        Ok(())
    }

    /// Places a pass rule of `instrument` (forwards, for at least one play, on one of its own
    /// voices when it names one). Part of [`place_object`](Self::place_object). O(log n) to find
    /// the place in the n pass rules of the instrument, O(n) to shift the later ones.
    ///
    /// # Errors
    /// As [`place_object`](Self::place_object); on error nothing changed.
    fn place_pass_rule(
        &mut self,
        instrument: InstrumentId,
        rule: PassRule,
    ) -> Result<(), DocumentError> {
        self.check_point(rule.start())?;
        self.check_point(rule.end())?;
        if point_key(&self.bars, rule.end()) <= point_key(&self.bars, rule.start()) {
            return Err(DocumentError::PassRuleNotForward);
        }
        if rule.plays().is_empty() {
            return Err(DocumentError::EmptyPassSet);
        }
        let t = self.track_of_instrument(instrument)?;
        let Self { bars, tracks, .. } = self;
        let target = &mut tracks
            .get_mut(t)
            .ok_or(DocumentError::UnknownInstrument(instrument))?
            .instrument;
        if let DynamicScope::Voice(voice) = rule.scope()
            && target.voice(voice).is_none()
        {
            return Err(DocumentError::VoiceOfAnotherInstrument(voice));
        }
        insert_sorted(&mut target.pass_rules, rule, |r| {
            (point_key(bars, r.start()), r.id())
        });
        Ok(())
    }

    /// Inserts an event into its chunk and the indices (see [`Object::Event`]). The event's own
    /// ID has been checked by the caller; its noteheads' IDs are checked here. On error nothing
    /// changed. O(voices + staves + k + noteheads).
    fn insert_event(
        &mut self,
        voice: VoiceId,
        bar: BarId,
        placed: PlacedEvent,
        place: Option<u32>,
        changes: &mut ChangeSet,
    ) -> Result<(), DocumentError> {
        let index = self.check_point(ScorePoint::new(bar, placed.offset()))?;
        let (t, v) = self.position_of_voice(voice)?;
        let track = self.track_at(t)?;
        let target = track
            .instrument
            .voices
            .get(v)
            .ok_or(DocumentError::UnknownVoice(voice))?;
        let staff = placed.event().staff();
        if track.instrument.staff(staff).is_none() {
            return Err(DocumentError::StaffOfAnotherInstrument(staff));
        }
        if let Some(tuplet) = placed.event().tuplet()
            && !target.content.tuplets.contains_key(&tuplet)
        {
            return Err(DocumentError::UnknownTuplet(tuplet));
        }
        // Every notehead needs an issued, unused ID, distinct from the chord's other noteheads.
        // Checked on the chord itself, without collecting the IDs: a chord has a handful of
        // noteheads, and loading a document places every event through here, where a temporary
        // list would cost an allocation per event.
        let id = placed.event().id();
        let chord = placed.event().chord();
        for (i, note) in chord.into_iter().flat_map(Chord::notes).enumerate() {
            let note = note.id();
            let repeated = chord
                .into_iter()
                .flat_map(Chord::notes)
                .take(i)
                .any(|earlier| earlier.id() == note);
            if repeated || self.notes.contains_key(&note) || !self.ids.has_issued(note.get()) {
                return Err(DocumentError::DuplicateObject(ObjectRef::Event(id)));
            }
        }
        // An exact place must keep the chunk sorted: checked before anything changes.
        let place = match place {
            None => None,
            Some(place) => {
                let place = usize::try_from(place).map_err(|_| DocumentError::PlaceOutOfOrder)?;
                let fits = self
                    .voice_at(t, v)?
                    .content
                    .chunks
                    .get(usize::try_from(index.get()).map_err(|_| DocumentError::TooManyBars)?)
                    .is_some_and(|chunk| chunk.fits_at(place, &placed));
                if !fits {
                    return Err(DocumentError::PlaceOutOfOrder);
                }
                Some(place)
            }
        };
        // Nothing can fail from here on: the indices first, read from the event while it is still
        // ours, then the event goes into its chunk.
        self.events.insert(id, EventLocation { voice, bar });
        for note in chord.into_iter().flat_map(Chord::notes) {
            self.notes.insert(note.id(), id);
            if let Tie::To(target) = note.tie() {
                index_tie(&mut self.tie_index, note.id(), target);
            }
        }
        let chunk = self.chunk_at_mut(t, v, index, bar)?;
        match place {
            None => chunk.insert(placed),
            // `fits_at` said yes and nothing changed the chunk since.
            Some(place) => {
                if !chunk.insert_at(place, placed) {
                    return Err(DocumentError::inconsistent());
                }
            }
        }
        changes.cell(voice, bar);
        Ok(())
    }

    // --------------------------------------------------------------------------------------------
    // Remove
    // --------------------------------------------------------------------------------------------

    /// Takes an object out and returns it, ready to be inserted back exactly where it was (see
    /// [`Edit::Remove`]). On error nothing changed.
    #[expect(
        clippy::too_many_lines,
        reason = "one short arm per kind of object: splitting the match would only scatter it"
    )]
    fn remove_object(
        &mut self,
        name: ObjectRef,
        changes: &mut ChangeSet,
    ) -> Result<Object, DocumentError> {
        let unknown = DocumentError::UnknownObject(name);
        let object = match name {
            ObjectRef::Event(id) => self.remove_event(id, changes)?,
            ObjectRef::Tuplet(id) => {
                let (t, v) = self
                    .tracks
                    .iter()
                    .enumerate()
                    .find_map(|(t, track)| {
                        track
                            .instrument
                            .voices
                            .iter()
                            .position(|v| v.content.tuplets.contains_key(&id))
                            .map(|v| (t, v))
                    })
                    .ok_or(unknown)?;
                let target = self.voice_at(t, v)?;
                // A tuplet still used by an event or by a nested tuplet stays: removing it would
                // leave references nothing can follow (see the module documentation).
                let in_use = target
                    .content
                    .chunks
                    .iter()
                    .any(|c| c.events().iter().any(|e| e.event().tuplet() == Some(id)))
                    || target
                        .content
                        .tuplets
                        .values()
                        .any(|t| t.parent() == Some(id));
                if in_use {
                    return Err(DocumentError::TupletInUse(id));
                }
                let voice = target.id;
                let tuplet = self
                    .voice_at_mut(t, v)?
                    .content
                    .tuplets
                    .remove(&id)
                    .ok_or(unknown)?;
                Object::Tuplet { voice, id, tuplet }
            }
            ObjectRef::Slur(id) => {
                let (t, i) = self
                    .find_in_instruments(|ins| ins.slurs.iter().position(|s| s.id() == id))
                    .ok_or(unknown)?;
                let instrument = self.track_at_mut(t)?;
                let slur = instrument.instrument.slurs.remove(i);
                let owner = instrument.instrument.id;
                for end in [slur.start(), slur.end()] {
                    unindex_slur(&mut self.slur_index, end, id);
                }
                Object::Slur {
                    instrument: owner,
                    slur,
                }
            }
            ObjectRef::Dynamic(id) => {
                let (t, i) = self
                    .find_in_instruments(|ins| ins.dynamics.iter().position(|d| d.id() == id))
                    .ok_or(unknown)?;
                let instrument = &mut self.track_at_mut(t)?.instrument;
                Object::Dynamic {
                    instrument: instrument.id,
                    dynamic: instrument.dynamics.remove(i),
                }
            }
            ObjectRef::Hairpin(id) => {
                let (t, i) = self
                    .find_in_instruments(|ins| ins.hairpins.iter().position(|h| h.id() == id))
                    .ok_or(unknown)?;
                let instrument = &mut self.track_at_mut(t)?.instrument;
                Object::Hairpin {
                    instrument: instrument.id,
                    hairpin: instrument.hairpins.remove(i),
                }
            }
            ObjectRef::Ottava(id) => {
                let (t, i) = self
                    .find_in_instruments(|ins| ins.ottavas.iter().position(|o| o.id() == id))
                    .ok_or(unknown)?;
                Object::Ottava(self.track_at_mut(t)?.instrument.ottavas.remove(i))
            }
            ObjectRef::TempoMark(id) => {
                Object::TempoMark(self.tempo_marks.remove(id).ok_or(unknown)?)
            }
            ObjectRef::ClefChange(id) => {
                let (t, s) = self
                    .tracks
                    .iter()
                    .enumerate()
                    .find_map(|(t, track)| {
                        track
                            .instrument
                            .staves
                            .iter()
                            .position(|s| s.clef_changes.as_slice().iter().any(|m| m.id() == id))
                            .map(|s| (t, s))
                    })
                    .ok_or(unknown)?;
                let staff = self
                    .track_at_mut(t)?
                    .instrument
                    .staves
                    .get_mut(s)
                    .ok_or(unknown)?;
                Object::ClefChange {
                    staff: staff.id,
                    mark: staff.clef_changes.remove(id).ok_or(unknown)?,
                }
            }
            ObjectRef::KeyChange(id) => {
                Object::KeyChange(self.key_changes.remove(id).ok_or(unknown)?)
            }
            ObjectRef::KeyOverride(id) => {
                let (t, _) = self
                    .find_in_instruments(|ins| {
                        ins.key_overrides
                            .as_slice()
                            .iter()
                            .position(|m| m.id() == id)
                    })
                    .ok_or(unknown)?;
                let instrument = &mut self.track_at_mut(t)?.instrument;
                Object::KeyOverride {
                    instrument: instrument.id,
                    mark: instrument.key_overrides.remove(id).ok_or(unknown)?,
                }
            }
            ObjectRef::RepeatStart(id) => {
                let i = self
                    .form
                    .repeat_starts
                    .iter()
                    .position(|r| r.id() == id)
                    .ok_or(unknown)?;
                Object::RepeatStart(self.form.repeat_starts.remove(i))
            }
            ObjectRef::RepeatEnd(id) => {
                let i = self
                    .form
                    .repeat_ends
                    .iter()
                    .position(|r| r.id() == id)
                    .ok_or(unknown)?;
                Object::RepeatEnd(self.form.repeat_ends.remove(i))
            }
            ObjectRef::Volta(id) => {
                let i = self
                    .form
                    .voltas
                    .iter()
                    .position(|v| v.id() == id)
                    .ok_or(unknown)?;
                Object::Volta(self.form.voltas.remove(i))
            }
            ObjectRef::Marker(id) => {
                let i = self
                    .form
                    .markers
                    .iter()
                    .position(|m| m.id() == id)
                    .ok_or(unknown)?;
                Object::Marker(self.form.markers.remove(i))
            }
            ObjectRef::Break(id) => {
                let i = self
                    .breaks
                    .iter()
                    .position(|b| b.id() == id)
                    .ok_or(unknown)?;
                Object::Break(self.breaks.remove(i))
            }
            ObjectRef::BarSpacing(bar) => Object::BarSpacing {
                bar,
                factor: self.bar_spacing.remove(&bar).ok_or(unknown)?,
            },
            ObjectRef::Stem(event) => {
                let direction = self.stems.remove(&event).ok_or(unknown)?;
                // The chord, if it is still there, is drawn again automatically; a chord already
                // gone (the editor clears its choice after deleting it) had its cell marked when
                // it went.
                self.mark_cell_of(event, changes);
                Object::Stem { event, direction }
            }
            ObjectRef::Voice(id) => self.take_voice(id)?,
            ObjectRef::Track(id) => self.take_track(id, changes)?,
            ObjectRef::Group(id) => {
                let i = self
                    .groups
                    .iter()
                    .position(|g| g.id() == id)
                    .ok_or(unknown)?;
                Object::Group(self.groups.remove(i))
            }
            ObjectRef::Jump(id) => {
                let i = self
                    .form
                    .jumps
                    .iter()
                    .position(|j| j.id() == id)
                    .ok_or(unknown)?;
                Object::Jump(self.form.jumps.remove(i))
            }
            ObjectRef::BarRepeat(id) => {
                let (t, i) = self
                    .find_in_instruments(|ins| ins.bar_repeats.iter().position(|r| r.id() == id))
                    .ok_or(unknown)?;
                Object::BarRepeat(self.track_at_mut(t)?.instrument.bar_repeats.remove(i))
            }
            ObjectRef::PassRule(id) => {
                let (t, i) = self
                    .find_in_instruments(|ins| ins.pass_rules.iter().position(|r| r.id() == id))
                    .ok_or(unknown)?;
                let instrument = &mut self.track_at_mut(t)?.instrument;
                Object::PassRule {
                    instrument: instrument.id,
                    rule: instrument.pass_rules.remove(i),
                }
            }
            // Bars go with `RemoveBars`; the values the document has once cannot be removed, only
            // set (`SetInitial`).
            ObjectRef::Bar(_)
            | ObjectRef::InitialTempo
            | ObjectRef::InitialKey
            | ObjectRef::InitialClef(_)
            | ObjectRef::Numbering
            | ObjectRef::Spacing => return Err(DocumentError::NotRemovable(name)),
        };
        if let Some(instrument) = object.loudness_instrument() {
            changes.dynamics(instrument);
        }
        if let Some(reach) = object.ottava_reach() {
            changes.ottava(reach);
        }
        if let Some(bar) = object.break_bar() {
            changes.break_at(bar);
        }
        changes.remove(name);
        Ok(object)
    }

    /// Takes an event out of its chunk and the indices, with its place in the chunk. On error
    /// nothing changed. O(1) average + O(voices) + O(k).
    fn remove_event(
        &mut self,
        id: EventId,
        changes: &mut ChangeSet,
    ) -> Result<Object, DocumentError> {
        let location = *self
            .events
            .get(&id)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Event(id)))?;
        let index = self.bar_index(location.bar)?;
        let (t, v) = self.position_of_voice(location.voice)?;
        let (place, placed) = self
            .chunk_at_mut(t, v, index, location.bar)?
            .remove(id)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Event(id)))?;
        self.events.remove(&id);
        if let Some(chord) = placed.event().chord() {
            for note in chord.notes() {
                self.notes.remove(&note.id());
                changes.notes_gone.push(note.id());
            }
        }
        for (source, target) in outgoing_ties(&placed) {
            unindex_tie(&mut self.tie_index, source, target);
        }
        changes.cell(location.voice, location.bar);
        Ok(Object::Event {
            voice: location.voice,
            bar: location.bar,
            placed,
            // A chunk holds far fewer than 2³² events.
            place: u32::try_from(place).ok(),
        })
    }

    // --------------------------------------------------------------------------------------------
    // Replace
    // --------------------------------------------------------------------------------------------

    /// Gives an existing object a new content or place, keeping its ID, and returns the old one
    /// (see [`Edit::Replace`]). On error nothing changed.
    ///
    /// # How
    /// An event that stays in the same chunk with the same sort key is replaced **in place**, so
    /// that its neighbours with the same key keep their order. Anything else is a removal followed
    /// by an insertion; if the insertion fails, the old object is put back exactly where it was
    /// (it fits there by construction) and the error is returned.
    fn replace_object(
        &mut self,
        object: Object,
        changes: &mut ChangeSet,
    ) -> Result<Object, DocumentError> {
        let name = object.reference();
        let mut scratch = ChangeSet::default();
        if let Object::Event {
            voice,
            bar,
            placed,
            place: None,
        } = &object
            && let Some(old) = self.replace_event_in_place(*voice, *bar, placed, &mut scratch)?
        {
            changes.absorb_effects(scratch);
            changes.replace(name);
            return Ok(old);
        }
        if let Object::Tuplet { voice, id, tuplet } = &object
            && let Some(old) = self.replace_tuplet_in_place(*voice, *id, *tuplet, &mut scratch)?
        {
            changes.absorb_effects(scratch);
            changes.replace(name);
            return Ok(old);
        }
        let old = self.remove_object(name, &mut scratch)?;
        if let Err(e) = self.insert_object(object, &mut scratch) {
            // Put the old object back where it was: it was there a moment ago, so it fits.
            self.insert_object(old, &mut ChangeSet::default())
                .map_err(|_| e)?;
            return Err(e);
        }
        changes.absorb_effects(scratch);
        changes.replace(name);
        Ok(old)
    }

    /// Replaces a tuplet in place when it stays in the same voice with the same parent, and
    /// returns the old one. Returns `None` (changing nothing) otherwise, so that the caller
    /// removes and inserts it instead, which a tuplet still in use refuses
    /// ([`DocumentError::TupletInUse`]): a tuplet with events never changes voice or parent.
    ///
    /// # Why in place
    /// A tuplet's ratio or look changes while its events stay in it (ADR-0026 X7): removing it
    /// first would be refused, since its events use it. The events themselves do not change, but
    /// their durations do (the ratio scales them), so every cell (voice, bar) holding an event
    /// inside the tuplet, directly or through nested tuplets, is recorded as changed: layout
    /// redraws them, and the local check looks for overlaps there.
    ///
    /// # Complexity
    /// O(voices) to find the voice, plus O(events of the voice × depth) to find the cells (at most
    /// [`MAX_TUPLET_DEPTH`] parent links per event).
    fn replace_tuplet_in_place(
        &mut self,
        voice: VoiceId,
        id: TupletId,
        tuplet: Tuplet,
        changes: &mut ChangeSet,
    ) -> Result<Option<Object>, DocumentError> {
        let Ok((t, v)) = self.position_of_voice(voice) else {
            return Ok(None);
        };
        let content = &self.voice_at(t, v)?.content;
        let Some(old) = content.tuplets.get(&id).copied() else {
            return Ok(None);
        };
        if old.parent() != tuplet.parent() {
            return Ok(None);
        }
        // Whether an event's innermost tuplet is `id` or nested in it.
        let inside = |innermost: TupletId| {
            let mut next = Some(innermost);
            while let Some(current) = next {
                if current == id {
                    return true;
                }
                next = content.tuplets.get(&current).and_then(|tu| tu.parent());
            }
            false
        };
        for (index, chunk) in content.chunks.iter().enumerate() {
            if chunk
                .events()
                .iter()
                .any(|e| e.event().tuplet().is_some_and(inside))
            {
                let bar = self
                    .bars
                    .ids()
                    .get(index)
                    .copied()
                    .ok_or(DocumentError::inconsistent())?;
                changes.cell(voice, bar);
            }
        }
        self.voice_at_mut(t, v)?.content.tuplets.insert(id, tuplet);
        Ok(Some(Object::Tuplet {
            voice,
            id,
            tuplet: old,
        }))
    }

    /// Replaces an event in place when it stays in the same chunk with the same (offset, slot)
    /// key, and returns the old event with its place. Returns `None` (changing nothing) when the
    /// event moves, so that the caller removes and inserts it instead. On error nothing changed.
    /// O(voices + k + noteheads).
    fn replace_event_in_place(
        &mut self,
        voice: VoiceId,
        bar: BarId,
        placed: &PlacedEvent,
        changes: &mut ChangeSet,
    ) -> Result<Option<Object>, DocumentError> {
        let id = placed.event().id();
        let location = *self
            .events
            .get(&id)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Event(id)))?;
        if location.voice != voice || location.bar != bar {
            return Ok(None);
        }
        let index = self.bar_index(bar)?;
        let (t, v) = self.position_of_voice(voice)?;
        let target = self.voice_at(t, v)?;
        let chunk_index = usize::try_from(index.get()).map_err(|_| DocumentError::TooManyBars)?;
        let chunk = target
            .content
            .chunks
            .get(chunk_index)
            .ok_or(DocumentError::UnknownBar(bar))?;
        let place = chunk
            .position_of(id)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Event(id)))?;
        let old = chunk
            .events()
            .get(place)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Event(id)))?;
        if old.order_key() != placed.order_key() {
            return Ok(None);
        }
        // The same checks as an insertion, minus the event's own ID (it is the same event).
        let staff = placed.event().staff();
        let instrument = &self.track_at(t)?.instrument;
        if instrument.staff(staff).is_none() {
            return Err(DocumentError::StaffOfAnotherInstrument(staff));
        }
        if let Some(tuplet) = placed.event().tuplet()
            && !target.content.tuplets.contains_key(&tuplet)
        {
            return Err(DocumentError::UnknownTuplet(tuplet));
        }
        let old_notes: Vec<_> = old
            .event()
            .chord()
            .map(|c| c.notes().map(Note::id).collect())
            .unwrap_or_default();
        let new_notes: Vec<_> = placed
            .event()
            .chord()
            .map(|c| c.notes().map(Note::id).collect())
            .unwrap_or_default();
        for (i, note) in new_notes.iter().enumerate() {
            let repeated = new_notes
                .get(..i)
                .is_some_and(|earlier| earlier.contains(note));
            let taken = self.notes.get(note).is_some_and(|owner| *owner != id);
            if repeated || taken || !self.ids.has_issued(note.get()) {
                return Err(DocumentError::DuplicateObject(ObjectRef::Event(id)));
            }
        }
        let slot = self
            .chunk_at_mut(t, v, index, bar)?
            .get_mut(id)
            .ok_or(DocumentError::UnknownObject(ObjectRef::Event(id)))?;
        let previous = std::mem::replace(slot, placed.clone());
        for note in old_notes {
            self.notes.remove(&note);
            if !new_notes.contains(&note) {
                changes.notes_gone.push(note);
            }
        }
        for note in new_notes {
            self.notes.insert(note, id);
        }
        for (source, target) in outgoing_ties(&previous) {
            unindex_tie(&mut self.tie_index, source, target);
        }
        for (source, target) in outgoing_ties(placed) {
            index_tie(&mut self.tie_index, source, target);
        }
        changes.cell(voice, bar);
        Ok(Some(Object::Event {
            voice,
            bar,
            placed: previous,
            place: u32::try_from(place).ok(),
        }))
    }

    // --------------------------------------------------------------------------------------------
    // Bars
    // --------------------------------------------------------------------------------------------

    /// Inserts empty bars (see [`Edit::InsertBars`]). On error nothing changed. O(B × V) pointer
    /// moves plus the meter map's rebuild.
    ///
    /// # A document without bars (F2.12a5b)
    /// The meter map shifts every entry at or after `at` by the bars inserted, and the command
    /// gives the new first bars a copy of the meter in force at the start, so with bars already
    /// there the old first bar keeps a redundant copy of it. A document without bars has only its
    /// initial meter (validation rule 13): shifted, that entry would land past the new last bar,
    /// where rule 13 forbids entries and the project file has no bar to name. So into a document
    /// without bars the new bars take the span's entries and the initial meter, which the span
    /// must agree with (it is copied into the span when the span has none at the first bar), and
    /// the shifted copy is dropped. A span with a different meter at the first bar is refused
    /// ([`DocumentError::BarSpanMismatch`]): undoing the insertion gives the first bar's meter
    /// back as the initial one ([`Self::remove_bars`]), so only an agreeing span keeps undo exact.
    fn insert_bars(
        &mut self,
        at: BarIndex,
        ids: &[BarId],
        meter: &BarSpan,
        changes: &mut ChangeSet,
    ) -> Result<(), DocumentError> {
        let position = usize::try_from(at.get()).map_err(|_| DocumentError::TooManyBars)?;
        let count = u32::try_from(ids.len()).map_err(|_| DocumentError::TooManyBars)?;
        if meter.count() != count {
            return Err(DocumentError::BarSpanMismatch);
        }
        let total = self.bars.len().checked_add(ids.len());
        if position > self.bars.len() || total.is_none_or(|n| n > crate::MAX_BARS) {
            return Err(DocumentError::TooManyBars);
        }
        // New, issued and distinct IDs.
        for (i, &id) in ids.iter().enumerate() {
            if ids.get(..i).is_some_and(|earlier| earlier.contains(&id)) {
                return Err(DocumentError::DuplicateObject(ObjectRef::Bar(id)));
            }
            self.check_new(ObjectRef::Bar(id))?;
        }
        // The meter map is all or nothing; once it has accepted, nothing below can fail.
        if self.bars.is_empty() {
            self.meter_map = self.meter_map_filled(meter)?;
        } else {
            self.meter_map.insert_bars(at, meter)?;
        }
        self.bars.insert(position, ids)?;
        for voice in self
            .tracks
            .iter_mut()
            .flat_map(|t| t.instrument.voices.iter_mut())
        {
            let chunks = &mut voice.content.chunks;
            let at = position.min(chunks.len());
            chunks.splice(at..at, std::iter::repeat_n(Chunk::EMPTY, ids.len()));
        }
        for &id in ids {
            changes.insert(ObjectRef::Bar(id));
        }
        changes.meter(at);
        Ok(())
    }

    /// The meter map of a document without bars once `meter`'s bars are in it (see
    /// [`Self::insert_bars`]): the span's entries, with the initial meter at the first bar. Works
    /// on a copy, so on error the document's map is untouched. O(entries) for the copy and the
    /// two rebuilds (one entry in the document's map, a few in the span).
    ///
    /// # Errors
    /// [`DocumentError::BarSpanMismatch`] when the span's first bar has another meter; the meter
    /// map's error if it refuses the span.
    fn meter_map_filled(&self, meter: &BarSpan) -> Result<MeterMap, DocumentError> {
        let initial = self
            .meter_map
            .meter_change_at(BarIndex::FIRST)
            .ok_or(DocumentError::inconsistent())?;
        let mut span = meter.clone();
        match span.meter_change_at(BarIndex::FIRST) {
            Some(first) if first != initial => return Err(DocumentError::BarSpanMismatch),
            Some(_) => {}
            None => {
                let _ = span.set_meter_change(BarIndex::FIRST, initial);
            }
        }
        let mut map = self.meter_map.clone();
        map.insert_bars(BarIndex::FIRST, &span)?;
        // The initial meter, shifted to just past the new bars: the only entry there (rule 13).
        let _shifted_copy = map.remove_bars(BarIndex::new(span.count()), 1)?;
        Ok(map)
    }

    /// Removes bars that carry nothing (see [`Edit::RemoveBars`]) and returns their IDs and meter
    /// map data. On error nothing changed. O(B × V) pointer moves, O(objects anchored on bars) for
    /// the check, plus the meter map's rebuild.
    ///
    /// # Removing every bar (F2.12a5b)
    /// Only undo does it (deleting bars always leaves one, ADR-0026 §6), taking back an insertion
    /// into a document without bars. The map must keep a meter at the start, so the first bar's
    /// meter becomes the initial one again: a copy of it is appended past the last bar before the
    /// bars go, and slides to the start when they do. With [`Self::insert_bars`]'s rule this is
    /// the exact inverse.
    fn remove_bars(
        &mut self,
        at: BarIndex,
        count: u32,
        changes: &mut ChangeSet,
    ) -> Result<(Vec<BarId>, BarSpan), DocumentError> {
        let start = usize::try_from(at.get()).map_err(|_| DocumentError::TooManyBars)?;
        let len = usize::try_from(count).map_err(|_| DocumentError::TooManyBars)?;
        let end = start
            .checked_add(len)
            .filter(|&end| end <= self.bars.len())
            .ok_or(DocumentError::TooManyBars)?;
        let removed: Vec<BarId> = self.bars.ids().get(start..end).unwrap_or(&[]).to_vec();
        let gone: IdSet<BarId> = removed.iter().copied().collect();
        self.check_bars_carry_nothing(start..end, &gone)?;
        // Removing the first bars brings the next bar to the very start, where the initial clef,
        // key and tempo are: a change at its start would collide with them.
        if start == 0
            && let Some(&next) = self.bars.ids().get(end)
        {
            self.check_nothing_at_start_of(next)?;
        }
        let meter = if start == 0 && end == self.bars.len() && len > 0 {
            let first = self
                .meter_map
                .meter_change_at(BarIndex::FIRST)
                .ok_or(DocumentError::inconsistent())?;
            let mut tail = BarSpan::empty(1);
            let _ = tail.set_meter_change(BarIndex::FIRST, first);
            // On a copy: all or nothing.
            let mut map = self.meter_map.clone();
            map.insert_bars(BarIndex::new(count), &tail)?;
            let meter = map.remove_bars(at, count)?;
            self.meter_map = map;
            meter
        } else {
            self.meter_map.remove_bars(at, count)?
        };
        self.bars.remove(start, len);
        for voice in self
            .tracks
            .iter_mut()
            .flat_map(|t| t.instrument.voices.iter_mut())
        {
            let chunks = &mut voice.content.chunks;
            let stop = end.min(chunks.len());
            chunks.drain(start.min(stop)..stop);
        }
        for &id in &removed {
            changes.remove(ObjectRef::Bar(id));
        }
        changes.meter(at);
        Ok((removed, meter))
    }

    /// Checks that the bars of `range` (whose IDs are the keys of `gone`) hold no event and that
    /// nothing is anchored on them. O(V × range + every mark, spanner and form marking).
    fn check_bars_carry_nothing(
        &self,
        range: std::ops::Range<usize>,
        gone: &IdSet<BarId>,
    ) -> Result<(), DocumentError> {
        let busy = |bar: BarId| -> Result<(), DocumentError> {
            if gone.contains(&bar) {
                Err(DocumentError::BarsNotEmpty(bar))
            } else {
                Ok(())
            }
        };
        for voice in self.instruments().flat_map(|i| i.voices.iter()) {
            for (offset, chunk) in voice
                .content
                .chunks
                .get(range.clone())
                .some_or(&[])
                .iter()
                .enumerate()
            {
                if !chunk.is_empty() {
                    let bar = self
                        .bars
                        .ids()
                        .get(range.start.saturating_add(offset))
                        .copied();
                    return Err(
                        bar.map_or(DocumentError::inconsistent(), DocumentError::BarsNotEmpty)
                    );
                }
            }
        }
        for mark in self.tempo_marks.as_slice() {
            busy(mark.bar())?;
            if let Some(TempoMarkChange::Gradual(gradual)) = mark.value().change() {
                busy(gradual.end.bar)?;
            }
        }
        if let Some(TempoMarkChange::Gradual(gradual)) = self.initial_tempo.1.change() {
            busy(gradual.end.bar)?;
        }
        for mark in self.key_changes.as_slice() {
            busy(mark.bar())?;
        }
        for instrument in self.instruments() {
            for staff in &instrument.staves {
                for mark in staff.clef_changes.as_slice() {
                    busy(mark.bar())?;
                }
            }
            for mark in instrument.key_overrides.as_slice() {
                busy(mark.bar())?;
            }
            for dynamic in &instrument.dynamics {
                busy(dynamic.at().bar)?;
            }
            for hairpin in &instrument.hairpins {
                busy(hairpin.start().bar)?;
                busy(hairpin.end().bar)?;
            }
            for ottava in &instrument.ottavas {
                busy(ottava.start().bar)?;
                busy(ottava.end().bar)?;
            }
            for repeat in &instrument.bar_repeats {
                busy(repeat.first())?;
            }
            for rule in &instrument.pass_rules {
                busy(rule.start().bar)?;
                busy(rule.end().bar)?;
            }
        }
        let form = &self.form;
        for bar in form
            .repeat_starts
            .iter()
            .map(RepeatStart::bar)
            .chain(form.repeat_ends.iter().map(RepeatEnd::bar))
            .chain(form.voltas.iter().flat_map(|v| [v.first(), v.last()]))
            .chain(form.markers.iter().map(Marker::bar))
            .chain(form.jumps.iter().map(Jump::bar))
        {
            busy(bar)?;
        }
        for b in &self.breaks {
            busy(b.bar())?;
        }
        // A bar's spacing factor goes before its bar (`crate::spacing::remove_bar_spacings_on`).
        for bar in self.bar_spacing.keys() {
            busy(*bar)?;
        }
        Ok(())
    }

    /// Checks that no clef, key or tempo change sits at the very start of `bar`, which is about to
    /// become the first bar of the score, and that no forced break stands on it (ADR-0059). O(staves + log of each list).
    fn check_nothing_at_start_of(&self, bar: BarId) -> Result<(), DocumentError> {
        let at_start = |b: BarId, offset: Duration| b == bar && offset.is_zero();
        let clash = self
            .tempo_marks
            .as_slice()
            .iter()
            .any(|m| at_start(m.bar(), m.offset()))
            || self
                .key_changes
                .as_slice()
                .iter()
                .any(|m| at_start(m.bar(), m.offset()))
            || self.instruments().flat_map(|i| i.staves.iter()).any(|s| {
                s.clef_changes
                    .as_slice()
                    .iter()
                    .any(|m| at_start(m.bar(), m.offset()))
            });
        if clash {
            Err(DocumentError::DuplicateMark)
        } else if self.breaks.iter().any(|b| b.bar() == bar) {
            // A forced break cannot open the score (rule 15): the command that deletes the first
            // bars removes it first (`crate::breaks::remove_breaks_on`).
            Err(DocumentError::Invalid(Violation::BreakOnFirstBar(bar)))
        } else {
            Ok(())
        }
    }

    // --------------------------------------------------------------------------------------------
    // Meter map and initial values
    // --------------------------------------------------------------------------------------------

    /// Applies a meter map edit and returns the edit that restores the previous value. On error
    /// nothing changed. O(m log m) for the rebuild (none for the numbering entries).
    fn edit_meter(
        &mut self,
        edit: MeterEdit,
        changes: &mut ChangeSet,
    ) -> Result<MeterEdit, DocumentError> {
        // Every kind names a bar: it is looked up once here, before the mutable borrow of the
        // meter map, instead of once per arm below.
        let index = self.bar_index(edit.bar())?;
        let map = &mut self.meter_map;
        let inverse = match edit {
            MeterEdit::MeterChange { bar, change } => {
                let previous = match change {
                    Some(change) => map.set_meter_change(index, change)?,
                    None => map.remove_meter_change(index)?,
                };
                MeterEdit::MeterChange {
                    bar,
                    change: previous,
                }
            }
            MeterEdit::IrregularBar { bar, irregular } => {
                let previous = match irregular {
                    Some(irregular) => map.set_irregular_bar(index, irregular)?,
                    None => map.remove_irregular_bar(index)?,
                };
                MeterEdit::IrregularBar {
                    bar,
                    irregular: previous,
                }
            }
            MeterEdit::BarGrouping { bar, grouping } => {
                let previous = match grouping {
                    Some(grouping) => map.set_bar_grouping(index, grouping)?,
                    None => map.remove_bar_grouping(index)?,
                };
                MeterEdit::BarGrouping {
                    bar,
                    grouping: previous,
                }
            }
            MeterEdit::Uncounted { bar, uncounted } => {
                let previous = map
                    .set_numbering(
                        index,
                        orchestra_core_time::BarCounting::uncounted_if(uncounted),
                    )
                    .is_uncounted();
                MeterEdit::Uncounted {
                    bar,
                    uncounted: previous,
                }
            }
            MeterEdit::Span { bar, span } => {
                // A run past the last bar would leave entries on bars the document does not have.
                let end = u64::from(index.get()).saturating_add(u64::from(span.count()));
                if end > u64::try_from(self.bars.len()).unwrap_or(u64::MAX) {
                    return Err(DocumentError::TooManyBars);
                }
                let previous = map.replace_span(index, &span)?;
                MeterEdit::Span {
                    bar,
                    span: previous,
                }
            }
            MeterEdit::NumberingRestart { bar, number } => {
                let previous = map.set_numbering_restart(index, number);
                MeterEdit::NumberingRestart {
                    bar,
                    number: previous,
                }
            }
        };
        changes.meter(index);
        Ok(inverse)
    }

    /// Sets one entry of an instrument's pass-offset table and returns the previous offsets (see
    /// [`Edit::SetPassOffsets`]). The cell (voice, bar) of the note, if the note exists, is
    /// recorded as changed, so that playback recomputes its played notes with the cells it
    /// already follows (ADR-0028 T7); a note that is gone was recorded by its own removal. On error
    /// nothing changed. O(tracks) + O(1) average for the note + O(log n + n) in the table.
    fn set_pass_offsets(
        &mut self,
        instrument: InstrumentId,
        note: NoteId,
        pass: u32,
        offsets: PerformanceOffsets,
        changes: &mut ChangeSet,
    ) -> Result<PerformanceOffsets, DocumentError> {
        let t = self.track_of_instrument(instrument)?;
        let cell = self
            .notes
            .get(&note)
            .and_then(|event| self.events.get(event))
            .map(|location| (location.voice, location.bar));
        let previous = self
            .track_at_mut(t)?
            .instrument
            .pass_offsets
            .set(note, pass, offsets);
        if let Some((voice, bar)) = cell {
            changes.cell(voice, bar);
        }
        Ok(previous)
    }

    /// Sets a value the document has once and returns the previous one. On error nothing changed.
    /// O(1), or O(staves) for a staff's clef.
    fn set_initial(
        &mut self,
        initial: Initial,
        changes: &mut ChangeSet,
    ) -> Result<Initial, DocumentError> {
        let (name, previous) = match initial {
            Initial::Tempo(mark) => {
                if !matches!(mark.change(), Some(TempoMarkChange::Immediate(_))) {
                    return Err(DocumentError::InitialTempoNotImmediate);
                }
                let previous = std::mem::replace(&mut self.initial_tempo.1, mark);
                (ObjectRef::InitialTempo, Initial::Tempo(previous))
            }
            Initial::Key(key) => {
                let previous = std::mem::replace(&mut self.initial_key, key);
                (ObjectRef::InitialKey, Initial::Key(previous))
            }
            Initial::Clef { staff, clef } => {
                let (t, s) = self.position_of_staff(staff)?;
                let target = self
                    .track_at_mut(t)?
                    .instrument
                    .staves
                    .get_mut(s)
                    .ok_or(DocumentError::UnknownStaff(staff))?;
                let previous = std::mem::replace(&mut target.initial_clef, clef);
                (
                    ObjectRef::InitialClef(staff),
                    Initial::Clef {
                        staff,
                        clef: previous,
                    },
                )
            }
            Initial::Numbering(style) => {
                let previous = std::mem::replace(&mut self.form.numbering, style);
                (ObjectRef::Numbering, Initial::Numbering(previous))
            }
            Initial::Spacing(spacing) => {
                let previous = std::mem::replace(&mut self.spacing, spacing);
                (ObjectRef::Spacing, Initial::Spacing(previous))
            }
        };
        changes.replace(name);
        Ok(previous)
    }

    // --------------------------------------------------------------------------------------------
    // Positional access
    //
    // The positions always come from a lookup made a moment before on the same document, so these
    // cannot fail; [`DocumentError::Inconsistent`] reports a bug instead of panicking.
    // --------------------------------------------------------------------------------------------

    /// The track at a position. O(1).
    fn track_at(&self, t: usize) -> Result<&Track, DocumentError> {
        self.tracks.get(t).ok_or(DocumentError::inconsistent())
    }

    /// The track at a position, mutably. O(1).
    fn track_at_mut(&mut self, t: usize) -> Result<&mut Track, DocumentError> {
        self.tracks.get_mut(t).ok_or(DocumentError::inconsistent())
    }

    /// The voice at these positions. O(1).
    fn voice_at(&self, t: usize, v: usize) -> Result<&crate::document::Voice, DocumentError> {
        self.track_at(t)?
            .instrument
            .voices
            .get(v)
            .ok_or(DocumentError::inconsistent())
    }

    /// The voice at these positions, mutably. O(1).
    fn voice_at_mut(
        &mut self,
        t: usize,
        v: usize,
    ) -> Result<&mut crate::document::Voice, DocumentError> {
        self.track_at_mut(t)?
            .instrument
            .voices
            .get_mut(v)
            .ok_or(DocumentError::inconsistent())
    }

    /// The chunk of the voice at these positions for the bar at `index` (named `bar` in the error).
    /// O(1).
    fn chunk_at_mut(
        &mut self,
        t: usize,
        v: usize,
        index: BarIndex,
        bar: BarId,
    ) -> Result<&mut Chunk, DocumentError> {
        let chunk = usize::try_from(index.get()).map_err(|_| DocumentError::TooManyBars)?;
        self.voice_at_mut(t, v)?
            .content
            .chunks
            .get_mut(chunk)
            .ok_or(DocumentError::UnknownBar(bar))
    }
}
