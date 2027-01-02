// SPDX-License-Identifier: GPL-3.0-or-later

//! Cut, copy, paste and repeat in the main window (SCALETTA F2C.01b, ADR-0070, precisions
//! AO1–AO9, and F2C.01c, AP1–AP9): the keys, the states of the menu items, what is selected afterwards, what the screen
//! reader hears and what shows at the bottom of the score. Through real key presses, headless
//! (CLAUDE.md §3), on the empty piano of `orchestra-test-scores`. The rules of what is copied and
//! overwritten are the model's (`paste_tests`).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use std::cell::{Cell, RefCell};
use std::num::NonZeroU64;
use std::rc::Rc;

use orchestra_app::{MainWindow, NoMusic, SceneContext, ScoreClick, ScoreHit};
use orchestra_core_model::{
    BarCell, Command, Document, DynamicLevel, DynamicMark, DynamicPlacement, EventBody,
    HairpinShape, MarkSpec, ScorePoint, Selected,
};
use orchestra_core_time::BarIndex;
use orchestra_test_scores::empty_piano;
use orchestra_ui::{
    ClipboardError, ClipboardSource, DisplayList, Key, Modifiers, NamedKey, Rect, WindowApp,
};

mod common;
use common::{PRIMARY, press};

/// The window's size in these tests, logical pixels.
const WINDOW: Rect = Rect::new(0.0, 0.0, 1000.0, 700.0);

/// No modifier.
const PLAIN: Modifiers = Modifiers {
    primary: false,
    secondary: false,
    alt: false,
    shift: false,
};

/// Shift alone.
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..PLAIN
};

/// A main window in en-US with the empty piano of `bars` bars, the focus in the score.
fn window(bars: u32) -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    window.open_document(empty_piano(bars), &mut list);
    focus_score(&mut window, &mut list);
    (window, list)
}

/// Lays the window out, places every system and gives the score the focus.
fn focus_score(window: &mut MainWindow, list: &mut DisplayList) {
    window.layout(WINDOW, list);
    window.finish_view(list);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), list).unwrap();
    window.layout(WINDOW, list);
}

/// Types the characters of `keys` one after the other, without modifiers.
fn type_keys(window: &mut MainWindow, list: &mut DisplayList, keys: &str) {
    for c in keys.chars() {
        letter(window, list, c, PLAIN);
    }
}

/// Presses the character `c` with `modifiers`, then lays out.
fn letter(window: &mut MainWindow, list: &mut DisplayList, c: char, modifiers: Modifiers) {
    press(window, list, &Key::Character(c.to_string()), modifiers);
    window.layout(WINDOW, list);
}

/// Presses the named key `named` with `modifiers`, then lays out.
fn key(window: &mut MainWindow, list: &mut DisplayList, named: NamedKey, modifiers: Modifiers) {
    press(window, list, &Key::Named(named), modifiers);
    window.layout(WINDOW, list);
}

/// C D E F entered in the first bar of the treble staff, note input left, F selected.
fn four_notes(bars: u32) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = window(bars);
    type_keys(&mut window, &mut list, "ncdef");
    key(&mut window, &mut list, NamedKey::Escape, PLAIN);
    (window, list)
}

/// The document of the window.
fn document(window: &MainWindow) -> &Document {
    window.project().unwrap().project().editor().document()
}

/// How many steps can be undone.
fn undo_steps(window: &MainWindow) -> usize {
    window.project().unwrap().project().editor().undo_steps()
}

/// Bar `i` of the piano's voice number `v`: the step of each chord's lowest note, `r` for a rest, `R`
/// for a whole-bar rest.
fn shown(window: &MainWindow, v: usize, i: u32) -> String {
    document(window).tracks()[0].instrument().voices()[v]
        .events_at(BarIndex::new(i))
        .iter()
        .map(|placed| match placed.event().body() {
            EventBody::Chord(chord) => {
                format!("{:?}", chord.notes().next().unwrap().pitch().step())
            }
            EventBody::Rest(rest) => match rest.value() {
                orchestra_core_model::RestValue::Value(_) => "r".to_owned(),
                orchestra_core_model::RestValue::WholeBar => "R".to_owned(),
            },
        })
        .collect()
}

