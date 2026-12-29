// SPDX-License-Identifier: GPL-3.0-or-later

//! The kinds of instrument the program knows, and the commands that add and remove an instrument
//! (ADR-0068, SCALETTA F2.22e1; owner's choices Z1–Z7 of 2026-12-27).
//!
//! # What a kind is
//! An instrument of the document has a **name**, which is the user's own text ("Violino", "Vl. 1",
//! "Solo"), and since F2.22e1 an optional **kind** ([`InstrumentKind`]): that it is a violin,
//! whatever it is called and in whatever language. The kind answers what a name never can without
//! guessing: where the instrument goes in the score's order ([`InstrumentKind::score_position`]),
//! which family it belongs to, and later which sound plays it. An instrument without a kind (every
//! instrument of an older file, or one the list does not have) is just as valid.
//!
//! # A kind describes, it does not rule
//! The staves, clefs and transposition of an instrument are its own data. A kind only says what a
//! **new** instrument starts with ([`NewInstrument::of_kind`]); the user may change the clefs of a
//! violin afterwards, and nothing checks the kind against them. The table below is therefore not a
//! second copy of anything the document holds.
//!
//! # Adding and removing
//! [`Command::AddInstrument`](crate::Command::AddInstrument) inserts a track with a whole-bar rest
//! in every bar of every staff (Z2), as the bars added at the end of a score get them (ADR-0066
//! SI3). [`Command::RemoveInstrument`](crate::Command::RemoveInstrument) takes the whole track
//! away in **one edit** (Z1): the history keeps the track itself, not an edit per note, so undo is
//! exact and costs no more memory than the music it brings back.

use orchestra_core_time::{BarIndex, Duration, Rational};

use crate::document::{Document, DocumentError, Track, TrackSpec};
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::event::{Event, EventBody, PlacedEvent, Rest, RestValue};
use crate::group::Group;
use crate::id::{EventId, TrackId};
use crate::marks::Clef;
use crate::pitch::Interval;

/// A family of instruments, in the order a score lists them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InstrumentFamily {
    /// Flutes, reeds and saxophones.
    Woodwinds,
    /// Horns, trumpets, trombones, tubas.
    Brass,
    /// Keyboards, and the harp and guitar: the plucked strings that stand beside them.
    KeyboardsAndPlucked,
    /// Singers.
    Voices,
    /// Bowed strings.
    Strings,
}

/// What an instrument is, whatever the user calls it (see the module documentation).
///
/// The variants are in **score order**, top to bottom, and the derived `Ord` is that order:
/// [`score_position`](Self::score_position) relies on it. The file writes names, never positions
/// (ADR-0029), so reordering or adding variants never touches a saved project.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum InstrumentKind {
    /// Piccolo, sounding an octave higher than written.
    Piccolo,
    /// Flute.
    Flute,
    /// Oboe.
    Oboe,
    /// English horn (cor anglais), in F: sounding a fifth lower.
    EnglishHorn,
    /// Clarinet in B♭.
    Clarinet,
    /// Bass clarinet in B♭, written in treble clef: sounding a major ninth lower.
    BassClarinet,
    /// Alto saxophone in E♭: sounding a major sixth lower.
    AltoSaxophone,
    /// Tenor saxophone in B♭: sounding a major ninth lower.
    TenorSaxophone,
    /// Baritone saxophone in E♭: sounding an octave and a major sixth lower.
    BaritoneSaxophone,
    /// Bassoon.
    Bassoon,
    /// Horn in F: sounding a fifth lower.
    Horn,
    /// Trumpet in B♭.
    Trumpet,
    /// Tenor trombone.
    Trombone,
    /// Euphonium, written at concert pitch in bass clef.
    Euphonium,
    /// Tuba, written at concert pitch.
    Tuba,
    /// Piano: two staves.
    Piano,
    /// Harpsichord: two staves.
    Harpsichord,
    /// Organ: two staves for the manuals and one for the pedals.
    Organ,
    /// Harp: two staves.
    Harp,
    /// Guitar, in the treble clef with an 8 below: the clef holds the octave, so the instrument
    /// itself does not transpose.
    Guitar,
    /// Soprano voice.
    Soprano,
    /// Mezzo-soprano voice.
    MezzoSoprano,
    /// Alto voice.
    Alto,
    /// Tenor voice, in the treble clef with an 8 below.
    Tenor,
    /// Baritone voice.
    Baritone,
    /// Bass voice.
    Bass,
    /// Violin.
    Violin,
    /// Viola.
    Viola,
    /// Cello.
    Cello,
    /// Double bass, sounding an octave lower than written.
    DoubleBass,
}

