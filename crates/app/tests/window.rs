// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window (F2.21a1; until then the demonstration window of F2.09c): the menu bar and the
//! score area under it, and nothing left of the main window's controls. Where the system draws
//! no frame, the menus go into our title bar, whose Close reaches the window (F2.11b2, ADR-0049).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use accesskit::Role;
use orchestra_app::{MainWindow, SceneContext};
use orchestra_ui::{
    ButtonState, Decorations, DisplayList, InputEvent, Point, PointerButton, Rect, WidgetId,
    WindowApp, WindowRequest,
};

mod common;
use common::demo;

/// A click at the centre of `id`.
fn click(demo: &mut MainWindow, list: &mut DisplayList, id: WidgetId) {
    let r = demo.ui().rect(id).unwrap();
    let at = Point::new(f32::midpoint(r.x0, r.x1), f32::midpoint(r.y0, r.y1));
    for state in [ButtonState::Pressed, ButtonState::Released] {
        demo.input(
            &InputEvent::PointerButton {
                button: PointerButton::Left,
                state,
                position: at,
                clicks: 1,
            },
            list,
        );
    }
}

/// The nodes of the whole accessibility tree, by role, with their names.
fn controls(demo: &mut MainWindow) -> Vec<(Role, Option<String>, u64)> {
    let update = demo.access_update(true).unwrap();
    update
        .tree_update()
        .nodes
        .iter()
        .filter(|(_, node)| node.role() != Role::GenericContainer)
        .map(|(id, node)| (node.role(), node.label().map(str::to_owned), id.0))
        .collect()
}

#[test]
fn the_window_is_named_and_holds_the_menus_and_nothing_else() {
    // F2.21a1 (choice V1 of F2.21a): the demonstration's controls are gone; the window is the
    // menus and the score area. The notation view in it (F2.21a2) brings its scroll area and its
    // Document node, checked in `tests/notation.rs`.
    let (mut demo, _) = demo();
    let nodes = controls(&mut demo);
    assert!(nodes.iter().any(|(role, label, _)| *role == Role::Window
        && label.as_deref() == Some("Untitled — Orchestra")));
    for gone in [
        Role::CheckBox,
        Role::Switch,
        Role::Slider,
        Role::TextInput,
        Role::Splitter,
    ] {
        assert!(
            nodes.iter().all(|(role, _, _)| *role != gone),
            "{gone:?} is left over from the main window"
        );
    }
}

#[test]
fn the_score_area_fills_the_window_under_the_menu_bar() {
    // The score area takes all the room the menu bar leaves (F2.21a1): the whole width, from the
    // bar's bottom edge (the window's top on macOS, whose menus are the system's) to the bottom.
    let (demo, _) = demo();
    let area = demo.ui().rect(demo.score_area()).unwrap();
    assert_eq!((area.x0, area.x1, area.y1), (0.0, 640.0, 370.0));
    match demo.menu_bar().and_then(|bar| demo.ui().rect(bar)) {
        Some(bar) => assert!((area.y0 - bar.y1).abs() < f32::EPSILON, "{area:?} {bar:?}"),
        None => assert!(area.y0.abs() < f32::EPSILON),
    }
}

#[test]
fn without_the_systems_frame_the_menus_are_in_our_title_bar_and_close_reaches_the_window() {
    let context = SceneContext::new().unwrap();
    let mut framed = MainWindow::with_decorations(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
        Decorations::Own,
        None,
    );
    let mut list = DisplayList::new();
    framed.layout(Rect::from_origin_size(0.0, 0.0, 640.0, 370.0), &mut list);
    // On Linux and Windows (macOS gives its menus to the system and has no drawn bar).
    if orchestra_ui::Platform::CURRENT == orchestra_ui::Platform::MacOs {
        return;
    }
    assert!(framed.ui().title_bar().is_some());
    assert_eq!(
        framed.ui().menu_bar_titles().count(),
        6,
        "File, Edit, View, Add, Format, Help"
    );
    // GNOME's default: only Close, named from the catalogue.
    let buttons: Vec<WidgetId> = framed.ui().title_bar_buttons().collect();
    assert_eq!(buttons.len(), 1);
    // Our Close asks the window to ask the app, as the system's own button does (F2.12a5b).
    click(&mut framed, &mut list, buttons[0]);
    assert_eq!(
        framed.take_window_request(),
        Some(WindowRequest::RequestClose)
    );
    assert_eq!(framed.take_window_request(), None);
    // With the system's frame there is no title bar.
    let (plain, _) = demo();
    assert!(plain.ui().title_bar().is_none());
}