/// Selects bar `i` of the treble staff, as a click on its empty part does.
fn select_bar(window: &mut MainWindow, list: &mut DisplayList, i: u32) {
    let cell = {
        let doc = document(window);
        BarCell {
            staff: doc.tracks()[0].instrument().staves()[0].id(),
            bar: doc.bars().id_at(BarIndex::new(i)).unwrap(),
        }
    };
    window.score_click(ScoreClick {
        hit: Some(ScoreHit { object: None, cell }),
        toggle: false,
        extend: false,
    });
    window.layout(WINDOW, list);
}

/// What the screen reader heard last.
fn reading(window: &MainWindow) -> String {
    window.notation().unwrap().reading().unwrap_or_default()
}

/// The message at the bottom of the score.
fn toast(window: &MainWindow) -> Option<String> {
    window.ui().toast_text().map(str::to_owned)
}

/// Whether the actions Cut, Copy, *Repeat selection* and Paste are enabled, in this order.
fn states(window: &MainWindow) -> [bool; 4] {
    let ids = window.actions().unwrap();
    [ids.cut, ids.copy, ids.repeat_selection, ids.paste]
        .map(|id| window.ui().actions().unwrap().state(id).unwrap().enabled)
}

/// The step letters of the selected events, in order.
fn selected(window: &MainWindow) -> String {
    let doc = document(window);
    window
        .selection()
        .objects()
        .iter()
        .map(|object| match object {
            Selected::Event(id) => match doc.event(*id).unwrap().event().chord() {
                Some(chord) => format!("{:?}", chord.notes().next().unwrap().pitch().step()),
                None => "r".to_owned(),
            },
            _ => "?".to_owned(),
        })
        .collect()
}

#[test]
fn copy_and_paste_notes() {
    // AO1, AO2, AO3, AO6: nothing to copy at first; E F copied with the cursor on E (extended
    // backwards); pasted on the next bar, selected, said, in one undo step.
    let (mut window, mut list) = window(4);
    assert_eq!(states(&window), [false, false, false, true]);
    type_keys(&mut window, &mut list, "ncdef");
    key(&mut window, &mut list, NamedKey::Escape, PLAIN);
    assert_eq!(states(&window), [true; 4]);
    key(&mut window, &mut list, NamedKey::ArrowLeft, SHIFT);
    let (before, steps) = (document(&window).clone(), undo_steps(&window));
    letter(&mut window, &mut list, 'c', PRIMARY);
    assert_eq!(reading(&window), "2 notes and rests copied");
    assert_eq!(toast(&window), None, "what is seen is not written");
    assert!(document(&window).same_content(&before));
    assert_eq!(states(&window), [true; 4]);
    // The next bar, then Paste.
    select_bar(&mut window, &mut list, 1);
    letter(&mut window, &mut list, 'v', PRIMARY);
    assert_eq!(shown(&window, 0, 1), "EFr");
    assert_eq!(selected(&window), "EF");
    assert_eq!(reading(&window), "2 notes and rests pasted");
    assert_eq!(undo_steps(&window), steps + 1);
    // Pasted again with both selected: over themselves, from the first (AO1).
    letter(&mut window, &mut list, 'v', PRIMARY);
    assert_eq!(shown(&window, 0, 1), "EFr");
    letter(&mut window, &mut list, 'z', PRIMARY);
    letter(&mut window, &mut list, 'z', PRIMARY);
    assert!(document(&window).same_content(&before));
}

