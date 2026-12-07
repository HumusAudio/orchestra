// SPDX-License-Identifier: GPL-3.0-or-later

//! # The marks written on a chord or a rest (step F2.19a1)
//!
//! Articulations, ornaments, fermatas, single-note tremolos and arpeggios (ADR-0024 §6): every
//! mark the model keeps on a chord, placed by the rules the owner chose in F2.19a1 (Gould,
//! *Behind Bars*; precision "Chord marks" of ADR-0056). All of them are local to the chord, so
//! they belong to the cell (S1); the one exception is a mark on the **stem side** of a beamed
//! chord, whose final height depends on the beam, which only the row knows (S4): the cell places
//! it beyond the default stem and records it in the chord's beam group, and the row moves it
//! beyond the beam if needed (owner's choice, see `crate::line`).
//!
//! ## The rules
//! - **Sides.** The *notehead side* is the side opposite the stem: below the chord when the stem
//!   points up, above when it points down. The *stem side* marks (marcato, ornaments, fermata) are
//!   always **above the staff** in one voice.
//! - **Close marks** (staccato, staccatissimo, spiccato, tenuto, portato), on the notehead side,
//!   closest to the notehead, in that order outwards. Inside the staff each one sits **in a
//!   space**, never on a line, and in the first space the notehead leaves free: the next space
//!   beyond a note in a space (one staff space away), the second space beyond a note on a line
//!   (one and a half away: the adjacent space is half covered by the notehead; LilyPond's
//!   quantised script positions give the same). When that space is outside the staff the marks
//!   stack beyond the staff and the noteheads with [`MARK_PADDING`].
//! - **Accents** (accent, soft accent, stress, unstress), on the notehead side, **outside the
//!   staff**, after the close marks. An accent is about a staff space tall: it does not fit a space
//!   between two lines without touching them.
//! - **Stem side marks** above the staff, outwards in this order: marcato, ornament (with the
//!   small accidental of a trill's auxiliary note above it), fermata (always the outermost, as
//!   Gould asks). They clear the staff, the chord's own ink (stem, flag, ledger lines,
//!   accidentals) and the notehead side marks when those are above too.
//! - **Tremolo strokes** cross the stem, centred between the noteheads and the stem's end; a
//!   chord without a stem (a whole note) gets them on the stem side, clear of the notehead.
//! - **Arpeggio**: a wavy line left of the chord and of its accidentals, from below the lowest
//!   notehead to above the highest, made of SMuFL's segments turned upwards (`GlyphUpwards`), with
//!   the arrow at its top (up) or bottom (down). The non-arpeggio sign is a thin square bracket.
//! - Every mark is **centred on the notehead** (on the stem for tremolo strokes).
//! - **Several voices on a staff** (F2.20a1, V7, Gould): in a voiced cell every mark of a chord
//!   (close marks, accents, then marcato, ornament, fermata, outwards in that order) goes on the
//!   **stem side**, beyond the stem's end and outside the staff: above an up-stem voice, below a
//!   down-stem one, with the *below* glyphs (a fermata below is SMuFL's own glyph; ornaments have
//!   one form). A beamed chord's marks wait for its beam in the row, above or below. A down-stem
//!   voice's rest carries its fermata below. Tremolo strokes and arpeggios do not change.
//!
//! The distances are provisional, like the spacing's before F2.18c1: tuned by eye on the
//! continuous view.
//!
//! ## Cost
//! O(marks + items of the chord): a pass over the chord's items for its ink, then constant work
//! per mark. No allocation unless a mark sits on the stem side of a beamed chord.

use orchestra_core_model::{
    Alteration, Arpeggio, Articulation, ArticulationSet, Fermata, Ornament,
};

use super::{Draft, position_y, target};
use crate::item::{Item, ItemKind, Shape};
use crate::smufl::{Anchor, Glyph};

/// The gap between a mark and what it stands next to (a notehead, the staff, another mark), staff
/// spaces. Provisional.
pub const MARK_PADDING: f32 = 0.25;

/// The gap between an arpeggio and what is right of it (an accidental or the noteheads), staff
/// spaces. Provisional.
pub const ARPEGGIO_GAP: f32 = 0.3;

/// How far an arpeggio reaches beyond the centre of its outermost noteheads, staff spaces: the
/// half notehead plus a little more. Provisional.
pub const ARPEGGIO_REACH: f32 = 0.75;

/// The length of a non-arpeggio bracket's hooks, staff spaces. Provisional.
pub const BRACKET_HOOK: f32 = 0.4;

