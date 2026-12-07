// SPDX-License-Identifier: GPL-3.0-or-later

//! # Ties, drawn in the row once every bar is placed (step F2.19b1)
//!
//! A tie joins two noteheads, often across a barline, so it is drawn by the row (S4) once all its
//! bars are placed: the cell (S1) records where each tie starts ([`TieStart`]: the notehead, the
//! target note's ID, the side), and here the target notehead is found among the placed items of
//! the same staff by that ID (every notehead item's target is its note). Everything is in the
//! staff's own coordinates (y from its top line, F2.20a2a1): a tie never needs the staff's height
//! in the system.
//!
//! ## The rules (owner's choices, ADR-0056 precision "Ties")
//! - **Shape.** A curve from just right of the first notehead to just left of the second, at
//!   [`TIE_LIFT`] above (or below) their centres, bulging by `item::tie_height` of its length
//!   (LilyPond's rule; the height is not stored).
//! - **Side.** Decided by the cell (opposite the stem; split above and below in a chord).
//! - **Laissez vibrer.** A tie of [`LET_RING`] staff spaces to the right, tied to nothing.
//! - **At the end of a row** (Gould): a tie whose target is in a later row runs to the row's end
//!   (half a tie); the row that holds the target starts with a half tie coming in from the left,
//!   [`HALF_TIE`] long. Rows are the continuous view's strips today, systems in F2.20.
//!
//! The distances are provisional, tuned by eye on the continuous view.
//!
//! ## Cost
//! O(t × i) for t ties and the i items of the staff in the bar holding each target (a linear search
//! by ID): a few dozen per tie. Nothing is done for a row without ties, except the half ties coming
//! in: one look at the notes of the bar before the row.

use std::num::NonZeroU64;

use orchestra_core_model::{Document, Tie};
use orchestra_core_time::BarIndex;

use crate::cell::TieStart;
use crate::item::{Item, Shape};
use crate::line::PlacedBar;

/// The horizontal gap between a tie's end and its notehead, staff spaces. Provisional.
pub const TIE_GAP: f32 = 0.15;

/// How far a tie's ends stand above (or below) their noteheads' centres, staff spaces: just off
/// the notehead's middle, so the curve clears it. Provisional.
pub const TIE_LIFT: f32 = 0.3;

/// The length of a laissez-vibrer tie, staff spaces. Provisional.
pub const LET_RING: f32 = 2.0;

/// The length of a half tie entering a row, staff spaces. Provisional.
pub const HALF_TIE: f32 = 2.0;

/// A tie start already placed in the row: the bar it belongs to (index into the row's bars), its
/// staff (index into the row's staves), its notehead moved into that bar's and staff's coordinates,
/// and the cell's record.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Placed {
    /// Index of its bar in the row.
    pub bar: usize,
    /// Index of its staff in the row: the target is looked for on the same staff (a tie joins two
    /// notes of one voice, and a voice's notes stand on its staff: cross-staff notes do not exist
    /// yet).
    pub staff: usize,
    /// The start notehead, in the bar's and staff's coordinates.
    pub head: Item,
    /// The cell's record (target and side).
    pub start: TieStart,
}

/// The notehead item standing for `note` in a bar's items, if any.
fn notehead_of(items: &[Item], note: NonZeroU64) -> Option<Item> {
    items
        .iter()
        .find(|i| i.target() == Some(note) && matches!(i.shape(), Shape::Glyph(_)))
        .copied()
}

