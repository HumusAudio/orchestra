// SPDX-License-Identifier: GPL-3.0-or-later

//! # Beams: drawn where the stems' x are final (step F2.18c1, decisions B2–B6)
//!
//! A cell (S1) knows which chords share a beam ([`BeamGroup`]) and gives each a default stem, but
//! not where its stems will stand: a beam's slope and every stem's length depend on the final x of
//! the columns, which only the placement of a row of bars knows (ADR-0056 EG1: S4). [`draw`] takes
//! a group's stems at their final x and returns the beams and the stems that meet them.
//!
//! ## The rules v0 (precision of ADR-0056, F2.18c1)
//! - **Slope (B2).** The beam follows the direction from the first to the last stem's default end:
//!   its total rise is half their vertical distance, at most one staff space either way. It is
//!   **horizontal** when the two ends are level, or when the group is concave: an inner stem's end
//!   lies farther out (towards the beam's side) than both outer ones. LilyPond chooses slopes by a
//!   scored search ("quanting") whose rules its manual does not give; this rule is simpler,
//!   declared, and tunable without changing the format.
//! - **Height (B3).** The beam is moved, keeping its slope, until every stem is at least as long,
//!   from its notehead to the outer beam, as LilyPond's `beamed-lengths` ask for its number of
//!   beams: 3.26, 3.5 and 3.6 staff spaces for one, two and three or more. Then every stem runs
//!   to the primary beam's centre line, inside the beam, so no corner shows past its edge.
//! - **Secondary beams (B4).** Beam k (k ≥ 2) lies (k − 1) × (thickness + gap) from the first,
//!   towards the noteheads, with Bravura's thickness (0.5) and gap (0.25): 0.75 staff spaces. It
//!   joins every run of neighbouring stems that both have at least k beams.
//! - **Beamlets (B5).** A stem alone at level k gets a stub of beam: the smaller of 1.1 staff
//!   spaces and 75 % of the distance to its neighbour (LilyPond's `beamlet-default-length` and
//!   `beamlet-max-length-proportion`), pointing **right** on the group's first stem and **left**
//!   otherwise (a dotted eighth and a sixteenth: the sixteenth's stub points to the eighth).
//!
//! Beams use the [`ItemKind::Beam`] item (16 bytes, rise in 1/16 staff space, B1); stems are
//! computed from the **stored** rise, so they meet the drawn beam exactly.
//!
//! ## Cost
//! O(stems × beams) per group: a few passes over a handful of stems.

use std::num::NonZeroU64;

use crate::cell::{BeamGroup, Cell};
use crate::item::{Item, ItemKind, SMALL_SCALE, Shape};
use crate::smufl::ENGRAVING_DEFAULTS;

/// Stem lengths under a beam, by number of beams (1, 2, 3 or more), staff spaces from the
/// notehead to the outermost beam: LilyPond's `Stem.details.beamed-lengths`.
const BEAMED_LENGTHS: [f32; 3] = [3.26, 3.5, 3.6];

/// The largest total rise of a beam, staff spaces (B2).
const MAX_RISE: f32 = 1.0;

/// A beamlet's longest length, staff spaces (LilyPond's `beamlet-default-length`).
const BEAMLET_LENGTH: f32 = 1.1;

/// A beamlet's longest length as a fraction of the distance to the neighbouring stem (LilyPond's
/// `beamlet-max-length-proportion`).
const BEAMLET_PROPORTION: f32 = 0.75;

/// One stem of a group at its final place.
#[derive(Debug, Clone, Copy)]
struct Stem {
    /// The stem's centre x.
    x: f32,
    /// Where it meets its noteheads (its root).
    root: f32,
    /// Where its default (unbeamed) stem ended: the group's slope follows these.
    end: f32,
    /// How many beams it carries.
    beams: u8,
    /// Its model target (the chord's event).
    target: Option<NonZeroU64>,
}