/// The gap between tremolo strokes on a chord without a stem and its notehead, staff spaces.
pub const TREMOLO_GAP: f32 = 0.5;

/// The marks a chord or a rest carries, copied from the model when the cell gathers its events.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Marks {
    /// Accents, staccatos…
    pub articulations: ArticulationSet,
    /// A trill, a turn, a mordent or a tremolo.
    pub ornament: Option<Ornament>,
    /// A fermata (also on a rest).
    pub fermata: Option<Fermata>,
    /// An arpeggio sign.
    pub arpeggio: Option<Arpeggio>,
}

impl Marks {
    /// Whether there is nothing to draw.
    pub(super) fn is_empty(&self) -> bool {
        self.articulations.is_empty()
            && self.ornament.is_none()
            && self.fermata.is_none()
            && self.arpeggio.is_none()
    }
}

/// What the marks of one chord need to know about the chord just engraved.
pub(super) struct Chord {
    /// The chord's event, the marks' target.
    pub event: u64,
    /// Where the chord's items start in [`Cell::items`]: its ink is everything from there.
    pub first_item: usize,
    /// The x of the noteheads' centre (the unmoved column of noteheads).
    pub centre: f32,
    /// The staff positions of the lowest and the highest notehead (half spaces above the bottom
    /// line).
    pub lowest: i64,
    /// See `lowest`.
    pub highest: i64,
    /// Whether the stem points up (the notehead side is then below).
    pub up: bool,
    /// The stem item, if the chord has one.
    pub stem: Option<usize>,
    /// Whether the chord is in a beam group (its stem's end is moved by the row).
    pub beamed: bool,
    /// The room already taken left of the column's x (accidentals, a notehead moved left).
    pub left: f32,
    /// Whether the cell is voiced (F2.20a1, V7): every mark on the stem side.
    pub voiced: bool,
}

/// The close marks in order outwards from the notehead, with their above and below glyphs.
const CLOSE: [(Articulation, Glyph, Glyph); 5] = [
    (
        Articulation::Staccato,
        Glyph::ArticStaccatoAbove,
        Glyph::ArticStaccatoBelow,
    ),
    (
        Articulation::Staccatissimo,
        Glyph::ArticStaccatissimoAbove,
        Glyph::ArticStaccatissimoBelow,
    ),
    (
        Articulation::Spiccato,
        Glyph::ArticStaccatissimoStrokeAbove,
        Glyph::ArticStaccatissimoStrokeBelow,
    ),
    (
        Articulation::Tenuto,
        Glyph::ArticTenutoAbove,
        Glyph::ArticTenutoBelow,
    ),
    (
        Articulation::Portato,
        Glyph::ArticTenutoStaccatoAbove,
        Glyph::ArticTenutoStaccatoBelow,
    ),
];

/// The accents in order outwards, after the close marks.
const ACCENTS: [(Articulation, Glyph, Glyph); 4] = [
    (
        Articulation::Accent,
        Glyph::ArticAccentAbove,
        Glyph::ArticAccentBelow,
    ),
    (
        Articulation::SoftAccent,
        Glyph::ArticSoftAccentAbove,
        Glyph::ArticSoftAccentBelow,
    ),
    (
        Articulation::Stress,
        Glyph::ArticStressAbove,
        Glyph::ArticStressBelow,
    ),
    (
        Articulation::Unstress,
        Glyph::ArticUnstressAbove,
        Glyph::ArticUnstressBelow,
    ),
];

/// The vertical ink of an item: (top, bottom), staff spaces downwards (see [`Item::bounds`]).
fn ink(item: &Item) -> (f32, f32) {
    let (_, top, _, bottom) = item.bounds();
    (top, bottom)
}

/// The x that centres `glyph` (its SMuFL box) on `centre`.
fn centred(glyph: Glyph, centre: f32) -> f32 {
    let b = glyph.metrics().bbox;
    centre - f32::midpoint(b.sw.x, b.ne.x)
}

/// Places `glyph` centred on `centre` with its near edge `MARK_PADDING` beyond `edge` (below it
/// when `below`, above otherwise); returns its item index and its far edge.
fn stack(
    cell: &mut Draft,
    glyph: Glyph,
    centre: f32,
    edge: f32,
    below: bool,
    event: u64,
) -> (usize, f32) {
    let b = glyph.metrics().bbox;
    // Our y grows downwards and SMuFL's upwards: a glyph at y covers y − ne.y … y − sw.y.
    let (y, far) = if below {
        let y = edge + MARK_PADDING + b.ne.y;
        (y, y - b.sw.y)
    } else {
        let y = edge - MARK_PADDING + b.sw.y;
        (y, y - b.ne.y)
    };
    let index = push(
        cell,
        Item::glyph(glyph, centred(glyph, centre), y, target(event)),
    );
    (index, far)
}

