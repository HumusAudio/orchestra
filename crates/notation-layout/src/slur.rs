// SPDX-License-Identifier: GPL-3.0-or-later

//! # Slurs, drawn in the row once every bar is placed (step F2.19b2)
//!
//! A slur joins two events of one instrument and arches over everything between them, so it is
//! drawn by the row (S4) when its bars are placed. The slurs are read from the model once per row
//! (each instrument's list): the cells keep nothing for them, so a slur costs no memory per cell.
//!
//! ## The rules (owner's choices, ADR-0056 precision "Slurs")
//! - **Side** (`Auto`, Gould): on the noteheads' side when every stem under the slur points the
//!   same way (below up stems, above down stems), above when they are mixed or there is none.
//!   `Above` and `Below` choose by hand.
//! - **Ends.** An end on its note's notehead side starts at the notehead's centre, beyond its
//!   edge; on its stem side, at the stem's tip; [`SLUR_GAP`] away in both cases.
//! - **Height.** At least the default curve of its length ([`slur_height`], LilyPond's rule for
//!   slurs), and as high as needed for its centre line to clear every item of its staff between
//!   its ends (noteheads, stems, beams, marks, ties) by [`SLUR_PADDING`]; beyond
//!   [`MAX_HEIGHT`] the ends move out instead, so the curve stays a curve.
//! - **Rows** (Gould): a slur whose end is in a later row runs to the row's end, and the row
//!   holding its end starts with the rest of it after its prefix. A slur crossing a whole row is not
//!   drawn yet (a known limit, rare in a continuous view of whole bars).
//!
//! A slur is two items (owner's choice): its ends (`Item::slur`) and its peak, the middle of its
//! centre line, from which `ui` reads its height. The distances are provisional.
//!
//! ## The geometry
//! The curve is a cubic Bézier whose inner control points stand a third and two thirds along,
//! raised by 4/3 of its height `h`; its centre line then stands `4·h·u·(1 − u)` above the chord
//! between its ends at the fraction `u` of its length, exactly. So the height that clears an
//! obstacle reaching `d` above the chord at `u` is `d / (4·u·(1 − u))`.
//!
//! ## Cost
//! O(s × i) for s slurs and the i items of the bars each one spans: a few hundred operations per
//! slur. Nothing is done for a row whose instruments have no slurs.

use std::num::NonZeroU64;

use orchestra_core_model::{Document, EventId, Instrument, Slur, SlurPlacement, StaffId};
use orchestra_core_time::BarIndex;

use crate::drawn::DrawnIndex;
use crate::item::{Item, ItemKind, Shape};
use crate::line::PlacedBar;
use crate::smufl::ENGRAVING_DEFAULTS;

/// The gap between a slur's end and its notehead or stem tip, staff spaces. Provisional.
pub const SLUR_GAP: f32 = 0.3;

/// The clearance between a slur's centre line and what it arches over, staff spaces (with half
/// its middle thickness added). Provisional.
pub const SLUR_PADDING: f32 = 0.35;

/// The highest a slur's curve may rise above the line between its ends before the ends move out
/// instead, staff spaces. Provisional.
pub const MAX_HEIGHT: f32 = 2.5;

/// How far a slur entering or leaving a row stops from the row's prefix or end, staff spaces.
const ROW_GAP: f32 = 0.3;

/// The default height of a slur, staff spaces, from its length: LilyPond's rule for slurs, as for
/// ties (`item::tie_height`) but with its slur values, `height-limit` 2.0 and `ratio` 0.25.
#[must_use]
pub fn slur_height(length: f32) -> f32 {
    const LIMIT: f32 = 2.0;
    const RATIO: f32 = 0.25;
    let k = std::f32::consts::FRAC_PI_2 * RATIO / LIMIT;
    LIMIT * std::f32::consts::FRAC_2_PI * (k * length.max(0.0)).atan()
}

/// One item of the row in row coordinates (its bar's x added).
#[derive(Clone, Copy)]
struct Placed {
    /// The item, moved into row coordinates.
    item: Item,
}

