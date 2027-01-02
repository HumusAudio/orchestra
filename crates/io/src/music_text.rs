// SPDX-License-Identifier: GPL-3.0-or-later

//! The text of copied music on the system's clipboard (ADR-0070 CP11, SCALETTA F2C.01c): a
//! [`Fragment`] as JSON, and back.
//!
//! # The text
//! One line that begins with the format's name and version, `{"orchestra_music":1,`, so that a program
//! that finds it can tell what it is from the first bytes ([`is_music`]). The simple values (pitches,
//! durations, note values, the names of the signs) are written as in the project file
//! (`crate::project::codec`); everything else has records of its own here, because a fragment names
//! its parts by their **place** and not by ID. A place is a short list of numbers from 0: a voice is
//! `[staff, rank]`, an event `[staff, rank, event]`, a notehead `[staff, rank, event, note]`.
//!
//! # One version, no migrations
//! A clipboard lives for minutes, not years: a text of any other version is refused
//! ([`MusicTextError::OtherVersion`]). [`MUSIC_TEXT_VERSION`] must grow at **every** change of this
//! text, also when what changes is a name shared with the project file: the sample in
//! `tests/golden/music-v1` fails until it does.
//!
//! # A text from outside
//! Any program can write on the clipboard, so the reading is strict, as the project file's (ADR-0029
//! S8): unknown or missing fields, values not in their one spelling and texts over
//! [`MAX_MUSIC_TEXT_BYTES`] are refused, and nothing is half read. What a fragment must be to make
//! sense (places that exist, times in order) is checked by the model when it is pasted.
//!
//! # Privacy
//! The text holds the music only, with the words written in it ("dolce"): no title, no instrument or
//! file name.
//!
//! # Complexity
//! Both ways O(size of the fragment), one pass.

use std::fmt;

use orchestra_core_model::{
    EventPlace, Fragment, FragmentBody, FragmentChord, FragmentDynamic, FragmentEvent,
    FragmentHairpin, FragmentKind, FragmentNote, FragmentOttava, FragmentRepeat, FragmentSlur,
    FragmentStaff, FragmentTie, FragmentTuplet, FragmentVoice, Grace, HairpinShape, NotePlace,
    RestValue, SlurPlacement, Tuplet, TupletDisplay, VoicePlace,
};
use serde::{Deserialize, Serialize};

use crate::LoadError;
use crate::project::codec::{
    ArpeggioName, ArticulationName, BracketName, Dur, FermataName, GraceAttachName, GraceKindName,
    HairpinKindName, HairpinStyleName, LevelName, OrnamentText, OttavaKindName, PitchText,
    RestText, SlurPlacementName, SpanName, StemName, TupletNumberName, ValueText,
};
use crate::project::convert::{
    articulations_from_file, content, dynamic_mark_from_file, dynamic_mark_to_file,
    offsets_from_file, offsets_to_file,
};
use crate::project::schema::{GraceV1, LetRing, OffsetsV1, is_empty, is_false};

/// The version this program writes, and the only one it reads.
pub const MUSIC_TEXT_VERSION: u32 = 1;

/// The largest text written or read: 64 MiB, about six times the whole heavy reference score
/// (1 000 bars on 30 staves, 10.7 MB). It keeps a huge text left on the clipboard by another program from being
/// taken apart, and our own from filling the memory of the clipboard managers.
pub const MAX_MUSIC_TEXT_BYTES: usize = 64 << 20;

/// The key of the version, in quotes, as the scanner of the first bytes looks for it.
const KEY: &[u8] = b"\"orchestra_music\"";

/// Why a text could not be read as music, or music written as text. The `Display` texts are English
/// and for developers; the interface maps each variant to its own sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MusicTextError {
    /// It does not begin as our text does: words, or something else copied elsewhere.
    NotMusic,
    /// Music copied by an Orchestra that writes another version.
    OtherVersion {
        /// The version it declares.
        found: u64,
    },
    /// Larger than [`MAX_MUSIC_TEXT_BYTES`].
    TooLarge {
        /// Its size.
        bytes: usize,
    },
    /// It begins as our text, but what follows does not respect the format.
    Unreadable {
        /// What is wrong, for developers.
        detail: String,
    },
}