#[test]
fn cut_leaves_rests() {
    // CP9: a copy, then Delete; the music can be pasted afterwards.
    let (mut window, mut list) = four_notes(4);
    let steps = undo_steps(&window);
    letter(&mut window, &mut list, 'x', PRIMARY);
    assert_eq!(shown(&window, 0, 0), "CDEr");
    assert_eq!(reading(&window), "1 note or rest cut");
    assert_eq!(undo_steps(&window), steps + 1);
    select_bar(&mut window, &mut list, 1);
    letter(&mut window, &mut list, 'v', PRIMARY);
    assert_eq!(shown(&window, 0, 1), "Frr");
    // A range: its bars are emptied.
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    key(&mut window, &mut list, NamedKey::ArrowUp, SHIFT);
    letter(&mut window, &mut list, 'x', PRIMARY);
    assert_eq!(shown(&window, 0, 1), "R");
    assert_eq!(reading(&window), "1 measure cut");
    assert_eq!(window.copied_music().unwrap().bars(), Some(1));
}

#[test]
fn a_refused_cut_deletes_nothing() {
    // CP1, CP9, AO8: C and E without D. What was copied before stays.
    let (mut window, mut list) = four_notes(4);
    letter(&mut window, &mut list, 'c', PRIMARY);
    let kept = window.copied_music();
    assert!(kept.is_ok());
    let voice = document(&window).tracks()[0].instrument().voices()[0].id();
    let (events, cell) = {
        let doc = document(&window);
        let bar = doc.bars().id_at(BarIndex::new(0)).unwrap();
        let staff = doc.tracks()[0].instrument().staves()[0].id();
        let all = doc.voice(voice).unwrap().1.events_at(BarIndex::new(0));
        let events = [0, 2].map(|i| all[i].event().id());
        (events, BarCell { staff, bar })
    };
    let before = document(&window).clone();
    for (i, id) in events.into_iter().enumerate() {
        window.score_click(ScoreClick {
            hit: Some(ScoreHit {
                object: NonZeroU64::new(id.get()),
                cell,
            }),
            toggle: i > 0,
            extend: false,
        });
    }
    for c in ['c', 'x'] {
        letter(&mut window, &mut list, c, PRIMARY);
        let why = "To copy, select notes that follow one another in one voice, or whole measures";
        // The same sentence twice passes through an empty text, so that it is read again.
        if c == 'c' {
            assert_eq!(reading(&window), why);
        }
        assert_eq!(toast(&window).as_deref(), Some(why));
    }
    assert!(document(&window).same_content(&before));
    assert_eq!(window.copied_music(), kept);
}

#[test]
fn r_repeats_the_selection() {
    // AO4: each R writes the selection again after itself and selects the copy; what Copy kept
    // stays; R held down does not go on.
    let (mut window, mut list) = four_notes(2);
    letter(&mut window, &mut list, 'c', PRIMARY);
    let kept = window.copied_music();
    assert!(kept.is_ok());
    for _ in 0..3 {
        key(&mut window, &mut list, NamedKey::ArrowLeft, SHIFT);
    }
    for _ in 0..2 {
        type_keys(&mut window, &mut list, "r");
    }
    // The second copy needed a third bar.
    assert_eq!(document(&window).bars().len(), 3);
    for bar in 0..3 {
        assert_eq!(shown(&window, 0, bar), "CDEF");
    }
    assert_eq!(selected(&window), "CDEF");
    assert_eq!(reading(&window), "4 notes and rests pasted");
    assert_eq!(window.copied_music(), kept);
    let ids = window.actions().unwrap();
    let registry = window.ui().actions().unwrap();
    assert!(!registry.spec(ids.repeat_selection).unwrap().repeatable);
    // A range of both staves.
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    type_keys(&mut window, &mut list, "r");
    assert_eq!(document(&window).bars().len(), 4);
    assert_eq!(shown(&window, 0, 3), "CDEF");
    assert_eq!(shown(&window, 1, 3), "R");
    assert_eq!(reading(&window), "1 measure pasted");
    assert!(window.selection().range().is_some());
}

