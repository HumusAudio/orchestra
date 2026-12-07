// SPDX-License-Identifier: GPL-3.0-or-later

//! # Ottava lines, drawn in the row once every bar is placed (step F2.19c2b)
//!
//! An ottava line (ADR-0024 §14) runs from one point of a staff to a later one and says that the
//! notes under it sound its octaves away from where they are written. The cell already wrote
//! those notes in their place (`cell`, `ottava_stretches`); what is left is the line itself: its
//! sign, its dashes and its hook. Like the dynamics it is read from the model once per row and
//! drawn after everything else of the row, so the cells keep nothing for it.
//!
//! ## The rules (owner's choices P1–P6, ADR-0056 precision "Ottava lines")
//! - **Signs (P1).** 8va, 15ma, 22ma above the staff; 8vb, 15mb, 22mb below it (MuseScore's
//!   defaults: Bravura's `ottavaAlta`, `ottavaBassaVb`…). Where a line goes on in a new row, the
//!   number alone between parentheses, "(8)" (P5, Dorico's and Gould's way).
//! - **Side (P2).** Above the staff for the "alta" kinds, below for the "bassa" ones.
//! - **Height (P3).** Outside **everything** of its staff under its whole extent (noteheads,
//!   ledger lines, stems, beams, marks, ties, slurs, and the dynamics and hairpins below the
//!   staff, as LilyPond does), at least [`STAFF_GAP`] from the staff and [`PADDING`] from that ink;
//!   one height for the whole stretch of the line in the row.
//! - **Ends (P4).** The sign starts at the left edge of the first notehead under the line, grace
//!   notes included (or of the place where a notehead would stand). The dashes run from [`SIGN_GAP`] after the sign to
//!   the right edge of the **last notehead** under the line, where a vertical **hook** of
//!   [`HOOK`] turns towards the staff. A line too short for dashes keeps its hook just after its
//!   sign.
//! - **Rows (P5).** A line going past the row's end stops `ROW_GAP` before it, without a hook;
//!   the next row starts it again after its prefix with "(8)".
//! - **Dashes (P6).** [`DASH`] long every [`DASH_PERIOD`], Bravura's octave line thickness, the line
//!   at half the height of the sign's number.
//!
//! All distances are in staff spaces and provisional, to be tuned by eye on the continuous view.
//!
//! ## Items
//! One glyph item per glyph of the sign, one [`ItemKind::OttavaDash`] per dash (our drawing layer
//! has no dashed stroke: one item per dash keeps the pattern regular across barlines and rows) and
//! one [`ItemKind::OttavaHook`]. Each goes to the bar of the row holding its x, bar-local; a dash
//! across a barline stays whole in the bar where it starts.
//!
//! ## Cost
//! Nothing at all for a row whose instruments have no ottava lines (the usual row). Otherwise,
//! per staff: O(log n + k) to find the k lines reaching the row among the instrument's n (sorted
//! by start, a binary search for the row's end), O(i) over the row's items once to collect the
//! ink of the staves holding lines, and per line O(c) over the columns it covers to find its last
//! notehead, plus one item per staff space of line.

use std::num::NonZeroU64;

use orchestra_core_model::{BarId, Document, Instrument, Ottava, OttavaKind, StaffId};
use orchestra_core_time::{BarIndex, Duration};

use crate::dynamics::{Key, Row, Spot};
use crate::item::{Item, ItemKind, Shape};
use crate::line::PlacedBar;
use crate::smufl::{ENGRAVING_DEFAULTS, Glyph};

/// The least distance between the staff (its top line for a line above, its bottom line below)
/// and the nearest ink of an ottava line, staff spaces. Provisional, as the dynamics'.
pub const STAFF_GAP: f32 = 1.0;

/// The least distance between an ottava line's ink and anything of its staff on its side, staff
/// spaces. Provisional.
pub const PADDING: f32 = 0.5;

/// The gap between the sign and the first dash, staff spaces. Provisional (P6).
pub const SIGN_GAP: f32 = 0.25;

