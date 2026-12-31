// SPDX-License-Identifier: GPL-3.0-or-later

//! # The two- and four-bar repeat signs, drawn on their middle barline (step F2.22g)
//!
//! The one-bar sign (%) stands inside its bar, so its cell (S1) draws it. A two- or four-bar sign
//! belongs to a **group** of bars and stands on the barline in the middle of the group, between two
//! cells: a cell only records which bar of which group it is ([`RepeatPart`]), and the row (S4),
//! which knows where the barlines are, draws the sign here (ADR-0066 precision AG6).
//!
//! ## The rules
//! - **Where.** Centred on the group's middle barline, on the staff's middle line (SMuFL puts the
//!   origin of `repeat2Bars` and `repeat4Bars` there). The barline runs through it, as printed
//!   scores have it.
//! - **A change at that barline** (a clef, a key or a meter at the start of the next bar) needs the
//!   room right of the barline: the sign then ends [`SIGN_PADDING`] before the barline.
//! - **The number** of bars, in the digits of the time signature, centred over the sign,
//!   [`NUMBER_GAP`] above the staff. The one-bar sign has none (ADR-0066 R10).
//! - **A group on two systems.** The line breaking keeps a group together (`breaking`, AG7) and the
//!   window refuses a forced break inside one (AG8), but a file may hold such a break and a very
//!   narrow page may leave no other way. The sign is then drawn whole on the system where its
//!   group starts: on the middle barline if that is inside the system, otherwise before the
//!   system's last barline.
//!
//! The sign and its number carry **no target**: like the one-bar sign, they are selected as their
//! bars on their staff (R9, AG9).
//!
//! ## Cost
//! O(bars × staves) checks of a cell's field per row, and O(1) per sign.

use orchestra_core_model::BarRepeatSpan;

use crate::dynamics::Spot;
use crate::item::Item;
use crate::line::PlacedBar;
use crate::smufl::Glyph;

/// The gap between the sign and the barline it stands before when something changes there, staff
/// spaces. Provisional, as the other distances tuned by eye.
pub const SIGN_PADDING: f32 = 0.4;

/// The gap between the staff's top line and the number above the sign, staff spaces. Provisional.
pub const NUMBER_GAP: f32 = 0.5;

/// The staff's middle line, staff spaces from its top line.
const MIDDLE_LINE: f32 = 2.0;

/// Which bar of which kind of group a cell is, when a two- or four-bar repeat sign covers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RepeatPart {
    /// The sign: two or four bars (never one: that sign is an item of its cell).
    pub span: BarRepeatSpan,
    /// The bar's place in its group, from 0.
    pub part: u8,
}

/// The glyph of a group's sign and of its number; `None` for the one-bar sign.
const fn glyphs(span: BarRepeatSpan) -> Option<(Glyph, Glyph)> {
    match span {
        BarRepeatSpan::One => None,
        BarRepeatSpan::Two => Some((Glyph::Repeat2Bars, Glyph::TimeSig2)),
        BarRepeatSpan::Four => Some((Glyph::Repeat4Bars, Glyph::TimeSig4)),
    }
}

/// The room each bar of a group asks right of its column, staff spaces: half of the sign, so that a
/// group of otherwise empty bars leaves the sign its place on both sides of the barline. 0 for the
/// one-bar sign, which has an ink of its own.
pub(crate) fn half_width(span: BarRepeatSpan) -> f32 {
    glyphs(span).map_or(0.0, |(sign, _)| sign.metrics().bbox.ne.x / 2.0)
}

/// Draws the signs of the groups that start in the row (`spots` tells each bar's cells and where
/// its spacing starts, `force` the row's force; `row` is the same bars, placed). See the module
/// documentation for the rules and the cost.
pub(crate) fn draw_row(spots: &[Spot<'_>], force: f32, row: &mut [PlacedBar]) {
    let part_at = |bar: usize, staff: usize| {
        spots
            .get(bar)
            .and_then(|spot| spot.input.cells.get(staff))
            .and_then(|cell| cell.repeat)
    };
    let staves = spots.first().map_or(0, |spot| spot.input.cells.len());
    for staff in 0..staves {
        for start in 0..spots.len() {
            let Some(RepeatPart { span, part: 0 }) = part_at(start, staff) else {
                continue;
            };
            let Some((sign, number)) = glyphs(span) else {
                continue;
            };
            // The bar before the middle barline, or the row's last bar when the group is cut
            // before it (the row holds the group's start, so `start` itself always exists).
            let before = usize::try_from(span.bars() / 2).unwrap_or(1);
            let wanted = start + before - 1;
            let at = wanted.min(spots.len() - 1);
            let (Some(spot), Some(bar)) = (spots.get(at), row.get(at)) else {
                continue;
            };
            // The barline's left edge (where the bar's spacing ends) and right edge.
            let left = spot.start + spot.input.columns.width(force);
            let right = bar.width;
            // On the barline only when the next bar is there and starts with nothing of its own.
            let free = at == wanted && row.get(at + 1).is_some_and(|next| next.prefix_end <= 0.0);
            let width = sign.metrics().bbox.ne.x;
            let x = if free {
                f32::midpoint(left, right) - width / 2.0
            } else {
                left - SIGN_PADDING - width
            };
            let digit = number.metrics();
            let number_x = x + width / 2.0 - f32::midpoint(digit.bbox.sw.x, digit.bbox.ne.x);
            // A digit's lowest ink lies `sw.y` (negative) from its origin, y upwards.
            let number_y = digit.bbox.sw.y - NUMBER_GAP;
            if let Some(items) = row.get_mut(at).and_then(|bar| bar.staff_mut(staff)) {
                items.push(Item::glyph(sign, x, MIDDLE_LINE, None));
                items.push(Item::glyph(number, number_x, number_y, None));
            }
        }
    }
}
