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
//!   drawn as a path so its sloped edges are anti-aliased.
//! - All **glyphs** of the call become one glyph run of Bravura, at a size of four staff spaces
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

use orchestra_notation_layout::item::{Item, ItemKind, Shape};
use orchestra_text::{FaceId, Faces, GlyphBox};

use crate::draw::geometry::Point;
use crate::draw::list::Recorder;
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
    for item in items {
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

    // Beams: a parallelogram around the centre line, half the beam's thickness above and below
    // (vertical sides, as engravers draw them). A path, not snapped to pixels: a sloped edge is
    // smooth only with anti-aliasing (ADR-0039 D7).
    let half = ItemKind::Beam.thickness() / 2.0;
    for item in items {
        if let Shape::Beam { length, rise } = item.shape() {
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

    // Then every glyph in one run. The run's box: the union of the SMuFL boxes of the glyphs
    // drawn, relative to each origin (SMuFL's y is upwards, the text box's downwards).
    let mut extent: Option<GlyphBox> = None;
    for item in items {
        if let Shape::Glyph(glyph) = item.shape() {
            let b = glyph.metrics().bbox;
            let this = GlyphBox {
                left: b.sw.x * staff_space,
                top: -b.ne.y * staff_space,
                right: b.ne.x * staff_space,
                bottom: -b.sw.y * staff_space,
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
    let glyphs = items.iter().filter_map(|item| match item.shape() {
        Shape::Glyph(glyph) => {
            let id = faces.glyph_for_char(FaceId::Bravura, glyph.code_point())?;
            Some((id, at(item.x(), item.y())))
        }
        Shape::Line { .. } | Shape::Beam { .. } => None,
    });
    // One em of a SMuFL font is four staff spaces.
    recorder.glyphs(FaceId::Bravura, 4.0 * staff_space, face_box, glyphs, paint);
}
