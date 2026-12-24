// SPDX-License-Identifier: GPL-3.0-or-later

//! The editor: the document with its one undo history, and the transactions that change it
//! (ADR-0003 §4, ADR-0026 §2–§3; SCALETTA F1.11b).
//!
//! # Transactions
//! Every change runs inside a **transaction** ([`Editor::transact`]): a sequence of primitive
//! edits (`crate::edit`) that becomes **one step of undo**, whatever its size (pasting 200 notes,
//! deleting 40 bars). If the closure returns an error, the edits already applied are reverted in
//! reverse order before the error is returned: the document is never left half-changed.
//!
//! Derived data is brought up to date once, when the transaction ends: the tempo map is derived
//! again from the tempo marks (ADR-0024 §11) only if a tempo mark or a bar start changed; the
//! other indices are kept up to date by each edit. A tempo map that fails to derive (overflow,
//! absurd tempi) fails the transaction, which is then reverted.
//!
//! # The history
//! Linear (ADR-0026 U7): undo and redo walk one list, and a new transaction after some undos
//! discards the redo steps. Each step is the list of edits that undoes it; applying them returns
//! the list that redoes it, and the other way round, so undo and redo are one mechanism.
//!
//! Bounded by **memory** (ADR-0026 U3): every step records an estimate of the memory its edits
//! hold, and when the total passes the limit ([`DEFAULT_HISTORY_LIMIT`], 128 MB, unless set
//! otherwise) the oldest steps are dropped. The most recent step is always kept, however large. The
//! history is not saved in the project file (ADR-0026 U6).
//!
//! # Commands
//! A [`Command`] (`crate::command`) runs inside a transaction with [`Transaction::execute`], or
//! in a transaction of its own with [`Editor::execute`]. A command is **atomic** even inside a
//! larger transaction: if it fails, the edits it had applied are reverted at once and the
//! transaction goes on as if it had not been tried. A command then passes the **local check**
//! (`crate::command::check`: the cells and the marks it touched); a refusal is reverted the same
//! way.
//!
//! Between the two, the editor removes the **pass-specific offsets of the notes the command
//! deleted** (ADR-0028 §10, T5): every command that takes noteheads out of the document (deleting
//! an event, a chord's notehead, bars, a tuplet, the rewrite of a meter change) records them in
//! its change set, and the editor emits the edits that clear their entries, as part of the same
//! command. Doing it here once, rather than in each of those commands, means no command can forget
//! it; the undo puts the entries back with the notes. The **stem choices** of the events the
//! command removed or turned into rests go the same way, in the same place (ADR-0067, N1).
//!
//! # Gestures (ADR-0026 §4, U4)
//! A drag is one open transaction: [`Editor::begin_gesture`], any number of
//! [`Editor::update_gesture`] calls (each applies a command live and returns its own change set,
//! so every view follows the drag through the notifications, without a private copy of the
//! moving data: ADR-0003), then [`Editor::end_gesture`], which records the whole drag as **one
//! step of undo**, or [`Editor::cancel_gesture`] (Esc), which reverts it.
//!
//! - **Compaction:** inside a gesture, the inverse of a `Replace` of an object already replaced in
//!   the same gesture is dropped: the first one already restores the state before the drag. A
//!   1 000-update drag of one note stores one old value, not 1 000. The same holds for an entry
//!   of a pass-offset table (`Edit::SetPassOffsets`, ADR-0028 §5): a per-pass drag stores the
//!   entry's value from before the drag once.
//! - **The tempo map is live:** a transaction normally derives it once, at its end; a gesture
//!   derives it after every update that touches it (the views draw the moving music with it), and
//!   the end reports the first difference from the map before the gesture.
//! - Nothing else runs while a gesture is open: [`Editor::transact`], [`Editor::undo`] and
//!   [`Editor::redo`] are refused with [`CommandError::GestureOpen`]; the interface ends or
//!   cancels the gesture first.
//! - No merging by time: the history never depends on the clock (ADR-0026 §4).

use std::collections::{HashSet, VecDeque};
use std::error::Error;
use std::fmt;

use orchestra_core_time::{Position, TempoMap};

use crate::change::ChangeSet;
use crate::command::{self, Command};
use crate::document::{Document, DocumentError};
use crate::edit::{Edit, ObjectRef};
use crate::id::{EventId, NoteId};
use crate::marking::PerformanceOffsets;

/// The default memory limit of the history: 128 MB (ADR-0026 §3, U3). Entering a note costs tens
/// of bytes of history; deleting the whole heavy reference score (255 776 notes) about 66 MB.
pub const DEFAULT_HISTORY_LIMIT: usize = 128 * 1024 * 1024;