/// Pushes an item and widens the cell's vertical extent with its ink; returns its index.
fn push(cell: &mut Draft, item: Item) -> usize {
    let (top, bottom) = ink(&item);
    cell.top = cell.top.min(top);
    cell.bottom = cell.bottom.max(bottom);
    cell.items.push(item);
    cell.items.len() - 1
}

/// Draws the marks of a chord just engraved (see the module docs). Returns the room now taken
/// left of the column's x (larger than `chord.left` with an arpeggio) and the items placed on the
/// stem side of a **beamed** chord, which the row moves beyond the beam.
pub(super) fn draw_on_chord(cell: &mut Draft, marks: Marks, chord: &Chord) -> (f32, Vec<usize>) {
    let mut stem_side = Vec::new();
    if marks.is_empty() {
        return (chord.left, stem_side);
    }
    // The chord's own ink, before any mark: its stem, flag, ledger lines and accidentals.
    let (ink_top, ink_bottom) = cell
        .items
        .get(chord.first_item..)
        .unwrap_or_default()
        .iter()
        .map(ink)
        .fold((f32::MAX, f32::MIN), |(t, b), (it, ib)| {
            (t.min(it), b.max(ib))
        });
    if chord.voiced {
        stem_side_voiced(cell, marks, chord, (ink_top, ink_bottom), &mut stem_side);
        return (draw_tremolo_and_arpeggio(cell, marks, chord), stem_side);
    }
    let below = chord.up;
    let edge = notehead_side(cell, marks, chord, (ink_top, ink_bottom));

    // Stem side marks, above the staff, clear of everything drawn so far.
    let mut top = ink_top.min(0.0);
    if !below {
        top = top.min(edge);
    }
    let above = |cell: &mut Draft, glyph: Glyph, top: &mut f32, stem_side: &mut Vec<usize>| {
        let (index, far) = stack(cell, glyph, chord.centre, *top, false, chord.event);
        *top = far;
        // A beamed chord with its stem up: its beam is above, and only the row knows where.
        if below && chord.beamed {
            stem_side.push(index);
        }
    };
    if marks.articulations.contains(Articulation::Marcato) {
        above(cell, Glyph::ArticMarcatoAbove, &mut top, &mut stem_side);
    }
    if let Some(ornament) = marks.ornament
        && let Some(glyph) = ornament_glyph(ornament)
    {
        above(cell, glyph, &mut top, &mut stem_side);
        if let Ornament::Trill {
            auxiliary: Some(alteration),
        } = ornament
            && let Some(small) = small_accidental(alteration)
        {
            above(cell, small, &mut top, &mut stem_side);
        }
    }
    if let Some(fermata) = marks.fermata {
        above(
            cell,
            fermata_glyph(fermata, false),
            &mut top,
            &mut stem_side,
        );
    }
    (draw_tremolo_and_arpeggio(cell, marks, chord), stem_side)
}

/// Draws a chord's tremolo strokes across its stem and its arpeggio left of everything; returns
/// the room now taken left of the column's x.
fn draw_tremolo_and_arpeggio(cell: &mut Draft, marks: Marks, chord: &Chord) -> f32 {
    if let Some(Ornament::Tremolo(strokes)) = marks.ornament {
        draw_tremolo(cell, chord, strokes.get());
    }
    match marks.arpeggio {
        Some(Arpeggio::NonArpeggio) => draw_bracket(cell, chord),
        Some(kind) => draw_arpeggio(cell, chord, kind),
        None => chord.left,
    }
}

