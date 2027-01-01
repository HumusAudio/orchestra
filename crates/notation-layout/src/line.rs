// SPDX-License-Identifier: GPL-3.0-or-later

//! # A row of bars placed at a force: the seed of S4 (step F2.18b1, decision T8)
//!
//! [`place`] lays out consecutive bars of a set of staves under one spacing force: for each bar it
//! draws the **prefix** (clef, key and time signature where the line starts or where they change),
//! the staff lines, the cells' items at their columns' x, and the **barline** at the end, whose
//! kind it deduces (decision T4; the model stores no barline styles, ADR-0025). Each bar comes back
//! with its x in the row and its items **one list per staff**, each in that **staff's own
//! coordinates**: x from the bar's left edge, y from the staff's top line (F2.20a2a1, owner's
//! option A, a precision of ADR-0056 EG9). Item coordinates are `i16` (±128 staff spaces), so a
//! whole line is never one list, and moving a bar never re-engraves it; and since no item's y is
//! measured from another staff, a system can hold any number of staves (thirty staves ten staff
//! spaces apart would need 300 staff spaces from the first one) and moving a staff up or down is
//! one number for whoever draws it, never a pass over its items. Which staff an item belongs to is
//! known exactly, by its list, instead of being guessed from its height.
//!
//! Beams are drawn here, where the stems' x are final (F2.18c1, module `beam`): a cell's beamed
//! stems are replaced by stems that meet their beam. The vertical spacing of the staves is done at
//! the end of the row (module `vertical`, F2.20a2a2); which bars make a system is decided by the
//! breaking (module [`crate::breaking`], F2.20a3a).
//!
//! ## The prefix and the barlines
//! - Each staff has its own barline, from its top line to its bottom line: the lines joining the
//!   staves of one instrument (a piano's) come with F2.20a2a2, those of a group of instruments
//!   with F2.20a2b (owner's choice D4 of F2.20a2: never across different instruments without a
//!   group).
//! - At the line's start every staff shows its clef and key signature, and the time signature at
//!   the score's first bar or where the meter changes (Gould: never repeated at a system's start,
//!   F2.20a3a). Inside the line a bar shows only what changes at its start: a clef change at
//!   offset 0 on that staff, a key change, a meter change.
//! - A row that ends a **system** of the page view ([`place_row`] with
//!   [`RowSetting::ends_system`], F2.20a3a) ends with the barline of a line break and the courtesy
//!   signs of what changes at the next bar (`close_at_break`); [`bar_metrics`] measures each
//!   bar's widths that do not depend on the force, for the breaking (module
//!   [`crate::breaking`]). Sections are aligned across staves (clef, then key, then time),
//!   each as wide as its widest member, with the gaps of [`PrefixGaps`].
//! - The barline at the end of a bar is: a repeat sign when a repeated section ends there and/or
//!   the next one starts (both: the double repeat), final at the last bar of the document, double
//!   before a key or meter change, single otherwise. A repeat starting at the line's first bar is
//!   drawn after its prefix.
//! - A staff holding only a whole-bar rest in a bar centres it between the prefix and the barline
//!   (R8), whatever the other staves play.
//!
//! ## Cost
//! O(items of the bars' cells + staves × bars): one pass over each cell's items, constant work per
//! prefix element and barline. One list per staff and bar: an allocation per (staff, bar) instead
//! of one per bar.

use std::num::NonZeroU64;

use crate::text::Words;
use orchestra_core_model::{
    BarId, Clef, Document, GroupKind, IdMap, KeySignature, StaffId, TrackId,
};
use orchestra_core_time::{BarIndex, Duration};
use orchestra_invariant::ok_or_bug;

use crate::beam;
use crate::cell::Options;
use crate::cell::marks::MARK_PADDING;
use crate::cell::{BeamGroup, Cell};
use crate::column::BarColumns;
use crate::drawn::DrawnIndex;
use crate::dynamics;
use crate::item::{Item, Shape, to_spaces, to_units};
use crate::ottava;
use crate::primitive::{Barline, barline, clef, clef_change, key_change, staff, time_signature};
use crate::slur;
use crate::tie;
use crate::tuplet;
use crate::vertical;

/// The provisional gaps of a bar's prefix, staff spaces (decision T4: tuned by eye on the
/// continuous view, then fixed with the rest of the spacing).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrefixGaps {
    /// From the barline (or the line's start) to the first prefix element.
    pub before: f32,
    /// From the clef to the key signature.
    pub clef_key: f32,
    /// From the key signature to the time signature.
    pub key_time: f32,
    /// From the last prefix element to the first note's ink.
    pub after: f32,
    /// From the barline to the first note's ink when the bar has no prefix.
    pub bar_lead: f32,
}

impl Default for PrefixGaps {
    fn default() -> Self {
        Self {
            before: 0.5,
            clef_key: 1.0,
            key_time: 1.0,
            after: 1.5,
            bar_lead: 1.2,
        }
    }
}

/// How a row is set besides its bars and force (F2.20a3a).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowSetting<'a> {
    /// The prefix's gaps.
    pub gaps: PrefixGaps,
    /// Written or concert pitch (the cells' options).
    pub options: Options,
    /// Whether a line break ends the row after its last bar (a system of the page view): its
    /// barline becomes the one a break shows and the courtesy signs follow (decision P4). The
    /// continuous view's rows never end at a break.
    pub ends_system: bool,
    /// The engraver's index of drawn objects (F2.20a4, [`Engraver::drawn`]), when the row is
    /// placed for one of its views: the row then reads only the slurs of its own bars. `None`
    /// reads every slur of the row's instruments, with the same result (a row placed alone).
    ///
    /// [`Engraver::drawn`]: crate::engraver::Engraver::drawn
    pub drawn: Option<&'a DrawnIndex>,
}

/// The horizontal measures of one bar that do not depend on the force (F2.20a3a): what the
/// breaking adds to the bars' spacing widths ([`BarColumns::width`]) to know a system's width.
/// Measured by drawing into scratch lists with the very functions [`place_row`] uses, so the
/// breaking and the placed rows agree by construction (up to the rounding of a different order of
/// the same additions, far below a thousandth of a staff space).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BarMetrics {
    /// Where the spacing starts when the bar starts a system: the full prefix (clef, key, the
    /// time signature where shown), its gap, and a start repeat after it.
    pub line_start: f32,
    /// Where the spacing starts inside a system: the prefix of what changes at the bar, or the
    /// bar's lead.
    pub inside: f32,
    /// The width after the spacing when the bar ends inside a system: its barline.
    pub barline: f32,
    /// The width after the spacing when a line break follows the bar: its barline as a break
    /// shows it and the courtesy signs of the next bar's changes.
    pub at_break: f32,
}