/// The length of a dash, staff spaces. Provisional (P6).
pub const DASH: f32 = 0.5;

/// From the start of one dash to the start of the next, staff spaces: a dash and a gap of the same
/// length. Provisional (P6).
pub const DASH_PERIOD: f32 = 1.0;

/// The length of the hook at a line's end, towards the staff, staff spaces. Provisional (P4).
pub const HOOK: f32 = 1.0;

/// How far a line entering or leaving a row stops from the row's prefix or end, staff spaces (as
/// a hairpin's).
const ROW_GAP: f32 = 0.3;

/// The bottom y of a staff's bottom line, from the staff's top line, staff spaces.
const STAFF_BOTTOM: f32 = 4.0;

/// The glyphs of a line's sign at its start (P1).
const fn sign(kind: OttavaKind) -> &'static [Glyph] {
    match kind {
        OttavaKind::OttavaAlta => &[Glyph::OttavaAlta],
        OttavaKind::OttavaBassa => &[Glyph::OttavaBassaVb],
        OttavaKind::QuindicesimaAlta => &[Glyph::QuindicesimaAlta],
        OttavaKind::QuindicesimaBassa => &[Glyph::QuindicesimaBassaMb],
        OttavaKind::VentiduesimaAlta => &[Glyph::VentiduesimaAlta],
        OttavaKind::VentiduesimaBassa => &[Glyph::VentiduesimaBassaMb],
    }
}

/// The glyphs of a line's sign where it goes on in a new row: its number between parentheses
/// (P5).
const fn continued(kind: OttavaKind) -> &'static [Glyph] {
    match kind {
        OttavaKind::OttavaAlta | OttavaKind::OttavaBassa => &[
            Glyph::OctaveParensLeft,
            Glyph::Ottava,
            Glyph::OctaveParensRight,
        ],
        OttavaKind::QuindicesimaAlta | OttavaKind::QuindicesimaBassa => &[
            Glyph::OctaveParensLeft,
            Glyph::Quindicesima,
            Glyph::OctaveParensRight,
        ],
        OttavaKind::VentiduesimaAlta | OttavaKind::VentiduesimaBassa => &[
            Glyph::OctaveParensLeft,
            Glyph::Ventiduesima,
            Glyph::OctaveParensRight,
        ],
    }
}

/// The number glyph of a kind, whose height sets where the dashed line runs: half way up it.
const fn number(kind: OttavaKind) -> Glyph {
    match kind {
        OttavaKind::OttavaAlta | OttavaKind::OttavaBassa => Glyph::Ottava,
        OttavaKind::QuindicesimaAlta | OttavaKind::QuindicesimaBassa => Glyph::Quindicesima,
        OttavaKind::VentiduesimaAlta | OttavaKind::VentiduesimaBassa => Glyph::Ventiduesima,
    }
}

/// One line of one staff, laid out horizontally in the row and waiting for its height.
struct Laid {
    /// The staff's index in the row.
    staff: usize,
    /// Above the staff (an "alta" kind).
    above: bool,
    /// The sign's glyphs and their origins' x, row coordinates.
    glyphs: Vec<(Glyph, f32)>,
    /// Where the glyphs' baseline is below the dashed line, staff spaces (positive: below).
    baseline: f32,
    /// The sign's ink above and below the dashed line (negative above), staff spaces.
    sign_ink: (f32, f32),
    /// Where the dashes start and end, row coordinates (`end ≤ start`: no dashes).
    dashes: (f32, f32),
    /// The hook's x, if the line ends in this row.
    hook: Option<f32>,
    /// The whole extent, left to right, row coordinates.
    span: (f32, f32),
    /// The model object, for selection.
    target: Option<NonZeroU64>,
}