impl fmt::Display for MusicTextError {
    /// A short English description, for developers.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotMusic => f.write_str("not music copied from Orchestra"),
            Self::OtherVersion { found } => write!(
                f,
                "music of version {found}; this Orchestra reads version {MUSIC_TEXT_VERSION}"
            ),
            Self::TooLarge { bytes } => write!(f, "{bytes} bytes of music, more than allowed"),
            Self::Unreadable { detail } => write!(f, "unreadable music: {detail}"),
        }
    }
}

impl std::error::Error for MusicTextError {}

impl From<LoadError> for MusicTextError {
    /// An error of the conversions shared with the project file: the music is unreadable.
    fn from(error: LoadError) -> Self {
        Self::Unreadable {
            detail: error.to_string(),
        }
    }
}

/// Whether `text` begins as music copied from Orchestra does, in any version: a text field refuses to
/// paste it. O(1): a few dozen bytes are looked at.
#[must_use]
pub fn is_music(text: &str) -> bool {
    crate::migration::leading_version(text.as_bytes(), KEY).is_some()
}

/// The text of `fragment`.
///
/// # Errors
/// [`MusicTextError::TooLarge`]; [`MusicTextError::Unreadable`] if it cannot be encoded (never in
/// practice: it is made of strings and numbers).
///
/// # Complexity
/// O(size of the fragment).
pub fn to_text(fragment: &Fragment) -> Result<String, MusicTextError> {
    let text = serde_json::to_string(&music_to_text(fragment)).map_err(|error| {
        MusicTextError::Unreadable {
            detail: error.to_string(),
        }
    })?;
    sized(&text)?;
    Ok(text)
}

/// The fragment of `text`. The model checks that it makes sense when it is pasted.
///
/// # Errors
/// [`MusicTextError`]: in this order, the size, the first bytes, the version, the content.
///
/// # Complexity
/// O(bytes).
pub fn from_text(text: &str) -> Result<Fragment, MusicTextError> {
    sized(text)?;
    let found =
        crate::migration::leading_version(text.as_bytes(), KEY).ok_or(MusicTextError::NotMusic)?;
    if found != u64::from(MUSIC_TEXT_VERSION) {
        return Err(MusicTextError::OtherVersion { found });
    }
    // The byte order mark that the scanner lets pass is not JSON.
    let body = text.trim_start_matches('\u{feff}');
    let music: MusicV1 =
        serde_json::from_str(body).map_err(|error| MusicTextError::Unreadable {
            detail: error.to_string(),
        })?;
    Ok(music_from_text(music)?)
}

/// Refuses a text over the limit. O(1).
const fn sized(text: &str) -> Result<(), MusicTextError> {
    let bytes = text.len();
    if bytes > MAX_MUSIC_TEXT_BYTES {
        return Err(MusicTextError::TooLarge { bytes });
    }
    Ok(())
}

// ------------------------------------------------------------------------------------------------
// The records
// ------------------------------------------------------------------------------------------------

/// The whole text. The version is first, for the scanner of the first bytes. Exactly one of `length`
/// (a passage) and `bars` (a range) is there.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct MusicV1 {
    /// The version.
    orchestra_music: u32,
    /// A passage: how long it lasts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    length: Option<Dur>,
    /// A range: the length of each bar.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bars: Option<Vec<Dur>>,
    /// The staves, top to bottom, each a list of voices by rank.
    staves: Vec<Vec<VoiceV1>>,
    /// The slurs.
    #[serde(default, skip_serializing_if = "is_empty")]
    slurs: Vec<SlurV1>,
    /// The dynamics.
    #[serde(default, skip_serializing_if = "is_empty")]
    dynamics: Vec<DynamicV1>,
    /// The hairpins.
    #[serde(default, skip_serializing_if = "is_empty")]
    hairpins: Vec<HairpinV1>,
    /// The ottava lines.
    #[serde(default, skip_serializing_if = "is_empty")]
    ottavas: Vec<OttavaV1>,
    /// The bar-repeat signs.
    #[serde(default, skip_serializing_if = "is_empty")]
    repeats: Vec<RepeatV1>,
}