/// Draws every mark of a chord of a voiced cell on its stem side (V7, see the module docs):
/// stacked outwards from beyond the chord's own ink (`chord_ink`, its stem and flag included) and
/// the staff, in the order close marks, accents, marcato, ornament (with a trill's small
/// accidental), fermata. A beamed chord's marks are added to `stem_side`, for the row to move
/// beyond the beam.
///
/// O(marks).
fn stem_side_voiced(
    cell: &mut Draft,
    marks: Marks,
    chord: &Chord,
    chord_ink: (f32, f32),
    stem_side: &mut Vec<usize>,
) {
    let (ink_top, ink_bottom) = chord_ink;
    let below = !chord.up;
    let mut edge = if below {
        ink_bottom.max(4.0)
    } else {
        ink_top.min(0.0)
    };
    let mut put = |cell: &mut Draft, glyph: Glyph, edge: &mut f32| {
        let (index, far) = stack(cell, glyph, chord.centre, *edge, below, chord.event);
        *edge = far;
        if chord.beamed {
            stem_side.push(index);
        }
    };
    for (articulation, above_glyph, below_glyph) in CLOSE.into_iter().chain(ACCENTS) {
        if marks.articulations.contains(articulation) {
            put(
                cell,
                if below { below_glyph } else { above_glyph },
                &mut edge,
            );
        }
    }
    if marks.articulations.contains(Articulation::Marcato) {
        let glyph = if below {
            Glyph::ArticMarcatoBelow
        } else {
            Glyph::ArticMarcatoAbove
        };
        put(cell, glyph, &mut edge);
    }
    if let Some(ornament) = marks.ornament
        && let Some(glyph) = ornament_glyph(ornament)
    {
        // Below the staff the small accidental of a trill's auxiliary note stays next to the
        // trill sign, so it is drawn first (nearer the notes); above, after it.
        let small = match ornament {
            Ornament::Trill {
                auxiliary: Some(alteration),
            } => small_accidental(alteration),
            _ => None,
        };
        if below && let Some(small) = small {
            put(cell, small, &mut edge);
        }
        put(cell, glyph, &mut edge);
        if !below && let Some(small) = small {
            put(cell, small, &mut edge);
        }
    }
    if let Some(fermata) = marks.fermata {
        put(cell, fermata_glyph(fermata, below), &mut edge);
    }
}

/// Draws the close marks and the accents on the notehead side of a chord (see the module docs)
/// and returns that side's outer edge afterwards (the extreme notehead's edge if there are none).
/// `chord_ink` is the chord's own (top, bottom) before any mark.
fn notehead_side(cell: &mut Draft, marks: Marks, chord: &Chord, chord_ink: (f32, f32)) -> f32 {
    let (ink_top, ink_bottom) = chord_ink;
    let below = chord.up;
    // Close marks, on the notehead side: in the spaces of the staff, then stacked outside.
    let extreme = if below { chord.lowest } else { chord.highest };
    let step: i64 = if below { -2 } else { 2 };
    // The first space the extreme notehead leaves free: the next one for a note in a space (odd
    // position, two positions away), the one after the adjacent space for a note on a line (even
    // position, three positions away: the adjacent space is half covered by the notehead, found
    // by eye on the continuous view, F2.19a1).
    let mut space = if extreme.rem_euclid(2) == 1 {
        extreme + step
    } else {
        extreme + step + step / 2
    };
    // The notehead side's outer edge so far: the extreme notehead's edge.
    let mut edge = if below {
        position_y(chord.lowest) + 0.5
    } else {
        position_y(chord.highest) - 0.5
    };
    for (articulation, above_glyph, below_glyph) in CLOSE {
        if !marks.articulations.contains(articulation) {
            continue;
        }
        let glyph = if below { below_glyph } else { above_glyph };
        if (1..=7).contains(&space) {
            // Inside the staff: centred in the space.
            let b = glyph.metrics().bbox;
            let y = position_y(space) + f32::midpoint(b.ne.y, b.sw.y);
            let index = push(
                cell,
                Item::glyph(glyph, centred(glyph, chord.centre), y, target(chord.event)),
            );
            let (top, bottom) = cell.items.get(index).map_or((y, y), ink);
            edge = if below {
                edge.max(bottom)
            } else {
                edge.min(top)
            };
            space += step;
        } else {
            // Outside the staff: clear of the staff's outer line as well as of the noteheads.
            let near = if below { edge.max(4.0) } else { edge.min(0.0) };
            let (_, far) = stack(cell, glyph, chord.centre, near, below, chord.event);
            edge = far;
        }
    }

    // Accents, on the notehead side, outside the staff.
    let staff_edge = if below { 4.0 } else { 0.0 };
    for (articulation, above_glyph, below_glyph) in ACCENTS {
        if !marks.articulations.contains(articulation) {
            continue;
        }
        let glyph = if below { below_glyph } else { above_glyph };
        let near = if below {
            edge.max(staff_edge).max(ink_bottom)
        } else {
            edge.min(staff_edge).min(ink_top)
        };
        let (_, far) = stack(cell, glyph, chord.centre, near, below, chord.event);
        edge = far;
    }
    edge
}

