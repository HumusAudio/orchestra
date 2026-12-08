// SPDX-License-Identifier: GPL-3.0-or-later

//! Instrument groups: the brackets and sub-brackets that join neighbouring instruments of a score
//! (ADR-0058, SCALETTA F2.20a2b1; owner's choices G1–G4 of 2026-12-08).
//!
//! # What a group is
//! An orchestral score joins the staves of one family (woodwinds, brass, strings) with a thick
//! **bracket** at the left of every system, and the barlines run through the whole group;
//! inside a bracket a thin **sub-bracket** can join a smaller set (Violin I and Violin II, the
//! four horns). Gould ("Behind Bars", the chapter on the layout of a full score) and every
//! notation program do the same. A group is therefore a fact of the **score**, not of a view: it
//! lives in the document, is saved in the file (format version 3), and changes only through
//! commands, with undo.
//!
//! # How a group is kept (G1)
//! A group names the **first and the last track** it covers, in the document's top-to-bottom
//! order: it always covers consecutive tracks, because a bracket can only be drawn over staves
//! that stand next to each other. The document keeps one list of groups, sorted by ID (creation
//! order), so the list is a pure function of its groups: removing one and inserting it back gives
//! the same list, as undo needs (the same rule as every other list, see `crate::edit`).
//!
//! ## Alternatives rejected
//! - **A group field on every track**: the same fact written once per track, which a bug or a
//!   hand-edited file could make contradict itself (two tracks of one "group" with another track
//!   of a different one in between). A range cannot be split.
//! - **A tree of nested groups**: two levels are what scores use; a tree would allow depths that
//!   nobody draws, and need its own rules to keep it a tree.
//!
//! # The rules (checked by `Document::validate`, rule 14, and by the commands)
//! 1. the first track does not come after the last one (a group of one track is allowed: a family
//!    may have a single instrument in a score, and whether to bracket it is a matter of house
//!    style, which the model does not decide);
//! 2. two **brackets** never share a track;
//! 3. every **sub-bracket** lies inside one bracket (rule 2 makes that bracket unique), and two
//!    sub-brackets never share a track.
//!
//! A group may contain instruments of several staves (a piano inside a keyboards bracket): the
//! group joins whole tracks, never single staves.
//!
//! # Barlines (G2)
//! A bracket says whether the barlines run through the whole group ([`GroupKind::Bracket`]'s
//! `barlines_joined`), the usual choice, or stop at each instrument, the choice of choral scores,
//! where the lyrics need the space between the staves. A sub-bracket has no choice of its own: its
//! barlines follow the bracket around it, so a sub-bracket cannot contradict its bracket.
//!
//! # Only explicit groups (G3)
//! Nothing groups the instruments automatically by family: the model does not know an
//! instrument's family yet. Automatic groups come with the library of instruments (SCALETTA, note
//! of F2.20a2b), as a command that adds these same groups, never as a second kind of group.

use crate::document::{Document, DocumentError};
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::id::{GroupId, TrackId};

/// What kind of group, and what it says about its barlines (ADR-0058, G1 and G2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GroupKind {
    /// A bracket: the thick line with curved ends at the left of a family of instruments.
    Bracket {
        /// Whether the barlines run through the whole group (`true`, the usual layout of an
        /// orchestral score), or stop at each instrument (`false`, the layout of a choir, whose
        /// lyrics need the space between the staves).
        barlines_joined: bool,
    },
    /// A sub-bracket: the thin square bracket inside a bracket, for a smaller set of the same
    /// family (Violin I and II). Its barlines follow the bracket that contains it.
    SubBracket,
}

impl GroupKind {
    /// A bracket with its barlines joined: the default of a new bracket. O(1).
    pub const BRACKET: Self = Self::Bracket {
        barlines_joined: true,
    };

    /// Whether this is a bracket (the outer level) rather than a sub-bracket. O(1).
    #[must_use]
    pub const fn is_bracket(self) -> bool {
        matches!(self, Self::Bracket { .. })
    }
}

/// A group of consecutive tracks joined by a bracket or a sub-bracket (see the module
/// documentation for the rules a valid document keeps).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Group {
    /// The group's identity.
    id: GroupId,
    /// Bracket or sub-bracket, with the bracket's barline choice.
    kind: GroupKind,
    /// The first (highest) track the group covers.
    first: TrackId,
    /// The last (lowest) track the group covers; `first` itself for a group of one track.
    last: TrackId,
}

impl Group {
    /// A group with its ID. O(1).
    ///
    /// Public so that a saved document can be described for loading (ADR-0029 S4, owner's choice
    /// ADR-0029 L1 of 2026-11-06): the value only *describes* a group. It enters a document only
    /// through [`Document::from_parts`](crate::Document::from_parts), the builder or a command,
    /// which check it, so no invalid document can come from it.
    #[must_use]
    pub const fn new(id: GroupId, kind: GroupKind, first: TrackId, last: TrackId) -> Self {
        Self {
            id,
            kind,
            first,
            last,
        }
    }

    /// The group's identity. O(1).
    #[must_use]
    pub const fn id(&self) -> GroupId {
        self.id
    }

