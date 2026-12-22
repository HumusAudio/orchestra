// SPDX-License-Identifier: GPL-3.0-or-later

//! Note input in the main window (SCALETTA F2.22a2a, ADR-0066 SI1, SI4, SI7; owner's choices
//! J2–J9 of F2.22a2): N and Escape, the durations and the dot, the letters and the rest, the
//! caret's stops with ← and →, Undo and Redo, what the screen reader hears and the caret the view
//! draws. Everything through real key presses into the window, headless (CLAUDE.md §3), on the
//! empty piano of `orchestra-test-scores` (a grand staff with nothing written).

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use accesskit::Role;
use orchestra_app::{MainWindow, SceneContext};
use orchestra_core_model::{
    BarId, Caret, Document, EventBody, NoteValue, RestValue, Selected, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Rational};
use orchestra_test_scores::empty_piano;
use orchestra_ui::{DisplayList, Key, Modifiers, NamedKey, Rect, WindowApp};

mod common;
use common::{PRIMARY, press};

/// The window's size in these tests, logical pixels: a page's width at 100 % fits.
const WINDOW: Rect = Rect::new(0.0, 0.0, 1000.0, 700.0);

/// The main window in en-US holding the empty piano of eight bars, laid out, every system placed,
/// the keyboard focus in the score (where the notation view's actions work).
fn window() -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut window = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    window.open_document(empty_piano(8), &mut list);
    window.layout(WINDOW, &mut list);
    window.finish_view(&mut list);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    window.layout(WINDOW, &mut list);
    (window, list)
}

/// Types the character `c` (a letter, a digit, the full stop) with no modifier, then lays out.
fn type_key(window: &mut MainWindow, list: &mut DisplayList, c: char) {
    press(
        window,
        list,
        &Key::Character(c.to_string()),
        Modifiers::default(),
    );
    window.layout(WINDOW, list);
}

/// Presses the named key `named` with `modifiers`, then lays out.
fn key(window: &mut MainWindow, list: &mut DisplayList, named: NamedKey, modifiers: Modifiers) {
    press(window, list, &Key::Named(named), modifiers);
    window.layout(WINDOW, list);
}

/// The window's document.
fn document(window: &MainWindow) -> &Document {
    window.project().unwrap().project().editor().document()
}

/// The piano's first voice (its treble staff's).
fn treble(window: &MainWindow) -> VoiceId {
    document(window).tracks()[0].instrument().voices()[0].id()
}

/// The ID of bar `i`.
fn bar(window: &MainWindow, i: u32) -> BarId {
    document(window).bars().id_at(BarIndex::new(i)).unwrap()
}

/// `n / d` of a whole note.
fn d(n: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(n, den).unwrap())
}

/// The treble voice's events in bar `i`, as "offset pitch value" or "offset r value": `0 C5 4`,
/// `1/4 r 4`, with the value as the denominator of its base and a dot per dot ("8." for a dotted
/// eighth).
fn shown(window: &MainWindow, i: u32) -> Vec<String> {
    let doc = document(window);
    let voice = &doc.tracks()[0].instrument().voices()[0];
    let value = |v: NoteValue| {
        let length = NoteValue::plain(v.base()).length().unwrap();
        let denominator = length.as_rational().denominator() / length.as_rational().numerator();
        format!("{denominator}{}", ".".repeat(usize::from(v.dots())))
    };
    voice
        .events_at(BarIndex::new(i))
        .iter()
        .map(|placed| {
            let offset = placed.offset().as_rational();
            let at = if offset.numerator() == 0 {
                "0".to_owned()
            } else {
                format!("{}/{}", offset.numerator(), offset.denominator())
            };
            match placed.event().body() {
                EventBody::Chord(chord) => {
                    let pitch = chord.notes().next().unwrap().pitch();
                    format!(
                        "{at} {:?}{} {}",
                        pitch.step(),
                        pitch.octave(),
                        value(chord.value())
                    )
                }
                EventBody::Rest(rest) => match rest.value() {
                    RestValue::Value(v) => format!("{at} r {}", value(v)),
                    RestValue::WholeBar => format!("{at} R"),
                },
            }
        })
        .collect()
}

/// The name of the reader's live node in the next accessibility update, `None` when it has no
/// name (as in `tests/notation.rs`).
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

