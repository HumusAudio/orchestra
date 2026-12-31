// SPDX-License-Identifier: GPL-3.0-or-later

//! Meters and beat groupings in the main window (SCALETTA F2.22b2, ADR-0066 precisions AH5–AH10):
//! the two dialogs from their keys and menus, what is typed and what is chosen, *OK* off while a
//! mixed meter has no grouping, a time signature double-clicked and deleted, the refusals, and the
//! page drawn after each change. Real keys and clicks into the window, headless (CLAUDE.md §3), on
//! the empty piano of `orchestra-test-scores`, whose bars get their rests here.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use accesskit::Role;
use orchestra_app::{MainWindow, SceneContext};
use orchestra_core_model::{BarId, Command, Document, RestValue, Selected, meter_text};
use orchestra_core_time::BarIndex;
use orchestra_notation_layout::item::Item;
use orchestra_test_scores::empty_piano;
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, Key, Modifiers, NamedKey, Platform, Point, PointerButton,
    Rect, WindowApp,
};

mod common;
use common::{PRIMARY, press};

/// The window's size in these tests, logical pixels: a page's width at 100 % fits.
const WINDOW: Rect = Rect::new(0.0, 0.0, 1000.0, 700.0);

/// No modifier.
const PLAIN: Modifiers = Modifiers {
    primary: false,
    shift: false,
    alt: false,
    secondary: false,
};

/// Shift alone.
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..PLAIN
};

/// The main window in en-US holding a piano with `bars` bars of 4/4, a whole-bar rest on each
/// staff, laid out, the focus in the score and the first bar of the treble staff selected.
fn window(bars: u32) -> (MainWindow, DisplayList) {
    let mut editor = orchestra_core_model::Editor::new(empty_piano(1));
    for command in [
        Command::AddBars {
            at: BarIndex::new(1),
            count: bars,
        },
        Command::DeleteBars {
            at: BarIndex::new(0),
            count: 1,
        },
    ] {
        editor.execute(&command).unwrap();
    }
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    window.open_document(editor.document().clone(), &mut list);
    window.layout(WINDOW, &mut list);
    window.finish_view(&mut list);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    window.layout(WINDOW, &mut list);
    // The first event, then its bar.
    key(&mut window, &mut list, NamedKey::ArrowRight, PLAIN);
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    key(&mut window, &mut list, NamedKey::ArrowUp, SHIFT);
    assert!(window.selection().range().is_some());
    (window, list)
}

/// Presses the character `c` with `modifiers`, then lays out.
fn chord_key(window: &mut MainWindow, list: &mut DisplayList, c: char, modifiers: Modifiers) {
    press(window, list, &Key::Character(c.to_string()), modifiers);
    window.layout(WINDOW, list);
}

/// Presses the named key `named` with `modifiers`, then lays out.
fn key(window: &mut MainWindow, list: &mut DisplayList, named: NamedKey, modifiers: Modifiers) {
    press(window, list, &Key::Named(named), modifiers);
    window.layout(WINDOW, list);
}

/// Types `text` in the field that has the focus, in place of all it holds.
fn retype(window: &mut MainWindow, list: &mut DisplayList, text: &str) {
    chord_key(window, list, 'a', PRIMARY);
    key(window, list, NamedKey::Delete, PLAIN);
    for letter in text.chars() {
        chord_key(window, list, letter, PLAIN);
        window.input(&InputEvent::Text(letter.to_string()), list);
        window.layout(WINDOW, list);
    }
}

/// The window's document.
fn document(window: &MainWindow) -> &Document {
    window.project().unwrap().project().editor().document()
}

/// The ID of bar `i`.
fn bar(window: &MainWindow, i: u32) -> BarId {
    document(window).bars().id_at(BarIndex::new(i)).unwrap()
}

/// The steps that can be undone.
fn undo_steps(window: &MainWindow) -> usize {
    window.project().unwrap().project().editor().undo_steps()
}

