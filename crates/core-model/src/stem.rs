// SPDX-License-Identifier: GPL-3.0-or-later

//! Stem directions chosen by the user: an **engraving choice** kept per chord (ADR-0067, SCALETTA
//! F2.22c2b; owner's choices M8–M10 of 2026-12-23 and N1–N7 of 2026-12-24; ADR-0056 EG11).
//!
//! # What it is
//! The engraver gives every chord a stem direction of its own (ADR-0056 S3: away from the middle
//! line; a beam group takes one direction for all its members; in a cell with several voices the
//! voice decides, V2). The user can **force** a chord's stem up or down instead: MuseScore's and
//! Sibelius's "flip" (X). The choice changes how the score looks and nothing else: no written
//! pitch, duration or voice moves, and playback ignores it, like the forced breaks (ADR-0059) and
//! the spacing (ADR-0060), the other engraving choices.
//!
//! # How it is kept (M8)
//! A hash map from the chord's [`EventId`] to its [`StemDirection`], in the document's engraving
//! layer. **No entry means automatic**: the engraver's own rules apply. Like a bar's spacing factor
//! (ADR-0060, option 1), an entry has no ID of its own: it is a property of its chord, at most one
//! per chord by construction, named by the chord in the change set and the undo history
//! ([`ObjectRef::Stem`]). A hash map because the choices can be many (a whole passage flipped at
//! once) and the engraver asks for each chord it draws: O(1) per question.
//!
//! The choice belongs to the event, so it follows the chord wherever its ID goes: moved by the DAW
//! view, its pitch or duration changed, it keeps its forced direction. A grace chord is an event
//! too, and takes a choice the same way (M9).
//!
//! # The rule (17, checked by `Document::validate` and by the local check of every command)
//! Every entry names an **event of the document that is a chord** (N1): a rest has no stem, so a
//! choice on it would be invisible data that a file could carry and no command could show.
//!
//! # Events deleted, chords become rests (N1)
//! Many commands take events away (deleting, overwriting, deleting bars, a meter rewrite, the DAW
//! view's rewrite of a tie chain…), and some turn a chord into a rest keeping its ID. Rather than
//! teaching each of them to clear the choice, the editor does it **once, after every command**,
//! for every event the command removed or replaced that is no longer a chord (see
//! `Editor::clear_stems_of_gone_events`), as it already does for the pass-specific offsets of the
//! deleted notes (ADR-0028 T5). The removal is part of the same command, so one undo puts the
//! choice back with its chord; no command can forget it, and rule 17 then holds by construction.
//!
//! For the same reason the edit layer itself accepts a choice whose event is missing: while the
//! undo of such a command runs, the inverse that puts the choice back is applied **before** the
//! inverse that puts its event back (inverses run last first). The local check of the command, and
//! `validate`, refuse any entry that is still dangling when a command ends.
//!
//! ## Alternatives rejected
//! - **A field on the chord**: the chord is written intent (ADR-0003), and the engraving choices
//!   stand apart as a layer of their own (ADR-0056 EG11); a field would also make every chord
//!   larger for a choice most chords never take.
//! - **The choice on the voice**: MuseScore and Sibelius flip single chords; a voice's direction
//!   already comes from its rank in a cell with several voices (V2).
//! - **Clearing the choice in each command that deletes events**: two places delete events today,
//!   but many more turn a chord into a rest or replace it; one central step cannot be forgotten.

use crate::DocumentError;
use crate::document::Document;
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::id::{EventId, IdSet};
use crate::validate::Violation;

/// The direction a chord's stem is forced to (ADR-0067). The absence of a choice, "automatic", is
/// written `Option::<StemDirection>::None` wherever it can occur, so that no value means two things.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum StemDirection {
    /// The stem goes up from the noteheads, on their right.
    Up,
    /// The stem goes down from the noteheads, on their left.
    Down,
}

