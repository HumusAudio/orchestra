// SPDX-License-Identifier: GPL-3.0-or-later

//! # Grace notes (step F2.19a3)
//!
//! A grace chord has no metric duration (ADR-0024 §5): it sits at an offset, before the event it
//! ornaments (`Before`) or after the one it follows (`After`, the *Nachschlag*). Consecutive grace
//! chords of one voice at one offset and side form a **group**, drawn as one small figure next to
//! a column, never as a column of its own: every grace of a group stands in that column, so
//! their x relative to it are final already in the cell, and even their beam is drawn here.
//!
//! ## The rules (owner's choices, ADR-0056 precision "Grace notes")
//! - **Size**: [`SMALL_SCALE`] (70 %, LilyPond's and MuseScore's): noteheads, accidentals,
//!   flags, the slash and the beams; lines keep their kind's thickness.
//! - **Stems up** in one voice (Gould), [`STEM_LENGTH`] × the scale long, so a grace never
//!   reads as a main note and the space below stays free. The user can force them down (F2.22c2b,
//!   ADR-0067 M9): a group takes the direction of its first forced grace, so its stems and its
//!   beam always agree; without a choice it stays up. Down stems stand on the noteheads' left, as
//!   on main notes, with down flags and the mirrored slash, `graceNoteSlashStemDown`.
//! - **Beams**: a group of two or more graces with flags shares one small beam (drawn by
//!   `crate::beam` with `BeamGroup::small`); a lone grace gets a small flag.
//! - **Slash** (acciaccatura): Bravura's `graceNoteSlashStemUp` (`graceNoteSlashStemDown` on a
//!   down stem), small, at the `graceNoteSlash` anchors of an eighth flag placed on the (first)
//!   stem's end: through the flag of a lone grace, across the first stem and the beam of a group.
//! - **Accidentals** follow the bar's state like any note, and update it (LilyPond's behaviour:
//!   graces are notes in time).
//! - **Place**: a `Before` group left of its event's column, [`GRACE_GAP`] from its notes; an
//!   `After` group left of the next column (before that column's own graces), or right of the
//!   last column when it ends the bar (the owner's choice for the *Nachschlag*).
//!
//! Chords of graces draw their noteheads in one column (seconds are not moved apart yet); dots,
//! ties and marks on graces are not drawn yet: known simplifications (the owner chose to leave
//! marks out).
//!
//! ## Cost
//! O(n) for the n noteheads of a group, plus the beam's O(stems × levels); nothing for a cell
//! without grace notes.

use orchestra_core_model::{Alteration, Clef, GraceKind, KeySignature, Pitch};

use super::{
    Gathered, accidental_glyph, flag_count, flag_glyph, key_alteration, notehead, position,
    position_y, target,
};
use crate::beam;
use crate::cell::BeamGroup;
use crate::item::{Item, ItemKind, SMALL_SCALE, Shape};
use crate::smufl::{Anchor, ENGRAVING_DEFAULTS, Glyph, Point};

/// A grace's stem length before scaling, staff spaces from the notehead's centre: the normal
/// stem's (ADR-0056 R4), so a grace looks like a small note.
pub const STEM_LENGTH: f32 = 3.5;

/// The gap between a group of graces and the notes of its column, staff spaces. Provisional.
pub const GRACE_GAP: f32 = 0.4;

/// The gap between two graces of a group (from one's notehead to the next one's accidental or
/// notehead), staff spaces. Provisional.
pub const GRACE_SPACING: f32 = 0.35;

/// The gap between a grace's accidental and its notehead, before scaling, staff spaces (the main
/// notes' `ACCIDENTAL_GAP`).
const ACCIDENTAL_GAP: f32 = 0.2;

/// What the cell needs to draw a group: the clef and key in force where it stands, and the bar's
/// accidental state, which the graces read and update.
pub(super) struct Setting<'a> {
    /// The clef in force at the group's offset.
    pub clef: Clef,
    /// The key in force there.
    pub key: KeySignature,
    /// The bar's accidental state: (diatonic index, alteration).
    pub state: &'a mut Vec<(i64, Alteration)>,
}

