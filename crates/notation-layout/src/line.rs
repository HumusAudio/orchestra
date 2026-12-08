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
//! stems are replaced by stems that meet their beam. Systems, breaking and the vertical spacing of
//! staves come with F2.20a2a2 and F2.20a3: here every staff is drawn on its own, and the caller
//! decides where each staff's top line goes.
//!
//! ## The prefix and the barlines
//! - Each staff has its own barline, from its top line to its bottom line: the lines joining the
//!   staves of one instrument (a piano's) come with F2.20a2a2, those of a group of instruments
//!   with F2.20a2b (owner's choice D4 of F2.20a2: never across different instruments without a
//!   group).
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
//! prefix element and barline. One list per staff and bar: an allocation per (staff, bar) instead
//! of one per bar.

use std::num::NonZeroU64;

use crate::text::Words;
use orchestra_core_model::{BarId, Document, GroupKind, IdMap, KeySignature, StaffId, TrackId};
use orchestra_core_time::BarIndex;
use orchestra_invariant::ok_or_bug;

use crate::beam;
use crate::cell::Options;
use crate::cell::marks::MARK_PADDING;
use crate::cell::{BeamGroup, Cell};
use crate::column::BarColumns;
use crate::dynamics;
use crate::item::{Item, Shape};
use crate::ottava;
use crate::primitive::{Barline, barline, clef, key_change, staff, time_signature};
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
    for (k, input) in bars.iter().enumerate() {
        let Some(bar_id) = doc.bars().id_at(input.bar) else {
            continue;
        };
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
            let stem_marks = stem_mark_items(cell);
            let mut moved_marks: Vec<(usize, Item)> = Vec::with_capacity(stem_marks.len());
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
                    if anchors.binary_search(&index).is_ok() {
                        moved_anchors.push((index, placed));
                    }
                    if beamed.binary_search(&index).is_ok() {
                        moved_stems.push((index, placed));
                    } else if stem_marks.binary_search(&index).is_ok() {
                        moved_marks.push((index, placed));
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
                beam::draw(group, &stems, items, &mut edges);
                clear_beam(group, &edges, &moved_marks, items);
            }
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
        let width = close_bar(&mut lists, end, barline_after(doc, input.bar), bar_id);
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
    // Which neighbouring staves belong to one instrument, where barlines run through, and the
    // row's instrument groups (F2.20a2b2).
    let links = links(doc, staves);
    let deferred = finish_row(
        (doc, words),
        (staves, &links.instrument),
        (&across, &ties),
        (&spots, force),
        &mut out,
    );
    space_staves(doc, (&spots, force), (staves.len(), &links, &deferred), out)
}

/// The vertical part of a placed row (F2.20a2a2): the distances between its staves from their
/// ink, then the dynamics deferred to stand between an instrument's staves (which may widen their
/// distance), then what crosses the space between staves or stands left of them (joined
/// barlines, the start line, brackets and sub-brackets, braces: F2.20a2b2). `staves` is the
/// number of staves, how they are linked ([`vertical::Links`]) and the deferred dynamics. O(items + staves × columns): see module `vertical`.
fn space_staves(
    doc: &Document,
    columns: (&[dynamics::Spot<'_>], f32),
    staves: (usize, &vertical::Links, &[dynamics::Deferred]),
    mut out: Vec<PlacedBar>,
) -> PlacedRow {
    let (spots, force) = columns;
    let (count, links, deferred) = staves;
    // The staves with dynamics to stand below them: their profiles are kept for `draw_between`.
    // `draw_row` defers them staff by staff, top to bottom; sorted anyway, as `gaps` needs.
    let mut keep: Vec<usize> = deferred.iter().map(|d| d.staff).collect();
    keep.sort_unstable();
    let (mut gaps, between) = vertical::gaps(&out, &links.instrument, &keep);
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
fn links(doc: &Document, staves: &[StaffId]) -> vertical::Links {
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

/// Pushes the five lines of one staff in a bar `width` staff spaces wide, in the staff's
/// coordinates. They come last, under everything: drawn first would need a second pass, and the
/// order of a display list's commands within one segment does not matter for opaque ink.
fn staff_lines(items: &mut Vec<Item>, width: f32) {
    staff(items, 0.0, width, None);
}

/// What the row draws once every bar is placed: the tuplets crossing barlines (F2.19b2), the ties
/// (F2.19b1), the slurs, which arch over all of them (F2.19b2), then the dynamics and hairpins,
/// which stand below everything of their staff (F2.19c1; `spots` and `force` tell them where
/// each bar's columns are), and last the ottava lines, outside everything of their staff, the
/// dynamics included (F2.19c2b).
fn finish_row(
    source: (&Document, &mut Words),
    staves: (&[StaffId], &[bool]),
    spanners: (&[tuplet::Part], &[tie::Placed]),
    columns: (&[dynamics::Spot<'_>], f32),
    out: &mut [PlacedBar],
) -> Vec<dynamics::Deferred> {
    let (doc, words) = source;
    let (staves, joined) = staves;
    let (across, ties) = spanners;
    let (spots, force) = columns;
    tuplet::draw_across(across, out);
    tie::draw_row(doc, staves, ties, out);
    slur::draw_row(doc, staves, out);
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

/// The items of a cell's marks on the stem side of beamed stems (F2.19a1), sorted for binary
/// search: they wait for their beam. Empty, without allocating, without such marks.
fn stem_mark_items(cell: &Cell) -> Vec<usize> {
    let mut items: Vec<usize> = cell
        .beams
        .iter()
        .flat_map(|g| g.marks.iter().map(|(item, _)| *item))
        .collect();
    items.sort_unstable();
    items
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
    let meter = ok_or_bug(doc.meter_map().meter_at(input.bar));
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
        for items in lists.iter_mut() {
            time_signature(items, x, m, None);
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