impl StemDirection {
    /// The other direction: what X gives a chord drawn this way (M10). O(1).
    #[must_use]
    pub const fn flipped(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
        }
    }

    /// Whether the stem goes up. The engraver works with `bool`s ("up?"), so this is the one
    /// conversion from the model's type to its. O(1).
    #[must_use]
    pub const fn is_up(self) -> bool {
        matches!(self, Self::Up)
    }

    /// The direction of a stem that goes up when `up` is true: the conversion the other way, for
    /// the window that asks the engraver what it drew (M10). O(1).
    #[must_use]
    pub const fn from_up(up: bool) -> Self {
        if up { Self::Up } else { Self::Down }
    }
}

// ------------------------------------------------------------------------------------------------
// The command
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::SetStem`](crate::Command::SetStem): forces the stem of every chord of
/// `events` to `direction`, or takes the choice away (`None`, automatic). Per chord, one edit at
/// most: an [`Edit::Insert`] for a chord without a choice, an [`Edit::Replace`] for a chord with the
/// other one, an [`Edit::Remove`]; a chord that already has what is asked gets no edit, and a chord
/// named twice is treated once. All the edits form one step of undo.
///
/// # Why one direction for all the chords
/// The command says what the user asked: "these chords up", "these automatic". Flipping a mixed
/// selection (N2) is two such commands in one transaction, one for the chords drawn up and one for
/// those drawn down: the window knows what is drawn, the model does not need to.
///
/// # Complexity
/// O(n) hash lookups for the n events named (each event's place and its choice), plus the edits,
/// each O(1) on average (and O(1) to mark the event's cell as changed).
///
/// # Errors
/// [`DocumentError::UnknownEvent`] for an event the document does not have; [`DocumentError::Invalid`]
/// with [`Violation::StemOnRest`] for a rest. Both are checked for every event before any edit, so a
/// refused command changes nothing even before the editor reverts it.
pub(crate) fn set_stem(
    tx: &mut Transaction<'_>,
    events: &[EventId],
    direction: Option<StemDirection>,
) -> Result<(), CommandError> {
    let doc = tx.document();
    for &event in events {
        check_chord(doc, event)?;
    }
    // The edits first, then their application: the document cannot be borrowed while it changes.
    // An event named twice would get a second, identical edit that fails as a duplicate: skip it.
    let mut seen = IdSet::<EventId>::default();
    let mut edits = Vec::new();
    for &event in events {
        if !seen.insert(event) {
            continue;
        }
        match (doc.stem(event), direction) {
            (None, None) => {}
            (Some(old), Some(new)) if old == new => {}
            (None, Some(new)) => edits.push(Edit::Insert(Object::Stem {
                event,
                direction: new,
            })),
            (Some(_), Some(new)) => edits.push(Edit::Replace(Object::Stem {
                event,
                direction: new,
            })),
            (Some(_), None) => edits.push(Edit::Remove(ObjectRef::Stem(event))),
        }
    }
    for edit in edits {
        tx.apply(edit)?;
    }
    Ok(())
}

/// Checks that `event` is an event of the document and a chord: what rule 17 asks of an event with
/// a stem choice. O(1) on average (one lookup of the event's place, then its chunk).
///
/// # Errors
/// [`DocumentError::UnknownEvent`], or [`DocumentError::Invalid`] with [`Violation::StemOnRest`].
pub(crate) fn check_chord(doc: &Document, event: EventId) -> Result<(), DocumentError> {
    let found = doc.event(event).ok_or(DocumentError::UnknownEvent(event))?;
    if found.event().chord().is_none() {
        return Err(DocumentError::Invalid(Violation::StemOnRest(event)));
    }
    Ok(())
}

impl Document {
    /// Checks rule 17 (ADR-0067): every event with a stem choice is an event of the document and a
    /// chord.
    ///
    /// # Complexity
    /// O(k) lookups for the k chords with a choice; nothing for a document without choices, the
    /// common case.
    ///
    /// # Errors
    /// As [`check_chord`].
    pub(crate) fn check_stems(&self) -> Result<(), DocumentError> {
        for &event in self.stems.keys() {
            check_chord(self, event)?;
        }
        Ok(())
    }
}
