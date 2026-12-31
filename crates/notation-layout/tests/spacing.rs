// SPDX-License-Identifier: GPL-3.0-or-later

//! The document's spacing in the engraving (F2.20b2, ADR-0060 SP8 and its precision, choices
//! Z1–Z4 of the analysis):
//!
//! - A bar's scale (the density times its factor) is a force: the scaled bar under force F is the
//!   unscaled bar under k·F, column by column, and its minimum width (force 0) never changes, so a
//!   tighter bar never lets its notes collide.
//! - The defaults give exactly the numbers used before F2.20b2.
//! - The engine follows each edit with the least work: a passage's factor and the density only
//!   rescale columns (no cell, no column built), the contrast and the padding build every bar's
//!   columns again from the cells (no cell engraved); undo puts the old scale back; the caches
//!   then equal a fresh engraving.
//! - The breaking and the page view follow like fresh ones; a looser density needs more systems;
//!   a factor on a few bars places only a few systems again, every justified system still as
//!   wide as the line.
//!
//! The random sequences of spacing edits mixed with every other command are in the oracle
//! (`tests/oracle.rs`, op 30).

#![expect(
    clippy::expect_used,
    reason = "test helpers: a refused command or a missing object fails the test"
)]

use orchestra_core_model::{BarId, ChangeSet, Command, Document, Editor, Spacing, SpacingFactor};
use orchestra_core_time::BarIndex;
use orchestra_notation_layout::breaking::{BreakSetting, Breaker};
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::column::{SpacingRule, scale_of};
use orchestra_notation_layout::engraver::{Engraver, Update};
use orchestra_notation_layout::line::{BarInput, PlacedRow, PrefixGaps, RowSetting, place_row};
use orchestra_notation_layout::numbers;
use orchestra_notation_layout::page::{PageGeometry, PageView};
use orchestra_notation_layout::text::Words;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_text::Faces;

/// The tolerance on widths compared after `f32` arithmetic in a different order, staff spaces:
/// far below anything visible (a staff space is 1.75 mm on the default page).
const EPS: f32 = 1e-3;

/// The bundled faces.
fn faces() -> Faces {
    Faces::bundled().expect("the bundled faces parse")
}

/// The breaking setting of the default A4 page.
fn setting() -> BreakSetting {
    BreakSetting::even(PageGeometry::default().line_width(), PrefixGaps::default())
}

/// A factor of `hundredths`.
fn factor(hundredths: u16) -> SpacingFactor {
    SpacingFactor::new(hundredths).expect("a factor in range")
}

/// A global spacing.
fn spacing(density: u16, contrast: u16, padding: u16) -> Spacing {
    Spacing::new(density, contrast, padding).expect("a spacing in range")
}

/// Checks every cell and column of `engraver` against a fresh engraving of `doc`.
fn assert_fresh(engraver: &Engraver, doc: &Document, step: &str) {
    let fresh = Engraver::new(doc, engraver.options());
    assert_eq!(engraver.bars(), fresh.bars(), "{step}: bars");
    for &bar in fresh.bars() {
        for &staff in fresh.staves() {
            assert_eq!(
                engraver.cell(staff, bar),
                fresh.cell(staff, bar),
                "{step}: cell {staff:?} {bar:?}"
            );
        }
        assert_eq!(
            engraver.columns(bar),
            fresh.columns(bar),
            "{step}: columns {bar:?}"
        );
    }
}

/// Executes `command` and follows it with the engraver.
fn execute(editor: &mut Editor, engraver: &mut Engraver, command: &Command) -> (ChangeSet, Update) {
    let change = editor.execute(command).expect("the command is accepted");
    let update = engraver.apply(editor.document(), &change);
    (change, update)
}