/// Whether action `id` is enabled in the window's registry.
fn enabled(window: &MainWindow, id: orchestra_ui::ActionId) -> bool {
    window.ui().actions().unwrap().state(id).unwrap().enabled
}

#[test]
fn n_enters_note_input_and_escape_leaves_it() {
    // SI4, J3, J8: N puts the caret at the selection's cursor (nothing selected: the first bar in
    // sight, the first staff), says "Note input, quarter note" and checks the toggle; Escape
    // leaves note input and says so.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    let _ = window.access_update(true);
    assert_eq!(window.note_input(), None);
    assert!(
        !enabled(&window, ids.enter_c),
        "J2: the letters wait for note input"
    );
    type_key(&mut window, &mut list, 'n');
    let expected = Caret {
        voice: treble(&window),
        bar: bar(&window, 0),
        offset: Duration::ZERO,
    };
    assert_eq!(window.note_input(), Some(&expected));
    assert!(enabled(&window, ids.enter_c));
    let state = window
        .ui()
        .actions()
        .unwrap()
        .state(ids.note_input)
        .unwrap();
    assert_eq!(state.checked, Some(true));
    assert_eq!(
        reader_label(&mut window).as_deref(),
        Some("Note input, quarter note")
    );
    // The view draws the caret in the first bar.
    let caret_bar = window.notation().unwrap().state().unwrap().caret_bar();
    assert_eq!(caret_bar, Some(0));
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert_eq!(window.note_input(), None);
    assert!(!enabled(&window, ids.enter_c));
    assert_eq!(reader_label(&mut window).as_deref(), Some("Note input off"));
    assert_eq!(
        window.notation().unwrap().state().unwrap().caret_bar(),
        None
    );
    // N again, then N: on and off.
    type_key(&mut window, &mut list, 'n');
    assert!(window.note_input().is_some());
    type_key(&mut window, &mut list, 'n');
    assert!(window.note_input().is_none());
}

#[test]
fn letters_and_the_rest_enter_at_the_caret_with_the_duration() {
    // SI2, SI3, SI5: a letter overwrites at the caret with the duration, the rests fill the rest
    // of the bar, the caret moves after the entry and the entry is selected (and read); the
    // digits change the duration, the full stop toggles a dot, 0 enters a rest.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    // The first note goes near the treble clef's middle line (B4): C5.
    type_key(&mut window, &mut list, 'c');
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 r 4", "1/2 r 2"]);
    assert_eq!(window.note_input().unwrap().offset, d(1, 4));
    let first = document(&window).tracks()[0].instrument().voices()[0].events_at(BarIndex::new(0))
        [0]
    .event()
    .id();
    assert_eq!(window.selection().objects(), [Selected::Event(first)]);
    let reading = window.notation().unwrap().reading().unwrap();
    assert!(reading.starts_with("C5, quarter note"), "{reading}");
    // D near C5: D5. Then an eighth E5, and a dotted eighth F5.
    type_key(&mut window, &mut list, 'd');
    type_key(&mut window, &mut list, '4');
    assert_eq!(
        window.input_value(),
        NoteValue::plain(orchestra_core_model::BaseValue::Eighth)
    );
    assert_eq!(
        window.notation().unwrap().reading().as_deref(),
        Some("eighth note")
    );
    type_key(&mut window, &mut list, 'e');
    type_key(&mut window, &mut list, '.');
    assert_eq!(
        window.notation().unwrap().reading().as_deref(),
        Some("dotted eighth note")
    );
    type_key(&mut window, &mut list, 'f');
    assert_eq!(
        shown(&window, 0),
        [
            "0 C5 4",
            "1/4 D5 4",
            "1/2 E5 8",
            "5/8 F5 8.",
            "13/16 r 16",
            "7/8 r 8"
        ]
    );
    // A new duration drops the dot (as MuseScore): 5 is a plain quarter.
    type_key(&mut window, &mut list, '5');
    assert_eq!(
        window.input_value(),
        NoteValue::plain(orchestra_core_model::BaseValue::Quarter)
    );
    // The rest: a quarter from 13/16 reaches into bar 1 (the model splits an overwrite across the
    // barline, ADR-0066 SI2), so the caret ends in bar 1.
    type_key(&mut window, &mut list, '0');
    assert_eq!(window.note_input().unwrap().bar, bar(&window, 1));
}

