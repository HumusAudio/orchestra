// SPDX-License-Identifier: GPL-3.0-or-later

//! # The vertical spacing of a row's staves (step F2.20a2a2, ADR-0056 R51–R54) and what links them (F2.20a2b2, R55–R57)
//!
//! Once every bar of a row is placed and everything the row draws after the bars is in (ties,
//! slurs, dynamics, ottava lines: each in its own staff's list and coordinates, F2.20a2a1), the
//! row decides how far apart its staves stand, then joins what must be joined: the barlines
//! through the staves of one instrument or of a bracket, the line at the start of the row through
//! all of them, the brackets and sub-brackets of the instrument groups (ADR-0058, F2.20a2b2), and
//! the brace of an instrument with several staves.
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
//! - The barlines of the staves of one instrument run through the space between them (D4), and
//!   so do those of every staff of a bracket whose barlines are joined (ADR-0058 GR3, choice H3
//!   of F2.20a2b2: an orchestra's family); a bracket with separate barlines (a choir) joins
//!   only each instrument's own staves. Staves in no group keep separate barlines.
//! - At the start of a row of several staves, one thin line joins all of them, every instrument
//!   included (E2: Gould's "systemic barline", which every engraver draws).
//! - An instrument with several staves gets a brace left of that line (E1), Bravura's `brace`
//!   scaled to their height ([`crate::item::ItemKind::Brace`]).
//!
//! ## Brackets, sub-brackets and braces left of the row (F2.20a2b2)
//! Right to left from the start line (owner's choices H1, G5 = A; Dorico's order):
//!
//! | column | what | left edge, staff spaces |
//! |---|---|---|
//! | start line | thin line through every staff | 0 |
//! | brackets | thick line ([`ItemKind::Bracket`], 0.5) with Bravura's `bracketTop` and `bracketBottom` hooks | −[`BRACKET_GAP`] − 0.5 = −0.75 |
//! | sub-brackets | thin line ([`ItemKind::SubBracket`], 0.16), square hooks running right to the start line across the bracket | −0.75 − [`SUB_BRACKET_GAP`] − 0.16 = −1.16 |
//! | brace of an instrument inside a bracket | Bravura's `brace` | [`BRACE_GAP`] left of the outermost column the row uses |
//!
//! An instrument outside every bracket keeps its brace [`BRACE_GAP`] left of the start line.
//! Brackets stay against the staves, all at one x in a system, and the brace moves out: Dorico
//! treats a brace and a bracket as both wanting the place next to the staves and keeps the
//! bracket there (it even splits a bracket around a piano, which our model does not need: the
//! piano belongs to its group). Sub-brackets stand left of the brackets, as Dorico draws them.
//!
//! Brackets and sub-brackets are drawn in pieces, one per staff, each in that staff's list like
//! the joined barlines (below), and they are added after the distances are known: they never
//! push two staves apart (they stand left of the staves, where no music is).
//!
//! Every line that crosses the space between two staves is stored **in the upper staff's list**,
//! from its top line down to the next staff's top line: its length is the distance plus 4, at
//! most a few dozen staff spaces, so even a system of many staves never needs one long item
//! (item lengths are `u16` of 1/256 staff space, 256 staff spaces at most).
//!
//! ## What the profile reads (F2.20a3c, ADR-0056 R64)
//! The items a row copies from its cells are not read one by one: each rhythmic column of a cell
//! already summed up its ink outside the staff in S1 ([`crate::cell::ColumnInk`], one box above
//! and one below), and `line::place_row` moves those boxes into the row ([`CellInk`]) while it
//! copies the items. Stems and flags stay out of the boxes and are counted one by one (their thin
//! far ends would make a box too deep across its whole width), and so is everything the row
//! draws itself. A box is a little more cautious sideways than the items it stands for, never
//! less.
//!
//! ## An estimate without the row (F2.21b, ADR-0056 EG6)
//! The page view stacks a system it has not placed yet with an estimated height: [`estimate`]
//! spaces the staves by the same rule from the cells' boxes alone (gathered by
//! `line::estimate_row` without placing an item) and returns the extent of their ink. Both share
//! the reading of the boxes ([`fill_boxes`]); see [`estimate`] for what it leaves out.
//!
//! ## Cost
//! O(b + i + s × c) for the b column boxes and the i items not copied from cells (plus the stems
//! and flags) of the row, its s staves and its c columns (the row's width over [`STEP`]: a few
//! hundred): one pass over each staff's boxes and items, one over the columns per pair of staves.
//! Four column vectors are allocated per row, whatever its number of staves, and the boxes'
//! vectors, one per staff.