/// Why a transaction, an undo or a redo failed.
///
/// The `Display` texts are English and meant for developers; the interface maps each variant to a
/// Fluent key (CLAUDE.md §7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CommandError {
    /// An edit was refused, or the tempo map could not be derived at the end. The document is
    /// unchanged.
    Document(DocumentError),
    /// A transaction was started inside another one.
    TransactionOpen,
    /// A transaction, an undo or a redo was asked for while a gesture is open (ADR-0026 §4):
    /// the gesture must be ended or cancelled first.
    GestureOpen,
    /// A gesture was updated, ended or cancelled while none is open.
    NoGesture,
    /// Reverting a failed transaction (or a failed undo or redo) failed too. The first error is
    /// `cause`, the second `rollback`. Never expected: every edit is reverted by its own exact
    /// inverse, on the very state it produced, and the tests check it. Reported rather than
    /// hidden, because the document may then differ from before.
    Rollback {
        /// Why the transaction failed.
        cause: DocumentError,
        /// Why reverting it failed.
        rollback: DocumentError,
    },
}

impl fmt::Display for CommandError {
    /// Writes a short English description of the error, for developers.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Document(e) => write!(f, "{e}"),
            Self::TransactionOpen => f.write_str("a transaction is already open"),
            Self::GestureOpen => f.write_str("a gesture is open: end or cancel it first"),
            Self::NoGesture => f.write_str("no gesture is open"),
            Self::Rollback { cause, rollback } => {
                write!(f, "{cause}; reverting it failed too: {rollback}")
            }
        }
    }
}

impl Error for CommandError {
    /// The underlying document error, if any.
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Document(e) | Self::Rollback { cause: e, .. } => Some(e),
            Self::TransactionOpen | Self::GestureOpen | Self::NoGesture => None,
        }
    }
}

impl From<DocumentError> for CommandError {
    /// Wraps a refused edit, so that `?` works inside a transaction.
    fn from(e: DocumentError) -> Self {
        Self::Document(e)
    }
}

impl From<orchestra_core_time::RationalError> for CommandError {
    /// Wraps an arithmetic error of a command (an overflow: absurd lengths only), so that `?`
    /// works on the time arithmetic inside a command.
    fn from(e: orchestra_core_time::RationalError) -> Self {
        Self::Document(DocumentError::from(e))
    }
}

impl From<orchestra_core_time::MeterMapError> for CommandError {
    /// Wraps a meter map error met by a command (a bar length looked up), so that `?` works on
    /// the meter map inside a command.
    fn from(e: orchestra_core_time::MeterMapError) -> Self {
        Self::Document(DocumentError::from(e))
    }
}

/// One step of the history: the edits that undo (or redo) it, in the order they are applied, and
/// the estimate of the memory they hold.
#[derive(Debug, Clone)]
struct Step {
    /// The edits, applied first to last.
    edits: Vec<Edit>,
    /// Their memory estimate in bytes ([`Edit::heap_bytes`], summed).
    bytes: usize,
    /// The history state ([`Editor::history_state`]) the document is in once these edits are
    /// applied: the state before the transaction for an undo step, the state after it for a redo
    /// step. Set by the editor when the step is stored.
    target: u64,
}

impl Step {
    /// A step from edits listed in the order they were **applied**; the step holds their inverses
    /// in the order that undoes them (last applied, first undone). O(edits).
    ///
    /// The vector is shrunk to its length: it grew by doubling while the transaction ran, so up
    /// to half of it could be spare capacity, which the estimate would not see and the history
    /// would keep for as long as the step lives (measured by `tests/history_memory.rs`: 200 notes
    /// pasted held 53 kB for an estimate of 42 kB). The shrink is one reallocation and copy of the
    /// edits, O(edits), the same order as the reversal.
    fn undoing(applied_inverses: Vec<Edit>) -> Self {
        let mut edits = applied_inverses;
        edits.reverse();
        edits.shrink_to_fit();
        let bytes = edits
            .iter()
            .map(Edit::heap_bytes)
            .fold(0, usize::saturating_add);
        Self {
            edits,
            bytes,
            target: 0,
        }
    }
}

/// The open transaction: the inverses of the edits applied so far, what they changed, and the
/// tempo map from before (to tell where the rebuilt one differs).
#[derive(Debug)]
struct Open {
    /// The inverse of every edit applied, in the order the edits were applied.
    inverses: Vec<Edit>,
    /// What the edits changed.
    changes: ChangeSet,
    /// The tempo map when the transaction started.
    tempo_before: TempoMap,
    /// `Some` while the transaction is a gesture: the objects whose `Replace` inverse (or pass
    /// entries whose `SetPassOffsets` inverse) is already recorded, for the compaction (see the
    /// module documentation).
    gesture: Option<HashSet<Compacted>>,
}

