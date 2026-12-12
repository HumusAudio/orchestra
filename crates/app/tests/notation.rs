// SPDX-License-Identifier: GPL-3.0-or-later

//! The notation view of the main window (F2.21a2, ADR-0061): the pages and systems as widgets
//! (NV1), the zoom and its anchor (NV3, NV4), scrolling (NV5), the accessibility node (NV6), the
//! view built again for a new document at 100 % and at the top (NV7), and an edit followed
//! incrementally (NV1, ADR-0056 EG7). Headless, as every test (CLAUDE.md §3).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use accesskit::Role;
use orchestra_app::{ACTUAL_SIZE, MainWindow, PIXELS_PER_MM, SceneContext, ZOOM_STEPS};
use orchestra_core_model::Command;
use orchestra_core_time::BarIndex;
use orchestra_i18n::Locale;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_ui::{
    DisplayList, InputEvent, Modifiers, Point, Rect, ScrollArea, WheelDelta, WindowApp,
};

mod common;
use common::PRIMARY;

/// The window's size in these tests, logical pixels: large enough to show a page's width at 100 %
/// (an A4 page is about 794 pixels wide there).
const WINDOW: Rect = Rect::new(0.0, 0.0, 1000.0, 700.0);

/// The main window in en-US, laid out in [`WINDOW`], holding the reference score of the budgets
/// (100 bars × 10 staves, ADR-0007) when `score` is true, the new project's empty score otherwise.
fn window(score: bool) -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    if score {
        window.open_document(plain(Size::Normal, Instruments::Plain), &mut list);
    }
    window.layout(WINDOW, &mut list);
    (window, list)
}

/// The rectangle of page `index` of the view.
fn page_rect(window: &MainWindow, index: usize) -> Rect {
    let page = window.notation().unwrap().pages()[index];
    window.ui().rect(page).unwrap()
}

/// The scroll area's offset.
fn offset(window: &MainWindow) -> Point {
    let area = window.notation().unwrap().scroll_area();
    window.ui().widget::<ScrollArea>(area).unwrap().offset()
}

/// Turns the wheel by `notches` at `at`, with `modifiers` held.
fn wheel(
    window: &mut MainWindow,
    list: &mut DisplayList,
    at: Point,
    notches: f32,
    modifiers: Modifiers,
) {
    window.input(&InputEvent::PointerMoved { position: at }, list);
    window.input(&InputEvent::ModifiersChanged { modifiers }, list);
    window.input(
        &InputEvent::Wheel {
            delta: WheelDelta::Lines { x: 0.0, y: notches },
        },
        list,
    );
    window.input(
        &InputEvent::ModifiersChanged {
            modifiers: Modifiers::default(),
        },
        list,
    );
    window.layout(WINDOW, list);
}

#[test]
fn a_new_project_shows_one_blank_page_at_actual_size() {
    let (window, _) = window(false);
    let view = window.notation().unwrap();
    assert_eq!(view.zoom(), ACTUAL_SIZE);
    assert_eq!(view.zoom_percent(), 100);
    assert_eq!(view.pages().len(), 1);
    // A4 at 96 pixels per inch (NV3): 210 mm and 297 mm.
    let page = page_rect(&window, 0);
    assert!(
        (page.width() - 210.0 * PIXELS_PER_MM).abs() < 0.01,
        "{page:?}"
    );
    assert!(
        (page.height() - 297.0 * PIXELS_PER_MM).abs() < 0.01,
        "{page:?}"
    );
    // Centred in the score area, which is wider than the page.
    let area = window.ui().rect(window.score_area()).unwrap();
    let left = page.x0 - area.x0;
    let right = area.x1 - page.x1;
    assert!(
        left > 0.0 && (left - right).abs() <= 1.0 + 12.0,
        "{left} {right}"
    );
}