/// What an event contributes to its slur: its noteheads' extent, its stem, and the extent of all
/// its glyphs (marks, flags, dots), in row coordinates.
#[derive(Clone, Copy)]
struct Anchor {
    /// The noteheads' (or the rest's) box: left, top, right, bottom.
    heads: (f32, f32, f32, f32),
    /// The stem's x, top and bottom, if it has one.
    stem: Option<(f32, f32, f32)>,
    /// The highest and lowest ink of every glyph of the event (noteheads, marks, flags, dots): a
    /// slur's end stays outside its own note's marks (Gould: staccatos and tenutos inside the
    /// slur; found by eye on the continuous view).
    ink: (f32, f32),
}

impl Anchor {
    /// Whether the stem points up (its top above the noteheads' top).
    fn stem_up(&self) -> Option<bool> {
        self.stem.map(|(_, top, _)| top < self.heads.1 - 0.1)
    }

    /// Where a slur on the given side attaches: the stem's tip on the stem's side, else the
    /// noteheads' centre beyond their edge; [`SLUR_GAP`] away.
    fn end(&self, above: bool) -> (f32, f32) {
        let (left, top, right, bottom) = self.heads;
        let (ink_top, ink_bottom) = self.ink;
        match (self.stem, self.stem_up()) {
            (Some((x, stem_top, _)), Some(true)) if above => (x, stem_top.min(ink_top) - SLUR_GAP),
            (Some((x, _, stem_bottom)), Some(false)) if !above => {
                (x, stem_bottom.max(ink_bottom) + SLUR_GAP)
            }
            _ => {
                let x = f32::midpoint(left, right);
                if above {
                    (x, top.min(ink_top) - SLUR_GAP)
                } else {
                    (x, bottom.max(ink_bottom) + SLUR_GAP)
                }
            }
        }
    }
}

/// Draws every slur of the row's instruments that starts or ends in the row, into the bar where it
/// starts (or the first bar, for one coming in), on the staff of its first event and in that
/// staff's coordinates (F2.20a2a1).
///
/// # Which slurs (F2.20a4, D10 of F2.19c1)
/// With the engraver's index of drawn objects (`drawn`), only the slurs listed under the row's
/// bars are read: O(bars of the row + their slurs). Without it (a row placed outside an
/// [`crate::engraver::Engraver`]'s views: tests, the specimen), every slur of the row's
/// instruments is read and its two events looked up, O(slurs of the instruments), as before
/// F2.20a4: the two ways draw the same slurs in the same order (per instrument, by ID), which
/// the oracle checks.
pub(crate) fn draw_row(
    doc: &Document,
    drawn: Option<&DrawnIndex>,
    staves: &[StaffId],
    row: &mut [PlacedBar],
) {
    let mut instruments: Vec<&Instrument> = Vec::new();
    for staff in staves {
        if let Some((instrument, _)) = doc.staff(*staff)
            && !instruments.iter().any(|i| i.id() == instrument.id())
        {
            instruments.push(instrument);
        }
    }
    if instruments.iter().all(|i| i.slurs().is_empty()) {
        return;
    }
    let row_bars: Vec<orchestra_core_model::BarId> = row.iter().map(|b| b.bar).collect();
    let position = |event: EventId| -> Option<(Option<usize>, BarIndex, StaffId)> {
        let found = doc.event(event)?;
        let index = doc.bars().index_of(found.bar())?;
        let in_row = row_bars.iter().position(|b| *b == found.bar());
        Some((in_row, index, found.event().staff()))
    };
    // (bar in the row, staff in the row, the slur's two items).
    let mut curves: Vec<(usize, usize, [Item; 2])> = Vec::new();
    for instrument in &instruments {
        let all = instrument.slurs();
        // The slurs to read: from the index, those of the row's bars (looked up in the
        // instrument's list, sorted by ID: O(log s) each); otherwise all of them.
        let listed: Vec<&Slur> = match drawn {
            Some(index) => index
                .slurs_in(&row_bars, instrument.id())
                .iter()
                .filter_map(|id| {
                    let k = all.binary_search_by_key(id, Slur::id).ok()?;
                    all.get(k)
                })
                .collect(),
            None => all.iter().collect(),
        };
        for slur in listed {
            let (Some(start), Some(end)) = (position(slur.start()), position(slur.end())) else {
                continue;
            };
            let (start_in_row, end_in_row) = (start.0, end.0);
            if start_in_row.is_none() && end_in_row.is_none() {
                continue;
            }
            // The staff of the slur's first event among the row's staves: not in the row (an
            // instrument the row does not show), no slur.
            let Some(staff) = staves.iter().position(|s| *s == start.2) else {
                continue;
            };
            let first = start_in_row.unwrap_or(0);
            let last = end_in_row.unwrap_or(row.len().saturating_sub(1));
            let items = staff_items(row, first, last, staff);
            let anchor_of = |event: EventId| anchor(doc, event, &items);
            let (start_anchor, end_anchor) = (
                start_in_row.and_then(|_| anchor_of(slur.start())),
                end_in_row.and_then(|_| anchor_of(slur.end())),
            );
            let above = match slur.placement() {
                SlurPlacement::Above => true,
                SlurPlacement::Below => false,
                SlurPlacement::Auto => auto_above(doc, slur.start(), slur.end(), &items),
            };
            let row_start = row.first().map_or(0.0, |b| b.x + b.prefix_end) + ROW_GAP;
            let row_end = row.last().map_or(0.0, |b| b.x + b.width) - ROW_GAP;
            let p0 = start_anchor.map(|a| a.end(above));
            let p1 = end_anchor.map(|a| a.end(above));
            let (p0, p1) = match (p0, p1) {
                (Some(a), Some(b)) => (a, b),
                (Some(a), None) => (a, (row_end, a.1)),
                (None, Some(b)) => ((row_start, b.1), b),
                (None, None) => continue,
            };
            if p1.0 - p0.0 < 0.5 {
                continue;
            }
            let Some(bar) = row.get(first) else {
                continue;
            };
            let target = NonZeroU64::new(slur.id().get());
            let curve = shape(p0, p1, above, &items, target);
            curves.push((first, staff, curve.map(|i| i.moved(-bar.x, 0.0))));
        }
    }
    for (bar, staff, pair) in curves {
        if let Some(items) = row.get_mut(bar).and_then(|b| b.staff_mut(staff)) {
            items.extend(pair);
        }
    }
}