/// What the compaction of a gesture keeps one inverse of (see the module documentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Compacted {
    /// An object replaced with [`Edit::Replace`].
    Object(ObjectRef),
    /// An entry (note, pass) of a pass-offset table, set with [`Edit::SetPassOffsets`].
    Pass(NoteId, u32),
}

impl Compacted {
    /// The key of an inverse that the compaction may drop, or `None` for an inverse that is always
    /// kept (insertions, removals, bars, meter and initial values: rare inside a drag, and their
    /// order matters for the structure). O(1).
    const fn of(inverse: &Edit) -> Option<Self> {
        match inverse {
            Edit::Replace(object) => Some(Self::Object(object.reference())),
            Edit::SetPassOffsets { note, pass, .. } => Some(Self::Pass(*note, *pass)),
            _ => None,
        }
    }
}

/// The one project document with its undo history (ADR-0003 §4, ADR-0026).
///
/// It is the only way to change a document once built: every change is a transaction of edits,
/// and every transaction is a step of undo. It belongs to the editing thread (ADR-0022 §7);
/// background readers get snapshots of [`document`](Self::document).
#[derive(Debug)]
pub struct Editor {
    /// The document.
    document: Document,
    /// The steps that undo the last transactions, oldest first.
    undo: VecDeque<Step>,
    /// The steps that redo the undone transactions, the next one to redo last.
    redo: Vec<Step>,
    /// The memory held by every step of `undo` and `redo`, in bytes.
    bytes: usize,
    /// The memory limit of the history, in bytes.
    limit: usize,
    /// The transaction in progress, if any.
    open: Option<Open>,
    /// The history state of the document now (see [`Editor::history_state`]).
    state: u64,
    /// The last history state handed out: a committed transaction takes the next one.
    last_state: u64,
}

impl Editor {
    /// An editor for `document`, with an empty history bounded by [`DEFAULT_HISTORY_LIMIT`]. O(1).
    #[must_use]
    pub fn new(document: Document) -> Self {
        Self::with_history_limit(document, DEFAULT_HISTORY_LIMIT)
    }

    /// An editor whose history holds at most about `bytes` bytes (the most recent step is always
    /// kept, whatever its size). O(1).
    #[must_use]
    pub const fn with_history_limit(document: Document, bytes: usize) -> Self {
        Self {
            document,
            undo: VecDeque::new(),
            redo: Vec::new(),
            bytes: 0,
            limit: bytes,
            open: None,
            state: 0,
            last_state: 0,
        }
    }

    /// The document. O(1).
    #[must_use]
    pub const fn document(&self) -> &Document {
        &self.document
    }

    /// Gives the document back, dropping the history. O(1).
    #[must_use]
    pub fn into_document(self) -> Document {
        self.document
    }

    /// The **history state** of the document (F2.22c1, ADR-0050 DG5 and precision L6 of
    /// ADR-0066): a number naming the content the history has led to. Each committed transaction
    /// gives the document a new state, never used before; an undo gives back the state from
    /// before the undone step, a redo the state after it. So two equal states mean the same
    /// content, reached by going back and forth in the history: the interface compares the state
    /// it saved at with this one, and a change undone back to the saved point no longer counts as
    /// unsaved. A new editor starts at state 0. O(1).
    ///
    /// # Why not the revision?
    /// [`Document::revision`] grows with every change, undo and redo included: it says "something
    /// happened since" (what the automatic copy of ADR-0054 needs), never "back where it was".
    #[must_use]
    pub const fn history_state(&self) -> u64 {
        self.state
    }

    /// How many steps can be undone. O(1).
    #[must_use]
    pub fn undo_steps(&self) -> usize {
        self.undo.len()
    }

    /// How many steps can be redone. O(1).
    #[must_use]
    pub const fn redo_steps(&self) -> usize {
        self.redo.len()
    }

    /// The memory the history holds, by its estimate, in bytes. O(1).
    #[must_use]
    pub const fn history_bytes(&self) -> usize {
        self.bytes
    }

    /// The memory limit of the history, in bytes. O(1).
    #[must_use]
    pub const fn history_limit(&self) -> usize {
        self.limit
    }