#[test]
fn every_page_and_system_has_its_widget_in_order() {
    let (window, _) = window(true);
    let view = window.notation().unwrap();
    let state = view.state().unwrap();
    let pages = state.view().pages();
    assert!(pages.len() > 1, "the reference score fills several pages");
    assert_eq!(view.pages().len(), pages.len());
    assert_eq!(view.systems().len(), state.view().systems().len());
    // Each page holds its own systems, as many as the page view says.
    for (index, page) in pages.iter().enumerate() {
        let children = window.ui().children(view.pages()[index]);
        assert_eq!(children.len(), page.systems.len(), "page {index}");
    }
    drop(state);
    // The pages stand one below the other, same size, a gap apart (NV5).
    let first = page_rect(&window, 0);
    let second = page_rect(&window, 1);
    assert!((first.width() - second.width()).abs() < f32::EPSILON);
    assert!(second.y0 > first.y1, "{first:?} {second:?}");
    assert!((first.x0 - second.x0).abs() < f32::EPSILON);
    // Every system of the first page lies inside it.
    for system in window.ui().children(view.pages()[0]) {
        let rect = window.ui().rect(system).unwrap();
        assert!(
            rect.y0 >= first.y0 && rect.y1 <= first.y1,
            "{rect:?} {first:?}"
        );
        assert!(rect.height() > 0.0);
    }
}

