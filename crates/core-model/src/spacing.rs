// SPDX-License-Identifier: GPL-3.0-or-later

//! The horizontal spacing of the score as an **engraving choice** (ADR-0060, SCALETTA F2.20b1;
//! owner's choices S1–S9 and option 1 of 2026-12-10; ADR-0056 EG11).
//!
//! # What the user can change
//! The engraver gives each note an ideal space that grows with its duration (ADR-0056 R1, Gourlay):
//! `space(d) = s₀ · (1 + a · log₂(d / d₀))`, and keeps a minimum gap between the ink of
//! neighbouring notes. The values tuned by eye in F2.18c1 are only the defaults: the user can make
//! the music tighter or looser.
//! - **globally**, with a [`Spacing`]: the **density** (a factor on every ideal space, which is the
//!   same as changing s₀; 100 keeps s₀ = 2.0 staff spaces), the **contrast** (`a`, how much more
//!   room a long note takes than a short one; 70 is a = 0.7) and the **padding** (the minimum gap
//!   between the ink of two neighbouring columns; 45 is 0.45 staff spaces);
//! - **per bar**, with a [`SpacingFactor`] kept for that bar: its ideal spaces are multiplied by
//!   it, on top of the global density. A **passage** is a run of bars given the same factor by one
//!   command ([`Command::SetBarSpacing`](crate::Command::SetBarSpacing)), undone in one step.
//!
//! A factor changes the ideal spaces only, never the minimum gaps: a bar made tighter still never
//! lets two notes collide, and the line breaking still justifies every system (ADR-0056 R58), so
//! a tighter bar stays tighter than its neighbours inside a justified system, and a looser score
//! puts fewer bars on each line.
//!
//! # Why whole numbers, in hundredths (S1)
//! Every value is kept as a whole number of hundredths (`u16`): 100 is a factor of 1.00, 45 a
//! padding of 0.45 staff spaces. Two documents with the same choices are then **exactly** equal
//! (the undo history and the file's canonical check compare documents), the file never holds a
//! decimal whose last digit depends on the platform, and a hundredth is far finer than any
//! difference the eye can see on paper. The engraver turns them into `f32` once, when it reads
//! them.
//!
//! # The ranges (S1)
//! | Value | Default | Range |
//! |---|---|---|
//! | density | 100 | 50–200 |
//! | contrast | 70 | 30–100 |
//! | padding | 45 | 20–100 |
//! | a bar's factor | — | 50–200 |
//!
//! A value outside its range cannot be built ([`Spacing::new`], [`SpacingFactor::new`] refuse it),
//! so no command and no file can bring one into a document.
//!
//! # A bar's factor is a property of the bar (option 1 of 2026-12-10)
//! Unlike a forced break (a handful per score, each an object with its ID, ADR-0059), the factors
//! can be hundreds: one passage of 300 bars sets 300 of them. They are kept in a hash map from the
//! bar's [`BarId`] to its factor, with no ID of their own:
//! - at most one factor per bar, by construction;
//! - the engraver finds a bar's factor in O(1);
//! - no ID of the document's single counter is spent on them;
//! - removing a passage costs O(bars of the passage).
//!
//! The change set and the undo history name a bar's factor by its bar,
//! [`ObjectRef::BarSpacing`], like a staff's first clef ([`ObjectRef::InitialClef`]); the global
//! spacing is [`ObjectRef::Spacing`], set like the other values the document has once
//! ([`Initial::Spacing`]).
//!
//! # Bars inserted and deleted (S5, S6)
//! Bars inserted **inside** a passage (the bar before them and the bar after them have the same
//! factor) get that factor too, so the passage stays one passage; bars inserted at its end, or
//! between two different factors, get none, so adding bars after a passage does not make it grow.
//! Deleting bars deletes their factors with them, like the forced breaks (ADR-0059 BR5); the bars
//! a meter rewrite no longer needs take theirs with them too.

use crate::DocumentError;
use crate::document::Document;
use crate::edit::{Edit, Initial, Object, ObjectRef};
use crate::editor::{CommandError, Transaction};
use crate::id::BarId;
use crate::validate::Violation;

/// The smallest factor, of the density or of a bar: half the default spacing.
pub const MIN_FACTOR: u16 = 50;

/// The largest factor, of the density or of a bar: twice the default spacing.
pub const MAX_FACTOR: u16 = 200;

/// The smallest contrast (a = 0.30): a whole note still gets clearly more room than a quarter.
pub const MIN_CONTRAST: u16 = 30;

