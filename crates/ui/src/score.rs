// SPDX-License-Identifier: GPL-3.0-or-later

//! # Engraved items into the display list (step F2.17b, decision P3)
//!
//! `orchestra-notation-layout` produces [`Item`]s: SMuFL glyphs and lines in staff spaces, y
//! downwards, local coordinates (its `item` module). This module records them into a display-list
//! segment at a given origin and staff size. It is the one bridge between engraving and drawing;
//! the notation view (F2.21) will call it once per engraved system (ADR-0056 EG7), the specimen
//! screenshot of F2.17b calls it today.
//!
//! ## How each item becomes a command
//! - A **line** becomes a line command with butt caps: its length along its direction, its kind's
//!   thickness (Bravura's engraving defaults) as the stroke width, centred on the item's
//!   coordinate; the renderer rounds that width once to device pixels (ADR-0039 D7), so every line
//!   of a kind has the same thickness on screen.
//! - A **beam** becomes a filled parallelogram around its centre line (Bravura's beam thickness),
//!   drawn as a path so its sloped edges are anti-aliased. A grace note's small beam and each line
//!   of a **hairpin** (F2.19c1) are drawn the same way, with their own kind's thickness.
//! - A glyph **turned upwards** (an arpeggio's wavy segments, step F2.19a1) becomes a filled
//!   path: its outline, from `orchestra-text`, turned a quarter turn anticlockwise point by point.
//!   The drawing layer has no rotation (ADR-0039: a transform is a scale and an offset), and
//!   these glyphs are rare, so drawing their outline here is cheaper than a new kind of command.
//! - A **brace** (F2.20a2a2) becomes a filled path too: Bravura's `brace` outline at its item's
//!   scale (one staff tall in the font, scaled to the staves it joins), placed upright.
//! - A **slur** (F2.19b2) is two items, its ends then its peak: the same crescent, its height
//!   read from the peak.
//! - A **tie** (F2.19b1) becomes a filled crescent between two cubic curves, Bravura's tie
//!   thickness at its ends and its middle.
//! - Small glyphs (grace notes, F2.19a3) become a second run at [`SMALL_SCALE`] of the size.
//! - **Text glyphs** (the score's words, F2.19d1, ADR-0057) become one glyph run of the score's
//!   text face, Source Serif 4 Italic, at [`TEXT_EM`] staff spaces per em: the engraver shaped
//!   them, so each item already holds its glyph ID and its origin.
//! - All other **glyphs** of the call become one glyph run of Bravura, at a size of four staff spaces
//!   per em (one em of a SMuFL font is four staff spaces). The run's bounds, which the display
//!   list uses for damage and culling, come from the SMuFL boxes of the glyphs actually drawn,
//!   never from Bravura's face box (2.75 em × 3.9 em, which made one note redraw seven times more
//!   than needed in F2.07c).
//!
//! The colour is the caller's: the score's own colour tokens (ink and paper, ADR-0014 §4) arrive
//! with the notation view.
//!
//! ## Cost
//! O(items): one cmap lookup per glyph (a binary search in Bravura's table), one line per
//! line, no allocation beyond the display list's own arenas.

use orchestra_notation_layout::item::{Item, ItemKind, SMALL_SCALE, Shape, tie_height};
use orchestra_notation_layout::smufl::{ENGRAVING_DEFAULTS, Glyph};
use orchestra_notation_layout::text::{TEXT_ASCENT, TEXT_DESCENT, TEXT_EM};
use orchestra_text::{FaceId, Faces, GlyphBox, GlyphId, OutlineSink};

use crate::draw::geometry::Point;
use crate::draw::list::{PathBuilder, Recorder};
use crate::draw::paint::{FillRule, Paint, StrokeStyle};

/// Records `items` into `recorder`, with the items' (0, 0) at `origin` (logical pixels) and one
/// staff space measuring `staff_space` logical pixels. A non-positive or non-finite staff space
/// records nothing.
pub fn record_items(
    recorder: &mut Recorder<'_>,
    faces: &Faces,
    items: &[Item],
    origin: Point,
    staff_space: f32,
    paint: impl Into<Paint> + Copy,
) {
    record_items_where(recorder, faces, items, origin, staff_space, paint, &|_| {
        true
    });
}

