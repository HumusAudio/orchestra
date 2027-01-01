// SPDX-License-Identifier: GPL-3.0-or-later

//! Meters and beat groupings in the main window (SCALETTA F2.22b2, ADR-0066 precisions AH5–AH10)
//! and the properties of a bar (F2.22b3, AH11–AH14):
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
use orchestra_core_model::{
    BarFullness, BarId, Command, Document, RestValue, Selected, meter_sign_text,
};
use orchestra_core_time::{BarIndex, BarKind};
use orchestra_notation_layout::item::{Item, Shape};
use orchestra_notation_layout::smufl::Glyph;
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
                meter_sign_text(&change.meter, change.symbol),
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

/// F2.22b4: C typed (AI3) is drawn in place of 4/4, a grouping kept (AI4), in one undo step; the
/// reader says its name and its numbers (AI6). The dialog opens on the sign; the list names it, and
/// the row under 2/2 writes the cut C.
#[test]
fn common_and_cut_time() {
    let (mut window, mut list) = window(4);
    let drawn = |window: &MainWindow| -> Vec<Glyph> {
        let target = bar(window, 0).meter_target();
        let state = window.notation().unwrap().state().unwrap();
        let row = state.view().systems()[0].row.as_ref().unwrap();
        row.bars[0].staves[0]
            .iter()
            .filter(|item| item.target() == Some(target))
            .filter_map(|item| match item.shape() {
                Shape::Glyph(glyph) => Some(glyph),
                _ => None,
            })
            .collect()
    };
    chord_key(&mut window, &mut list, 'm', SHIFT);
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    retype(&mut window, &mut list, "2+2");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(drawn(&window), [Glyph::TimeSig4, Glyph::TimeSig4]);
    let steps = undo_steps(&window);
    chord_key(&mut window, &mut list, 'm', SHIFT);
    retype(&mut window, &mut list, "c");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(undo_steps(&window), steps + 1);
    assert_eq!(meters(&window), [(0, "C".to_owned(), vec![2, 2])]);
    assert_eq!(drawn(&window), [Glyph::TimeSigCommon]);
    assert_eq!(
        reading(&window),
        "time signature common time, 4/4, beats 2+2"
    );
    // Open again on C: four rows further down is the cut C, after 5/4, 6/4 and 2/2.
    chord_key(&mut window, &mut list, 'm', SHIFT);
    // A list tells the screen reader its selected row.
    let row = "4/4, common time".to_owned();
    assert!(nodes(&mut window, Role::ListBox).contains(&row));
    key(&mut window, &mut list, NamedKey::Tab, SHIFT);
    for _ in 0..4 {
        key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    }
    let row = "2/2, cut time".to_owned();
    assert!(nodes(&mut window, Role::ListBox).contains(&row));
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(meters(&window), [(0, "C|".to_owned(), vec![])]);
    assert_eq!(drawn(&window), [Glyph::TimeSigCutCommon]);
    assert_eq!(reading(&window), "time signature cut time, 2/2");
    chord_key(&mut window, &mut list, 'z', PRIMARY);
    assert_eq!(drawn(&window), [Glyph::TimeSigCommon]);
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
    let line = "Type a time signature, such as 7/8, 3+2+2/8, C or C|.";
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

/// Opens *Measure properties…* (no key by default: by its action, as the menu does).
fn open_properties(window: &mut MainWindow, list: &mut DisplayList) {
    let action = window.actions().unwrap().bar_properties;
    window.run_action(action, list);
    window.layout(WINDOW, list);
    assert_eq!(dialogs(window), 1);
}

/// The irregular bars: which, how long (over 8) and of what kind.
fn irregular(window: &MainWindow) -> Vec<(u32, i64, BarKind)> {
    document(window)
        .meter_map()
        .irregular_bars()
        .iter()
        .map(|(bar, it)| {
            let length = it.length.as_rational();
            let eighths = length.numerator() * 8 / length.denominator();
            (bar.get(), eighths, it.kind)
        })
        .collect()
}

/// Whether the status line of the dialog says `line`.
fn says(window: &mut MainWindow, line: &str) -> bool {
    nodes(window, Role::Status).contains(&line.to_owned())
}

/// AH11, AH12, AH14: *Pickup* on the first bar proposes a quarter and leaves the bar out of the
/// numbering, in one undo step; the bar is read as shorter, and the page marks it; back to
/// *Normal* everything is as before.
#[test]
fn the_first_bar_becomes_a_pickup() {
    let (mut window, mut list) = window(3);
    let steps = undo_steps(&window);
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    assert!(ok_enabled(&mut window));
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!((dialogs(&window), undo_steps(&window)), (0, steps + 1));
    assert_eq!(irregular(&window), [(0, 2, BarKind::AlignEnd)]);
    let doc = document(&window);
    assert_eq!(doc.meter_map().uncounted_bars(), [BarIndex::FIRST]);
    let second = doc.bar_label(bar(&window, 1)).unwrap().unwrap();
    assert_eq!(second.number, 1);
    // The silence of a pickup of a quarter is a quarter rest on every staff.
    for voice in doc.tracks()[0].instrument().voices() {
        let events = voice.events_at(BarIndex::FIRST);
        assert_eq!(events.len(), 1);
        assert!(matches!(events[0].event().body(),
            orchestra_core_model::EventBody::Rest(rest)
                if matches!(rest.value(), RestValue::Value(value)
                    if value.base() == orchestra_core_model::BaseValue::Quarter)));
    }
    assert!(!window.selection().is_empty());
    let marks = |window: &MainWindow| {
        let state = window.notation().unwrap().state().unwrap();
        state.view().systems()[0].fullness.clone()
    };
    assert_eq!(marks(&window), [(0, BarFullness::Less)]);
    assert_eq!(reading(&window), "Measure properties changed");
    // The bar after it and back: the reader says what the − shows.
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    key(&mut window, &mut list, NamedKey::ArrowLeft, PRIMARY);
    assert!(
        reading(&window).ends_with("shorter than its time signature"),
        "{}",
        reading(&window)
    );
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowUp, PLAIN);
    // The check box goes off by itself, though the dialog was opened again (F2.22b5).
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(irregular(&window), []);
    assert_eq!(silent_bars(&window), 3);
    assert_eq!(document(&window).meter_map().uncounted_bars(), []);
    assert_eq!(marks(&window), []);
}