/// A voice.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VoiceV1 {
    /// Its tuplets, every one after the one it is nested in.
    #[serde(default, skip_serializing_if = "is_empty")]
    tuplets: Vec<TupletV1>,
    /// Its events; empty for a voice without music between two that have some.
    events: Vec<EventV1>,
}

/// A tuplet.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TupletV1 {
    /// Notes played (the 3 of 3:2).
    actual: u8,
    /// In the time of (the 2 of 3:2).
    normal: u8,
    /// The unit the ratio counts.
    unit: ValueText,
    /// The position of the enclosing tuplet, if nested.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parent: Option<usize>,
    /// Its bracket.
    bracket: BracketName,
    /// Its number.
    number: TupletNumberName,
}

/// Whether a shift is zero (serde helper).
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde's skip_serializing_if passes a reference"
)]
const fn is_zero(n: &i32) -> bool {
    *n == 0
}

/// An event: a chord (with `value` and `notes`) or a rest (with `rest`, and `length` for a whole-bar
/// rest).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EventV1 {
    /// When it starts, from the start of the music.
    at: Dur,
    /// How many staves below its own it is drawn; omitted for 0.
    #[serde(default, skip_serializing_if = "is_zero")]
    staff_shift: i32,
    /// The forced stem direction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    stem: Option<StemName>,
    /// A chord's written value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<ValueText>,
    /// A rest's value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rest: Option<RestText>,
    /// How long a whole-bar rest lasted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    length: Option<Dur>,
    /// The position of its innermost tuplet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tuplet: Option<usize>,
    /// A chord's grace kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    grace: Option<GraceV1>,
    /// A chord's articulations, in the model's fixed order.
    #[serde(default, skip_serializing_if = "is_empty")]
    articulations: Vec<ArticulationName>,
    /// A chord's ornament.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ornament: Option<OrnamentText>,
    /// The fermata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    fermata: Option<FermataName>,
    /// A chord's arpeggio sign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    arpeggio: Option<ArpeggioName>,
    /// A chord's noteheads, lowest first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    notes: Option<Vec<NoteV1>>,
}

/// A notehead.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NoteV1 {
    /// Its spelled pitch, at concert pitch.
    pitch: PitchText,
    /// Its tie, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tie: Option<TieV1>,
    /// Its performance offsets, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    offsets: Option<OffsetsV1>,
}

/// Where a tie goes: the place of a notehead, or `"let_ring"`.
#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum TieV1 {
    /// Staff, rank of the voice, event, notehead.
    To([usize; 4]),
    /// Let ring.
    LetRing(LetRing),
}

/// A slur.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SlurV1 {
    /// The place of the event it starts on.
    start: [usize; 3],
    /// The place of the event it ends on.
    end: [usize; 3],
    /// The side the user chose, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    placement: Option<SlurPlacementName>,
}

/// A dynamic: a named mark, or a free text with an optional level.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DynamicV1 {
    /// When it stands.
    at: Dur,
    /// The position of its staff.
    staff: usize,
    /// The voice it applies to; absent: the whole instrument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    voice: Option<[usize; 2]>,
    /// A named mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    mark: Option<String>,
    /// A free text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    /// The level a free text plays at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    level: Option<LevelName>,
}

/// A hairpin.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HairpinV1 {
    /// When it starts.
    start: Dur,
    /// When it ends (excluded).
    end: Dur,
    /// The position of its staff.
    staff: usize,
    /// The voice it applies to; absent: the whole instrument.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    voice: Option<[usize; 2]>,
    /// Crescendo or diminuendo.
    kind: HairpinKindName,
    /// Wedge or text.
    style: HairpinStyleName,
    /// Whether it starts or ends at niente.
    #[serde(default, skip_serializing_if = "is_false")]
    niente: bool,
}

/// An ottava line.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct OttavaV1 {
    /// When it starts.
    start: Dur,
    /// When it ends (excluded).
    end: Dur,
    /// The position of its staff.
    staff: usize,
    /// Its sign.
    kind: OttavaKindName,
}