use std::num::NonZeroU64;
use std::ops::Range;

use crate::cell::ColumnInk;
use crate::item::{Item, ItemKind, to_spaces};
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

/// The gap between a brace's right edge and the line at the start of the row, staff spaces; for
/// an instrument inside a bracket, between the brace and the outermost bracket or sub-bracket
/// (F2.20a2b2, G5). Provisional.
pub const BRACE_GAP: f32 = 0.25;

/// The gap between a bracket's thick line and the line at the start of the row, staff spaces
/// (F2.20a2b2, choice H2). Provisional, tuned by eye.
pub const BRACKET_GAP: f32 = 0.25;

/// The gap between a sub-bracket's line and the bracket's thick line on its right, staff spaces
/// (F2.20a2b2, choice H2). Provisional.
pub const SUB_BRACKET_GAP: f32 = 0.25;

/// The left edge of the brackets' thick line, staff spaces from the row's start.
const BRACKET_LEFT: f32 = -(BRACKET_GAP + ItemKind::Bracket.thickness());

/// The left edge of the sub-brackets' line, staff spaces from the row's start.
const SUB_BRACKET_LEFT: f32 = BRACKET_LEFT - SUB_BRACKET_GAP - ItemKind::SubBracket.thickness();

/// The width kept for a brace beside the instruments' names, staff spaces (F2.22e3a): a piano's
/// brace, about 14 staff spaces tall, is 1 wide. A taller one is wider, and the names of its
/// system then move left by the difference (`crate::names`). Provisional.
pub const BRACE_ROOM: f32 = 1.0;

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
/// one entry fewer than the row's staves. `cells` sums up the ink of the items the row copied
/// from its cells ([`CellInk`], F2.20a3c). `joined[k]` tells whether staves `k` and `k + 1` belong
/// to one instrument (they then use [`MIN_INSIDE_INSTRUMENT`]). For each staff listed in `keep`
/// (ascending: the staves with dynamics deferred to stand below them), the two profiles facing
/// each other across the space below it are returned too ([`Between`]). See the module docs.
pub(crate) fn gaps(
    out: &[PlacedBar],
    cells: &CellInk,
    joined: &[bool],
    keep: &[usize],
) -> (Vec<f32>, Vec<Between>) {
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
        profile(out, cells, staff, (&mut above, &mut below));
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

/// Fills one staff's profiles: `above` keeps, per column, the highest point of its ink (it starts
/// at the top line, 0), `below` the lowest (it starts at the bottom line).
///
/// Two sources (F2.20a3c, ADR-0056 R64): the items the row copied from its cells are read through
/// their columns' boxes ([`CellInk`]: about five per cell, already summed up by S1 and cached),
/// and every other item of the staff's lists (prefixes, beams and the stems redrawn to meet them,
/// marks on their stem side, tuplets, ties, slurs, dynamics, ottava lines, words, barlines at a
/// break) one by one, as before. A slur counts with its peak's height over its whole length (its
/// curve lies between its ends and its peak: a little cautious near its ends, never too close).
/// Staff lines and barlines lie inside the staff and are skipped.
///
/// # Cost
/// O(column boxes + items not from cells + the profile columns they cover). Before F2.20a3c every
/// item of the row was read, with a call of `Item::bounds` each: about a fifth of placing a row.
fn profile(out: &[PlacedBar], cells: &CellInk, staff: usize, profiles: (&mut [f32], &mut [f32])) {
    let (above, below) = profiles;
    let last = above.len().saturating_sub(1);
    let column = |x: f32| column_of(x, last);
    // The cells' columns: each box already holds only ink outside the staff, on its side.
    fill_boxes(cells, staff, (&mut *above, &mut *below));
    for (index, bar) in out.iter().enumerate() {
        // The staff's list without the items copied from its cell: before them the bar's prefix,
        // after them what the row drew (all appended: nothing the row adds is put in between).
        let list = bar.staff(staff);
        let copied = cells.copied(index, staff);
        let before = list.get(..copied.start).unwrap_or_default();
        let after = list.get(copied.end..).unwrap_or(list);
        let mut items = before.iter().chain(after).peekable();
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
            // Most items lie between the top and bottom lines, where the profiles start: they
            // change nothing, so they cost no column. An item that leaves the staff on one side
            // only updates that side. Measured in F2.20a2a2: writing every item's columns on both
            // sides was half of a row's instructions; the result is the same, since `min(0, top)`
            // with `top >= 0` is 0.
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

/// The profile column of an x (staff spaces from the row's start), clamped to `0..=last`.
///
/// A float-to-integer cast truncates towards zero, which for the non-negative values left by the
/// clamp is the floor, without a call to `floorf` (measured in F2.20a2a2: two calls per item were
/// a sixth of the profile's cost). O(1).
fn column_of(x: f32, last: usize) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to the columns' range first"
    )]
    let k = (x * (1.0 / STEP)).clamp(0.0, f32::from(u16::MAX)) as usize;
    k.min(last)
}