    /// Runs `body` as one transaction and, if it succeeds, records it as one step of undo and
    /// returns what it changed. If `body` (or the final derivation of the tempo map) fails, every
    /// edit it applied is reverted and the error returned: the document is as before.
    ///
    /// A transaction that applies no edit changes nothing, records no step and returns an empty
    /// change set. A transaction that changes something discards the redo steps (the history is
    /// linear).
    ///
    /// # Complexity
    /// The cost of the edits, plus O(e log e) to tidy the change set of e entries, plus the tempo
    /// map derivation (≈ 0.6 ms for 250 marks, F1.05b numbers) only when a tempo mark or a bar
    /// start changed.
    ///
    /// # Errors
    /// [`CommandError::TransactionOpen`] if called from inside another transaction; the error of
    /// `body` or of the tempo map; [`CommandError::Rollback`] if reverting failed (never expected).
    pub fn transact<F>(&mut self, body: F) -> Result<ChangeSet, CommandError>
    where
        F: FnOnce(&mut Transaction<'_>) -> Result<(), CommandError>,
    {
        self.begin()?;
        let result = body(&mut Transaction { editor: self });
        match result {
            Ok(()) => self.commit(),
            Err(cause) => {
                self.rollback(cause)?;
                Err(cause)
            }
        }
    }

    /// Undoes the most recent step and returns what it changed, or `None` if there is nothing to
    /// undo. The step moves to the redo list. O(the step's edits) + the tempo map derivation if
    /// needed.
    ///
    /// # Errors
    /// [`CommandError::TransactionOpen`] inside a transaction, [`CommandError::GestureOpen`]
    /// inside a gesture; [`CommandError::Document`] if the
    /// step could not be applied (never expected), in which case the document and the history are
    /// as before; [`CommandError::Rollback`] if even that failed.
    pub fn undo(&mut self) -> Result<Option<ChangeSet>, CommandError> {
        self.refuse_if_open()?;
        let Some(step) = self.undo.pop_back() else {
            return Ok(None);
        };
        self.bytes = self.bytes.saturating_sub(step.bytes);
        match self.run(&step.edits) {
            Ok((mut redo, changes)) => {
                // Redoing comes back to the state from before this undo.
                redo.target = self.state;
                self.state = step.target;
                self.bytes = self.bytes.saturating_add(redo.bytes);
                self.redo.push(redo);
                Ok(Some(changes))
            }
            Err(e) => {
                self.bytes = self.bytes.saturating_add(step.bytes);
                self.undo.push_back(step);
                Err(e)
            }
        }
    }

    /// Redoes the most recently undone step and returns what it changed, or `None` if there is
    /// nothing to redo. As [`undo`](Self::undo), the other way round.
    ///
    /// # Errors
    /// As [`undo`](Self::undo).
    pub fn redo(&mut self) -> Result<Option<ChangeSet>, CommandError> {
        self.refuse_if_open()?;
        let Some(step) = self.redo.pop() else {
            return Ok(None);
        };
        self.bytes = self.bytes.saturating_sub(step.bytes);
        match self.run(&step.edits) {
            Ok((mut undo, changes)) => {
                // Undoing again comes back to the state from before this redo.
                undo.target = self.state;
                self.state = step.target;
                self.bytes = self.bytes.saturating_add(undo.bytes);
                self.undo.push_back(undo);
                self.trim();
                Ok(Some(changes))
            }
            Err(e) => {
                self.bytes = self.bytes.saturating_add(step.bytes);
                self.redo.push(step);
                Err(e)
            }
        }
    }

    /// Executes one command as a transaction of its own (one step of undo) and returns what it
    /// changed. On error the document is as before. Same as
    /// `transact(|tx| tx.execute(command))`.
    ///
    /// # Errors
    /// As [`transact`](Self::transact), and the command's own typed errors.
    pub fn execute(&mut self, command: &Command) -> Result<ChangeSet, CommandError> {
        self.transact(|tx| tx.execute(command))
    }

    /// Whether a gesture is open. O(1).
    #[must_use]
    pub fn in_gesture(&self) -> bool {
        self.open
            .as_ref()
            .is_some_and(|open| open.gesture.is_some())
    }

    /// Opens a gesture: a transaction that stays open across calls, for a drag (ADR-0026 §4).
    /// O(t) to keep a copy of the tempo map.
    ///
    /// # Errors
    /// [`CommandError::GestureOpen`] if one is already open, [`CommandError::TransactionOpen`]
    /// inside a transaction.
    pub fn begin_gesture(&mut self) -> Result<(), CommandError> {
        self.begin()?;
        if let Some(open) = self.open.as_mut() {
            open.gesture = Some(HashSet::new());
        }
        Ok(())
    }

    /// Applies one command live inside the open gesture and returns what **this update**
    /// changed, with the tempo map already derived again if needed (see the module
    /// documentation). If the command fails, only this update is reverted: the gesture stays open
    /// with the updates before it. Each update that changes something bumps the revision, since
    /// the document did change.
    ///
    /// # Complexity
    /// The command's, plus the tempo map derivation (≈ 0.6 ms for 250 marks) only if the update
    /// touched a tempo mark or where bars start, plus O(e) for the compaction of its e inverses.
    ///
    /// # Errors
    /// [`CommandError::NoGesture`] if none is open; the command's own errors; the tempo map's.
    pub fn update_gesture(&mut self, command: &Command) -> Result<ChangeSet, CommandError> {
        if !self.in_gesture() {
            return Err(CommandError::NoGesture);
        }
        let mark = self.open.as_ref().map_or(0, |open| open.inverses.len());
        let mut local = self.execute_open(command)?;
        // The map in the document is the one before this update (edits never touch it).
        if let Err(cause) = self.rederive_tempo(&mut local, None) {
            let tail: Vec<Edit> = self
                .open
                .as_mut()
                .map(|open| open.inverses.drain(mark..).collect())
                .unwrap_or_default();
            self.revert(&tail, cause)?;
            return Err(CommandError::Document(cause));
        }
        let open = self.open.as_mut().ok_or(CommandError::NoGesture)?;
        // Compaction: keep only the first `Replace` inverse of each object in the gesture.
        let tail = open.inverses.split_off(mark);
        if let Some(replaced) = open.gesture.as_mut() {
            for inverse in tail {
                if let Some(key) = Compacted::of(&inverse)
                    && !replaced.insert(key)
                {
                    continue;
                }
                open.inverses.push(inverse);
            }
        }
        open.changes.absorb(local.clone());
        local.tempo_dirty = false;
        local.finish();
        if !local.is_empty() {
            self.document.revision = self.document.revision.saturating_add(1);
        }
        Ok(local)
    }

    /// Closes the open gesture as **one step of undo** and returns everything it changed, from
    /// the state before the gesture (the tempo map compared with the one before it). A gesture
    /// that changed nothing records no step.
    ///
    /// # Errors
    /// [`CommandError::NoGesture`] if none is open; [`CommandError::Rollback`] never expected.
    pub fn end_gesture(&mut self) -> Result<ChangeSet, CommandError> {
        if !self.in_gesture() {
            return Err(CommandError::NoGesture);
        }
        self.commit()
    }

    /// Reverts the open gesture (Esc) and returns what reverting changed: the document is as
    /// before the gesture, with the tempo map from before. Nothing is recorded.
    ///
    /// # Errors
    /// [`CommandError::NoGesture`] if none is open; [`CommandError::Rollback`] never expected.
    pub fn cancel_gesture(&mut self) -> Result<ChangeSet, CommandError> {
        if !self.in_gesture() {
            return Err(CommandError::NoGesture);
        }
        let Some(open) = self.open.take() else {
            return Err(CommandError::NoGesture);
        };
        let mut changes = ChangeSet::default();
        for inverse in open.inverses.iter().rev() {
            self.document
                .apply_edit(inverse.clone(), &mut changes)
                .map_err(|rollback| CommandError::Rollback {
                    cause: DocumentError::inconsistent(),
                    rollback,
                })?;
        }
        changes.set_tempo_from(first_difference(
            self.document.tempo_map(),
            &open.tempo_before,
        ));
        self.document.tempo_map = open.tempo_before;
        changes.tempo_dirty = false;
        changes.finish();
        if !open.inverses.is_empty() {
            self.document.revision = self.document.revision.saturating_add(1);
        }
        Ok(changes)
    }

    // --------------------------------------------------------------------------------------------
    // Inside
    // --------------------------------------------------------------------------------------------

    /// Opens a transaction. O(t) to keep a copy of the tempo map (t tempo segments, hundreds).
    fn begin(&mut self) -> Result<(), CommandError> {
        self.refuse_if_open()?;
        self.open = Some(Open {
            inverses: Vec::new(),
            changes: ChangeSet::default(),
            tempo_before: self.document.tempo_map().clone(),
            gesture: None,
        });
        Ok(())
    }

    /// Refuses to start anything while a transaction or a gesture is open, with the error that
    /// names which. O(1).
    fn refuse_if_open(&self) -> Result<(), CommandError> {
        match &self.open {
            None => Ok(()),
            Some(open) if open.gesture.is_some() => Err(CommandError::GestureOpen),
            Some(_) => Err(CommandError::TransactionOpen),
        }
    }

    /// Runs one command inside the open transaction and returns what it changed, apart from the
    /// transaction's other changes. If the command or its local check fails, the edits it applied
    /// are reverted (the rest of the transaction stays) and the error is returned. O(the
    /// command's edits) + the local check.
    fn execute_open(&mut self, command: &Command) -> Result<ChangeSet, CommandError> {
        let open = self
            .open
            .as_mut()
            .ok_or(CommandError::Document(DocumentError::inconsistent()))?;
        let mark = open.inverses.len();
        // The command records its changes into a set of its own, so that the local check looks
        // only at what this command touched (and a gesture can return exactly that).
        let outer = std::mem::take(&mut open.changes);
        let mut result = command::run(&mut Transaction { editor: self }, command);
        if result.is_ok() {
            result = self.clear_pass_offsets_of_gone_notes();
        }
        if result.is_ok() {
            result = self.clear_stems_of_gone_events();
        }
        if result.is_ok() {
            if let Some(open) = self.open.as_mut() {
                open.changes.tidy_cells();
            }
            let changes = self.open.as_ref().map(|open| &open.changes);
            result = changes.map_or(Ok(()), |changes| {
                command::check(&self.document, command, changes).map_err(CommandError::Document)
            });
        }
        let open = self
            .open
            .as_mut()
            .ok_or(CommandError::Document(DocumentError::inconsistent()))?;
        let local = std::mem::replace(&mut open.changes, outer);
        match result {
            Ok(()) => Ok(local),
            Err(cause) => {
                let tail: Vec<Edit> = open.inverses.drain(mark..).collect();
                self.revert(&tail, document_cause(cause))?;
                Err(cause)
            }
        }
    }

    /// Removes the stem choices of the events that the running command took out of the document
    /// or turned into rests (ADR-0067, owner's choice N1; see `crate::stem`): for every event the
    /// command's own change set lists as removed or replaced that has a choice and is no longer a
    /// chord of the document (an event moved by a remove-and-insert is listed as removed too, but
    /// is back, and keeps its choice), one [`Edit::Remove`] of its [`ObjectRef::Stem`].
    ///
    /// # Why here
    /// As for the pass-specific offsets above: one step after every command, instead of one in
    /// each command that deletes events or makes a chord a rest, which a new command could forget.
    /// The removal is part of the command, so its undo puts the choice back with the chord.
    ///
    /// # Complexity
    /// O(1) when no chord has a choice, the common case. Otherwise O(r) for the r events removed
    /// or replaced by the command, each one hash lookup plus one lookup of the event, and the
    /// edits. Allocates only the list of events to clear, and only when a choice has to go.
    fn clear_stems_of_gone_events(&mut self) -> Result<(), CommandError> {
        if self.document.stems.is_empty() {
            return Ok(());
        }
        let Some(open) = self.open.as_ref() else {
            return Ok(());
        };
        let mut gone: Vec<EventId> = Vec::new();
        for name in open.changes.removed().iter().chain(open.changes.replaced()) {
            if let ObjectRef::Event(event) = *name
                && self.document.stems.contains_key(&event)
                && self
                    .document
                    .event(event)
                    .is_none_or(|found| found.event().chord().is_none())
            {
                gone.push(event);
            }
        }
        // An event can be listed both as removed and as replaced: remove its choice once. Sorted,
        // so the history holds the same edits on every run.
        gone.sort_unstable();
        gone.dedup();
        for event in gone {
            self.apply(Edit::Remove(ObjectRef::Stem(event)))?;
        }
        Ok(())
    }

    /// Removes the pass-specific offsets of the noteheads that the running command took out of the
    /// document (ADR-0028 T5, see the module documentation): for every notehead listed as gone in
    /// the command's own change set and really absent now (a notehead moved by a remove-and-insert
    /// is listed too, but is back), one [`Edit::SetPassOffsets`] to `NONE` per entry, in the table
    /// of whichever instrument holds it (the note is gone, so the tables are searched).
    ///
    /// # Complexity
    /// O(1) when no instrument has pass offsets, which is the common case. Otherwise O(g ×
    /// instruments × log n) for g gone noteheads, plus the edits. Allocates only the list of edits
    /// to apply, and only when there is something to clear.
    fn clear_pass_offsets_of_gone_notes(&mut self) -> Result<(), CommandError> {
        if self
            .document
            .instruments()
            .all(|i| i.pass_offsets.is_empty())
        {
            return Ok(());
        }
        let Some(open) = self.open.as_ref() else {
            return Ok(());
        };
        let mut edits = Vec::new();
        for &note in &open.changes.notes_gone {
            if self.document.notes.contains_key(&note) {
                continue;
            }
            for instrument in self.document.instruments() {
                for entry in instrument.pass_offsets.of_note(note) {
                    edits.push(Edit::SetPassOffsets {
                        instrument: instrument.id,
                        note,
                        pass: entry.pass,
                        offsets: PerformanceOffsets::NONE,
                    });
                }
            }
        }
        for edit in edits {
            self.apply(edit)?;
        }
        Ok(())
    }

    /// Applies one edit inside the open transaction. On error the document is as before this
    /// edit (each edit is all or nothing); the transaction stays open.
    fn apply(&mut self, edit: Edit) -> Result<(), CommandError> {
        let open = self.open.as_mut().ok_or(CommandError::TransactionOpen)?;
        let inverse = self.document.apply_edit(edit, &mut open.changes)?;
        open.inverses.push(inverse);
        Ok(())
    }

    /// Closes the open transaction: derives the tempo map if needed, records the step, returns
    /// the change set. If the tempo map fails, the transaction is reverted and the error returned.
    fn commit(&mut self) -> Result<ChangeSet, CommandError> {
        let Some(open) = self.open.take() else {
            return Ok(ChangeSet::default());
        };
        let Open {
            inverses,
            mut changes,
            tempo_before,
            gesture: _,
        } = open;
        if inverses.is_empty() {
            return Ok(ChangeSet::default());
        }
        // A gesture may have rebuilt the tempo map live, so the document's map is not
        // necessarily the one from before the transaction: compare with the saved one.
        if let Err(cause) = self.rederive_tempo(&mut changes, Some(&tempo_before)) {
            self.revert(&inverses, cause)?;
            // Put back the map from before the transaction (see above).
            self.document.tempo_map = tempo_before;
            return Err(CommandError::Document(cause));
        }
        changes.tempo_dirty = false;
        changes.finish();
        self.document.revision = self.document.revision.saturating_add(1);
        // A new change makes the undone steps unreachable: the history is linear.
        let dropped: usize = self
            .redo
            .drain(..)
            .map(|s| s.bytes)
            .fold(0, usize::saturating_add);
        self.bytes = self.bytes.saturating_sub(dropped);
        let mut step = Step::undoing(inverses);
        // Undoing the step comes back to the state from before it; the document takes a new one.
        step.target = self.state;
        self.last_state = self.last_state.saturating_add(1);
        self.state = self.last_state;
        self.bytes = self.bytes.saturating_add(step.bytes);
        self.undo.push_back(step);
        self.trim();
        Ok(changes)
    }

    /// Reverts and closes the open transaction after `cause` made it fail. The tempo map was not
    /// touched while the transaction was open (it is derived only at the end), so reverting the
    /// edits is enough.
    fn rollback(&mut self, cause: CommandError) -> Result<(), CommandError> {
        let Some(open) = self.open.take() else {
            return Ok(());
        };
        self.revert(&open.inverses, document_cause(cause))?;
        // A gesture may have rebuilt the tempo map live; the one from before is the right one.
        self.document.tempo_map = open.tempo_before;
        Ok(())
    }

    /// Rebuilds the tempo map from the tempo marks if the edits touched them (`tempo_dirty`), and
    /// records in `changes` from where the timing changed. `before` is the map to compare with;
    /// `None` means the one still in the document (edits never touch it, only this function
    /// replaces it). Does nothing when the tempo is clean.
    ///
    /// The one copy of a step shared by `update_gesture`, `commit` and `run`; each caller keeps
    /// its own way of undoing a failure.
    ///
    /// # Errors
    /// The tempo map's, as a [`DocumentError`]; the document's map is then left unchanged.
    ///
    /// # Complexity
    /// O(tempo marks) for the map, O(segments) for the comparison.
    fn rederive_tempo(
        &mut self,
        changes: &mut ChangeSet,
        before: Option<&TempoMap>,
    ) -> Result<(), DocumentError> {
        if !changes.tempo_dirty {
            return Ok(());
        }
        let map = self.document.derive_tempo_map()?;
        let before = before.unwrap_or(&self.document.tempo_map);
        changes.set_tempo_from(first_difference(before, &map));
        self.document.tempo_map = map;
        Ok(())
    }

    /// Applies the inverses of a failed transaction, last first, and puts the tempo map back if it
    /// had been rebuilt. O(edits).
    fn revert(&mut self, inverses: &[Edit], cause: DocumentError) -> Result<(), CommandError> {
        let mut scratch = ChangeSet::default();
        for inverse in inverses.iter().rev() {
            self.document
                .apply_edit(inverse.clone(), &mut scratch)
                .map_err(|rollback| CommandError::Rollback { cause, rollback })?;
        }
        Ok(())
    }

    /// Applies the edits of a history step in order and returns the step that reverses them, with
    /// what they changed; derives the tempo map if needed and bumps the revision. If anything
    /// fails, the edits already applied are reverted and the error returned.
    fn run(&mut self, edits: &[Edit]) -> Result<(Step, ChangeSet), CommandError> {
        let mut changes = ChangeSet::default();
        let mut inverses = Vec::with_capacity(edits.len());
        for edit in edits {
            // A clone, because `apply_edit` consumes its edit and the step must survive a failed
            // run whole: `undo` and `redo` put it back in the history. Measured on 2026-11-09
            // (second codebase review, `benches/editor.rs`): the undo of a 200-note paste costs
            // ≈ 235 000 instructions in all, well under 0.1 ms on the reference laptop, so
            // recovering the originals from the reverted inverses instead is not worth its
            // complexity on the failure path.
            match self.document.apply_edit(edit.clone(), &mut changes) {
                Ok(inverse) => inverses.push(inverse),
                Err(cause) => {
                    self.revert(&inverses, cause)?;
                    return Err(CommandError::Document(cause));
                }
            }
        }
        // No gesture is open during an undo or a redo, and edits never touch the tempo map, so
        // the document still holds the map from before the step: no copy of it is needed, which
        // spares a clone of the tempo map at every undo and redo.
        if let Err(cause) = self.rederive_tempo(&mut changes, None) {
            self.revert(&inverses, cause)?;
            return Err(CommandError::Document(cause));
        }
        changes.tempo_dirty = false;
        changes.finish();
        self.document.revision = self.document.revision.saturating_add(1);
        Ok((Step::undoing(inverses), changes))
    }

    /// Drops the oldest undo steps while the history holds more than its limit, always keeping
    /// the most recent one. O(steps dropped).
    fn trim(&mut self) {
        while self.bytes > self.limit && self.undo.len() > 1 {
            if let Some(oldest) = self.undo.pop_front() {
                self.bytes = self.bytes.saturating_sub(oldest.bytes);
            }
        }
    }
}

/// The document error behind a command error, for the `cause` of a [`CommandError::Rollback`]:
/// the editor's own errors (a transaction or a gesture open) never reach a revert, so they map to
/// [`DocumentError::Inconsistent`]. O(1).
const fn document_cause(error: CommandError) -> DocumentError {
    match error {
        CommandError::Document(e) | CommandError::Rollback { cause: e, .. } => e,
        CommandError::TransactionOpen | CommandError::GestureOpen | CommandError::NoGesture => {
            DocumentError::inconsistent()
        }
    }
}

/// The first written position where two tempo maps differ, or `None` if they are equal. O(t) for
/// t tempo changes: the two lists of changes are compared entry by entry.
fn first_difference(before: &TempoMap, after: &TempoMap) -> Option<Position> {
    let (old, new) = (before.changes(), after.changes());
    match old.iter().zip(new).position(|(was, now)| was != now) {
        // The first differing pair: the change that moved, appeared or disappeared there starts
        // at the earlier of the two positions.
        Some(at) => match (old.get(at), new.get(at)) {
            (Some(was), Some(now)) => Some(was.0.min(now.0)),
            (was, now) => was.or(now).map(|change| change.0),
        },
        // Equal over the common length: the longer list's first extra entry, if any.
        None => old
            .get(new.len())
            .or_else(|| new.get(old.len()))
            .map(|change| change.0),
    }
}

/// The open transaction, as seen by the closure of [`Editor::transact`].
#[derive(Debug)]
pub struct Transaction<'a> {
    /// The editor whose transaction this is.
    editor: &'a mut Editor,
}

