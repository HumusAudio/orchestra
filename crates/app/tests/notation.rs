// SPDX-License-Identifier: GPL-3.0-or-later

//! The notation view of the main window (F2.21a2, ADR-0061): the pages and systems as widgets
//! (NV1), the zoom and its anchor (NV3, NV4), scrolling (NV5), the accessibility node (NV6), the
//! view built again for a new document at 100 % and at the top (NV7), and an edit followed
//! incrementally (NV1, ADR-0056 EG7). The lazy systems (F2.21b, ADR-0056 EG6): only the systems
//! in sight are placed when the view opens or after an edit, the window wakes itself up until the
//! others are placed, and placing them keeps what is in sight still (L2–L4). The selection
//! (F2.21c2a, ADR-0063): a click on a notehead selects its note, Primary adds and removes, Shift
//! extends a range of bars, a click on nothing and Escape clear, the screen reader is told what is
//! selected, an edit drops what it removed, a new document starts with nothing selected. Headless,
//! as every test (CLAUDE.md §3).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use accesskit::Role;
use std::num::NonZeroU64;

use orchestra_app::{
    ACTUAL_SIZE, MainWindow, PIXELS_PER_MM, SceneContext, ScoreClick, ScoreHit, ZOOM_STEPS,
};
use orchestra_core_model::{BarCell, BarRange, Command, Document, Selected};
use orchestra_core_time::BarIndex;
use orchestra_i18n::Locale;
use orchestra_notation_layout::item::Shape;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, Key, Modifiers, NamedKey, Point, PointerButton, Rect,
    ScrollArea, WheelDelta, WindowApp,
};

mod common;
use common::{PRIMARY, press};

/// Shift alone (F2.21c2b1).
const SHIFT: Modifiers = Modifiers {
    shift: true,
    primary: false,
    secondary: false,
    alt: false,
};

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

/// The command deleting the first event of the first voice in bar `bar`.
fn delete_in_bar(window: &MainWindow, bar: u32) -> Command {
    let document = window.project().unwrap().project().editor().document();
    let voice = &document.tracks()[0].instrument().voices()[0];
    let event = voice
        .events_at(BarIndex::new(bar))
        .first()
        .unwrap()
        .event()
        .id();
    Command::DeleteEvent(event)
}

/// The systems of the view that are in sight: their ink meets the viewport (F2.21b).
fn in_sight(window: &MainWindow) -> std::ops::Range<usize> {
    let view = window.notation().unwrap();
    let area = window
        .ui()
        .widget::<ScrollArea>(view.scroll_area())
        .unwrap();
    let (viewport, offset) = (area.viewport(), area.offset());
    let gap = column_gap(window);
    view.state()
        .unwrap()
        .systems_between(offset.y, offset.y + viewport.height(), gap)
}

/// The gap the column leaves between its pages: the first page's top in the column.
fn column_gap(window: &MainWindow) -> f32 {
    let view = window.notation().unwrap();
    let column = window.ui().rect(view.column()).unwrap();
    page_rect(window, 0).y0 - column.y0
}

#[test]
fn an_edit_out_of_sight_waits_and_keeps_the_widgets() {
    let (mut window, mut list) = window(true);
    // Every system placed first, as once the idle work is over.
    window.finish_view(&mut list);
    window.layout(WINDOW, &mut list);
    let before: Vec<_> = window.notation().unwrap().systems().to_vec();
    let waiting = window.notation().unwrap().waiting();
    assert_eq!(waiting, 0);
    // One event of the first voice in bar 50 is deleted: its system (and the neighbouring bars'
    // systems when a tie or a slur reaches them) is out of sight, so it waits (F2.21b, EG6).
    let command = delete_in_bar(&window, 50);
    let placed = window.execute(&command, &mut list).unwrap().unwrap();
    window.layout(WINDOW, &mut list);
    assert_eq!(placed, 0, "nothing in sight was touched");
    let now = window.notation().unwrap().waiting();
    assert!(
        (1..=2).contains(&(now - waiting)),
        "{now} wait, {waiting} before"
    );
    // Same pages, same systems: the widgets stay.
    assert_eq!(window.notation().unwrap().systems(), before.as_slice());
}

