// SPDX-License-Identifier: GPL-3.0-or-later

//! # The vertical spacing of a row's staves (step F2.20a2a2, ADR-0056 R51–R54)
//!
//! Once every bar of a row is placed and everything the row draws after the bars is in (ties,
//! slurs, dynamics, ottava lines: each in its own staff's list and coordinates, F2.20a2a1), the
//! row decides how far apart its staves stand, then joins what must be joined: the barlines
//! through the staves of one instrument, the line at the start of the row through all of them,
//! and the brace of an instrument with several staves.
//!
//! ## The distance between two staves (owner's choices D1–D3 of F2.20a2)
//! - **A profile by columns (D1).** The row's width is cut into columns [`STEP`] staff spaces
//!   wide. For each staff, each column keeps the lowest point of the staff's ink in it (never
//!   above the bottom line) and the highest (never below the top line). Two staves need, in a
//!   column, the ink of the upper one below its bottom line plus the ink of the lower one above
//!   its top line plus [`INK_MARGIN`]; the distance is the largest need over the columns. A
//!   single box per staff would push two staves apart as soon as one note anywhere left the
//!   staff; the profile lets a high note of the lower staff sit under a quiet stretch of the
//!   upper one. (LilyPond calls these profiles skylines; it keeps them as exact piecewise lines,
//!   we keep them in columns, a quarter of a staff space wide: simpler, never closer than the
//!   real ink, and at most a quarter of a staff space more cautious sideways.)
//! - **Minimums (D2).** Never less than [`MIN_BETWEEN_INSTRUMENTS`] staff spaces from the bottom
//!   line of one staff to the top line of the next, [`MIN_INSIDE_INSTRUMENT`] between two staves
//!   of one instrument (a piano's staves stand closer: they are read together).
//! - **One distance per row (D3).** The distance holds along the whole row, so staves do not
//!   waver from bar to bar; in the page view the same rule will hold per system (F2.20a3).
//!
//! ## What is joined (D4, E2, E1)
//! - The barlines of the staves of one instrument run through the space between them (D4);
//!   different instruments keep separate barlines until instrument groups exist (F2.20a2b).
//! - At the start of a row of several staves, one thin line joins all of them, every instrument
//!   included (E2: Gould's "systemic barline", which every engraver draws).
//! - An instrument with several staves gets a brace left of that line (E1), Bravura's `brace`
//!   scaled to their height ([`crate::item::ItemKind::Brace`]).
//!
//! Every line that crosses the space between two staves is stored **in the upper staff's list**,
//! from its top line down to the next staff's top line: its length is the distance plus 4, at
//! most a few dozen staff spaces, so even a system of many staves never needs one long item
//! (item lengths are `u16` of 1/256 staff space, 256 staff spaces at most).
//!
//! ## Cost
//! O(i + s × c) for the i items of the row, its s staves and its c columns (the row's width over
//! [`STEP`]: a few hundred): one pass over each staff's items, one over the columns per pair of
//! staves. Four column vectors are allocated per row, whatever its number of staves.

use crate::item::{Item, ItemKind};
use crate::line::PlacedBar;
use crate::smufl::Glyph;

/// The least distance between the bottom line of a staff and the top line of the next one when
/// they belong to different instruments, staff spaces (D2). Provisional, tuned by eye.
pub const MIN_BETWEEN_INSTRUMENTS: f32 = 6.0;

/// The least distance between two staves of one instrument (a piano's), staff spaces (D2).
/// Provisional.
pub const MIN_INSIDE_INSTRUMENT: f32 = 5.0;

/// The least distance between the ink of two staves, staff spaces (D2). Provisional.
pub const INK_MARGIN: f32 = 1.5;

/// The width of one column of a staff's profile, staff spaces (D1).
pub const STEP: f32 = 0.25;

/// The gap between a brace's right edge and the line at the start of the row, staff spaces.
/// Provisional.
pub const BRACE_GAP: f32 = 0.25;

/// The y of a staff's bottom line, from its top line, staff spaces.
const STAFF_HEIGHT: f32 = 4.0;