/// Draws the ottava lines of the row's staves into the row (`out`, with `spots` the same bars as
/// the row placed them, and `force` the row's spacing force). Called last, after the dynamics, so
/// that a line below the staff stands outside them (P3). Each line goes into its staff's items, in
/// its staff's coordinates (F2.20a2a1).
pub(crate) fn draw_row(
    doc: &Document,
    staves: &[StaffId],
    spots: &[Spot<'_>],
    force: f32,
    out: &mut [PlacedBar],
) {
    // The usual row: no instrument of its staves has a line. Checked before anything else.
    let has_lines = staves.iter().any(|staff| {
        doc.staff(*staff)
            .is_some_and(|(instrument, _)| instrument.ottavas().iter().any(|o| o.staff() == *staff))
    });
    if !has_lines {
        return;
    }
    let mut laid: Vec<Laid> = Vec::new();
    {
        let Some(row) = Row::new(doc, spots, force, out) else {
            return;
        };
        for (s, staff) in staves.iter().enumerate() {
            let Some((instrument, _)) = doc.staff(*staff) else {
                continue;
            };
            for line in lines_reaching(doc, instrument, *staff, (row.first, row.last)) {
                if let Some(l) = lay_out(&row, s, line) {
                    laid.push(l);
                }
            }
        }
    }
    if laid.is_empty() {
        return;
    }
    let ink = staff_ink(out, staves.len(), &laid);
    let mut drawn: Vec<(usize, Item)> = Vec::new();
    for line in &laid {
        let obstacles = ink.get(line.staff).map_or(&[][..], Vec::as_slice);
        // In the staff's own coordinates: its top line at y = 0.
        let y = height(line, 0.0, obstacles);
        drawn.clear();
        emit(out, line, y, &mut drawn);
        for &(bar, item) in &drawn {
            if let Some(b) = out.get_mut(bar) {
                let moved = item.moved(-b.x, 0.0);
                if let Some(items) = b.staff_mut(line.staff) {
                    items.push(moved);
                }
            }
        }
    }
}

/// The lines of `staff` that reach the bars `first..=last` (by index): started at or before the
/// last bar and ending after the first bar's start. O(log n + k): a binary search for the lines
/// starting after the row (the list is sorted by start), then the lines before it, walked back and
/// stopped at the first line of this staff that ends before the row (lines of one staff never
/// overlap, so earlier ones end even earlier). In score order.
fn lines_reaching<'a>(
    doc: &Document,
    instrument: &'a Instrument,
    staff: StaffId,
    rows: (u32, u32),
) -> Vec<&'a Ottava> {
    let (first, last) = rows;
    let index = |id: BarId| doc.bars().index_of(id).map_or(u32::MAX, BarIndex::get);
    let lines = instrument.ottavas();
    let until = lines.partition_point(|o| index(o.start().bar) <= last);
    let mut found = Vec::new();
    for line in lines.iter().take(until).rev() {
        if line.staff() != staff {
            continue;
        }
        if (index(line.end().bar), line.end().offset) <= (first, Duration::ZERO) {
            break;
        }
        found.push(line);
    }
    found.reverse();
    found
}