#[test]
fn an_edit_in_sight_is_placed_at_once() {
    let (mut window, mut list) = window(true);
    let before: Vec<_> = window.notation().unwrap().systems().to_vec();
    let command = delete_in_bar(&window, 0);
    let placed = window.execute(&command, &mut list).unwrap().unwrap();
    window.layout(WINDOW, &mut list);
    assert!((1..=2).contains(&placed), "{placed} systems placed again");
    // The first system is placed, as is every system in sight.
    let view = window.notation().unwrap();
    let state = view.state().unwrap();
    for k in in_sight(&window) {
        assert!(state.view().systems()[k].is_placed(), "system {k}");
    }
    drop(state);
    assert_eq!(view.systems(), before.as_slice());
}

#[test]
fn opening_places_only_the_systems_in_sight() {
    let (window, _) = window(true);
    let view = window.notation().unwrap();
    let state = view.state().unwrap();
    let systems = state.view().systems();
    let sight = in_sight(&window);
    assert!(!sight.is_empty(), "the first page is in sight");
    for k in sight.clone() {
        assert!(systems[k].is_placed(), "system {k} in sight");
    }
    // A margin of a viewport around the sight and a system more on each side (L3), no more:
    // most of the hundred bars' systems still wait.
    let placed = systems.iter().filter(|s| s.is_placed()).count();
    assert!(
        placed >= sight.len() && placed <= sight.len() + 6,
        "{placed}"
    );
    assert!(view.waiting() > systems.len() / 2, "{}", view.waiting());
}

#[test]
fn the_window_wakes_itself_up_until_every_system_is_placed() {
    let (mut window, mut list) = window(true);
    assert!(window.notation().unwrap().waiting() > 0);
    let mut calls = 0;
    while window.notation().unwrap().waiting() > 0 {
        // The window asks to be woken up at once while systems wait (L4).
        let wakeup = window.next_wakeup().unwrap();
        window.advance(wakeup, &mut list);
        calls += 1;
        assert!(calls <= 100, "the idle work ends");
    }
    // A few systems per call (each call places at least one, up to its budget), so more than
    // one call for the hundred bars' systems.
    assert!(calls > 1, "{calls} calls");
    assert_eq!(window.next_wakeup(), None, "no more waking up");
}