/// A run of bar-repeat signs.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RepeatV1 {
    /// The position of its staff.
    staff: usize,
    /// The position of the first bar.
    first: usize,
    /// How many bars.
    count: usize,
    /// How many bars each sign repeats.
    span: SpanName,
}

// ------------------------------------------------------------------------------------------------
// Writing: fragment → records
// ------------------------------------------------------------------------------------------------

/// A voice's place as a list. O(1).
const fn voice_list(place: VoicePlace) -> [usize; 2] {
    [place.staff, place.voice]
}

/// An event's place as a list. O(1).
const fn event_list(place: EventPlace) -> [usize; 3] {
    [place.voice.staff, place.voice.voice, place.event]
}

/// The records of a fragment. O(size).
fn music_to_text(fragment: &Fragment) -> MusicV1 {
    let (length, bars) = match &fragment.kind {
        FragmentKind::Passage { length } => (Some(Dur(*length)), None),
        FragmentKind::Range { bars } => (None, Some(bars.iter().copied().map(Dur).collect())),
    };
    MusicV1 {
        orchestra_music: MUSIC_TEXT_VERSION,
        length,
        bars,
        staves: fragment
            .staves
            .iter()
            .map(|staff| staff.voices.iter().map(voice_to_text).collect())
            .collect(),
        slurs: fragment
            .slurs
            .iter()
            .map(|slur| SlurV1 {
                start: event_list(slur.start),
                end: event_list(slur.end),
                placement: (slur.placement != SlurPlacement::Auto)
                    .then_some(SlurPlacementName(slur.placement)),
            })
            .collect(),
        dynamics: fragment
            .dynamics
            .iter()
            .map(|dynamic| {
                let (mark, text, level) = dynamic_mark_to_file(&dynamic.mark);
                DynamicV1 {
                    at: Dur(dynamic.at),
                    staff: dynamic.staff,
                    voice: dynamic.voice.map(voice_list),
                    mark,
                    text,
                    level,
                }
            })
            .collect(),
        hairpins: fragment
            .hairpins
            .iter()
            .map(|hairpin| HairpinV1 {
                start: Dur(hairpin.start),
                end: Dur(hairpin.end),
                staff: hairpin.staff,
                voice: hairpin.voice.map(voice_list),
                kind: HairpinKindName(hairpin.shape.kind),
                style: HairpinStyleName(hairpin.shape.style),
                niente: hairpin.shape.niente,
            })
            .collect(),
        ottavas: fragment
            .ottavas
            .iter()
            .map(|ottava| OttavaV1 {
                start: Dur(ottava.start),
                end: Dur(ottava.end),
                staff: ottava.staff,
                kind: OttavaKindName(ottava.kind),
            })
            .collect(),
        repeats: fragment
            .repeats
            .iter()
            .map(|repeat| RepeatV1 {
                staff: repeat.staff,
                first: repeat.first,
                count: repeat.count,
                span: SpanName(repeat.span),
            })
            .collect(),
    }
}

/// The records of a voice. O(its events).
fn voice_to_text(voice: &FragmentVoice) -> VoiceV1 {
    VoiceV1 {
        tuplets: voice
            .tuplets
            .iter()
            .map(|FragmentTuplet { tuplet, parent }| TupletV1 {
                actual: tuplet.actual(),
                normal: tuplet.normal(),
                unit: ValueText(tuplet.unit()),
                parent: *parent,
                bracket: BracketName(tuplet.display().bracket),
                number: TupletNumberName(tuplet.display().number),
            })
            .collect(),
        events: voice.events.iter().map(event_to_text).collect(),
    }
}