/// Measures [`BarMetrics`] of one bar (`input`) of `staves`. O(staves): the prefix drawn twice
/// and the barline twice, into scratch lists. The breaking calls it once per bar on opening and
/// once per bar whose cells changed afterwards (the bar before it too, whose barline and courtesy
/// signs read it).
#[must_use]
pub fn bar_metrics(
    doc: &Document,
    staves: &[StaffId],
    input: &BarInput<'_>,
    gaps: PrefixGaps,
    options: Options,
) -> BarMetrics {
    let Some(bar_id) = doc.bars().id_at(input.bar) else {
        return BarMetrics {
            line_start: 0.0,
            inside: 0.0,
            barline: 0.0,
            at_break: 0.0,
        };
    };
    // One scratch list per staff, cleared before each measure: the drawing functions only push.
    let mut lists: Vec<Vec<Item>> = vec![Vec::new(); staves.len()];
    let measure = |line_start: bool, lists: &mut Vec<Vec<Item>>| {
        lists.iter_mut().for_each(Vec::clear);
        bar_start(
            doc,
            staves,
            (input, bar_id),
            (line_start, gaps, options),
            lists,
        )
        .1
    };
    let line_start = measure(true, &mut lists);
    // Inside a system a bar without changes at its start has no prefix, only its lead (the
    // usual case: skips the per-staff lookups of `draw_prefix`).
    let inside = if changes_at_start(doc, staves, input.bar, bar_id) {
        measure(false, &mut lists)
    } else {
        gaps.bar_lead
    };
    // A barline is as wide on every staff: measured once, into one scratch list.
    let kind = barline_after(doc, input.bar);
    let mut scratch = Vec::new();
    let barline_width = barline(&mut scratch, 0.0, kind, &[0.0], None);
    let next = BarIndex::new(input.bar.get().saturating_add(1));
    let announces = doc
        .bars()
        .id_at(next)
        .is_some_and(|id| changes_at_start(doc, staves, next, id));
    let at_break = if announces {
        lists.iter_mut().for_each(Vec::clear);
        close_at_break(
            doc,
            staves,
            (input, bar_id),
            (gaps, options),
            &mut lists,
            0.0,
        )
    } else {
        // What `close_at_break` does without courtesy signs: the barline a break shows.
        scratch.clear();
        barline(&mut scratch, 0.0, at_break(kind), &[0.0], None)
    };
    BarMetrics {
        line_start,
        inside,
        barline: barline_width,
        at_break,
    }
}

/// One placed bar of a row.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedBar {
    /// The bar.
    pub bar: BarId,
    /// Its left edge in the row, staff spaces from the row's start.
    pub x: f32,
    /// Its width, barline included, staff spaces.
    pub width: f32,
    /// Where its prefix (clef, key, time signature) ends, bar-local: 0 without a prefix. A half
    /// tie entering the row starts no earlier (F2.19b1).
    pub prefix_end: f32,
    /// Its items, one list per staff of the row (same order as the row's staves), each in that
    /// staff's coordinates: x from the bar's left edge, y from the staff's top line (F2.20a2a1).
    pub staves: Vec<Vec<Item>>,
}

impl PlacedBar {
    /// The items of staff `staff` (index among the row's staves), in its coordinates; empty for
    /// a staff the row does not have. O(1).
    #[must_use]
    pub fn staff(&self, staff: usize) -> &[Item] {
        self.staves.get(staff).map_or(&[][..], Vec::as_slice)
    }

    /// The list of staff `staff`, to add items to; `None` for a staff the row does not have.
    /// O(1).
    pub(crate) fn staff_mut(&mut self, staff: usize) -> Option<&mut Vec<Item>> {
        self.staves.get_mut(staff)
    }

    /// Every item of the bar, staff by staff, each still in its own staff's coordinates: for a
    /// single staff, simply its items; with several, the caller must know which staff each comes
    /// from before drawing it (use [`Self::staves`] for that). O(1) to create.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.staves.iter().flatten()
    }
}

/// What a row needs for one bar: the cells of its staves (same order as the staves) and its
/// columns.
#[derive(Debug)]
pub struct BarInput<'a> {
    /// The bar's index in the document.
    pub bar: BarIndex,
    /// One cell per staff, top to bottom.
    pub cells: Vec<&'a Cell>,
    /// The bar's S2 entry.
    pub columns: &'a BarColumns,
}

/// A placed row: its bars, each with one list of items per staff in that staff's coordinates, and
/// where each staff's top line stands (F2.20a2a2). It reads as the slice of its bars (`Deref`),
/// so `row[0]`, `row.len()` and `row.iter()` are its bars.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedRow {
    /// The bars, left to right.
    pub bars: Vec<PlacedBar>,
    /// Each staff's top line, staff spaces down from the first staff's (0 for the first): the
    /// distances of ADR-0056 R51–R53, the same along the whole row. Whoever draws the row adds
    /// `staff_tops[s]` to the y of every item of staff `s`.
    pub staff_tops: Vec<f32>,
}

impl std::ops::Deref for PlacedRow {
    type Target = [PlacedBar];

    fn deref(&self) -> &[PlacedBar] {
        &self.bars
    }
}

impl IntoIterator for PlacedRow {
    type Item = PlacedBar;
    type IntoIter = std::vec::IntoIter<PlacedBar>;

    fn into_iter(self) -> Self::IntoIter {
        self.bars.into_iter()
    }
}

impl<'a> IntoIterator for &'a PlacedRow {
    type Item = &'a PlacedBar;
    type IntoIter = std::slice::Iter<'a, PlacedBar>;

    fn into_iter(self) -> Self::IntoIter {
        self.bars.iter()
    }
}

impl PlacedRow {
    /// The highest and lowest points of the row's ink, staff spaces from the first staff's top
    /// line (y down): what a view needs to stack rows without overlap (E4). Staff lines count, so
    /// an empty row still covers its staves. O(items).
    #[must_use]
    pub fn ink_extent(&self) -> (f32, f32) {
        let mut extent = (0.0_f32, 0.0_f32);
        for bar in &self.bars {
            for (items, top) in bar.staves.iter().zip(&self.staff_tops) {
                for item in items {
                    let (_, t, _, b) = item.bounds();
                    extent = (extent.0.min(top + t), extent.1.max(top + b));
                }
            }
        }
        extent
    }
}