/// [`record_items`] for the items `keep` accepts only (F2.21c2a, ADR-0063 SL4): the notation view
/// records a system's unselected items in `ink` and then its selected ones in `ink-selected`, two
/// calls over the same list, so no list of the selected items is ever built (no allocation while
/// recording). A slur is kept or dropped as a whole: `keep` is asked about its ends' item, and its
/// peak (the next item) only gives its height.
///
/// # Cost
/// As [`record_items`], plus one call of `keep` per item and pass (a few passes, one per kind of
/// shape). `keep` is a generic closure, not a `&dyn Fn`: each caller gets its own copy of this
/// function with the filter inlined, so [`record_items`]' filter that keeps everything costs
/// nothing at all. A `&dyn Fn` cost an indirect call per item and pass, which the benchmarks of
/// the notation view measured at 6–12 % of a scroll or zoom step even with nothing selected.
pub fn record_items_where(
    recorder: &mut Recorder<'_>,
    faces: &Faces,
    items: &[Item],
    origin: Point,
    staff_space: f32,
    paint: impl Into<Paint> + Copy,
    keep: &impl Fn(&Item) -> bool,
) {
    if !staff_space.is_finite() || staff_space <= 0.0 {
        return;
    }
    // From staff spaces (item coordinates) to logical pixels.
    let at = |x: f32, y: f32| Point::new(origin.x + x * staff_space, origin.y + y * staff_space);

    // Lines first, each one a straight line command with butt caps. Not a filled rectangle: the
    // renderer snaps a rectangle's two edges to device pixels one by one, so a stem 1.7 device
    // pixels wide came out 1 or 2 pixels wide depending on where it fell (seen by the owner on the
    // continuous view, F2.18b1). A horizontal or vertical line is snapped by rounding its width
    // **once** and centring it (ADR-0039 D7): every stem, staff line and barline of a kind gets
    // the same thickness on screen.
    for item in items.iter().filter(|i| keep(i)) {
        if let Shape::Line { kind, length } = item.shape() {
            let (x, y) = (item.x(), item.y());
            let (from, to) = if kind.is_horizontal() {
                (at(x, y), at(x + length, y))
            } else {
                (at(x, y), at(x, y + length))
            };
            let stroke = StrokeStyle::new(kind.thickness() * staff_space);
            recorder.line(from, to, stroke, paint);
        }
    }

    // Beams, and the lines of hairpins (F2.19c1, `Shape::Beam` too): a parallelogram around the
    // centre line, half the kind's thickness above and below
    // (vertical sides, as engravers draw them). A path, not snapped to pixels: a sloped edge is
    // smooth only with anti-aliasing (ADR-0039 D7).
    for item in items.iter().filter(|i| keep(i)) {
        if let Shape::Beam { length, rise } = item.shape() {
            // Each beam's own thickness: a grace note's is smaller (F2.19a3).
            let half = item.kind().thickness() / 2.0;
            let (x, y) = (item.x(), item.y());
            let corners = [
                at(x, y - half),
                at(x + length, y + rise - half),
                at(x + length, y + rise + half),
                at(x, y + half),
            ];
            recorder.fill_path(FillRule::NonZero, paint, |path| {
                let mut points = corners.iter();
                if let Some(first) = points.next() {
                    path.move_to(first.x, first.y);
                }
                for p in points {
                    path.line_to(p.x, p.y);
                }
                path.close();
            });
        }
    }

    // Ties (F2.19b1): each a filled crescent between two cubic curves, Bravura's tie thickness
    // at its ends and its middle (ADR-0039: paths are anti-aliased).
    record_curves(recorder, items, &at, paint, keep);

    // Glyphs turned upwards: each one a filled path of its outline, turned.
    for item in items.iter().filter(|i| keep(i)) {
        if let Shape::GlyphUpwards(glyph) = item.shape() {
            let Some(id) = faces.glyph_for_char(FaceId::Bravura, glyph.code_point()) else {
                continue;
            };
            let origin = at(item.x(), item.y());
            recorder.fill_path(FillRule::NonZero, paint, |path| {
                let mut sink = Upwards { path, origin };
                // A glyph the font cannot draw (never for Bravura's own glyphs, checked by the
                // layout's font test) leaves the path empty: nothing is drawn.
                let _ = faces.draw_outline(FaceId::Bravura, id, 4.0 * staff_space, &mut sink);
            });
        }
    }

    // Braces (F2.20a2a2): the glyph's outline at the brace's scale, its top at the item's point.
    for item in items.iter().filter(|i| keep(i)) {
        if let Shape::Brace { scale, .. } = item.shape() {
            let Some(id) = faces.glyph_for_char(FaceId::Bravura, Glyph::Brace.code_point()) else {
                continue;
            };
            // The SMuFL origin (baseline) is the ink's top plus the glyph's height above it.
            let above = Glyph::Brace.metrics().bbox.ne.y * scale;
            let origin = at(item.x(), item.y() + above);
            recorder.fill_path(FillRule::NonZero, paint, |path| {
                let mut sink = Upright { path, origin };
                let _ =
                    faces.draw_outline(FaceId::Bravura, id, 4.0 * staff_space * scale, &mut sink);
            });
        }
    }

    // Then the glyphs in two runs: full size, and small (grace notes, F2.19a3) at their scale.
    // Each run's box is the union of the SMuFL boxes of its glyphs, relative to each origin
    // (SMuFL's y is upwards, the text box's downwards).
    record_glyphs(recorder, faces, items, &at, (staff_space, 1.0), paint, keep);
    record_glyphs(
        recorder,
        faces,
        items,
        &at,
        (staff_space, SMALL_SCALE),
        paint,
        keep,
    );
    record_text(recorder, items, &at, staff_space, paint, keep);
}

