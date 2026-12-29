// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Instruments…* dialog in the main window (SCALETTA F2.22e2, ADR-0068 precisions AA1–AA8):
//! what a new, empty score shows, the dialog driven by the keyboard and the pointer, the one undo
//! step of *OK*, the names changed there and from the score (F2.22e3b), and what the selection, note input and the screen reader do afterwards. Real key
//! presses into the window, headless (CLAUDE.md §3).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use accesskit::Role;
use orchestra_app::{MainWindow, SceneContext};
use orchestra_core_model::{Document, InstrumentKind, Selection};
use orchestra_i18n::Locale;
use orchestra_notation_layout::item::ItemKind;
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, Key, Modifiers, NamedKey, Point, PointerButton, Rect,
    WindowApp,
};

mod common;
use common::{PRIMARY, press};

/// The window's size in these tests, logical pixels.
const WINDOW: Rect = Rect::new(0.0, 0.0, 1000.0, 700.0);

/// The main window in en-US with a new project (no instrument), laid out, the focus in the score.
fn window() -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    window.layout(WINDOW, &mut list);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    window.layout(WINDOW, &mut list);
    (window, list)
}

/// Types the character `c`, then lays out.
fn type_key(window: &mut MainWindow, list: &mut DisplayList, c: char) {
    let key = Key::Character(c.to_string());
    press(window, list, &key, Modifiers::default());
    window.layout(WINDOW, list);
}

/// Presses `named` `times` times, then lays out.
fn key(window: &mut MainWindow, list: &mut DisplayList, named: NamedKey, times: usize) {
    for _ in 0..times {
        press(window, list, &Key::Named(named), Modifiers::default());
    }
    window.layout(WINDOW, list);
}

/// The window's document.
fn document(window: &MainWindow) -> &Document {
    window.project().unwrap().project().editor().document()
}

/// The names of the score's instruments, top to bottom.
fn names(window: &MainWindow) -> Vec<String> {
    document(window)
        .tracks()
        .iter()
        .map(|track| track.instrument().name().to_owned())
        .collect()
}

/// The steps the editor can undo.
fn undo_steps(window: &MainWindow) -> usize {
    window.project().unwrap().project().editor().undo_steps()
}

/// Selects `kind` in the open dialog's list of kinds, which has the focus, and adds it.
fn add(window: &mut MainWindow, list: &mut DisplayList, kind: InstrumentKind) {
    let row = InstrumentKind::ALL.iter().position(|k| *k == kind).unwrap();
    key(window, list, NamedKey::Home, 1);
    key(window, list, NamedKey::ArrowDown, row);
    key(window, list, NamedKey::Space, 1);
}

/// The values of the accessibility nodes with `role`, in tree order.
fn values(window: &mut MainWindow, role: Role) -> Vec<Option<String>> {
    let update = window.access_update(true).unwrap();
    let nodes = &update.tree_update().nodes;
    nodes
        .iter()
        .filter(|(_, node)| node.role() == role)
        .map(|(_, node)| node.value().or_else(|| node.label()).map(str::to_owned))
        .collect()
}

/// What the screen reader said last about the score.
fn reading(window: &MainWindow) -> Option<String> {
    window.notation().unwrap().reading()
}

/// Clicks at the centre of `rect`, `clicks` telling which click of a series it is.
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

/// The centre of `rect`.
fn centre(rect: Rect) -> Point {
    Point::new(
        f32::midpoint(rect.x0, rect.x1),
        f32::midpoint(rect.y0, rect.y1),
    )
}

