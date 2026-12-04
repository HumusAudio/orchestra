// SPDX-License-Identifier: GPL-3.0-or-later

//! # Tuplet numbers and brackets, drawn where the columns' x are final (step F2.19a2)
//!
//! A cell (S1) finds each tuplet's notes and decides its side and whether its bracket shows
//! ([`TupletGroup`], `cell::tuplets`); the row (S4) knows the final x of every note and the beams
//! just drawn, so it draws here the number and the bracket, clear of everything already placed on
//! the staff (precision "Tuplets" of ADR-0056).
//!
//! ## The rules
//! - **Extent.** The bracket runs from the left edge of the first note's notehead (or rest) to
//!   the right edge of the last one's; the number is centred between them.
//! - **Height.** On the group's side, beyond the staff and beyond every item of the staff that
//!   lies across the group's width (noteheads, stems, beams, marks, an inner tuplet), by
//!   [`TUPLET_PADDING`]. The number is centred on the bracket's line; the hooks, [`TUPLET_HOOK`]
//!   long, point towards the notes.
//! - **Number.** Bravura's tuplet digits ("3"), or the ratio with its colon ("3:2"); the bracket
//!   leaves a gap of [`NUMBER_GAP`] on each side of it.
//! - **Nesting.** The row draws the deepest tuplet first, so an outer one finds the inner one's
//!   ink and goes beyond it.
//!
//! The distances are provisional, tuned by eye on the continuous view.
//!
//! ## Cost
//! O(i) per tuplet for the i items of the staff in the bar (one pass for the clearance): a few
//! dozen. Nothing is done for a bar without tuplets.

use std::num::NonZeroU64;

use orchestra_core_model::TupletNumber;

use crate::cell::TupletGroup;
use crate::item::{Item, ItemKind};
use crate::smufl::Glyph;

/// The gap between a tuplet and what it clears (the staff, notes, beams, an inner tuplet), staff
/// spaces. Provisional.
pub const TUPLET_PADDING: f32 = 0.4;

/// The length of a bracket's hooks, towards the notes, staff spaces. Provisional.
pub const TUPLET_HOOK: f32 = 0.5;

/// The gap between the bracket and the number on each side, staff spaces. Provisional.
pub const NUMBER_GAP: f32 = 0.25;

/// The tuplet glyph of a decimal digit.
const fn digit(d: u8) -> Glyph {
    match d {
        0 => Glyph::Tuplet0,
        1 => Glyph::Tuplet1,
        2 => Glyph::Tuplet2,
        3 => Glyph::Tuplet3,
        4 => Glyph::Tuplet4,
        5 => Glyph::Tuplet5,
        6 => Glyph::Tuplet6,
        7 => Glyph::Tuplet7,
        8 => Glyph::Tuplet8,
        _ => Glyph::Tuplet9,
    }
}

/// Appends the digits of `n` (1 to 3 of them: a `u8`), most significant first.
fn push_digits(n: u8, out: &mut Vec<Glyph>) {
    if n >= 100 {
        out.push(digit(n / 100));
    }
    if n >= 10 {
        out.push(digit(n / 10 % 10));
    }
    out.push(digit(n % 10));
}

/// The glyphs of a tuplet's number, left to right; empty when it is hidden.
fn number_glyphs(group: &TupletGroup) -> Vec<Glyph> {
    let mut out = Vec::new();
    match group.number {
        TupletNumber::Hidden => {}
        TupletNumber::Actual => push_digits(group.actual, &mut out),
        TupletNumber::Ratio => {
            push_digits(group.actual, &mut out);
            out.push(Glyph::TupletColon);
            push_digits(group.normal, &mut out);
        }
    }
    out
}

/// Draws one tuplet group into `out`. `first` and `last` are the anchors (the first items of its
/// first and last notes) already moved into the row; `staff` is everything already placed on the
/// group's staff in this bar, in the same coordinates (y downwards from the row's top, with the
/// staff's top line at `staff_top`).
pub(crate) fn draw(
    group: &TupletGroup,
    first: Item,
    last: Item,
    staff: &[Item],
    staff_top: f32,
    out: &mut Vec<Item>,
) {
    let (left, _, _, _) = first.bounds();
    let (_, _, right, _) = last.bounds();
    let target: Option<NonZeroU64> = group.target;
    // The outermost ink across the group's width, and the staff's own edge.
    let across = staff
        .iter()
        .map(Item::bounds)
        .filter(|&(l, _, r, _)| r > left && l < right);
    let edge = if group.up {
        across.fold(staff_top, |e, (_, t, _, _)| e.min(t))
    } else {
        across.fold(staff_top + 4.0, |e, (_, _, _, b)| e.max(b))
    };
    let glyphs = number_glyphs(group);
    // The number's vertical box relative to its baseline (SMuFL y up): Bravura's digits stand on
    // the baseline, 1.5 staff spaces tall, and dip a little below it.
    let (low, high) = glyphs.iter().fold((0.0f32, 0.0f32), |(lo, hi), g| {
        let b = g.metrics().bbox;
        (lo.min(b.sw.y), hi.max(b.ne.y))
    });
    // The bracket's line goes through the number's middle; both must clear `edge`: the number by
    // its near edge, the hooks (pointing towards the notes) by their tips.
    let centre = f32::midpoint(low, high);
    let line = if group.up {
        // Near edge = the number's bottom = baseline − low; baseline = line + centre.
        let by_number = edge - TUPLET_PADDING + low - centre;
        let by_hooks = edge - TUPLET_PADDING - TUPLET_HOOK;
        match (glyphs.is_empty(), group.bracket) {
            (true, _) => by_hooks,
            (false, true) => by_number.min(by_hooks),
            (false, false) => by_number,
        }
    } else {
        // Near edge = the number's top = baseline − high.
        let by_number = edge + TUPLET_PADDING + high - centre;
        let by_hooks = edge + TUPLET_PADDING + TUPLET_HOOK;
        match (glyphs.is_empty(), group.bracket) {
            (true, _) => by_hooks,
            (false, true) => by_number.max(by_hooks),
            (false, false) => by_number,
        }
    };
    let baseline = line + centre;
    // The number, centred on the group and on the line.
    let width: f32 = glyphs.iter().map(|g| g.metrics().advance).sum();
    let middle = f32::midpoint(left, right);
    let mut x = middle - width / 2.0;
    for glyph in &glyphs {
        out.push(Item::glyph(*glyph, x, baseline, target));
        x += glyph.metrics().advance;
    }
    if !group.bracket {
        return;
    }
    // The bracket: two pieces around the number, or one piece without a number; hooks at both
    // ends.
    let pieces: [(f32, f32); 2] = if glyphs.is_empty() {
        [(left, right), (right, right)]
    } else {
        [
            (left, middle - width / 2.0 - NUMBER_GAP),
            (middle + width / 2.0 + NUMBER_GAP, right),
        ]
    };
    for (from, to) in pieces {
        if to > from {
            out.push(Item::line(
                ItemKind::BracketHorizontal,
                from,
                line,
                to - from,
                target,
            ));
        }
    }
    let hook_top = if group.up { line } else { line - TUPLET_HOOK };
    for x in [left, right] {
        out.push(Item::line(
            ItemKind::BracketVertical,
            x,
            hook_top,
            TUPLET_HOOK,
            target,
        ));
    }
}