#[test]
fn the_zoom_goes_by_steps_within_its_range() {
    let (mut window, mut list) = window(false);
    let ids = window.actions().unwrap();
    let width = |window: &MainWindow| page_rect(window, 0).width();
    let at_100 = width(&window);
    window.run_action(ids.zoom_in, &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(window.notation().unwrap().zoom_percent(), 110);
    assert!((width(&window) - at_100 * 1.1).abs() < 0.01);
    // Up to 400 %, and no further.
    for _ in 0..20 {
        window.run_action(ids.zoom_in, &mut list);
    }
    window.layout(WINDOW, &mut list);
    assert_eq!(window.notation().unwrap().zoom_percent(), 400);
    // Down to 25 %, and no further.
    for _ in 0..20 {
        window.run_action(ids.zoom_out, &mut list);
    }
    window.layout(WINDOW, &mut list);
    assert_eq!(window.notation().unwrap().zoom_percent(), 25);
    assert!((width(&window) - at_100 * 0.25).abs() < 0.01);
    // Actual size.
    window.run_action(ids.actual_size, &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(window.notation().unwrap().zoom(), ACTUAL_SIZE);
    assert!((width(&window) - at_100).abs() < 0.01);
    // The steps are those of NV3.
    assert_eq!(ZOOM_STEPS.first(), Some(&25));
    assert_eq!(ZOOM_STEPS.last(), Some(&400));
    assert_eq!(ZOOM_STEPS.get(ACTUAL_SIZE), Some(&100));
}

#[test]
fn primary_and_the_wheel_zoom_around_the_pointer() {
    let (mut window, mut list) = window(true);
    // At 200 % first (five steps of the menu's zoom), so the page is far wider and taller than
    // the window: the scroll area has room on every side and never clamps the anchor (near an
    // edge it may, as the module documents).
    let ids = window.actions().unwrap();
    for _ in 0..5 {
        window.run_action(ids.zoom_in, &mut list);
    }
    window.layout(WINDOW, &mut list);
    assert_eq!(window.notation().unwrap().zoom_percent(), 200);
    // A point inside the viewport: the paper under it must stay under it.
    let at = Point::new(600.0, 400.0);
    let paper = |window: &MainWindow| {
        let page = page_rect(window, 0);
        let scale = page.width() / 210.0;
        Point::new((at.x - page.x0) / scale, (at.y - page.y0) / scale)
    };
    let before = paper(&window);
    wheel(&mut window, &mut list, at, 2.0, PRIMARY);
    assert_eq!(window.notation().unwrap().zoom_percent(), 300);
    let after = paper(&window);
    // Within a pixel of the new size (the offset and the pages stand on whole pixels).
    let tolerance = 1.0 / (PIXELS_PER_MM * 3.0);
    assert!(
        (before.x - after.x).abs() <= tolerance && (before.y - after.y).abs() <= tolerance,
        "{before:?} {after:?}"
    );
    // The wheel without Primary scrolls and leaves the zoom alone.
    let scrolled = offset(&window);
    wheel(&mut window, &mut list, at, -1.0, Modifiers::default());
    assert_eq!(window.notation().unwrap().zoom_percent(), 300);
    assert!(offset(&window).y > scrolled.y, "{:?}", offset(&window));
}

#[test]
fn the_score_is_one_document_node_named_in_the_interface_language() {
    let (mut window, mut list) = window(true);
    let pages = window.notation().unwrap().pages().len();
    let node = |window: &mut MainWindow| {
        let update = window.access_update(true).unwrap();
        update
            .tree_update()
            .nodes
            .iter()
            .filter(|(_, node)| node.role() == Role::Document)
            .map(|(_, node)| {
                (
                    node.label().map(str::to_owned),
                    node.description().map(str::to_owned),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(
        node(&mut window),
        [(Some("Score".to_owned()), Some(format!("{pages} pages")))]
    );
    // A scroll area around it (NV5, ADR-0045 WF7).
    let update = window.access_update(true).unwrap();
    assert!(
        update
            .tree_update()
            .nodes
            .iter()
            .any(|(_, node)| node.role() == Role::ScrollView)
    );
    // In Italian once the language changes (ADR-0053 LR1).
    assert!(window.set_language(Locale::It, &mut list).unwrap());
    window.layout(WINDOW, &mut list);
    assert_eq!(
        node(&mut window),
        [(
            Some("Partitura".to_owned()),
            Some(format!("{pages} pagine"))
        )]
    );
    // The empty score's single page is a singular.
    let (mut empty, _) = self::window(false);
    assert_eq!(
        node(&mut empty),
        [(Some("Score".to_owned()), Some("1 page".to_owned()))]
    );
}

#[test]
fn a_new_document_starts_at_actual_size_at_the_top() {
    let (mut window, mut list) = window(true);
    let ids = window.actions().unwrap();
    window.run_action(ids.zoom_in, &mut list);
    window.layout(WINDOW, &mut list);
    wheel(
        &mut window,
        &mut list,
        Point::new(500.0, 400.0),
        -3.0,
        Modifiers::default(),
    );
    assert!(offset(&window).y > 0.0);
    // *New*: the project has no changes, so no question; the view is built again (NV7).
    window.run_action(ids.new, &mut list);
    window.layout(WINDOW, &mut list);
    let view = window.notation().unwrap();
    assert_eq!(view.zoom(), ACTUAL_SIZE);
    assert_eq!(view.pages().len(), 1);
    assert_eq!(offset(&window), Point::new(0.0, 0.0));
}

#[test]
fn an_edit_places_only_what_it_touched_and_keeps_the_widgets() {
    let (mut window, mut list) = window(true);
    let before: Vec<_> = window.notation().unwrap().systems().to_vec();
    // One event of the first voice in bar 50 is deleted: its system alone is placed again (the
    // neighbouring bars' systems too when a tie or a slur reaches them; one or two in all).
    let event = {
        let document = window.project().unwrap().project().editor().document();
        let voice = &document.tracks()[0].instrument().voices()[0];
        voice
            .events_at(BarIndex::new(50))
            .first()
            .unwrap()
            .event()
            .id()
    };
    let placed = window
        .execute(&Command::DeleteEvent(event), &mut list)
        .unwrap()
        .unwrap();
    window.layout(WINDOW, &mut list);
    assert!((1..=2).contains(&placed), "{placed} systems placed again");
    // Same pages, same systems: the widgets stay.
    assert_eq!(window.notation().unwrap().systems(), before.as_slice());
}

#[test]
fn an_edit_that_changes_the_pages_makes_their_widgets_again() {
    let (mut window, mut list) = window(true);
    let pages = window.notation().unwrap().pages().len();
    let insert = Command::InsertBars {
        at: BarIndex::FIRST,
        count: 60,
    };
    let _ = window.execute(&insert, &mut list).unwrap().unwrap();
    window.layout(WINDOW, &mut list);
    let view = window.notation().unwrap();
    let state = view.state().unwrap();
    assert_eq!(view.pages().len(), state.view().pages().len());
    assert!(view.pages().len() > pages, "60 bars more fill more pages");
    assert_eq!(view.systems().len(), state.view().systems().len());
}
