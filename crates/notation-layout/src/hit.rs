// SPDX-License-Identifier: GPL-3.0-or-later

//! # What a point of a placed system touches (step F2.21c2a, ADR-0063 SL1)
//!
//! The notation view turns a click into a point of a placed row (staff spaces, from the row's
//! start and its first staff's top line) and asks [`hit`] what is there: which **bar** of the row,
//! which **staff**, and which **object**, if the point falls on the ink of an item that carries a
//! model ID (ADR-0056 EG7: every item names the object it stands for).
//!
//! ## The rules
//! - **The bar** is the one whose horizontal span holds the point; left of the first bar (a brace,
//!   a group's bracket) the first, right of the last the last. Bars are sorted by x, so it is a
//!   binary search.
//! - **The staff** is the nearest: the boundary between two staves is half way between the bottom
//!   line of the upper one and the top line of the lower one, so every point of the system belongs
//!   to exactly one staff, above the first or below the last included. Another binary search.
//! - **The object** is the item whose ink box ([`Item::bounds`]) is nearest to the point, within
//!   `tolerance` staff spaces (the view passes a few pixels, so a thin stem or a staccato dot can
//!   be hit without a pixel-perfect aim). Among items at the same distance (typically several
//!   boxes containing the point: a notehead inside a slur's box, a dynamic inside a hairpin's):
//!   1. a **symbol** (a glyph: notehead, rest, accidental, dynamic, clef; or a glyph of the
//!      score's words) wins over a **line or curve** (stem, ledger line, beam, barline, slur, tie,
//!      hairpin): the symbol is what the user aims at, while lines run through and around symbols.
//!      Without this rule a ledger line, thinner and so smaller than its notehead, would win at the
//!      notehead's centre (found by the test `every_notehead_is_found_at_its_centre`);
//!   2. then the **smallest** box, so the most specific object is picked;
//!   3. then the item drawn last (on top).
//!
//!   Items without an ID (staff lines, the clef at a system's start, a brace, an instrument's name)
//!   are never picked: a click there selects the bar.
//! - A **slur** is two items, its ends and then its peak (ADR-0056 R23): its box is the ends' box
//!   stretched to the peak's height, so the whole arc can be clicked.
//!
//! - An **instrument's name** left of the system (F2.22e3b, ADR-0068 AC8) has a question of its own,
//!   [`name_at`], which the view asks only for a double click.
//!
//! The box is a rectangle around the ink, not the ink itself: a click in the empty part of a slur's
//! box selects the slur when nothing smaller is there. This is the usual compromise of notation
//! programs; an exact test against the curves can come later if it proves annoying.
//!
//! ## Cost
//! O(log bars + log staves) for the bar and the staff; O(items of the row) for the object, one
//! box each. Clicking is not a hot path (one call per click, a few hundred to a few thousand items
//! per system), and scanning the whole row is what makes a slur or a hairpin drawn in an earlier
//! bar's list findable where it actually lies.

use std::num::NonZeroU64;

use crate::item::{Item, ItemKind, Shape};
use crate::line::PlacedRow;

/// The height of a staff, staff spaces: four spaces between its five lines.
const STAFF_HEIGHT: f32 = 4.0;

/// What a point of a placed row touches (see the module documentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowHit {
    /// The bar, an index into the row's bars.
    pub bar: usize,
    /// The staff, an index into the row's staves (the order of [`PlacedRow::staff_tops`]).
    pub staff: usize,
    /// The model ID of the object hit, if the point is on (or within the tolerance of) the ink of
    /// an item that carries one.
    pub target: Option<NonZeroU64>,
}

/// What the point (`x`, `y`) touches in `row`: x in staff spaces from the row's start, y in staff
/// spaces down from its first staff's top line, `tolerance` the distance in staff spaces within
/// which an item still counts as hit. `None` for a row with no bars or no staves. See the module
/// documentation for the rules and the cost.
#[must_use]
pub fn hit(row: &PlacedRow, x: f32, y: f32, tolerance: f32) -> Option<RowHit> {
    let last_bar = row.bars.len().checked_sub(1)?;
    let last_staff = row.staff_tops.len().checked_sub(1)?;
    // The first bar whose right edge is right of x; past the last, the last.
    let bar = row
        .bars
        .partition_point(|b| b.x + b.width <= x)
        .min(last_bar);
    // The staves above the point: every staff whose boundary with the next is above it. The
    // boundary after staff s is half way between its bottom line and the next staff's top line;
    // `windows(2)` gives each consecutive pair, and the count of boundaries above the point is the
    // point's staff (the last staff has no boundary below it).
    let staff = row
        .staff_tops
        .windows(2)
        .take_while(|pair| match pair {
            [upper, lower] => f32::midpoint(upper + STAFF_HEIGHT, *lower) <= y,
            _ => false,
        })
        .count()
        .min(last_staff);
    let target = nearest(row, x, y, tolerance.max(0.0));
    Some(RowHit { bar, staff, target })
}

