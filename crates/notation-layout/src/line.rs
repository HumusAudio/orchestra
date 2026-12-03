// SPDX-License-Identifier: GPL-3.0-or-later

//! # A row of bars placed at a force: the seed of S4 (step F2.18b1, decision T8)
//!
//! [`place`] lays out consecutive bars of a set of staves under one spacing force: for each bar it
//! draws the **prefix** (clef, key and time signature where the line starts or where they change),
//! the staff lines, the cells' items at their columns' x, and the **barline** at the end, whose
//! kind it deduces (decision T4; the model stores no barline styles, ADR-0025). Each bar comes back
//! with its own items in **bar-local coordinates** (x from the bar's left edge, y from the first
//! staff's top line) and its x in the row: item coordinates are `i16` (±128 staff spaces,
//! ADR-0056 EG9), so a whole line is never one list, and moving a bar never re-engraves it.
//!
//! Beams are drawn here, where the stems' x are final (F2.18c1, module `beam`): a cell's beamed
//! stems are replaced by stems that meet their beam. Systems, breaking and
//! the vertical spacing of staves come with F2.20; here the caller gives the staves' top lines.
//!
//! ## The prefix and the barlines
//! - At the line's start every staff shows its clef, key signature and the time signature. Inside
//!   the line a bar shows only what changes at its start: a clef change at offset 0 on that staff, a
//!   key change, a meter change. Sections are aligned across staves (clef, then key, then time),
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
//! prefix element and barline.

use std::num::NonZeroU64;

use orchestra_core_model::{BarId, Document, KeySignature, StaffId};
use orchestra_core_time::BarIndex;
use orchestra_invariant::ok_or_bug;

use crate::beam;
use crate::cell::Cell;
use crate::column::BarColumns;
use crate::item::Item;
use crate::primitive::{Barline, barline, clef, key_signature, staff, time_signature};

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