#[test]
fn placing_the_waiting_systems_keeps_what_is_in_sight_still() {
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    // A short window, so that the margin placed around the sight (one viewport, L3) leaves
    // systems waiting above it on the same page.
    let short = Rect::new(0.0, 0.0, 1000.0, 300.0);
    // The full reference score (slurs, dynamics, hairpins: what an estimate leaves out) with its
    // first instrument alone: several systems on each page, so a system placed above the sight
    // moves what is below it (F2.21b L2).
    let mut parts = orchestra_test_scores::full(Size::Normal).to_parts();
    parts.tracks.truncate(1);
    parts.groups.clear();
    let document = Document::from_parts(&parts).unwrap();
    window.open_document(document, &mut list);
    window.layout(short, &mut list);
    // Scrolled down to the lower part of the third page (the second holds one system before a
    // forced page break): the systems there are placed, those above them still wait.
    let page = page_rect(&window, 2);
    let y = page.y0 - page_rect(&window, 0).y0 + 0.75 * page.height();
    let area = window.notation().unwrap().scroll_area();
    window
        .ui_mut()
        .widget_mut::<ScrollArea>(area)
        .unwrap()
        .set_offset(Point::new(0.0, y));
    window.ui_mut().request_layout(area);
    window.layout(short, &mut list);
    let gap = column_gap(&window);
    let first = in_sight(&window).start;
    let span = |window: &MainWindow| {
        window
            .notation()
            .unwrap()
            .state()
            .unwrap()
            .system_span(first, gap)
            .unwrap()
            .0
    };
    let before = (span(&window) - offset(&window).y, offset(&window).y);
    assert!(window.notation().unwrap().waiting() > 0);
    window.finish_view(&mut list);
    window.layout(short, &mut list);
    assert_eq!(window.notation().unwrap().waiting(), 0);
    let after = (span(&window) - offset(&window).y, offset(&window).y);
    // The system stands where it stood in the viewport, to a pixel's rounding of the pages…
    assert!((before.0 - after.0).abs() <= 1.0, "{before:?} {after:?}");
    // …while the column under it did move: the estimates above it were not exact.
    assert!((before.1 - after.1).abs() > 0.0, "{before:?} {after:?}");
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

// -------------------------------------------------------------------------------------------------
// The selection (F2.21c2a, ADR-0063)
// -------------------------------------------------------------------------------------------------

/// The window point of the centre of the `nth` notehead of system 0 (in the order of its items),
/// and the notehead's note ID. Every system is placed first.
fn notehead(window: &MainWindow, nth: usize) -> (Point, NonZeroU64) {
    let view = window.notation().unwrap();
    let state = view.state().unwrap();
    let system = &state.view().systems()[0];
    let row = system.row.as_ref().unwrap();
    let rect = window.ui().rect(view.systems()[0]).unwrap();
    let space = state.pixels_per_space();
    let left = rect.x0 + state.view().geometry().margins.left * state.pixels_per_mm();
    let line = rect.y0 - system.ink.0 * space;
    let heads = row.bars.iter().flat_map(|bar| {
        bar.staves
            .iter()
            .zip(&row.staff_tops)
            .flat_map(move |(items, top)| items.iter().map(move |item| (bar.x, *top, *item)))
    });
    let (bar_x, top, item) = heads
        .filter(|(_, _, item)| {
            matches!(item.shape(), Shape::Glyph(g) if format!("{g:?}").starts_with("NoteheadBlack"))
        })
        .nth(nth)
        .unwrap();
    let (l, t, r, b) = item.bounds();
    let at = Point::new(
        left + (bar_x + f32::midpoint(l, r)) * space,
        line + (top + f32::midpoint(t, b)) * space,
    );
    (at, item.target().unwrap())
}

/// A press and release of the primary button at `at`, with `modifiers` held.
fn click_at(window: &mut MainWindow, list: &mut DisplayList, at: Point, modifiers: Modifiers) {
    window.input(&InputEvent::ModifiersChanged { modifiers }, list);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            &InputEvent::PointerButton {
                button: PointerButton::Left,
                state,
                position: at,
                clicks: 1,
            },
            list,
        );
    }
    window.input(
        &InputEvent::ModifiersChanged {
            modifiers: Modifiers::default(),
        },
        list,
    );
    window.layout(WINDOW, list);
}

/// The description of the score's accessibility node.
fn description(window: &mut MainWindow) -> String {
    let update = window.access_update(true).unwrap();
    update
        .tree_update()
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Document)
        .and_then(|(_, node)| node.description().map(str::to_owned))
        .unwrap()
}

/// The window with every system placed, laid out.
fn placed_window() -> (MainWindow, DisplayList) {
    let (mut window, mut list) = window(true);
    window.finish_view(&mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[test]
fn a_click_on_a_notehead_selects_its_note_and_escape_clears() {
    let (mut window, mut list) = placed_window();
    let pages = window.notation().unwrap().pages().len();
    let (at, note) = notehead(&window, 0);
    click_at(&mut window, &mut list, at, Modifiers::default());
    let selected = window.selection().objects().to_vec();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].raw(), note);
    assert!(matches!(selected[0], Selected::Note(_)));
    assert!(
        window
            .notation()
            .unwrap()
            .state()
            .unwrap()
            .is_highlighted(note)
    );
    // The view's column has the focus, so Escape reaches it (SL2), and the screen reader is told
    // (SL5). The focus came from a click: no ring (F2.21c2b1, ADR-0064 KS6).
    assert_eq!(
        window.ui().focused(),
        Some(window.notation().unwrap().column())
    );
    assert_eq!(
        description(&mut window),
        format!("{pages} pages, 1 item selected")
    );
    press(
        &mut window,
        &mut list,
        &Key::Named(NamedKey::Escape),
        Modifiers::default(),
    );
    window.layout(WINDOW, &mut list);
    assert!(window.selection().is_empty());
    assert!(
        !window
            .notation()
            .unwrap()
            .state()
            .unwrap()
            .is_highlighted(note)
    );
    assert_eq!(description(&mut window), format!("{pages} pages"));
}