/// Records the text glyphs of `items`: the score's words in its italic text face (F2.19d1) as one
/// glyph run, and the instruments' names in the upright one (F2.22e3a) as another, both at
/// [`TEXT_EM`] staff spaces per em. A run's box is the union of its glyphs' boxes relative to each
/// origin: their advance across, the face's ascent and descent up and down (what the engraver uses
/// for collisions too). Nothing is recorded for a face without glyphs, or whose glyphs `keep`
/// refuses.
///
/// # Cost
/// One pass over the items finds the widest glyph of **both** faces, reading only each item's kind;
/// a second pass runs for a face only when it has glyphs. Nearly every list has none (the names
/// stand in a system's first bar alone), and this runs for every list in sight at every frame: a
/// pass per face, as F2.22e3a first had, cost 9 % of a scroll step.
fn record_text(
    recorder: &mut Recorder<'_>,
    items: &[Item],
    at: &dyn Fn(f32, f32) -> Point,
    staff_space: f32,
    paint: impl Into<Paint> + Copy,
    keep: &impl Fn(&Item) -> bool,
) {
    // The widest advance of each face, `None` without glyphs: the words', then the names'.
    let mut widest: [Option<f32>; 2] = [None, None];
    for item in items {
        // The kind first: it is one byte, while `keep` and `shape` cost a call per item.
        if !matches!(item.kind(), ItemKind::TextGlyph | ItemKind::NameGlyph) || !keep(item) {
            continue;
        }
        if let Shape::TextGlyph {
            advance, upright, ..
        } = item.shape()
        {
            let [words, names] = &mut widest;
            let right = if upright { names } else { words };
            *right = Some(right.map_or(advance, |r| r.max(advance)));
        }
    }
    let size = TEXT_EM * staff_space;
    let [words, names] = widest;
    for (face, kind, right) in [
        (FaceId::SourceSerifItalic, ItemKind::TextGlyph, words),
        (FaceId::SourceSerifRegular, ItemKind::NameGlyph, names),
    ] {
        let Some(right) = right else {
            continue;
        };
        let face_box = GlyphBox {
            left: 0.0,
            top: -TEXT_ASCENT * size,
            right: right * staff_space,
            bottom: TEXT_DESCENT * size,
        };
        let glyphs = items
            .iter()
            .filter(|i| i.kind() == kind && keep(i))
            .filter_map(|item| match item.shape() {
                Shape::TextGlyph { id, .. } => {
                    Some((GlyphId(u32::from(id)), at(item.x(), item.y())))
                }
                _ => None,
            });
        recorder.glyphs(face, size, face_box, glyphs, paint);
    }
}