impl InstrumentKind {
    /// Every kind, in score order (the order of the variants).
    pub const ALL: [Self; 30] = [
        Self::Piccolo,
        Self::Flute,
        Self::Oboe,
        Self::EnglishHorn,
        Self::Clarinet,
        Self::BassClarinet,
        Self::AltoSaxophone,
        Self::TenorSaxophone,
        Self::BaritoneSaxophone,
        Self::Bassoon,
        Self::Horn,
        Self::Trumpet,
        Self::Trombone,
        Self::Euphonium,
        Self::Tuba,
        Self::Piano,
        Self::Harpsichord,
        Self::Organ,
        Self::Harp,
        Self::Guitar,
        Self::Soprano,
        Self::MezzoSoprano,
        Self::Alto,
        Self::Tenor,
        Self::Baritone,
        Self::Bass,
        Self::Violin,
        Self::Viola,
        Self::Cello,
        Self::DoubleBass,
    ];

    /// The family it belongs to. O(1).
    #[must_use]
    pub const fn family(self) -> InstrumentFamily {
        match self {
            Self::Piccolo
            | Self::Flute
            | Self::Oboe
            | Self::EnglishHorn
            | Self::Clarinet
            | Self::BassClarinet
            | Self::AltoSaxophone
            | Self::TenorSaxophone
            | Self::BaritoneSaxophone
            | Self::Bassoon => InstrumentFamily::Woodwinds,
            Self::Horn | Self::Trumpet | Self::Trombone | Self::Euphonium | Self::Tuba => {
                InstrumentFamily::Brass
            }
            Self::Piano | Self::Harpsichord | Self::Organ | Self::Harp | Self::Guitar => {
                InstrumentFamily::KeyboardsAndPlucked
            }
            Self::Soprano
            | Self::MezzoSoprano
            | Self::Alto
            | Self::Tenor
            | Self::Baritone
            | Self::Bass => InstrumentFamily::Voices,
            Self::Violin | Self::Viola | Self::Cello | Self::DoubleBass => {
                InstrumentFamily::Strings
            }
        }
    }

    /// The clefs a new instrument of this kind starts with, one per staff, top to bottom. O(1).
    #[must_use]
    pub const fn clefs(self) -> &'static [Clef] {
        match self {
            Self::Piccolo
            | Self::Flute
            | Self::Oboe
            | Self::EnglishHorn
            | Self::Clarinet
            | Self::BassClarinet
            | Self::AltoSaxophone
            | Self::TenorSaxophone
            | Self::BaritoneSaxophone
            | Self::Horn
            | Self::Trumpet
            | Self::Soprano
            | Self::MezzoSoprano
            | Self::Alto
            | Self::Violin => &[Clef::TREBLE],
            Self::Guitar | Self::Tenor => &[Clef::TREBLE_8VB],
            Self::Viola => &[Clef::ALTO],
            Self::Bassoon
            | Self::Trombone
            | Self::Euphonium
            | Self::Tuba
            | Self::Baritone
            | Self::Bass
            | Self::Cello
            | Self::DoubleBass => &[Clef::BASS],
            Self::Piano | Self::Harpsichord | Self::Harp => &[Clef::TREBLE, Clef::BASS],
            Self::Organ => &[Clef::TREBLE, Clef::BASS, Clef::BASS],
        }
    }

    /// The interval from written to sounding pitch a new instrument of this kind starts with
    /// (ADR-0023 §7). O(1).
    ///
    /// # Errors
    /// Never for the values of this table: making the exact number of semitones from an integer
    /// has a typed error, which is passed on rather than hidden.
    pub fn transposition(self) -> Result<Interval, DocumentError> {
        // (diatonic steps, semitones), negative downwards.
        let (steps, semitones) = match self {
            Self::Piccolo => (7, 12),
            Self::EnglishHorn | Self::Horn => (-4, -7),
            Self::Clarinet | Self::Trumpet => (-1, -2),
            Self::BassClarinet | Self::TenorSaxophone => (-8, -14),
            Self::AltoSaxophone => (-5, -9),
            Self::BaritoneSaxophone => (-12, -21),
            Self::DoubleBass => (-7, -12),
            _ => (0, 0),
        };
        Ok(Interval::new(steps, Rational::from_integer(semitones)?))
    }

    /// Where a new instrument of this kind goes among the tracks of `doc` (Z6): the position to
    /// give [`Command::AddInstrument`](crate::Command::AddInstrument).
    ///
    /// After the **last** track whose kind comes no later in the score's order, so a second violin
    /// goes under the first; with none, before the first track whose kind comes later; with no
    /// kind known at all, at the end. Tracks without a kind are never moved and never compared: a
    /// new instrument only finds its place among those the program recognises.
    ///
    /// O(tracks).
    #[must_use]
    pub fn score_position(self, doc: &Document) -> usize {
        let kinds: Vec<Option<Self>> = doc.tracks().iter().map(|t| t.instrument().kind()).collect();
        self.position_among(&kinds)
    }

    /// [`Self::score_position`] among instruments of these `kinds`, top to bottom (`None`: a kind
    /// the program does not know). The one place of the rule: the *Instruments…* dialog
    /// (F2.22e2, ADR-0068 AA3) shows where an instrument will go before the document has it.
    ///
    /// O(kinds).
    #[must_use]
    pub fn position_among(self, kinds: &[Option<Self>]) -> usize {
        kinds
            .iter()
            .rposition(|kind| kind.is_some_and(|kind| kind <= self))
            .map(|last| last.saturating_add(1))
            .or_else(|| kinds.iter().position(Option::is_some))
            .unwrap_or(kinds.len())
    }
}