/// One placed bar of a row.
#[derive(Debug, Clone, PartialEq)]
pub struct PlacedBar {
    /// The bar.
    pub bar: BarId,
    /// Its left edge in the row, staff spaces from the row's start.
    pub x: f32,
    /// Its width, barline included, staff spaces.
    pub width: f32,
    /// Its items, in bar-local coordinates.
    pub items: Vec<Item>,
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

/// Lays out `bars` (consecutive) of `staves`, whose top lines are at `staff_tops` (y, staff
/// spaces), under `force`; the first bar starts the line (full prefix). Returns one entry per bar.
#[must_use]
pub fn place(
    doc: &Document,
    staves: &[StaffId],
    staff_tops: &[f32],
    bars: &[BarInput<'_>],
    force: f32,
    gaps: PrefixGaps,
) -> Vec<PlacedBar> {
    let mut out = Vec::with_capacity(bars.len());
    let mut x = 0.0;
    let mut column_x = Vec::new();
    for (k, input) in bars.iter().enumerate() {
        let Some(bar_id) = doc.bars().id_at(input.bar) else {
            continue;
        };
        let mut items = Vec::new();
        // The prefix, then the gap to the first note.
        let prefix = draw_prefix(doc, staves, staff_tops, input, k == 0, gaps, &mut items);
        let mut start = if prefix > 0.0 {
            prefix + gaps.after
        } else {
            gaps.bar_lead
        };
        if k == 0 && repeat_starts_at(doc, bar_id) {
            start +=
                barline(&mut items, start, Barline::RepeatStart, staff_tops, None) + gaps.bar_lead;
        }
        // The columns, and the cells' items at them.
        let columns = input.columns;
        let spacing_width = columns.width(force);
        columns.column_x(force, &mut column_x);
        for (s, cell) in input.cells.iter().enumerate() {
            let top = staff_tops.get(s).copied().unwrap_or(0.0);
            // Beamed stems are redrawn to meet their beams (F2.18c1): skip the cell's defaults
            // and keep them, moved, for the beams.
            let beamed = beam::beamed_stems(cell);
            let mut moved_stems: Vec<(usize, Item)> = Vec::with_capacity(beamed.len());
            for column in &cell.columns {
                // A whole-bar rest (the cell's only column) is centred in the bar's spacing width
                // on its own staff, whatever the other staves play (R8).
                let whole_bar_rest = column.centred && cell.columns.len() == 1;
                let base = if whole_bar_rest {
                    start + (spacing_width - column.right) / 2.0
                } else {
                    let index = columns.index_of(column.offset);
                    start + index.and_then(|i| column_x.get(i).copied()).unwrap_or(0.0)
                };
                for index in (column.items.start as usize)..(column.items.end as usize) {
                    let Some(item) = cell.items.get(index) else {
                        continue;
                    };
                    let placed = item.moved(base, top);
                    if beamed.binary_search(&index).is_ok() {
                        moved_stems.push((index, placed));
                    } else {
                        items.push(placed);
                    }
                }
            }
            // The beams, now that the stems' x are final.
            for group in &cell.beams {
                let stems: Vec<Item> = group
                    .stems
                    .iter()
                    .filter_map(|i| moved_stems.iter().find(|(k, _)| k == i).map(|(_, it)| *it))
                    .collect();
                beam::draw(group, &stems, &mut items);
            }
        }
        // The barline at the end.
        let end = start + spacing_width;
        let kind = barline_after(doc, input.bar);
        let width = end + barline(&mut items, end, kind, staff_tops, bar_target(bar_id));
        // The staff lines under everything (drawn first would need a second pass; the order of
        // a display list's commands within one segment does not matter for opaque ink).
        for &top in staff_tops {
            let mut lines = Vec::new();
            staff(&mut lines, 0.0, width, None);
            items.extend(lines.into_iter().map(|i| i.moved(0.0, top)));
        }
        out.push(PlacedBar {
            bar: bar_id,
            x,
            width,
            items,
        });
        x += width;
    }
    out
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

/// The barline at the end of `bar` (T4).
fn barline_after(doc: &Document, bar: BarIndex) -> Barline {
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

/// Draws a bar's prefix into `items` and returns its width (0 when there is none). Sections are
/// aligned across staves.
fn draw_prefix(
    doc: &Document,
    staves: &[StaffId],
    staff_tops: &[f32],
    input: &BarInput<'_>,
    line_start: bool,
    gaps: PrefixGaps,
    items: &mut Vec<Item>,
) -> f32 {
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
    let meter_shown =
        line_start || (input.bar.get() > 0 && doc.meter_map().meter_change_at(input.bar).is_some());

    // Section widths: measured by drawing into scratch vectors, then placed.
    let mut scratch = Vec::new();
    let clef_width = staves
        .iter()
        .zip(&input.cells)
        .filter(|(s, _)| clef_shown(**s))
        .map(|(_, cell)| clef(&mut scratch, 0.0, cell.context.clef, None))
        .fold(0.0f32, f32::max);
    let key_width = if key_shown {
        input
            .cells
            .iter()
            .map(|cell| key_width_of(cell))
            .fold(0.0f32, f32::max)
    } else {
        0.0
    };
    let meter = ok_or_bug(doc.meter_map().meter_at(input.bar));
    let time_width = match (&meter, meter_shown) {
        (Some(m), true) => time_signature(&mut scratch, 0.0, m, None),
        _ => 0.0,
    };

    // Place the sections.
    let mut x = gaps.before;
    let mut any = false;
    for ((s, cell), &top) in staves.iter().zip(&input.cells).zip(staff_tops) {
        if clef_shown(*s) {
            let mut one = Vec::new();
            clef(&mut one, x, cell.context.clef, None);
            items.extend(one.into_iter().map(|i| i.moved(0.0, top)));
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
        for (cell, &top) in input.cells.iter().zip(staff_tops) {
            if let KeySignature::Key(key) = cell.context.key {
                let mut one = Vec::new();
                key_signature(&mut one, x, key, cell.context.clef, None);
                items.extend(one.into_iter().map(|i| i.moved(0.0, top)));
            }
        }
        x += key_width;
        any = true;
    }
    if let (Some(m), true) = (&meter, time_width > 0.0) {
        if any {
            x += gaps.key_time;
        }
        for &top in staff_tops {
            let mut one = Vec::new();
            time_signature(&mut one, x, m, None);
            items.extend(one.into_iter().map(|i| i.moved(0.0, top)));
        }
        x += time_width;
        any = true;
    }
    if any { x } else { 0.0 }
}

/// The width of a cell's key signature (0 without one).
fn key_width_of(cell: &Cell) -> f32 {
    match cell.context.key {
        KeySignature::Key(key) => key_signature(&mut Vec::new(), 0.0, key, cell.context.clef, None),
        KeySignature::NoSignature => 0.0,
    }
}