/// The two profiles facing each other across the space below staff `staff` (F2.20a2a2): kept by
/// [`gaps`] for the staves whose dynamics stand between them and the next staff, so that
/// `dynamics::draw_between` reads them instead of building them again (measured on the full
/// reference score, whose pianos defer their dynamics: building them twice cost 6.5 % of a row).
pub(crate) struct Between {
    /// The upper staff of the two.
    pub(crate) staff: usize,
    /// The upper staff's lowest ink per column (staff spaces from its top line, at least 4).
    pub(crate) below: Vec<f32>,
    /// The lower staff's highest ink per column (staff spaces from its top line, at most 0).
    pub(crate) above: Vec<f32>,
}

/// The number of profile columns of a row: its width over [`STEP`], plus one for the right edge.
fn columns(out: &[PlacedBar]) -> usize {
    let width = out.last().map_or(0.0, |b| b.x + b.width);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a row is at most a few hundred staff spaces wide: clamped to 1..=65 536 columns"
    )]
    let columns = (width / STEP).ceil().clamp(1.0, 65_536.0) as usize + 1;
    columns
}

/// The distance from the bottom line of each staff to the top line of the next one, staff spaces:
/// one entry fewer than the row's staves. `joined[k]` tells whether staves `k` and `k + 1` belong
/// to one instrument (they then use [`MIN_INSIDE_INSTRUMENT`]). For each staff listed in `keep`
/// (ascending: the staves with dynamics deferred to stand below them), the two profiles facing
/// each other across the space below it are returned too ([`Between`]). See the module docs.
pub(crate) fn gaps(out: &[PlacedBar], joined: &[bool], keep: &[usize]) -> (Vec<f32>, Vec<Between>) {
    let staves = out.first().map_or(0, |b| b.staves.len());
    let mut kept = Vec::with_capacity(keep.len());
    if staves < 2 {
        return (Vec::new(), kept);
    }
    let columns = columns(out);
    // The previous staff's lowest ink per column, then the current staff's two profiles.
    let mut below_previous = vec![STAFF_HEIGHT; columns];
    let mut above = vec![0.0_f32; columns];
    let mut below = vec![STAFF_HEIGHT; columns];
    let mut out_gaps = Vec::with_capacity(staves - 1);
    for staff in 0..staves {
        above.fill(0.0);
        below.fill(STAFF_HEIGHT);
        profile(out, staff, (&mut above, &mut below));
        if staff > 0 {
            // What the two staves need in each column: the upper one's ink below its bottom line,
            // the lower one's above its top line, and the margin between them.
            let need = below_previous
                .iter()
                .zip(&above)
                .map(|(low, high)| (low - STAFF_HEIGHT) - high + INK_MARGIN)
                .fold(0.0_f32, f32::max);
            let least = if joined.get(staff - 1).copied().unwrap_or(false) {
                MIN_INSIDE_INSTRUMENT
            } else {
                MIN_BETWEEN_INSTRUMENTS
            };
            out_gaps.push(need.max(least));
            // `keep` is short (the staves of the row's pianos) and sorted.
            if keep.binary_search(&(staff - 1)).is_ok() {
                kept.push(Between {
                    staff: staff - 1,
                    below: below_previous.clone(),
                    above: above.clone(),
                });
            }
        }
        std::mem::swap(&mut below_previous, &mut below);
    }
    (out_gaps, kept)
}

/// Fills one staff's profiles from its items in every bar of the row: `above` keeps, per column,
/// the highest point of its ink (it starts at the top line, 0), `below` the lowest (it starts at
/// the bottom line). A slur counts with its peak's height over its whole length (its curve lies
/// between its ends and its peak: a little cautious near its ends, never too close). Staff lines
/// and barlines lie inside the staff and are skipped. O(items + the columns of the items that
/// leave the staff).
fn profile(out: &[PlacedBar], staff: usize, profiles: (&mut [f32], &mut [f32])) {
    let (above, below) = profiles;
    let last = above.len().saturating_sub(1);
    // The column of an x: a float-to-integer cast truncates towards zero, which for the
    // non-negative values left by the clamp is the floor, without a call to `floorf` (measured in
    // F2.20a2a2: two calls per item were a sixth of the profile's cost).
    let column = |x: f32| -> usize {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to the columns' range first"
        )]
        let k = (x * (1.0 / STEP)).clamp(0.0, f32::from(u16::MAX)) as usize;
        k.min(last)
    };
    for bar in out {
        let mut items = bar.staff(staff).iter().peekable();
        while let Some(item) = items.next() {
            let (left, mut top, right, mut bottom) = match item.kind() {
                ItemKind::StaffLine | ItemKind::ThinBarline | ItemKind::ThickBarline => continue,
                _ => item.bounds(),
            };
            if matches!(item.kind(), ItemKind::SlurAbove | ItemKind::SlurBelow)
                && let Some(peak) = items.next_if(|p| p.kind() == ItemKind::SlurPeak)
            {
                let (_, peak_top, _, peak_bottom) = peak.bounds();
                top = top.min(peak_top);
                bottom = bottom.max(peak_bottom);
            }
            // Most items (noteheads, stems, accidentals of notes on the staff) lie between the top
            // and bottom lines, where the profiles start: they change nothing, so they cost no
            // column. An item that leaves the staff on one side only updates that side. Measured
            // in F2.20a2a2: writing every item's columns on both sides was half of a row's
            // instructions; the result is the same, since `min(0, top)` with `top >= 0` is 0.
            if top >= 0.0 && bottom <= STAFF_HEIGHT {
                continue;
            }
            let (first, end) = (column(bar.x + left), column(bar.x + right));
            if top < 0.0
                && let Some(span) = above.get_mut(first..=end)
            {
                for a in span {
                    *a = a.min(top);
                }
            }
            if bottom > STAFF_HEIGHT
                && let Some(span) = below.get_mut(first..=end)
            {
                for b in span {
                    *b = b.max(bottom);
                }
            }
        }
    }
}