/// Writes the boxes of staff `staff` gathered in `cells` into its two profiles (`above` keeps the
/// highest point per column, `below` the lowest): the part of [`profile`] that reads the cells'
/// columns (F2.20a3c). [`estimate`] (F2.21b) reads the same boxes by the same rule.
///
/// # Cost
/// O(boxes of the staff + the profile columns they cover).
fn fill_boxes(cells: &CellInk, staff: usize, profiles: (&mut [f32], &mut [f32])) {
    let (above, below) = profiles;
    let last = above.len().saturating_sub(1);
    for ink in cells.boxes(staff) {
        let (first, end) = (column_of(ink.left, last), column_of(ink.right, last));
        let span = if ink.above {
            above.get_mut(first..=end)
        } else {
            below.get_mut(first..=end)
        };
        let Some(span) = span else {
            continue;
        };
        if ink.above {
            for a in span {
                *a = a.min(ink.reach);
            }
        } else {
            for b in span {
                *b = b.max(ink.reach);
            }
        }
    }
}

/// An estimate of a row's highest and lowest ink, staff spaces from its first staff's top line
/// (y down), from its cells' ink alone (F2.21b, ADR-0056 EG6): what the page view stacks for a
/// system it has not placed yet.
///
/// `cells` holds the boxes of every column the row would copy from its cells and of their stems
/// and flags ([`CellInk`], filled by `line::estimate_row` without placing a single item), `width`
/// is the row's width (staff spaces: the number of profile columns follows from it) and
/// `joined[k]` tells whether staves `k` and `k + 1` belong to one instrument.
///
/// # How it relates to the real extent
/// The staves are spaced by the very rule of [`gaps`] (the profiles by columns, the margin, the
/// minimums), and the extent is the highest point of any staff's profile above its top line and
/// the lowest below its bottom line, each moved by the staff's top line; a row of no box still
/// spans its staves (0 to the last staff's bottom line), as the staff lines do in the real row.
/// What the row draws itself is left out: the bar prefixes and the courtesy signs at a break
/// (inside the staff for the most part), beams (their stems are counted at the length the cell
/// gave them), tuplet brackets, ties, slurs, dynamics, hairpins, ottava lines and words, and the
/// dynamics a piano holds between its staves (which may widen their distance). The estimate is
/// therefore usually a little short of the real extent where such marks stand outside the
/// staves; the page view replaces it with the real one as soon as the system is placed. The
/// columns' x ignore the bars' prefixes (the caller lays the bars end to end at their spacing
/// widths): every staff of a bar is shifted alike, so two staves still face each other column by
/// column.
///
/// # Cost
/// O(boxes and the columns they cover + staves × columns, the latter a plain fill): no item is
/// read, nothing is shaped.
pub(crate) fn estimate(cells: &CellInk, width: f32, joined: &[bool]) -> (f32, f32) {
    let staves = cells.staves;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a row is at most a few hundred staff spaces wide: clamped to 1..=65 536 columns"
    )]
    let columns = (width / STEP).ceil().clamp(1.0, 65_536.0) as usize + 1;
    let last = columns - 1;
    // The lowest ink per column of the previous staff: the only profile an estimate needs.
    let mut below_previous = vec![STAFF_HEIGHT; columns];
    // The previous staff's lowest ink anywhere.
    let mut lowest_previous = STAFF_HEIGHT;
    // The extent starts as the staves themselves: the first top line to the last bottom line.
    let mut extent = (0.0_f32, 0.0_f32);
    let mut top = 0.0_f32;
    for staff in 0..staves {
        let boxes = cells.boxes(staff);
        if staff > 0 {
            // The distance below the previous staff, the very value `gaps` finds from the same
            // boxes, which is the greatest over the columns of (low − 4) − high + margin. `high`
            // is 0 or the highest box over the column, so that maximum is reached either with
            // high = 0 at the previous staff's lowest ink, or under one of this staff's boxes at
            // the lowest ink it faces. Reading the boxes instead of building this staff's upper
            // profile and comparing every column spares two passes over the columns per staff
            // (F2.22e3a: most of an estimate, and an edit may move dozens of systems).
            let facing = |low: f32, high: f32| (low - STAFF_HEIGHT) - high + INK_MARGIN;
            let need = boxes.iter().filter(|ink| ink.above).fold(
                facing(lowest_previous, 0.0).max(0.0),
                |need, ink| {
                    let (first, end) = (column_of(ink.left, last), column_of(ink.right, last));
                    let low = below_previous
                        .get(first..=end)
                        .unwrap_or_default()
                        .iter()
                        .fold(STAFF_HEIGHT, |low, b| if *b > low { *b } else { low });
                    need.max(facing(low, ink.reach))
                },
            );
            let least = if joined.get(staff - 1).copied().unwrap_or(false) {
                MIN_INSIDE_INSTRUMENT
            } else {
                MIN_BETWEEN_INSTRUMENTS
            };
            top += STAFF_HEIGHT + need.max(least);
        }
        // The staff's highest and lowest ink, read from its boxes, and its lower profile for the
        // next staff.
        below_previous.fill(STAFF_HEIGHT);
        let (mut high, mut low) = (0.0_f32, STAFF_HEIGHT);
        for ink in boxes {
            if ink.above {
                high = high.min(ink.reach);
                continue;
            }
            low = low.max(ink.reach);
            let (first, end) = (column_of(ink.left, last), column_of(ink.right, last));
            for b in below_previous.get_mut(first..=end).unwrap_or_default() {
                *b = b.max(ink.reach);
            }
        }
        extent = (extent.0.min(top + high), extent.1.max(top + low));
        lowest_previous = low;
    }
    extent
}

