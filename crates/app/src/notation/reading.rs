// SPDX-License-Identifier: GPL-3.0-or-later

//! What a screen reader says about the selection (SCALETTA F2.21c2b2a, ADR-0065 RD1–RD8): the
//! sentence the notation view's [`super::widgets::ScoreReader`] announces each time the
//! selection changes.
//!
//! # The sentence
//! A list of **segments**, each one a whole Fluent message in the interface's language, joined by
//! the catalogue's separator (`score-reading-separator`, a comma in the six languages). What
//! changes comes first, where it is comes after (RD3):
//!
//! ```text
//! C♯4 · quarter note · tied · voice 2 · triplet · measure 3 · beat 2 and 1/2 · Violin I
//! └ what ┘ └ value ┘  └──── only when true ────┘  └──────── position ────────┘ └ staff ┘
//! ```
//!
//! - A **note** (one notehead, or a chord of one note): its pitch, the chord's value, then the
//!   facts that hold (a tie, a voice when its staff has several, a grace kind, a tuplet).
//! - A **chord** of several notes: "chord of 3 notes", the pitches lowest first, the value.
//! - A **notehead of a chord**: its pitch and "note 2 of 3", counted from the lowest.
//! - A **rest**: its name ("quarter rest", or the whole-bar rest's own name).
//! - **Several objects**: how many, then the reading of the last one picked, the cursor of
//!   ADR-0064 KS3 (Shift+→ reads what it just added).
//! - A **range**: how many bars on how many staves, from which bar to which, on which staves.
//! - Any other object (F2.21c2b2b, RD9, module [`objects`]): a clef change, a key change, a
//!   dynamic, a hairpin, a slur, an ottava line, a group's bracket, a barline, each with what it
//!   is, where it is and whose it is; an object with no reading yet only "1 item selected".
//!
//! # Why each segment is a whole message
//! The words of a segment agree with each other (a *croma col punto*, a *soupir pointé* but a
//! *pause pointée*, *punktierte Viertelnote*) and their order differs between languages, so each
//! language writes the whole segment (CLAUDE.md §7: never concatenated). Only the list of
//! segments is joined, as a list is in every one of the six languages.
//!
//! # Pitch and position
//! The pitch is the **written** one, what the page shows: an instrument's transposition is applied
//! unless the score is shown at concert pitch, by the same function the engraver uses
//! (`Instrument::written_pitch`); an ottava line does not change it (the 8va is an object of its
//! own). The octave is scientific (C4 = middle C, owner's note R10 of F2.21c2b1). The bar is the
//! number printed above it (`Document::bar_label`, "8a" in a lettered volta); the beat is the
//! meter's (ADR-0019), with the fraction of the beat when the event does not start on one.
//!
//! # Cost
//! O(notes of the chord) plus a handful of Fluent formattings and lookups (O(log n) in the meter
//! map, O(1) average in the document's indices): a few microseconds, once per change of the
//! selection; measured inside the benchmark `arrow_step`.

mod objects;

use orchestra_core_model::{
    BarFullness, BarId, BarRange, BarRepeatSpan, BaseValue, BreakKind, CommandError, Document,
    DocumentError, EventRef, Fragment, GraceKind, Key, Mode, Note, NoteValue, Pitch, RestValue,
    Selected, Selection, Staff, StaffId, Step, Tie, Violation, bar_fullness, grouping_text,
    meter_text,
};
use orchestra_core_time::{BarPosition, Duration, MeterChange, MeterMapError};
use orchestra_i18n::{FluentArgs, Localizer};
use orchestra_io::music_text::MusicTextError;

use crate::meter_dialog::symbol_name;
use crate::window::clipboard::{NoMusic, NotCopied};

/// The reading of `selection` in `localizer`'s language (see the module documentation); `None`
/// for an empty selection, or if a message is missing from the catalogue (never in a released
/// program: the catalogues' parity test checks every key). `concert_pitch` says whether the view
/// shows the score at concert pitch (then no transposition is applied to the pitches read).
#[must_use]
pub(crate) fn describe(
    doc: &Document,
    selection: &Selection,
    concert_pitch: bool,
    localizer: &Localizer,
) -> Option<String> {
    let reader = Reader {
        doc,
        concert_pitch,
        localizer,
    };
    let mut segments = Vec::new();
    if let Some(range) = selection.range() {
        reader.range(range.anchor, range.focus, &mut segments)?;
    } else {
        let objects = selection.objects();
        let last = objects.last()?;
        if objects.len() > 1 {
            // How many, then the cursor (RD5): the object picked last.
            let mut args = FluentArgs::new();
            args.set("count", count(objects.len()));
            segments.push(reader.format("score-reading-objects", &args)?);
        }
        reader.object(*last, objects.len() == 1, &mut segments)?;
    }
    let separator = reader.format("score-reading-separator", &FluentArgs::new())?;
    Some(segments.join(&separator))
}

/// What the screen reader says about note input (F2.22a2a, choice J8), in `localizer`'s
/// language: entering it, "Note input, quarter note" (the duration of the next entry); leaving
/// it, "Note input off"; a new duration while it is on (`InputNews::Duration`), the duration alone,
/// "dotted eighth note", with the same words a note's value is read with (`score-duration`); a
/// voice chosen (`InputNews::Voice`, F2.22c2a), "Voice 2". `voice` is the number of the voice the
/// next entry goes into: entering note input in a voice other than the first says it too, "Note
/// input, voice 2, quarter note" (precision M6).
/// `None` if a message is missing (never: the catalogues' parity test checks every key).
///
/// The entered notes need nothing here: each becomes the selection, which [`describe`] reads.
#[must_use]
pub(crate) fn note_input(
    doc: &Document,
    news: InputNews,
    value: NoteValue,
    voice: u8,
    localizer: &Localizer,
) -> Option<String> {
    let reader = Reader {
        doc,
        concert_pitch: false,
        localizer,
    };
    let duration = || reader.duration("score-duration", value.base(), value.dots());
    match news {
        // Entering note input in a voice other than the first says it (F2.22c2a, M6): the caret
        // started at a selected note of voice 2, and the next letter writes there.
        InputNews::On if voice > 1 => {
            let mut args = FluentArgs::new();
            args.set("duration", duration()?);
            args.set("voice", u64::from(voice));
            reader.format("score-note-input-on-voice", &args)
        }
        InputNews::On => {
            let mut args = FluentArgs::new();
            args.set("duration", duration()?);
            reader.format("score-note-input-on", &args)
        }
        InputNews::Off => reader.format("score-note-input-off", &FluentArgs::new()),
        InputNews::Duration => duration(),
        InputNews::Voice => {
            let mut args = FluentArgs::new();
            args.set("voice", u64::from(voice));
            reader.format("score-note-input-voice", &args)
        }
    }
}