/// The record of an event. O(noteheads).
fn event_to_text(event: &FragmentEvent) -> EventV1 {
    let mut record = EventV1 {
        at: Dur(event.at),
        staff_shift: event.staff,
        stem: event.stem.map(StemName),
        value: None,
        rest: None,
        length: None,
        tuplet: event.tuplet(),
        grace: None,
        articulations: Vec::new(),
        ornament: None,
        fermata: None,
        arpeggio: None,
        notes: None,
    };
    match &event.body {
        FragmentBody::Chord(chord) => {
            record.value = Some(ValueText(chord.value));
            record.grace = chord.grace.map(|grace| GraceV1 {
                kind: GraceKindName(grace.kind),
                attach: GraceAttachName(grace.attach),
            });
            record.articulations = chord.articulations.iter().map(ArticulationName).collect();
            record.ornament = chord.ornament.map(OrnamentText);
            record.fermata = chord.fermata.map(FermataName);
            record.arpeggio = chord.arpeggio.map(ArpeggioName);
            record.notes = Some(chord.notes.iter().map(note_to_text).collect());
        }
        FragmentBody::Rest { value, fermata, .. } => {
            record.rest = Some(RestText(RestValue::Value(*value)));
            record.fermata = fermata.map(FermataName);
        }
        FragmentBody::BarRest { length, fermata } => {
            record.rest = Some(RestText(RestValue::WholeBar));
            record.length = Some(Dur(*length));
            record.fermata = fermata.map(FermataName);
        }
    }
    record
}

/// The record of a notehead. O(1).
fn note_to_text(note: &FragmentNote) -> NoteV1 {
    NoteV1 {
        pitch: PitchText(note.pitch),
        tie: match note.tie {
            FragmentTie::None => None,
            FragmentTie::To(NotePlace { event, note }) => {
                let [staff, voice, event] = event_list(event);
                Some(TieV1::To([staff, voice, event, note]))
            }
            FragmentTie::LetRing => Some(TieV1::LetRing(LetRing::LetRing)),
        },
        offsets: offsets_to_file(note.offsets),
    }
}

// ------------------------------------------------------------------------------------------------
// Reading: records → fragment
// ------------------------------------------------------------------------------------------------

/// A voice's place from its list. O(1).
const fn voice_place([staff, voice]: [usize; 2]) -> VoicePlace {
    VoicePlace { staff, voice }
}

/// An event's place from its list. O(1).
const fn event_place([staff, voice, event]: [usize; 3]) -> EventPlace {
    EventPlace {
        voice: VoicePlace { staff, voice },
        event,
    }
}

/// The fragment of the records. O(size).
///
/// # Errors
/// Both or neither of `length` and `bars`; those of the events, the tuplets and the dynamics.
fn music_from_text(music: MusicV1) -> Result<Fragment, LoadError> {
    let kind = match (music.length, music.bars) {
        (Some(length), None) => FragmentKind::Passage { length: length.0 },
        (None, Some(bars)) => FragmentKind::Range {
            bars: bars.into_iter().map(|bar| bar.0).collect(),
        },
        _ => return Err(content("write either \"length\" or \"bars\"")),
    };
    Ok(Fragment {
        kind,
        staves: music
            .staves
            .into_iter()
            .map(|voices| {
                let voices = voices.into_iter().map(voice_from_text);
                Ok(FragmentStaff {
                    voices: voices.collect::<Result<_, LoadError>>()?,
                })
            })
            .collect::<Result<_, LoadError>>()?,
        slurs: music
            .slurs
            .into_iter()
            .map(|slur| FragmentSlur {
                start: event_place(slur.start),
                end: event_place(slur.end),
                placement: slur.placement.map_or(SlurPlacement::Auto, |side| side.0),
            })
            .collect(),
        dynamics: music
            .dynamics
            .into_iter()
            .map(|dynamic| {
                Ok(FragmentDynamic {
                    at: dynamic.at.0,
                    staff: dynamic.staff,
                    voice: dynamic.voice.map(voice_place),
                    mark: dynamic_mark_from_file(
                        dynamic.mark.as_deref(),
                        dynamic.text,
                        dynamic.level,
                    )?,
                })
            })
            .collect::<Result<_, LoadError>>()?,
        hairpins: music
            .hairpins
            .into_iter()
            .map(|hairpin| FragmentHairpin {
                start: hairpin.start.0,
                end: hairpin.end.0,
                staff: hairpin.staff,
                voice: hairpin.voice.map(voice_place),
                shape: HairpinShape {
                    kind: hairpin.kind.0,
                    style: hairpin.style.0,
                    niente: hairpin.niente,
                },
            })
            .collect(),
        ottavas: music
            .ottavas
            .into_iter()
            .map(|ottava| FragmentOttava {
                start: ottava.start.0,
                end: ottava.end.0,
                staff: ottava.staff,
                kind: ottava.kind.0,
            })
            .collect(),
        repeats: music
            .repeats
            .into_iter()
            .map(|repeat| FragmentRepeat {
                staff: repeat.staff,
                first: repeat.first,
                count: repeat.count,
                span: repeat.span.0,
            })
            .collect(),
    })
}