#[test]
fn pasting_in_note_input_moves_the_caret() {
    // CP2, CP10: at the caret, in the voice chosen, created by the paste; the caret goes after the
    // music, and the next letter writes there.
    let (mut window, mut list) = four_notes(4);
    letter(&mut window, &mut list, 'c', PRIMARY);
    select_bar(&mut window, &mut list, 1);
    type_keys(&mut window, &mut list, "n");
    let alt = Modifiers {
        alt: true,
        ..PRIMARY
    };
    letter(&mut window, &mut list, '2', alt);
    letter(&mut window, &mut list, 'v', PRIMARY);
    assert_eq!(shown(&window, 2, 1), "Frr");
    type_keys(&mut window, &mut list, "g");
    assert_eq!(shown(&window, 2, 1), "FGr");
    assert_eq!(shown(&window, 0, 1), "", "the first voice is untouched");
}

#[test]
fn no_place_to_paste() {
    // AO1: nothing selected out of note input: said and shown, nothing changes.
    let (mut window, mut list) = four_notes(4);
    letter(&mut window, &mut list, 'c', PRIMARY);
    let before = document(&window).clone();
    key(&mut window, &mut list, NamedKey::Escape, PLAIN);
    assert!(window.selection().is_empty());
    assert_eq!(states(&window), [false, false, false, true]);
    letter(&mut window, &mut list, 'v', PRIMARY);
    assert_eq!(reading(&window), "Select where to paste first");
    assert_eq!(
        toast(&window).as_deref(),
        Some("Select where to paste first")
    );
    assert!(document(&window).same_content(&before));
}

#[test]
fn signs_left_out_are_told() {
    // AO7: a hairpin over bars 2–4 stays, the one pasted with bar 1 is left out.
    let (mut window, mut list) = four_notes(4);
    let (instrument, staff, bars) = {
        let doc = document(&window);
        let instrument = doc.tracks()[0].instrument();
        let staff = instrument.staves()[0].id();
        (instrument.id(), staff, doc.bars().ids().to_vec())
    };
    let placement = DynamicPlacement::instrument(staff);
    for (from, to) in [(0, 1), (1, 3)] {
        let spec = MarkSpec::Hairpin {
            instrument,
            start: ScorePoint::start_of(bars[from]),
            end: ScorePoint::start_of(bars[to]),
            placement,
            shape: HairpinShape::CRESCENDO,
        };
        window.execute(&Command::AddMark(spec), &mut list).unwrap();
    }
    let forte = MarkSpec::Dynamic {
        instrument,
        at: ScorePoint::start_of(bars[0]),
        placement,
        mark: DynamicMark::Level(DynamicLevel::F),
    };
    window.execute(&Command::AddMark(forte), &mut list).unwrap();
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    key(&mut window, &mut list, NamedKey::ArrowUp, SHIFT);
    type_keys(&mut window, &mut list, "r");
    let left = "1 sign not pasted: one already here goes on past the pasted music";
    assert_eq!(toast(&window).as_deref(), Some(left));
    assert_eq!(reading(&window), format!("1 measure pasted, {left}"));
    let instrument = document(&window).tracks()[0].instrument();
    assert_eq!(instrument.hairpins().len(), 2);
    assert_eq!(instrument.dynamics().len(), 2);
}

#[test]
fn the_copied_music_outlives_the_project() {
    // AO9: another document in the same window.
    let (mut window, mut list) = four_notes(4);
    letter(&mut window, &mut list, 'c', PRIMARY);
    window.open_document(empty_piano(2), &mut list);
    focus_score(&mut window, &mut list);
    assert_eq!(states(&window), [false, false, false, true]);
    type_keys(&mut window, &mut list, "n");
    letter(&mut window, &mut list, 'v', PRIMARY);
    assert_eq!(shown(&window, 0, 0), "Frr");
}

#[test]
fn a_dialog_keeps_the_keys_from_the_score() {
    // Behind a dialog, on a button, Ctrl+X and Ctrl+Z must not touch the score.
    let (mut window, mut list) = four_notes(4);
    let before = document(&window).clone();
    let ids = window.actions().unwrap();
    window.run_action(ids.about, &mut list);
    window.layout(WINDOW, &mut list);
    for c in ['x', 'z'] {
        letter(&mut window, &mut list, c, PRIMARY);
    }
    assert!(document(&window).same_content(&before));
    assert_eq!(window.copied_music(), Err(NoMusic::Empty));
}