#[test]
fn primary_adds_and_removes_and_a_plain_click_replaces() {
    let (mut window, mut list) = placed_window();
    let (first, a) = notehead(&window, 0);
    let (second, b) = notehead(&window, 3);
    assert_ne!(a, b);
    click_at(&mut window, &mut list, first, Modifiers::default());
    click_at(&mut window, &mut list, second, PRIMARY);
    let raw: Vec<_> = window
        .selection()
        .objects()
        .iter()
        .map(|o| o.raw())
        .collect();
    assert_eq!(raw, [a, b]);
    // Primary again on the first: removed.
    click_at(&mut window, &mut list, first, PRIMARY);
    let raw: Vec<_> = window
        .selection()
        .objects()
        .iter()
        .map(|o| o.raw())
        .collect();
    assert_eq!(raw, [b]);
    // A plain click replaces everything.
    click_at(&mut window, &mut list, first, Modifiers::default());
    let raw: Vec<_> = window
        .selection()
        .objects()
        .iter()
        .map(|o| o.raw())
        .collect();
    assert_eq!(raw, [a]);
    // A click on the paper's margin, away from every system, clears.
    let page = page_rect(&window, 0);
    click_at(
        &mut window,
        &mut list,
        Point::new(page.x0 + 5.0, page.y0 + 5.0),
        Modifiers::default(),
    );
    assert!(window.selection().is_empty());
}

#[test]
fn a_bar_then_shift_selects_a_range_described_for_screen_readers() {
    let (mut window, mut list) = placed_window();
    let pages = window.notation().unwrap().pages().len();
    let document = window.project().unwrap().project().editor().document();
    let staves: Vec<_> = document
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
        })
        .collect();
    let bars = document.bars().ids().to_vec();
    let cell = |staff: usize, bar: usize| BarCell {
        staff: staves[staff],
        bar: bars[bar],
    };
    let click = |hit: BarCell, extend: bool| ScoreClick {
        hit: Some(ScoreHit {
            object: None,
            cell: hit,
        }),
        toggle: false,
        extend,
    };
    window.score_click(click(cell(0, 1), false));
    assert_eq!(
        window.selection().range(),
        Some(BarRange::single(cell(0, 1)))
    );
    // Shift extends from the first bar to bar 3 of the second staff: 3 bars on 2 staves.
    window.score_click(click(cell(1, 3), true));
    window.layout(WINDOW, &mut list);
    assert_eq!(
        window.selection().range(),
        Some(BarRange {
            anchor: cell(0, 1),
            focus: cell(1, 3)
        })
    );
    assert_eq!(
        description(&mut window),
        format!("{pages} pages, 3 measures selected on 2 staves")
    );
    // In Italian, with the agreement of the participle.
    assert!(window.set_language(Locale::It, &mut list).unwrap());
    window.layout(WINDOW, &mut list);
    assert_eq!(
        description(&mut window),
        format!("{pages} pagine, 3 battute selezionate su 2 righi")
    );
}