/// What a row's cells say about its ink outside the staves (F2.20a3c, ADR-0056 R64), gathered by
/// `line::place_row` while it copies the cells' items into the bars: the boxes of every copied
/// column ([`crate::cell::ColumnInk`]) moved to the row's x, staff by staff, and, for each bar and
/// staff, which part of the staff's list holds the copied items, so that [`profile`] reads those
/// through the boxes and never one by one.
///
/// # Memory
/// One vector of boxes per staff (16 bytes per box, at most two per column) and one range per
/// (bar, staff) of the row, allocated once per placed row and dropped with it: nothing is cached.
pub(crate) struct CellInk {
    /// The row's number of staves: the stride of `copied`.
    staves: usize,
    /// The boxes of each staff, in row coordinates.
    boxes: Vec<Vec<InkBox>>,
    /// For bar `b` and staff `s` of the row, at `b × staves + s`: the range of the staff's list
    /// holding the items copied from the cell. Empty for a staff without a cell in that bar.
    copied: Vec<Range<usize>>,
}

/// One box of a cell's ink outside its staff, moved into the row (F2.20a3c): x from the row's
/// start, the reach from the staff's top line, staff spaces.
#[derive(Debug, Clone, Copy)]
struct InkBox {
    /// The left edge.
    left: f32,
    /// The right edge.
    right: f32,
    /// How far out it reaches: the highest point above the staff, or the lowest below it.
    reach: f32,
    /// Above the top line (`true`) or below the bottom line.
    above: bool,
}

impl CellInk {
    /// Nothing gathered yet, for a row of `staves` staves and about `bars` bars (a capacity hint).
    pub(crate) fn new(staves: usize, bars: usize) -> Self {
        Self {
            staves,
            boxes: (0..staves).map(|_| Vec::new()).collect(),
            copied: Vec::with_capacity(staves * bars),
        }
    }

    /// Makes room for `additional` more boxes of staff `staff` at once, so that a caller that
    /// knows about how many it will add (the estimate of F2.21b: about three per column, its two
    /// sides and a stem) does not grow the vector box by box (measured: the growth was a sixth
    /// of an estimate's instructions). O(1) amortised.
    pub(crate) fn reserve(&mut self, staff: usize, additional: usize) {
        if let Some(boxes) = self.boxes.get_mut(staff) {
            boxes.reserve(additional);
        }
    }