/// The check box of a pickup opened again is the user's as soon as they touch it: turned off and on,
/// it stays on with another kind (F2.22b5).
#[test]
fn a_touched_check_box_stays() {
    let (mut window, mut list) = window(3);
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    open_properties(&mut window, &mut list);
    for _ in 0..2 {
        key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    }
    key(&mut window, &mut list, NamedKey::Space, PLAIN);
    key(&mut window, &mut list, NamedKey::Space, PLAIN);
    for _ in 0..2 {
        key(&mut window, &mut list, NamedKey::Tab, SHIFT);
    }
    key(&mut window, &mut list, NamedKey::ArrowUp, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(irregular(&window), []);
    assert_eq!(
        document(&window).meter_map().uncounted_bars(),
        [BarIndex::FIRST]
    );
}

/// AH12: the check box *Pickup* turned on goes off with another kind, and stays when the user has
/// chosen; on another bar it is never touched.
#[test]
fn the_check_box_follows_the_pickup() {
    let (mut window, mut list) = window(3);
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(irregular(&window), [(0, 2, BarKind::AlignStart)]);
    assert_eq!(document(&window).meter_map().uncounted_bars(), []);
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(irregular(&window)[1..], [(1, 2, BarKind::AlignEnd)]);
    assert_eq!(document(&window).meter_map().uncounted_bars(), []);
}

/// AH11: a length typed into a normal bar makes it a longer one; what is no length, a pickup too
/// long and a wrong number keep *OK* off and say why; the same answer again changes nothing.
#[test]
fn a_length_and_a_number_are_typed() {
    let (mut window, mut list) = window(3);
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    retype(&mut window, &mut list, "5/");
    assert!(!ok_enabled(&mut window));
    assert!(says(&mut window, "Type a length, such as 1/4 or 5/8."));
    retype(&mut window, &mut list, "5/4");
    assert!(ok_enabled(&mut window));
    // A pickup is shorter than the meter: the kind chosen now proposes a length that is.
    key(&mut window, &mut list, NamedKey::Tab, SHIFT);
    key(&mut window, &mut list, NamedKey::ArrowUp, PLAIN);
    assert!(ok_enabled(&mut window));
    key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    retype(&mut window, &mut list, "5/4");
    assert!(!ok_enabled(&mut window));
    assert!(says(&mut window, "A pickup measure is shorter than 4/4."));
    key(&mut window, &mut list, NamedKey::Tab, SHIFT);
    key(&mut window, &mut list, NamedKey::ArrowDown, PLAIN);
    for _ in 0..3 {
        key(&mut window, &mut list, NamedKey::Tab, PLAIN);
    }
    retype(&mut window, &mut list, "x");
    assert!(!ok_enabled(&mut window));
    assert!(says(
        &mut window,
        "Type a number from 0 to 9999, or leave the field empty."
    ));
    retype(&mut window, &mut list, "40");
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!(irregular(&window), [(1, 10, BarKind::AlignStart)]);
    assert_eq!(
        document(&window).meter_map().numbering_restarts(),
        [(BarIndex::new(1), 40)]
    );
    let steps = undo_steps(&window);
    open_properties(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::Enter, PLAIN);
    assert_eq!((dialogs(&window), undo_steps(&window)), (0, steps));
}

/// AH13: every system but the first shows its first bar's number, and the number follows the bars
/// put in before it without the music being placed again.
#[test]
fn the_numbers_follow_the_bars() {
    let (mut window, mut list) = window(40);
    let numbers = |window: &MainWindow| -> Vec<(usize, Option<u32>)> {
        let state = window.notation().unwrap().state().unwrap();
        let systems = state.view().systems().iter();
        systems
            .map(|s| (s.system.first, s.number.map(|label| label.number)))
            .collect()
    };
    let check = |window: &MainWindow| {
        let all = numbers(window);
        assert!(all.len() > 2);
        assert_eq!(all[0], (0, None));
        for (first, number) in &all[1..] {
            assert_eq!(number.unwrap() as usize, first + 1);
        }
    };
    check(&window);
    // Insert puts one empty bar before the selected one.
    let insert = window.actions().unwrap().insert_bar;
    window.run_action(insert, &mut list);
    window.layout(WINDOW, &mut list);
    window.finish_view(&mut list);
    assert_eq!(document(&window).bars().len(), 41);
    check(&window);
}