/// Joins what crosses the space between staves, now that `gaps` (from [`gaps`], possibly widened
/// by the dynamics between a piano's staves) are known: the barlines of each instrument's staves
/// (`joined[k]`: staves `k` and `k + 1` belong to one instrument), and in the row's first bar the
/// line at its start through every staff and the brace of each instrument with several staves.
/// Each line is stored in the upper staff's list (see the module docs). O(items of the joined
/// staves + staves).
pub(crate) fn join(out: &mut [PlacedBar], gaps: &[f32], joined: &[bool]) {
    // Through an instrument's staves: every barline of the upper staff (they run from its top line
    // to its bottom line) goes on down to the next staff's top line.
    for bar in out.iter_mut() {
        for (k, gap) in gaps.iter().enumerate() {
            if !joined.get(k).copied().unwrap_or(false) {
                continue;
            }
            let Some(items) = bar.staff_mut(k) else {
                continue;
            };
            for item in items.iter_mut() {
                if matches!(item.kind(), ItemKind::ThinBarline | ItemKind::ThickBarline) {
                    *item = Item::line(
                        item.kind(),
                        item.x(),
                        item.y(),
                        STAFF_HEIGHT + gap,
                        item.target(),
                    );
                }
            }
        }
    }
    let Some(first) = out.first_mut() else {
        return;
    };
    if gaps.is_empty() {
        return;
    }
    // The line at the row's start through every staff (E2), centred on x = its half thickness so
    // that its left edge is the staves' left edge.
    let half = ItemKind::ThinBarline.thickness() / 2.0;
    for (k, gap) in gaps.iter().enumerate() {
        if let Some(items) = first.staff_mut(k) {
            items.push(Item::line(
                ItemKind::ThinBarline,
                half,
                0.0,
                STAFF_HEIGHT + gap,
                None,
            ));
        }
    }
    // A brace for each run of joined staves (E1): from the top line of its first staff to the
    // bottom line of its last, left of the start line.
    let mut k = 0;
    while k < gaps.len() {
        if !joined.get(k).copied().unwrap_or(false) {
            k += 1;
            continue;
        }
        let start = k;
        let mut height = STAFF_HEIGHT;
        while k < gaps.len() && joined.get(k).copied().unwrap_or(false) {
            height += gaps.get(k).copied().unwrap_or(0.0) + STAFF_HEIGHT;
            k += 1;
        }
        let scale = Item::brace_scale(height);
        let width = Glyph::Brace.metrics().bbox.ne.x * scale;
        if let Some(items) = first.staff_mut(start) {
            items.push(Item::brace(-BRACE_GAP - width, 0.0, height, None));
        }
    }
}

/// Each staff's top line from the first staff's, staff spaces: 0, then each staff 4 plus the gap
/// below the one before. O(staves).
pub(crate) fn tops(staves: usize, gaps: &[f32]) -> Vec<f32> {
    let mut tops = Vec::with_capacity(staves);
    let mut y = 0.0;
    for k in 0..staves {
        tops.push(y);
        y += STAFF_HEIGHT + gaps.get(k).copied().unwrap_or(0.0);
    }
    tops
}