/// Draws a group of grace chords (in order, left to right) into `out`, starting at x = 0, and
/// returns its width (from 0 to its rightmost ink). The caller moves the items into place.
pub(super) fn draw_group(
    graces: &[&Gathered],
    setting: &mut Setting<'_>,
    out: &mut Vec<Item>,
) -> f32 {
    let k = SMALL_SCALE;
    let mut cursor = 0.0f32;
    let mut right = 0.0f32;
    // The group's direction (ADR-0067 M9): its first forced grace's, else up (Gould). One
    // direction for the whole group, so its beam and its stems never disagree.
    let up = graces.iter().find_map(|g| g.forced).unwrap_or(true);
    // The stems drawn by default (to be replaced by the beam's when the group is beamed) and the
    // flag count of each.
    let mut stems: Vec<Item> = Vec::with_capacity(graces.len());
    let mut flags: Vec<u8> = Vec::with_capacity(graces.len());
    let beamed = graces.iter().filter(|g| flag_count(g.base) > 0).count() >= 2
        && graces.iter().all(|g| flag_count(g.base) > 0);
    for grace in graces {
        let drawn = draw_one(grace, setting, cursor, up, out);
        if let Some(stem) = drawn.stem {
            stems.push(stem);
            flags.push(drawn.flags);
        }
        right = right.max(drawn.right);
        cursor = drawn.right + GRACE_SPACING;
    }
    let acciaccatura = graces
        .first()
        .and_then(|g| g.grace)
        .is_some_and(|g| g.kind == GraceKind::Acciaccatura);
    if beamed {
        let group = BeamGroup {
            stems: (0..stems.len()).collect(),
            up,
            beams: flags.into_boxed_slice(),
            marks: Box::new([]),
            small: true,
        };
        let start = out.len();
        let mut edges = Vec::new();
        beam::draw(&group, &stems, out, &mut edges);
        // The first stem the beam drew: the slash crosses it near the beam.
        let first = out
            .get(start..)
            .unwrap_or_default()
            .iter()
            .find(|i| i.kind() == ItemKind::Stem)
            .copied();
        if acciaccatura && let Some(stem) = first {
            slash(&stem, up, out);
        }
    } else {
        for (stem, count) in stems.iter().zip(&flags) {
            out.push(*stem);
            if let Some(flag) = flag_glyph(*count, up) {
                let (fx, fy) = flag_origin(stem, flag, up);
                out.push(Item::small_glyph(flag, fx, fy, stem.target()));
                right = right.max(fx + k * flag.metrics().bbox.ne.x);
            }
            if acciaccatura {
                slash(stem, up, out);
            }
        }
    }
    right
}

/// One grace chord drawn by [`draw_one`]: its default stem (if its value has one), its flag count
/// and the right edge of its noteheads.
struct Drawn {
    /// The stem, in the group's direction, before any beam.
    stem: Option<Item>,
    /// Its flags (or beams): 0 down to a quarter.
    flags: u8,
    /// The right edge of its noteheads, staff spaces from the group's start.
    right: f32,
}

/// Draws one grace chord at `cursor`: its accidentals by the bar's state (one column, left of the
/// noteheads), its noteheads and ledger lines; returns its default stem (up or down as `up` says),
/// its flags and its right edge (the stem and the flag are drawn by the caller, which knows
/// whether the group is beamed).
fn draw_one(
    grace: &Gathered,
    setting: &mut Setting<'_>,
    mut cursor: f32,
    up: bool,
    out: &mut Vec<Item>,
) -> Drawn {
    let k = SMALL_SCALE;
    let glyph = notehead(grace.base);
    let head_width = k * glyph.metrics().bbox.ne.x;
    let mut positions: Vec<(i64, u64, Pitch)> = grace
        .notes
        .iter()
        .map(|(id, pitch, _)| (position(*pitch, setting.clef), *id, *pitch))
        .collect();
    positions.sort_by_key(|(p, _, _)| *p);
    // Accidentals by the bar's state, all in one column left of the noteheads.
    let mut accidentals: Vec<(Glyph, f32, u64)> = Vec::new();
    for &(p, id, pitch) in &positions {
        let diatonic = pitch.diatonic_index();
        let in_force = setting
            .state
            .iter()
            .rev()
            .find(|(d, _)| *d == diatonic)
            .map_or_else(|| key_alteration(setting.key, pitch.step()), |(_, a)| *a);
        if in_force == pitch.alteration() {
            continue;
        }
        setting.state.push((diatonic, pitch.alteration()));
        if let Some(g) = accidental_glyph(pitch.alteration()) {
            accidentals.push((g, position_y(p), id));
        }
    }
    let accidental_width = accidentals
        .iter()
        .map(|(g, _, _)| k * g.metrics().bbox.ne.x)
        .fold(0.0f32, f32::max);
    if accidental_width > 0.0 {
        for (g, y, id) in &accidentals {
            out.push(Item::small_glyph(*g, cursor, *y, target(*id)));
        }
        cursor += accidental_width + k * ACCIDENTAL_GAP;
    }
    // Noteheads and ledger lines.
    let x = cursor;
    for &(p, id, _) in &positions {
        out.push(Item::small_glyph(glyph, x, position_y(p), target(id)));
    }
    let extension = k * ENGRAVING_DEFAULTS.leger_line_extension;
    let lowest = positions.first().map_or(4, |(p, _, _)| *p);
    let highest = positions.last().map_or(4, |(p, _, _)| *p);
    let below = (lowest..0).filter(|p| p % 2 == 0);
    let above = (9..=highest).filter(|p| p % 2 == 0);
    for p in below.chain(above) {
        out.push(Item::line(
            ItemKind::LedgerLine,
            x - extension,
            position_y(p),
            head_width + 2.0 * extension,
            target(grace.event),
        ));
    }
    // The stem: up from the lowest notehead past the highest, on the noteheads' right (the
    // `stemUpSE` anchor is its outer, right edge); or, forced down, down from the highest past
    // the lowest, on their left (`stemDownNW`, its outer, left edge), as on main notes.
    let mut stem = None;
    if grace.base >= orchestra_core_model::BaseValue::Half {
        let thickness = ItemKind::Stem.thickness();
        let (top, bottom, stem_x) = if up {
            let anchor = glyph
                .metrics()
                .anchor(Anchor::StemUpSe)
                .unwrap_or(Point::new(glyph.metrics().bbox.ne.x, 0.0));
            // SMuFL's y grows upwards, ours downwards.
            let root = position_y(lowest) - k * anchor.y;
            let end = position_y(highest) - k * STEM_LENGTH;
            (end, root, x + k * anchor.x - thickness / 2.0)
        } else {
            let anchor = glyph
                .metrics()
                .anchor(Anchor::StemDownNw)
                .unwrap_or(Point::new(0.0, 0.0));
            let root = position_y(highest) - k * anchor.y;
            let end = position_y(lowest) + k * STEM_LENGTH;
            (root, end, x + k * anchor.x + thickness / 2.0)
        };
        stem = Some(Item::line(
            ItemKind::Stem,
            stem_x,
            top,
            bottom - top,
            target(grace.event),
        ));
    }
    Drawn {
        stem,
        flags: flag_count(grace.base),
        right: x + head_width,
    }
}

