// SPDX-License-Identifier: GPL-3.0-or-later

//! Forced system and page breaks: the first **engraving choice** the document keeps (ADR-0059,
//! SCALETTA F2.20a3b; owner's choices B1–B10 of 2026-12-09; ADR-0056 EG11).
//!
//! # A third layer of the document
//! ADR-0003 gives every note two layers: the written intent and its performance. ADR-0056 EG11
//! adds a third one for the whole score, the **engraving choices**: decisions about how the score
//! looks on paper that the user takes deliberately, and that therefore must be saved, undone and
//! redone like any other edit, but that change neither what is written nor what is played. A
//! forced break is the first of them: "start a new system (or a new page) at this bar". The
//! engraver (`orchestra-notation-layout`) reads them as fixed points of its line breaking; the
//! playback and the DAW view ignore them, since a break changes no sound.
//!
//! # How a break is kept (B2, B3)
//! A [`SystemBreak`] has an ID (one more kind of the document's single counter, ADR-0022 §1), the
//! **bar that opens the new system**, and its [`BreakKind`]. The bar is named by its ID, never by
//! its index, so inserting or deleting bars before it does not move it: a break stays with the
//! music it was put before, as in every notation program. The document keeps **one list of
//! breaks, sorted by ID** (creation order), a pure function of its breaks, so that removing one
//! and inserting it back gives the same list, as undo needs (the rule of every list of
//! `crate::edit`).
//!
//! The breaks belong to the score's one implicit layout: when parts with layouts of their own
//! arrive, these stay the breaks of the full score, with the same meaning.
//!
//! ## Alternatives rejected
//! - **A flag on every bar**: a bar carries its meter data and nothing else (ADR-0022), and the
//!   engraving choices would then be spread over the musical data instead of standing apart as a
//!   layer; a list also costs nothing for the thousands of bars without a break.
//! - **Breaks by bar index**: inserting a bar would move every break after it onto other music.
//! - **No ID, the bar as the key**: every other object of the document has an ID, and the change
//!   set, the undo history and the file name objects by ID; a break is no exception.
//!
//! # The rules (checked by `Document::validate`, rule 15, and by the command)
//! 1. a break never stands on the **first bar** of the score, where a system starts anyway;
//! 2. a bar has **at most one** break: a page break already implies the system break.
//!
//! # Deleting bars (B5)
//! A break goes with its bar: deleting a run of bars deletes the breaks on them, like the dynamics
//! inside the run (ADR-0026 §6). Deleting the first bars of the score also deletes the break on
//! the bar that becomes the first one (rule 1). The bars a meter rewrite no longer needs
//! (`crate::rewrite`) take their breaks with them in the same way.

use crate::DocumentError;
use crate::document::Document;
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::id::{BarId, BreakId};
use crate::validate::Violation;

/// What a forced break starts (ADR-0059, B1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BreakKind {
    /// A new system: the bar starts a new line of music.
    System,
    /// A new page: the bar starts a new system at the top of a new page. It implies the system
    /// break, so a bar never needs both.
    Page,
}

/// A forced break before a bar (see the module documentation for the rules).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SystemBreak {
    /// The break's identity.
    id: BreakId,
    /// The bar that opens the new system (or page).
    bar: BarId,
    /// System or page.
    kind: BreakKind,
}

impl SystemBreak {
    /// A break with its ID. O(1).
    ///
    /// Public so that a saved document can be described for loading (ADR-0029 S4, owner's choice
    /// ADR-0029 L1): the value only *describes* a break. It enters a document only through
    /// [`Document::from_parts`](crate::Document::from_parts), the builder or a command, which
    /// check it, so no invalid document can come from it.
    #[must_use]
    pub const fn new(id: BreakId, bar: BarId, kind: BreakKind) -> Self {
        Self { id, bar, kind }
    }

    /// The break's identity. O(1).
    #[must_use]
    pub const fn id(&self) -> BreakId {
        self.id
    }

    /// The bar that opens the new system (or page). O(1).
    #[must_use]
    pub const fn bar(&self) -> BarId {
        self.bar
    }

    /// System or page. O(1).
    #[must_use]
    pub const fn kind(&self) -> BreakKind {
        self.kind
    }
}