/// Draws the beams of `group` into `out`, with the stems that meet them. `stem_items` are the
/// group's stems already moved to their final place (in `group.stems` order). Draws nothing when
/// the group has fewer than two stems.
///
/// When the group carries stem-side marks, `edges` receives, for each stem in order, the y of the
/// beams' **outer edge** above or below it (the primary beam's edge away from the noteheads): what
/// those marks must clear (F2.19a1). It is cleared first; it stays empty for a group without marks
/// or with fewer than two stems, so the usual group costs nothing more (a reused vector, filled
/// only when needed, instead of a new one per group: measured on the row benchmark).
pub(crate) fn draw(
    group: &BeamGroup,
    stem_items: &[Item],
    out: &mut Vec<Item>,
    edges: &mut Vec<f32>,
) {
    edges.clear();
    let up = group.up;
    let stems: Vec<Stem> = stem_items
        .iter()
        .zip(&group.beams)
        .filter_map(|(item, &beams)| {
            let Shape::Line { length, .. } = item.shape() else {
                return None;
            };
            let (top, bottom) = (item.y(), item.y() + length);
            let (root, end) = if up { (bottom, top) } else { (top, bottom) };
            Some(Stem {
                x: item.x(),
                root,
                end,
                beams,
                target: item.target(),
            })
        })
        .collect();
    let (Some(first), Some(last)) = (stems.first(), stems.last()) else {
        return;
    };
    if stems.len() < 2 {
        return;
    }

    // B2: the slope. "Outward" is up for up stems (smaller y), down for down stems.
    let outward = |a: f32, b: f32| if up { a < b } else { a > b };
    let concave = stems.get(1..stems.len() - 1).is_some_and(|inner| {
        inner
            .iter()
            .any(|s| outward(s.end, first.end) && outward(s.end, last.end))
    });
    let wanted = if concave {
        0.0
    } else {
        ((last.end - first.end) / 2.0).clamp(-MAX_RISE, MAX_RISE)
    };
    let span = last.x - first.x;
    // The rise as the item will store it, so the stems below meet the drawn beam.
    let rise = Item::stored_rise(wanted);
    let slope = if span > 0.0 { rise / span } else { 0.0 };

    // B3: the height. `outer(x)` is the beam's outer edge (where the stems end) at x; it starts
    // at `y0` on the first stem. Each stem asks the edge to be at least its beamed length away
    // from its root, on the beam's side.
    // A grace notes' group is drawn at their scale (F2.19a3): stem lengths, thickness, gaps.
    let scale = if group.small { SMALL_SCALE } else { 1.0 };
    let length_for = |beams: u8| {
        scale
            * BEAMED_LENGTHS
                .get(usize::from(beams.saturating_sub(1)).min(2))
                .copied()
                .unwrap_or(3.5)
    };
    let y0 = stems
        .iter()
        .map(|s| {
            let at_stem = slope * (s.x - first.x);
            if up {
                s.root - length_for(s.beams) - at_stem
            } else {
                s.root + length_for(s.beams) - at_stem
            }
        })
        .fold(if up { f32::MAX } else { f32::MIN }, |acc, y| {
            if up { acc.min(y) } else { acc.max(y) }
        });
    // Round the start like the item will, so stems and beam agree to the unit.
    let y0 = crate::item::to_spaces(crate::item::to_units(y0));
    let outer = |x: f32| y0 + slope * (x - first.x);

    // The stems, from their roots into the primary beam, ending on its centre line: ending them
    // exactly on the outer edge left a corner of the stem outside a sloped beam once both were
    // rounded to pixels (seen by the owner, F2.18c1). Inside the beam the end is always covered.
    let into_beam = if up { 1.0 } else { -1.0 } * scale * ENGRAVING_DEFAULTS.beam_thickness / 2.0;
    for s in &stems {
        let edge = outer(s.x) + into_beam;
        let (top, bottom) = if up { (edge, s.root) } else { (s.root, edge) };
        out.push(Item::line(ItemKind::Stem, s.x, top, bottom - top, s.target));
    }

    draw_levels(&stems, up, (y0, slope, first.x), scale, out);
    if !group.marks.is_empty() {
        edges.extend(stems.iter().map(|s| outer(s.x)));
    }
}