/// Draws every tie of the row into its staff's items: from each placed start to its target in the
/// row, or to the row's end; then the half ties coming into the row's first bar from notes before
/// it (`doc` finds them: the ties of the bar before the row that reach into it, on the row's
/// staves, whose instruments `staves` names).
pub(crate) fn draw_row(
    doc: &Document,
    staves: &[orchestra_core_model::StaffId],
    starts: &[Placed],
    row: &mut [PlacedBar],
) {
    let row_end = row.last().map_or(0.0, |b| b.x + b.width);
    for placed in starts {
        let Some(bar_x) = row.get(placed.bar).map(|b| b.x) else {
            continue;
        };
        let (_, _, right, _) = placed.head.bounds();
        let lift = if placed.start.above {
            -TIE_LIFT
        } else {
            TIE_LIFT
        };
        let x0 = right + TIE_GAP;
        let y0 = placed.head.y() + lift;
        // The other end, in the start bar's coordinates.
        let end = match placed.start.target {
            None => Some((x0 + LET_RING, y0)),
            Some(note) => row
                .iter()
                .skip(placed.bar)
                .find_map(|b| notehead_of(b.staff(placed.staff), note).map(|h| (h, b.x - bar_x)))
                .map(|(h, dx)| {
                    let (left, _, _, _) = h.bounds();
                    (left + dx - TIE_GAP, h.y() + lift)
                }),
        };
        // Not in this row: half a tie, to the row's end.
        let (x1, y1) = end.unwrap_or((row_end - bar_x - TIE_GAP, y0));
        if x1 <= x0 {
            continue;
        }
        let tie = Item::tie(
            placed.start.above,
            x0,
            y0,
            x1 - x0,
            y1 - y0,
            placed.head.target(),
        );
        if let Some(items) = row
            .get_mut(placed.bar)
            .and_then(|bar| bar.staff_mut(placed.staff))
        {
            items.push(tie);
        }
    }
    draw_incoming(doc, staves, row);
}

/// Draws the half ties entering the row's first bar: every note of the bar before it, on the
/// row's staves, tied to a notehead of the first bar. The side follows the target notehead (above
/// when it stands on or above its staff's middle line, where a single note's stem points down),
/// a simplification for chords recorded in the documentation. The target is looked for on every
/// staff of the bar in turn, and the half tie goes to the staff where it is found, in that staff's
/// coordinates (its middle line at y = 2).
///
/// O(targets × items of the first bar).
fn draw_incoming(doc: &Document, staves: &[orchestra_core_model::StaffId], row: &mut [PlacedBar]) {
    let Some(first) = row.first_mut() else {
        return;
    };
    let Some(index) = doc.bars().index_of(first.bar) else {
        return;
    };
    let Some(before) = index.get().checked_sub(1).map(BarIndex::new) else {
        return;
    };
    let mut targets: Vec<NonZeroU64> = Vec::new();
    for staff in staves {
        let Some((instrument, _)) = doc.staff(*staff) else {
            continue;
        };
        for voice in instrument.voices() {
            for placed in voice.events_at(before) {
                let Some(chord) = placed.event().chord() else {
                    continue;
                };
                for note in chord.notes() {
                    if let Tie::To(to) = note.tie()
                        && let Some(id) = NonZeroU64::new(to.get())
                        && !targets.contains(&id)
                    {
                        targets.push(id);
                    }
                }
            }
        }
    }
    let prefix_end = first.prefix_end;
    for id in targets {
        // The staff holding the target notehead, and the notehead.
        let Some((staff, head)) =
            (0..first.staves.len()).find_map(|s| notehead_of(first.staff(s), id).map(|h| (s, h)))
        else {
            continue;
        };
        let (left, _, _, _) = head.bounds();
        // The staff's middle line is 2 staff spaces below its top line, in its own coordinates.
        let above = head.y() <= 2.0;
        let lift = if above { -TIE_LIFT } else { TIE_LIFT };
        let x1 = left - TIE_GAP;
        // At most `HALF_TIE` long, and clear of the bar's prefix (Gould: just after the clef and
        // key signature).
        let x0 = (x1 - HALF_TIE).max(prefix_end + TIE_GAP);
        if x1 <= x0 {
            continue;
        }
        let y = head.y() + lift;
        if let Some(items) = first.staff_mut(staff) {
            items.push(Item::tie(above, x0, y, x1 - x0, 0.0, Some(id)));
        }
    }
}