/// A voice. O(its events).
///
/// # Errors
/// An impossible tuplet ratio; those of the events.
fn voice_from_text(voice: VoiceV1) -> Result<FragmentVoice, LoadError> {
    Ok(FragmentVoice {
        tuplets: voice
            .tuplets
            .into_iter()
            .map(|record| {
                let tuplet = Tuplet::new(record.actual, record.normal, record.unit.0)
                    .map_err(|error| content(error.to_string()))?
                    .with_display(TupletDisplay {
                        bracket: record.bracket.0,
                        number: record.number.0,
                    });
                Ok(FragmentTuplet {
                    tuplet,
                    parent: record.parent,
                })
            })
            .collect::<Result<_, LoadError>>()?,
        events: voice
            .events
            .into_iter()
            .map(event_from_text)
            .collect::<Result<_, LoadError>>()?,
    })
}

/// An event: a chord or a rest, exactly one. O(noteheads).
///
/// # Errors
/// A record that is neither, or that gives one what belongs to the other.
fn event_from_text(record: EventV1) -> Result<FragmentEvent, LoadError> {
    let chord_only = record.grace.is_some()
        || !record.articulations.is_empty()
        || record.ornament.is_some()
        || record.arpeggio.is_some();
    let fermata = record.fermata.map(|fermata| fermata.0);
    let body = match (record.value, record.notes, record.rest, record.length) {
        (Some(value), Some(notes), None, None) => FragmentBody::Chord(FragmentChord {
            value: value.0,
            tuplet: record.tuplet,
            grace: record.grace.map(|grace| Grace {
                kind: grace.kind.0,
                attach: grace.attach.0,
            }),
            articulations: articulations_from_file(&record.articulations)
                .ok_or_else(|| content("articulations repeated or out of order"))?,
            ornament: record.ornament.map(|ornament| ornament.0),
            fermata,
            arpeggio: record.arpeggio.map(|arpeggio| arpeggio.0),
            notes: notes
                .into_iter()
                .map(note_from_text)
                .collect::<Result<_, LoadError>>()?,
        }),
        (None, None, Some(RestText(RestValue::Value(value))), None) if !chord_only => {
            FragmentBody::Rest {
                value,
                tuplet: record.tuplet,
                fermata,
            }
        }
        (None, None, Some(RestText(RestValue::WholeBar)), Some(length))
            if !chord_only && record.tuplet.is_none() =>
        {
            FragmentBody::BarRest {
                length: length.0,
                fermata,
            }
        }
        _ => return Err(content("an event is neither a chord nor a rest")),
    };
    Ok(FragmentEvent {
        at: record.at.0,
        staff: record.staff_shift,
        stem: record.stem.map(|stem| stem.0),
        body,
    })
}

/// A notehead. O(1).
///
/// # Errors
/// Offsets that write a zero.
fn note_from_text(note: NoteV1) -> Result<FragmentNote, LoadError> {
    Ok(FragmentNote {
        pitch: note.pitch.0,
        tie: match note.tie {
            None => FragmentTie::None,
            Some(TieV1::To([staff, voice, event, note])) => FragmentTie::To(NotePlace {
                event: event_place([staff, voice, event]),
                note,
            }),
            Some(TieV1::LetRing(LetRing::LetRing)) => FragmentTie::LetRing,
        },
        // No ID names the notehead here: 0 stands for "some notehead" in the message.
        offsets: offsets_from_file(note.offsets, 0)?,
    })
}