#[test]
fn an_edit_drops_what_it_removed_from_the_selection() {
    let (mut window, mut list) = placed_window();
    // The event `delete_in_bar` deletes: the first of the first voice in bar 0.
    let event = {
        let document = window.project().unwrap().project().editor().document();
        let voice = &document.tracks()[0].instrument().voices()[0];
        voice.events_at(BarIndex::new(0))[0].event().id()
    };
    let command = Command::DeleteEvent(event);
    assert_eq!(command, delete_in_bar(&window, 0));
    let raw = NonZeroU64::new(event.get()).unwrap();
    let cell = {
        let document = window.project().unwrap().project().editor().document();
        BarCell {
            staff: document.tracks()[0].instrument().staves()[0].id(),
            bar: document.bars().ids()[0],
        }
    };
    window.score_click(ScoreClick {
        hit: Some(ScoreHit {
            object: Some(raw),
            cell,
        }),
        toggle: false,
        extend: false,
    });
    assert_eq!(window.selection().objects(), &[Selected::Event(event)]);
    assert!(
        window
            .notation()
            .unwrap()
            .state()
            .unwrap()
            .is_highlighted(raw)
    );
    window.execute(&command, &mut list).unwrap();
    assert!(window.selection().is_empty());
    assert!(
        !window
            .notation()
            .unwrap()
            .state()
            .unwrap()
            .is_highlighted(raw)
    );
}

#[test]
fn a_new_document_clears_the_selection() {
    let (mut window, mut list) = placed_window();
    let (at, _) = notehead(&window, 0);
    click_at(&mut window, &mut list, at, Modifiers::default());
    assert!(!window.selection().is_empty());
    let ids = window.actions().unwrap();
    window.run_action(ids.new, &mut list);
    window.layout(WINDOW, &mut list);
    assert!(window.selection().is_empty());
}

/// Presses `named` with `modifiers` in the window, then lays it out (F2.21c2b1).
fn key(window: &mut MainWindow, list: &mut DisplayList, named: NamedKey, modifiers: Modifiers) {
    press(window, list, &Key::Named(named), modifiers);
    window.layout(WINDOW, list);
}

/// The first `count` events of the first voice of the first track, across bars (F2.21c2b1).
fn first_events(window: &MainWindow, count: usize) -> Vec<orchestra_core_model::EventId> {
    let document = window.project().unwrap().project().editor().document();
    let voice = &document.tracks()[0].instrument().voices()[0];
    (0..u32::try_from(document.bars().len()).unwrap())
        .flat_map(|bar| voice.events_at(BarIndex::new(bar)).iter())
        .map(|placed| placed.event().id())
        .take(count)
        .collect()
}

#[test]
fn tab_focuses_the_score_and_the_arrows_walk_the_first_staff() {
    // F2.21c2b1 (ADR-0064 KS1–KS3): Tab reaches the column of pages, with a visible focus; → with
    // nothing selected selects the first event in sight, then walks the voice; ↓ still scrolls.
    let (mut window, mut list) = placed_window();
    let column = window.notation().unwrap().column();
    for _ in 0..20 {
        if window.ui().focused() == Some(column) {
            break;
        }
        key(&mut window, &mut list, NamedKey::Tab, Modifiers::default());
    }
    assert_eq!(window.ui().focused(), Some(column));
    assert!(window.ui().focus_visible());
    let events = first_events(&window, 3);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    assert_eq!(window.selection().objects(), &[Selected::Event(events[0])]);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    assert_eq!(window.selection().objects(), &[Selected::Event(events[2])]);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    assert_eq!(window.selection().objects(), &[Selected::Event(events[1])]);
    // With nothing selected, ↓ scrolls (with notes selected it would move them a semitone,
    // F2.22a2b precision K1: tests/note_input.rs).
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(window.selection().is_empty());
    let before = offset(&window);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowDown,
        Modifiers::default(),
    );
    assert!(offset(&window).y > before.y);
    assert!(window.selection().is_empty());
}