/// Draws a fermata above a rest whose glyph is the last item pushed (`first_item` its index), or
/// below it for a rest of a down-stem voice in a voiced cell (`below`, V7).
pub(super) fn draw_on_rest(
    cell: &mut Draft,
    marks: Marks,
    first_item: usize,
    event: u64,
    below: bool,
) {
    let Some(fermata) = marks.fermata else {
        return;
    };
    let Some(rest) = cell.items.get(first_item).copied() else {
        return;
    };
    let (rest_top, rest_bottom) = ink(&rest);
    let centre = match rest.shape() {
        Shape::Glyph(glyph) => {
            let b = glyph.metrics().bbox;
            rest.x() + f32::midpoint(b.sw.x, b.ne.x)
        }
        _ => rest.x(),
    };
    let edge = if below {
        rest_bottom.max(4.0)
    } else {
        rest_top.min(0.0)
    };
    stack(
        cell,
        fermata_glyph(fermata, below),
        centre,
        edge,
        below,
        event,
    );
}

/// The glyph of an ornament drawn above the staff; `None` for a tremolo (drawn on the stem).
const fn ornament_glyph(ornament: Ornament) -> Option<Glyph> {
    Some(match ornament {
        Ornament::Trill { .. } => Glyph::OrnamentTrill,
        Ornament::Turn => Glyph::OrnamentTurn,
        Ornament::InvertedTurn => Glyph::OrnamentTurnInverted,
        Ornament::Mordent => Glyph::OrnamentMordent,
        Ornament::UpperMordent => Glyph::OrnamentShortTrill,
        Ornament::Tremolo(_) => return None,
    })
}

/// The small accidental above a trill for its auxiliary note: flat, natural or sharp. A double
/// or microtonal alteration has no small glyph in our list and is not drawn (`None`), a known
/// simplification.
fn small_accidental(alteration: Alteration) -> Option<Glyph> {
    let semitones = alteration.semitones();
    if !semitones.is_integer() {
        return None;
    }
    match semitones.numerator() {
        -1 => Some(Glyph::AccidentalFlatSmall),
        0 => Some(Glyph::AccidentalNaturalSmall),
        1 => Some(Glyph::AccidentalSharpSmall),
        _ => None,
    }
}

/// The glyph of a fermata: above the staff, or below it for a down-stem voice (`below`, V7).
const fn fermata_glyph(fermata: Fermata, below: bool) -> Glyph {
    match (fermata, below) {
        (Fermata::Short, false) => Glyph::FermataShortAbove,
        (Fermata::Normal, false) => Glyph::FermataAbove,
        (Fermata::Long, false) => Glyph::FermataLongAbove,
        (Fermata::VeryLong, false) => Glyph::FermataVeryLongAbove,
        (Fermata::Short, true) => Glyph::FermataShortBelow,
        (Fermata::Normal, true) => Glyph::FermataBelow,
        (Fermata::Long, true) => Glyph::FermataLongBelow,
        (Fermata::VeryLong, true) => Glyph::FermataVeryLongBelow,
    }
}

/// The glyph of a tremolo of `strokes` strokes (1–4, as the model guarantees).
const fn tremolo_glyph(strokes: u8) -> Glyph {
    match strokes {
        1 => Glyph::Tremolo1,
        2 => Glyph::Tremolo2,
        3 => Glyph::Tremolo3,
        _ => Glyph::Tremolo4,
    }
}

/// Draws tremolo strokes: across the stem, centred between the noteheads and the stem's end; on
/// a chord without a stem, on the stem's side, `TREMOLO_GAP` clear of the notehead.
fn draw_tremolo(cell: &mut Draft, chord: &Chord, strokes: u8) {
    let glyph = tremolo_glyph(strokes);
    let b = glyph.metrics().bbox;
    let stem = chord
        .stem
        .and_then(|i| cell.items.get(i).copied())
        .and_then(|item| match item.shape() {
            Shape::Line { length, .. } => Some((item.x(), item.y(), item.y() + length)),
            _ => None,
        });
    let (x, centre_y) = if let Some((x, top, bottom)) = stem {
        // The free part of the stem: between the noteheads and the stem's end.
        let centre = if chord.up {
            f32::midpoint(position_y(chord.highest) - 0.5, top)
        } else {
            (position_y(chord.lowest) + 0.5 + bottom) / 2.0
        };
        (x, centre)
    } else {
        let half = (b.ne.y - b.sw.y) / 2.0;
        let centre = if chord.up {
            position_y(chord.highest) - 0.5 - TREMOLO_GAP - half
        } else {
            position_y(chord.lowest) + 0.5 + TREMOLO_GAP + half
        };
        (chord.centre, centre)
    };
    let y = centre_y + f32::midpoint(b.ne.y, b.sw.y);
    push(
        cell,
        Item::glyph(glyph, centred(glyph, x), y, target(chord.event)),
    );
}