    /// Opens the next placed bar: every staff starts without copied items. Called once per bar
    /// pushed to the row, in order, so that bar `b` of the row finds its ranges at `b × staves`.
    pub(crate) fn open_bar(&mut self) {
        self.copied.extend(std::iter::repeat_n(0..0, self.staves));
    }

    /// Records that, in the last opened bar, staff `staff`'s list holds the items copied from its
    /// cell in `range`.
    pub(crate) fn set_copied(&mut self, staff: usize, range: Range<usize>) {
        let at = self.copied.len().saturating_sub(self.staves) + staff;
        if let Some(slot) = self.copied.get_mut(at) {
            *slot = range;
        }
    }

    /// Adds the boxes of one copied column of staff `staff`, whose x in the row is `x` (the bar's
    /// left edge plus the column's place in it). O(1).
    pub(crate) fn add_column(&mut self, staff: usize, x: f32, ink: &ColumnInk) {
        let Some(boxes) = self.boxes.get_mut(staff) else {
            return;
        };
        for (side, above) in [(&ink.above, true), (&ink.below, false)] {
            let present = if above {
                ink.has_above()
            } else {
                ink.has_below()
            };
            if present {
                boxes.push(InkBox {
                    left: x + to_spaces(side.left),
                    right: x + to_spaces(side.right),
                    reach: to_spaces(side.reach),
                    above,
                });
            }
        }
    }

    /// Adds one item copied from a cell that its column's boxes leave out, a stem or a flag
    /// ([`crate::cell::stands_alone`]), already moved into bar-local x; `bar_x` is the bar's left
    /// edge in the row. Its own box counts, on the side or sides it leaves the staff, exactly as
    /// [`profile`] counts the items it reads one by one. O(1).
    pub(crate) fn add_item(&mut self, staff: usize, bar_x: f32, item: &Item) {
        let (left, top, right, bottom) = item.bounds();
        let Some(boxes) = self.boxes.get_mut(staff) else {
            return;
        };
        if top < 0.0 {
            boxes.push(InkBox {
                left: bar_x + left,
                right: bar_x + right,
                reach: top,
                above: true,
            });
        }
        if bottom > STAFF_HEIGHT {
            boxes.push(InkBox {
                left: bar_x + left,
                right: bar_x + right,
                reach: bottom,
                above: false,
            });
        }
    }

    /// The boxes of staff `staff`.
    fn boxes(&self, staff: usize) -> &[InkBox] {
        self.boxes.get(staff).map_or(&[][..], Vec::as_slice)
    }

    /// The range of copied items of bar `bar` (index in the row) and staff `staff`; empty when
    /// nothing was recorded.
    fn copied(&self, bar: usize, staff: usize) -> Range<usize> {
        self.copied
            .get(bar * self.staves + staff)
            .cloned()
            .unwrap_or(0..0)
    }
}

/// How the staves of a row are linked to their neighbours (F2.20a2b2): which belong to one
/// instrument, where the barlines run through, and the row's instrument groups (ADR-0058). Built
/// once per row by `line` from the document; read by [`gaps`] (through `instrument`), by the
/// dynamics (the same) and by [`join`].
pub(crate) struct Links {
    /// `instrument[k]`: staves `k` and `k + 1` belong to one instrument (a piano's two staves).
    /// One entry fewer than the row's staves.
    pub(crate) instrument: Vec<bool>,
    /// `barlines[k]`: the barlines of staff `k` run on down to staff `k + 1`: the staves belong
    /// to one instrument (ADR-0056 R54), or both lie in one bracket whose barlines are joined
    /// (ADR-0058 GR3, choice H3). One entry fewer than the row's staves.
    pub(crate) barlines: Vec<bool>,
    /// The groups with at least one staff in the row, as ranges of the row's staves: brackets
    /// and sub-brackets in the document's order (by ID).
    pub(crate) groups: Vec<Span>,
}

/// One instrument group as a range of a row's staves (F2.20a2b2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Span {
    /// The first staff of the group's first track, as an index into the row's staves.
    pub(crate) first: usize,
    /// The last staff of the group's last track (`first` or more).
    pub(crate) last: usize,
    /// Whether the group is a bracket (else a sub-bracket).
    pub(crate) bracket: bool,
    /// Whether its barlines are joined (a bracket's choice, G2; `false` for a sub-bracket, which
    /// follows its bracket).
    pub(crate) barlines_joined: bool,
    /// The group's ID, the target of what draws it (selecting a bracket will select its group).
    pub(crate) target: Option<NonZeroU64>,
}

