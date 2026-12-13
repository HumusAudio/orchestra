// SPDX-License-Identifier: GPL-3.0-or-later

//! The lazy page view (F2.21b, ADR-0056 EG6, owner's choices L1–L5): systems placed only when
//! asked, the others stacked with an estimated height.
//!
//! - A lazy view places nothing: every system waits, without a row, and its estimated height is
//!   close to the real one on the reference scores (L1: within 20 % for each system, 10 % on
//!   average; measured in F2.21b: 2–7 % on average, 15 % at worst, almost always a little short).
//! - Once every system is placed, the lazy view equals the eager one, systems and pages.
//! - `place` places exactly the waiting systems it is given; `place_pending` starts at the system
//!   it is given, goes outwards, and stops once its budget of cells is spent (L4).
//! - An edit out of view leaves the touched system waiting with the height it had, so nothing
//!   moves until it is placed again (L2); placed again, it equals the eager view's.
//!
//! The oracle (`tests/oracle.rs`) follows a lazy view through random edits too.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a refused command or a missing object fails the test"
)]

use orchestra_core_model::{
    Command, Document, DynamicLevel, DynamicMark, DynamicPlacement, Editor, MarkSpec, ScorePoint,
};
use orchestra_core_time::{BarIndex, Duration, Rational};
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::line::PrefixGaps;
use orchestra_notation_layout::page::{PageGeometry, PageView};
use orchestra_notation_layout::text::Words;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_text::Faces;

/// The bundled faces.
fn faces() -> Faces {
    Faces::bundled().expect("the bundled faces parse")
}

/// A geometry with small staves (2 mm), so that a page of the reference scores holds several
/// systems and a change of height can move a system to another page.
fn small_staves() -> PageGeometry {
    PageGeometry {
        staff_height: 2.0,
        ..PageGeometry::default()
    }
}

/// The eager and the lazy page views of `doc`, with `geometry`.
fn views(doc: &Document, engraver: &Engraver, geometry: PageGeometry) -> (PageView, PageView) {
    let faces = faces();
    let mut words = Words::new(&faces);
    let eager = PageView::new(doc, engraver, &mut words, geometry, PrefixGaps::default());
    let lazy = PageView::new_lazy(doc, engraver, &mut words, geometry, PrefixGaps::default());
    (eager, lazy)
}

/// The command adding an ff at the start of bar `bar`, on the first instrument's first staff.
fn add_dynamic(doc: &Document, bar: u32) -> Command {
    let instrument = doc.tracks().first().expect("a track").instrument();
    Command::AddMark(MarkSpec::Dynamic {
        instrument: instrument.id(),
        at: ScorePoint::new(
            doc.bars().id_at(BarIndex::new(bar)).expect("the bar"),
            Duration::from_rational(Rational::ZERO),
        ),
        placement: DynamicPlacement::instrument(instrument.staves().first().expect("a staff").id()),
        mark: DynamicMark::Level(DynamicLevel::Ff),
    })
}

#[test]
fn a_lazy_view_places_nothing_and_estimates_every_height() {
    for doc in [
        plain(Size::Normal, Instruments::Plain),
        orchestra_test_scores::full(Size::Normal),
    ] {
        let engraver = Engraver::new(&doc, Options::default());
        let (eager, lazy) = views(&doc, &engraver, PageGeometry::default());
        assert!(lazy.is_lazy() && !eager.is_lazy());
        assert_eq!(lazy.waiting(), lazy.systems().len());
        assert_eq!(eager.waiting(), 0);
        assert_ne!(lazy.pages().len(), 0);
        let mut sum = 0.0_f32;
        for (real, estimated) in eager.systems().iter().zip(lazy.systems()) {
            // The same breaking: the laziness is only in the placing.
            assert_eq!(real.system, estimated.system);
            assert_eq!(real.bars, estimated.bars);
            assert!(estimated.row.is_none() && !estimated.is_placed());
            let (tall, guess) = (real.ink.1 - real.ink.0, estimated.ink.1 - estimated.ink.0);
            let error = (guess - tall).abs() / tall;
            assert!(
                error <= 0.2,
                "system at bar {}: estimated {guess}, real {tall}",
                real.system.first
            );
            sum += error;
        }
        #[expect(
            clippy::cast_precision_loss,
            reason = "a few dozen systems: exact in f32"
        )]
        let mean = sum / lazy.systems().len() as f32;
        assert!(mean <= 0.1, "mean error {mean}");
    }
}