/// What a new instrument looks like: the input of
/// [`Command::AddInstrument`](crate::Command::AddInstrument).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewInstrument {
    /// What it is, if the program knows (see the module documentation).
    pub kind: Option<InstrumentKind>,
    /// Its name: the user's text, or the interface's name for the kind when it was added (Z10).
    pub name: String,
    /// The short form of its name, printed before every system but the first; empty for none
    /// (ADR-0068 AC1). [`of_kind`](Self::of_kind) leaves it empty: like the name, its text comes
    /// from the caller, who knows the user's language.
    pub abbreviation: String,
    /// The interval from written to sounding pitch (ADR-0023 §7).
    pub transposition: Interval,
    /// One clef per staff, top to bottom: between 1 and
    /// [`MAX_STAVES_PER_INSTRUMENT`](crate::MAX_STAVES_PER_INSTRUMENT).
    pub clefs: Vec<Clef>,
}

impl NewInstrument {
    /// An instrument of `kind` as the table describes it, called `name`. O(staves).
    ///
    /// # Errors
    /// As [`InstrumentKind::transposition`]: never expected.
    pub fn of_kind(kind: InstrumentKind, name: impl Into<String>) -> Result<Self, DocumentError> {
        Ok(Self {
            kind: Some(kind),
            name: name.into(),
            abbreviation: String::new(),
            transposition: kind.transposition()?,
            clefs: kind.clefs().to_vec(),
        })
    }
}