impl Transaction<'_> {
    /// Applies one primitive edit. On error the document is as before this edit; returning the
    /// error from the closure reverts the whole transaction.
    ///
    /// The musical invariants are the caller's responsibility (see `crate::edit`): the commands
    /// keep them, and [`Document::validate`] checks them in the tests.
    ///
    /// # Errors
    /// [`CommandError::Document`] with the reason the edit was refused.
    pub fn apply(&mut self, edit: Edit) -> Result<(), CommandError> {
        self.editor.apply(edit)
    }

    /// Executes a command inside this transaction (see the module documentation). It is atomic:
    /// on error the edits it applied are reverted and the transaction goes on; returning the
    /// error from the closure reverts the whole transaction.
    ///
    /// # Errors
    /// The command's own typed errors, or the local check's [`DocumentError::Invalid`].
    pub fn execute(&mut self, command: &Command) -> Result<(), CommandError> {
        let local = self.editor.execute_open(command)?;
        if let Some(open) = self.editor.open.as_mut() {
            open.changes.absorb(local);
        }
        Ok(())
    }

    /// The document as the edits applied so far left it. Its tempo map is the one from before
    /// the transaction until the transaction ends (it is derived once, at the end). O(1).
    #[must_use]
    pub const fn document(&self) -> &Document {
        &self.editor.document
    }

    /// Hands out a new ID from the document's counter, for an object the transaction is about to
    /// insert. The ID is spent even if the transaction is reverted (ADR-0026 §2). O(1).
    ///
    /// # Errors
    /// [`CommandError::Document`] with [`DocumentError::IdsExhausted`] when the counter is
    /// exhausted.
    pub fn new_id(&mut self) -> Result<std::num::NonZeroU64, CommandError> {
        self.editor
            .document
            .ids
            .next()
            .ok_or(CommandError::Document(DocumentError::IdsExhausted))
    }
}
