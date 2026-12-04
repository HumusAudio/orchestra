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

/// Which parts of a tuplet's sign a piece draws: a piece open at a row's end has no hook there,
/// and only the piece holding the tuplet's start shows its number (F2.19b2).
#[derive(Debug, Clone, Copy)]
pub(crate) struct Ends {
    /// A hook at the left end.
    pub left_hook: bool,
    /// A hook at the right end.
    pub right_hook: bool,
    /// The number.
    pub number: bool,
}

impl Ends {
    /// A whole tuplet: both hooks and its number.
    pub(crate) const WHOLE: Self = Self {
        left_hook: true,
        right_hook: true,
        number: true,
    };
}

/// The horizontal span of a tuplet from its first and last anchors: the left edge of the first
/// note's notehead (or rest) to the right edge of the last one's.
pub(crate) fn span(first: &Item, last: &Item) -> (f32, f32) {
    (first.bounds().0, last.bounds().2)
}

/// A part of a tuplet crossing a barline, as the row collects it: its bar in the row, its staff's
/// top line, the cell's group and its anchors moved into that bar's coordinates.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Part {
    /// Its bar, index in the row.
    pub bar: usize,
    /// Its staff's top line.
    pub staff_top: f32,
    /// The cell's record.
    pub group: TupletGroup,
    /// Its first and last anchors in its bar's coordinates.
    pub anchors: (Item, Item),
}

/// Draws the tuplets crossing barlines (F2.19b2, ADR-0056 R22): the parts of one tuplet in the row
/// become one bracket from its first note to its last, with one number, clearing every item of
/// its staff in the bars it spans. A tuplet continuing before the row's first bar or after its
/// last is open there (no hook) and runs to the row's edge (Gould); only the piece holding the
/// tuplet's start shows the number. O(p² + i) for p parts and the i items they span.
pub(crate) fn draw_across(parts: &[Part], staff_tops: &[f32], row: &mut [crate::line::PlacedBar]) {
    let mut done: Vec<Option<NonZeroU64>> = Vec::new();
    // Deepest first, as within a bar, so an outer tuplet clears the inner one.
    let mut order: Vec<&Part> = parts.iter().collect();
    order.sort_by_key(|p| std::cmp::Reverse(p.group.depth));
    for part in order {
        let target = part.group.target;
        if done.contains(&target) {
            continue;
        }
        done.push(target);
        // Exact comparison: every staff top comes unchanged from the row's `staff_tops`.
        #[expect(clippy::float_cmp, reason = "both come from `staff_tops` unchanged")]
        let mut mine: Vec<&Part> = parts
            .iter()
            .filter(|p| p.group.target == target && p.staff_top == part.staff_top)
            .collect();
        mine.sort_by_key(|p| p.bar);
        let (Some(first), Some(last)) = (mine.first(), mine.last()) else {
            continue;
        };
        let x_of = |bar: usize| row.get(bar).map_or(0.0, |b| b.x);
        let dx = x_of(last.bar) - x_of(first.bar);
        let open_left = first.group.across.before && first.bar == 0;
        let open_right = last.group.across.after && last.bar + 1 == row.len();
        let left = if open_left {
            row.first().map_or(0.0, |b| b.prefix_end) + TUPLET_PADDING
        } else {
            first.anchors.0.bounds().0
        };
        let right = if open_right {
            row.last().map_or(0.0, |b| b.x + b.width) - x_of(first.bar) - TUPLET_PADDING
        } else {
            last.anchors.1.bounds().2 + dx
        };
        // The staff's items over the bars the tuplet spans, in the first part's coordinates.
        let nearest = |y: f32| {
            staff_tops
                .iter()
                .copied()
                .min_by(|a, b| (a + 2.0 - y).abs().total_cmp(&(b + 2.0 - y).abs()))
                .unwrap_or(0.0)
        };
        let staff: Vec<Item> = row
            .iter()
            .enumerate()
            .skip(first.bar)
            .take(last.bar - first.bar + 1)
            .flat_map(|(_, b)| {
                let shift = b.x - x_of(first.bar);
                b.items.iter().map(move |i| i.moved(shift, 0.0))
            })
            .filter(|i| {
                let (_, top, _, bottom) = i.bounds();
                #[expect(clippy::float_cmp, reason = "both come from `staff_tops` unchanged")]
                let mine = nearest(f32::midpoint(top, bottom)) == part.staff_top;
                mine
            })
            .collect();
        let ends = Ends {
            left_hook: !open_left,
            right_hook: !open_right,
            number: !open_left,
        };
        let mut drawn = Vec::new();
        draw(
            &first.group,
            (left, right),
            &staff,
            part.staff_top,
            ends,
            &mut drawn,
        );
        if let Some(bar) = row.get_mut(first.bar) {
            bar.items.extend(drawn);
        }
    }
}

/// Draws one tuplet group into `out`. `first` and `last` are the anchors (the first items of its
/// first and last notes) already moved into the row; `staff` is everything already placed on the
/// group's staff in this bar, in the same coordinates (y downwards from the row's top, with the
/// staff's top line at `staff_top`).
pub(crate) fn draw(
    group: &TupletGroup,
    span: (f32, f32),
    staff: &[Item],
    staff_top: f32,
    ends: Ends,
    out: &mut Vec<Item>,
) {
    let (left, right) = span;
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
    let glyphs = if ends.number {
        number_glyphs(group)
    } else {
        Vec::new()
    };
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
    let hooks = [(left, ends.left_hook), (right, ends.right_hook)];
    for x in hooks.iter().filter(|(_, hook)| *hook).map(|(x, _)| *x) {
        out.push(Item::line(
            ItemKind::BracketVertical,
            x,
            hook_top,
            TUPLET_HOOK,
            target,
        ));
    }
}