/// The items of staff `staff` in the bars `first..=last`, moved into row coordinates (x from the
/// row's start; y stays the staff's own). Staff lines, barlines and slur peaks are left out (a
/// slur crosses them freely). Each staff keeps its own items since F2.20a2a1, so no item has to
/// be sorted to a staff by its height any more.
fn staff_items(row: &[PlacedBar], first: usize, last: usize, staff: usize) -> Vec<Placed> {
    row.iter()
        .skip(first)
        .take(last.saturating_sub(first) + 1)
        .flat_map(|bar| {
            // Only the staff's own items are moved into row coordinates: moving every item of
            // every staff (it rounds two coordinates) was most of the row's cost on a full score
            // (F2.19c1).
            bar.staff(staff)
                .iter()
                .filter(|i| {
                    !matches!(
                        i.kind(),
                        ItemKind::StaffLine
                            | ItemKind::ThinBarline
                            | ItemKind::ThickBarline
                            | ItemKind::SlurPeak
                    )
                })
                .map(move |i| i.moved(bar.x, 0.0))
        })
        .map(|item| Placed { item })
        .collect()
}

/// The anchor of an event: its noteheads (items targeting its notes) or its rest, and its stem.
fn anchor(doc: &Document, event: EventId, items: &[Placed]) -> Option<Anchor> {
    let found = doc.event(event)?;
    let notes: Vec<u64> = found
        .event()
        .chord()
        .map(|c| c.notes().map(|n| n.id().get()).collect())
        .unwrap_or_default();
    let id = event.get();
    let mut heads: Option<(f32, f32, f32, f32)> = None;
    let mut stem = None;
    let mut ink = (f32::MAX, f32::MIN);
    for placed in items {
        let item = placed.item;
        let Some(target) = item.target().map(NonZeroU64::get) else {
            continue;
        };
        let is_glyph = matches!(item.shape(), Shape::Glyph(_));
        if is_glyph && (target == id || notes.contains(&target)) && item.scale() >= 1.0 {
            let (_, t, _, b) = item.bounds();
            ink = (ink.0.min(t), ink.1.max(b));
        }
        let is_head = notes.contains(&target) && matches!(item.shape(), Shape::Glyph(_));
        let is_rest = notes.is_empty() && target == id && matches!(item.shape(), Shape::Glyph(_));
        if (is_head || is_rest) && item.scale() >= 1.0 {
            let (l, t, r, b) = item.bounds();
            heads = Some(heads.map_or((l, t, r, b), |(hl, ht, hr, hb)| {
                (hl.min(l), ht.min(t), hr.max(r), hb.max(b))
            }));
        } else if target == id && item.kind() == ItemKind::Stem {
            let (_, top, _, bottom) = item.bounds();
            stem = Some((item.x(), top, bottom));
        }
    }
    heads.map(|heads| Anchor { heads, stem, ink })
}