/// Draws the beams of every level (B4) and the beamlets (B5) of a group whose outer edge starts at
/// `y0` on the stem at `x0` and rises by `slope` per staff space (`line` is `(y0, slope, x0)`),
/// at `scale` (1, or [`SMALL_SCALE`] for grace notes).
fn draw_levels(stems: &[Stem], up: bool, line: (f32, f32, f32), scale: f32, out: &mut Vec<Item>) {
    let (y0, slope, x0) = line;
    let outer = |x: f32| y0 + slope * (x - x0);
    // The beams, level by level. A beam covers its stems fully: from the left edge of
    // its first stem to the right edge of its last one.
    let thickness = scale * ENGRAVING_DEFAULTS.beam_thickness;
    let level_step = thickness + scale * ENGRAVING_DEFAULTS.beam_spacing;
    let half_stem = ItemKind::Stem.thickness() / 2.0;
    let towards_notes = if up { 1.0 } else { -1.0 };
    let levels = stems.iter().map(|s| s.beams).max().unwrap_or(1);
    for level in 1..=levels {
        // Centre-line offset of this level from the outer edge, towards the noteheads.
        let offset = towards_notes * (thickness / 2.0 + f32::from(level - 1) * level_step);
        let has = |s: &Stem| s.beams >= level;
        let mut k = 0;
        while k < stems.len() {
            let Some(s) = stems.get(k) else { break };
            if !has(s) {
                k += 1;
                continue;
            }
            // The run of neighbouring stems with this level.
            let mut end = k;
            while stems.get(end + 1).is_some_and(has) {
                end += 1;
            }
            let (from, to) = if end > k {
                let last_in_run = stems.get(end).map_or(s.x, |e| e.x);
                (s.x - half_stem, last_in_run + half_stem)
            } else {
                // A beamlet: right on the group's first stem, left otherwise.
                let neighbour = if k == 0 {
                    stems.get(1)
                } else {
                    stems.get(k - 1)
                };
                let distance = neighbour.map_or(scale * BEAMLET_LENGTH, |n| (n.x - s.x).abs());
                let length = (scale * BEAMLET_LENGTH).min(BEAMLET_PROPORTION * distance);
                if k == 0 {
                    (s.x - half_stem, s.x + length)
                } else {
                    (s.x - length, s.x + half_stem)
                }
            };
            let y_from = outer(from) + offset;
            let y_to = outer(to) + offset;
            let beam = if scale < 1.0 {
                Item::small_beam(from, y_from, to - from, y_to - y_from, s.target)
            } else {
                Item::beam(from, y_from, to - from, y_to - y_from, s.target)
            };
            out.push(beam);
            k = end + 1;
        }
    }
}

/// The items of a cell's marks on the stem side of beamed stems (F2.19a1), sorted for binary
/// search: they wait for their beam. Empty, without allocating, without such marks. Shared by the
/// row, which holds them back, and by the cell's sum of its ink (F2.20a3c), which leaves them out.
pub(crate) fn stem_mark_items(cell: &Cell) -> Vec<usize> {
    let mut items: Vec<usize> = cell
        .beams
        .iter()
        .flat_map(|g| g.marks.iter().map(|(item, _)| *item))
        .collect();
    items.sort_unstable();
    items
}

/// The stem items a cell's beam groups replace: their indices, to skip when copying the cell.
pub(crate) fn beamed_stems(cell: &Cell) -> Vec<usize> {
    let mut all: Vec<usize> = cell
        .beams
        .iter()
        .flat_map(|g| g.stems.iter().copied())
        .collect();
    all.sort_unstable();
    all
}