/// Records the ties (F2.19b1) and slurs (F2.19b2) of `items` that `keep` accepts, each a filled
/// crescent.
fn record_curves(
    recorder: &mut Recorder<'_>,
    items: &[Item],
    at: &dyn Fn(f32, f32) -> Point,
    paint: impl Into<Paint> + Copy,
    keep: &impl Fn(&Item) -> bool,
) {
    let tie_thickness = (
        ENGRAVING_DEFAULTS.tie_endpoint_thickness,
        ENGRAVING_DEFAULTS.tie_midpoint_thickness,
    );
    let slur_thickness = (
        ENGRAVING_DEFAULTS.slur_endpoint_thickness,
        ENGRAVING_DEFAULTS.slur_midpoint_thickness,
    );
    // Enumerated over the whole list (not a filtered one): a slur's peak is found by its index.
    for (k, item) in items.iter().enumerate().filter(|(_, i)| keep(i)) {
        match item.shape() {
            Shape::Tie {
                above,
                length,
                rise,
            } => record_curve(
                recorder,
                at,
                &Curve {
                    start: (item.x(), item.y()),
                    size: (length, rise),
                    height: tie_height(length),
                    above,
                    thickness: tie_thickness,
                },
                paint,
            ),
            // A slur's height (F2.19b2): how far its peak, the next item, stands from the middle
            // of the line between its ends. A slur without its peak (never built so) is skipped.
            Shape::Slur {
                above,
                length,
                rise,
            } => {
                let Some(peak) = items
                    .get(k + 1)
                    .filter(|p| matches!(p.shape(), Shape::SlurPeak))
                else {
                    continue;
                };
                let chord_middle = item.y() + rise / 2.0;
                let height = if above {
                    chord_middle - peak.y()
                } else {
                    peak.y() - chord_middle
                };
                record_curve(
                    recorder,
                    at,
                    &Curve {
                        start: (item.x(), item.y()),
                        size: (length, rise),
                        height,
                        above,
                        thickness: slur_thickness,
                    },
                    paint,
                );
            }
            _ => {}
        }
    }
}

/// A curve to fill: a tie or a slur, in staff spaces.
struct Curve {
    /// Its start.
    start: (f32, f32),
    /// Its length to the right and its rise downwards to the other end.
    size: (f32, f32),
    /// How far its centre line's middle stands from the line between its ends.
    height: f32,
    /// Whether it curves upwards.
    above: bool,
    /// Its thickness at the ends and in the middle (Bravura's tie or slur values).
    thickness: (f32, f32),
}

/// Records a tie or a slur as a filled crescent.
///
/// # The shape
/// A cubic Bézier through both ends with its two control points a third and two thirds along,
/// raised by 4/3 of the wanted height (a cubic's middle reaches 3/4 of its control points'
/// offset). The outer curve is raised by half the middle thickness more, the inner one by half
/// less, and the two ends are split by the end thickness: Bravura's tie or slur thicknesses
/// (0.1 at the ends, 0.22 in the middle, staff spaces).
fn record_curve(
    recorder: &mut Recorder<'_>,
    at: &dyn Fn(f32, f32) -> Point,
    curve: &Curve,
    paint: impl Into<Paint> + Copy,
) {
    let ((x, y), (length, rise)) = (curve.start, curve.size);
    let up = if curve.above { -1.0 } else { 1.0 };
    let (end, middle) = (curve.thickness.0 / 2.0, curve.thickness.1 / 2.0);
    // A point of the curve at `t` of the length (0, 1/3, 2/3, 1), offset by `lift` across.
    let point = |t: f32, lift: f32| at(x + t * length, y + t * rise + up * lift);
    let controls = |extra: f32| 4.0 / 3.0 * (curve.height + extra);
    recorder.fill_path(FillRule::NonZero, paint, |path| {
        // Outer curve, left to right.
        let p0 = point(0.0, end);
        path.move_to(p0.x, p0.y);
        let (c1, c2, p3) = (
            point(1.0 / 3.0, controls(middle)),
            point(2.0 / 3.0, controls(middle)),
            point(1.0, end),
        );
        path.cubic_to(c1.x, c1.y, c2.x, c2.y, p3.x, p3.y);
        // Inner curve, right to left.
        let q3 = point(1.0, -end);
        path.line_to(q3.x, q3.y);
        let (d2, d1, q0) = (
            point(2.0 / 3.0, controls(-middle)),
            point(1.0 / 3.0, controls(-middle)),
            point(0.0, -end),
        );
        path.cubic_to(d2.x, d2.y, d1.x, d1.y, q0.x, q0.y);
        path.close();
    });
}