/// Where a small flag's origin goes for the stem `stem`: on an up stem its `stemUpNW` anchor at
/// the stem's top-left corner, on a down stem (`up` false, F2.22c2b) its `stemDownSW` anchor at
/// the stem's bottom-left corner, scaled. In both cases the anchor names the stem's left edge at
/// its free end, so one formula serves: our y grows downwards, SMuFL's upwards, and the anchor's
/// y is the flag origin's height above that corner.
fn flag_origin(stem: &Item, flag: Glyph, up: bool) -> (f32, f32) {
    let k = SMALL_SCALE;
    let (anchor, end_y) = if up {
        (Anchor::StemUpNw, stem.y())
    } else {
        (Anchor::StemDownSw, stem.bounds().3)
    };
    let Point { x: fx, y: fy } = flag
        .metrics()
        .anchor(anchor)
        .unwrap_or(Point::new(0.0, 0.0));
    let stem_left = stem.x() - ItemKind::Stem.thickness() / 2.0;
    (stem_left - k * fx, end_y + k * fy)
}

/// Draws an acciaccatura's slash on the stem `stem`: Bravura's slash glyph, small, placed at the
/// slash anchor of an eighth flag on that stem, as SMuFL intends. On an up stem the glyph is
/// `graceNoteSlashStemUp` with its origin (its south-west corner) at the flag's
/// `graceNoteSlashSW`; on a down stem (`up` false, F2.22c2b) it is `graceNoteSlashStemDown`,
/// whose origin is its north-west corner (its box lies below its origin), at the flag's
/// `graceNoteSlashNW`. Without the anchor (never for Bravura) nothing is drawn.
fn slash(stem: &Item, up: bool, out: &mut Vec<Item>) {
    let k = SMALL_SCALE;
    let (flag, anchor, glyph) = if up {
        (
            Glyph::Flag8thUp,
            Anchor::GraceNoteSlashSw,
            Glyph::GraceNoteSlashStemUp,
        )
    } else {
        (
            Glyph::Flag8thDown,
            Anchor::GraceNoteSlashNw,
            Glyph::GraceNoteSlashStemDown,
        )
    };
    let Some(Point { x: sx, y: sy }) = flag.metrics().anchor(anchor) else {
        return;
    };
    let (fx, fy) = flag_origin(stem, flag, up);
    // SMuFL's y grows upwards, ours downwards.
    out.push(Item::small_glyph(
        glyph,
        fx + k * sx,
        fy - k * sy,
        stem.target(),
    ));
}

/// The vertical extent of drawn items: (top, bottom), for the cell's `top` and `bottom`.
pub(super) fn extent(items: &[Item]) -> (f32, f32) {
    items
        .iter()
        .filter(|i| !matches!(i.shape(), Shape::GlyphUpwards(_)))
        .map(Item::bounds)
        .fold((f32::MAX, f32::MIN), |(t, b), (_, it, _, ib)| {
            (t.min(it), b.max(ib))
        })
}