impl Links {
    /// The links of a row from the track position of each of its staves (`tracks[k]`: where the
    /// track of staff `k` stands in the score, `None` for a staff the document does not know)
    /// and the groups, each as the positions of its first and last track and a [`Span`] whose
    /// kind and target are the group's (its `first` and `last` are filled in here). The staves
    /// come in score order, as every caller passes them: a group then covers a contiguous range
    /// of them.
    /// O(staves × groups): a handful of groups.
    pub(crate) fn new(tracks: &[Option<usize>], groups: &[(usize, usize, Span)]) -> Self {
        // Neighbours of one track: one instrument (a track plays exactly one).
        let instrument: Vec<bool> = tracks
            .windows(2)
            .map(|pair| match pair {
                [Some(a), Some(b)] => a == b,
                _ => false,
            })
            .collect();
        let mut barlines = instrument.clone();
        let mut spans = Vec::with_capacity(groups.len());
        for &(first_track, last_track, kind) in groups {
            // The row's staves whose track lies in the group: the first and the last of them.
            let inside =
                |p: &Option<usize>| p.is_some_and(|p| (first_track..=last_track).contains(&p));
            let (Some(first), Some(last)) = (
                tracks.iter().position(inside),
                tracks.iter().rposition(inside),
            ) else {
                // None of the group's tracks is in the row.
                continue;
            };
            let span = Span {
                first,
                last,
                ..kind
            };
            if span.bracket && span.barlines_joined {
                // Through every staff of the bracket: the barlines below `first` … `last − 1`.
                if let Some(run) = barlines.get_mut(first..last) {
                    run.fill(true);
                }
            }
            spans.push(span);
        }
        Self {
            instrument,
            barlines,
            groups: spans,
        }
    }

    /// The left edge of the outermost column of brackets and sub-brackets the row uses, staff
    /// spaces from its start (negative), or 0 without any: where a grouped instrument's brace
    /// stands left of (G5). O(groups).
    fn outermost(&self) -> f32 {
        if self.groups.iter().any(|g| !g.bracket) {
            SUB_BRACKET_LEFT
        } else if self.groups.iter().any(|g| g.bracket) {
            BRACKET_LEFT
        } else {
            0.0
        }
    }

    /// The left edge of everything that stands left of the row: the brackets, the sub-brackets and
    /// the braces, each brace counted [`BRACE_ROOM`] wide (its real width follows from its height,
    /// known only once the row is placed). 0 or negative, staff spaces. The names of the
    /// instruments stand left of it (F2.22e3a). O(staves × groups).
    pub(crate) fn left_edge(&self) -> f32 {
        let outermost = self.outermost();
        self.instrument
            .iter()
            .enumerate()
            .filter(|(_, joined)| **joined)
            .map(|(k, _)| {
                // Any two neighbouring staves of an instrument lie in a bracket exactly when the
                // whole instrument does: a group covers whole tracks.
                let right = if self.in_bracket(k, k + 1) {
                    outermost
                } else {
                    0.0
                };
                right - BRACE_GAP - BRACE_ROOM
            })
            .fold(outermost, f32::min)
    }

    /// Whether a bracket of the row covers staves `first..=last`.
    fn in_bracket(&self, first: usize, last: usize) -> bool {
        self.groups
            .iter()
            .any(|g| g.bracket && g.first <= first && last <= g.last)
    }
}

