// SPDX-License-Identifier: GPL-3.0-or-later

//! The list of glyphs in `smufl` checked against the font itself (decision M2 of F2.17).
//!
//! Our names and code points are written by hand (the SMuFL file that maps them is not
//! redistributed, see the module docs). So every one is checked: Bravura must have a glyph at
//! the code point, and the box of that glyph's outline must equal the box `Bravura.json` gives
//! for the name. Two different symbols practically never share a box to 0.01 staff spaces, so a
//! wrong code point (a flag down where a flag up was meant, a natural for a sharp) fails here.
//!
//! The rest are properties of the lists and spot checks of numbers anyone can look up in
//! `Bravura.json`.

use std::collections::HashSet;

use orchestra_notation_layout::smufl::{Anchor, BRAVURA_VERSION, ENGRAVING_DEFAULTS, Glyph, Point};
use orchestra_text::{FaceId, Faces};

/// How far the outline's box may be from the metadata's, in staff spaces. `Faces::glyph_box`
/// encloses the outline's control points as well as its points, so on a curve it can exceed the
/// ink: measured with fontTools on every listed glyph, at most 0.004 staff spaces (2026-12-03).
const TOLERANCE: f32 = 0.01;

/// The same tolerance for the brace alone (F2.20a2a2). It is four staff spaces tall and its long
/// curves end in control points further from the ink than any other glyph's: fontTools gives an
/// ink box bottom of -0.0025 and a control box bottom of -0.012 staff spaces (2026-12-07), and
/// `glyph_box` reads -0.0156. Still far below what would tell one SMuFL symbol from another.
const BRACE_TOLERANCE: f32 = 0.02;

/// The size at which outlines are read: one em of a SMuFL font is four staff spaces, so at four
/// pixels per em one pixel is one staff space and the box comes out directly in staff spaces.
const STAFF_SPACES_PER_EM: f32 = 4.0;

#[test]
fn every_code_point_draws_the_glyph_its_name_says() {
    let faces = Faces::bundled().expect("the bundled fonts parse");
    for glyph in Glyph::ALL {
        let name = glyph.name();
        let id = faces
            .glyph_for_char(FaceId::Bravura, glyph.code_point())
            .unwrap_or_else(|| panic!("Bravura has no glyph at the code point of {name}"));
        let ink = faces
            .glyph_box(FaceId::Bravura, id, STAFF_SPACES_PER_EM)
            .expect("the outline reads")
            .unwrap_or_else(|| panic!("{name} has an empty outline"));
        // `glyph_box` uses the text axes (y grows downwards: `top` is negative above the
        // baseline); SMuFL's y grows upwards, so the bottom-left corner is (left, -bottom).
        let outline_sw = Point::new(ink.left, -ink.bottom);
        let outline_ne = Point::new(ink.right, -ink.top);
        let meta = glyph.metrics().bbox;
        let tolerance = if *glyph == Glyph::Brace {
            BRACE_TOLERANCE
        } else {
            TOLERANCE
        };
        for (outline, table, corner) in [(outline_sw, meta.sw, "SW"), (outline_ne, meta.ne, "NE")] {
            assert!(
                (outline.x - table.x).abs() <= tolerance
                    && (outline.y - table.y).abs() <= tolerance,
                "{name} ({:04X}): the font's {corner} corner is {outline:?}, the metadata says \
                 {table:?}",
                u32::from(glyph.code_point())
            );
        }
    }
}

#[test]
fn names_and_code_points_are_unique_and_smufl() {
    let mut names = HashSet::new();
    let mut code_points = HashSet::new();
    for glyph in Glyph::ALL {
        assert!(names.insert(glyph.name()), "{} listed twice", glyph.name());
        assert!(
            code_points.insert(glyph.code_point()),
            "{glyph:?} listed twice"
        );
        // SMuFL's recommended glyphs live in the Private Use Area, U+E000–U+F8FF.
        assert!(
            ('\u{E000}'..='\u{F8FF}').contains(&glyph.code_point()),
            "{} is outside the Private Use Area",
            glyph.name()
        );
    }
    let anchors: HashSet<&str> = Anchor::ALL.iter().map(|a| a.name()).collect();
    assert_eq!(anchors.len(), Anchor::COUNT, "anchor names are unique");
}

#[test]
fn the_table_has_the_numbers_of_bravura_json() {
    // Spot checks, copied from Bravura.json 1.482 by hand: if the generator ever read the wrong
    // key or swapped the axes, these fail even though the table matches its own generator.
    assert_eq!(BRAVURA_VERSION, "1.482");
    let g = Glyph::GClef.metrics();
    assert_eq!(g.bbox.sw, Point::new(0.0, -2.632));
    assert_eq!(g.bbox.ne, Point::new(2.684, 4.392));
    let head = Glyph::NoteheadBlack.metrics();
    assert_eq!(head.anchor(Anchor::StemUpSe), Some(Point::new(1.18, 0.168)));
    assert_eq!(
        head.anchor(Anchor::StemDownNw),
        Some(Point::new(0.0, -0.168))
    );
    assert_eq!(head.anchor(Anchor::CutOutNe), None);
    assert_eq!(ENGRAVING_DEFAULTS.staff_line_thickness, 0.13);
    assert_eq!(ENGRAVING_DEFAULTS.stem_thickness, 0.12);
    assert_eq!(ENGRAVING_DEFAULTS.thick_barline_thickness, 0.5);
}