#[test]
fn primary_end_goes_to_the_last_event_and_the_view_follows() {
    // F2.21c2b1 (ADR-0064 KS2, KS4): the actions of the notation context, and the view scrolling
    // to keep the selection in sight.
    let (mut window, mut list) = placed_window();
    let (at, _) = notehead(&window, 0);
    click_at(&mut window, &mut list, at, Modifiers::default());
    assert!(!window.ui().focus_visible(), "a click shows no ring");
    key(&mut window, &mut list, NamedKey::End, PRIMARY);
    window.finish_view(&mut list);
    window.layout(WINDOW, &mut list);
    let document = window.project().unwrap().project().editor().document();
    let last = document.bars().len() - 1;
    let Selected::Event(event) = window.selection().objects()[0] else {
        panic!("Primary+End selects an event");
    };
    let bar = document.event(event).unwrap().bar();
    assert_eq!(document.bars().ids()[last], bar);
    assert!(offset(&window).y > 0.0, "the view went to the end");
    key(&mut window, &mut list, NamedKey::Home, PRIMARY);
    window.layout(WINDOW, &mut list);
    // Back to the start: the first system in sight, with the least scroll (KS4), so not
    // necessarily the page's top margin.
    assert_eq!(in_sight(&window).start, 0, "and back to the start");
    // Primary+→ goes to the first event of the next bar.
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    let document = window.project().unwrap().project().editor().document();
    let Selected::Event(event) = window.selection().objects()[0] else {
        panic!("Primary+→ selects an event");
    };
    assert_eq!(
        document.event(event).unwrap().bar(),
        document.bars().ids()[1]
    );
}

#[test]
fn shift_extends_by_events_and_by_staves_described_for_screen_readers() {
    // F2.21c2b1 (ADR-0064 KS2): Shift+→ adds the next event, Shift+↓ makes a range on two staves.
    let (mut window, mut list) = placed_window();
    let pages = window.notation().unwrap().pages().len();
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    key(&mut window, &mut list, NamedKey::ArrowRight, SHIFT);
    assert_eq!(window.selection().objects().len(), 2);
    assert_eq!(
        description(&mut window),
        format!("{pages} pages, 2 items selected")
    );
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    assert!(window.selection().range().is_some());
    assert_eq!(
        description(&mut window),
        format!("{pages} pages, 1 measure selected on 2 staves")
    );
}

/// The name of the reader's live node in the next accessibility update (F2.21c2b2a), `None`
/// when the node has no name. The update must carry the node (the test fails otherwise): every
/// change of the reading records it again.
fn reader_label(window: &mut MainWindow) -> Option<String> {
    let update = window.access_update(false).unwrap();
    update
        .tree_update()
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Status)
        .map(|(_, node)| node.label().map(str::to_owned))
        .unwrap()
}

#[test]
fn the_reader_says_each_new_selection_and_again_on_tab() {
    // F2.21c2b2a (ADR-0065 RD1, RD2): each move of the selection gives the live node a new name;
    // Tab back into the score says the same sentence again, through an update without a name
    // first and the window waking itself up to send the sentence.
    let (mut window, mut list) = placed_window();
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    let _ = window.access_update(true);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    let first = window.notation().unwrap().reading().unwrap();
    assert!(first.contains("measure 1, beat 1"), "{first}");
    assert_eq!(reader_label(&mut window), Some(first.clone()));
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    let second = window.notation().unwrap().reading().unwrap();
    assert_ne!(second, first);
    assert_eq!(reader_label(&mut window), Some(second.clone()));
    // The focus leaves the score (in this window the score is the only stop of the Tab ring, so
    // Tab alone would leave the focus where it is), then Tab brings it back: the same sentence,
    // said again.
    window.ui_mut().set_focus(None, &mut list).unwrap();
    key(&mut window, &mut list, NamedKey::Tab, Modifiers::default());
    assert_eq!(window.ui().focused(), Some(column));
    assert_eq!(reader_label(&mut window), None, "first without a name");
    assert!(window.notation().unwrap().reading_waiting());
    let wakeup = window.next_wakeup().unwrap();
    window.advance(wakeup, &mut list);
    assert_eq!(reader_label(&mut window), Some(second), "then the sentence");
    assert!(!window.notation().unwrap().reading_waiting());
}
