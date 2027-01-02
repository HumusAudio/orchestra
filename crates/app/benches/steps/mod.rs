// SPDX-License-Identifier: GPL-3.0-or-later

//! The prepared windows of the notation view's measurements: a main window holding a reference
//! score, one key press away from what is measured (F2.21a2 and later; a module of its own since
//! F2.23a).
//!
//! # Who uses it
//! - the benchmark `notation_view`, which counts the instructions of each step (ADR-0061 NV8);
//! - the example `timings`, which measures the same steps in milliseconds (ADR-0007, F2.23a).
//!
//! One copy, so that a count and a time of the same name are of the same thing.
//!
//! # Checked setups
//! Where a command could be refused, the setup tries it first on a second window: a refusal is
//! quick and would be measured as a very fast command.

#![allow(
    dead_code,
    reason = "a module of two programs: neither uses every step"
)]

use std::time::Instant;

use orchestra_app::{MainWindow, SceneContext, ScoreClick, ScoreHit};
use orchestra_core_model::{BarCell, Document, InstrumentKind};
use orchestra_notation_layout::item::Shape;
use orchestra_test_scores::{Instruments, Size, plain};
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, Key, Modifiers, NamedKey, PhysicalKey, Point, Rect,
    WindowApp,
};

/// The window's size: a laptop's window at 1080p, less the system's own bars.
pub(crate) const WINDOW: Rect = Rect::new(0.0, 0.0, 1280.0, 800.0);

/// A main window laid out in `WINDOW`, with its display list.
pub(crate) fn empty_window() -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    window.layout(WINDOW, &mut list);
    (window, list)
}

/// The empty window and the document it will open.
pub(crate) fn to_open(size: Size) -> (MainWindow, DisplayList, Document) {
    let (window, list) = empty_window();
    (window, list, plain(size, Instruments::Plain))
}

/// The window holding the score of `size`, laid out, every system placed (the idle work over,
/// F2.21b), the pointer over the score.
pub(crate) fn opened(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = just_opened(size);
    window.finish_view(&mut list);
    window.layout(WINDOW, &mut list);
    window.input(
        &InputEvent::PointerMoved {
            position: Point::new(640.0, 400.0),
        },
        &mut list,
    );
    (window, list)
}