/// The segments of an arpeggio's wavy line from bottom to top, for a line `length` staff spaces
/// long: an arrow first for a downward arpeggio (its tip at the bottom), plain segments, an arrow
/// last for an upward one (tip at the top). Segments follow each other at their `repeatOffset`
/// anchor (the advance of one wave).
fn arpeggio_segments(kind: Arpeggio, length: f32) -> Vec<Glyph> {
    let step = |glyph: Glyph| {
        glyph
            .metrics()
            .anchor(Anchor::RepeatOffset)
            .map_or(glyph.metrics().advance, |p| p.x)
            .max(0.1)
    };
    let plain = Glyph::WiggleArpeggiatoUp;
    let (first, last) = match kind {
        Arpeggio::Up => (None, Some(Glyph::WiggleArpeggiatoUpArrow)),
        Arpeggio::Down => (Some(Glyph::WiggleArpeggiatoDownArrow), None),
        Arpeggio::Plain | Arpeggio::NonArpeggio => (None, None),
    };
    let arrows: f32 = first.into_iter().chain(last).map(step).sum();
    // Enough plain waves to cover what the arrows leave, at least one.
    let waves = ((length - arrows).max(0.0) / step(plain)).ceil().max(1.0);
    // A chord spans a few staff spaces: a handful of waves (the cast is exact and bounded).
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a positive whole number of waves, at most a few dozen"
    )]
    let waves = waves.min(256.0) as usize;
    first
        .into_iter()
        .chain(std::iter::repeat_n(plain, waves))
        .chain(last)
        .collect()
}

/// Draws an arpeggio's wavy line left of the chord; returns the room now taken on the left.
fn draw_arpeggio(cell: &mut Draft, chord: &Chord, kind: Arpeggio) -> f32 {
    let bottom = position_y(chord.lowest) + ARPEGGIO_REACH;
    let top = position_y(chord.highest) - ARPEGGIO_REACH;
    let segments = arpeggio_segments(kind, bottom - top);
    // Across the line (the glyphs' y before turning, x after): the widest extent of the segments
    // used. A point (gx, gy) of a glyph lands at x − gy, so the right edge is x − min(gy) and the
    // left edge x − max(gy).
    let (min_gy, max_gy) = segments.iter().fold((f32::MAX, f32::MIN), |(lo, hi), g| {
        let b = g.metrics().bbox;
        (lo.min(b.sw.y), hi.max(b.ne.y))
    });
    let right = -(chord.left + ARPEGGIO_GAP);
    let x = right + min_gy;
    let mut y = bottom;
    for glyph in segments {
        push(cell, Item::glyph_upwards(glyph, x, y, target(chord.event)));
        let advance = glyph
            .metrics()
            .anchor(Anchor::RepeatOffset)
            .map_or(glyph.metrics().advance, |p| p.x);
        y -= advance;
    }
    -(x - max_gy)
}

/// Draws a non-arpeggio bracket left of the chord: a thin vertical line with hooks to the right at
/// both ends; returns the room now taken on the left.
fn draw_bracket(cell: &mut Draft, chord: &Chord) -> f32 {
    let bottom = position_y(chord.lowest) + ARPEGGIO_REACH;
    let top = position_y(chord.highest) - ARPEGGIO_REACH;
    let x = -(chord.left + ARPEGGIO_GAP) - BRACKET_HOOK;
    let id = target(chord.event);
    push(
        cell,
        Item::line(ItemKind::BracketVertical, x, top, bottom - top, id),
    );
    push(
        cell,
        Item::line(ItemKind::BracketHorizontal, x, top, BRACKET_HOOK, id),
    );
    push(
        cell,
        Item::line(ItemKind::BracketHorizontal, x, bottom, BRACKET_HOOK, id),
    );
    -x + ItemKind::BracketVertical.thickness() / 2.0
}