/// AA6: an empty score says what to do and its button opens the dialog; N says the same; the
/// notice goes with the first instrument and comes back when it is undone.
#[test]
fn an_empty_score_offers_the_dialog() {
    let (mut window, mut list) = window();
    let button = window.notation().unwrap().notice_button().unwrap();
    let rect = window.ui().rect(button).unwrap();
    let area = window.ui().rect(window.score_area()).unwrap();
    assert!(area.contains(centre(rect)), "{rect:?} in {area:?}");
    type_key(&mut window, &mut list, 'n');
    assert!(window.note_input().is_none());
    let said = "The score has no instruments yet. Add one with Instruments… to start writing.";
    assert_eq!(window.ui().toast_text(), Some(said));
    assert_eq!(reading(&window).as_deref(), Some(said));
    click(&mut window, &mut list, centre(rect), 1);
    assert_eq!(window.ui().dialogs().count(), 1);
    add(&mut window, &mut list, InstrumentKind::Piano);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), ["Piano"]);
    assert_eq!(window.notation().unwrap().notice_button(), None);
    // The focus is in the score and its first bar is selected: N, then C, writes.
    assert!(window.selection().range().is_some());
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    assert_eq!(undo_steps(&window), 2);
    for _ in 0..2 {
        press(
            &mut window,
            &mut list,
            &Key::Character("z".to_owned()),
            PRIMARY,
        );
    }
    window.layout(WINDOW, &mut list);
    assert_eq!(names(&window), [""; 0]);
    assert!(window.note_input().is_none(), "nowhere to write");
    assert!(window.notation().unwrap().notice_button().is_some());
}

/// AA1–AA4, AA7: I opens, several instruments go in at once, in score order, numbered, as one
/// undo step; the reader counts them; Escape and an unchanged OK do nothing.
#[test]
fn instruments_come_and_go_in_one_step() {
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'i');
    assert_eq!(window.ui().dialogs().count(), 1);
    assert_eq!(
        values(&mut window, Role::ListBox),
        [
            Some("Piccolo, Woodwinds".to_owned()),
            // Empty: only its name.
            Some("In the score".to_owned())
        ]
    );
    for kind in [
        InstrumentKind::Violin,
        InstrumentKind::Clarinet,
        InstrumentKind::Violin,
    ] {
        add(&mut window, &mut list, kind);
    }
    // The one just added is selected on the right and said; the document is untouched (AA3).
    assert_eq!(
        values(&mut window, Role::ListBox),
        [
            Some("Violin, Strings".to_owned()),
            Some("Violin 2".to_owned())
        ]
    );
    assert!(
        values(&mut window, Role::Status).contains(&Some("Added: Violin 2".to_owned())),
        "{:?}",
        values(&mut window, Role::Status)
    );
    assert_eq!(names(&window), [""; 0]);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(names(&window), ["Clarinet", "Violin 1", "Violin 2"]);
    assert_eq!(undo_steps(&window), 1);
    assert_eq!(reading(&window).as_deref(), Some("3 instruments added"));
    // The clarinet out from the list on the right (two Tabs on), a cello in: one more step. The
    // selected bar was the clarinet's: the cello's takes its place.
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Cello);
    key(&mut window, &mut list, NamedKey::Tab, 2);
    key(&mut window, &mut list, NamedKey::Home, 1);
    key(&mut window, &mut list, NamedKey::Delete, 1);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), ["Violin 1", "Violin 2", "Cello"]);
    assert_eq!(undo_steps(&window), 2);
    assert_eq!(
        reading(&window).as_deref(),
        Some("1 instrument added, 1 instrument removed")
    );
    let cello = document(&window).tracks()[2].instrument().staves()[0].id();
    assert!(matches!(window.selection(), Selection::Range(r) if r.anchor.staff == cello));
    // Nothing changed, or cancelled: no step.
    type_key(&mut window, &mut list, 'i');
    key(&mut window, &mut list, NamedKey::Enter, 1);
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Tuba);
    key(&mut window, &mut list, NamedKey::Escape, 1);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(undo_steps(&window), 2);
}

/// AA7: note input on an instrument that goes is left; every instrument may go.
#[test]
fn removing_the_instrument_being_written_leaves_note_input() {
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Flute);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    assert!(window.note_input().is_some());
    type_key(&mut window, &mut list, 'i');
    key(&mut window, &mut list, NamedKey::Tab, 2);
    key(&mut window, &mut list, NamedKey::Delete, 1);
    // An empty list has nothing more to remove.
    key(&mut window, &mut list, NamedKey::Delete, 1);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), [""; 0]);
    assert!(window.note_input().is_none());
    assert!(window.selection().is_empty());
    assert_eq!(reading(&window).as_deref(), Some("1 instrument removed"));
}