/// The window right after opening the score of `size`: the systems in sight placed, the others
/// waiting (F2.21b).
pub(crate) fn just_opened(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list, document) = to_open(size);
    window.open_document(document, &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

/// `just_opened` and the time of the wake-up the window asks for (at once: systems wait).
pub(crate) fn waiting(size: Size) -> (MainWindow, DisplayList, Instant) {
    let (window, list) = just_opened(size);
    let at = window.next_wakeup().unwrap();
    (window, list, at)
}

/// `opened`, and the window point of the centre of the first black notehead of the first system:
/// where `click_note` clicks.
pub(crate) fn to_click(size: Size) -> (MainWindow, DisplayList, Point) {
    let (window, list) = opened(size);
    let at = {
        let view = window.notation().unwrap();
        let state = view.state().unwrap();
        let system = &state.view().systems()[0];
        let row = system.row.as_ref().unwrap();
        let rect = window.ui().rect(view.systems()[0]).unwrap();
        let space = state.pixels_per_space();
        let left = rect.x0 + state.view().geometry().margins.left * state.pixels_per_mm();
        let line = rect.y0 - system.ink.0 * space;
        let (bar_x, top, item) = row
            .bars
            .iter()
            .flat_map(|bar| {
                bar.staves
                    .iter()
                    .zip(&row.staff_tops)
                    .flat_map(move |(items, top)| items.iter().map(move |i| (bar.x, *top, *i)))
            })
            .find(|(_, _, item)| {
                matches!(item.shape(), Shape::Glyph(g) if format!("{g:?}") == "NoteheadBlack")
            })
            .unwrap();
        let (l, t, r, b) = item.bounds();
        Point::new(
            left + (bar_x + f32::midpoint(l, r)) * space,
            line + (top + f32::midpoint(t, b)) * space,
        )
    };
    (window, list, at)
}

/// `opened`, and the clicks of a range: the second bar of the first staff, then Shift on the third
/// bar of the last staff.
pub(crate) fn to_range(size: Size) -> (MainWindow, DisplayList, [ScoreClick; 2]) {
    to_range_from(size, 1)
}

/// `to_range` with the range starting at bar `first`, from 0: that bar and the next.
pub(crate) fn to_range_from(
    size: Size,
    first: usize,
) -> (MainWindow, DisplayList, [ScoreClick; 2]) {
    let (window, list) = opened(size);
    let clicks = {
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
        let bars = document.bars().ids();
        let click = |staff, bar, extend| ScoreClick {
            hit: Some(ScoreHit {
                object: None,
                cell: BarCell { staff, bar },
            }),
            toggle: false,
            extend,
        };
        [
            click(staves[0], bars[first], false),
            click(*staves.last().unwrap(), bars[first + 1], true),
        ]
    };
    (window, list, clicks)
}

/// `opened`, the score's column focused and the first event of the first staff selected with →:
/// where `arrow_step` presses → once more.
pub(crate) fn to_step(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = opened(size);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    window.input(&right(), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

/// A press of → without modifiers.
pub(crate) fn right() -> InputEvent {
    InputEvent::Key {
        key: Key::Named(NamedKey::ArrowRight),
        physical: PhysicalKey::Other,
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

/// `to_step`, then N: note input on, the caret on the selected first event; where `note_entry`
/// types a letter.
pub(crate) fn to_entry(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_step(size);
    window.input(&character('n'), &mut list);
    window.layout(WINDOW, &mut list);
    assert!(window.note_input().is_some());
    (window, list)
}

/// A press of the character key `c` without modifiers.
pub(crate) fn character(c: char) -> InputEvent {
    InputEvent::Key {
        key: Key::Character(c.to_string()),
        physical: PhysicalKey::Other,
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

/// A press of ↑ without modifiers: with notes selected, a semitone up (precision K1).
pub(crate) fn up() -> InputEvent {
    InputEvent::Key {
        key: Key::Named(NamedKey::ArrowUp),
        physical: PhysicalKey::Other,
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

/// `to_step`, checked to have notes selected (the reference score opens on a chord), so ↑ moves
/// them instead of scrolling: otherwise the benchmark would measure the wrong path.
pub(crate) fn to_pitched(size: Size) -> (MainWindow, DisplayList) {
    let (window, list) = to_step(size);
    let document = window.project().unwrap().project().editor().document();
    assert!(window.selection().has_notes(document));
    (window, list)
}

/// A press of the named key `key` without modifiers.
pub(crate) fn named(key: NamedKey) -> InputEvent {
    InputEvent::Key {
        key: Key::Named(key),
        physical: PhysicalKey::Other,
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

/// Shift alone.
const SHIFT: Modifiers = Modifiers {
    primary: false,
    secondary: false,
    shift: true,
    alt: false,
};

/// The primary modifier alone.
const PRIMARY: Modifiers = Modifiers {
    primary: true,
    shift: false,
    ..SHIFT
};

/// A press of the named key `key` with `modifiers`.
fn with_modifiers(key: NamedKey, modifiers: Modifiers) -> InputEvent {
    InputEvent::Key {
        key: Key::Named(key),
        physical: PhysicalKey::Other,
        state: ButtonState::Pressed,
        repeat: false,
        modifiers,
    }
}

/// `to_entry`, then Primary+Alt and the digit of the first voice the first staff does not have
/// yet (the reference scores give it one or two voices), so the measured letter creates it.
pub(crate) fn to_voice_entry(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_entry(size);
    // The voices of the first instrument and how many of them live on its first voice's staff:
    // the next rank is the one to create.
    let (before, existing) = {
        let voices = window
            .project()
            .unwrap()
            .project()
            .editor()
            .document()
            .tracks()[0]
            .instrument()
            .voices();
        let staff = voices[0].home_staff();
        (
            voices.len(),
            voices.iter().filter(|v| v.home_staff() == staff).count(),
        )
    };
    // Voices 1-4 have keys: a staff with four voices already could not measure a creation.
    assert!(existing < 4);
    let digit = u8::try_from(existing + 1).unwrap();
    window.input(
        &InputEvent::Key {
            key: Key::Character(char::from(b'0' + digit).to_string()),
            physical: PhysicalKey::Digit(digit),
            state: ButtonState::Pressed,
            repeat: false,
            modifiers: Modifiers {
                primary: true,
                alt: true,
                ..Modifiers::default()
            },
        },
        &mut list,
    );
    window.layout(WINDOW, &mut list);
    let said = format!("Voice {digit}");
    assert_eq!(
        window.notation().unwrap().reading().as_deref(),
        Some(said.as_str())
    );
    // Checked so the benchmark measures the creation, not an entry into an existing voice: the
    // choice alone adds nothing to the document.
    let after = window
        .project()
        .unwrap()
        .project()
        .editor()
        .document()
        .tracks()[0]
        .instrument()
        .voices()
        .len();
    assert_eq!(after, before);
    (window, list)
}

/// A press of Primary+3 (Ctrl+3, ⌘3), the key of the triplet.
pub(crate) fn primary_three() -> InputEvent {
    InputEvent::Key {
        key: Key::Character("3".to_owned()),
        physical: PhysicalKey::Digit(3),
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers {
            primary: true,
            ..Modifiers::default()
        },
    }
}

/// The number of tuplets in the first instrument's first voice.
pub(crate) fn tuplets(window: &MainWindow) -> usize {
    window
        .project()
        .unwrap()
        .project()
        .editor()
        .document()
        .tracks()[0]
        .instrument()
        .voices()[0]
        .tuplet_count()
}

/// `to_entry`, then Primary+3 (a triplet of rests at the caret, its first rest selected) and
/// Escape (note input off, the selection kept): where `clear_tuplet_step` presses Delete. Checked
/// so the benchmark measures a clearing, not a refusal.
pub(crate) fn to_tuplet_of_rests(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_entry(size);
    let before = tuplets(&window);
    window.input(&primary_three(), &mut list);
    window.input(&named(NamedKey::Escape), &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(tuplets(&window), before + 1);
    assert!(window.note_input().is_none());
    (window, list)
}

/// A press of Primary+Alt+3 (Ctrl+Alt+3, ⌘⌥3): the selected notes to voice 3.
pub(crate) fn primary_alt_three() -> InputEvent {
    InputEvent::Key {
        key: Key::Character("3".to_owned()),
        physical: PhysicalKey::Digit(3),
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers {
            primary: true,
            alt: true,
            ..Modifiers::default()
        },
    }
}

/// The undo steps of the window's editor.
pub(crate) fn undo_steps(window: &MainWindow) -> usize {
    window.project().unwrap().project().editor().undo_steps()
}

/// `to_pitched`, where `move_voice_step` presses Primary+Alt+3. Tried first on a second window, so
/// the benchmark is known to measure a move and not a refusal (a refusal records no undo step).
pub(crate) fn to_move_voice(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_pitched(size);
    let before = undo_steps(&window);
    window.input(&primary_alt_three(), &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    to_pitched(size)
}

/// `to_range` with the range selected and the score's column focused: where `clear_range_step`
/// presses Delete. The focus first: a press on the score would give it.
pub(crate) fn to_selected_range(size: Size) -> (MainWindow, DisplayList) {
    to_selected_range_from(size, 1)
}

/// `to_selected_range` with the range of `to_range_from`.
pub(crate) fn to_selected_range_from(size: Size, first: usize) -> (MainWindow, DisplayList) {
    let (mut window, mut list, clicks) = to_range_from(size, first);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    for click in clicks {
        window.score_click(click);
    }
    // Escape would clear the range; note input on and off gives the actions their states.
    window.input(&character('n'), &mut list);
    window.input(&character('n'), &mut list);
    window.layout(WINDOW, &mut list);
    assert!(window.selection().range().is_some());
    (window, list)
}

/// The Add menu opened with Alt+A and its submenu `submenu`: what is left to press is the item's
/// letter, which the benchmarks below measure.
pub(crate) fn open_add_menu(window: &mut MainWindow, list: &mut DisplayList, submenu: char) {
    let alt_a = InputEvent::Key {
        key: Key::Character("a".to_owned()),
        physical: PhysicalKey::Other,
        state: ButtonState::Pressed,
        repeat: false,
        modifiers: Modifiers {
            alt: true,
            ..Modifiers::default()
        },
    };
    window.input(&alt_a, list);
    window.layout(WINDOW, list);
    window.input(&character(submenu), list);
    window.layout(WINDOW, list);
}

/// `to_selected_range` with the menu of the ottava lines open. Tried first on a second window, so
/// the benchmark is known to measure lines added and not a refusal.
pub(crate) fn to_ottava(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range(size);
    let before = undo_steps(&window);
    open_add_menu(&mut window, &mut list, 'o');
    window.input(&character('a'), &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    let (mut window, mut list) = to_selected_range(size);
    open_add_menu(&mut window, &mut list, 'o');
    (window, list)
}

/// `to_selected_range`, the dynamic (or the hairpin) tried first on a second window, as `to_ottava`.
pub(crate) fn to_marks(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range(size);
    let before = undo_steps(&window);
    let ids = window.actions().unwrap();
    window.run_action(ids.dynamic_mf, &mut list);
    window.run_action(ids.crescendo, &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(undo_steps(&window), before + 2);
    to_selected_range(size)
}

/// `to_selected_range`, S (or J) tried first on a second window, as `to_ottava`.
pub(crate) fn to_slurs(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range(size);
    let before = undo_steps(&window);
    window.input(&character('s'), &mut list);
    window.input(&character('j'), &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(undo_steps(&window), before + 2);
    to_selected_range(size)
}

/// `to_tuplet_of_rests` with the menu of the tuplets open, tried first as `to_ottava`.
pub(crate) fn to_plain_values(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_tuplet_of_rests(size);
    let before = tuplets(&window);
    open_add_menu(&mut window, &mut list, 't');
    window.input(&character('r'), &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(tuplets(&window), before - 1);
    let (mut window, mut list) = to_tuplet_of_rests(size);
    open_add_menu(&mut window, &mut list, 't');
    (window, list)
}

/// `to_pitched` moved to the start of the score, with the key dialog open and one sharp more
/// chosen. Tried first on a second window, so a key known to change is measured.
pub(crate) fn to_key(size: Size) -> (MainWindow, DisplayList) {
    let ready = || {
        let (mut window, mut list) = to_pitched(size);
        window.input(
            &InputEvent::Key {
                key: Key::Named(NamedKey::Home),
                physical: PhysicalKey::Other,
                state: ButtonState::Pressed,
                repeat: false,
                modifiers: Modifiers {
                    primary: true,
                    ..Modifiers::default()
                },
            },
            &mut list,
        );
        window.layout(WINDOW, &mut list);
        let ids = window.actions().unwrap();
        window.run_action(ids.key_signature, &mut list);
        window.input(&named(NamedKey::ArrowDown), &mut list);
        window.layout(WINDOW, &mut list);
        (window, list)
    };
    let (mut window, mut list) = ready();
    let before = undo_steps(&window);
    window.input(&named(NamedKey::Enter), &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    ready()
}

/// `to_selected_range` in a score whose key has just gone six fifths away, so many notes are foreign
/// to it. Tried first as `to_key`.
pub(crate) fn to_respell(size: Size) -> (MainWindow, DisplayList) {
    let ready = || {
        let (mut window, mut list) = to_selected_range(size);
        let ids = window.actions().unwrap();
        window.run_action(ids.key_signature, &mut list);
        for _ in 0..6 {
            window.input(&named(NamedKey::ArrowUp), &mut list);
        }
        window.input(&named(NamedKey::Enter), &mut list);
        window.layout(WINDOW, &mut list);
        window.finish_view(&mut list);
        window.layout(WINDOW, &mut list);
        (window, list)
    };
    let (mut window, mut list) = ready();
    let before = undo_steps(&window);
    window.run_action(window.actions().unwrap().respell, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    ready()
}

/// The first four chords and rests of the first staff copied, the first event of the bar after them
/// selected: where `paste_step` presses Primary+V (tried first on a second window: the paste is
/// known to be carried out).
pub(crate) fn to_paste(size: Size) -> (MainWindow, DisplayList) {
    let ready = || {
        let (mut window, mut list) = to_pitched(size);
        let ids = window.actions().unwrap();
        for _ in 0..3 {
            window.input(&with_modifiers(NamedKey::ArrowRight, SHIFT), &mut list);
        }
        window.run_action(ids.copy, &mut list);
        assert_eq!(window.copied_music().unwrap().events(), 4);
        window.input(&with_modifiers(NamedKey::ArrowRight, PRIMARY), &mut list);
        window.layout(WINDOW, &mut list);
        (window, list)
    };
    let (mut window, mut list) = ready();
    let before = undo_steps(&window);
    window.run_action(window.actions().unwrap().paste, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    ready()
}

/// `to_selected_range`, its two bars on every staff known to be repeated by *Repeat selection* (tried
/// first on a second window).
pub(crate) fn to_repeat_selection(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range(size);
    let before = undo_steps(&window);
    let action = window.actions().unwrap().repeat_selection;
    window.run_action(action, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    to_selected_range(size)
}

/// `to_selected_range`, its bars all as long as the one before them and with no form marking near
/// (tried first on a second window: the command is known to be carried out).
pub(crate) fn to_repeat_bar(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range(size);
    let before = undo_steps(&window);
    let action = window.actions().unwrap().repeat_bar;
    window.run_action(action, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    to_selected_range(size)
}

/// As `to_repeat_bar`, for the two-bar sign: the third and fourth bars, which have two bars before
/// them to repeat.
pub(crate) fn to_repeat_two_bars(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range_from(size, 2);
    let before = undo_steps(&window);
    let action = window.actions().unwrap().repeat_two_bars;
    window.run_action(action, &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    to_selected_range_from(size, 2)
}

/// `to_selected_range`, tried first on a second window: `action` is known to leave more bars than
/// before when it `grows` the score, and fewer when it does not.
pub(crate) fn to_bars(
    size: Size,
    action: fn(&orchestra_app::ActionIds) -> orchestra_ui::ActionId,
    grows: bool,
) -> (MainWindow, DisplayList) {
    let count = |window: &MainWindow| {
        let editor = window.project().unwrap().project().editor();
        editor.document().bars().len()
    };
    let (mut window, mut list) = to_selected_range(size);
    let before = count(&window);
    let action = action(&window.actions().unwrap());
    window.run_action(action, &mut list);
    assert_eq!(count(&window) > before, grows);
    assert_ne!(count(&window), before);
    to_selected_range(size)
}

/// The *Time signature…* dialog open with 3/4 typed: Enter writes the music again in the new bars.
pub(crate) fn to_meter(size: Size) -> (MainWindow, DisplayList) {
    let ready = || {
        let (mut window, mut list) = to_selected_range(size);
        window.run_action(window.actions().unwrap().time_signature, &mut list);
        window.layout(WINDOW, &mut list);
        window.input(
            &InputEvent::Key {
                key: Key::Character("a".to_owned()),
                physical: PhysicalKey::Other,
                state: ButtonState::Pressed,
                repeat: false,
                modifiers: Modifiers {
                    primary: true,
                    ..Modifiers::default()
                },
            },
            &mut list,
        );
        for text in ["3", "/", "4"] {
            window.input(&InputEvent::Text(text.to_owned()), &mut list);
        }
        window.layout(WINDOW, &mut list);
        (window, list)
    };
    let (mut window, mut list) = ready();
    let before = undo_steps(&window);
    window.input(&named(NamedKey::Enter), &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    ready()
}

/// The *Instruments…* dialog open with a violin chosen on the left and added: Enter puts it in the
/// score, which is engraved again from the start (ADR-0068; its time is for F2.23 to judge).
pub(crate) fn to_instruments(size: Size) -> (MainWindow, DisplayList) {
    let ready = || {
        let (mut window, mut list) = to_selected_range(size);
        window.run_action(window.actions().unwrap().instruments, &mut list);
        let violin = InstrumentKind::ALL
            .iter()
            .position(|kind| *kind == InstrumentKind::Violin)
            .unwrap();
        for _ in 0..violin {
            window.input(&named(NamedKey::ArrowDown), &mut list);
        }
        window.input(&named(NamedKey::Space), &mut list);
        window.layout(WINDOW, &mut list);
        (window, list)
    };
    let (mut window, mut list) = ready();
    let before = undo_steps(&window);
    window.input(&named(NamedKey::Enter), &mut list);
    assert_eq!(undo_steps(&window), before + 1);
    ready()
}

/// A note selected in the first bar, where *Repeat previous measure* is refused.
pub(crate) fn to_refusal(size: Size) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = to_selected_range(size);
    let doc = window.project().unwrap().project().editor().document();
    let cell = BarCell {
        staff: doc.tracks()[0].instrument().staves()[0].id(),
        bar: doc.bars().ids()[0],
    };
    window.score_click(ScoreClick {
        hit: Some(ScoreHit { object: None, cell }),
        toggle: false,
        extend: false,
    });
    window.layout(WINDOW, &mut list);
    (window, list)
}