// ------------------------------------------------------------------------------------------------
// The command
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::SetBreak`](crate::Command::SetBreak): puts a break of `kind` before `bar`,
/// changes the kind of the break already there, or removes it (`kind` `None`). One edit at most:
/// an [`Edit::Insert`] with a new ID, an [`Edit::Replace`] keeping the ID, or an
/// [`Edit::Remove`]; asking for what is already there changes nothing and records nothing (an
/// empty transaction, which the editor keeps out of the history).
///
/// # Why one command (B4)
/// A user thinks "a break here, of this kind, or none", never of the break's ID: one command
/// covers the three cases, and the ID stays an internal detail (the change set still names it).
///
/// # Complexity
/// O(log bars) to find the bar's index, O(k) over the k breaks (a handful per score) to find the
/// one on the bar; the local check that follows is O(k) too.
///
/// # Errors
/// [`DocumentError::UnknownBar`]; [`DocumentError::Invalid`] with
/// [`Violation::BreakOnFirstBar`] for a break asked on the first bar;
/// [`DocumentError::BreakInBarRepeat`] for a new break inside a two- or four-bar repeat sign
/// (F2.22g); [`DocumentError::IdsExhausted`].
pub(crate) fn set_break(
    tx: &mut Transaction<'_>,
    bar: BarId,
    kind: Option<BreakKind>,
) -> Result<(), CommandError> {
    let doc = tx.document();
    let index = doc.bar_index(bar)?;
    let existing = doc.break_at(bar).copied();
    match (existing, kind) {
        // Nothing there and nothing asked, or exactly what is there: no edit at all.
        (None, None) => Ok(()),
        (Some(old), Some(new)) if old.kind() == new => Ok(()),
        (None, Some(new)) => {
            // Refused before the ID is taken, so that a refused break spends no ID; rule 15 of
            // `validate` would refuse it anyway after the insertion.
            if index.get() == 0 {
                return Err(DocumentError::Invalid(Violation::BreakOnFirstBar(bar)).into());
            }
            // Not inside the group of a two- or four-bar repeat sign (ADR-0066 AG8). Only a new
            // break is refused: one that a file put there can still change kind or go.
            crate::repeat_input::refuse_break_inside(doc, bar, index)?;
            let id = BreakId::from_counter(tx.new_id()?);
            tx.apply(Edit::Insert(Object::Break(SystemBreak::new(id, bar, new))))
        }
        (Some(old), Some(new)) => tx.apply(Edit::Replace(Object::Break(SystemBreak::new(
            old.id(),
            bar,
            new,
        )))),
        (Some(old), None) => tx.apply(Edit::Remove(ObjectRef::Break(old.id()))),
    }
}

/// Removes the breaks standing on a bar for which `on` is true: the step of the commands that take bars away
/// (deleting bars, ADR-0026 §6; the bars a meter rewrite no longer needs), and of the deletion of
/// the first bars, for the bar that becomes the first one (rule 1). Undo puts them back with the
/// bars.
///
/// # Complexity
/// O(k) calls of `on` for the k breaks (a handful), plus one removal of O(k) for each break gone.
/// The callers make `on` cheap: a hash-set lookup for a deleted run, a slice scan of the few bars
/// a rewrite drops.
///
/// # Errors
/// The edits' (none expected: every break named exists).
pub(crate) fn remove_breaks_on(
    tx: &mut Transaction<'_>,
    on: impl Fn(BarId) -> bool,
) -> Result<(), CommandError> {
    // The IDs first, then the edits: the document cannot be borrowed while it changes.
    let gone: Vec<BreakId> = tx
        .document()
        .breaks()
        .iter()
        .filter(|b| on(b.bar()))
        .map(SystemBreak::id)
        .collect();
    for id in gone {
        tx.apply(Edit::Remove(ObjectRef::Break(id)))?;
    }
    Ok(())
}

impl Document {
    /// Checks rule 15 (ADR-0059): every break stands on a bar of the document that is not the
    /// first, and no bar has two breaks.
    ///
    /// # Complexity
    /// O(k log bars) for the k breaks (each bar's index by the bar table), plus a set of k bar IDs
    /// for the duplicates. Allocates nothing for a document without breaks, the common case.
    ///
    /// # Errors
    /// [`DocumentError::UnknownBar`] for a break naming a bar the document does not have (the edits
    /// refuse it, but a hand-written file goes through here too), else [`DocumentError::Invalid`]
    /// with [`Violation::BreakOnFirstBar`] or [`Violation::TwoBreaksOnBar`].
    pub(crate) fn check_breaks(&self) -> Result<(), DocumentError> {
        if self.breaks.is_empty() {
            return Ok(());
        }
        let mut seen = crate::id::IdSet::<BarId>::default();
        for b in &self.breaks {
            if self.bar_index(b.bar())?.get() == 0 {
                return Err(DocumentError::Invalid(Violation::BreakOnFirstBar(b.bar())));
            }
            if !seen.insert(b.bar()) {
                return Err(DocumentError::Invalid(Violation::TwoBreaksOnBar(b.bar())));
            }
        }
        Ok(())
    }
}