/// AA2 with the pointer: a double click adds, a click on a family's name selects nothing.
#[test]
fn a_double_click_adds() {
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'i');
    let kinds = window.ui().focused().unwrap();
    let rect = window.ui().rect(kinds).unwrap();
    // The rows: thirty kinds and five families.
    let row = rect.height() / 35.0;
    let at = |n: f32| Point::new(rect.x0 + 20.0, rect.y0 + row * (n + 0.5));
    click(&mut window, &mut list, at(3.0), 1);
    click(&mut window, &mut list, at(0.0), 1);
    click(&mut window, &mut list, at(0.0), 2);
    assert_eq!(
        values(&mut window, Role::ListBox),
        [
            Some("Oboe, Woodwinds".to_owned()),
            Some("In the score".to_owned())
        ],
        "a heading is no item"
    );
    click(&mut window, &mut list, at(2.0), 1);
    click(&mut window, &mut list, at(2.0), 2);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), ["Flute"]);
}

/// The instrument just added is in sight in a list longer than its room, and Tab onto the list
/// leaves it there.
#[test]
fn the_instrument_added_is_in_sight() {
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'i');
    let kinds = window.ui().focused().unwrap();
    // Thirty double basses, the last kind: each goes to the end of the list.
    key(&mut window, &mut list, NamedKey::End, 1);
    for _ in 0..30 {
        key(&mut window, &mut list, NamedKey::Space, 1);
    }
    key(&mut window, &mut list, NamedKey::Tab, 2);
    let score = window.ui().focused().unwrap();
    assert_ne!(kinds, score);
    let rect = window.ui().rect(score).unwrap();
    // The list is scrolled to its end: its bottom is above the dialog's buttons.
    assert!(rect.height() > 700.0 && rect.y1 < 620.0, "{rect:?}");
}

/// Z10 and AA6 in another language: the names are the interface's when added, and stay.
#[test]
fn names_follow_the_language_when_added() {
    let (mut window, mut list) = window();
    window.set_language(Locale::It, &mut list).unwrap();
    window.layout(WINDOW, &mut list);
    type_key(&mut window, &mut list, 'n');
    assert!(window.ui().toast_text().unwrap().contains("Strumenti…"));
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Viola);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    window.set_language(Locale::Fr, &mut list).unwrap();
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Violin);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), ["Violon", "Viola"]);
}

/// The abbreviations of the score's instruments, top to bottom.
fn short_names(window: &MainWindow) -> Vec<String> {
    document(window)
        .tracks()
        .iter()
        .map(|track| track.instrument().abbreviation().to_owned())
        .collect()
}

/// Selects the whole field with the focus and puts `text` in its place, as the system sends typed
/// text.
fn retype(window: &mut MainWindow, list: &mut DisplayList, text: &str) {
    press(window, list, &Key::Character("a".to_owned()), PRIMARY);
    key(window, list, NamedKey::Delete, 1);
    window.input(&InputEvent::Text(text.to_owned()), list);
    window.layout(WINDOW, list);
}

/// A score with two violins, opened from the keyboard.
fn two_violins() -> (MainWindow, DisplayList) {
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Violin);
    add(&mut window, &mut list, InstrumentKind::Violin);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    (window, list)
}

/// AC10, AE1, AE2, AE5: new instruments have numbered abbreviations; Space on the right opens the
/// names over the dialog, whose plan they change; everything is one undo step.
#[test]
fn names_change_inside_the_instruments_dialog() {
    let (mut window, mut list) = two_violins();
    assert_eq!(names(&window), ["Violin 1", "Violin 2"]);
    assert_eq!(short_names(&window), ["Vln. 1", "Vln. 2"]);
    type_key(&mut window, &mut list, 'i');
    add(&mut window, &mut list, InstrumentKind::Cello);
    key(&mut window, &mut list, NamedKey::Tab, 2);
    key(&mut window, &mut list, NamedKey::Home, 1);
    key(&mut window, &mut list, NamedKey::Space, 1);
    assert_eq!(window.ui().dialogs().count(), 2);
    retype(&mut window, &mut list, " Leader ");
    key(&mut window, &mut list, NamedKey::Tab, 1);
    retype(&mut window, &mut list, "L.");
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(window.ui().dialogs().count(), 1, "only the names' closed");
    assert!(
        values(&mut window, Role::Status).contains(&Some("Renamed: Leader".to_owned())),
        "{:?}",
        values(&mut window, Role::Status)
    );
    assert_eq!(names(&window), ["Violin 1", "Violin 2"], "not before OK");
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), ["Leader", "Violin 2", "Cello"]);
    assert_eq!(short_names(&window), ["L.", "Vln. 2", "Vc."]);
    assert_eq!(undo_steps(&window), 2);
    assert_eq!(
        reading(&window).as_deref(),
        Some("1 instrument added, 1 instrument renamed")
    );
}