#[test]
fn a_lazy_view_once_placed_equals_the_eager_one() {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    let (eager, mut lazy) = views(&doc, &engraver, small_staves());
    assert!(
        eager.pages().iter().any(|page| page.systems.len() > 1),
        "several systems on a page"
    );
    let faces = faces();
    let mut words = Words::new(&faces);
    let placed = lazy.place_pending(&doc, &engraver, &mut words, 0, usize::MAX);
    assert_eq!(placed, (0..eager.systems().len()).collect::<Vec<_>>());
    assert_eq!(lazy.waiting(), 0);
    assert_eq!(lazy.systems(), eager.systems());
    assert_eq!(lazy.pages(), eager.pages());
}

#[test]
fn place_places_only_the_waiting_systems_it_is_given() {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    let (eager, mut lazy) = views(&doc, &engraver, small_staves());
    let faces = faces();
    let mut words = Words::new(&faces);
    let before = lazy.waiting();
    // A repeated index and one out of range are skipped.
    let placed = lazy.place(&doc, &engraver, &mut words, [2, 5, 5, 9_999]);
    assert_eq!(placed, vec![2, 5]);
    assert_eq!(lazy.waiting(), before - 2);
    for (k, (system, real)) in lazy.systems().iter().zip(eager.systems()).enumerate() {
        if k == 2 || k == 5 {
            assert_eq!(
                system, real,
                "system {k} placed as the eager view places it"
            );
        } else {
            assert!(!system.is_placed(), "system {k} still waits");
        }
    }
    // Placed systems are not placed again.
    assert_eq!(
        lazy.place(&doc, &engraver, &mut words, [2, 5]),
        Vec::<usize>::new()
    );
}

#[test]
fn place_pending_goes_outwards_and_keeps_to_its_budget() {
    let doc = plain(Size::Normal, Instruments::Plain);
    let engraver = Engraver::new(&doc, Options::default());
    let (_, mut lazy) = views(&doc, &engraver, small_staves());
    let faces = faces();
    let mut words = Words::new(&faces);
    let staves = engraver.staves().len();
    let cells = |view: &PageView, k: usize| view.systems()[k].system.bars * staves;
    let count = lazy.systems().len();
    assert!(count >= 5, "enough systems on both sides: {count}");
    let near = count / 2;
    // A budget of one cell: exactly one system, the one asked.
    assert_eq!(
        lazy.place_pending(&doc, &engraver, &mut words, near, 1),
        vec![near]
    );
    // The cells of the next three nearest (below, above, below again): three systems, in that
    // order.
    let budget = cells(&lazy, near + 1) + cells(&lazy, near - 1) + cells(&lazy, near + 2);
    assert_eq!(
        lazy.place_pending(&doc, &engraver, &mut words, near, budget),
        vec![near + 1, near - 1, near + 2]
    );
    // A `near` past the end starts at the last system.
    let last = lazy.systems().len() - 1;
    assert_eq!(
        lazy.place_pending(&doc, &engraver, &mut words, usize::MAX, 1),
        vec![last]
    );
}

#[test]
fn an_edit_out_of_view_waits_with_the_height_it_had() {
    let mut editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let faces = faces();
    let mut words = Words::new(&faces);
    let mut lazy = PageView::new_lazy(
        editor.document(),
        &engraver,
        &mut words,
        small_staves(),
        PrefixGaps::default(),
    );
    let _ = lazy.place_pending(editor.document(), &engraver, &mut words, 0, usize::MAX);
    let before = lazy.clone();
    let command = add_dynamic(editor.document(), 50);
    let change = editor.execute(&command).expect("the dynamic is added");
    let update = engraver.apply(editor.document(), &change);
    let out = lazy.apply(editor.document(), &engraver, &mut words, &change, &update);
    // One system touched: left waiting, none placed.
    assert_eq!((out.placed, out.waiting), (0, 1));
    assert_eq!(out.placed_systems, Vec::<usize>::new());
    assert_eq!(lazy.waiting(), 1);
    let index = lazy
        .systems()
        .iter()
        .position(|s| !s.is_placed())
        .expect("the touched system waits");
    // It kept its height, so nothing moved.
    assert_eq!(lazy.systems()[index].ink, before.systems()[index].ink);
    assert_eq!(lazy.pages(), before.pages());
    // Placed again, it is the eager view's system after the same edit.
    let _ = lazy.place(editor.document(), &engraver, &mut words, [index]);
    let eager = PageView::new(
        editor.document(),
        &engraver,
        &mut words,
        small_staves(),
        PrefixGaps::default(),
    );
    assert_eq!(lazy.systems(), eager.systems());
    assert_eq!(lazy.pages(), eager.pages());
}