/// The largest contrast (a = 1.00): each doubling of a duration adds a whole s₀.
pub const MAX_CONTRAST: u16 = 100;

/// The smallest padding, hundredths of a staff space: noteheads nearly touching.
pub const MIN_PADDING: u16 = 20;

/// The largest padding, hundredths of a staff space: a whole staff space between neighbours.
pub const MAX_PADDING: u16 = 100;

/// A factor on the ideal spaces, in hundredths (100 = unchanged), between [`MIN_FACTOR`] and
/// [`MAX_FACTOR`]: the global density, or the factor of one bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SpacingFactor(u16);

impl SpacingFactor {
    /// The factor that changes nothing (1.00).
    pub const NEUTRAL: Self = Self(100);

    /// A factor of `hundredths` (100 = 1.00). O(1).
    ///
    /// # Errors
    /// [`DocumentError::Invalid`] with [`Violation::SpacingOutOfRange`] outside
    /// [`MIN_FACTOR`]..=[`MAX_FACTOR`].
    pub const fn new(hundredths: u16) -> Result<Self, DocumentError> {
        if hundredths < MIN_FACTOR || hundredths > MAX_FACTOR {
            return Err(DocumentError::Invalid(Violation::SpacingOutOfRange));
        }
        Ok(Self(hundredths))
    }

    /// The factor in hundredths. O(1).
    #[must_use]
    pub const fn hundredths(self) -> u16 {
        self.0
    }
}

/// The global spacing of the score (see the module documentation). [`Spacing::DEFAULT`] is the
/// spacing tuned in F2.18c1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Spacing {
    /// The factor on every ideal space (the same as changing s₀).
    density: SpacingFactor,
    /// Gourlay's `a`, in hundredths.
    contrast: u16,
    /// The minimum gap between the ink of neighbouring columns, hundredths of a staff space.
    padding: u16,
}

impl Spacing {
    /// The spacing tuned by eye in F2.18c1 (ADR-0056 R1): density 1.00 (s₀ = 2.0), a = 0.7,
    /// padding 0.45.
    pub const DEFAULT: Self = Self {
        density: SpacingFactor::NEUTRAL,
        contrast: 70,
        padding: 45,
    };

    /// A spacing of these values, each in hundredths. O(1).
    ///
    /// # Errors
    /// [`DocumentError::Invalid`] with [`Violation::SpacingOutOfRange`] for a value outside its
    /// range (module documentation).
    pub const fn new(density: u16, contrast: u16, padding: u16) -> Result<Self, DocumentError> {
        let density = match SpacingFactor::new(density) {
            Ok(d) => d,
            Err(e) => return Err(e),
        };
        if contrast < MIN_CONTRAST
            || contrast > MAX_CONTRAST
            || padding < MIN_PADDING
            || padding > MAX_PADDING
        {
            return Err(DocumentError::Invalid(Violation::SpacingOutOfRange));
        }
        Ok(Self {
            density,
            contrast,
            padding,
        })
    }

    /// The factor on every ideal space. O(1).
    #[must_use]
    pub const fn density(&self) -> SpacingFactor {
        self.density
    }

    /// Gourlay's `a`, in hundredths. O(1).
    #[must_use]
    pub const fn contrast(&self) -> u16 {
        self.contrast
    }

    /// The minimum gap between the ink of neighbouring columns, hundredths of a staff space. O(1).
    #[must_use]
    pub const fn padding(&self) -> u16 {
        self.padding
    }
}

impl Default for Spacing {
    /// [`Spacing::DEFAULT`].
    fn default() -> Self {
        Self::DEFAULT
    }
}

// ------------------------------------------------------------------------------------------------
// The commands
// ------------------------------------------------------------------------------------------------

/// Executes [`Command::SetSpacing`](crate::Command::SetSpacing): one [`Edit::SetInitial`] with the
/// new global spacing, or nothing when it is already the document's (an empty transaction, kept
/// out of the history). O(1).
///
/// # Errors
/// The edit's (none expected).
pub(crate) fn set_spacing(tx: &mut Transaction<'_>, spacing: Spacing) -> Result<(), CommandError> {
    if tx.document().spacing() == spacing {
        return Ok(());
    }
    tx.apply(Edit::SetInitial(Initial::Spacing(spacing)))
}