    /// Bracket or sub-bracket. O(1).
    #[must_use]
    pub const fn kind(&self) -> GroupKind {
        self.kind
    }

    /// The first (highest) track the group covers. O(1).
    #[must_use]
    pub const fn first(&self) -> TrackId {
        self.first
    }

    /// The last (lowest) track the group covers. O(1).
    #[must_use]
    pub const fn last(&self) -> TrackId {
        self.last
    }
}

/// What a new group, or the new state of a group, looks like: the input of
/// [`Command::AddGroup`](crate::Command::AddGroup) and
/// [`Command::ChangeGroup`](crate::Command::ChangeGroup). A group without its ID, which the
/// command takes from the document's counter (adding) or keeps (changing).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GroupSpec {
    /// Bracket or sub-bracket, with the bracket's barline choice.
    pub kind: GroupKind,
    /// The first (highest) track to cover.
    pub first: TrackId,
    /// The last (lowest) track to cover; `first` for a group of one track.
    pub last: TrackId,
}

// ------------------------------------------------------------------------------------------------
// Commands
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::AddGroup`](crate::Command::AddGroup): one [`Edit::Insert`] of a new group
/// with a new ID. The local check that follows (`Document::check_objects`, rule 14) refuses a
/// group that breaks a rule, and the editor then reverts the insertion.
///
/// # Complexity
/// O(tracks) for the edit, O(t + g log g) for the check that follows.
///
/// # Errors
/// [`DocumentError::IdsExhausted`], the edit's ([`DocumentError::UnknownTrack`]); the check's
/// [`DocumentError::Invalid`].
pub(crate) fn add_group(tx: &mut Transaction<'_>, spec: GroupSpec) -> Result<(), CommandError> {
    // The tracks are checked before the ID is taken, so that a refused group spends no ID.
    for track in [spec.first, spec.last] {
        if tx.document().track(track).is_none() {
            return Err(DocumentError::UnknownTrack(track).into());
        }
    }
    let id = GroupId::from_counter(tx.new_id()?);
    tx.apply(Edit::Insert(Object::Group(Group::new(
        id, spec.kind, spec.first, spec.last,
    ))))
}

/// Executes [`Command::ChangeGroup`](crate::Command::ChangeGroup): the same ID with the new kind
/// and tracks, one [`Edit::Replace`]. A change that breaks a rule (a bracket shrunk so that one of
/// its sub-brackets falls outside it, two brackets made to overlap) is **refused**, never repaired
/// by changing other groups: the user sees exactly the change asked for or none (as for the marks,
/// ADR-0026 X3).
///
/// # Complexity
/// O(tracks + groups) for the edit, O(t + g log g) for the check that follows.
///
/// # Errors
/// The edit's ([`DocumentError::UnknownObject`] for a group the document does not have,
/// [`DocumentError::UnknownTrack`]); the check's [`DocumentError::Invalid`].
pub(crate) fn change_group(
    tx: &mut Transaction<'_>,
    id: GroupId,
    spec: GroupSpec,
) -> Result<(), CommandError> {
    tx.apply(Edit::Replace(Object::Group(Group::new(
        id, spec.kind, spec.first, spec.last,
    ))))
}

/// Executes [`Command::RemoveGroup`](crate::Command::RemoveGroup): removes the group and, for a
/// bracket, the sub-brackets inside it first, which would otherwise be left outside any bracket
/// (the cascade of ADR-0058, like the cascade of the form, ADR-0026 X2). Undo puts all of them
/// back.
///
/// # Complexity
/// O(t + g) to find the sub-brackets inside, plus one removal of O(g) for each.
///
/// # Errors
/// [`DocumentError::UnknownObject`] for a group the document does not have.
pub(crate) fn remove_group(tx: &mut Transaction<'_>, id: GroupId) -> Result<(), CommandError> {
    let doc = tx.document();
    let group = *doc
        .group(id)
        .ok_or(DocumentError::UnknownObject(ObjectRef::Group(id)))?;
    let mut inside: Vec<GroupId> = Vec::new();
    if group.kind().is_bracket() {
        let span = span_of(doc, &group)?;
        for other in doc.groups() {
            if !other.kind().is_bracket() {
                let (first, last) = span_of(doc, other)?;
                if span.0 <= first && last <= span.1 {
                    inside.push(other.id());
                }
            }
        }
    }
    for sub in inside {
        tx.apply(Edit::Remove(ObjectRef::Group(sub)))?;
    }
    tx.apply(Edit::Remove(ObjectRef::Group(id)))
}

/// The positions in the score of a group's first and last tracks, counted from 0 at the top.
/// O(tracks).
///
/// # Errors
/// [`DocumentError::UnknownTrack`] (the edits keep the tracks of every group in the document, so
/// this would be a bug of the model, reported rather than a panic).
fn span_of(doc: &Document, group: &Group) -> Result<(usize, usize), DocumentError> {
    let at = |track: TrackId| {
        doc.track_position(track)
            .ok_or(DocumentError::UnknownTrack(track))
    };
    Ok((at(group.first())?, at(group.last())?))
}