/// The time signatures: the bar each stands at, its meter and its grouping.
fn meters(window: &MainWindow) -> Vec<(u32, String, Vec<u8>)> {
    document(window)
        .meter_map()
        .meter_changes()
        .iter()
        .map(|(bar, change)| {
            let groups = change.grouping.map(|g| g.groups().to_vec());
            (
                bar.get(),
                meter_text(&change.meter),
                groups.unwrap_or_default(),
            )
        })
        .collect()
}

/// The number of bars, after checking that every one is drawn and holds one whole-bar rest on each
/// staff.
fn silent_bars(window: &MainWindow) -> usize {
    let doc = document(window);
    let bars = doc.bars().len();
    for voice in doc.tracks()[0].instrument().voices() {
        for i in 0..u32::try_from(bars).unwrap() {
            let events = voice.events_at(BarIndex::new(i));
            assert_eq!(events.len(), 1, "bar {i}");
            let whole = matches!(events[0].event().body(),
                orchestra_core_model::EventBody::Rest(rest) if rest.value() == RestValue::WholeBar);
            assert!(whole, "bar {i}");
        }
    }
    let drawn: usize = window
        .notation()
        .unwrap()
        .arrangement()
        .0
        .iter()
        .map(ExactSizeIterator::len)
        .sum();
    assert_eq!(drawn, bars);
    bars
}

/// The screen reader's last sentence.
fn reading(window: &MainWindow) -> String {
    window.notation().unwrap().reading().unwrap_or_default()
}

/// The message at the bottom of the score.
fn toast(window: &MainWindow) -> Option<String> {
    window.ui().toast_text().map(str::to_owned)
}

/// The dialogs open.
fn dialogs(window: &MainWindow) -> usize {
    window.ui().dialogs().count()
}

/// The names and values of the nodes with `role`.
fn nodes(window: &mut MainWindow, role: Role) -> Vec<String> {
    let update = window.access_update(true).unwrap();
    update
        .tree_update()
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == role)
        .flat_map(|(_, node)| [node.label(), node.value()])
        .flatten()
        .map(str::to_owned)
        .collect()
}

/// Whether the dialog's *OK* can be pressed.
fn ok_enabled(window: &mut MainWindow) -> bool {
    let update = window.access_update(true).unwrap();
    let ok = update
        .tree_update()
        .nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Button && node.label() == Some("OK"))
        .map(|(_, node)| !node.is_disabled());
    ok.unwrap()
}

/// Opens *Group beats…* from the Add menu.
fn open_beats(window: &mut MainWindow, list: &mut DisplayList) {
    let action = window.actions().unwrap().group_beats;
    if Platform::CURRENT == Platform::MacOs {
        window.run_action(action, list);
        window.layout(WINDOW, list);
        return;
    }
    let alt = Modifiers { alt: true, ..PLAIN };
    chord_key(window, list, 'a', alt);
    chord_key(window, list, 'p', PLAIN);
}

/// The middle of the first digit of the time signature drawn at the start of `bar` (not of the
/// announcement at the end of the line before), in the window; `None` if the bar is not drawn.
fn meter_point(window: &MainWindow, bar: BarId) -> Option<Point> {
    let view = window.notation().unwrap();
    let state = view.state().unwrap();
    let space = state.pixels_per_space();
    let left = state.view().geometry().margins.left * state.pixels_per_mm();
    for (placed, id) in state.view().systems().iter().zip(view.systems()) {
        let Some(found) = placed
            .row
            .as_ref()
            .and_then(|row| row.bars.iter().find(|b| b.bar == bar))
        else {
            continue;
        };
        let item: &Item = found.staves[0]
            .iter()
            .find(|item| item.target() == Some(bar.meter_target()))
            .unwrap();
        let rect = window.ui().rect(*id).unwrap();
        let (x0, y0, x1, y1) = item.bounds();
        return Some(Point::new(
            rect.x0 + left + (found.x + f32::midpoint(x0, x1)) * space,
            rect.y0 + (f32::midpoint(y0, y1) - placed.ink.0) * space,
        ));
    }
    None
}

/// Clicks at `at`, `clicks` telling which click of a series it is.
fn click(window: &mut MainWindow, list: &mut DisplayList, at: Point, clicks: u8) {
    window.input(&InputEvent::PointerMoved { position: at }, list);
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            &InputEvent::PointerButton {
                button: PointerButton::Left,
                state,
                position: at,
                clicks,
            },
            list,
        );
    }
    window.layout(WINDOW, list);
}