#[test]
fn out_of_note_input_the_letters_write_nothing() {
    // J2: the durations, the dot, the letters and the rest are disabled while note input is off.
    let (mut window, mut list) = window();
    let before = document(&window).clone();
    for c in ['c', '4', '.', '0'] {
        type_key(&mut window, &mut list, c);
    }
    assert!(document(&window).same_content(&before));
    assert_eq!(
        window.input_value(),
        NoteValue::plain(orchestra_core_model::BaseValue::Quarter)
    );
}

#[test]
fn the_arrows_walk_the_caret_and_select_what_starts_there() {
    // SI1, J4: ← and → move the caret by a stop and select the event starting there; past the
    // last stop nothing moves.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    // The caret stands at 1/2, on the half rest.
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    assert_eq!(window.note_input().unwrap().offset, d(1, 4));
    let reading = window.notation().unwrap().reading().unwrap();
    assert!(reading.starts_with("D5"), "{reading}");
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    assert_eq!(window.note_input().unwrap().offset, Duration::ZERO);
    // Then on to bar 1, whose start is a stop of an empty bar: nothing is selected there.
    for _ in 0..3 {
        key(
            &mut window,
            &mut list,
            NamedKey::ArrowRight,
            Modifiers::default(),
        );
    }
    assert_eq!(window.note_input().unwrap().bar, bar(&window, 1));
    assert!(window.selection().is_empty());
    // Escape leaves note input and keeps the selection; a second Escape clears it (J3).
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    assert!(!window.selection().is_empty());
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(window.note_input().is_none());
    assert!(!window.selection().is_empty());
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(window.selection().is_empty());
}

#[test]
fn undo_and_redo_take_back_each_entry() {
    // SI7, J6: each entry is one step of undo; Undo and Redo are enabled only when there is a step;
    // the caret stays usable.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(!enabled(&window, ids.undo) && !enabled(&window, ids.redo));
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'e');
    assert!(enabled(&window, ids.undo) && !enabled(&window, ids.redo));
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 r 4", "1/2 r 2"]);
    assert!(enabled(&window, ids.undo) && enabled(&window, ids.redo));
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(shown(&window, 0), Vec::<String>::new());
    assert!(!enabled(&window, ids.undo));
    let redo = Modifiers {
        shift: true,
        ..PRIMARY
    };
    press(&mut window, &mut list, &Key::Character("Z".into()), redo);
    window.layout(WINDOW, &mut list);
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 r 4", "1/2 r 2"]);
    // Note input goes on: the caret stayed where the last entry left it (after E5, at 1/2), still
    // valid, and the next letter enters there, over the half rest: G4 (nearest to C5).
    assert_eq!(window.note_input().unwrap().offset, d(1, 2));
    assert!(window.note_input().unwrap().is_valid(document(&window)));
    type_key(&mut window, &mut list, 'g');
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 r 4", "1/2 G4 4", "3/4 r 4"]
    );
}

#[test]
fn a_new_document_ends_note_input() {
    // A new or opened project ends note input and starts a new history (F2.22a2a).
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    window.open_document(empty_piano(4), &mut list);
    window.layout(WINDOW, &mut list);
    assert!(window.note_input().is_none());
    assert!(!enabled(&window, ids.undo));
    assert!(!enabled(&window, ids.enter_c));
}

// ------------------------------------------------------------------------------------------------
// Chords and pitch (F2.22a2b, ADR-0066 SI4–SI6, precisions K1–K8)
// ------------------------------------------------------------------------------------------------

/// Shift alone.
const SHIFT: Modifiers = Modifiers {
    shift: true,
    primary: false,
    secondary: false,
    alt: false,
};

/// Alt alone.
const ALT: Modifiers = Modifiers {
    alt: true,
    primary: false,
    secondary: false,
    shift: false,
};

/// Presses the character key `c` with `modifiers`, then lays out.
fn chord_key(window: &mut MainWindow, list: &mut DisplayList, c: char, modifiers: Modifiers) {
    press(window, list, &Key::Character(c.to_string()), modifiers);
    window.layout(WINDOW, list);
}

