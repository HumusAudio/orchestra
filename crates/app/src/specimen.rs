// SPDX-License-Identifier: GPL-3.0-or-later

//! # The engraving specimen (step F2.17b, decision M7)
//!
//! One screenshot that shows every primitive of `orchestra-notation-layout` at once, so that the
//! owner can check by eye what numbers cannot show: a clef sitting on the wrong line, a key
//! signature with a sharp in the wrong octave, a time signature off centre, a barline too close to
//! its dots. It is a scene of the catalogue (`engraving-specimen`), rendered by
//! `cargo xtask screenshots` like the others, but **not** shown in the guides: it is a tool for
//! checking the engraving, not something a user does.
//!
//! ## What it shows, top to bottom
//! 1. Every clef the model can hold, on one staff: G on lines 2 and 1, with the octave shifts;
//!    F on lines 4, 3 and 5, with the octave shifts; C on lines 1 to 5; percussion.
//! 2. The key signatures from seven flats to seven sharps on the four common clefs (treble, bass,
//!    alto, tenor), one row each.
//! 3. The theoretical keys of ±8 and ±14 fifths on the treble clef (decision P4).
//! 4. Time signatures, simple, compound, additive and non-binary.
//! 5. Every barline kind, the repeat ones across a system of two staves.
//!
//! Everything is laid out with fixed gaps chosen here for legibility: the real spacing between a
//! clef, a key and a time signature belongs to F2.18.

use orchestra_core_model::{Clef, ClefSign, Key, Mode, TraditionalKey};
use orchestra_core_time::Meter;
use orchestra_invariant::ok_or_bug;
use orchestra_notation_layout::item::Item;
use orchestra_notation_layout::primitive::{
    Barline, barline, clef, key_signature, staff, time_signature,
};
use orchestra_ui::{ColorToken, DisplayList, Point, Rect, SegmentId, record_items};

use crate::screenshots::SceneContext;

/// The size of the specimen scene, logical pixels.
pub(crate) const SPECIMEN_WIDTH: f32 = 1000.0;

/// See [`SPECIMEN_WIDTH`].
pub(crate) const SPECIMEN_HEIGHT: f32 = 700.0;

/// One staff space, logical pixels: 6 px, so a row of fifteen key signatures fits the width (at the
/// screenshots' scale of 2, 12 device pixels: large enough to judge every glyph).
const STAFF_SPACE: f32 = 6.0;

/// The left margin and the gap between rows, staff spaces.
const MARGIN: f32 = 3.0;

/// The vertical distance from one row's top line to the next row's, staff spaces: the staff
/// (4), room for the clefs and ledger-line accidentals above and below.
const ROW: f32 = 11.0;

/// The gap left after a clef, a key signature or a time signature, staff spaces (fixed here; real
/// spacing is F2.18's).
const GAP: f32 = 1.5;

/// A clef, or `None` for a combination the model refuses (never the case for the literal values
/// below; `ok_or_bug` makes a mistake loud in debug builds).
fn clef_of(sign: ClefSign, line: u8, octave: i8) -> Option<Clef> {
    ok_or_bug(Clef::new(sign, line, octave))
}

/// A major key with `fifths` sharps (positive) or flats (negative).
fn key_of(fifths: i8) -> Option<Key> {
    ok_or_bug(TraditionalKey::new(fifths, Mode::Major)).map(Key::Traditional)
}