/// What the screen reader hears when an edit is refused (F2.22c1, ADR-0066 precision L7): a short
/// reason for the refusals a user meets while writing (cutting a tuplet, not fitting in one,
/// nothing to tie), a general
/// "not possible here" for any other. Nothing else happens on a refusal: no sound, no dialog.
pub(crate) fn refusal(error: &CommandError, localizer: &Localizer) -> Option<String> {
    let key = match error {
        // An entry covering part of a tuplet, and one ending after the tuplet it is written in
        // (F2.22c2c1, precision P6).
        CommandError::Document(DocumentError::OverwritesTuplet(_)) => "score-refused-tuplet",
        CommandError::Document(DocumentError::DoesNotFitTuplet(_)) => "score-refused-tuplet-fit",
        // Primary+2–9 (F2.22c2c2, precision P9): a tuplet across the barline, and one nested
        // deeper than four levels (ADR-0024 §3).
        CommandError::Document(DocumentError::TupletCrossesBarline) => {
            "score-refused-tuplet-barline"
        }
        CommandError::Document(DocumentError::TupletTooDeep) => "score-refused-tuplet-depth",
        CommandError::Document(DocumentError::NothingToTie) => "score-refused-tie",
        // Primary+Alt+1–4 out of note input (F2.22d1, precision U2).
        CommandError::Document(DocumentError::VoiceOccupied(_)) => "score-refused-voice",
        // An ottava line (F2.22d2a, precisions V4, V5): over another one of the staff, or over a
        // note tied to one it would leave out.
        CommandError::Document(DocumentError::Invalid(Violation::OttavaOverlap(_))) => {
            "score-refused-ottava"
        }
        // `<` and `>` (F2.22f1, precision AB6): over another hairpin of the instrument.
        CommandError::Document(DocumentError::Invalid(Violation::HairpinOverlap(_))) => {
            "score-refused-hairpin"
        }
        // S (F2.22f2, precisions AB7–AB8): no two notes to join.
        CommandError::Document(DocumentError::NoNoteToSlur) => "score-refused-slur",
        CommandError::Document(DocumentError::TieLeavesOttava(_)) => "score-refused-ottava-tie",
        // Bar repeats (F2.22d3, precisions R6, R7): music written under a sign, then the reasons
        // why *Repeat previous measure* cannot put one.
        CommandError::Document(DocumentError::Invalid(Violation::BarRepeatNotEmpty(_))) => {
            "score-refused-bar-repeat"
        }
        CommandError::Document(DocumentError::NothingToRepeat) => "score-refused-repeat-first",
        // The two- and four-bar signs (F2.22g, precisions AG2, AG4, AG8): the bars they need, another
        // sign in the way, a forced break inside one.
        CommandError::Document(DocumentError::BarRepeatGroup(BarRepeatSpan::Four)) => {
            "score-refused-repeat-four"
        }
        CommandError::Document(DocumentError::BarRepeatGroup(_)) => "score-refused-repeat-two",
        CommandError::Document(DocumentError::InsideBarRepeat(_)) => "score-refused-repeat-beside",
        // Bars put in and taken away (F2.22b1, precisions AH3, AH4).
        CommandError::Document(DocumentError::InsertInBarRepeat(_)) => {
            "score-refused-insert-repeat"
        }
        // A time signature over a bar repeat (F2.22b2), and a tie or a slur that a shorter bar
        // would turn back when the bars are kept (ADR-0026 Y7).
        CommandError::Document(DocumentError::MeterInBarRepeat(_)) => "score-refused-meter-repeat",
        CommandError::Document(DocumentError::LengthInBarRepeat(_)) => {
            "score-refused-length-repeat"
        }
        CommandError::Document(DocumentError::MeterMap(MeterMapError::PickupLongerThanMeter {
            ..
        })) => "score-refused-meter-pickup",
        CommandError::Document(DocumentError::NoBarsLeft) => "score-refused-no-measures-left",
        CommandError::Document(DocumentError::TooManyBars) => "score-refused-too-many-measures",
        CommandError::Document(DocumentError::BreakInBarRepeat(_)) => "score-refused-repeat-break",
        CommandError::Document(DocumentError::BarRepeatLength(_)) => "score-refused-repeat-length",
        CommandError::Document(DocumentError::Invalid(Violation::BarRepeatAcrossForm(_))) => {
            "score-refused-repeat-form"
        }
        CommandError::Document(DocumentError::NotesOfAnotherStaff(_)) => {
            "score-refused-repeat-staff"
        }
        // Copying and pasting (F2C.01b, ADR-0070 CP1–CP7, precision AO8).
        CommandError::Document(DocumentError::NothingToCopy) => "score-refused-copy-nothing",
        CommandError::Document(DocumentError::NotAPassage) => "score-refused-copy-scattered",
        CommandError::Document(DocumentError::CopyOverfullBar(_)) => "score-refused-copy-overfull",
        CommandError::Document(DocumentError::CopyPartOfTuplet(_)) => "score-refused-copy-tuplet",
        CommandError::Document(DocumentError::CopyPartOfBarRepeat(_)) => {
            "score-refused-copy-repeat"
        }
        CommandError::Document(DocumentError::NotEnoughStaves) => "score-refused-paste-staves",
        CommandError::Document(DocumentError::PasteInFreeBar(_)) => "score-refused-paste-free",
        CommandError::Document(DocumentError::InsideEvent(_)) => "score-refused-inside",
        // From the clipboard only: a copy of our own is never broken (F2C.01c).
        CommandError::Document(DocumentError::BrokenFragment) => {
            "score-refused-clipboard-unreadable"
        }
        _ => "score-refused",
    };
    let text = localizer.format(key, None).ok()?;
    // Without the isolation marks Fluent puts around arguments, as every reading here.
    Some(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// What the user did to the stems of the selected chords, for [`stems`] (F2.22c2b, ADR-0066 M10).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StemNews {
    /// X turned every one of `count` chords up.
    Up(usize),
    /// X turned every one of `count` chords down.
    Down(usize),
    /// X flipped chords drawn both ways: some are up now, some down.
    Flipped,
    /// *Automatic stem direction* made `count` chords automatic again.
    Automatic(usize),
}

/// What the screen reader hears after the stems of the selection changed (F2.22c2b, owner's
/// choice N5): "Stem up", "Stems down", "Stems flipped", "Automatic stems". The selection itself
/// is the same objects, so reading it again would sound as if nothing happened; this short
/// sentence says what changed instead. The direction is not added to the reading of a note.
/// `None` if a message is missing (never: the catalogues' parity test checks every key).
pub(crate) fn stems(news: StemNews, localizer: &Localizer) -> Option<String> {
    let (key, count) = match news {
        StemNews::Up(count) => ("score-stems-up", Some(count)),
        StemNews::Down(count) => ("score-stems-down", Some(count)),
        StemNews::Flipped => ("score-stems-flipped", None),
        StemNews::Automatic(count) => ("score-stems-auto", Some(count)),
    };
    let mut args = FluentArgs::new();
    if let Some(count) = count {
        // A count of chords is far below 2⁶⁴.
        args.set("count", u64::try_from(count).unwrap_or(u64::MAX));
    }
    let text = localizer.format(key, Some(&args)).ok()?;
    // Without the isolation marks Fluent puts around arguments, as every reading here.
    Some(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// The message `key` with whole-number arguments, without the isolation marks Fluent puts around
/// them. `None` if it is missing (never: the catalogues' parity test checks every key).
fn news(key: &str, numbers: &[(&'static str, u64)], localizer: &Localizer) -> Option<String> {
    let mut args = FluentArgs::new();
    for &(name, number) in numbers {
        args.set(name, number);
    }
    let text = localizer.format(key, Some(&args)).ok()?;
    Some(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// What the screen reader hears after notes moved to the voice of `rank` (0 is voice 1; F2.22d1,
/// ADR-0066 precision U2): "Moved to voice 2", and how many notes, `left`, had no room there.
pub(crate) fn moved_to_voice(rank: usize, left: usize, localizer: &Localizer) -> Option<String> {
    // A rank is at most 3 and a count of notes far below 2⁶⁴.
    let number = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let voice = ("voice", number(rank.saturating_add(1)));
    if left == 0 {
        news("score-voice-moved", &[voice], localizer)
    } else {
        news(
            "score-voice-moved-some",
            &[voice, ("count", number(left))],
            localizer,
        )
    }
}

/// What the screen reader hears after Delete emptied `count` bars (F2.22d1, precision U5).
pub(crate) fn bars_cleared(count: u32, localizer: &Localizer) -> Option<String> {
    news(
        "score-measures-cleared",
        &[("count", u64::from(count))],
        localizer,
    )
}

/// What the user hears and sees after `count` bars were put in (F2.22b1, ADR-0066 precision AH2).
pub(crate) fn bars_added(count: u32, localizer: &Localizer) -> Option<String> {
    news(
        "score-measures-added",
        &[("count", u64::from(count))],
        localizer,
    )
}

/// What the user hears and sees after `count` bars were taken away on every staff (F2.22b1,
/// precision AH3).
pub(crate) fn bars_deleted(count: u32, localizer: &Localizer) -> Option<String> {
    news(
        "score-measures-deleted",
        &[("count", u64::from(count))],
        localizer,
    )
}

/// What the *Insert measures…* dialog says of a number that is not one from 1 to `most`.
pub(crate) fn wrong_count(most: u32, localizer: &Localizer) -> Option<String> {
    news("bars-dialog-wrong", &[("most", u64::from(most))], localizer)
}

/// What happened to bar-repeat signs, for [`bar_repeats`] (F2.22d3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarRepeatNews {
    /// One of the commands of the *Measure repeats* menu put them.
    Added,
    /// Delete took them away.
    Removed,
}

/// What the screen reader hears after `count` bar-repeat signs were added or removed (F2.22d3,
/// ADR-0066 precisions R3, R8).
pub(crate) fn bar_repeats(
    what: BarRepeatNews,
    count: u32,
    localizer: &Localizer,
) -> Option<String> {
    let key = match what {
        BarRepeatNews::Added => "score-bar-repeats-added",
        BarRepeatNews::Removed => "score-bar-repeats-removed",
    };
    news(key, &[("count", u64::from(count))], localizer)
}

/// What the screen reader hears after Enter or Primary+Enter put `count` breaks of a kind, or
/// removed them with `None` (F2.22d1, precisions U7, U10).
pub(crate) fn breaks(
    kind: Option<BreakKind>,
    count: usize,
    localizer: &Localizer,
) -> Option<String> {
    let key = match kind {
        Some(BreakKind::System) => "score-break-system",
        Some(BreakKind::Page) => "score-break-page",
        None => "score-break-removed",
    };
    let count = u64::try_from(count).unwrap_or(u64::MAX);
    news(key, &[("count", count)], localizer)
}

/// What the screen reader hears after `count` ottava lines were added, one per staff (F2.22d2a,
/// ADR-0066 precision V3).
pub(crate) fn ottavas_added(count: usize, localizer: &Localizer) -> Option<String> {
    counted("score-ottava-added", count, localizer)
}

/// The marks put on a selection, for [`marked`] (F2.22f1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MarkNews {
    /// Dynamics.
    Dynamic,
    /// Hairpins.
    Hairpin,
    /// Slurs (F2.22f2): only ever added this way (X, which changes them, has [`SlurNews`]).
    Slur,
}

/// What the screen reader hears after `count` marks were `added`, or only changed, on the selection
/// (F2.22f1, ADR-0066 precisions AB2–AB5).
pub(crate) fn marked(
    news: MarkNews,
    added: bool,
    count: usize,
    localizer: &Localizer,
) -> Option<String> {
    let key = match (news, added) {
        (MarkNews::Dynamic, true) => "score-dynamic-added",
        (MarkNews::Dynamic, false) => "score-dynamic-changed",
        (MarkNews::Hairpin, true) => "score-hairpin-added",
        (MarkNews::Hairpin, false) => "score-hairpin-changed",
        (MarkNews::Slur, _) => "score-slur-added",
    };
    counted(key, count, localizer)
}

/// What happened to a slur, for [`slur`] (F2.22f2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SlurNews {
    /// S in note input opened one on the note just written (precision AB8).
    Opened,
    /// S again on the same note, before another was written: no slur.
    Cancelled,
    /// X put every selected slur above the notes (precision AB9).
    Above,
    /// X put every selected slur below.
    Below,
    /// X flipped slurs of both sides.
    Flipped,
}

/// What the screen reader hears about slurs (F2.22f2, ADR-0066 precisions AB8–AB9): short, like
/// [`stems`], since the selection is the same.
pub(crate) fn slur(what: SlurNews, localizer: &Localizer) -> Option<String> {
    let key = match what {
        SlurNews::Opened => "score-slur-opened",
        SlurNews::Cancelled => "score-slur-cancelled",
        SlurNews::Above => "score-slur-above",
        SlurNews::Below => "score-slur-below",
        SlurNews::Flipped => "score-slur-flipped",
    };
    news(key, &[], localizer)
}

/// What the screen reader hears, and the score shows, when the selected notes have no other spelling
/// (F2.22f2, precision AB10): microtonal ones only.
pub(crate) fn no_other_spelling(localizer: &Localizer) -> Option<String> {
    news("score-spelling-none", &[], localizer)
}

/// What the screen reader hears, and the score shows, when the mark asked for is there already
/// (F2.22f1).
pub(crate) fn mark_there(localizer: &Localizer) -> Option<String> {
    news("score-mark-there", &[], localizer)
}

/// What the screen reader hears after `count` tuplets became normal notes (F2.22d2a, V8).
pub(crate) fn tuplets_plain(count: usize, localizer: &Localizer) -> Option<String> {
    counted("score-tuplets-plain", count, localizer)
}

/// What the screen reader hears after Delete removed `count` objects (F2.22d2a, V6, V7).
pub(crate) fn objects_deleted(count: usize, localizer: &Localizer) -> Option<String> {
    counted("score-objects-deleted", count, localizer)
}

/// What happened to the music of a fragment, for [`copied`] (F2C.01b).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CopyNews {
    /// *Copy* kept it.
    Copied,
    /// *Cut* kept it and took it away.
    Cut,
    /// *Paste* or *Repeat selection* wrote it.
    Pasted,
}

/// What the screen reader hears after music was copied, cut or pasted (F2C.01b, ADR-0070 precisions
/// AO6, AO7): "2 measures copied", or how many notes and rests (a chord is one), then how many
/// signs, `left`, a paste left out.
pub(crate) fn copied(
    what: CopyNews,
    fragment: &Fragment,
    left: usize,
    localizer: &Localizer,
) -> Option<String> {
    let (key, count) = match (what, fragment.bars()) {
        (CopyNews::Copied, Some(bars)) => ("score-copied-measures", bars),
        (CopyNews::Cut, Some(bars)) => ("score-cut-measures", bars),
        (CopyNews::Pasted, Some(bars)) => ("score-pasted-measures", bars),
        (CopyNews::Copied, None) => ("score-copied-notes", fragment.events()),
        (CopyNews::Cut, None) => ("score-cut-notes", fragment.events()),
        (CopyNews::Pasted, None) => ("score-pasted-notes", fragment.events()),
    };
    let mut segments = vec![counted(key, count, localizer)?];
    if left > 0 {
        segments.push(signs_left_out(left, localizer)?);
    }
    let separator = localizer.format("score-reading-separator", None).ok()?;
    Some(segments.join(&separator))
}

/// What the score shows after a paste that left `count` signs out, because one that is there already
/// goes on past the pasted music (F2C.01b, ADR-0070 CP4, precision AO7).
pub(crate) fn signs_left_out(count: usize, localizer: &Localizer) -> Option<String> {
    counted("score-pasted-signs-left", count, localizer)
}

/// What the user hears and sees when there is no music to paste (F2C.01c, ADR-0070 precision AP7).
pub(crate) fn no_music(reason: &NoMusic, localizer: &Localizer) -> Option<String> {
    let key = match reason {
        NoMusic::Empty => "score-refused-clipboard-empty",
        NoMusic::Text(MusicTextError::NotMusic) => "score-refused-clipboard-other",
        NoMusic::Text(MusicTextError::OtherVersion { .. }) => "score-refused-clipboard-version",
        NoMusic::Text(MusicTextError::TooLarge { .. } | MusicTextError::Unreadable { .. }) => {
            "score-refused-clipboard-unreadable"
        }
        NoMusic::Clipboard(_) => "score-refused-clipboard-failed",
    };
    news(key, &[], localizer)
}

/// What the user hears and sees when music could not be put on the clipboard (F2C.01c, AP5, AP8).
pub(crate) fn not_copied(reason: &NotCopied, localizer: &Localizer) -> Option<String> {
    let key = match reason {
        NotCopied::Text(_) => "score-refused-copy-large",
        NotCopied::Clipboard(_) => "score-refused-clipboard-failed",
    };
    news(key, &[], localizer)
}

/// What the user hears and sees when *Paste* has no place to paste at (F2C.01b, precision AO1).
pub(crate) fn no_place_to_paste(localizer: &Localizer) -> Option<String> {
    news("score-refused-paste-place", &[], localizer)
}

/// The message `key`, whose one argument is `$count`.
fn counted(key: &str, count: usize, localizer: &Localizer) -> Option<String> {
    let count = u64::try_from(count).unwrap_or(u64::MAX);
    news(key, &[("count", count)], localizer)
}

/// What changed in note input, for [`note_input`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InputNews {
    /// Note input was switched on.
    On,
    /// Note input was switched off.
    Off,
    /// The duration of the next entry changed (a digit, the dot).
    Duration,
    /// The voice of the next entry was chosen (Primary+Alt+1–4, F2.22c2a, precision M6).
    Voice,
}

/// What the screen reader hears after *Respell by key signature* changed `count` notes, or found
/// them all in order (F2.22d2b, ADR-0066 precision Q9).
pub(crate) fn respelled(count: usize, localizer: &Localizer) -> Option<String> {
    if count == 0 {
        news("score-respelled-none", &[], localizer)
    } else {
        counted("score-respelled", count, localizer)
    }
}

/// What an empty score shows, and what N says there (F2.22e2, ADR-0068 AA6): the score has no
/// instruments yet, and the command that adds one.
pub(crate) fn no_instruments(localizer: &Localizer) -> Option<String> {
    news("score-no-instruments", &[], localizer)
}

/// What the screen reader hears after the *Instruments…* dialog (F2.22e2, ADR-0068 AA7): how many
/// instruments were `added`, how many `removed` and how many `renamed` (F2.22e3b, also after a
/// change of names from the score), each said only if there are any.
pub(crate) fn instruments_changed(
    added: usize,
    removed: usize,
    renamed: usize,
    localizer: &Localizer,
) -> Option<String> {
    let mut segments = Vec::new();
    for (key, number) in [
        ("score-instruments-added", added),
        ("score-instruments-removed", removed),
        ("score-instruments-renamed", renamed),
    ] {
        if number > 0 {
            segments.push(counted(key, number, localizer)?);
        }
    }
    let separator = localizer.format("score-reading-separator", None).ok()?;
    Some(segments.join(&separator))
}

/// "time signature 7/8", with "beats 2+2+3" when it is counted by a grouping of its own (F2.22b2):
/// a time signature on the score, and what is heard after a new one was set. C is "time signature
/// common time, 4/4" (F2.22b4, AI6): what it is called and what it means.
pub(crate) fn meter_name(change: &MeterChange, localizer: &Localizer) -> Option<String> {
    let mut args = FluentArgs::new();
    args.set("meter", meter_text(&change.meter));
    let key = if let Some(name) = symbol_name(change.symbol, localizer) {
        args.set("name", name);
        "score-reading-meter-sign"
    } else {
        "score-reading-meter"
    };
    let mut text = localizer.format(key, Some(&args)).ok()?;
    if let Some(grouping) = &change.grouping {
        let mut args = FluentArgs::new();
        args.set("grouping", grouping_text(grouping, &change.meter));
        text.push_str(&localizer.format("score-reading-separator", None).ok()?);
        text.push_str(
            &localizer
                .format("score-reading-grouping", Some(&args))
                .ok()?,
        );
    }
    Some(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// What the user hears and sees after the beats of `count` bars were grouped anew (F2.22b2, AH10):
/// only the beams show it, and bars without short notes nothing.
pub(crate) fn beats_grouped(count: usize, localizer: &Localizer) -> Option<String> {
    counted("score-beats-grouped", count, localizer)
}

/// Why nothing happened to the first time signature (AH9), or why *Group beats…* did not open
/// (AH10): the message `key`, shown too.
pub(crate) fn plain(key: &str, localizer: &Localizer) -> Option<String> {
    news(key, &[], localizer)
}

/// What the screen reader hears after a new key was set (F2.22d2b, precision Q3): "key signature,
/// D major, 2 sharps", the words it uses for a key signature on the score (ADR-0065 RD9).
pub(crate) fn key_set(key: Key, localizer: &Localizer) -> Option<String> {
    let mut segments = vec![news("score-reading-key-signature", &[], localizer)?];
    segments.extend(key_name(key, localizer));
    segments.push(key_accidentals(key, localizer)?);
    let separator = localizer.format("score-reading-separator", None).ok()?;
    Some(segments.join(&separator))
}

/// The name of `key`, "D major"; `None` when its mode gives it no tonic. Shared by the readings
/// and the *Key signature…* dialog.
pub(crate) fn key_name(key: Key, localizer: &Localizer) -> Option<String> {
    let Key::Traditional(key) = key;
    let (step, alteration) = key.tonic()?;
    // The tonic as a pitch class: the step and its accidental, without an octave.
    let alter = match alteration.semitones().numerator() {
        1 => "sharp",
        -1 => "flat",
        2 => "double-sharp",
        -2 => "double-flat",
        3 => "triple-sharp",
        -3 => "triple-flat",
        _ => "natural",
    };
    let mode = match key.mode() {
        Mode::Major => "major",
        Mode::Minor => "minor",
        Mode::Dorian => "dorian",
        Mode::Phrygian => "phrygian",
        Mode::Lydian => "lydian",
        Mode::Mixolydian => "mixolydian",
        Mode::Locrian => "locrian",
        Mode::None => "none",
    };
    let mut args = FluentArgs::new();
    args.set("step", step_word(step));
    args.set("alter", alter);
    args.set("mode", mode);
    let text = localizer.format("score-key", Some(&args)).ok()?;
    Some(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// How many accidentals `key` has: "2 sharps", "no accidentals".
pub(crate) fn key_accidentals(key: Key, localizer: &Localizer) -> Option<String> {
    let Key::Traditional(key) = key;
    let fifths = key.fifths();
    let mut args = FluentArgs::new();
    args.set("count", u64::from(fifths.unsigned_abs()));
    args.set(
        "kind",
        match fifths.signum() {
            1 => "sharps",
            -1 => "flats",
            _ => "none",
        },
    );
    let text = localizer
        .format("score-reading-key-accidentals", Some(&args))
        .ok()?;
    Some(text.replace(['\u{2068}', '\u{2069}'], ""))
}

/// The word Fluent selects on for a step (`$step`: c, d, e, f, g, a, b), shared by a pitch and a
/// key's tonic.
const fn step_word(step: Step) -> &'static str {
    match step {
        Step::C => "c",
        Step::D => "d",
        Step::E => "e",
        Step::F => "f",
        Step::G => "g",
        Step::A => "a",
        Step::B => "b",
    }
}

/// A number for Fluent: `usize` as `u64`, saturating (never reached: counts of objects and staves).
fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

/// The number a bar is read with: the one printed above it, or none for an uncounted bar
/// (ADR-0018 §5: a pickup, a cadenza bar). An enum rather than an `Option` inside the
/// `Option` that says whether the bar exists, so the two "nothing"s cannot be confused.
enum BarNumber {
    /// The printed number, with its volta letter ("8", "8a").
    Printed(String),
    /// An uncounted bar: no number is printed, and none is read.
    Unnumbered,
}

/// What [`describe`] needs while it builds the segments.
struct Reader<'a> {
    /// The window's document.
    doc: &'a Document,
    /// The view shows the score at concert pitch: no transposition.
    concert_pitch: bool,
    /// The interface's catalogues.
    localizer: &'a Localizer,
}

impl Reader<'_> {
    /// Formats message `key` with `args`, without Fluent's isolation marks around the arguments
    /// (they would reach the screen reader as characters, as for the keys' names in
    /// `crate::actions`). `None` if the message is missing or fails.
    fn format(&self, key: &str, args: &FluentArgs<'_>) -> Option<String> {
        let text = self.localizer.format(key, Some(args)).ok()?;
        Some(text.replace(['\u{2068}', '\u{2069}'], ""))
    }

    /// The segments of one selected object (a note, an event, or another object). `alone` says
    /// the selection holds only this object: an object with no reading of its own ([`objects`])
    /// then says "1 item selected"; with several objects that count is already there.
    fn object(&self, object: Selected, alone: bool, out: &mut Vec<String>) -> Option<()> {
        match object {
            Selected::Note(id) => {
                let (event, note) = self.doc.note(id)?;
                self.note(&event, Some(note), out)
            }
            Selected::Event(id) => {
                let event = self.doc.event(id)?;
                self.note(&event, None, out)
            }
            Selected::Meter(bar) => {
                // A time signature (F2.22b2, AH9): what it says, and its bar; no beat, it stands
                // before the first one.
                let index = self.doc.bars().index_of(bar)?;
                let change = self.doc.meter_map().meter_change_at(index)?;
                out.push(meter_name(&change, self.localizer)?);
                out.push(self.bar(bar)?);
                Some(())
            }
            Selected::Object(raw) => {
                // A kind with a reading (RD9) says itself; any other says only that one item is
                // selected (with several objects that count is already there).
                let mut own = Vec::new();
                if self.other(raw, &mut own).is_some() {
                    out.append(&mut own);
                } else if alone {
                    let mut args = FluentArgs::new();
                    args.set("count", 1_u64);
                    out.push(self.format("score-reading-objects", &args)?);
                }
                Some(())
            }
        }
    }

    /// The segments of an event, or of one of its noteheads (`note`): what it is, its value, the
    /// facts that hold, then where it is (RD3, RD4).
    fn note(&self, event: &EventRef<'_>, note: Option<&Note>, out: &mut Vec<String>) -> Option<()> {
        let body = event.event();
        let staff = body.staff();
        if let Some(chord) = body.chord() {
            // Lowest first, as a musician reads a chord (the model keeps them in pitch order).
            let notes: Vec<&Note> = chord.notes().collect();
            let single = match note {
                Some(note) => Some(note),
                None if notes.len() == 1 => notes.first().copied(),
                None => None,
            };
            if let Some(single) = single {
                out.push(self.pitch(staff, single.pitch())?);
                if notes.len() > 1 {
                    // A notehead of a chord: its place in the chord, from the lowest.
                    let index = notes.iter().position(|n| n.id() == single.id())?;
                    let mut args = FluentArgs::new();
                    args.set("index", count(index + 1));
                    args.set("count", count(notes.len()));
                    out.push(self.format("score-reading-note-of", &args)?);
                }
            } else {
                let mut args = FluentArgs::new();
                args.set("count", count(notes.len()));
                out.push(self.format("score-reading-chord", &args)?);
                for n in &notes {
                    out.push(self.pitch(staff, n.pitch())?);
                }
            }
            out.push(self.duration(
                "score-duration",
                chord.value().base(),
                chord.value().dots(),
            )?);
            // The tie of the note read (a whole chord's ties are read note by note).
            if let Some(single) = single {
                match single.tie() {
                    Tie::None => {}
                    Tie::To(_) => out.push(self.format("score-reading-tied", &FluentArgs::new())?),
                    Tie::LetRing => {
                        out.push(self.format("score-reading-let-ring", &FluentArgs::new())?);
                    }
                }
            }
        } else if let orchestra_core_model::EventBody::Rest(rest) = body.body() {
            match rest.value() {
                RestValue::Value(value) => {
                    out.push(self.duration("score-rest", value.base(), value.dots())?);
                }
                RestValue::WholeBar => {
                    out.push(self.format("score-rest-whole-bar", &FluentArgs::new())?);
                }
            }
        }
        if let Some(grace) = body.grace() {
            let mut args = FluentArgs::new();
            args.set(
                "kind",
                match grace.kind {
                    GraceKind::Acciaccatura => "acciaccatura",
                    GraceKind::Appoggiatura => "appoggiatura",
                },
            );
            out.push(self.format("score-reading-grace", &args)?);
        }
        self.voice(event, out)?;
        self.tuplet(event, out)?;
        self.position(event, out)?;
        out.push(self.staff(staff)?);
        Some(())
    }

    /// The pitch as the page shows it on `staff` (RD6): written for a transposing instrument
    /// unless the view is at concert pitch, with its spelling and its scientific octave.
    fn pitch(&self, staff: StaffId, concert: Pitch) -> Option<String> {
        let (instrument, _) = self.doc.staff(staff)?;
        let pitch = if self.concert_pitch {
            concert
        } else {
            instrument.written_pitch(concert)
        };
        let mut args = FluentArgs::new();
        args.set("step", step_word(pitch.step()));
        args.set("octave", i64::from(pitch.octave()));
        let semitones = pitch.alteration().semitones();
        let alter = if semitones.is_integer() {
            match semitones.numerator() {
                0 => Some("natural"),
                1 => Some("sharp"),
                -1 => Some("flat"),
                2 => Some("double-sharp"),
                -2 => Some("double-flat"),
                3 => Some("triple-sharp"),
                -3 => Some("triple-flat"),
                _ => None,
            }
        } else {
            None
        };
        if let Some(alter) = alter {
            args.set("alter", alter);
            return self.format("score-pitch", &args);
        }
        // A microtonal alteration (ADR-0023): the natural note, then by how much of a **tone** it
        // is raised or lowered (a quarter tone is half a semitone, said "1/4 tone"). The model
        // keeps alterations within ±3 semitones, so the fraction is small.
        let tones = semitones
            .abs()
            .checked_div(orchestra_core_time::Rational::from_integer(2).ok()?)
            .ok()?;
        args.set(
            "direction",
            if semitones.is_negative() {
                "down"
            } else {
                "up"
            },
        );
        args.set("num", tones.numerator());
        args.set("den", tones.denominator());
        self.format("score-pitch-microtonal", &args)
    }

    /// A note value or a rest's name with `key` (`score-duration` or `score-rest`): the base value
    /// as a word Fluent selects on, and the number of dots.
    fn duration(&self, key: &str, base: BaseValue, dots: u8) -> Option<String> {
        let value = match base {
            BaseValue::Maxima => "maxima",
            BaseValue::Longa => "longa",
            BaseValue::Breve => "breve",
            BaseValue::Whole => "whole",
            BaseValue::Half => "half",
            BaseValue::Quarter => "quarter",
            BaseValue::Eighth => "eighth",
            BaseValue::Sixteenth => "sixteenth",
            BaseValue::ThirtySecond => "thirty-second",
            BaseValue::SixtyFourth => "sixty-fourth",
            BaseValue::OneHundredTwentyEighth => "hundred-twenty-eighth",
            BaseValue::TwoHundredFiftySixth => "two-hundred-fifty-sixth",
            BaseValue::FiveHundredTwelfth => "five-hundred-twelfth",
            BaseValue::OneThousandTwentyFourth => "thousand-twenty-fourth",
        };
        let mut args = FluentArgs::new();
        args.set("value", value);
        args.set("dots", u64::from(dots));
        self.format(key, &args)
    }

    /// "voice 2", only when the event's staff is the home of several voices of its instrument
    /// (RD4): a piano's two hands each on their own staff say nothing.
    fn voice(&self, event: &EventRef<'_>, out: &mut Vec<String>) -> Option<()> {
        let (instrument, voice) = self.doc.voice(event.voice())?;
        let home = voice.home_staff();
        let mut sharing = instrument
            .voices()
            .iter()
            .filter(|v| v.home_staff() == home);
        let number = sharing.position(|v| v.id() == voice.id())?;
        // Anything left after it, or anything before it: the staff has more than one voice.
        let more = number > 0 || sharing.next().is_some();
        if more {
            let mut args = FluentArgs::new();
            args.set("number", count(number + 1));
            out.push(self.format("score-reading-voice", &args)?);
        }
        Some(())
    }

    /// "triplet", or the tuplet's ratio, for an event inside one (its innermost tuplet).
    fn tuplet(&self, event: &EventRef<'_>, out: &mut Vec<String>) -> Option<()> {
        let Some(id) = event.event().tuplet() else {
            return Some(());
        };
        let (_, voice) = self.doc.voice(event.voice())?;
        let tuplet = voice.tuplet(id)?;
        let mut args = FluentArgs::new();
        args.set("actual", u64::from(tuplet.actual()));
        args.set("normal", u64::from(tuplet.normal()));
        args.set(
            "kind",
            if tuplet.actual() == 3 && tuplet.normal() == 2 {
                "triplet"
            } else {
                "other"
            },
        );
        out.push(self.format("score-reading-tuplet", &args)?);
        Some(())
    }

    /// The bar and the beat of an event (RD7): "measure 3", then "beat 2" or "beat 2 and 1/2"
    /// (nothing more in a free bar, which has no beats).
    fn position(&self, event: &EventRef<'_>, out: &mut Vec<String>) -> Option<()> {
        self.place(event.bar(), event.offset(), out)
    }

    /// The bar and the beat of the point `offset` into `bar` (RD7), as [`Self::position`] reads
    /// an event's; also the start and the end of the other objects (RD9).
    fn place(&self, bar_id: BarId, offset: Duration, out: &mut Vec<String>) -> Option<()> {
        out.push(self.bar(bar_id)?);
        if let Some(beat) = self.beat(bar_id, offset) {
            out.push(beat);
        }
        Some(())
    }

    /// "beat 2" or "beat 2 and 1/2" for the point `offset` into `bar_id`; `None` in a free bar,
    /// which has no beats. The caller has already read the bar ([`Self::bar`]), so the bar exists
    /// and nothing else can fail here but a missing message, which is never in a released program
    /// (the catalogues' parity test).
    fn beat(&self, bar_id: BarId, offset: Duration) -> Option<String> {
        let bar = self.doc.bars().index_of(bar_id)?;
        let map = self.doc.meter_map();
        let at = BarPosition { bar, offset };
        let beat = map.beat_of(at).ok()??;
        let mut args = FluentArgs::new();
        args.set("beat", u64::from(beat.beat) + 1);
        if beat.offset.is_zero() {
            return self.format("score-reading-beat", &args);
        }
        let length = map.beat_length(bar, beat.beat).ok()??;
        let fraction = beat.offset.checked_ratio(length).ok()?;
        args.set("num", fraction.numerator());
        args.set("den", fraction.denominator());
        self.format("score-reading-beat-between", &args)
    }

    /// "measure 8a" with the number printed above the bar, or "unnumbered measure" for a bar the
    /// numbering skips (ADR-0018 §5).
    fn bar(&self, bar: BarId) -> Option<String> {
        match self.bar_label(bar)? {
            BarNumber::Printed(label) => {
                let mut args = FluentArgs::new();
                args.set("number", label);
                self.format("score-reading-bar", &args)
            }
            BarNumber::Unnumbered => {
                self.format("score-reading-bar-unnumbered", &FluentArgs::new())
            }
        }
    }

    /// A bar-repeat sign, which is all its bars show (F2.22d3, ADR-0066 R9): "measure repeat, repeats
    /// measure 4, measure 5, Piano, upper staff"; for a two- or four-bar sign (F2.22g, AG10) "two-measure
    /// repeat, repeats measures 4 and 5, measures 6 and 7, Piano". `sign` goes from its first to its last
    /// bar.
    fn bar_repeat(&self, sign: BarRange, out: &mut Vec<String>) -> Option<()> {
        let staff = sign.anchor.staff;
        let source = |cell: orchestra_core_model::BarCell| {
            let index = self.doc.bars().index_of(cell.bar)?;
            self.doc.repeated_bar(staff, index)
        };
        let (first, last) = (source(sign.anchor)?, source(sign.focus)?);
        let bars = self
            .doc
            .bars()
            .index_of(sign.focus.bar)?
            .get()
            .checked_sub(self.doc.bars().index_of(sign.anchor.bar)?.get())?
            + 1;
        let mut args = FluentArgs::new();
        args.set("bars", u64::from(bars));
        out.push(self.format("score-reading-bar-repeat", &args)?);
        if bars == 1 {
            args.set("bar", self.bar(first)?);
            out.push(self.format("score-reading-bar-repeat-source", &args)?);
            out.push(self.bar(sign.anchor.bar)?);
        } else {
            args.set("bar", self.bars(first, last, bars)?);
            out.push(self.format("score-reading-bar-repeat-source", &args)?);
            out.push(self.bars(sign.anchor.bar, sign.focus.bar, bars)?);
        }
        out.push(self.staff(staff)?);
        Some(())
    }

    /// "measures 4 and 5", "measures 4 to 7": `count` bars in a row, from `first` to `last`.
    fn bars(&self, first: BarId, last: BarId, count: u32) -> Option<String> {
        let label = |bar| match self.bar_label(bar)? {
            BarNumber::Printed(label) => Some(label),
            BarNumber::Unnumbered => self.format("score-reading-unnumbered", &FluentArgs::new()),
        };
        let mut args = FluentArgs::new();
        args.set("bars", u64::from(count));
        args.set("from", label(first)?);
        args.set("to", label(last)?);
        self.format("score-reading-bars", &args)
    }

    /// The number a bar shows ("8", "8a"), or [`BarNumber::Unnumbered`] for a bar outside the
    /// count (an uncounted bar, ADR-0018 §5); `None` for a bar the document does not have.
    fn bar_label(&self, bar: BarId) -> Option<BarNumber> {
        let label = self.doc.bar_label(bar).ok()?;
        Some(label.map_or(BarNumber::Unnumbered, |label| {
            BarNumber::Printed(match label.letter() {
                Some(letter) => format!("{}{letter}", label.number),
                None => label.number.to_string(),
            })
        }))
    }

    /// The staff by its instrument's name, with its number for an instrument of several staves
    /// ("Piano, staff 2").
    fn staff(&self, staff: StaffId) -> Option<String> {
        let (instrument, _) = self.doc.staff(staff)?;
        let staves = instrument.staves();
        let mut args = FluentArgs::new();
        args.set("instrument", instrument.name().to_owned());
        if staves.len() > 1 {
            let index = staves.iter().position(|s| s.id() == staff)?;
            args.set("staff", count(index + 1));
            self.format("score-reading-staff-of", &args)
        } else {
            self.format("score-reading-staff", &args)
        }
    }

    /// The segment of a range (RD5): how many bars on how many staves, from which bar to which,
    /// and which staves (by name), in one message so each language orders it.
    fn range(
        &self,
        anchor: orchestra_core_model::BarCell,
        focus: orchestra_core_model::BarCell,
        out: &mut Vec<String>,
    ) -> Option<()> {
        let bars = self.doc.bars();
        if anchor.staff == focus.staff
            && let Some(sign) = self
                .doc
                .bar_repeat_sign(anchor.staff, bars.index_of(anchor.bar)?)
            // The whole sign, or the one bar the cursor is in; two signs are a range.
            && (anchor == focus || sign == BarRange { anchor, focus })
        {
            return self.bar_repeat(sign, out);
        }
        let (a, b) = (bars.index_of(anchor.bar)?, bars.index_of(focus.bar)?);
        let (first_bar, last_bar) = if a.get() <= b.get() {
            (anchor.bar, focus.bar)
        } else {
            (focus.bar, anchor.bar)
        };
        let bar_count = a.get().abs_diff(b.get()) + 1;
        // The staves in score order (the engraver's), so "from" is the upper one.
        let order: Vec<StaffId> = self
            .doc
            .tracks()
            .iter()
            .flat_map(|track| track.instrument().staves().iter().map(Staff::id))
            .collect();
        let (s0, s1) = (
            order.iter().position(|s| *s == anchor.staff)?,
            order.iter().position(|s| *s == focus.staff)?,
        );
        let (top, bottom) = (s0.min(s1), s0.max(s1));
        let unnumbered = || self.format("score-reading-unnumbered", &FluentArgs::new());
        let label = |bar| -> Option<String> {
            match self.bar_label(bar)? {
                BarNumber::Printed(label) => Some(label),
                BarNumber::Unnumbered => unnumbered(),
            }
        };
        let mut args = FluentArgs::new();
        args.set("bars", u64::from(bar_count));
        args.set("staves", count(bottom - top + 1));
        args.set("from", label(first_bar)?);
        args.set("to", label(last_bar)?);
        args.set("first", self.staff(*order.get(top)?)?);
        args.set("last", self.staff(*order.get(bottom)?)?);
        out.push(self.format("score-reading-range", &args)?);
        // What the + or − above one selected bar shows (F2.22b3, ADR-0066 AH14).
        let fullness = (bar_count == 1)
            .then(|| bar_fullness(self.doc, a))
            .flatten();
        if let Some(fullness) = fullness {
            let key = match fullness {
                BarFullness::More => "score-reading-bar-more",
                BarFullness::Less => "score-reading-bar-less",
            };
            out.push(self.format(key, &FluentArgs::new())?);
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    //! The sentences on a small document whose content is known note by note (the reference
    //! scores are random): a piano with two voices on its upper staff and a clarinet in B♭, two
    //! bars of 4/4. Upper staff, first voice, bar 1: a chord C4–E4–G4 (quarter), F♯4 (dotted
    //! eighth) tied to F♯4 (sixteenth), a quarter rest, a triplet of eighths A4 B4 C5; bar 2: a
    //! whole-bar rest. Upper staff, second voice: a half note D4. Clarinet: a concert B♭3 quarter,
    //! written C4.
    use super::describe;
    use orchestra_core_model::{
        Alteration, BarCell, BarId, BaseValue, Clef, Document, DocumentBuilder, EventId, Interval,
        Key, Metronome, Mode, NoteId, NoteValue, Pitch, Placement, Quality, RestValue, Selected,
        Selection, Staff, Step, TempoMark, Tie, Tuplet, VoiceId,
    };
    use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
    use orchestra_i18n::{Locale, Localizer};

    /// What the tests select in the document.
    struct Known {
        /// The chord C4–E4–G4.
        chord: EventId,
        /// Its E4.
        e4: NoteId,
        /// The dotted eighth F♯4, tied.
        f_sharp: EventId,
        /// The sixteenth F♯4, a quarter of the beat before beat 3.
        sixteenth: EventId,
        /// The quarter rest.
        rest: EventId,
        /// The triplet's second eighth, B4.
        triplet_b: EventId,
        /// The whole-bar rest of bar 2.
        whole_bar: EventId,
        /// The clarinet's note.
        clarinet: EventId,
    }

    /// The duration `n/den` of a whole note.
    fn d(n: i64, den: i64) -> Duration {
        Duration::from_rational(Rational::new(n, den).unwrap())
    }

    /// The pitch `step` altered by `semitones` (1 a sharp, -1 a flat), in scientific `octave`.
    fn pitch(step: Step, semitones: i64, octave: i8) -> Pitch {
        Pitch::new(step, Alteration::chromatic(semitones).unwrap(), octave)
    }

    /// The triplet of eighths A4 B4 C5 on beat 4 of `bar` in `voice`: its three events.
    fn triplet(b: &mut DocumentBuilder, voice: VoiceId, bar: BarId) -> Vec<EventId> {
        let eighth = NoteValue::plain(BaseValue::Eighth);
        let triplet = b
            .add_tuplet(voice, Tuplet::new(3, 2, eighth).unwrap(), None)
            .unwrap();
        [(0, Step::A, 4), (1, Step::B, 4), (2, Step::C, 5)]
            .into_iter()
            .map(|(k, step, octave)| {
                // Beat 4 starts at 3/4; each triplet eighth lasts 1/12 of a whole note.
                let offset = Duration::from_rational(
                    Rational::new(3, 4)
                        .unwrap()
                        .checked_add(Rational::new(k, 12).unwrap())
                        .unwrap(),
                );
                b.add_chord(
                    Placement::new(voice, bar, offset).in_tuplet(triplet),
                    eighth,
                    &[pitch(step, 0, octave)],
                )
                .unwrap()
                .event
            })
            .collect()
    }

    /// The document described in the module documentation, and what the tests select in it.
    fn document() -> (Document, Known) {
        let quarter = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
        let mut b = DocumentBuilder::new(
            MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap(),
            TempoMark::immediate(None, Metronome::shown(quarter)).unwrap(),
            Key::traditional(0, Mode::Major).unwrap(),
        )
        .unwrap();
        let bars = [b.add_bar().unwrap(), b.add_bar().unwrap()];
        let unison = Interval::new(0, Rational::ZERO);
        let piano = b
            .add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])
            .unwrap();
        let (voice, upper) = {
            let v = &b.document().track(piano).unwrap().instrument().voices()[0];
            (v.id(), v.home_staff())
        };
        let second = b.add_voice(upper).unwrap();
        let down = Interval::from_quality(Quality::Major, 2, true).unwrap();
        let clarinet_track = b
            .add_instrument_track("Clarinet in B♭", down, &[Clef::TREBLE]) // i18n-ignore: test data
            .unwrap();
        let clarinet_voice = b
            .document()
            .track(clarinet_track)
            .unwrap()
            .instrument()
            .voices()[0]
            .id();
        let at = |voice, bar, offset| Placement::new(voice, bar, offset);
        let q = NoteValue::plain(BaseValue::Quarter);
        let chord = b
            .add_chord(
                at(voice, bars[0], Duration::ZERO),
                q,
                &[
                    pitch(Step::C, 0, 4),
                    pitch(Step::E, 0, 4),
                    pitch(Step::G, 0, 4),
                ],
            )
            .unwrap();
        let dotted = NoteValue::new(BaseValue::Eighth, 1).unwrap();
        let f_sharp = b
            .add_chord(at(voice, bars[0], d(1, 4)), dotted, &[pitch(Step::F, 1, 4)])
            .unwrap();
        let sixteenth = b
            .add_chord(
                at(voice, bars[0], d(7, 16)),
                NoteValue::plain(BaseValue::Sixteenth),
                &[pitch(Step::F, 1, 4)],
            )
            .unwrap();
        b.set_tie(f_sharp.notes[0], Tie::To(sixteenth.notes[0]))
            .unwrap();
        let rest = b
            .add_rest(at(voice, bars[0], d(1, 2)), RestValue::Value(q))
            .unwrap();
        let triplet_events = triplet(&mut b, voice, bars[0]);
        let whole_bar = b
            .add_rest(at(voice, bars[1], Duration::ZERO), RestValue::WholeBar)
            .unwrap();
        let _ = b
            .add_chord(
                at(second, bars[0], Duration::ZERO),
                NoteValue::plain(BaseValue::Half),
                &[pitch(Step::D, 0, 4)],
            )
            .unwrap();
        let clarinet = b
            .add_chord(
                at(clarinet_voice, bars[0], Duration::ZERO),
                q,
                &[pitch(Step::B, -1, 3)],
            )
            .unwrap();
        let known = Known {
            chord: chord.event,
            e4: chord.notes[1],
            f_sharp: f_sharp.event,
            sixteenth: sixteenth.event,
            rest,
            triplet_b: triplet_events[1],
            whole_bar,
            clarinet: clarinet.event,
        };
        (b.build().unwrap(), known)
    }

    /// The reading of `objects` in `locale`.
    fn read(doc: &Document, objects: &[Selected], locale: Locale) -> String {
        let mut selection = Selection::default();
        for object in objects {
            selection.toggle(*object);
        }
        describe(doc, &selection, false, &Localizer::new(locale).unwrap()).unwrap()
    }

    #[test]
    fn notes_chords_and_rests_in_american_english() {
        let (doc, k) = document();
        let en = |objects: &[Selected]| read(&doc, objects, Locale::EnUs);
        assert_eq!(
            en(&[Selected::Event(k.chord)]),
            "chord of 3 notes, C4, E4, G4, quarter note, voice 1, measure 1, beat 1, Piano, staff 1"
        );
        assert_eq!(
            en(&[Selected::Note(k.e4)]),
            "E4, note 2 of 3, quarter note, voice 1, measure 1, beat 1, Piano, staff 1" // i18n-ignore: test data
        );
        assert_eq!(
            en(&[Selected::Event(k.f_sharp)]),
            "F sharp 4, dotted eighth note, tied, voice 1, measure 1, beat 2, Piano, staff 1" // i18n-ignore: test data
        );
        // 7/16 is a quarter of a beat before beat 3: three quarters into beat 2.
        assert_eq!(
            en(&[Selected::Event(k.sixteenth)]),
            "F sharp 4, sixteenth note, voice 1, measure 1, beat 2 and 3/4, Piano, staff 1" // i18n-ignore: test data
        );
        assert_eq!(
            en(&[Selected::Event(k.rest)]),
            "quarter rest, voice 1, measure 1, beat 3, Piano, staff 1"
        );
        assert_eq!(
            en(&[Selected::Event(k.triplet_b)]),
            "B4, eighth note, voice 1, triplet, measure 1, beat 4 and 1/3, Piano, staff 1" // i18n-ignore: test data
        );
        assert_eq!(
            en(&[Selected::Event(k.whole_bar)]),
            "full-measure rest, voice 1, measure 2, beat 1, Piano, staff 1"
        );
        // The clarinet's concert B♭3 is written C4, and its one staff has one voice.
        assert_eq!(
            en(&[Selected::Event(k.clarinet)]),
            "C4, quarter note, measure 1, beat 1, Clarinet in B♭" // i18n-ignore: test data
        );
    }

    #[test]
    fn several_objects_say_how_many_then_the_last_picked() {
        let (doc, k) = document();
        assert_eq!(
            read(
                &doc,
                &[Selected::Event(k.chord), Selected::Event(k.rest)],
                Locale::EnUs
            ),
            "2 items selected, quarter rest, voice 1, measure 1, beat 3, Piano, staff 1"
        );
    }

    #[test]
    fn a_range_says_its_bars_and_its_staves() {
        let (doc, _) = document();
        let bars = doc.bars().ids();
        let staves: Vec<_> = doc
            .tracks()
            .iter()
            .flat_map(|t| t.instrument().staves().iter().map(Staff::id))
            .collect();
        let mut selection = Selection::default();
        selection.select_bar(BarCell {
            staff: staves[2],
            bar: bars[1],
        });
        selection.extend_to(BarCell {
            staff: staves[0],
            bar: bars[0],
        });
        let en = Localizer::new(Locale::EnUs).unwrap();
        assert_eq!(
            describe(&doc, &selection, false, &en).unwrap(),
            "2 measures selected on 3 staves, from measure 1 to 2, from Piano, staff 1 to Clarinet in B♭"
        );
        let gb = Localizer::new(Locale::EnGb).unwrap();
        assert_eq!(
            describe(&doc, &selection, false, &gb).unwrap(),
            "2 bars selected on 3 staves, from bar 1 to 2, from Piano, stave 1 to Clarinet in B♭"
        );
    }

    #[test]
    fn the_other_languages_use_their_own_names() {
        let (doc, k) = document();
        let f_sharp = [Selected::Event(k.f_sharp)];
        assert_eq!(
            read(&doc, &f_sharp, Locale::It),
            "Fa diesis 4, croma col punto, legata, voce 1, battuta 1, movimento 2, Piano, rigo 1" // i18n-ignore: test data
        );
        assert_eq!(
            read(&doc, &f_sharp, Locale::De),
            "Fis4, punktierte Achtelnote, übergebunden, Stimme 1, Takt 1, Schlag 2, Piano, Notenzeile 1" // i18n-ignore: test data
        );
        assert_eq!(
            read(&doc, &f_sharp, Locale::Fr),
            "fa dièse 4, croche pointée, liée, voix 1, mesure 1, temps 2, Piano, portée 1"
        );
        assert_eq!(
            read(&doc, &f_sharp, Locale::Es),
            "fa sostenido 4, corchea con puntillo, ligada, voz 1, compás 1, tiempo 2, Piano, pentagrama 1"
        );
        assert_eq!(
            read(&doc, &f_sharp, Locale::EnGb),
            "F sharp 4, dotted quaver, tied, voice 1, bar 1, beat 2, Piano, stave 1" // i18n-ignore: test data
        );
        // A rest agrees with its own noun: a French quarter rest is a "soupir".
        assert_eq!(
            read(&doc, &[Selected::Event(k.rest)], Locale::Fr),
            "soupir, voix 1, mesure 1, temps 3, Piano, portée 1"
        );
    }
}