/// The instrument's name under the point (`x`, `y`) of `row`, in the coordinates of [`hit`]: the
/// index among the row's staves of the **first staff** of the instrument it names, or `None` away
/// from every name. A name is hit anywhere in the box around all its lines, grown by `tolerance`:
/// the gaps between letters and lines belong to it. An accidental at the very end of a name ("B♭")
/// is a glyph of the music font, outside the box: the letters before it are enough to aim at.
///
/// Names are items of the row's first bar, in the list of their instrument's first staff
/// ([`crate::names::RowNames::draw`]). O(items of the first bar).
#[must_use]
pub fn name_at(row: &PlacedRow, x: f32, y: f32, tolerance: f32) -> Option<usize> {
    let bar = row.bars.first()?;
    let mut staves = bar.staves.iter().zip(&row.staff_tops);
    staves.position(|(items, top)| {
        let (x, y) = (x - bar.x, y - top);
        items
            .iter()
            .filter(|item| matches!(item.kind(), ItemKind::NameGlyph))
            .map(Item::bounds)
            .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
            .is_some_and(|(left, top, right, bottom)| {
                x >= left - tolerance
                    && x <= right + tolerance
                    && y >= top - tolerance
                    && y <= bottom + tolerance
            })
    })
}

/// The ID of the item nearest to (`x`, `y`) within `tolerance`, by the rules of the module
/// documentation. O(items of the row).
fn nearest(row: &PlacedRow, x: f32, y: f32, tolerance: f32) -> Option<NonZeroU64> {
    // The best so far: (distance, rank, area, target), rank 0 for a symbol and 1 for a line or a
    // curve (module documentation). Compared with `<=` on (distance, rank, area), so a later item
    // wins a tie: it is drawn on top.
    let mut best: Option<(f32, u8, f32, NonZeroU64)> = None;
    for bar in &row.bars {
        for (items, top) in bar.staves.iter().zip(&row.staff_tops) {
            let mut list = items.iter().peekable();
            while let Some(item) = list.next() {
                let Some(target) = item.target() else {
                    continue;
                };
                // A slur's box reaches its peak, the item after it (module documentation).
                let peak = match (item.shape(), list.peek()) {
                    (Shape::Slur { .. }, Some(next)) if matches!(next.shape(), Shape::SlurPeak) => {
                        Some(next.y())
                    }
                    _ => None,
                };
                let (left, top_edge, right, bottom) = boxed(item, peak);
                // Into the row's coordinates: the bar's x, the staff's top line.
                let (left, right) = (bar.x + left, bar.x + right);
                let (top_edge, bottom) = (top + top_edge, top + bottom);
                // Chebyshev distance from the point to the box (0 inside): the box grown by the
                // tolerance in every direction is exactly what counts as hit.
                let dx = (left - x).max(x - right).max(0.0);
                let dy = (top_edge - y).max(y - bottom).max(0.0);
                let distance = dx.max(dy);
                if distance > tolerance {
                    continue;
                }
                let area = (right - left).max(0.0) * (bottom - top_edge).max(0.0);
                let rank = rank(item);
                let better = best.is_none_or(|(d, k, a, _)| (distance, rank, area) <= (d, k, a));
                if better {
                    best = Some((distance, rank, area, target));
                }
            }
        }
    }
    best.map(|(_, _, _, target)| target)
}

/// The rank of `item` among items at the same distance: 0 for a symbol (a glyph, upright or
/// turned, or a glyph of the score's words), 1 for a line or a curve (module documentation). O(1).
fn rank(item: &Item) -> u8 {
    match item.shape() {
        Shape::Glyph(_) | Shape::GlyphUpwards(_) | Shape::TextGlyph { .. } => 0,
        _ => 1,
    }
}

/// The ink box of `item`, (left, top, right, bottom) in its staff's coordinates; a slur's stretched
/// to `peak`, its peak item's y. O(1).
fn boxed(item: &Item, peak: Option<f32>) -> (f32, f32, f32, f32) {
    let (left, top, right, bottom) = item.bounds();
    match peak {
        Some(peak) => (left, top.min(peak), right, bottom.max(peak)),
        None => (left, top, right, bottom),
    }
}