/// Lays out `bars` (consecutive) of the staves of `staves` under `force`; the first bar starts the
/// line (full prefix). Returns the bars, each with one list of items per staff in that staff's
/// coordinates, and where each staff's top line stands: the staves are spaced by their ink
/// (module `vertical`, F2.20a2a2), the staves of one instrument joined by their barlines and a
/// brace. `options` are the cells' (written or concert pitch): a key
/// change in a bar's prefix needs the key in force before it, read from the document the same way
/// (F2.19a1). `words` is the shaper of the words the row prints (*cresc.*, a dynamic's words:
/// F2.19d1, ADR-0057), created once by the caller and kept between rows, so each distinct word is
/// shaped once; a row without words never touches it.
#[must_use]
pub fn place(
    doc: &Document,
    words: &mut Words,
    staves: &[StaffId],
    bars: &[BarInput<'_>],
    force: f32,
    gaps: PrefixGaps,
    options: Options,
) -> PlacedRow {
    place_row(
        doc,
        words,
        staves,
        bars,
        force,
        RowSetting {
            gaps,
            options,
            ends_system: false,
            drawn: None,
        },
    )
}

/// Like [`place`], with the whole [`RowSetting`]: when `setting.ends_system` is set, the row is a
/// **system** of the page view that a line break ends after its last bar (F2.20a3a, decision P4):
/// that bar's barline is the one a break shows (a start repeat moves to the next system, after its
/// prefix) and the **courtesy signs** of what changes at the next bar close the row: a smaller
/// clef before the barline, the key and time signatures after it (Gould, *Behind Bars*). The
/// breaking (module [`crate::breaking`]) measures exactly these widths with [`bar_metrics`].
///
/// # Cost
/// As [`place`], plus the courtesy lookups of one bar (a few logarithmic searches per staff).
#[must_use]
pub fn place_row(
    doc: &Document,
    words: &mut Words,
    staves: &[StaffId],
    bars: &[BarInput<'_>],
    force: f32,
    setting: RowSetting<'_>,
) -> PlacedRow {
    let RowSetting {
        gaps,
        options,
        ends_system,
        drawn,
    } = setting;
    let mut out = Vec::with_capacity(bars.len());
    let mut x = 0.0;
    let mut column_x = Vec::new();
    // The beams' outer edges of the group being drawn, reused from group to group (F2.19a1).
    let mut edges = Vec::new();
    // The ties starting in the row, drawn once every bar is placed (F2.19b1).
    let mut ties: Vec<tie::Placed> = Vec::new();
    // The parts of tuplets crossing barlines, joined once every bar is placed (F2.19b2).
    let mut across: Vec<tuplet::Part> = Vec::new();
    // Where each placed bar's spacing starts, for the dynamics (F2.19c1): same order as `out`.
    let mut spots: Vec<dynamics::Spot<'_>> = Vec::with_capacity(bars.len());
    // The ink the copied cells' columns hold outside the staves, and where their items lie in
    // each staff's list, for the vertical profile (F2.20a3c, ADR-0056 R64).
    let mut cell_ink = vertical::CellInk::new(staves.len(), bars.len());
    for (k, input) in bars.iter().enumerate() {
        let Some(bar_id) = doc.bars().id_at(input.bar) else {
            continue;
        };
        // Every bar past this point is pushed to `out`, so the bar opened here is `out.len()`.
        cell_ink.open_bar();
        // One list per staff (the cells come in the staves' order).
        let mut lists: Vec<Vec<Item>> = vec![Vec::new(); staves.len()];
        let (prefix, start) = bar_start(
            doc,
            staves,
            (input, bar_id),
            (k == 0, gaps, options),
            &mut lists,
        );
        // The columns, and the cells' items at them.
        let columns = input.columns;
        let spacing_width = columns.width(force);
        columns.column_x(force, &mut column_x);
        for ((s, cell), items) in input.cells.iter().enumerate().zip(lists.iter_mut()) {
            // Every staff's items are in its own coordinates: its top line at y = 0.
            let top = 0.0;
            // Where the cell's items start in the staff's list (after its prefix): a tuplet clears
            // only them.
            let staff_start = items.len();
            // The anchors of the cell's tuplets (F2.19a2): copied as usual, and also kept aside
            // for the tuplets drawn after the beams. Empty, without allocating, without tuplets.
            let anchors = tuplet_anchors(cell);
            let mut moved_anchors: Vec<(usize, Item)> = Vec::with_capacity(anchors.len());
            // Beamed stems are redrawn to meet their beams (F2.18c1): skip the cell's defaults
            // and keep them, moved, for the beams.
            let beamed = beam::beamed_stems(cell);
            let mut moved_stems: Vec<(usize, Item)> = Vec::with_capacity(beamed.len());
            // Marks on the stem side of beamed stems wait for their beam (F2.19a1).
            let stem_marks = beam::stem_mark_items(cell);
            let mut moved_marks: Vec<(usize, Item)> = Vec::with_capacity(stem_marks.len());
            for column in &cell.columns {
                let base = column_base(cell, column, (columns, &column_x), (start, spacing_width));
                // The column's ink outside the staff, summed up by S1, in the row's x.
                // `Item::moved` rounds each item's x to a unit; an item's x already is a whole
                // number of units, so the moved x is the item's x plus `base` rounded to a unit,
                // the same for the whole column: the boxes move by exactly that (F2.20a3c).
                cell_ink.add_column(s, x + to_spaces(to_units(base)), &column.ink);
                for index in (column.items.start as usize)..(column.items.end as usize) {
                    let Some(item) = cell.items.get(index) else {
                        continue;
                    };
                    let placed = item.moved(base, top);
                    if anchors.binary_search(&index).is_ok() {
                        moved_anchors.push((index, placed));
                    }
                    if beamed.binary_search(&index).is_ok() {
                        moved_stems.push((index, placed));
                    } else if stem_marks.binary_search(&index).is_ok() {
                        moved_marks.push((index, placed));
                    } else {
                        // A stem or a flag, left out of its column's boxes (their thin, deep
                        // ends would widen a box by the whole column), counts on its own.
                        if crate::cell::stands_alone(item) {
                            cell_ink.add_item(s, x, &placed);
                        }
                        items.push(placed);
                    }
                }
            }
            // Everything copied from the cell lies from `staff_start` to here: the beamed stems
            // and the marks on their stem side, held back, come after (with the beams), as do the
            // tuplets and everything else the row draws.
            cell_ink.set_copied(s, staff_start..items.len());
            // The beams, now that the stems' x are final.
            draw_beams(cell, (&moved_stems, &moved_marks), items, &mut edges);
            draw_tuplets(
                cell,
                &moved_anchors,
                (staff_start, s, out.len()),
                items,
                &mut across,
            );
            collect_ties(cell, &moved_anchors, (out.len(), s), &mut ties);
        }
        let end = start + spacing_width;
        let at_break = ends_system && k + 1 == bars.len();
        let width = close_any(
            doc,
            staves,
            (input, bar_id),
            (gaps, options, at_break),
            &mut lists,
            end,
        );
        out.push(PlacedBar {
            bar: bar_id,
            x,
            width,
            prefix_end: prefix,
            staves: lists,
        });
        spots.push(dynamics::Spot { input, start });
        x += width;
    }
    complete_row(
        (doc, drawn, words),
        staves,
        (&across, &ties),
        (&spots, force),
        (out, &cell_ink),
    )
}

/// An estimate of the highest and lowest ink of the row [`place_row`] would place from these
/// `bars` under `force`, staff spaces from its first staff's top line (y down), without placing
/// it (F2.21b, ADR-0056 EG6): the page view stacks it for a system out of view until the system
/// is placed.
///
/// It gathers what `place_row` gathers for the vertical profile from the cells, and nothing else:
/// the ink boxes of every column ([`crate::cell::ColumnInk`], summed up by S1) at the column's x
/// under `force`, and the stems and flags one by one (beamed stems at the length their cell gave
/// them: the beams are drawn by the row). The bars are laid end to end at their spacing widths,
/// without their prefixes and barlines, which the breaking measured but which hold no column ink;
/// [`vertical::estimate`] then spaces the staves by the very rule of the real row and returns
/// the extent. See there for what the estimate leaves out.
///
/// # Cost
/// O(columns + stems and flags of the cells + staves × profile columns): no item is copied, no
/// word is shaped, no spanner is drawn. Measured in F2.21b against placing the same systems (see
/// `DOCUMENTATION.md`).
pub(crate) fn estimate_row(
    doc: &Document,
    staves: &[StaffId],
    bars: &[BarInput<'_>],
    force: f32,
) -> (f32, f32) {
    let links = links(doc, staves);
    let mut cell_ink = vertical::CellInk::new(staves.len(), 0);
    // About three boxes per column of each staff (its ink above, below, and a stem or a flag).
    for s in 0..staves.len() {
        let columns: usize = bars
            .iter()
            .filter_map(|input| input.cells.get(s))
            .map(|cell| cell.columns.len())
            .sum();
        cell_ink.reserve(s, columns.saturating_mul(3));
    }
    let mut column_x = Vec::new();
    // The bar's left edge in the row, staff spaces.
    let mut x = 0.0_f32;
    for input in bars {
        let columns = input.columns;
        let spacing_width = columns.width(force);
        columns.column_x(force, &mut column_x);
        for (s, cell) in input.cells.iter().enumerate() {
            for column in &cell.columns {
                // Where `place_row` would put the column, its spacing starting at the bar's edge.
                let base = column_base(cell, column, (columns, &column_x), (0.0, spacing_width));
                cell_ink.add_column(s, x + to_spaces(to_units(base)), &column.ink);
                let range = (column.items.start as usize)..(column.items.end as usize);
                for item in cell.items.get(range).unwrap_or_default() {
                    if crate::cell::stands_alone(item) {
                        cell_ink.add_item(s, x, &item.moved(base, 0.0));
                    }
                }
            }
        }
        x += spacing_width;
    }
    vertical::estimate(&cell_ink, x, &links.instrument)
}

/// A cell's item moved into its bar, with its index in the cell's items: what the row holds back
/// to draw again (beamed stems, the marks on their stem side) or to anchor what it draws later
/// (tuplets, ties).
type Moved = (usize, Item);

/// Draws a cell's beam groups into `items` (a staff's list), with their stems redrawn to meet
/// them and the marks on their stem side moved clear of them (F2.18c1, F2.19a1). `moved` holds
/// the beamed stems and those marks, already moved into the bar and held back from the list;
/// `edges` is scratch space for the beams' outer edges, reused from group to group. O(groups ×
/// stems of a group).
fn draw_beams(
    cell: &Cell,
    moved: (&[Moved], &[Moved]),
    items: &mut Vec<Item>,
    edges: &mut Vec<f32>,
) {
    let (moved_stems, moved_marks) = moved;
    for group in &cell.beams {
        let stems: Vec<Item> = group
            .stems
            .iter()
            .filter_map(|i| moved_stems.iter().find(|(k, _)| k == i).map(|(_, it)| *it))
            .collect();
        beam::draw(group, &stems, items, edges);
        clear_beam(group, edges, moved_marks, items);
    }
}

/// Where a cell's column stands in its bar, bar-local staff spaces: at its S2 column's x under the
/// row's force (`placed`: the bar's S2 entry and the x of its columns), from where the bar's
/// spacing starts (`spacing.0`). A whole-bar rest (the cell's only column) is centred in the
/// bar's spacing width (`spacing.1`) on its own staff instead, whatever the other staves play
/// (R8). O(log columns) for the lookup of the offset.
fn column_base(
    cell: &Cell,
    column: &crate::cell::Column,
    placed: (&BarColumns, &[f32]),
    spacing: (f32, f32),
) -> f32 {
    let (columns, column_x) = placed;
    let (start, spacing_width) = spacing;
    if column.centred && cell.columns.len() == 1 {
        start + (spacing_width - column.right) / 2.0
    } else {
        let index = columns.index_of(column.offset);
        start + index.and_then(|i| column_x.get(i).copied()).unwrap_or(0.0)
    }
}

/// Ends a bar of a row at `end`: the last bar of a system ends at a line break (`setting.2`):
/// its barline as a break shows it, then the courtesy signs ([`close_at_break`], P4). Every other
/// bar ends with its own barline ([`close_bar`]). Returns the bar's width.
fn close_any(
    doc: &Document,
    staves: &[StaffId],
    bar: (&BarInput<'_>, BarId),
    setting: (PrefixGaps, Options, bool),
    lists: &mut [Vec<Item>],
    end: f32,
) -> f32 {
    let (input, bar_id) = bar;
    let (gaps, options, at_break) = setting;
    if at_break {
        close_at_break(doc, staves, bar, (gaps, options), lists, end)
    } else {
        close_bar(lists, end, barline_after(doc, input.bar), bar_id)
    }
}

/// What follows the placing of a row's bars: the spanners drawn across them ([`finish_row`]),
/// then the vertical spacing of the staves ([`space_staves`]). `placed` is the row's bars and
/// what their cells said of their ink (F2.20a3c). Split from [`place_row`] only to keep each
/// function short.
fn complete_row(
    source: (&Document, Option<&DrawnIndex>, &mut Words),
    staves: &[StaffId],
    spanners: (&[tuplet::Part], &[tie::Placed]),
    columns: (&[dynamics::Spot<'_>], f32),
    placed: (Vec<PlacedBar>, &vertical::CellInk),
) -> PlacedRow {
    let (doc, drawn, words) = source;
    let (mut out, cell_ink) = placed;
    // Which neighbouring staves belong to one instrument, where barlines run through, and the
    // row's instrument groups (F2.20a2b2).
    let links = links(doc, staves);
    let deferred = finish_row(
        (doc, drawn, words),
        (staves, &links.instrument),
        spanners,
        columns,
        &mut out,
    );
    space_staves(
        doc,
        columns,
        (staves.len(), &links, &deferred),
        (out, cell_ink),
    )
}

/// The vertical part of a placed row (F2.20a2a2): the distances between its staves from their
/// ink, then the dynamics deferred to stand between an instrument's staves (which may widen their
/// distance), then what crosses the space between staves or stands left of them (joined
/// barlines, the start line, brackets and sub-brackets, braces: F2.20a2b2). `staves` is the
/// number of staves, how they are linked ([`vertical::Links`]) and the deferred dynamics;
/// `placed`, the bars and the ink of their cells' columns ([`vertical::CellInk`], F2.20a3c).
/// O(column boxes + items not copied from cells + staves × columns): see module `vertical`.
fn space_staves(
    doc: &Document,
    columns: (&[dynamics::Spot<'_>], f32),
    staves: (usize, &vertical::Links, &[dynamics::Deferred]),
    placed: (Vec<PlacedBar>, &vertical::CellInk),
) -> PlacedRow {
    let (mut out, cell_ink) = placed;
    let (spots, force) = columns;
    let (count, links, deferred) = staves;
    // The staves with dynamics to stand below them: their profiles are kept for `draw_between`.
    // `draw_row` defers them staff by staff, top to bottom; sorted anyway, as `gaps` needs.
    let mut keep: Vec<usize> = deferred.iter().map(|d| d.staff).collect();
    keep.sort_unstable();
    let (mut gaps, between) = vertical::gaps(&out, cell_ink, &links.instrument, &keep);
    dynamics::draw_between(doc, spots, force, &mut out, deferred, &between, &mut gaps);
    vertical::join(&mut out, &gaps, links);
    PlacedRow {
        staff_tops: vertical::tops(count, &gaps),
        bars: out,
    }
}

/// How the staves of a row are linked (F2.20a2b2): which neighbours belong to one instrument (a
/// piano's two staves: their barlines are joined, a brace drawn, their minimum distance smaller,
/// dynamics stand between them), where barlines run through (an instrument's staves, and a
/// bracket with joined barlines, ADR-0058 GR3), and the instrument groups as ranges of the row's
/// staves. One pass over the document's tracks builds the track position of every staff (a
/// track plays one instrument, so two staves belong to one instrument exactly when they belong
/// to one track); O(staves of the document + staves of the row × groups), one hash map of the
/// document's staves per row (before F2.20a2b2, each staff of the row searched the instruments:
/// O(staves²)).
pub(crate) fn links(doc: &Document, staves: &[StaffId]) -> vertical::Links {
    let mut staff_track: IdMap<StaffId, usize> = IdMap::default();
    let mut track_position: IdMap<TrackId, usize> = IdMap::default();
    for (position, track) in doc.tracks().iter().enumerate() {
        track_position.insert(track.id(), position);
        for staff in track.instrument().staves() {
            staff_track.insert(staff.id(), position);
        }
    }
    let tracks: Vec<Option<usize>> = staves.iter().map(|s| staff_track.get(s).copied()).collect();
    // The groups whose tracks are both known (always, in a valid document: rule 14).
    let groups: Vec<(usize, usize, vertical::Span)> = doc
        .groups()
        .iter()
        .filter_map(|group| {
            let first = *track_position.get(&group.first())?;
            let last = *track_position.get(&group.last())?;
            let (bracket, barlines_joined) = match group.kind() {
                GroupKind::Bracket { barlines_joined } => (true, barlines_joined),
                GroupKind::SubBracket => (false, false),
            };
            Some((
                first,
                last,
                vertical::Span {
                    first: 0,
                    last: 0,
                    bracket,
                    barlines_joined,
                    target: NonZeroU64::new(group.id().get()),
                },
            ))
        })
        .collect();
    vertical::Links::new(&tracks, &groups)
}

/// Draws a bar's prefix into `items` and returns where it ends and where the bar's spacing starts
/// (bar-local, staff spaces): after the prefix and its gap, or after the bar's lead without one;
/// a repeat starting at the line's first bar adds its sign after the prefix. `setting` is whether
/// the bar starts the line, the prefix's gaps and the cells' options (see [`PrefixSetting`]).
fn bar_start(
    doc: &Document,
    staves: &[StaffId],
    bar: (&BarInput<'_>, BarId),
    setting: (bool, PrefixGaps, Options),
    lists: &mut [Vec<Item>],
) -> (f32, f32) {
    let (input, bar_id) = bar;
    let (line_start, gaps, options) = setting;
    let setting = PrefixSetting {
        line_start,
        gaps,
        options,
    };
    let prefix = draw_prefix(doc, staves, input, setting, lists);
    let mut start = if prefix > 0.0 {
        prefix + gaps.after
    } else {
        gaps.bar_lead
    };
    if line_start && repeat_starts_at(doc, bar_id) {
        let mut sign = 0.0;
        for items in lists.iter_mut() {
            sign = barline(items, start, Barline::RepeatStart, &[0.0], None);
        }
        start += sign + gaps.bar_lead;
    }
    (prefix, start)
}

/// Ends a bar on every staff of `lists` at `end` (bar-local): its barline of `kind` on each staff,
/// from that staff's top line to its bottom line (the same width on each), then the staff lines
/// under everything. Returns the bar's width, barline included. O(staves).
fn close_bar(lists: &mut [Vec<Item>], end: f32, kind: Barline, bar: BarId) -> f32 {
    let mut width = end;
    for items in lists.iter_mut() {
        width = end + barline(items, end, kind, &[0.0], bar_target(bar));
    }
    for items in lists.iter_mut() {
        staff_lines(items, width);
    }
    width
}

/// The barline a line break shows after a bar whose own barline is `kind` (P4): a start repeat
/// belongs to the next system, where it is drawn after the prefix ([`bar_start`]), so the
/// system ends with a single barline instead (or with the end repeat of a double repeat).
const fn at_break(kind: Barline) -> Barline {
    match kind {
        Barline::RepeatStart => Barline::Single,
        Barline::RepeatBoth => Barline::RepeatEnd,
        other => other,
    }
}

/// Ends the last bar of a system at `end` (bar-local, where its spacing ends) and returns the
/// bar's width (F2.20a3a, P4). Gould, *Behind Bars*: before a line break the next system's
/// changes are announced by **courtesy signs**: a clef change at the next bar's start by a small
/// change clef **before** the barline, a key or time signature change **after** it, the key with
/// its cancelling naturals as inside a line ([`key_change`]). The barline is the one a break shows
/// ([`at_break`]); the staff lines run on under the courtesy signs, half a staff space past
/// them. Nothing more than [`close_bar`] when the next bar changes nothing or there is none.
///
/// # Cost
/// O(staves × (clef changes of the staff + key changes)) lookups, drawn into `lists`.
fn close_at_break(
    doc: &Document,
    staves: &[StaffId],
    bar: (&BarInput<'_>, BarId),
    setting: (PrefixGaps, Options),
    lists: &mut [Vec<Item>],
    end: f32,
) -> f32 {
    let (input, bar_id) = bar;
    let (gaps, options) = setting;
    let kind = at_break(barline_after(doc, input.bar));
    let next = BarIndex::new(input.bar.get().saturating_add(1));
    let Some(next_id) = doc.bars().id_at(next) else {
        return close_bar(lists, end, kind, bar_id);
    };
    // The usual bar announces nothing: no clef, key or meter changes at the next bar's start.
    // Found out with scans of the (short) lists of marks before any lookup per staff: measured on
    // the heavy score, the lookups of every staff's keys were 40 % of measuring the bars.
    if !changes_at_start(doc, staves, next, next_id) {
        return close_bar(lists, end, kind, bar_id);
    }
    // The clefs: a change at offset 0 of the next bar, on the staves that have one.
    let mut x = end;
    let mut clef_width = 0.0_f32;
    for (staff, items) in staves.iter().zip(lists.iter_mut()) {
        let change = doc.staff(*staff).and_then(|(_, s)| {
            s.clef_changes()
                .as_slice()
                .iter()
                .find(|m| m.bar() == next_id && m.offset().is_zero())
                .map(|m| *m.value())
        });
        if let Some(clef) = change {
            clef_width = clef_width.max(clef_change(items, x, clef, None));
        }
    }
    if clef_width > 0.0 {
        x += clef_width + gaps.before;
    }
    // The barline, on every staff (the same width on each).
    let mut sign = 0.0;
    for items in lists.iter_mut() {
        sign = barline(items, x, kind, &[0.0], bar_target(bar_id));
    }
    x += sign;
    // The keys: each staff's key at the end of this bar and at the start of the next one,
    // written or at concert pitch as the cells read them; shown where they differ.
    let keys: Vec<Option<(KeySignature, KeySignature, Clef)>> = staves
        .iter()
        .zip(&input.cells)
        .map(|(staff, cell)| {
            let old = key_before(doc, *staff, next, options)?;
            let (instrument, _) = doc.staff(*staff)?;
            let new = if options.concert_pitch {
                doc.instrument_key_at(instrument.id(), next_id, Duration::ZERO)
            } else {
                doc.written_key_at(instrument.id(), next_id, Duration::ZERO)
            };
            let new = ok_or_bug(new)?;
            // The clef the key is drawn on: the next bar's, when it changes at its start.
            let clef = clef_at_start(doc, *staff, next_id).unwrap_or(cell.context.clef);
            (old != new).then_some((old, new, clef))
        })
        .collect();
    let mut after = x + gaps.before;
    let mut any = false;
    if keys.iter().any(Option::is_some) {
        let mut key_width = 0.0_f32;
        for (key, items) in keys.iter().zip(lists.iter_mut()) {
            if let Some((old, new, clef)) = key {
                key_width = key_width.max(key_change(items, after, *old, *new, *clef, None));
            }
        }
        if key_width > 0.0 {
            after += key_width;
            any = true;
        }
    }
    if let Some(change) = doc.meter_map().meter_change_at(next) {
        if any {
            after += gaps.key_time;
        }
        let mut time_width = 0.0;
        // The announcement at a line's end is the same time signature as the one it announces
        // (F2.22b2): a click on either selects it.
        let target = doc.bars().id_at(next).map(BarId::meter_target);
        for items in lists.iter_mut() {
            time_width = time_signature(items, after, &change, target);
        }
        after += time_width;
        any = true;
    }
    let width = if any { after + gaps.before } else { x };
    for items in lists.iter_mut() {
        staff_lines(items, width);
    }
    width
}

/// Whether anything a line break announces changes at the very start of `bar` (position
/// `index`): a clef change on one of `staves`, a key change of the score, an instrument's own key,
/// or the meter. Only then may a key differ across the barline before it: a key mark inside a bar
/// is in force at its end too. O(marks) scans that stop early.
fn changes_at_start(doc: &Document, staves: &[StaffId], index: BarIndex, bar: BarId) -> bool {
    let at = |b: BarId, offset: Duration| b == bar && offset.is_zero();
    doc.meter_map().meter_change_at(index).is_some()
        || doc
            .key_changes()
            .as_slice()
            .iter()
            .any(|m| at(m.bar(), m.offset()))
        || doc.tracks().iter().any(|t| {
            let instrument = t.instrument();
            instrument
                .key_overrides()
                .as_slice()
                .iter()
                .any(|m| at(m.bar(), m.offset()))
                || instrument.staves().iter().any(|s| {
                    staves.contains(&s.id())
                        && s.clef_changes()
                            .as_slice()
                            .iter()
                            .any(|m| at(m.bar(), m.offset()))
                })
        })
}

/// The clef a staff changes to at the very start of `bar`, if it changes there. O(clef changes
/// of the staff).
fn clef_at_start(doc: &Document, staff: StaffId, bar: BarId) -> Option<Clef> {
    let (_, s) = doc.staff(staff)?;
    s.clef_changes()
        .as_slice()
        .iter()
        .find(|m| m.bar() == bar && m.offset().is_zero())
        .map(|m| *m.value())
}

/// Pushes the five lines of one staff in a bar `width` staff spaces wide, in the staff's
/// coordinates. They come last, under everything: drawn first would need a second pass, and the
/// order of a display list's commands within one segment does not matter for opaque ink.
fn staff_lines(items: &mut Vec<Item>, width: f32) {
    staff(items, 0.0, width, None);
}

/// What the row draws once every bar is placed: the two- and four-bar repeat signs (F2.22g), the tuplets crossing barlines (F2.19b2), the ties
/// (F2.19b1), the slurs, which arch over all of them (F2.19b2), then the dynamics and hairpins,
/// which stand below everything of their staff (F2.19c1; `spots` and `force` tell them where
/// each bar's columns are), and last the ottava lines, outside everything of their staff, the
/// dynamics included (F2.19c2b).
fn finish_row(
    source: (&Document, Option<&DrawnIndex>, &mut Words),
    staves: (&[StaffId], &[bool]),
    spanners: (&[tuplet::Part], &[tie::Placed]),
    columns: (&[dynamics::Spot<'_>], f32),
    out: &mut [PlacedBar],
) -> Vec<dynamics::Deferred> {
    let (doc, drawn, words) = source;
    let (staves, joined) = staves;
    let (across, ties) = spanners;
    let (spots, force) = columns;
    crate::repeat_sign::draw_row(spots, force, out);
    tuplet::draw_across(across, out);
    tie::draw_row(doc, staves, ties, out);
    slur::draw_row(doc, drawn, staves, out);
    // A staff with its instrument's next staff below it keeps its dynamics for later: they stand
    // between the two, once their distance is known (F2.20a2a2).
    let deferred = dynamics::draw_row((doc, words), (staves, joined), spots, force, out);
    ottava::draw_row(doc, staves, spots, force, out);
    deferred
}

/// The items of a cell that anchor what the row draws after its bars: each tuplet's first and
/// last note (F2.19a2) and the notes ties start from (F2.19b1), sorted for binary search. Empty,
/// without allocating, for a cell with neither.
fn tuplet_anchors(cell: &Cell) -> Vec<usize> {
    let mut anchors: Vec<usize> = cell
        .tuplets
        .iter()
        .flat_map(|t| [t.first as usize, t.last as usize])
        .chain(cell.ties.iter().map(|t| t.item as usize))
        .collect();
    anchors.sort_unstable();
    anchors
}

/// Records the ties starting in `cell` (`at`: bar of the row, staff of the row) with their notehead
/// already moved into the bar (`moved`), for [`tie::draw_row`] once every bar is placed (F2.19b1).
fn collect_ties(
    cell: &Cell,
    moved: &[(usize, Item)],
    at: (usize, usize),
    ties: &mut Vec<tie::Placed>,
) {
    let (bar, staff) = at;
    for start in &cell.ties {
        if let Some((_, head)) = moved.iter().find(|(i, _)| *i == start.item as usize) {
            ties.push(tie::Placed {
                bar,
                staff,
                head: *head,
                start: *start,
            });
        }
    }
}

/// Draws a cell's tuplets into `items` (F2.19a2), deepest first (the cell lists them outermost
/// first), each clearing everything already placed on its staff from `staff_start` on, the
/// inner tuplets included. `moved` holds the anchors already moved into the bar; `at` is
/// (`staff_start`, the staff's index in the row, the bar's index in the row); `items` is the
/// staff's list, in its coordinates (top line at 0). A tuplet crossing a barline is not drawn here
/// but kept in `across` for the row (F2.19b2).
fn draw_tuplets(
    cell: &Cell,
    moved: &[(usize, Item)],
    at: (usize, usize, usize),
    items: &mut Vec<Item>,
    across: &mut Vec<tuplet::Part>,
) {
    let (staff_start, staff, bar) = at;
    for group in cell.tuplets.iter().rev() {
        let find = |i: u32| {
            moved
                .iter()
                .find(|(k, _)| *k == i as usize)
                .map(|(_, it)| *it)
        };
        let (Some(first), Some(last)) = (find(group.first), find(group.last)) else {
            continue;
        };
        if group.across.any() {
            across.push(tuplet::Part {
                bar,
                staff,
                group: *group,
                anchors: (first, last),
            });
            continue;
        }
        let mut drawn = Vec::new();
        tuplet::draw(
            group,
            tuplet::span(&first, &last),
            items.get(staff_start..).unwrap_or_default(),
            0.0,
            tuplet::Ends::WHOLE,
            &mut drawn,
        );
        items.extend(drawn);
    }
}

/// Places the stem-side marks of a beam group (F2.19a1, owner's choice): the cell put them beyond
/// the default stem; when the beam's outer edge `edges[k]` ends farther out than that, every mark
/// of stem k moves out by the same amount, so they keep their order and gaps and clear the beam by
/// `MARK_PADDING`. A mark already clear stays where the cell put it (moving it in could bring it
/// into the staff). `marks` are the cell's items already moved into the row.
///
/// O(marks × marks of one stem): a handful.
fn clear_beam(group: &BeamGroup, edges: &[f32], marks: &[(usize, Item)], out: &mut Vec<Item>) {
    for (k, edge) in edges.iter().enumerate() {
        let of_stem: Vec<Item> = group
            .marks
            .iter()
            .filter(|(_, stem)| *stem == k)
            .filter_map(|(index, _)| marks.iter().find(|(i, _)| i == index).map(|(_, it)| *it))
            .collect();
        // Above an up stem the beam is below the marks: their lowest ink must clear its outer
        // edge. Below a down stem (a lower voice of a voiced cell, F2.20a1) it is above them:
        // their highest ink must.
        let shift = if group.up {
            let lowest = of_stem
                .iter()
                .filter_map(|item| match item.shape() {
                    Shape::Glyph(glyph) => Some(item.y() - glyph.metrics().bbox.sw.y),
                    _ => None,
                })
                .fold(f32::MIN, f32::max);
            let wanted = edge - MARK_PADDING;
            if lowest > wanted {
                wanted - lowest
            } else {
                0.0
            }
        } else {
            let highest = of_stem
                .iter()
                .filter_map(|item| match item.shape() {
                    Shape::Glyph(glyph) => Some(item.y() - glyph.metrics().bbox.ne.y),
                    _ => None,
                })
                .fold(f32::MAX, f32::min);
            let wanted = edge + MARK_PADDING;
            if highest < wanted {
                wanted - highest
            } else {
                0.0
            }
        };
        out.extend(of_stem.into_iter().map(|item| item.moved(0.0, shift)));
    }
}

/// The barline's target: the bar it ends, so selecting a barline selects its bar.
fn bar_target(bar: BarId) -> Option<NonZeroU64> {
    NonZeroU64::new(bar.get())
}

/// Whether a repeated section starts at `bar`.
fn repeat_starts_at(doc: &Document, bar: BarId) -> bool {
    doc.form().repeat_starts().iter().any(|r| r.bar() == bar)
}

/// Whether a repeated section ends at `bar`.
fn repeat_ends_at(doc: &Document, bar: BarId) -> bool {
    doc.form().repeat_ends().iter().any(|r| r.bar() == bar)
}

/// Whether the key or the meter changes at the start of `bar`.
fn key_or_meter_changes_at(doc: &Document, bar: BarIndex) -> bool {
    let meter = bar.get() > 0 && doc.meter_map().meter_change_at(bar).is_some();
    let key = doc.bars().id_at(bar).is_some_and(|id| {
        doc.key_changes()
            .as_slice()
            .iter()
            .any(|m| m.bar() == id && m.offset().is_zero())
    });
    meter || key
}

/// The barline at the end of `bar` (T4): an end repeat, a start repeat of the next bar, both, the
/// final barline after the last bar, a double barline before a change of key or meter, otherwise
/// single.
///
/// Public since F2.21c2b2b (ADR-0065 RD9): the screen reader names the barline a click selected
/// with the same answer the engraver draws, rather than a second copy of these rules in the
/// application. O(repeats at the bar + key changes), as `repeat_ends_at` and
/// `key_or_meter_changes_at` scan their lists.
#[must_use]
pub fn barline_after(doc: &Document, bar: BarIndex) -> Barline {
    let Some(id) = doc.bars().id_at(bar) else {
        return Barline::Single;
    };
    let next_index = BarIndex::new(bar.get().saturating_add(1));
    let next = doc.bars().id_at(next_index);
    let ends = repeat_ends_at(doc, id);
    let starts = next.is_some_and(|n| repeat_starts_at(doc, n));
    match (ends, starts) {
        (true, true) => Barline::RepeatBoth,
        (true, false) => Barline::RepeatEnd,
        (false, true) => Barline::RepeatStart,
        (false, false) if next.is_none() => Barline::Final,
        (false, false) if key_or_meter_changes_at(doc, next_index) => Barline::Double,
        (false, false) => Barline::Single,
    }
}

/// How a bar's prefix is drawn besides the bar itself.
#[derive(Debug, Clone, Copy)]
struct PrefixSetting {
    /// Whether the bar starts the line (the full prefix: clef, key and time on every staff).
    line_start: bool,
    /// The gaps between the prefix's sections.
    gaps: PrefixGaps,
    /// Written or concert pitch: the key before a key change is read the same way.
    options: Options,
}

/// Draws a bar's prefix into `items` and returns its width (0 when there is none). Sections are
/// aligned across staves.
fn draw_prefix(
    doc: &Document,
    staves: &[StaffId],
    input: &BarInput<'_>,
    setting: PrefixSetting,
    lists: &mut [Vec<Item>],
) -> f32 {
    let PrefixSetting {
        line_start,
        gaps,
        options,
    } = setting;
    let Some(bar_id) = doc.bars().id_at(input.bar) else {
        return 0.0;
    };
    // What each staff shows: its clef (at the line's start or on a change at offset 0).
    let clef_shown = |s: StaffId| {
        line_start
            || doc.staff(s).is_some_and(|(_, staff)| {
                staff
                    .clef_changes()
                    .as_slice()
                    .iter()
                    .any(|m| m.bar() == bar_id && m.offset().is_zero())
            })
    };
    let key_shown = line_start
        || doc
            .key_changes()
            .as_slice()
            .iter()
            .any(|m| m.bar() == bar_id && m.offset().is_zero());
    // The time signature, unlike the clef and the key, is not repeated at every system's start
    // (Gould, *Behind Bars*; F2.20a3a): only at the score's first bar and where the meter changes.
    // (The first bar always "changes" the meter: the first branch keeps that case apart.)
    let meter_shown = input.bar.get() == 0 || doc.meter_map().meter_change_at(input.bar).is_some();

    // Section widths: measured by drawing into scratch vectors, then placed.
    let mut scratch = Vec::new();
    let clef_width = staves
        .iter()
        .zip(&input.cells)
        .filter(|(s, _)| clef_shown(**s))
        .map(|(_, cell)| clef(&mut scratch, 0.0, cell.context.clef, None))
        .fold(0.0f32, f32::max);
    // Read only when a key is shown: the lookups of the key before the bar are for a change.
    let keys = if key_shown {
        prefix_keys(doc, staves, input, line_start, options)
    } else {
        Vec::new()
    };
    let key_width = if key_shown {
        input
            .cells
            .iter()
            .zip(&keys)
            .map(|(cell, (old, new))| {
                key_change(&mut Vec::new(), 0.0, *old, *new, cell.context.clef, None)
            })
            .fold(0.0f32, f32::max)
    } else {
        0.0
    };
    // The change at this very bar: with `meter_shown` it is there (the first bar always has one).
    let meter = doc.meter_map().meter_change_at(input.bar);
    let time_width = match (&meter, meter_shown) {
        (Some(m), true) => time_signature(&mut scratch, 0.0, m, None),
        _ => 0.0,
    };

    // Place the sections.
    let mut x = gaps.before;
    let mut any = false;
    // Each staff's sections go into its own list, in its coordinates (top line at 0).
    for ((s, cell), items) in staves.iter().zip(&input.cells).zip(lists.iter_mut()) {
        if clef_shown(*s) {
            clef(items, x, cell.context.clef, None);
            any = true;
        }
    }
    if clef_width > 0.0 {
        x += clef_width;
    }
    if key_width > 0.0 {
        if any {
            x += gaps.clef_key;
        }
        for ((cell, items), (old, new)) in input.cells.iter().zip(lists.iter_mut()).zip(&keys) {
            key_change(items, x, *old, *new, cell.context.clef, None);
        }
        x += key_width;
        any = true;
    }
    if let (Some(m), true) = (&meter, time_width > 0.0) {
        if any {
            x += gaps.key_time;
        }
        // Named by its bar, for a click on it (F2.22b2, ADR-0066 AH9).
        let target = doc.bars().id_at(input.bar).map(BarId::meter_target);
        for items in lists.iter_mut() {
            time_signature(items, x, m, target);
        }
        x += time_width;
        any = true;
    }
    if any { x } else { 0.0 }
}

/// Each staff's key section in a bar's prefix: (old, new). At the line's start the old key is the
/// new one (the signature alone); at a change it is the key in force before the bar, so that a
/// change to a signature without accidentals shows its naturals (F2.19a1, owner's choice).
fn prefix_keys(
    doc: &Document,
    staves: &[StaffId],
    input: &BarInput<'_>,
    line_start: bool,
    options: Options,
) -> Vec<(KeySignature, KeySignature)> {
    staves
        .iter()
        .zip(&input.cells)
        .map(|(s, cell)| {
            let new = cell.context.key;
            let old = if line_start {
                new
            } else {
                key_before(doc, *s, input.bar, options).unwrap_or(new)
            };
            (old, new)
        })
        .collect()
}

/// The key `staff` shows just before `bar` (at the end of the bar before it), written or at concert
/// pitch as `options` say; `None` for the first bar or a lookup that cannot fail in a valid
/// document. Two logarithmic lookups.
fn key_before(
    doc: &Document,
    staff: StaffId,
    bar: BarIndex,
    options: Options,
) -> Option<KeySignature> {
    let previous = BarIndex::new(bar.get().checked_sub(1)?);
    let previous_id = doc.bars().id_at(previous)?;
    // Every mark of the previous bar lies before its length: the key in force at that offset is
    // the last one of the bar.
    let end = ok_or_bug(doc.meter_map().bar_length(previous))?;
    let (instrument, _) = doc.staff(staff)?;
    let key = if options.concert_pitch {
        doc.instrument_key_at(instrument.id(), previous_id, end)
    } else {
        doc.written_key_at(instrument.id(), previous_id, end)
    };
    ok_or_bug(key)
}