/// Records the glyphs of `items` that `keep` accepts, drawn at `scale` (1 or [`SMALL_SCALE`]), as
/// one glyph run; nothing if there are none. `sizes` is (`staff_space`, `scale`). One em of a SMuFL
/// font is four staff spaces, times the scale.
fn record_glyphs(
    recorder: &mut Recorder<'_>,
    faces: &Faces,
    items: &[Item],
    at: &dyn Fn(f32, f32) -> Point,
    sizes: (f32, f32),
    paint: impl Into<Paint> + Copy,
    keep: &impl Fn(&Item) -> bool,
) {
    let (staff_space, scale) = sizes;
    // Exact comparison: an item's scale is one of two constants, never computed.
    #[expect(
        clippy::float_cmp,
        reason = "the scale is one of two literal constants"
    )]
    let of_scale = |item: &Item| item.scale() == scale && keep(item);
    let size = staff_space * scale;
    let mut extent: Option<GlyphBox> = None;
    for item in items.iter().filter(|i| of_scale(i)) {
        if let Shape::Glyph(glyph) = item.shape() {
            let b = glyph.metrics().bbox;
            let this = GlyphBox {
                left: b.sw.x * size,
                top: -b.ne.y * size,
                right: b.ne.x * size,
                bottom: -b.sw.y * size,
            };
            extent = Some(match extent {
                None => this,
                Some(e) => GlyphBox {
                    left: e.left.min(this.left),
                    top: e.top.min(this.top),
                    right: e.right.max(this.right),
                    bottom: e.bottom.max(this.bottom),
                },
            });
        }
    }
    let Some(face_box) = extent else {
        return;
    };
    let glyphs = items
        .iter()
        .filter(|i| of_scale(i))
        .filter_map(|item| match item.shape() {
            Shape::Glyph(glyph) => {
                let id = faces.glyph_for_char(FaceId::Bravura, glyph.code_point())?;
                Some((id, at(item.x(), item.y())))
            }
            _ => None,
        });
    recorder.glyphs(FaceId::Bravura, 4.0 * size, face_box, glyphs, paint);
}

/// An [`OutlineSink`] adding a glyph's outline to a path upright, at `origin`: a brace's
/// (F2.20a2a2), drawn as a path because it is scaled to its staves.
///
/// The outline arrives in logical pixels, y down, relative to the glyph's origin (as for
/// [`Upwards`]): it only moves to `origin`.
struct Upright<'p, 'a> {
    /// The path being built.
    path: &'p mut PathBuilder<'a>,
    /// Where the glyph's origin goes, logical pixels.
    origin: Point,
}

impl Upright<'_, '_> {
    /// One point of the outline, moved to the origin.
    fn place(&self, x: f32, y: f32) -> (f32, f32) {
        (self.origin.x + x, self.origin.y + y)
    }
}

impl OutlineSink for Upright<'_, '_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.place(x, y);
        self.path.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.place(x, y);
        self.path.line_to(x, y);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (cx, cy) = self.place(cx, cy);
        let (x, y) = self.place(x, y);
        self.path.quad_to(cx, cy, x, y);
    }

    fn cubic_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        let (c1x, c1y) = self.place(c1x, c1y);
        let (c2x, c2y) = self.place(c2x, c2y);
        let (x, y) = self.place(x, y);
        self.path.cubic_to(c1x, c1y, c2x, c2y, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}

/// An [`OutlineSink`] that turns a glyph's outline a quarter turn anticlockwise around its origin
/// and adds it to a path, at `origin`.
///
/// The outline arrives in logical pixels, y down, relative to the glyph's origin. Turning the
/// page's picture anticlockwise sends a point to the right of the origin upwards and a point below
/// it to the right: (ox, oy) becomes (origin.x + oy, origin.y − ox) (see
/// `ItemKind::GlyphUpwards`, which states the same in SMuFL's y-up axes).
struct Upwards<'p, 'a> {
    /// The path being built.
    path: &'p mut PathBuilder<'a>,
    /// Where the glyph's origin goes, logical pixels.
    origin: Point,
}

impl Upwards<'_, '_> {
    /// One point of the outline, turned and moved to the origin.
    fn turn(&self, x: f32, y: f32) -> (f32, f32) {
        (self.origin.x + y, self.origin.y - x)
    }
}

impl OutlineSink for Upwards<'_, '_> {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.turn(x, y);
        self.path.move_to(x, y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.turn(x, y);
        self.path.line_to(x, y);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let (cx, cy) = self.turn(cx, cy);
        let (x, y) = self.turn(x, y);
        self.path.quad_to(cx, cy, x, y);
    }

    fn cubic_to(&mut self, c1x: f32, c1y: f32, c2x: f32, c2y: f32, x: f32, y: f32) {
        let (c1x, c1y) = self.turn(c1x, c1y);
        let (c2x, c2y) = self.turn(c2x, c2y);
        let (x, y) = self.turn(x, y);
        self.path.cubic_to(c1x, c1y, c2x, c2y, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}