#[test]
fn defaults_give_exactly_the_numbers_tuned_in_f2_18c1() {
    // The golden numbers of F2.18c2 depend on these bits: they must not move.
    let rule = SpacingRule::default();
    assert_eq!(rule.contrast.to_bits(), 0.7_f32.to_bits());
    assert_eq!(rule.padding.to_bits(), 0.45_f32.to_bits());
    let neutral = SpacingFactor::NEUTRAL;
    assert_eq!(scale_of(neutral, neutral).to_bits(), 1.0_f32.to_bits());
    // The extremes of the ranges: a quarter and four times the default.
    assert_eq!(
        scale_of(factor(50), factor(50)).to_bits(),
        0.25_f32.to_bits()
    );
    assert_eq!(
        scale_of(factor(200), factor(200)).to_bits(),
        4.0_f32.to_bits()
    );
}

#[test]
fn a_scale_is_a_force_on_the_unscaled_bar() {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    let mut xs = Vec::new();
    let mut scaled_xs = Vec::new();
    for &bar in engraver.bars().iter().take(24) {
        let base = engraver.columns(bar).expect("columns");
        for k in [0.25_f32, 0.6, 0.8, 1.5, 4.0] {
            let mut scaled = base.clone();
            assert!(scaled.set_scale(k), "the scale changes");
            assert!(!scaled.set_scale(k), "the same scale is no change");
            // Force 0: every spring at its minimum, the same with any scale (no collision).
            assert!((scaled.width(0.0) - base.width(0.0)).abs() < EPS);
            for force in [0.2_f32, 0.5, 0.9, 1.0, 1.3, 2.0, 5.0] {
                let w = scaled.width(force);
                let expected = base.width(k * force);
                assert!(
                    (w - expected).abs() < EPS,
                    "{bar:?} k {k} F {force}: {w} vs {expected}"
                );
                // A smaller scale is never wider, a larger one never narrower.
                if k < 1.0 {
                    assert!(w <= base.width(force) + EPS);
                } else {
                    assert!(w + EPS >= base.width(force));
                }
                scaled.column_x(force, &mut scaled_xs);
                base.column_x(k * force, &mut xs);
                for (a, b) in scaled_xs.iter().zip(&xs) {
                    assert!(
                        (a - b).abs() < EPS,
                        "{bar:?} k {k} F {force}: column {a} vs {b}"
                    );
                }
                // The slope is k times the unscaled slope at the scaled force.
                let slope = scaled.stretch_below(force);
                assert!((slope - k * base.stretch_below(k * force)).abs() < EPS);
            }
            assert!((scaled.stretch_total() - k * base.stretch_total()).abs() < EPS);
            assert!((scaled.last_threshold() * k - base.last_threshold()).abs() < EPS);
        }
        // Scales that the readings could not divide by are refused.
        let mut refused = base.clone();
        for bad in [0.0_f32, -1.0, f32::NAN, f32::INFINITY] {
            assert!(!refused.set_scale(bad));
        }
        assert_eq!(refused.scale().to_bits(), 1.0_f32.to_bits());
    }
}

#[test]
fn a_passage_factor_only_rescales_its_bars() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let bars: Vec<BarId> = editor.document().bars().ids()[10..14].to_vec();
    let command = Command::SetBarSpacing {
        bars: bars.clone(),
        factor: Some(factor(60)),
    };
    let (_, update) = execute(&mut editor, &mut engraver, &command);
    assert_eq!(update.cells, 0, "no cell engraved");
    assert_eq!(update.columns, 0, "no column built");
    assert_eq!(update.rescaled, 4);
    assert_eq!(update.changed_bars, bars);
    let at: Vec<u32> = update.widths_changed.iter().map(|b| b.get()).collect();
    assert_eq!(at, [10, 11, 12, 13]);
    assert_eq!(update.widths_from.map(BarIndex::get), Some(10));
    for bar in &bars {
        let scale = engraver.columns(*bar).expect("columns").scale();
        assert_eq!(scale.to_bits(), 0.6_f32.to_bits());
    }
    assert_fresh(&engraver, editor.document(), "factor set");
    // Undo: the factors go, the scale is 1 again, still nothing engraved or built.
    let change = editor.undo().expect("undo").expect("a step");
    let update = engraver.apply(editor.document(), &change);
    assert_eq!((update.cells, update.columns, update.rescaled), (0, 0, 4));
    assert_fresh(&engraver, editor.document(), "factor undone");
    // Redo: the factors are back, still only rescaled.
    let change = editor.redo().expect("redo").expect("a step");
    let update = engraver.apply(editor.document(), &change);
    assert_eq!((update.cells, update.columns, update.rescaled), (0, 0, 4));
    assert_fresh(&engraver, editor.document(), "factor redone");
}