/// AH5, AH7, AH8: Shift+M, a meter typed, Enter: the bars are written again with their whole-bar
/// rests, in one undo step, the reader hears the meter, and the page shows every bar. Escape, or
/// the meter that is there already, changes nothing.
#[test]
fn a_meter_is_typed() {
    let (mut window, mut list) = window(6);
    let steps = undo_steps(&window);
    for last in [NamedKey::Escape, NamedKey::Enter] {
        chord_key(&mut window, &mut list, 'm', SHIFT);
        assert_eq!(dialogs(&window), 1);
        key(&mut window, &mut list, last, PLAIN);
        assert_eq!((dialogs(&window), undo_steps(&window)), (0, steps));
    }
    chord_key(&mut window, &mut list, 'm', SHIFT);
    retype(&mut window, &mut list, "3/4");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!((dialogs(&window), undo_steps(&window)), (0, steps + 1));
    assert_eq!(meters(&window), [(0, "3/4".to_owned(), vec![])]);
    assert_eq!(silent_bars(&window), 8);
    assert_eq!(reading(&window), "time signature 3/4");
    assert_eq!(
        window.selection().range().unwrap().focus.bar,
        bar(&window, 0)
    );
    chord_key(&mut window, &mut list, 'z', PRIMARY);
    assert_eq!(silent_bars(&window), 6);
}

/// AH6: a mixed meter keeps *OK* and Enter off until its beats are grouped, by the list or by
/// typing; then a line says that it can be changed later. A text that is no meter, and groups that
/// do not add up, keep it off too and say why.
#[test]
fn a_mixed_meter_asks_for_its_grouping() {
    let (mut window, mut list) = window(7);
    chord_key(&mut window, &mut list, 'm', SHIFT);
    retype(&mut window, &mut list, "7/");
    assert!(!ok_enabled(&mut window));
    let line = "Type a time signature, such as 7/8 or 3+2+2/8.";
    assert!(nodes(&mut window, Role::Status).contains(&line.to_owned()));
    retype(&mut window, &mut list, "7/8");
    assert!(!ok_enabled(&mut window));
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(dialogs(&window), 1, "Enter is off too");
    let line = "Choose how the beats are grouped.";
    assert!(nodes(&mut window, Role::Status).contains(&line.to_owned()));
    // The grouping's field.
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    retype(&mut window, &mut list, "2+2");
    assert!(!ok_enabled(&mut window));
    let line = "Type groups that add up to 7/8, such as 2+2+3 for 7/8.";
    assert!(nodes(&mut window, Role::Status).contains(&line.to_owned()));
    // The list under it: the second way of counting.
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    assert!(ok_enabled(&mut window));
    assert!(
        nodes(&mut window, Role::Status)
            .iter()
            .any(|text| text.starts_with("The grouping can be changed later"))
    );
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(meters(&window), [(0, "7/8".to_owned(), vec![3, 2, 2])]);
    assert_eq!(reading(&window), "time signature 7/8, beats 3+2+2");
    assert_eq!(silent_bars(&window), 8);
    // Open again: the answer is there, and the whole bar is one too.
    chord_key(&mut window, &mut list, 'm', SHIFT);
    assert!(ok_enabled(&mut window));
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    retype(&mut window, &mut list, "7");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(meters(&window), [(0, "7/8".to_owned(), vec![])]);
}