/// Lays `line` of the row's staff `s` out horizontally: its sign, its dashes and its hook, with
/// the row's notes (P4, P5). `None` for a line the row cannot place (a bar missing).
fn lay_out(row: &Row<'_, '_>, s: usize, line: &Ottava) -> Option<Laid> {
    let doc = row.doc;
    let key = |bar: BarId, offset: Duration| -> Option<Key> {
        Some((doc.bars().index_of(bar)?.get(), offset))
    };
    let start = key(line.start().bar, line.start().offset)?;
    let end = key(line.end().bar, line.end().offset)?;
    let kind = line.kind();
    let above = kind.octaves() > 0;
    let starts_here = start.0 >= row.first;
    // Where the sign starts: at its first notehead, or after the row's prefix when continued.
    let (glyphs, x0) = if starts_here {
        // The graces at the start are under the line too: the sign starts at the first of them.
        let (left, _) = row.heads_with(s, start, true)?;
        (sign(kind), left)
    } else {
        let bar = row.out.first()?;
        (continued(kind), bar.x + bar.prefix_end + ROW_GAP)
    };
    let mut origins = Vec::with_capacity(glyphs.len());
    let mut pen = x0;
    let (mut top, mut bottom) = (f32::MAX, f32::MIN);
    for glyph in glyphs {
        let b = glyph.metrics().bbox;
        // The first glyph's ink starts at x0, not its origin.
        if origins.is_empty() {
            pen -= b.sw.x;
        }
        origins.push((*glyph, pen));
        top = top.min(-b.ne.y);
        bottom = bottom.max(-b.sw.y);
        pen += glyph.metrics().advance;
    }
    let sign_right = origins
        .last()
        .map_or(x0, |(g, x)| x + g.metrics().bbox.ne.x);
    // The dashed line runs half way up the number: the baseline is that far below it.
    let baseline = number(kind).metrics().bbox.ne.y / 2.0;
    let sign_ink = (top + baseline, bottom + baseline);
    // The end: the last notehead under the line in this row, or the row's end.
    let ends_here = end.0 <= row.last;
    let (dash_end, hook) = if ends_here {
        let right = last_head_right(row, s, (start, end)).unwrap_or(sign_right + SIGN_GAP);
        let x = right.max(sign_right + SIGN_GAP);
        (x, Some(x))
    } else {
        let bar = row.out.last()?;
        (bar.x + bar.width - ROW_GAP, None)
    };
    let dash_start = sign_right + SIGN_GAP;
    Some(Laid {
        staff: s,
        above,
        glyphs: origins,
        baseline,
        sign_ink,
        dashes: (dash_start, dash_end),
        hook,
        span: (x0, dash_end.max(sign_right)),
        target: NonZeroU64::new(line.id().get()),
    })
}

/// The right edge of the last notehead (or rest) of staff `s` under the line `(start, end)` in
/// the row: the last column of the staff starting at or after the line's start (in its bar) and
/// before its end. `None` when the row shows no column under the line. O(c) over the columns of
/// the bars walked back from the line's end.
fn last_head_right(row: &Row<'_, '_>, s: usize, line: (Key, Key)) -> Option<f32> {
    let (start, end) = line;
    // The last bar holding part of the line: the end's bar, or the one before when the line ends
    // at a barline.
    let last_bar = if end.1 == Duration::ZERO {
        end.0.checked_sub(1)?
    } else {
        end.0
    };
    let mut bar = last_bar.min(row.last);
    loop {
        let pos = row.position(bar)?;
        let cell = row.spots.get(pos)?.input.cells.get(s)?;
        let found = cell.columns.iter().rev().find(|c| {
            let after_start = bar > start.0 || c.offset >= start.1;
            let before_end = bar < end.0 || c.offset < end.1;
            after_start && before_end
        });
        if let Some(column) = found {
            return row.heads(s, (bar, column.offset)).map(|(_, right)| right);
        }
        if bar <= start.0.max(row.first) {
            return None;
        }
        bar -= 1;
    }
}

/// The ink of the `staves` staves of the row that hold lines: for each, every item's (left, right,
/// top, bottom), x in row coordinates and y in the staff's own. Staff lines and barlines are left
/// out (the staff gap clears them). A slur counts with its curve (its ends' box, and its peak).
/// O(i) for the i items of the staves holding lines: each staff keeps its own items (F2.20a2a1).
fn staff_ink(out: &[PlacedBar], staves: usize, laid: &[Laid]) -> Vec<Vec<(f32, f32, f32, f32)>> {
    let mut ink: Vec<Vec<(f32, f32, f32, f32)>> = vec![Vec::new(); staves];
    let wanted = |k: usize| laid.iter().any(|l| l.staff == k);
    for bar in out {
        let dx = bar.x;
        for (k, list) in ink.iter_mut().enumerate() {
            if wanted(k) {
                staff_ink_of(bar.staff(k), dx, list);
            }
        }
    }
    ink
}