/// Joins what crosses the space between staves, now that `gaps` (from [`gaps`], possibly widened
/// by the dynamics between a piano's staves) are known, and draws what stands left of the row in
/// its first bar (F2.20a2a2, F2.20a2b2):
/// - the barlines run on down where `links.barlines` says (an instrument's staves, a bracket
///   with joined barlines);
/// - the line at the row's start through every staff (E2);
/// - each bracket, left of that line ([`BRACKET_GAP`]), and each sub-bracket left of the
///   brackets ([`SUB_BRACKET_GAP`]): Dorico's order, owner's choice H1;
/// - the brace of each instrument with several staves: [`BRACE_GAP`] left of the start line, or,
///   when the instrument lies in a bracket, [`BRACE_GAP`] left of the outermost column of
///   brackets and sub-brackets of the row (owner's choice G5 = A: brackets stay against the
///   staves, every one of the system at the same x, and the brace moves out).
///
/// Each line that crosses a space between staves is stored in the upper staff's list (see the
/// module docs). O(items of the linked staves + staves × groups).
pub(crate) fn join(out: &mut [PlacedBar], gaps: &[f32], links: &Links) {
    // Through linked staves: every barline of the upper staff (they run from its top line to its
    // bottom line) goes on down to the next staff's top line.
    for bar in out.iter_mut() {
        for (k, gap) in gaps.iter().enumerate() {
            if !links.barlines.get(k).copied().unwrap_or(false) {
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
    // The line at the row's start through every staff (E2), centred on x = its half thickness so
    // that its left edge is the staves' left edge: one piece per staff, down to the next staff's
    // top line, the last one down to its own bottom line. (Before F2.20a2b2 the last staff had no
    // piece, so the line stopped at its top line: seen on the screenshot.) A row of one staff has
    // none (Gould: a single staff starts without a systemic line).
    if !gaps.is_empty() {
        let half = ItemKind::ThinBarline.thickness() / 2.0;
        for k in 0..=gaps.len() {
            let gap = gaps.get(k).copied().unwrap_or(0.0);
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
    }
    // The columns left of the start line, right to left (H1): brackets, then sub-brackets. Each
    // is the left edge of its thick or thin line, staff spaces (negative: left of the staves).
    for group in &links.groups {
        if group.bracket {
            draw_bracket(first, gaps, *group, BRACKET_LEFT);
        } else {
            draw_sub_bracket(first, gaps, *group, SUB_BRACKET_LEFT);
        }
    }
    // The outermost column the row uses: where a grouped instrument's brace stands left of (G5).
    let outermost = links.outermost();
    // A brace for each run of an instrument's staves (E1): from the top line of its first staff
    // to the bottom line of its last.
    let mut k = 0;
    while k < gaps.len() {
        if !links.instrument.get(k).copied().unwrap_or(false) {
            k += 1;
            continue;
        }
        let start = k;
        let mut height = STAFF_HEIGHT;
        while k < gaps.len() && links.instrument.get(k).copied().unwrap_or(false) {
            height += gaps.get(k).copied().unwrap_or(0.0) + STAFF_HEIGHT;
            k += 1;
        }
        // `k` is now the instrument's last staff.
        let right = if links.in_bracket(start, k) {
            outermost
        } else {
            0.0
        };
        let scale = Item::brace_scale(height);
        let width = Glyph::Brace.metrics().bbox.ne.x * scale;
        if let Some(items) = first.staff_mut(start) {
            items.push(Item::brace(right - BRACE_GAP - width, 0.0, height, None));
        }
    }
}

/// Pushes one vertical line of `kind` through the staves of `group`, its centre at `x`, one piece
/// per staff (in that staff's list, from its top line down to the next staff's, the last one to
/// its own bottom line), reaching `overhang` beyond the first top line and the last bottom line.
/// O(staves of the group).
fn group_line(first: &mut PlacedBar, gaps: &[f32], group: Span, line: (ItemKind, f32, f32)) {
    let (kind, x, overhang) = line;
    for k in group.first..=group.last {
        let top = if k == group.first { -overhang } else { 0.0 };
        let bottom = if k < group.last {
            STAFF_HEIGHT + gaps.get(k).copied().unwrap_or(0.0)
        } else {
            STAFF_HEIGHT + overhang
        };
        if let Some(items) = first.staff_mut(k) {
            items.push(Item::line(kind, x, top, bottom - top, group.target));
        }
    }
}

/// Draws a bracket (F2.20a2b2, choice H2) whose thick line's left edge is at `left`: the line
/// from the top line of its first staff to the bottom line of its last, Bravura's bracket
/// thickness, and its two ends, [`Glyph::BracketTop`] and [`Glyph::BracketBottom`], whose
/// baselines lie across the line's ends (the glyphs are drawn for that: their ink at the
/// baseline is exactly the 0.5 staff space of the line), so each hook curls away from the staves
/// over the start of the row. O(staves of the group).
fn draw_bracket(first: &mut PlacedBar, gaps: &[f32], group: Span, left: f32) {
    let thickness = ItemKind::Bracket.thickness();
    group_line(
        first,
        gaps,
        group,
        (ItemKind::Bracket, left + thickness / 2.0, 0.0),
    );
    if let Some(items) = first.staff_mut(group.first) {
        items.push(Item::glyph(Glyph::BracketTop, left, 0.0, group.target));
    }
    if let Some(items) = first.staff_mut(group.last) {
        items.push(Item::glyph(
            Glyph::BracketBottom,
            left,
            STAFF_HEIGHT,
            group.target,
        ));
    }
}

/// Draws a sub-bracket (F2.20a2b2, choices H1–H2) whose thin line's left edge is at `left`: the
/// line from the top line of its first staff to the bottom line of its last, and at each end a
/// square hook of the same thickness running right to the line at the start of the row (x = 0),
/// across the bracket (Dorico's default). The vertical line reaches half its thickness beyond
/// both hooks, so the corners are square. O(staves of the group).
fn draw_sub_bracket(first: &mut PlacedBar, gaps: &[f32], group: Span, left: f32) {
    let thickness = ItemKind::SubBracket.thickness();
    group_line(
        first,
        gaps,
        group,
        (
            ItemKind::SubBracket,
            left + thickness / 2.0,
            thickness / 2.0,
        ),
    );
    for (staff, y) in [(group.first, 0.0), (group.last, STAFF_HEIGHT)] {
        if let Some(items) = first.staff_mut(staff) {
            items.push(Item::line(
                ItemKind::SubBracketHook,
                left,
                y,
                -left,
                group.target,
            ));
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

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    /// The extent [`estimate`] must give, found the long way: both profiles of every staff built
    /// in full and compared column by column, as [`gaps`] does for a placed row (and as `estimate`
    /// did until F2.22e3a). Slow and plain on purpose: it is the oracle.
    fn by_columns(cells: &CellInk, columns: usize, joined: &[bool]) -> (f32, f32) {
        let mut previous = vec![STAFF_HEIGHT; columns];
        let (mut extent, mut top) = ((0.0_f32, 0.0_f32), 0.0_f32);
        for staff in 0..cells.staves {
            let (mut above, mut below) = (vec![0.0_f32; columns], vec![STAFF_HEIGHT; columns]);
            fill_boxes(cells, staff, (&mut above, &mut below));
            if staff > 0 {
                let need = previous
                    .iter()
                    .zip(&above)
                    .map(|(low, high)| (low - STAFF_HEIGHT) - high + INK_MARGIN)
                    .fold(0.0_f32, f32::max);
                let least = if joined.get(staff - 1).copied().unwrap_or(false) {
                    MIN_INSIDE_INSTRUMENT
                } else {
                    MIN_BETWEEN_INSTRUMENTS
                };
                top += STAFF_HEIGHT + need.max(least);
            }
            extent.0 = above.iter().fold(extent.0, |e, a| e.min(top + a));
            extent.1 = below.iter().fold(extent.1, |e, b| e.max(top + b));
            previous = below;
        }
        extent
    }

    proptest! {
        /// Reading the boxes gives exactly (to the bit) what comparing every column gives, for any
        /// boxes: overlapping, past the row's right edge, or none on a staff.
        #[test]
        fn the_estimate_is_the_one_by_columns(
            staves in prop::collection::vec(
                prop::collection::vec((0.0_f32..70.0, 0.0_f32..9.0, 0.0_f32..12.0, any::<bool>()), 0..12),
                0..6,
            ),
            joined in prop::collection::vec(any::<bool>(), 5),
        ) {
            /// The row's width, staff spaces; some boxes lie past it.
            const WIDTH: f32 = 60.0;
            /// Its profile columns: four per staff space, and the last edge.
            const COLUMNS: usize = 241;
            let mut cells = CellInk::new(staves.len(), 0);
            for (boxes, staff) in cells.boxes.iter_mut().zip(&staves) {
                boxes.extend(staff.iter().map(|&(left, wide, out, above)| InkBox {
                    left,
                    right: left + wide,
                    reach: if above { -out } else { STAFF_HEIGHT + out },
                    above,
                }));
            }
            let (high, low) = estimate(&cells, WIDTH, &joined);
            let (wanted_high, wanted_low) = by_columns(&cells, COLUMNS, &joined);
            prop_assert_eq!(high.to_bits(), wanted_high.to_bits());
            prop_assert_eq!(low.to_bits(), wanted_low.to_bits());
        }
    }
}