/// AH9: a click selects the drawn time signature, which is read; a double click opens its dialog
/// on its own bar; Delete takes it away and the meter before goes on; the first one stays, and the
/// reason is said and shown.
#[test]
fn a_time_signature_on_the_page() {
    let (mut window, mut list) = window(4);
    // Bar 1 on: 3/4, chosen in the list of the common ones (one row above 4/4).
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    chord_key(&mut window, &mut list, 'm', SHIFT);
    key(&mut window, &mut list, NamedKey::Tab, SHIFT);
    key(&mut window, &mut list, NamedKey::ArrowUp, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(meters(&window)[1..], [(1, "3/4".to_owned(), vec![])]);
    assert_eq!(silent_bars(&window), 5);
    let second = bar(&window, 1);
    let at = meter_point(&window, second).unwrap();
    click(&mut window, &mut list, at, 1);
    assert_eq!(dialogs(&window), 0);
    assert_eq!(window.selection().objects(), [Selected::Meter(second)]);
    assert_eq!(reading(&window), "time signature 3/4, measure 2");
    click(&mut window, &mut list, at, 2);
    assert_eq!(dialogs(&window), 1);
    retype(&mut window, &mut list, "2/4");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(meters(&window)[1..], [(1, "2/4".to_owned(), vec![])]);
    let at = meter_point(&window, second).unwrap();
    click(&mut window, &mut list, at, 1);
    key(&mut window, &mut list, NamedKey::Delete, PLAIN);
    assert_eq!(meters(&window), [(0, "4/4".to_owned(), vec![])]);
    assert_eq!(silent_bars(&window), 4);
    // The first.
    let steps = undo_steps(&window);
    let at = meter_point(&window, bar(&window, 0)).unwrap();
    click(&mut window, &mut list, at, 1);
    key(&mut window, &mut list, NamedKey::Delete, PLAIN);
    assert_eq!(undo_steps(&window), steps);
    assert!(
        toast(&window)
            .unwrap()
            .starts_with("The first time signature cannot be deleted")
    );
}

/// AH7: with the check box on, the bars keep their number and their contents.
#[test]
fn the_bars_are_kept_when_asked() {
    let (mut window, mut list) = window(4);
    chord_key(&mut window, &mut list, 'm', SHIFT);
    retype(&mut window, &mut list, "3/4");
    // The grouping's field, its list, the check box.
    for _ in 0..3 {
        key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    }
    key(&mut window, &mut list, NamedKey::Space, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(meters(&window), [(0, "3/4".to_owned(), vec![])]);
    assert_eq!(silent_bars(&window), 4);
}

/// AH10: *Group beats…* counts only the selected bars, says how many, and not the drawn time
/// signature; bars of two meters are refused with the reason.
#[test]
fn beats_are_grouped_bar_by_bar() {
    let (mut window, mut list) = window(4);
    open_beats(&mut window, &mut list);
    assert_eq!(dialogs(&window), 1);
    // The list has the focus: the usual beats, then 2+3+3, 3+3+2.
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    let own = document(&window).meter_map().bar_groupings().to_vec();
    assert_eq!(own.len(), 1);
    assert_eq!((own[0].0.get(), own[0].1.groups()), (0, &[3, 3, 2][..]));
    assert_eq!(meters(&window), [(0, "4/4".to_owned(), vec![])]);
    assert_eq!(
        toast(&window).as_deref(),
        Some("Beats grouped in one measure")
    );
    // Back to the time signature's: the first row.
    open_beats(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::Home, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(document(&window).meter_map().bar_groupings(), []);
    // Two meters selected.
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    chord_key(&mut window, &mut list, 'm', SHIFT);
    retype(&mut window, &mut list, "3/4");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    let shift_primary = Modifiers {
        shift: true,
        ..PRIMARY
    };
    key(&mut window, &mut list, NamedKey::ArrowLeft, shift_primary);
    open_beats(&mut window, &mut list);
    assert_eq!(dialogs(&window), 0);
    assert_eq!(
        toast(&window).as_deref(),
        Some("The beats can be grouped only in measures with the same time signature")
    );
}

/// The row of a meter typed is brought into sight in the list of the common ones, though it is far
/// down.
#[test]
fn the_row_of_a_typed_meter_is_in_sight() {
    let (mut window, mut list) = window(2);
    chord_key(&mut window, &mut list, 'm', SHIFT);
    key(&mut window, &mut list, NamedKey::Tab, SHIFT);
    let common = window.ui().focused().unwrap();
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    let top = window.ui().rect(common).unwrap().y0;
    // Not among them: a row of its own at the end.
    retype(&mut window, &mut list, "15/16");
    assert!(window.ui().rect(common).unwrap().y0 < top);
}