/// Appends to `list` the ink of one staff's items in one bar (`items`, bar-local; `dx` the bar's x
/// in the row): see [`staff_ink`]. O(items).
fn staff_ink_of(items: &[Item], dx: f32, list: &mut Vec<(f32, f32, f32, f32)>) {
    {
        let mut previous: Option<(f32, f32, f32, f32)> = None;
        for item in items {
            match item.kind() {
                ItemKind::StaffLine | ItemKind::ThinBarline | ItemKind::ThickBarline => {}
                // A slur's peak widens the slur before it to its middle's height.
                ItemKind::SlurPeak => {
                    if let Some((l, r, t, b)) = previous.take() {
                        let y = item.y();
                        let half = ENGRAVING_DEFAULTS.slur_midpoint_thickness / 2.0;
                        list.push((l, r, t.min(y - half), b.max(y + half)));
                    }
                }
                kind => {
                    let (left, top, right, bottom) = item.bounds();
                    let entry = (left + dx, right + dx, top, bottom);
                    if matches!(kind, ItemKind::SlurAbove | ItemKind::SlurBelow)
                        && matches!(item.shape(), Shape::Slur { .. })
                    {
                        // Kept until its peak: the two together are the slur's ink.
                        previous = Some(entry);
                        continue;
                    }
                    list.push(entry);
                }
            }
        }
    }
}

/// The y of the dashed line of `line` (row coordinates, y down), clear of its staff (top line at
/// `staff_top`) by [`STAFF_GAP`] and of the ink under its whole extent by [`PADDING`]: the lowest
/// such line above the staff, or the highest below it. O(o) over the staff's obstacles.
fn height(line: &Laid, staff_top: f32, obstacles: &[(f32, f32, f32, f32)]) -> f32 {
    let (left, right) = line.span;
    let under = obstacles
        .iter()
        .filter(|(l, r, _, _)| *r > left && *l < right);
    if line.above {
        // What reaches below the dashed line: the sign's bottom, and the hook going down.
        let depth = line
            .sign_ink
            .1
            .max(if line.hook.is_some() { HOOK } else { 0.0 });
        let highest = under.fold(staff_top - STAFF_GAP + PADDING, |m, (_, _, t, _)| m.min(*t));
        (highest - PADDING).min(staff_top - STAFF_GAP) - depth
    } else {
        // What reaches above it: the sign's top, and the hook going up.
        let reach = (-line.sign_ink.0).max(if line.hook.is_some() { HOOK } else { 0.0 });
        let bottom = staff_top + STAFF_BOTTOM;
        let lowest = under.fold(bottom + STAFF_GAP - PADDING, |m, (_, _, _, b)| m.max(*b));
        (lowest + PADDING).max(bottom + STAFF_GAP) + reach
    }
}

/// Pushes the items of `line` with its dashed line at `y` (row coordinates): the sign's glyphs,
/// one item per dash, and the hook. Each item goes to the bar holding its x.
fn emit(out: &[PlacedBar], line: &Laid, y: f32, drawn: &mut Vec<(usize, Item)>) {
    let bar_at = |x: f32| {
        out.iter()
            .rposition(|b| b.x <= x)
            .unwrap_or(0)
            .min(out.len().saturating_sub(1))
    };
    for (glyph, x) in &line.glyphs {
        drawn.push((
            bar_at(*x),
            Item::glyph(*glyph, *x, y + line.baseline, line.target),
        ));
    }
    let (start, end) = line.dashes;
    let mut x = start;
    // At most one dash per DASH_PERIOD: bounded however long the line (a guard against a
    // malformed span, never reached by a real row).
    let mut left = 4096_u32;
    while x < end && left > 0 {
        let length = DASH.min(end - x);
        drawn.push((
            bar_at(x),
            Item::line(ItemKind::OttavaDash, x, y, length, line.target),
        ));
        x += DASH_PERIOD;
        left -= 1;
    }
    if let Some(hx) = line.hook {
        // Towards the staff: down from the line above it, up to the line below it (the item is
        // always drawn downwards, so a hook below starts HOOK above the line).
        let top = if line.above { y } else { y - HOOK };
        drawn.push((
            bar_at(hx),
            Item::line(ItemKind::OttavaHook, hx, top, HOOK, line.target),
        ));
    }
}