/// A clipboard shared by two windows, as the system's is; `broken`, it answers nothing.
#[derive(Debug, Clone, Default)]
struct Shared {
    /// What it holds.
    text: Rc<RefCell<Option<String>>>,
    /// Whether it fails.
    broken: Rc<Cell<bool>>,
}

impl Shared {
    /// The failure, while broken.
    fn answer(&self) -> Result<(), ClipboardError> {
        if self.broken.get() {
            return Err(ClipboardError::Failed {
                detail: "broken".to_owned(),
            });
        }
        Ok(())
    }
}

impl ClipboardSource for Shared {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError> {
        self.answer()?;
        Ok(self.text.borrow().clone())
    }

    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError> {
        self.answer()?;
        *self.text.borrow_mut() = Some(text.to_owned());
        Ok(())
    }
}

#[test]
fn music_goes_from_a_window_to_another() {
    // CP11, AP1: two windows with the system's clipboard.
    let clipboard = Shared::default();
    let (mut first, mut list) = four_notes(4);
    first.attach_clipboard(Box::new(clipboard.clone()));
    letter(&mut first, &mut list, 'x', PRIMARY);
    let (mut second, mut other) = window(2);
    second.attach_clipboard(Box::new(clipboard));
    drop(first);
    select_bar(&mut second, &mut other, 1);
    letter(&mut second, &mut other, 'v', PRIMARY);
    assert_eq!(shown(&second, 0, 1), "Frr");
    assert_eq!(reading(&second), "1 note or rest pasted");
}

#[test]
fn why_there_is_nothing_to_paste() {
    // AP7: each reason has its sentence, said and shown; nothing changes.
    let clipboard = Shared::default();
    let (mut window, mut list) = four_notes(2);
    window.attach_clipboard(Box::new(clipboard.clone()));
    let before = document(&window).clone();
    let good = {
        letter(&mut window, &mut list, 'c', PRIMARY);
        clipboard.text.borrow().clone().unwrap()
    };
    // The note said to belong to a tuplet that is not there: read, then refused by the model.
    let broken = good.replace("\"value\"", "\"tuplet\":7,\"value\"");
    assert_ne!(broken, good);
    let other = "The clipboard holds something else, not music from Orchestra";
    let version = "This music was copied with another version of Orchestra";
    let unreadable = "The music on the clipboard cannot be read";
    for (text, why) in [
        (None, "Nothing to paste"),
        (Some(String::new()), "Nothing to paste"),
        (Some("Violin".to_owned()), other),
        (Some("{\"orchestra_music\":2}".to_owned()), version),
        (Some("{\"orchestra_music\":1}".to_owned()), unreadable),
        (Some(broken), unreadable),
    ] {
        *clipboard.text.borrow_mut() = text;
        letter(&mut window, &mut list, 'v', PRIMARY);
        assert_eq!(toast(&window).as_deref(), Some(why));
        assert!(document(&window).same_content(&before));
    }
}

#[test]
fn a_clipboard_that_fails_loses_no_music() {
    // CP9, AP8: Cut deletes nothing, Copy and Paste say why.
    let clipboard = Shared::default();
    clipboard.broken.set(true);
    let (mut window, mut list) = four_notes(2);
    window.attach_clipboard(Box::new(clipboard));
    let before = document(&window).clone();
    for c in ['x', 'c', 'v'] {
        letter(&mut window, &mut list, c, PRIMARY);
        assert_eq!(
            toast(&window).as_deref(),
            Some("The clipboard is not available")
        );
        assert!(document(&window).same_content(&before));
    }
    // R does not need it (AP9).
    type_keys(&mut window, &mut list, "r");
    assert_eq!(shown(&window, 0, 1), "Frr");
}