/// The middle of a letter of the first instrument's name before system `system`, in the window;
/// `None` when no name stands there.
fn name_point(window: &MainWindow, system: usize) -> Option<Point> {
    let view = window.notation().unwrap();
    let rect = window.ui().rect(*view.systems().get(system)?).unwrap();
    let state = view.state().unwrap();
    let placed = &state.view().systems()[system];
    let bar = &placed.row.as_ref()?.bars[0];
    let item = bar.staves[0]
        .iter()
        .find(|item| matches!(item.kind(), ItemKind::NameGlyph))?;
    let (left, top, right, bottom) = item.bounds();
    let space = state.pixels_per_space();
    // The system's start and its first staff's top line, as the widget places them.
    let start = rect.x0 + state.view().geometry().margins.left * state.pixels_per_mm();
    Some(Point::new(
        start + (bar.x + f32::midpoint(left, right)) * space,
        rect.y0 + (f32::midpoint(top, bottom) - placed.ink.0) * space,
    ))
}

/// AC8, AE3, AE4, AE6: a double click on a name opens its dialog, a single click does not; an empty
/// name keeps it open and says why; *Suggest* writes the abbreviation; one undo step, none when
/// nothing changes.
#[test]
fn a_double_click_on_a_name_changes_it() {
    let (mut window, mut list) = two_violins();
    let at = name_point(&window, 0).unwrap();
    click(&mut window, &mut list, at, 1);
    assert_eq!(window.ui().dialogs().count(), 0);
    click(&mut window, &mut list, at, 2);
    assert_eq!(window.ui().dialogs().count(), 1);
    // Nothing changed: no step.
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(undo_steps(&window), 1);
    let at = name_point(&window, 0).unwrap();
    click(&mut window, &mut list, at, 1);
    click(&mut window, &mut list, at, 2);
    let blank = Some("Type a name.".to_owned());
    for text in ["", "  "] {
        retype(&mut window, &mut list, text);
        key(&mut window, &mut list, NamedKey::Enter, 1);
        assert_eq!(window.ui().dialogs().count(), 1, "{text:?} is no name");
        assert!(values(&mut window, Role::Status).contains(&blank));
    }
    retype(&mut window, &mut list, "Solo 3");
    assert!(!values(&mut window, Role::Status).contains(&blank));
    // Name, abbreviation, Suggest: two Tabs on, the space bar presses it.
    key(&mut window, &mut list, NamedKey::Tab, 1);
    retype(&mut window, &mut list, "S.");
    key(&mut window, &mut list, NamedKey::Tab, 1);
    key(&mut window, &mut list, NamedKey::Space, 1);
    key(&mut window, &mut list, NamedKey::Enter, 1);
    assert_eq!(names(&window), ["Solo 3", "Violin 2"]);
    assert_eq!(short_names(&window), ["Vln. 3", "Vln. 2"]);
    assert_eq!(undo_steps(&window), 2);
    assert_eq!(reading(&window).as_deref(), Some("1 instrument renamed"));
    press(
        &mut window,
        &mut list,
        &Key::Character("z".to_owned()),
        PRIMARY,
    );
    assert_eq!(names(&window), ["Violin 1", "Violin 2"]);
    window.layout(WINDOW, &mut list);
    let at = name_point(&window, 0).unwrap();
    click(&mut window, &mut list, at, 1);
    click(&mut window, &mut list, at, 2);
    // The first Escape gives a changed field its text back (ADR-0047), the second cancels.
    retype(&mut window, &mut list, "X");
    key(&mut window, &mut list, NamedKey::Escape, 2);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(names(&window), ["Violin 1", "Violin 2"]);
}
