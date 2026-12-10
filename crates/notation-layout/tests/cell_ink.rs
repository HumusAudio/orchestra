// SPDX-License-Identifier: GPL-3.0-or-later

//! The ink of a cell's columns outside the staff (F2.20a3c, ADR-0056 R64): S1 sums up each
//! column's items into one box above the staff and one below it ([`ColumnInk`]), and the row's
//! vertical profile reads those boxes instead of the items. The profile may only be more cautious
//! than the items it replaces, never less: these tests check, on every cell of the test scores
//! (the plain one, with its ledger lines, and the full one, with marks, voices, tuplets, grace
//! notes and beams), that each box holds the ink of every item it stands for, as the row will
//! place it (stems and flags aside: the row counts those one by one), and that a column with no
//! ink outside the staff has no box.

#[path = "common/engrave.rs"]
#[expect(
    dead_code,
    reason = "the shared helpers also build S2 columns, which these tests do not need"
)]
mod engrave;

use orchestra_notation_layout::cell::{Cell, ColumnInk};
use orchestra_notation_layout::item::{Item, ItemKind, Shape, to_spaces};
use orchestra_test_scores::{Instruments, Size, full, plain};

/// The y of a staff's bottom line, staff spaces from its top line.
const BOTTOM: f32 = 4.0;

/// The items of `cell` the row holds back and draws again (beamed stems and the marks on their
/// stem side): the boxes leave them out, as the row counts them itself. Sorted.
fn held_back(cell: &Cell) -> Vec<usize> {
    let mut held: Vec<usize> = cell
        .beams
        .iter()
        .flat_map(|g| {
            g.stems
                .iter()
                .copied()
                .chain(g.marks.iter().map(|(item, _)| *item))
        })
        .collect();
    held.sort_unstable();
    held
}

/// Whether the row counts `item` on its own rather than through its column's box: a stem or a
/// flag (`cell::stands_alone`, private to the crate, restated here as the rule under test).
fn stands_alone(item: &Item) -> bool {
    match item.shape() {
        Shape::Line { kind, .. } => kind == ItemKind::Stem,
        Shape::Glyph(glyph) => glyph.is_flag(),
        _ => false,
    }
}

/// Checks every column of `cell` (`name` and `at` only say where, if it fails), and returns how
/// many items left the staff.
fn check_cell(cell: &Cell, name: &str, at: (usize, usize)) -> usize {
    let held = held_back(cell);
    let mut outside = 0;
    for (c, column) in cell.columns.iter().enumerate() {
        let ink: ColumnInk = column.ink;
        let (mut any_above, mut any_below) = (false, false);
        for index in (column.items.start as usize)..(column.items.end as usize) {
            let item = &cell.items[index];
            if held.binary_search(&index).is_ok() || stands_alone(item) {
                continue;
            }
            // The row moves the box and the item by the same whole number of units, so the box
            // must hold the item's ink as the cell stores it.
            let (left, top, right, bottom) = item.bounds();
            let place = format!(
                "{name}: staff {}, bar {}, column {c}, item {index}",
                at.0, at.1
            );
            if top < 0.0 {
                any_above = true;
                outside += 1;
                assert!(ink.has_above(), "{place}: no box above");
                let a = ink.above;
                assert!(to_spaces(a.left) <= left, "{place}: above, left");
                assert!(to_spaces(a.right) >= right, "{place}: above, right");
                assert!(to_spaces(a.reach) <= top, "{place}: above, reach");
            }
            if bottom > BOTTOM {
                any_below = true;
                outside += 1;
                assert!(ink.has_below(), "{place}: no box below");
                let b = ink.below;
                assert!(to_spaces(b.left) <= left, "{place}: below, left");
                assert!(to_spaces(b.right) >= right, "{place}: below, right");
                assert!(to_spaces(b.reach) >= bottom, "{place}: below, reach");
            }
        }
        // No box without ink: an empty side changes no profile.
        assert_eq!(ink.has_above(), any_above, "{name}: column {c}, above");
        assert_eq!(ink.has_below(), any_below, "{name}: column {c}, below");
    }
    outside
}

#[test]
fn every_column_box_holds_the_ink_it_stands_for() {
    let scores = [
        ("plain", plain(Size::Normal, Instruments::Plain)),
        ("full", full(Size::Normal)),
    ];
    for (name, doc) in scores {
        let staves = engrave::staves(&doc);
        let cells = engrave::cells(&doc, &staves);
        let mut outside = 0;
        for (s, row) in cells.iter().enumerate() {
            for (b, cell) in row.iter().enumerate() {
                outside += check_cell(cell, name, (s, b));
            }
        }
        // The scores do leave their staves (ledger lines, high marks): the check is not empty.
        assert!(
            outside > 1000,
            "{name}: only {outside} items outside the staff"
        );
    }
}

#[test]
fn the_boxes_count_only_ink_outside_the_staff() {
    // `ColumnInk::NONE` is what an empty side looks like.
    let none = ColumnInk::NONE;
    assert!(!none.has_above() && !none.has_below());
    // An item between the two outer lines adds nothing; one above them adds a box above only.
    assert_eq!(
        ColumnInk::from_boxes([(-0.5, 0.0, 0.5, 4.0)]),
        ColumnInk::NONE
    );
    let ink = ColumnInk::from_boxes([(-0.5, 0.0, 0.5, 4.0), (-0.5, -1.25, 0.5, 2.0)]);
    assert!(ink.has_above() && !ink.has_below());
    assert!(to_spaces(ink.above.reach) <= -1.25);
    assert!(to_spaces(ink.above.left) <= -0.5 && to_spaces(ink.above.right) >= 0.5);
}