/// The pitches of the chord of the treble voice's event `nth` in bar `bar`, lowest first, as
/// "C5", "C#5", "Bb4".
fn chord_pitches(window: &MainWindow, bar: u32, nth: usize) -> Vec<String> {
    let doc = document(window);
    let voice = &doc.tracks()[0].instrument().voices()[0];
    let placed = &voice.events_at(BarIndex::new(bar))[nth];
    placed
        .event()
        .chord()
        .unwrap()
        .notes()
        .map(|note| {
            let p = note.pitch();
            let semitones = p.alteration().semitones();
            let sign = match semitones.numerator().signum() * semitones.denominator().signum() {
                1 => "#".repeat(usize::try_from(semitones.numerator().abs()).unwrap()),
                -1 => "b".repeat(usize::try_from(semitones.numerator().abs()).unwrap()),
                _ => String::new(),
            };
            format!("{:?}{sign}{}", p.step(), p.octave())
        })
        .collect()
}

#[test]
fn shift_letters_and_alt_digits_build_a_chord() {
    // SI4, K3, K4: Shift+letter adds the nearest note of that step above the chord, Alt+digit the
    // interval above its highest note; the added note alone is selected and read; each is one
    // undo step; the caret does not move.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(
        !enabled(&window, ids.add_e),
        "J2: disabled out of note input"
    );
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    let caret = *window.note_input().unwrap();
    chord_key(&mut window, &mut list, 'e', SHIFT);
    assert_eq!(chord_pitches(&window, 0, 0), ["C5", "E5"]);
    let reading = window.notation().unwrap().reading().unwrap();
    assert!(reading.starts_with("E5, note 2 of 2"), "{reading}");
    assert!(matches!(window.selection().objects(), [Selected::Note(_)]));
    assert_eq!(window.note_input(), Some(&caret));
    // A third above E5: G5.
    chord_key(&mut window, &mut list, '3', ALT);
    assert_eq!(chord_pitches(&window, 0, 0), ["C5", "E5", "G5"]);
    // One undo takes back the G only.
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(chord_pitches(&window, 0, 0), ["C5", "E5"]);
    // On a rest nothing happens: → moves the caret onto the quarter rest, which is selected.
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    let before = document(&window).clone();
    chord_key(&mut window, &mut list, 'g', SHIFT);
    chord_key(&mut window, &mut list, '5', ALT);
    assert!(document(&window).same_content(&before));
}

#[test]
fn the_arrows_move_the_selected_notes_and_the_reader_hears_them() {
    // SI6, K1, K5: ↑ and ↓ move the selected notes a semitone (spelled by the key: sharps up in C
    // major), Primary+↑/↓ an octave, in and out of note input; the new pitch is read; without
    // notes selected ↑ and ↓ change nothing in the document.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowUp,
        Modifiers::default(),
    );
    assert_eq!(chord_pitches(&window, 0, 0), ["C#5"]);
    let reading = window.notation().unwrap().reading().unwrap();
    assert!(reading.starts_with("C sharp 5"), "{reading}");
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowDown,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowDown,
        Modifiers::default(),
    );
    assert_eq!(chord_pitches(&window, 0, 0), ["B4"]);
    key(&mut window, &mut list, NamedKey::ArrowUp, PRIMARY);
    assert_eq!(chord_pitches(&window, 0, 0), ["B5"]);
    // Out of note input, the selection kept: the same keys.
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(window.note_input().is_none());
    key(&mut window, &mut list, NamedKey::ArrowDown, PRIMARY);
    assert_eq!(chord_pitches(&window, 0, 0), ["B4"]);
    // Nothing selected: ↑ only scrolls.
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    let before = document(&window).clone();
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowUp,
        Modifiers::default(),
    );
    assert!(document(&window).same_content(&before));
}

#[test]
fn the_arrows_move_every_note_of_a_range() {
    // K2: with a range selected, ↑ moves every note of its cells.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    // → selects the first event; Shift+↓ makes a range of bar 0 on both staves.
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    assert!(window.selection().range().is_some());
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowUp,
        Modifiers::default(),
    );
    assert_eq!(chord_pitches(&window, 0, 0), ["C#5"]);
    assert_eq!(chord_pitches(&window, 0, 1), ["D#5"]);
}