#[test]
fn the_density_rescales_and_the_contrast_and_padding_rebuild() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let n = editor.document().bars().len();
    // The density alone: every bar rescaled, no column built.
    let (_, update) = execute(
        &mut editor,
        &mut engraver,
        &Command::SetSpacing(spacing(150, 70, 45)),
    );
    assert_eq!((update.cells, update.columns, update.rescaled), (0, 0, n));
    assert_eq!(update.widths_changed.len(), n);
    assert_fresh(&engraver, editor.document(), "density");
    // The contrast alone: every bar's columns built again from the cells, none rescaled (the
    // scale is the same), no cell engraved.
    let (_, update) = execute(
        &mut editor,
        &mut engraver,
        &Command::SetSpacing(spacing(150, 90, 45)),
    );
    assert_eq!((update.cells, update.columns, update.rescaled), (0, n, 0));
    // Only the bars with notes other than eighths are wider or narrower: the contrast does not
    // change an eighth's space (s₀), and a bar held at its rods keeps its widths.
    assert!(
        update.widths_changed.len() > 1,
        "{:?}",
        update.widths_changed
    );
    assert_fresh(&engraver, editor.document(), "contrast");
    // The padding and the density together: every bar built, which reads the new scale too.
    let (_, update) = execute(
        &mut editor,
        &mut engraver,
        &Command::SetSpacing(spacing(80, 90, 70)),
    );
    assert_eq!((update.cells, update.columns, update.rescaled), (0, n, 0));
    assert_fresh(&engraver, editor.document(), "padding and density");
    // A passage factor on top of the density: the scale is their product.
    let bar = editor.document().bars().ids()[3];
    let _ = execute(
        &mut editor,
        &mut engraver,
        &Command::SetBarSpacing {
            bars: vec![bar],
            factor: Some(factor(150)),
        },
    );
    let scale = engraver.columns(bar).expect("columns").scale();
    assert_eq!(scale.to_bits(), 1.2_f32.to_bits());
    // Undo everything, one step at a time, each followed like a fresh engraving.
    for step in 0..4 {
        let change = editor.undo().expect("undo").expect("a step");
        let _ = engraver.apply(editor.document(), &change);
        assert_fresh(&engraver, editor.document(), &format!("undo {step}"));
    }
    assert_eq!(editor.document().spacing(), Spacing::DEFAULT);
}

/// Checks `breaker` against a fresh breaking of `doc` (as `tests/systems.rs` does): from the
/// first system at or after the bar where its optima are valid, exactly the fresh optimum's
/// systems; before it, every kept system still the fit of its bars at the same force.
fn check_breaking(breaker: &Breaker, engraver: &Engraver, doc: &Document, step: &str) {
    let fresh = Breaker::new(doc, engraver, breaker.setting());
    assert_eq!(breaker.bars(), fresh.bars(), "{step}: bars");
    for (k, system) in breaker.systems().iter().enumerate() {
        if system.first >= breaker.valid_from() {
            assert_eq!(
                breaker.systems().get(k..).expect("tail"),
                fresh.path_from(system.first).as_slice(),
                "{step}: systems from {}",
                system.first
            );
            return;
        }
        let fit = fresh
            .fit_of(engraver, system.first, system.bars)
            .expect("a kept system still fits");
        assert_eq!(fit.force.to_bits(), system.force.to_bits(), "{step}: force");
    }
}

