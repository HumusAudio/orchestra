// SPDX-License-Identifier: GPL-3.0-or-later

//! Ottava lines: "8va", "8vb", "15ma"… over a passage of one staff (ADR-0024 §14, SCALETTA
//! F2.19c2a).
//!
//! # Display only: the sound never changes
//! Pitches are stored at **concert pitch, as they sound** (ADR-0004, ADR-0023). An ottava line
//! therefore says nothing about the sound: it only says that the notes under it are **written**
//! one, two or three octaves away from where they sound, to save ledger lines. A C6 under an
//! "8va" is still a C6, drawn where a C5 would be. This is why adding, moving or removing a line
//! leaves playback and the MIDI export untouched (ADR-0024 C1, confirmed by the owner for
//! F2.19c2a), and why no note stores a copy of the line it is under: engraving (F2.19c2b) asks the
//! line in force at a note's position and moves the notehead, nothing else.
//!
//! The other convention (Sibelius: the stored pitch is the written one, the line transposes the
//! sound) was rejected by ADR-0024 C1: it would make the stored pitch depend on a display choice,
//! and the DAW view, which shows the sound, would have to apply every line in reverse. A command
//! that adds a line *and* moves the notes an octave, so that they stay written where they were,
//! can come with step input (F2.22) as a composition of two existing commands.
//!
//! # Position-anchored, per staff, kept per instrument
//! A line runs from one (bar, offset) point to a later one, like a hairpin (ADR-0022 §6): its ends
//! are positions, not notes, so deleting the last note under a line does not delete the line, and
//! a line may start or end over a rest. It belongs to **one staff** and applies to every voice
//! drawn there: an "8vb" under a piano's left hand leaves the right hand alone, as in MusicXML's
//! `<octave-shift>` and in Dorico. A line for one voice only is rare enough to be left out until
//! somebody needs it (SCALETTA §1.6: no work "for later").
//!
//! The lines live in **one list per instrument**, sorted by (start point, ID), next to the
//! hairpins; the staff names the instrument, as for a bar repeat, so an [`Ottava`] does not carry
//! its instrument.
//!
//! # The rules (checked by `Document::validate`, rule 6b)
//! - the end comes strictly after the start in score order, and is **exclusive**: a line up to
//!   (bar 5, 0) stops at the barline, so two lines that touch do not overlap;
//! - two lines of **one staff** never overlap: a note cannot be written an octave up and two
//!   octaves up at once. Lines of different staves are independent.
//!
//! # The names are not translated
//! "8va", "15ma" are the signs printed in every language, like *pp*; the words of a tooltip or of
//! a palette come from the interface's catalogues, not from the model.

use crate::id::{OttavaId, StaffId};
use crate::marks::ScorePoint;

// ------------------------------------------------------------------------------------------------
// Kinds
// ------------------------------------------------------------------------------------------------

/// Which ottava line: how many octaves, and which way (ADR-0024 §14).
///
/// The variants follow SMuFL's names (`ottavaAlta`, `quindicesimaBassa`…), which are also the
/// Italian terms printed in scores. Three octaves is where published music stops (the 22ma of
/// some piano and organ writing); a fourth would leave the range of every instrument.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OttavaKind {
    /// "8va" (ottava alta): the notes sound one octave **higher** than written.
    OttavaAlta,
    /// "8vb" (ottava bassa): the notes sound one octave **lower** than written.
    OttavaBassa,
    /// "15ma" (quindicesima alta): two octaves higher.
    QuindicesimaAlta,
    /// "15mb" (quindicesima bassa): two octaves lower.
    QuindicesimaBassa,
    /// "22ma" (ventiduesima alta): three octaves higher.
    VentiduesimaAlta,
    /// "22mb" (ventiduesima bassa): three octaves lower.
    VentiduesimaBassa,
}

impl OttavaKind {
    /// Every kind, in the order of the enum: for tests and for the palette of F2B. O(1).
    pub const ALL: [Self; 6] = [
        Self::OttavaAlta,
        Self::OttavaBassa,
        Self::QuindicesimaAlta,
        Self::QuindicesimaBassa,
        Self::VentiduesimaAlta,
        Self::VentiduesimaBassa,
    ];

