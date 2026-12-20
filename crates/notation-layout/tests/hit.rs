// SPDX-License-Identifier: GPL-3.0-or-later

//! What a point of a placed system touches (F2.21c2a, ADR-0063 SL1), on the plain reference
//! score with every system of its page view placed:
//!
//! - A point at the centre of every notehead finds that notehead's note (or its unison twin of
//!   another voice): a symbol wins over the stems, ledger lines, slurs and ties around it.
//! - A point at the centre of every other item with an ID finds an item that covers the point (the
//!   same, or a smaller one on top of it).
//! - Every point between two staves belongs to the nearer one; points left and right of the row
//!   fall in its first and last bar.
//! - Far from any ink nothing is hit, but the bar and the staff are still found.
#![expect(
    clippy::expect_used,
    reason = "test helpers: a missing object fails the test"
)]

use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::hit::hit;
use orchestra_notation_layout::item::{Item, Shape};
use orchestra_notation_layout::line::{PlacedRow, PrefixGaps};
use orchestra_notation_layout::page::{PageGeometry, PageView};
use orchestra_notation_layout::smufl::Glyph;
use orchestra_notation_layout::text::Words;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_text::Faces;

/// The placed rows of the plain normal score's page view.
fn rows() -> Vec<PlacedRow> {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    let faces = Faces::bundled().expect("the bundled faces parse");
    let mut words = Words::new(&faces);
    let view = PageView::new(
        &doc,
        &engraver,
        &mut words,
        PageGeometry::default(),
        PrefixGaps::default(),
    );
    view.systems()
        .iter()
        .map(|s| s.row.clone().expect("an eager view places every system"))
        .collect()
}

/// The centre of `item`'s ink box in its row: the box moved by its bar's x and its staff's top.
fn centre(item: &Item, bar_x: f32, staff_top: f32) -> (f32, f32) {
    let (left, top, right, bottom) = item.bounds();
    (
        bar_x + f32::midpoint(left, right),
        staff_top + f32::midpoint(top, bottom),
    )
}

/// Whether `glyph` is a notehead.
fn is_notehead(glyph: Glyph) -> bool {
    format!("{glyph:?}").starts_with("Notehead")
}

#[test]
fn every_notehead_is_found_at_its_centre() {
    let mut heads = 0;
    for row in rows().iter().take(4) {
        for bar in &row.bars {
            for (items, top) in bar.staves.iter().zip(&row.staff_tops) {
                for item in items {
                    let (Shape::Glyph(glyph), Some(target)) = (item.shape(), item.target()) else {
                        continue;
                    };
                    if !is_notehead(glyph) {
                        continue;
                    }
                    let (x, y) = centre(item, bar.x, *top);
                    let found = hit(row, x, y, 0.25).expect("a row with bars and staves");
                    // A unison of two voices draws two identical noteheads at the same place
                    // (F2.20a1): either is a right answer, and the one drawn last wins.
                    let twins: Vec<_> = items
                        .iter()
                        .filter(|other| {
                            other.bounds() == item.bounds()
                                && matches!(other.shape(), Shape::Glyph(glyph) if is_notehead(glyph))
                        })
                        .filter_map(Item::target)
                        .collect();
                    assert!(
                        found
                            .target
                            .is_some_and(|t| t == target || twins.contains(&t)),
                        "notehead at ({x}, {y}): {:?} instead of {target}",
                        found.target
                    );
                    heads += 1;
                }
            }
        }
    }
    assert!(
        heads > 100,
        "the first systems hold many noteheads ({heads})"
    );
}

#[test]
fn every_item_with_an_id_is_covered_where_it_is() {
    for row in rows().iter().take(4) {
        for bar in &row.bars {
            for (items, top) in bar.staves.iter().zip(&row.staff_tops) {
                for item in items {
                    if item.target().is_none() || matches!(item.shape(), Shape::SlurPeak) {
                        continue;
                    }
                    let (x, y) = centre(item, bar.x, *top);
                    let found = hit(row, x, y, 0.0).expect("a row with bars and staves");
                    assert!(found.target.is_some(), "an item with an ID at ({x}, {y})");
                }
            }
        }
    }
}

#[test]
fn bars_and_staves_cover_the_whole_row() {
    let rows = rows();
    let row = rows
        .iter()
        .find(|r| r.staff_tops.len() > 1)
        .expect("a row of several staves");
    let last_bar = row.bars.len() - 1;
    let last_staff = row.staff_tops.len() - 1;
    // Left of the row, far above it: the first bar, the first staff.
    let above = hit(row, -10.0, -100.0, 0.25).expect("a row");
    assert_eq!((above.bar, above.staff), (0, 0));
    assert_eq!(above.target, None, "nothing is that far above the row");
    // Right of the row, far below it: the last bar, the last staff.
    let below = hit(row, 1.0e4, 1.0e4, 0.25).expect("a row");
    assert_eq!((below.bar, below.staff), (last_bar, last_staff));
    // Between two staves: the nearer one.
    for s in 0..last_staff {
        let bottom = row.staff_tops[s] + 4.0;
        let next = row.staff_tops[s + 1];
        let x = row.bars[0].x + row.bars[0].width / 2.0;
        let upper = hit(row, x, bottom + (next - bottom) * 0.25, 0.0).expect("a row");
        let lower = hit(row, x, bottom + (next - bottom) * 0.75, 0.0).expect("a row");
        assert_eq!(upper.staff, s);
        assert_eq!(lower.staff, s + 1);
    }
    // Each bar's middle is in that bar.
    for (k, bar) in row.bars.iter().enumerate() {
        let found = hit(row, bar.x + bar.width / 2.0, 2.0, 0.0).expect("a row");
        assert_eq!(found.bar, k);
    }
}

#[test]
fn an_empty_row_hits_nothing() {
    let row = PlacedRow {
        bars: Vec::new(),
        staff_tops: vec![0.0],
    };
    assert_eq!(hit(&row, 0.0, 0.0, 1.0), None);
}