/// Bars `bars` of the engraver placed as one row at `force` (as `tests/systems.rs` does).
fn row(
    doc: &Document,
    engraver: &Engraver,
    bars: std::ops::Range<usize>,
    force: f32,
    ends: bool,
) -> PlacedRow {
    let inputs: Vec<BarInput<'_>> = bars
        .map(|b| {
            let bar = engraver.bars()[b];
            BarInput {
                bar: BarIndex::new(u32::try_from(b).expect("small")),
                cells: engraver
                    .staves()
                    .iter()
                    .filter_map(|s| engraver.cell(*s, bar))
                    .collect(),
                columns: engraver.columns(bar).expect("columns"),
            }
        })
        .collect();
    let faces = faces();
    place_row(
        doc,
        &mut Words::new(&faces),
        engraver.staves(),
        &inputs,
        force,
        RowSetting {
            gaps: PrefixGaps::default(),
            options: engraver.options(),
            ends_system: ends,
            drawn: Some(engraver.drawn()),
        },
    )
}

/// The number of systems of `doc` on the default page.
fn systems_of(doc: &Document) -> usize {
    let engraver = Engraver::new(doc, Options::default());
    Breaker::new(doc, &engraver, setting()).systems().len()
}

#[test]
fn a_looser_density_needs_more_systems() {
    let mut counts = Vec::new();
    for density in [60, 80, 100, 150, 200] {
        let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
        if density != 100 {
            editor
                .execute(&Command::SetSpacing(spacing(density, 70, 45)))
                .expect("spacing");
        }
        counts.push(systems_of(editor.document()));
    }
    assert!(counts.is_sorted(), "{counts:?}");
    assert!(counts.first() < counts.last(), "{counts:?}");
}

#[test]
fn a_factor_places_again_only_the_systems_it_moves() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let faces = faces();
    let mut words = Words::new(&faces);
    let geometry = PageGeometry::default();
    let mut view = PageView::new(
        editor.document(),
        &engraver,
        &mut words,
        geometry,
        PrefixGaps::default(),
    );
    let total = view.systems().len();
    let bars: Vec<BarId> = editor.document().bars().ids()[40..42].to_vec();
    for (step, value) in [
        ("tight", Some(factor(50))),
        ("loose", Some(factor(200))),
        ("none", None),
    ] {
        let command = Command::SetBarSpacing {
            bars: bars.clone(),
            factor: value,
        };
        let change = editor.execute(&command).expect(step);
        let update = engraver.apply(editor.document(), &change);
        let out = view.apply(editor.document(), &engraver, &mut words, &change, &update);
        // Before F2.20b2 every system was placed again; now the systems from the one holding
        // the bars to where the breaking meets its old path again.
        assert!(out.placed < total / 2, "{step}: {} of {total}", out.placed);
        // The breaking like a fresh one where it was solved again, its kept systems still the
        // fit of their bars (the breaking is local by design, EG5: a fresh breaking may choose
        // other systems before the edited one); every placed system like a fresh placement.
        check_breaking(view.breaker(), &engraver, editor.document(), step);
        for placed in view.systems() {
            let system = placed.system;
            let mut again = row(
                editor.document(),
                &engraver,
                system.first..system.first + system.bars,
                system.force,
                system.ends_at_break,
            );
            // The page view adds the instruments' names and their indentation (F2.22e3a).
            view.names().of_system(system.first).draw(&mut again);
            // And the bar number (F2.22b3).
            let label = numbers::of_system(editor.document(), system.first, placed.bars[0]);
            if let Some(label) = label {
                numbers::draw(label, &mut again, &mut words);
            }
            assert_eq!(
                placed.row,
                Some(again),
                "{step}: system at {}",
                system.first
            );
        }
        let line = geometry.line_width();
        for placed in view.systems() {
            let width = placed
                .row
                .as_ref()
                .and_then(|row| row.bars.last())
                .map_or(0.0, |b| b.x + b.width);
            let ragged = !placed.system.ends_at_break
                && placed.system.force.to_bits() == 1.0_f32.to_bits()
                && width < line;
            if !ragged {
                assert!((width - line).abs() < EPS, "{step}: {width} against {line}");
            }
        }
    }
}