    /// How many octaves the notes **sound above where they are written**: +1 for "8va", −1 for
    /// "8vb", ±2 for the 15ths, ±3 for the 22nds. O(1).
    ///
    /// # How engraving uses it (F2.19c2b)
    /// The written pitch under a line is the sounding pitch (stored) **minus** this many octaves:
    /// a C6 under an "8va" (+1) is drawn as a C5. The sign is that of the sound relative to the
    /// writing because that is what the line *means* to a player ("play an octave higher").
    #[must_use]
    pub const fn octaves(self) -> i8 {
        match self {
            Self::OttavaAlta => 1,
            Self::OttavaBassa => -1,
            Self::QuindicesimaAlta => 2,
            Self::QuindicesimaBassa => -2,
            Self::VentiduesimaAlta => 3,
            Self::VentiduesimaBassa => -3,
        }
    }
}

// ------------------------------------------------------------------------------------------------
// The line
// ------------------------------------------------------------------------------------------------

/// An ottava line over a passage of one staff (ADR-0024 §14).
///
/// The end is **exclusive**, as for hairpins: a note is under the line when its start is at or
/// after the line's start and strictly before its end. See the module documentation for the rules
/// `validate` checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Ottava {
    /// The line's identity.
    id: OttavaId,
    /// Where it starts (included).
    start: ScorePoint,
    /// Where it ends (excluded).
    end: ScorePoint,
    /// The staff it belongs to; it also names the instrument whose list holds the line.
    staff: StaffId,
    /// How many octaves, and which way.
    kind: OttavaKind,
}

impl Ottava {
    /// A line with its ID. O(1).
    ///
    /// Public so that a saved document can be described for loading (ADR-0029 S4, owner's choice
    /// ADR-0029 L1 of 2026-11-06): the value only *describes* an object. It enters a document only
    /// through [`Document::from_parts`](crate::Document::from_parts), which checks it exactly as
    /// the builder checks what it creates, so no invalid document can come from it.
    #[must_use]
    pub const fn new(
        id: OttavaId,
        start: ScorePoint,
        end: ScorePoint,
        staff: StaffId,
        kind: OttavaKind,
    ) -> Self {
        Self {
            id,
            start,
            end,
            staff,
            kind,
        }
    }

    /// This line with other start and end points, the rest unchanged. O(1).
    ///
    /// For the commands that move or clip the object while keeping everything else (inserting,
    /// deleting and rewriting bars): one method instead of calling `new` with every other field
    /// copied by hand, so a field added later cannot be forgotten by one of them.
    #[must_use]
    pub(crate) const fn with_points(&self, start: ScorePoint, end: ScorePoint) -> Self {
        Self {
            start,
            end,
            ..*self
        }
    }

    /// The line's identity. O(1).
    #[must_use]
    pub const fn id(&self) -> OttavaId {
        self.id
    }

    /// Where it starts (included). O(1).
    #[must_use]
    pub const fn start(&self) -> ScorePoint {
        self.start
    }

    /// Where it ends (excluded). O(1).
    #[must_use]
    pub const fn end(&self) -> ScorePoint {
        self.end
    }

    /// The staff it belongs to. O(1).
    #[must_use]
    pub const fn staff(&self) -> StaffId {
        self.staff
    }

    /// How many octaves, and which way. O(1).
    #[must_use]
    pub const fn kind(&self) -> OttavaKind {
        self.kind
    }
}

#[cfg(test)]
mod tests {
    //! The kinds' octaves: the one number engraving reads.
    use super::*;

    /// Each kind moves by its number of octaves, upwards for "alta", downwards for "bassa", and
    /// the six kinds are six different values.
    #[test]
    fn octaves_follow_the_names() {
        let octaves: Vec<i8> = OttavaKind::ALL.iter().map(|k| k.octaves()).collect();
        assert_eq!(octaves, [1, -1, 2, -2, 3, -3]);
    }
}