/// Row 1: every clef on one staff.
fn clefs_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let mut x = MARGIN;
    let clefs = [
        (ClefSign::G, 2, 0),
        (ClefSign::G, 2, -1),
        (ClefSign::G, 2, 1),
        (ClefSign::G, 2, -2),
        (ClefSign::G, 2, 2),
        (ClefSign::G, 1, 0),
        (ClefSign::F, 4, 0),
        (ClefSign::F, 4, -1),
        (ClefSign::F, 4, 1),
        (ClefSign::F, 4, -2),
        (ClefSign::F, 4, 2),
        (ClefSign::F, 3, 0),
        (ClefSign::F, 5, 0),
        (ClefSign::C, 1, 0),
        (ClefSign::C, 2, 0),
        (ClefSign::C, 3, 0),
        (ClefSign::C, 4, 0),
        (ClefSign::C, 5, 0),
        (ClefSign::Percussion, 3, 0),
    ];
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    for (sign, line, octave) in clefs {
        if let Some(c) = clef_of(sign, line, octave) {
            x += clef(&mut row, x, c, None) + GAP + 1.0;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Rows 2–5: the key signatures from −7 to +7 on one clef, separated by barlines.
fn keys_row(items: &mut Vec<Item>, top: f32, width: f32, c: Clef) {
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    let mut x = MARGIN + clef(&mut row, MARGIN, c, None) + GAP;
    for fifths in -7..=7 {
        if let Some(key) = key_of(fifths) {
            x += key_signature(&mut row, x, key, c, None) + GAP;
            x += barline(&mut row, x, Barline::Single, &[0.0], None) + GAP;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Row 6: the theoretical keys −14, −8, +8, +14 on the treble clef.
fn theoretical_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let Some(treble) = clef_of(ClefSign::G, 2, 0) else {
        return;
    };
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    let mut x = MARGIN + clef(&mut row, MARGIN, treble, None) + GAP;
    for fifths in [-14, -8, 8, 14] {
        if let Some(key) = key_of(fifths) {
            x += key_signature(&mut row, x, key, treble, None) + GAP;
            x += barline(&mut row, x, Barline::Single, &[0.0], None) + GAP;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Row 7: time signatures.
fn meters_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let Some(treble) = clef_of(ClefSign::G, 2, 0) else {
        return;
    };
    let mut row = Vec::new();
    staff(&mut row, MARGIN, width, None);
    let mut x = MARGIN + clef(&mut row, MARGIN, treble, None) + GAP;
    let meters: [(&[u8], u16); 9] = [
        (&[4], 4),
        (&[3], 4),
        (&[2], 2),
        (&[6], 8),
        (&[12], 8),
        (&[5], 4),
        (&[4], 3),
        (&[3, 2, 2], 8),
        (&[2, 2, 3], 16),
    ];
    for (groups, denominator) in meters {
        if let Some(meter) = ok_or_bug(Meter::new(groups, denominator)) {
            x += time_signature(&mut row, x, &meter, None) + GAP;
            x += barline(&mut row, x, Barline::Single, &[0.0], None) + GAP;
        }
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Row 8: every barline kind across a system of two staves (8 staff spaces apart).
fn barlines_row(items: &mut Vec<Item>, top: f32, width: f32) {
    let tops = [0.0, 8.0];
    let mut row = Vec::new();
    for &t in &tops {
        let mut one = Vec::new();
        staff(&mut one, MARGIN, width, None);
        row.extend(one.into_iter().map(|i| i.moved(0.0, t)));
    }
    let mut x = MARGIN + 4.0;
    for kind in [
        Barline::Single,
        Barline::Double,
        Barline::Final,
        Barline::RepeatStart,
        Barline::RepeatEnd,
        Barline::RepeatBoth,
    ] {
        x += barline(&mut row, x, kind, &tops, None) + 6.0;
    }
    items.extend(row.into_iter().map(|i| i.moved(0.0, top)));
}

/// Records the specimen: a surface background and every row, in one segment.
pub(crate) fn record_engraving_specimen(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
) {
    let width = bounds.width() / STAFF_SPACE - 2.0 * MARGIN;
    let mut items = Vec::new();
    let mut top = MARGIN + 2.0;
    clefs_row(&mut items, top, width);
    for (sign, line) in [
        (ClefSign::G, 2),
        (ClefSign::F, 4),
        (ClefSign::C, 3),
        (ClefSign::C, 4),
    ] {
        top += ROW;
        if let Some(c) = clef_of(sign, line, 0) {
            keys_row(&mut items, top, width, c);
        }
    }
    top += ROW;
    theoretical_row(&mut items, top, width);
    top += ROW;
    meters_row(&mut items, top, width);
    top += ROW;
    barlines_row(&mut items, top, width);
    list.record(SegmentId(1), |rec| {
        rec.fill_rect(bounds, ColorToken::Surface);
        record_items(
            rec,
            &context.faces,
            &items,
            Point::new(bounds.x0, bounds.y0),
            STAFF_SPACE,
            ColorToken::Text,
        );
    });
}