// ------------------------------------------------------------------------------------------------
// Commands
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::RenameInstrument`](crate::Command::RenameInstrument): one
/// [`Edit::SetNames`], or nothing at all when both texts are already what is asked, so that
/// confirming a dialog without changes leaves no empty step of undo. O(tracks + text).
///
/// # Errors
/// [`DocumentError::UnknownTrack`]; [`DocumentError::BlankInstrumentName`] for a name without a
/// visible character (AC9: lists and the screen reader need something to say).
pub(crate) fn rename_instrument(
    tx: &mut Transaction<'_>,
    track: TrackId,
    name: &str,
    abbreviation: &str,
) -> Result<(), CommandError> {
    let instrument = tx
        .document()
        .track(track)
        .ok_or(DocumentError::UnknownTrack(track))?
        .instrument();
    if name.trim().is_empty() {
        return Err(DocumentError::BlankInstrumentName.into());
    }
    if instrument.name() == name && instrument.abbreviation() == abbreviation {
        return Ok(());
    }
    tx.apply(Edit::SetNames {
        track,
        name: name.into(),
        abbreviation: abbreviation.into(),
    })
}

/// Executes [`Command::AddInstrument`](crate::Command::AddInstrument): builds the whole track,
/// rests included, then inserts it with one [`Edit::Insert`].
///
/// # Why the rests are written before the insertion
/// Entering them one by one would record one edit per bar and staff in the history; inside the
/// track they are part of the one object, and undo is one removal.
///
/// # Complexity
/// O(bars × staves) for the rests, plus the edit's cost.
///
/// # Errors
/// [`DocumentError::TrackPositionOutOfRange`], [`DocumentError::TooManyTracks`],
/// [`DocumentError::NoStaves`], [`DocumentError::TooManyStaves`],
/// [`DocumentError::IdsExhausted`]; the meter map's, never expected.
pub(crate) fn add_instrument(
    tx: &mut Transaction<'_>,
    new: &NewInstrument,
    at: usize,
) -> Result<(), CommandError> {
    // Checked before any ID is taken, so that a refused instrument spends none.
    tx.document().check_track_position(at)?;
    let bars = tx.document().bars().len();
    let mut track = Track::empty(
        TrackSpec {
            kind: new.kind,
            name: new.name.clone(),
            abbreviation: new.abbreviation.clone(),
            transposition: new.transposition,
            clefs: &new.clefs,
            with_voices: true,
        },
        bars,
        || tx.new_id(),
    )?;
    for voice in &mut track.instrument.voices {
        let staff = voice.home_staff;
        for (b, chunk) in voice.content.chunks.iter_mut().enumerate() {
            let index = BarIndex::new(u32::try_from(b).map_err(|_| DocumentError::TooManyBars)?);
            let length = tx
                .document()
                .meter_map()
                .bar_length(index)
                .map_err(DocumentError::from)?;
            // A free bar nothing was written in yet lasts nothing: there is no silence to write.
            if length.is_zero() {
                continue;
            }
            let id = EventId::from_counter(tx.new_id()?);
            let rest = EventBody::Rest(Rest::new(RestValue::WholeBar, None));
            chunk.insert(PlacedEvent::new(
                Duration::ZERO,
                Event::new(id, staff, rest),
            ));
        }
    }
    let at = u32::try_from(at).map_err(|_| DocumentError::TooManyTracks)?;
    tx.apply(Edit::Insert(Object::Track {
        at,
        track: Box::new(track),
    }))
}

/// Executes [`Command::RemoveInstrument`](crate::Command::RemoveInstrument).
///
/// What names the track from outside goes first, each with an edit of its own, so that undo puts
/// the track back before anything that needs it:
/// 1. the **groups** that start or end on it shrink to the tracks that remain; a group of this
///    track alone is removed (ADR-0058 GR7);
/// 2. its **tolerance** override (ADR-0028 §1);
/// 3. the **stem directions** forced on its chords (ADR-0067), which the document keeps in one map;
/// 4. the track, with everything it holds.
///
/// # Complexity
/// O(groups × tracks) + O(s log s) for the s stem choices of the document + O(objects of the track)
/// for the derived indices.
///
/// # Errors
/// [`DocumentError::UnknownTrack`].
pub(crate) fn remove_instrument(
    tx: &mut Transaction<'_>,
    track: TrackId,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let at = doc
        .track_position(track)
        .ok_or(DocumentError::UnknownTrack(track))?;
    let neighbour = |position: Option<usize>| {
        position
            .and_then(|p| doc.tracks().get(p))
            .map(Track::id)
            .ok_or(DocumentError::inconsistent())
    };
    let mut edits = Vec::new();
    for group in doc.groups() {
        let (first, last) = (group.first() == track, group.last() == track);
        edits.push(match (first, last) {
            (false, false) => continue,
            (true, true) => Edit::Remove(ObjectRef::Group(group.id())),
            // The group goes on past the track, so the neighbour exists and is inside the group.
            (true, false) => Edit::Replace(Object::Group(Group::new(
                group.id(),
                group.kind(),
                neighbour(at.checked_add(1))?,
                group.last(),
            ))),
            (false, true) => Edit::Replace(Object::Group(Group::new(
                group.id(),
                group.kind(),
                group.first(),
                neighbour(at.checked_sub(1))?,
            ))),
        });
    }
    if doc.tolerance().track_override(track).is_some() {
        edits.push(Edit::SetTolerance {
            track: Some(track),
            tolerance: None,
        });
    }
    // `stems()` is sorted by event ID, so the history holds the same edits on every run.
    for (event, _) in doc.stems() {
        let here = doc
            .event(event)
            .and_then(|found| doc.position_of_voice(found.voice()).ok())
            .is_some_and(|(t, _)| t == at);
        if here {
            edits.push(Edit::Remove(ObjectRef::Stem(event)));
        }
    }
    edits.push(Edit::Remove(ObjectRef::Track(track)));
    for edit in edits {
        tx.apply(edit)?;
    }
    Ok(())
}