/// Executes [`Command::SetBarSpacing`](crate::Command::SetBarSpacing): gives every bar of `bars`
/// the factor `factor`, or takes its factor away (`None`). Per bar, one edit at most: an
/// [`Edit::Insert`] for a bar without a factor, an [`Edit::Replace`] for a bar with another one,
/// an [`Edit::Remove`]; a bar that already has what is asked gets no edit. A bar named twice is
/// treated once. All the edits form one transaction: a passage is undone in one step (S4).
///
/// # Complexity
/// O(n) hash lookups for the n bars named (each bar's index and its factor), plus the edits, each
/// O(1) on average.
///
/// # Errors
/// [`DocumentError::UnknownBar`] for a bar the document does not have, checked for every bar before
/// any edit, so a refused command changes nothing even before the editor reverts it.
pub(crate) fn set_bar_spacing(
    tx: &mut Transaction<'_>,
    bars: &[BarId],
    factor: Option<SpacingFactor>,
) -> Result<(), CommandError> {
    let doc = tx.document();
    for bar in bars {
        doc.bar_index(*bar)?;
    }
    // The edits first, then their application: the document cannot be borrowed while it changes.
    // A bar named twice would get a second, identical edit that fails as a duplicate: skip it.
    let mut seen = crate::id::IdSet::<BarId>::default();
    let mut edits = Vec::new();
    for &bar in bars {
        if !seen.insert(bar) {
            continue;
        }
        match (doc.bar_spacing(bar), factor) {
            (None, None) => {}
            (Some(old), Some(new)) if old == new => {}
            (None, Some(new)) => edits.push(Edit::Insert(Object::BarSpacing { bar, factor: new })),
            (Some(_), Some(new)) => {
                edits.push(Edit::Replace(Object::BarSpacing { bar, factor: new }));
            }
            (Some(_), None) => edits.push(Edit::Remove(ObjectRef::BarSpacing(bar))),
        }
    }
    for edit in edits {
        tx.apply(edit)?;
    }
    Ok(())
}

/// Removes the factors of the bars for which `on` is true: the step of the commands that take bars
/// away (deleting bars, ADR-0026 §6; the bars a meter rewrite no longer needs), before the bars go.
/// Undo puts them back with the bars.
///
/// # Complexity
/// O(k) calls of `on` for the k bars with a factor, plus one O(1) removal for each factor gone.
/// The callers make `on` cheap (a hash-set lookup, a scan of the few bars a rewrite drops).
///
/// # Errors
/// The edits' (none expected: every factor named exists).
pub(crate) fn remove_bar_spacings_on(
    tx: &mut Transaction<'_>,
    on: impl Fn(BarId) -> bool,
) -> Result<(), CommandError> {
    let mut gone: Vec<BarId> = tx
        .document()
        .bar_spacing
        .keys()
        .copied()
        .filter(|bar| on(*bar))
        .collect();
    // The map's order depends on the hasher: sort, so the history holds the same edits on every
    // run and platform.
    gone.sort_unstable();
    for bar in gone {
        tx.apply(Edit::Remove(ObjectRef::BarSpacing(bar)))?;
    }
    Ok(())
}

/// Gives the bars `new`, just inserted between `before` and `after`, the factor of the passage they
/// were inserted into: when `before` and `after` both have a factor and it is the same (S5). Bars
/// inserted at the start or the end of the score, at the end of a passage or between two different
/// factors get none.
///
/// # Complexity
/// Two O(1) lookups, then one O(1) insertion per new bar.
///
/// # Errors
/// The edits' (none expected: the new bars exist and have no factor).
pub(crate) fn extend_passage(
    tx: &mut Transaction<'_>,
    before: Option<BarId>,
    after: Option<BarId>,
    new: &[BarId],
) -> Result<(), CommandError> {
    let doc = tx.document();
    let (Some(before), Some(after)) = (before, after) else {
        return Ok(());
    };
    let (Some(a), Some(b)) = (doc.bar_spacing(before), doc.bar_spacing(after)) else {
        return Ok(());
    };
    if a != b {
        return Ok(());
    }
    for &bar in new {
        tx.apply(Edit::Insert(Object::BarSpacing { bar, factor: a }))?;
    }
    Ok(())
}

impl Document {
    /// Checks rule 16 (ADR-0060): every bar with a factor is a bar of the document. The factors
    /// are within their range by construction ([`SpacingFactor::new`]).
    ///
    /// # Complexity
    /// O(k) hash lookups for the k bars with a factor; nothing for a document without factors.
    ///
    /// # Errors
    /// [`DocumentError::UnknownBar`] for a factor on a bar the document does not have.
    pub(crate) fn check_bar_spacing(&self) -> Result<(), DocumentError> {
        for bar in self.bar_spacing.keys() {
            self.bar_index(*bar)?;
        }
        Ok(())
    }
}