/// `Auto`'s side (Gould): below when every stem between the slur's events (included) points up,
/// above otherwise (all down, mixed or none).
fn auto_above(doc: &Document, start: EventId, end: EventId, items: &[Placed]) -> bool {
    let range = |e: EventId| {
        doc.event(e)
            .and_then(|r| Some((doc.bars().index_of(r.bar())?, r.offset())))
    };
    let (Some(from), Some(to), Some(voice)) = (
        range(start),
        range(end),
        doc.event(start).map(|r| r.voice()),
    ) else {
        return true;
    };
    let Some((_, voice)) = doc.voice(voice) else {
        return true;
    };
    let mut ups = 0usize;
    let mut downs = 0usize;
    for b in from.0.get()..=to.0.get() {
        for placed in voice.events_at(BarIndex::new(b)) {
            let point = (BarIndex::new(b), placed.offset());
            if point < from || point > to || placed.event().grace().is_some() {
                continue;
            }
            if let Some(a) = anchor(doc, placed.event().id(), items)
                && let Some(up) = a.stem_up()
            {
                if up {
                    ups += 1;
                } else {
                    downs += 1;
                }
            }
        }
    }
    !(ups > 0 && downs == 0)
}

/// The slur from `p0` to `p1` (row coordinates) on its side, high enough to clear `items` between
/// its ends (see the module docs): its two items, targeting the slur (`target`).
fn shape(
    p0: (f32, f32),
    p1: (f32, f32),
    above: bool,
    items: &[Placed],
    target: Option<NonZeroU64>,
) -> [Item; 2] {
    let length = p1.0 - p0.0;
    let up = if above { 1.0 } else { -1.0 };
    let clearance = SLUR_PADDING + ENGRAVING_DEFAULTS.slur_midpoint_thickness / 2.0;
    // How far each obstacle reaches beyond the chord (positive: in the way), at the fraction `u`
    // of the length where the curve is lowest over it (the end of its extent nearest an end).
    let chord = |x: f32| p0.1 + (x - p0.0) / length * (p1.1 - p0.1);
    let reaches: Vec<(f32, f32)> = items
        .iter()
        .filter_map(|placed| {
            let (left, top, right, bottom) = placed.item.bounds();
            // Only what lies strictly between the ends, a little in from each.
            let (left, right) = (left.max(p0.0 + 0.2), right.min(p1.0 - 0.2));
            if right <= left {
                return None;
            }
            let u_of = |x: f32| (x - p0.0) / length;
            // The end of the obstacle's extent nearest the slur's nearer end: the lowest curve.
            let x = if u_of(left) < 1.0 - u_of(right) {
                left
            } else {
                right
            };
            let u = u_of(x).clamp(0.01, 0.99);
            let edge = if above { top } else { bottom };
            // Beyond the chord, towards the slur's side, plus the clearance.
            let reach = up * (chord(x) - edge) + clearance;
            Some((u, reach))
        })
        .collect();
    let needed = |lift: f32| {
        reaches
            .iter()
            .map(|(u, reach)| (reach - lift) / (4.0 * u * (1.0 - u)))
            .fold(slur_height(length), f32::max)
    };
    let mut height = needed(0.0);
    let mut lift = 0.0;
    if height > MAX_HEIGHT {
        // Move both ends out by the smallest amount that lets MAX_HEIGHT clear everything.
        lift = reaches
            .iter()
            .map(|(u, reach)| reach - 4.0 * MAX_HEIGHT * u * (1.0 - u))
            .fold(0.0, f32::max);
        height = needed(lift).min(MAX_HEIGHT);
    }
    let (y0, y1) = (p0.1 - up * lift, p1.1 - up * lift);
    let peak = (
        f32::midpoint(p0.0, p1.0),
        f32::midpoint(y0, y1) - up * height,
    );
    Item::slur(above, (p0.0, y0), (length, y1 - y0), peak, target)
}
