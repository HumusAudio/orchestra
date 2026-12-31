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
use orchestra_app::{MainWindow, SceneContext, ScoreClick, ScoreHit};
use orchestra_core_model::{
    BarCell, BarId, BreakKind, Caret, Clef, Command, Document, DynamicLevel, DynamicMark,
    DynamicPlacement, EventBody, Key as MusicalKey, MarkSpec, Mode, NoteValue, RestValue,
    ScorePoint, Selected, SlurPlacement, VoiceId,
};
use orchestra_core_time::{BarIndex, Duration, Rational};
use orchestra_test_scores::empty_piano;
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, Key, Modifiers, NamedKey, PhysicalKey, Rect, WindowApp,
};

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
    shown_in(window, 0, i)
}

/// [`shown`] for the piano's voice at position `v` in its instrument (0 the treble's first, 1 the
/// bass's, 2 the first voice created by note input).
fn shown_in(window: &MainWindow, v: usize, i: u32) -> Vec<String> {
    let doc = document(window);
    let voice = &doc.tracks()[0].instrument().voices()[v];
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
    // Note input goes on (precision L5 of F2.22c1): the first undo brought the caret back to
    // where E5 was (1/4), the second touched no event and the redo leaves the caret alone; the
    // next letter enters there, over the quarter rest: G4 (nearest to C5).
    assert_eq!(window.note_input().unwrap().offset, d(1, 4));
    assert!(window.note_input().unwrap().is_valid(document(&window)));
    type_key(&mut window, &mut list, 'g');
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 G4 4", "1/2 r 2"]);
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

// ------------------------------------------------------------------------------------------------
// Editing the selection (F2.22c1, ADR-0066 precisions L1–L7)
// ------------------------------------------------------------------------------------------------

/// Whether the first notehead of the treble voice's event `nth` in bar `bar` is tied forward.
fn tied(window: &MainWindow, bar: u32, nth: usize) -> bool {
    let doc = document(window);
    let voice = &doc.tracks()[0].instrument().voices()[0];
    let chord = voice.events_at(BarIndex::new(bar))[nth]
        .event()
        .chord()
        .unwrap();
    matches!(
        chord.notes().next().unwrap().tie(),
        orchestra_core_model::Tie::To(_)
    )
}

/// The screen reader's last sentence.
fn reading(window: &MainWindow) -> String {
    window.notation().unwrap().reading().unwrap_or_default()
}

#[test]
fn delete_turns_notes_into_rests() {
    // L1: a chord becomes a rest of its value, selected and read; a note of a chord leaves it;
    // with nothing selected Delete is disabled; one undo brings the note back and selects it (L5).
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(!enabled(&window, ids.delete));
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(enabled(&window, ids.delete), "D is selected");
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 r 4", "1/2 r 2"]);
    assert!(
        reading(&window).starts_with("quarter rest"),
        "{}",
        reading(&window)
    );
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 D5 4", "1/2 r 2"]);
    assert!(reading(&window).starts_with("D5"), "{}", reading(&window));
    // A chord C+E: E selected alone after Shift+E; Delete leaves C.
    type_key(&mut window, &mut list, 'n');
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    press(
        &mut window,
        &mut list,
        &Key::Character("e".into()),
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    );
    window.layout(WINDOW, &mut list);
    assert_eq!(chord_pitches(&window, 0, 0), ["C5", "E5"]);
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(chord_pitches(&window, 0, 0), ["C5"]);
}

#[test]
fn digits_and_dots_change_the_selection_out_of_note_input() {
    // L2, L3: out of note input a digit gives the selected event that value (rests fill what it
    // frees, what it covers is overwritten), the dot toggles its dot, the double dot two dots;
    // in note input the double dot sets the next duration; one undo step each.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(enabled(&window, ids.duration_half), "an event is selected");
    type_key(&mut window, &mut list, '6');
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 D5 2", "3/4 r 4"]);
    type_key(&mut window, &mut list, '.');
    assert_eq!(shown(&window, 0), ["0 C5 4", "1/4 D5 2."]);
    type_key(&mut window, &mut list, '4');
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 8", "3/8 r 8", "1/2 r 2"]
    );
    window.run_action(ids.double_dot, &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 8..", "15/32 r 32", "1/2 r 2"]
    );
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 8", "3/8 r 8", "1/2 r 2"]
    );
    // Nothing selected: the digits are disabled again (J2).
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(!enabled(&window, ids.duration_half));
    // In note input the double dot is the next entry's.
    type_key(&mut window, &mut list, 'n');
    window.run_action(ids.double_dot, &mut list);
    assert_eq!(window.input_value().dots(), 2);
}

#[test]
fn plus_ties_in_and_out_of_note_input() {
    // L4: in note input `+` writes the selected chord's pitch tied from it, one undo step; out of
    // note input it unties and ties again; a refusal is read (L7).
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'g');
    type_key(&mut window, &mut list, '+');
    assert_eq!(shown(&window, 0), ["0 G4 4", "1/4 G4 4", "1/2 r 2"]);
    assert!(tied(&window, 0, 0));
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(shown(&window, 0), ["0 G4 4", "1/4 r 4", "1/2 r 2"]);
    assert!(!tied(&window, 0, 0));
    let redo = Modifiers {
        shift: true,
        ..PRIMARY
    };
    press(&mut window, &mut list, &Key::Character("Z".into()), redo);
    window.layout(WINDOW, &mut list);
    assert!(tied(&window, 0, 0));
    // Out of note input, nothing selected, → selects the first G: `+` unties it, `+` ties it.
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
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    type_key(&mut window, &mut list, '+');
    assert!(!tied(&window, 0, 0));
    type_key(&mut window, &mut list, '+');
    assert!(tied(&window, 0, 0));
    // The second G: nothing of its pitch follows; the reader says so.
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    type_key(&mut window, &mut list, '+');
    assert_eq!(
        reading(&window),
        "No note of the same pitch follows to tie to"
    );
}

#[test]
fn undo_back_to_the_saved_point_is_not_a_change() {
    // L6: the project counts as modified after an entry, no longer after undoing it back to the
    // state it was opened in, and again after redoing it.
    let (mut window, mut list) = window();
    let modified = |w: &MainWindow| w.project().unwrap().project().is_modified();
    assert!(!modified(&window));
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    assert!(modified(&window));
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert!(!modified(&window));
    let redo = Modifiers {
        shift: true,
        ..PRIMARY
    };
    press(&mut window, &mut list, &Key::Character("Z".into()), redo);
    window.layout(WINDOW, &mut list);
    assert!(modified(&window));
}

/// Primary and Alt: the voices of note input (Ctrl+Alt, ⌘⌥ on macOS).
const PRIMARY_ALT: Modifiers = Modifiers {
    alt: true,
    ..PRIMARY
};

/// How many voices the piano has.
fn voices(window: &MainWindow) -> usize {
    document(window).tracks()[0].instrument().voices().len()
}

#[test]
fn primary_alt_digits_choose_the_voice() {
    // M1–M3, M6: Primary+Alt+2 on a staff with one voice keeps the caret where it is and says
    // "Voice 2"; the first letter creates voice 2 with rests before and after the note (M4), in
    // one undo step with the voice (M2); Primary+Alt+1 goes back to voice 1 at the same place.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(
        !enabled(&window, ids.voice_2),
        "nothing to move is selected"
    );
    type_key(&mut window, &mut list, 'n');
    assert!(enabled(&window, ids.voice_2));
    for c in ['c', 'd', 'e', 'f'] {
        type_key(&mut window, &mut list, c);
    }
    // Back to beat 3 (E5).
    for _ in 0..2 {
        key(
            &mut window,
            &mut list,
            NamedKey::ArrowLeft,
            Modifiers::default(),
        );
    }
    let caret = *window.note_input().unwrap();
    assert_eq!(caret.offset, d(1, 2));
    let before = document(&window).clone();
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    assert_eq!(reading(&window), "Voice 2");
    assert_eq!(window.note_input(), Some(&caret), "M3: the caret stays");
    assert!(
        document(&window).same_content(&before),
        "M2: nothing created yet"
    );
    // G nearest the music before the caret in the voice it stands in (D5): G5, a fourth up.
    type_key(&mut window, &mut list, 'g');
    assert_eq!(voices(&window), 3);
    assert_eq!(shown_in(&window, 2, 0), ["0 r 2", "1/2 G5 4", "3/4 r 4"]);
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 4", "1/2 E5 4", "3/4 F5 4"]
    );
    let new_voice = document(&window).tracks()[0].instrument().voices()[2].id();
    assert_eq!(window.note_input().unwrap().voice, new_voice);
    assert_eq!(window.note_input().unwrap().offset, d(3, 4));
    // Voice 1 again, at the same place: the caret back in the treble's voice.
    chord_key(&mut window, &mut list, '1', PRIMARY_ALT);
    assert_eq!(reading(&window), "Voice 1");
    assert_eq!(window.note_input().unwrap().voice, treble(&window));
    assert_eq!(window.note_input().unwrap().offset, d(3, 4));
    // One undo takes the G and voice 2 away; the caret is back in a voice that exists.
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(voices(&window), 2);
    assert!(document(&window).same_content(&before));
    let caret = window.note_input().unwrap();
    assert!(caret.is_valid(document(&window)));
}

#[test]
fn delete_removes_a_rest_of_voice_two() {
    // M5: a rest of voice 2 goes, leaving a gap; a rest of voice 1 stays (L1).
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    type_key(&mut window, &mut list, 'g');
    assert_eq!(shown_in(&window, 2, 0), ["0 G4 4", "1/4 r 4", "1/2 r 2"]);
    // The caret stands on the quarter rest after G; → moves it onto the half rest, selected.
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(shown_in(&window, 2, 0), ["0 G4 4", "1/4 r 4"]);
}

#[test]
fn altgr_digits_still_choose_the_voice() {
    // M1's risk: on Windows Ctrl+Alt is AltGr, and AltGr+2 types "²" on a German keyboard. The
    // digit row's fallback by position still reads the key as 2.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            &InputEvent::Key {
                key: Key::Character("²".into()),
                physical: PhysicalKey::Digit(2),
                state,
                repeat: false,
                modifiers: PRIMARY_ALT,
            },
            &mut list,
        );
    }
    window.layout(WINDOW, &mut list);
    assert_eq!(reading(&window), "Voice 2");
}

/// The stem direction forced on the treble voice's `nth` event of bar `bar`, `None` when automatic.
fn stem(window: &MainWindow, bar: u32, nth: usize) -> Option<orchestra_core_model::StemDirection> {
    let doc = document(window);
    let voice = &doc.tracks()[0].instrument().voices()[0];
    let event = voice.events_at(BarIndex::new(bar))[nth].event().id();
    doc.stem(event)
}

#[test]
fn x_flips_the_stems_and_the_automatic_direction_removes_the_choice() {
    // F2.22c2b, ADR-0066 M10, choices N2–N5: in note input X flips the chord just entered (B4,
    // drawn down by default, forced up), one undo step, said; out of note input it flips every
    // selected chord from its drawn direction (a mixed selection: "Stems flipped"); the automatic
    // direction removes the choices; both actions are disabled without chords.
    use orchestra_core_model::StemDirection::{Down, Up};
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(!enabled(&window, ids.flip_stem));
    assert!(!enabled(&window, ids.auto_stem));
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'b');
    assert_eq!(shown(&window, 0)[0], "0 B4 4");
    assert!(enabled(&window, ids.flip_stem));
    type_key(&mut window, &mut list, 'x');
    assert_eq!(stem(&window, 0, 0), Some(Up));
    assert_eq!(reading(&window), "Stem up");
    // X again: drawn up now, so forced down.
    type_key(&mut window, &mut list, 'x');
    assert_eq!(stem(&window, 0, 0), Some(Down));
    assert_eq!(reading(&window), "Stem down");
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert_eq!(stem(&window, 0, 0), Some(Up), "one undo, one flip");
    // A second note, C5 (automatic: down), then both selected out of note input.
    type_key(&mut window, &mut list, 'c');
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers {
            shift: true,
            ..Modifiers::default()
        },
    );
    assert_eq!(shown(&window, 0)[1], "1/4 C5 4");
    type_key(&mut window, &mut list, 'x');
    assert_eq!(
        (stem(&window, 0, 0), stem(&window, 0, 1)),
        (Some(Down), Some(Up))
    );
    assert_eq!(reading(&window), "Stems flipped");
    // The automatic direction, from the Edit menu (no key): both choices go, one step.
    let steps = window.project().unwrap().project().editor().undo_steps();
    window.run_action(ids.auto_stem, &mut list);
    window.layout(WINDOW, &mut list);
    assert_eq!((stem(&window, 0, 0), stem(&window, 0, 1)), (None, None));
    assert_eq!(reading(&window), "Automatic stems");
    assert_eq!(
        window.project().unwrap().project().editor().undo_steps(),
        steps + 1
    );
    // A rest alone selected: no chord, both actions disabled.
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
    assert!(
        shown(&window, 0)[2].contains(" r "),
        "{:?}",
        shown(&window, 0)
    );
    assert!(!enabled(&window, ids.flip_stem));
    assert!(!enabled(&window, ids.auto_stem));
}

// ------------------------------------------------------------------------------------------------
// Tuplets (F2.22c2c2, ADR-0066 M11, precisions P4, P5, P7, P9, T1–T6)
// ------------------------------------------------------------------------------------------------

/// How many tuplets the treble voice holds.
fn tuplet_count(window: &MainWindow) -> usize {
    document(window).tracks()[0].instrument().voices()[0].tuplet_count()
}

#[test]
fn primary_digits_make_a_tuplet_at_the_caret() {
    // P4, T5: in note input Primary+3 writes a triplet of the current duration (a quarter) at the
    // caret, the caret on its first rest, read; the next letters write into it; undo takes the
    // entries and the tuplet away. Across the barline it is refused and the reason said.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    let before = document(&window).clone();
    chord_key(&mut window, &mut list, '3', PRIMARY);
    assert_eq!(
        shown(&window, 0),
        ["0 r 4", "1/6 r 4", "1/3 r 4", "1/2 r 2"]
    );
    assert_eq!(tuplet_count(&window), 1);
    assert_eq!(window.note_input().unwrap().offset, Duration::ZERO);
    assert!(reading(&window).contains("triplet"), "{}", reading(&window));
    // Three letters fill it one after the other: the caret walks the triplet in its time.
    for c in ['c', 'd', 'e'] {
        type_key(&mut window, &mut list, c);
    }
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/6 D5 4", "1/3 E5 4", "1/2 r 2"]
    );
    assert_eq!(window.note_input().unwrap().offset, d(1, 2));
    for _ in 0..4 {
        press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
        window.layout(WINDOW, &mut list);
    }
    assert!(document(&window).same_content(&before));
    // A triplet of halves (a whole note's length) on beat 2 would cross the barline.
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, '6');
    let before = document(&window).clone();
    chord_key(&mut window, &mut list, '3', PRIMARY);
    assert!(document(&window).same_content(&before));
    assert_eq!(reading(&window), "A tuplet cannot cross the barline");
}

#[test]
fn primary_digits_on_the_selection_keep_the_event_in_a_tuplet() {
    // P5, T1, T5: out of note input Primary+3 on the selected D makes a triplet of quarters whose
    // first member is D itself (same ID, still selected); the duration of note input becomes the
    // unit. T6: Delete turns D into a rest; a second Delete takes the tuplet of rests away.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(!enabled(&window, ids.tuplet_3), "nothing selected");
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, '5');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(enabled(&window, ids.tuplet_3), "D is selected");
    let d_id = document(&window).tracks()[0].instrument().voices()[0].events_at(BarIndex::FIRST)[1]
        .event()
        .id();
    type_key(&mut window, &mut list, '4');
    assert_eq!(shown(&window, 0)[1], "1/4 D5 8", "the digit changed D");
    chord_key(&mut window, &mut list, '3', PRIMARY);
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 8", "1/3 r 8", "5/12 r 8", "1/2 r 2"]
    );
    assert_eq!(window.selection().objects(), [Selected::Event(d_id)]);
    assert_eq!(
        window.input_value(),
        NoteValue::plain(orchestra_core_model::BaseValue::Eighth)
    );
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 r 8", "1/3 r 8", "5/12 r 8", "1/2 r 2"]
    );
    assert_eq!(
        tuplet_count(&window),
        1,
        "the first Delete keeps the tuplet"
    );
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(tuplet_count(&window), 0, "the second takes it away");
    assert_eq!(shown(&window, 0)[0], "0 C5 4");
    assert!(
        reading(&window).contains("rest"),
        "the rest in its place is read: {}",
        reading(&window)
    );
}

#[test]
fn primary_digits_on_a_range_make_every_tuplet_that_fits() {
    // T2–T4: on a range of bar 0 on both staves, Primary+3 makes a triplet on C (which swallows
    // D); the half rest's triplet would cross the barline and the bass's whole-bar rest has no
    // value: both are skipped, in one undo step.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    for _ in 0..2 {
        key(
            &mut window,
            &mut list,
            NamedKey::Escape,
            Modifiers::default(),
        );
    }
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    key(&mut window, &mut list, NamedKey::ArrowDown, SHIFT);
    assert!(window.selection().range().is_some());
    let steps = window.project().unwrap().project().editor().undo_steps();
    chord_key(&mut window, &mut list, '3', PRIMARY);
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/6 r 4", "1/3 r 4", "1/2 r 2"]
    );
    assert_eq!(
        shown_in(&window, 1, 0),
        Vec::<String>::new(),
        "the bass is empty"
    );
    assert_eq!(
        window.project().unwrap().project().editor().undo_steps(),
        steps + 1
    );
}

#[test]
fn a_whole_bar_rest_takes_no_tuplet() {
    // T3: a whole-bar rest selected alone: Primary+3 is refused, and said.
    let (mut window, mut list) = window();
    let whole = Command::Overwrite(orchestra_core_model::NewEvent {
        at: orchestra_core_model::Placement::new(treble(&window), bar(&window, 0), Duration::ZERO),
        body: orchestra_core_model::NewBody::Rest(RestValue::WholeBar),
    });
    window.execute(&whole, &mut list).unwrap();
    window.layout(WINDOW, &mut list);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowRight,
        Modifiers::default(),
    );
    assert_eq!(shown(&window, 0), ["0 R"]);
    let before = document(&window).clone();
    chord_key(&mut window, &mut list, '3', PRIMARY);
    assert!(document(&window).same_content(&before));
    assert_eq!(reading(&window), "Not possible here");
}

#[test]
fn azerty_digits_still_make_a_tuplet() {
    // P9: on AZERTY the key of 3 types '"' without Shift; the digit row's fallback by position
    // still reads Primary+that key as Primary+3.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            &InputEvent::Key {
                key: Key::Character("\"".into()),
                physical: PhysicalKey::Digit(3),
                state,
                repeat: false,
                modifiers: PRIMARY,
            },
            &mut list,
        );
    }
    window.layout(WINDOW, &mut list);
    assert_eq!(tuplet_count(&window), 1);
}

// ------------------------------------------------------------------------------------------------
// F2.22d1: notes to another voice, bars emptied, breaks (ADR-0066 M7, precisions U1–U10)
// ------------------------------------------------------------------------------------------------

/// The undo steps of the window's editor.
fn undo_steps(window: &MainWindow) -> usize {
    window.project().unwrap().project().editor().undo_steps()
}

/// C D E F entered in bar 0, note input left, F selected.
fn four_notes() -> (MainWindow, DisplayList) {
    let (mut window, mut list) = window();
    for c in ['n', 'c', 'd', 'e', 'f'] {
        type_key(&mut window, &mut list, c);
    }
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert!(window.note_input().is_none());
    (window, list)
}

/// The selected event of bar 0 turned into the range of that bar on the treble staff: Shift+↓
/// extends it to the bass staff and Shift+↑ takes that one away again.
fn select_bar_zero(window: &mut MainWindow, list: &mut DisplayList) {
    key(window, list, NamedKey::ArrowDown, SHIFT);
    key(window, list, NamedKey::ArrowUp, SHIFT);
    let range = window.selection().range().unwrap();
    assert_eq!(range.anchor, range.focus);
    assert_eq!(range.anchor.bar, bar(window, 0));
}

#[test]
fn primary_alt_digits_move_the_selected_notes() {
    // M7, U1, U3: F moves to voice 2, created with a rest before it, and stays selected; voice 1
    // keeps a rest; one undo step. Back to voice 1, voice 2 is left empty.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    assert!(enabled(&window, ids.voice_2), "notes are selected");
    let before = document(&window).clone();
    let selected = window.selection().clone();
    let steps = undo_steps(&window);
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    assert_eq!(reading(&window), "Moved to voice 2");
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 4", "1/2 E5 4", "3/4 r 4"]
    );
    assert_eq!(shown_in(&window, 2, 0), ["0 r 2.", "3/4 F5 4"]);
    assert_eq!(window.selection(), &selected);
    assert_eq!(undo_steps(&window), steps + 1);
    // Already there: refused, no step.
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    assert_eq!(reading(&window), "Not possible here");
    assert_eq!(undo_steps(&window), steps + 1);
    chord_key(&mut window, &mut list, '1', PRIMARY_ALT);
    assert_eq!(shown_in(&window, 2, 0), Vec::<String>::new());
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 4", "1/2 E5 4", "3/4 F5 4"]
    );
    for _ in 0..2 {
        press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    }
    window.layout(WINDOW, &mut list);
    assert!(document(&window).same_content(&before));
}

#[test]
fn notes_without_room_stay_and_are_counted() {
    // U2: a half note of voice 2 under C and D: on the bar's range, E and F move and the two
    // others stay; the reader says how many.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    type_key(&mut window, &mut list, '6');
    type_key(&mut window, &mut list, 'c');
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    chord_key(&mut window, &mut list, '1', PRIMARY_ALT);
    for c in ['5', 'c', 'd', 'e', 'f'] {
        type_key(&mut window, &mut list, c);
    }
    key(
        &mut window,
        &mut list,
        NamedKey::Escape,
        Modifiers::default(),
    );
    assert_eq!(shown(&window, 0).len(), 4);
    select_bar_zero(&mut window, &mut list);
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    assert_eq!(reading(&window), "Moved to voice 2, 2 notes had no room");
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 4", "1/2 r 4", "3/4 r 4"]
    );
    assert_eq!(shown_in(&window, 2, 0)[1..], ["1/2 E5 4", "3/4 F5 4"]);
    // Alone, C has no room at all: the reason is said and nothing changes.
    let steps = undo_steps(&window);
    key(
        &mut window,
        &mut list,
        NamedKey::ArrowLeft,
        Modifiers::default(),
    );
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    assert_eq!(reading(&window), "Another note is in the way in that voice");
    assert_eq!(undo_steps(&window), steps);
}

#[test]
fn a_chord_that_joins_another_leaves_that_one_selected() {
    // U2: F in voice 2, then A in voice 1 at the same place with the same value: moving the A
    // joins the two, and the joined chord is the selection.
    let (mut window, mut list) = four_notes();
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    let host = *window.selection().objects().first().unwrap();
    // The rest left in voice 1, on beat 4: from E, → is the rest; note input there writes A.
    for named in [NamedKey::ArrowLeft, NamedKey::Escape] {
        key(&mut window, &mut list, named, Modifiers::default());
    }
    for _ in 0..4 {
        key(
            &mut window,
            &mut list,
            NamedKey::ArrowRight,
            Modifiers::default(),
        );
    }
    for c in ['n', 'a', 'n'] {
        type_key(&mut window, &mut list, c);
    }
    assert_eq!(shown(&window, 0)[3], "3/4 A5 4");
    chord_key(&mut window, &mut list, '2', PRIMARY_ALT);
    assert_eq!(shown(&window, 0)[3], "3/4 r 4");
    assert_eq!(window.selection().objects(), [host]);
}

#[test]
fn delete_empties_a_range() {
    // U5: Delete on the range of bar 0 writes a whole-bar rest; the range stays selected and the
    // reader says so; one undo brings the notes back.
    let (mut window, mut list) = four_notes();
    let before = document(&window).clone();
    select_bar_zero(&mut window, &mut list);
    let ids = window.actions().unwrap();
    assert!(enabled(&window, ids.delete), "a range is selected");
    let steps = undo_steps(&window);
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(shown(&window, 0), ["0 R"]);
    assert_eq!(document(&window).bars().len(), before.bars().len());
    assert!(window.selection().range().is_some());
    assert_eq!(reading(&window), "Measure cleared");
    assert_eq!(undo_steps(&window), steps + 1);
    press(&mut window, &mut list, &Key::Character("z".into()), PRIMARY);
    window.layout(WINDOW, &mut list);
    assert!(document(&window).same_content(&before));
}

#[test]
fn enter_toggles_a_break_after_the_selection() {
    // U7–U8, U10: Enter puts a system break after the selected bar, Primary+Enter makes it a page
    // break, Primary+Enter again removes it; every step is said. In the last bar it is refused.
    let ids = window().0.actions().unwrap();
    assert!(!enabled(&window().0, ids.system_break), "nothing selected");
    let (mut window, mut list) = four_notes();
    let found = |window: &MainWindow| -> Vec<(BarId, BreakKind)> {
        document(window)
            .breaks()
            .iter()
            .map(|b| (b.bar(), b.kind()))
            .collect()
    };
    let plain = Modifiers::default();
    assert!(enabled(&window, ids.system_break));
    let pages = window.notation().unwrap().page_count();
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(found(&window), [(bar(&window, 1), BreakKind::System)]);
    assert_eq!(reading(&window), "System break added");
    key(&mut window, &mut list, NamedKey::Enter, PRIMARY);
    assert_eq!(found(&window), [(bar(&window, 1), BreakKind::Page)]);
    assert_eq!(reading(&window), "Page break added");
    assert_eq!(window.notation().unwrap().page_count(), pages + 1);
    key(&mut window, &mut list, NamedKey::Enter, PRIMARY);
    assert_eq!(found(&window), []);
    assert_eq!(reading(&window), "Break removed");
    // The last bar, clicked where it is empty: its range is selected, and no bar follows it.
    let staff = document(&window).tracks()[0].instrument().staves()[0].id();
    let last = bar(&window, 7);
    window.score_click(ScoreClick {
        hit: Some(ScoreHit {
            object: None,
            cell: BarCell { staff, bar: last },
        }),
        toggle: false,
        extend: false,
    });
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(found(&window), []);
    assert_eq!(reading(&window), "Not possible here");
}

// ------------------------------------------------------------------------------------------------
// F2.22d2a: the Add menu, ottava lines, Delete on objects, plain values (ADR-0066 V1–V8)
// ------------------------------------------------------------------------------------------------

/// Chooses an item of the Add menu by its mnemonics, as a user does from the keyboard: Alt+A, the
/// submenu's letter if it is in one, the item's letter (V1). On macOS the menus are the
/// system's and no bar is drawn, so there the item's `action` runs as the system's menu runs it.
fn add_menu(
    window: &mut MainWindow,
    list: &mut DisplayList,
    letters: &[char],
    action: orchestra_ui::ActionId,
) {
    if orchestra_ui::Platform::CURRENT == orchestra_ui::Platform::MacOs {
        window.run_action(action, list);
        window.layout(WINDOW, list);
        return;
    }
    let alt = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    chord_key(window, list, 'a', alt);
    for &letter in letters {
        type_key(window, list, letter);
    }
}

/// Clicks the drawn object of raw ID `raw`, in bar 0 of the treble staff.
fn click_object(window: &mut MainWindow, list: &mut DisplayList, raw: u64) {
    let staff = document(window).tracks()[0].instrument().staves()[0].id();
    let first = bar(window, 0);
    window.score_click(ScoreClick {
        hit: Some(ScoreHit {
            object: std::num::NonZeroU64::new(raw),
            cell: BarCell { staff, bar: first },
        }),
        toggle: false,
        extend: false,
    });
    // Note input on and off sets the actions' states, as the window does after a user's click,
    // which this direct one skips.
    type_key(window, list, 'n');
    type_key(window, list, 'n');
    window.layout(WINDOW, list);
}

#[test]
fn an_ottava_line_from_the_add_menu() {
    // V2–V6: over a range the notes sound an octave higher (and stay on their lines: the model's
    // tests); a second line there is refused aloud; Delete on the line brings the sound back, and
    // each is one undo step.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    assert!(
        !enabled(&self::window().0, ids.ottava_alta),
        "nothing selected"
    );
    select_bar_zero(&mut window, &mut list);
    let steps = undo_steps(&window);
    add_menu(&mut window, &mut list, &['o', 'a'], ids.ottava_alta);
    assert_eq!(reading(&window), "Ottava line added");
    assert_eq!(undo_steps(&window), steps + 1);
    let high = ["0 C6 4", "1/4 D6 4", "1/2 E6 4", "3/4 F6 4"];
    assert_eq!(shown(&window, 0), high);
    add_menu(&mut window, &mut list, &['o', 's'], ids.quindicesima_bassa);
    assert_eq!(reading(&window), "There is already an ottava line here");
    assert_eq!(shown(&window, 0), high);
    let line = document(&window).tracks()[0].instrument().ottavas()[0].id();
    click_object(&mut window, &mut list, line.get());
    assert!(enabled(&window, ids.delete));
    assert!(!enabled(&window, ids.ottava_alta), "a line is no music");
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(reading(&window), "Object deleted");
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 D5 4", "1/2 E5 4", "3/4 F5 4"]
    );
    assert_eq!(
        document(&window).tracks()[0].instrument().ottavas().len(),
        0
    );
    assert_eq!(undo_steps(&window), steps + 2);
    assert!(!enabled(&window, ids.delete), "nothing left selected");
}

#[test]
fn a_tuplet_from_the_menu_and_back_to_normal_notes() {
    // V1, V8: Tuplets > Triplet does what Primary+3 does; Turn into normal notes keeps the written
    // values, which take more room, and the same note stays selected.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    key(&mut window, &mut list, NamedKey::Home, PRIMARY);
    assert!(!enabled(&window, ids.plain_values), "no tuplet");
    add_menu(&mut window, &mut list, &['t', 't'], ids.tuplet_3);
    assert_eq!(shown(&window, 0)[..2], ["0 C5 4", "1/6 r 4"]);
    assert!(enabled(&window, ids.plain_values));
    let selected = window.selection().clone();
    let steps = undo_steps(&window);
    add_menu(&mut window, &mut list, &['t', 'r'], ids.plain_values);
    assert_eq!(reading(&window), "Tuplet turned into normal notes");
    assert_eq!(
        shown(&window, 0),
        ["0 C5 4", "1/4 r 4", "1/2 r 4", "3/4 F5 4"]
    );
    assert_eq!(window.selection(), &selected);
    assert_eq!(undo_steps(&window), steps + 1);
    assert!(!enabled(&window, ids.plain_values));
}

#[test]
fn delete_removes_drawn_objects_but_not_barlines() {
    // V7: a slur, a dynamic, a key change and a clef change go with Delete; a barline stays.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    let doc = document(&window);
    let instrument = doc.tracks()[0].instrument();
    let staff = instrument.staves()[0].id();
    let at = ScorePoint::start_of(bar(&window, 1));
    let events = instrument.voices()[0].events_at(BarIndex::new(0));
    let marks = [
        MarkSpec::Slur {
            start: events[0].event().id(),
            end: events[3].event().id(),
            placement: SlurPlacement::Auto,
        },
        MarkSpec::Dynamic {
            instrument: instrument.id(),
            at,
            placement: DynamicPlacement::instrument(staff),
            mark: DynamicMark::Level(DynamicLevel::F),
        },
        MarkSpec::Key {
            at,
            key: MusicalKey::traditional(2, Mode::Major).unwrap(),
        },
        MarkSpec::Clef {
            staff,
            at,
            clef: Clef::BASS,
        },
    ];
    for mark in marks {
        let before = document(&window).clone();
        window.execute(&Command::AddMark(mark), &mut list).unwrap();
        // The new object has the highest ID of the document.
        let raw = (1..10_000)
            .rev()
            .find(|&raw| {
                let raw = std::num::NonZeroU64::new(raw).unwrap();
                document(&window).object(raw).is_some() && before.object(raw).is_none()
            })
            .unwrap();
        click_object(&mut window, &mut list, raw);
        assert!(enabled(&window, ids.delete));
        key(
            &mut window,
            &mut list,
            NamedKey::Delete,
            Modifiers::default(),
        );
        assert_eq!(reading(&window), "Object deleted");
        let gone = std::num::NonZeroU64::new(raw).unwrap();
        assert_eq!(document(&window).object(gone), None);
        assert_eq!(shown(&window, 0).len(), 4);
    }
    let barline = bar(&window, 0).get();
    click_object(&mut window, &mut list, barline);
    assert!(!enabled(&window, ids.delete));
}

// ------------------------------------------------------------------------------------------------
// F2.22d2b: key signatures and respelling (ADR-0066 V9–V10, Q1–Q9)
// ------------------------------------------------------------------------------------------------

/// The keys in force at the start of the first `count` bars, as (fifths, mode).
fn keys(window: &MainWindow, count: u32) -> Vec<(i8, Mode)> {
    (0..count)
        .map(|i| {
            let MusicalKey::Traditional(key) = document(window)
                .key_at(bar(window, i), Duration::ZERO)
                .unwrap();
            (key.fifths(), key.mode())
        })
        .collect()
}

/// Opens *Key signature…*; answers whether a dialog is open.
fn open_keys(window: &mut MainWindow, list: &mut DisplayList) -> bool {
    let ids = window.actions().unwrap();
    window.run_action(ids.key_signature, list);
    window.layout(WINDOW, list);
    window.ui().dialogs().count() == 1
}

/// What the list of the open dialog says to a screen reader: the key chosen.
fn chosen_key(window: &mut MainWindow) -> Option<String> {
    let update = window.access_update(true).unwrap();
    let nodes = &update.tree_update().nodes;
    let list = nodes
        .iter()
        .find(|(_, node)| node.role() == Role::ListBox)?;
    list.1.value().map(str::to_owned)
}

#[test]
fn the_key_dialog_sets_the_key_from_the_first_selected_bar() {
    // V9, Q1–Q3: opened on the key in force, moved with the arrows, Enter sets it; one undo step.
    use orchestra_core_model::Mode::{Major, Minor};
    let plain = Modifiers::default();
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    let (mut empty, mut empty_list) = self::window();
    assert!(!enabled(&empty, ids.key_signature), "nothing selected");
    assert!(!open_keys(&mut empty, &mut empty_list));
    select_bar_zero(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    assert!(enabled(&window, ids.key_signature));
    let selected = window.selection().clone();
    let steps = undo_steps(&window);
    // OK at once, then Escape after a choice: nothing changes.
    assert!(open_keys(&mut window, &mut list));
    assert_eq!(
        chosen_key(&mut window).as_deref(),
        Some("C major, no sharps or flats")
    );
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert!(open_keys(&mut window, &mut list), "closed, and open again");
    key(&mut window, &mut list, NamedKey::ArrowDown, plain);
    key(&mut window, &mut list, NamedKey::Escape, plain);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(undo_steps(&window), steps);
    // Two sharps down the list: D major from the selected bar on.
    open_keys(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowDown, plain);
    key(&mut window, &mut list, NamedKey::ArrowDown, plain);
    assert_eq!(
        chosen_key(&mut window).as_deref(),
        Some("D major, 2 sharps")
    );
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(reading(&window), "key signature, D major, 2 sharps");
    assert_eq!(keys(&window, 3), [(0, Major), (2, Major), (2, Major)]);
    assert_eq!(undo_steps(&window), steps + 1);
    assert_eq!(window.selection(), &selected);
    // The mode (Shift+Tab from the list): the same signature, another name.
    open_keys(&mut window, &mut list);
    let shift = Modifiers {
        shift: true,
        ..plain
    };
    key(&mut window, &mut list, NamedKey::Tab, shift);
    key(&mut window, &mut list, NamedKey::ArrowRight, plain);
    assert_eq!(
        chosen_key(&mut window).as_deref(),
        Some("B minor, 2 sharps")
    );
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(keys(&window, 3), [(0, Major), (2, Minor), (2, Minor)]);
    // Back to C major: the change goes, as it would say nothing.
    open_keys(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowUp, plain);
    key(&mut window, &mut list, NamedKey::ArrowUp, plain);
    key(&mut window, &mut list, NamedKey::Tab, shift);
    key(&mut window, &mut list, NamedKey::ArrowLeft, plain);
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(document(&window).key_changes().len(), 0);
    // On the first bar: the initial key.
    key(&mut window, &mut list, NamedKey::ArrowLeft, PRIMARY);
    open_keys(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowUp, plain);
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(keys(&window, 2), [(-1, Major), (-1, Major)]);
    assert_eq!(document(&window).key_changes().len(), 0);
}

#[test]
fn respelling_changes_the_foreign_notes_and_says_how_many() {
    // V10, Q6, Q9: E♯ becomes F, D♯ stays; a second time there is nothing to do.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    let doc = document(&window);
    let events = doc.events(treble(&window), bar(&window, 0)).unwrap();
    let sharpen: Vec<Command> = [1, 2]
        .into_iter()
        .map(|i| {
            let event = events[i].event();
            let note = event.chord().unwrap().notes().next().unwrap();
            let pitch = note.pitch();
            let sharp = orchestra_core_model::Alteration::chromatic(1).unwrap();
            Command::ChangeEvent {
                event: event.id(),
                change: orchestra_core_model::EventChange::Pitch {
                    note: note.id(),
                    pitch: orchestra_core_model::Pitch::new(pitch.step(), sharp, pitch.octave()),
                },
            }
        })
        .collect();
    for command in &sharpen {
        window.execute(command, &mut list).unwrap();
    }
    let pitches = |window: &MainWindow| -> Vec<Vec<String>> {
        (1..3).map(|nth| chord_pitches(window, 0, nth)).collect()
    };
    let before = pitches(&window);
    assert!(before.iter().flatten().all(|pitch| pitch != "F5"));
    assert!(!enabled(&self::window().0, ids.respell), "nothing selected");
    select_bar_zero(&mut window, &mut list);
    assert!(enabled(&window, ids.respell));
    let steps = undo_steps(&window);
    window.run_action(ids.respell, &mut list);
    assert_eq!(reading(&window), "1 note respelled");
    assert_eq!(pitches(&window), [before[0].clone(), vec!["F5".to_owned()]]);
    window.run_action(ids.respell, &mut list);
    assert_eq!(
        reading(&window),
        "The notes are already spelled by the key signature"
    );
    assert_eq!(undo_steps(&window), steps + 1);
}

// ------------------------------------------------------------------------------------------------
// F2.22d3: the bar repeat (%) (ADR-0066 R1–R10)
// ------------------------------------------------------------------------------------------------

/// The treble staff's bar-repeat runs, as (first bar, count).
fn repeats(window: &MainWindow) -> Vec<(u32, u32)> {
    let doc = document(window);
    doc.tracks()[0]
        .instrument()
        .bar_repeats()
        .iter()
        .map(|r| (doc.bars().index_of(r.first()).unwrap().get(), r.count()))
        .collect()
}

#[test]
fn repeat_previous_bar_puts_signs_and_delete_takes_them_away() {
    let plain = Modifiers::default();
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    assert!(
        !enabled(&self::window().0, ids.repeat_bar),
        "nothing selected"
    );
    // The first bar has nothing to repeat: said, nothing changes (R6).
    let steps = undo_steps(&window);
    assert!(enabled(&window, ids.repeat_bar));
    window.run_action(ids.repeat_bar, &mut list);
    assert_eq!(
        reading(&window),
        "There are not enough measures before this one to repeat"
    );
    assert_eq!(undo_steps(&window), steps);
    // From the menu (Add, R, R), on the second bar: its sign is selected and read (R2, R9).
    select_bar_zero(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    add_menu(&mut window, &mut list, &['r', 'r'], ids.repeat_bar);
    assert_eq!(repeats(&window), [(1, 1)]);
    assert_eq!(undo_steps(&window), steps + 1);
    let sign = reading(&window);
    assert!(
        sign.starts_with("measure repeat, repeats measure 1, measure 2, "),
        "{sign}"
    );
    // Two more bars: one run, counted.
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    let primary_shift = Modifiers {
        shift: true,
        ..PRIMARY
    };
    key(&mut window, &mut list, NamedKey::ArrowRight, primary_shift);
    window.run_action(ids.repeat_bar, &mut list);
    assert_eq!(repeats(&window), [(1, 3)]);
    assert_eq!(reading(&window), "2 measure repeats added");
    // The arrows stop at each sign and leave them (R9).
    key(&mut window, &mut list, NamedKey::Home, PRIMARY);
    for _ in 0..4 {
        key(&mut window, &mut list, NamedKey::ArrowRight, plain);
    }
    assert!(
        reading(&window).starts_with("measure repeat, repeats measure 1, measure 2, "),
        "{}",
        reading(&window)
    );
    // Nothing is written under a sign (R7).
    let steps = undo_steps(&window);
    key(&mut window, &mut list, NamedKey::ArrowRight, plain);
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    assert_eq!(
        reading(&window),
        "There is a measure repeat here: delete it first"
    );
    assert_eq!(undo_steps(&window), steps);
    key(&mut window, &mut list, NamedKey::Escape, plain);
    // Delete on the second sign: it and the one after it go, whole-bar rests stay (R8).
    key(&mut window, &mut list, NamedKey::Home, PRIMARY);
    for _ in 0..5 {
        key(&mut window, &mut list, NamedKey::ArrowRight, plain);
    }
    key(&mut window, &mut list, NamedKey::Delete, plain);
    assert_eq!(reading(&window), "2 measure repeats removed");
    assert_eq!(repeats(&window), [(1, 1)]);
    assert_eq!(shown(&window, 2), ["0 R"]);
    assert_eq!(undo_steps(&window), steps + 1);
}

/// The two- and four-bar signs (F2.22g, ADR-0066 AG1–AG10) from the window.
#[test]
fn two_and_four_bar_signs_from_the_menu() {
    let plain = Modifiers::default();
    let primary_shift = Modifiers {
        shift: true,
        ..PRIMARY
    };
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    // A click on bar `index` (from 0) of the treble staff, or of the bass staff, away from any object.
    let go = |window: &mut MainWindow, list: &mut DisplayList, staff: usize, index: u32| {
        let staff = document(window).tracks()[0].instrument().staves()[staff].id();
        let cell = BarCell {
            staff,
            bar: bar(window, index),
        };
        window.score_click(ScoreClick {
            hit: Some(ScoreHit { object: None, cell }),
            toggle: false,
            extend: false,
        });
        window.layout(WINDOW, list);
    };
    // Four bars before are needed (R6).
    go(&mut window, &mut list, 0, 2);
    let steps = undo_steps(&window);
    window.run_action(ids.repeat_four_bars, &mut list);
    assert_eq!(
        reading(&window),
        "There are not enough measures before this one to repeat"
    );
    assert_eq!(undo_steps(&window), steps);
    // Two bars selected, from the menu (Add, R, T): one sign, selected whole and read.
    key(&mut window, &mut list, NamedKey::ArrowRight, primary_shift);
    add_menu(&mut window, &mut list, &['r', 't'], ids.repeat_two_bars);
    assert_eq!(repeats(&window), [(2, 2)]);
    assert_eq!(undo_steps(&window), steps + 1);
    let sign = reading(&window);
    assert!(
        sign.starts_with("two-measure repeat, repeats measures 1 and 2, measures 3 and 4, "),
        "{sign}"
    );
    // A click on either bar selects the whole sign (AG9).
    for index in [2, 3] {
        go(&mut window, &mut list, 0, 0);
        go(&mut window, &mut list, 0, index);
        assert_eq!(reading(&window), sign);
    }
    // Three bars are not whole pairs; a bar out of step is beside another sign (AG2, AG4).
    go(&mut window, &mut list, 0, 1);
    for _ in 0..2 {
        key(&mut window, &mut list, NamedKey::ArrowRight, primary_shift);
    }
    let steps = undo_steps(&window);
    window.run_action(ids.repeat_two_bars, &mut list);
    assert_eq!(
        reading(&window),
        "This sign takes two measures: select them, or the first of two when the next is empty"
    );
    go(&mut window, &mut list, 0, 1);
    window.run_action(ids.repeat_bar, &mut list);
    assert_eq!(reading(&window), "Another measure repeat is in the way");
    // A break between the bars of the sign, asked for from the staff below (AG8).
    go(&mut window, &mut list, 1, 2);
    window.run_action(ids.system_break, &mut list);
    assert_eq!(
        reading(&window),
        "A system or page break cannot stand inside a measure repeat"
    );
    assert_eq!(undo_steps(&window), steps);
    // Delete takes the whole sign.
    go(&mut window, &mut list, 0, 2);
    key(&mut window, &mut list, NamedKey::Delete, plain);
    assert_eq!(reading(&window), "Measure repeat removed");
    assert_eq!(repeats(&window), []);
    assert_eq!(shown(&window, 2), ["0 R"]);
    assert_eq!(shown(&window, 3), ["0 R"]);
    // Now the bars are free: the first one alone stands for the pair (AG2).
    go(&mut window, &mut list, 0, 2);
    window.run_action(ids.repeat_two_bars, &mut list);
    assert_eq!(repeats(&window), [(2, 2)]);
    // The selection grew to the whole sign, then the edit said it again: the sentence waits for the
    // window's next wake-up.
    let now = window.ui().now();
    window.advance(now, &mut list);
    assert_eq!(reading(&window), sign);
}

// ------------------------------------------------------------------------------------------------
// F2.22h: why a command did nothing, on the screen (ADR-0066 W1–W8)
// ------------------------------------------------------------------------------------------------

#[test]
fn a_refusal_shows_its_reason_until_something_is_done() {
    let plain = Modifiers::default();
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    let toast = |window: &MainWindow| window.ui().toast_text().map(str::to_owned);
    assert_eq!(toast(&window), None);
    // Refused: the words the screen reader hears, over the score (W1, W2).
    window.run_action(ids.repeat_bar, &mut list);
    let reason = "There are not enough measures before this one to repeat";
    assert_eq!(toast(&window).as_deref(), Some(reason));
    assert_eq!(reading(&window), reason);
    // Drawn already, with no other event and no layout after the command.
    let (score, rect) = (
        window.ui().rect(window.score_area()).unwrap(),
        window.ui().toast_rect().unwrap(),
    );
    assert!(rect.width() > 0.0 && rect.y1 < score.y1 && rect.y0 > score.y0);
    // The selection moves: the reason is out of date (W4).
    key(&mut window, &mut list, NamedKey::ArrowLeft, plain);
    assert_eq!(toast(&window), None);
    // So it is once an edit is carried out, an undo included; the news of an edit that shows on
    // the page is for the screen reader only.
    window.run_action(ids.repeat_bar, &mut list);
    assert!(toast(&window).is_some());
    key(&mut window, &mut list, NamedKey::Delete, plain);
    assert_eq!(toast(&window), None);
    window.run_action(ids.repeat_bar, &mut list);
    assert!(toast(&window).is_some());
    chord_key(&mut window, &mut list, 'z', PRIMARY);
    assert_eq!(toast(&window), None);
    // By itself after five seconds; the window wakes for it (W4).
    window.run_action(ids.repeat_bar, &mut list);
    let now = window.ui().now();
    assert!(
        window
            .next_wakeup()
            .is_some_and(|at| at <= now + orchestra_ui::TOAST_TIME)
    );
    window.advance(now + orchestra_ui::TOAST_TIME, &mut list);
    assert_eq!(toast(&window), None);
}

#[test]
fn a_command_without_a_visible_effect_says_so_too() {
    // W1 = A: respelling notes in order, and a break where the system ended already.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    window.run_action(ids.respell, &mut list);
    let shown = window.ui().toast_text().unwrap().to_owned();
    assert_eq!(shown, reading(&window));
    // A break after bar 1 moves the next bars to a new system: seen, so not shown.
    window.run_action(ids.system_break, &mut list);
    assert_eq!(reading(&window), "System break added");
    assert_eq!(window.ui().toast_text(), None);
    // The last bar of a system that is full: the break changes nothing on the page.
    window.open_document(empty_piano(60), &mut list);
    window.layout(WINDOW, &mut list);
    let column = window.notation().unwrap().column();
    window.ui_mut().set_focus(Some(column), &mut list).unwrap();
    let (systems, _) = window.notation().unwrap().arrangement();
    assert!(systems.len() > 1, "a second system follows: {systems:?}");
    let last = bar(&window, u32::try_from(systems[0].end - 1).unwrap());
    let staff = document(&window).tracks()[0].instrument().staves()[0].id();
    window.score_click(ScoreClick {
        hit: Some(ScoreHit {
            object: None,
            cell: BarCell { staff, bar: last },
        }),
        toggle: false,
        extend: false,
    });
    // Enter, the key of *System break*, which also brings the states of the actions up to date.
    key(
        &mut window,
        &mut list,
        NamedKey::Enter,
        Modifiers::default(),
    );
    assert_eq!(reading(&window), "System break added");
    assert_eq!(window.ui().toast_text(), Some("System break added"));
}

#[test]
fn a_move_of_the_selection_is_drawn_when_the_key_goes_down() {
    // Not only at the next event, the key's release (found while writing F2.22h).
    let (mut window, mut list) = four_notes();
    window.layout(WINDOW, &mut list);
    let _ = list.take_damage();
    window.input(
        &InputEvent::Key {
            key: Key::Named(NamedKey::ArrowLeft),
            physical: PhysicalKey::Other,
            state: ButtonState::Pressed,
            repeat: false,
            modifiers: Modifiers::default(),
        },
        &mut list,
    );
    assert!(!list.take_damage().is_empty());
}

// ------------------------------------------------------------------------------------------------
// F2.22f1: dynamics and hairpins (ADR-0066 AB1–AB6)
// ------------------------------------------------------------------------------------------------

/// The dynamics of the first instrument, as the letters a user would type, with their offsets.
fn signs(window: &MainWindow) -> Vec<(Duration, String)> {
    document(window).tracks()[0]
        .instrument()
        .dynamics()
        .iter()
        .map(|d| (d.at().offset, d.mark().text().to_owned()))
        .collect()
}

/// Types `text` in the field that has the focus, as the system's text input gives it, then presses
/// `last`.
fn type_text(window: &mut MainWindow, list: &mut DisplayList, text: &str, last: NamedKey) {
    for letter in text.chars() {
        // A key and the text it gives, as the system sends them.
        type_key(window, list, letter);
        window.input(&InputEvent::Text(letter.to_string()), list);
        window.layout(WINDOW, list);
    }
    key(window, list, last, Modifiers::default());
}

#[test]
fn a_dynamic_is_typed_in_its_dialog() {
    // AB1, AB2, AB4: Primary+D on the selection; what is typed goes on its first note; opened again
    // the dialog holds the sign there, selected, and typing replaces it; Escape and a blank text
    // change nothing; each sign is one undo step.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    assert!(!enabled(&self::window().0, ids.dynamic), "nothing selected");
    select_bar_zero(&mut window, &mut list);
    let selected = window.selection().clone();
    let steps = undo_steps(&window);
    chord_key(&mut window, &mut list, 'd', PRIMARY);
    assert_eq!(window.ui().dialogs().count(), 1);
    type_text(&mut window, &mut list, "mf", NamedKey::Enter);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!(signs(&window), [(Duration::ZERO, "mf".to_owned())]);
    assert_eq!(reading(&window), "Dynamic added");
    assert_eq!(window.selection(), &selected);
    // Enter at once: the same sign, nothing to undo, and the reason on the screen.
    chord_key(&mut window, &mut list, 'd', PRIMARY);
    key(
        &mut window,
        &mut list,
        NamedKey::Enter,
        Modifiers::default(),
    );
    assert_eq!(reading(&window), "It is already there");
    chord_key(&mut window, &mut list, 'd', PRIMARY);
    type_text(&mut window, &mut list, "pp", NamedKey::Escape);
    chord_key(&mut window, &mut list, 'd', PRIMARY);
    type_text(&mut window, &mut list, " ", NamedKey::Enter);
    assert_eq!(undo_steps(&window), steps + 1);
    chord_key(&mut window, &mut list, 'd', PRIMARY);
    type_text(&mut window, &mut list, "dolce", NamedKey::Enter);
    assert_eq!(signs(&window), [(Duration::ZERO, "dolce".to_owned())]);
    assert_eq!(reading(&window), "Dynamic changed");
    assert_eq!(undo_steps(&window), steps + 2);
}

#[test]
fn a_dynamic_from_the_menu_and_on_a_selected_sign() {
    // AB1, AB4: *Add → Dynamics → f*; with the sign itself selected another one takes its place,
    // while a hairpin has nothing to act on; Delete removes it.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    select_bar_zero(&mut window, &mut list);
    add_menu(&mut window, &mut list, &['d', 'f'], ids.dynamic_f);
    assert_eq!(signs(&window), [(Duration::ZERO, "f".to_owned())]);
    let id = document(&window).tracks()[0].instrument().dynamics()[0].id();
    click_object(&mut window, &mut list, id.get());
    assert!(enabled(&window, ids.dynamic_sfz));
    assert!(!enabled(&window, ids.crescendo), "a sign is no music");
    add_menu(&mut window, &mut list, &['d', 'a'], ids.dynamic_sfz);
    assert_eq!(signs(&window), [(Duration::ZERO, "sfz".to_owned())]);
    key(
        &mut window,
        &mut list,
        NamedKey::Delete,
        Modifiers::default(),
    );
    assert_eq!(signs(&window), []);
}

#[test]
fn hairpins_from_their_keys() {
    // AB5, AB6: `<` over the bar; `>` over it is refused aloud and changes nothing; on the hairpin
    // itself it turns it; the word style from the menu.
    use orchestra_core_model::{HairpinKind, HairpinStyle};
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    let shapes = |window: &MainWindow| -> Vec<(HairpinKind, HairpinStyle)> {
        document(window).tracks()[0]
            .instrument()
            .hairpins()
            .iter()
            .map(|h| (h.shape().kind, h.shape().style))
            .collect()
    };
    select_bar_zero(&mut window, &mut list);
    let steps = undo_steps(&window);
    type_key(&mut window, &mut list, '<');
    assert_eq!(
        shapes(&window),
        [(HairpinKind::Crescendo, HairpinStyle::Wedge)]
    );
    assert_eq!(reading(&window), "Hairpin added");
    type_key(&mut window, &mut list, '>');
    assert_eq!(reading(&window), "There is already a hairpin here");
    assert_eq!(undo_steps(&window), steps + 1);
    let id = document(&window).tracks()[0].instrument().hairpins()[0].id();
    click_object(&mut window, &mut list, id.get());
    type_key(&mut window, &mut list, '>');
    assert_eq!(
        shapes(&window),
        [(HairpinKind::Diminuendo, HairpinStyle::Wedge)]
    );
    assert_eq!(reading(&window), "Hairpin changed");
    add_menu(&mut window, &mut list, &['h', 't'], ids.crescendo_text);
    assert_eq!(
        shapes(&window),
        [(HairpinKind::Crescendo, HairpinStyle::Text)]
    );
}

#[test]
fn a_dynamic_in_note_input_goes_on_the_last_note() {
    // AB2: right after a letter the sign goes on the note just written, and input goes on.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'c');
    type_key(&mut window, &mut list, 'd');
    chord_key(&mut window, &mut list, 'd', PRIMARY);
    type_text(&mut window, &mut list, "p", NamedKey::Enter);
    assert_eq!(signs(&window), [(d(1, 4), "p".to_owned())]);
    type_key(&mut window, &mut list, 'e');
    assert_eq!(shown(&window, 0).len(), 4, "C, D, E and a rest");
}

// ------------------------------------------------------------------------------------------------
// F2.22f2: slurs and the spelling of one note (ADR-0066 AB7–AB10)
// ------------------------------------------------------------------------------------------------

/// The slurs of the first instrument: where each starts and ends (offsets in its bars), and its side.
fn slurs(window: &MainWindow) -> Vec<(Duration, Duration, SlurPlacement)> {
    let doc = document(window);
    let at = |event| doc.event(event).unwrap().offset();
    doc.tracks()[0]
        .instrument()
        .slurs()
        .iter()
        .map(|slur| (at(slur.start()), at(slur.end()), slur.placement()))
        .collect()
}

#[test]
fn a_slur_over_the_selection_and_its_side() {
    // AB7: S over the bar, one undo step, said once more when it is there already. AB9: with the
    // slur selected X puts it on the other side from the one drawn, and back; S has no note then.
    use SlurPlacement::{Above, Auto, Below};
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    select_bar_zero(&mut window, &mut list);
    let steps = undo_steps(&window);
    type_key(&mut window, &mut list, 's');
    let (start, end) = (Duration::ZERO, d(3, 4));
    assert_eq!(slurs(&window), [(start, end, Auto)]);
    assert_eq!(reading(&window), "Slur added");
    type_key(&mut window, &mut list, 's');
    assert_eq!(reading(&window), "It is already there");
    assert_eq!(undo_steps(&window), steps + 1);
    let id = document(&window).tracks()[0].instrument().slurs()[0].id();
    let drawn = window.notation().unwrap().slur_above(id).unwrap();
    click_object(&mut window, &mut list, id.get());
    assert!(enabled(&window, ids.flip_stem) && !enabled(&window, ids.slur));
    let (other, name) = if drawn {
        (Below, "Slur below")
    } else {
        (Above, "Slur above")
    };
    type_key(&mut window, &mut list, 'x');
    assert_eq!(slurs(&window), [(start, end, other)]);
    assert_eq!(reading(&window), name);
    assert_eq!(window.notation().unwrap().slur_above(id), Some(!drawn));
    type_key(&mut window, &mut list, 'x');
    assert_eq!(window.notation().unwrap().slur_above(id), Some(drawn));
    assert_eq!(undo_steps(&window), steps + 3);
}

#[test]
fn a_slur_opened_and_closed_in_note_input() {
    // AB8: nothing in the document until S closes it; the notes are their own undo steps.
    let (mut window, mut list) = window();
    for letter in ['n', 'c', 's'] {
        type_key(&mut window, &mut list, letter);
    }
    assert_eq!(reading(&window), "Slur opened");
    let steps = undo_steps(&window);
    for letter in ['d', 'e'] {
        type_key(&mut window, &mut list, letter);
    }
    assert_eq!(slurs(&window), []);
    assert_eq!(undo_steps(&window), steps + 2);
    type_key(&mut window, &mut list, 's');
    assert_eq!(reading(&window), "Slur added");
    let ends: Vec<_> = slurs(&window).iter().map(|s| (s.0, s.1)).collect();
    assert_eq!(ends, [(Duration::ZERO, d(2, 4))]);
    assert_eq!(undo_steps(&window), steps + 3);
    // Opened and given up on the same note.
    type_key(&mut window, &mut list, 's');
    type_key(&mut window, &mut list, 's');
    assert_eq!(reading(&window), "Slur canceled");
    assert_eq!(slurs(&window).len(), 1);
}

#[test]
fn an_open_slur_goes_with_its_note_and_with_note_input() {
    // AB8: undoing its first note, or leaving note input, forgets it: the next S opens another.
    let (mut window, mut list) = window();
    for letter in ['n', 'c', 's'] {
        type_key(&mut window, &mut list, letter);
    }
    chord_key(&mut window, &mut list, 'z', PRIMARY);
    type_key(&mut window, &mut list, 'd');
    type_key(&mut window, &mut list, 's');
    assert_eq!(reading(&window), "Slur opened");
    // Out of note input and in again.
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'n');
    type_key(&mut window, &mut list, 'e');
    type_key(&mut window, &mut list, 's');
    assert_eq!(reading(&window), "Slur opened");
    assert_eq!(slurs(&window), []);
}

#[test]
fn j_goes_through_the_spellings() {
    // AB10: C5 as B♯4, D♭♭5 and C5 again, one undo step each, the new name read.
    let (mut window, mut list) = four_notes();
    let note = document(&window).tracks()[0].instrument().voices()[0].events_at(BarIndex::new(0))
        [0]
    .event()
    .chord()
    .unwrap()
    .notes()
    .next()
    .unwrap()
    .id();
    let first = chord_pitches(&window, 0, 0);
    click_object(&mut window, &mut list, note.get());
    let steps = undo_steps(&window);
    let mut met = Vec::new();
    for _ in 0..3 {
        type_key(&mut window, &mut list, 'j');
        met.push(chord_pitches(&window, 0, 0));
        assert_ne!(met.last(), met.iter().rev().nth(1));
    }
    assert_eq!(
        met.last(),
        Some(&first),
        "three spellings, then the first again"
    );
    assert_eq!(
        reading(&window),
        "C5, quarter note, measure 1, beat 1, Piano, staff 1"
    );
    assert_eq!(undo_steps(&window), steps + 3);
}

// ------------------------------------------------------------------------------------------------
// Bars put in and taken away (F2.22b1, ADR-0066 precisions AH1–AH4)
// ------------------------------------------------------------------------------------------------

/// Primary and Shift: a range extended bar by bar.
const PRIMARY_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..PRIMARY
};

/// How many bars the score has.
fn bars(window: &MainWindow) -> usize {
    document(window).bars().len()
}

/// The words shown at the bottom of the score, if any.
fn toast(window: &MainWindow) -> Option<String> {
    window.ui().toast_text().map(str::to_owned)
}

#[test]
fn insert_puts_a_bar_before_the_selection() {
    // AH1, AH2: Insert, one bar of rests on both staves before the selected one, one undo step;
    // the selection stays on its bar, so a second Insert adds another.
    let plain = Modifiers::default();
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    select_bar_zero(&mut window, &mut list);
    let (before, selected) = (document(&window).clone(), window.selection().clone());
    let steps = undo_steps(&window);
    key(&mut window, &mut list, NamedKey::Insert, plain);
    assert_eq!(bars(&window), 9);
    assert_eq!(undo_steps(&window), steps + 1);
    assert_eq!(shown(&window, 0), ["0 R"]);
    assert_eq!(shown_in(&window, 1, 0), ["0 R"]);
    assert_eq!(shown(&window, 1).len(), 4, "the notes moved on");
    assert_eq!(reading(&window), "Measure added");
    assert_eq!(toast(&window).as_deref(), Some("Measure added"));
    assert_eq!(window.selection(), &selected);
    add_menu(&mut window, &mut list, &['m', 'i'], ids.insert_bar);
    assert_eq!(bars(&window), 10);
    assert_eq!(shown(&window, 2).len(), 4);
    for _ in 0..2 {
        chord_key(&mut window, &mut list, 'z', PRIMARY);
    }
    assert!(document(&window).same_content(&before));
}

#[test]
fn a_bar_is_added_at_the_end_whatever_is_selected() {
    // AH1: Primary+B, with nothing selected too; Insert and Primary+Delete need a selection.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    assert!(!enabled(&window, ids.insert_bar));
    assert!(!enabled(&window, ids.delete_bars));
    assert!(enabled(&window, ids.insert_bars));
    chord_key(&mut window, &mut list, 'b', PRIMARY);
    assert_eq!(bars(&window), 9);
    assert_eq!(shown(&window, 8), ["0 R"]);
    assert!(shown(&window, 7).is_empty(), "the others as they were");
    assert_eq!(toast(&window).as_deref(), Some("Measure added"));
}

#[test]
fn the_dialog_puts_bars_where_it_is_told() {
    // AH1: the number is selected, so typing replaces it; a wrong one keeps the dialog open and
    // is explained; the arrows choose the place; Escape changes nothing.
    let plain = Modifiers::default();
    let (mut window, mut list) = four_notes();
    select_bar_zero(&mut window, &mut list);
    let steps = undo_steps(&window);
    key(&mut window, &mut list, NamedKey::Insert, PRIMARY);
    assert_eq!(window.ui().dialogs().count(), 1);
    key(&mut window, &mut list, NamedKey::Escape, plain);
    assert_eq!((bars(&window), undo_steps(&window)), (8, steps));
    key(&mut window, &mut list, NamedKey::Insert, PRIMARY);
    type_text(&mut window, &mut list, "0", NamedKey::Enter);
    assert_eq!(
        window.ui().dialogs().count(),
        1,
        "0 is not a number of bars"
    );
    let update = window.access_update(true).unwrap();
    assert!(
        update.tree_update().nodes.iter().any(|(_, node)| {
            [node.label(), node.value()].contains(&Some("Type a number from 1 to 999."))
        }),
        "the reason is there to read"
    );
    chord_key(&mut window, &mut list, 'a', PRIMARY);
    // The field, then the list: after the selection.
    type_text(&mut window, &mut list, "3", NamedKey::Tab);
    key(&mut window, &mut list, NamedKey::ArrowDown, plain);
    key(&mut window, &mut list, NamedKey::Enter, plain);
    assert_eq!(window.ui().dialogs().count(), 0);
    assert_eq!((bars(&window), undo_steps(&window)), (11, steps + 1));
    assert_eq!(shown(&window, 0).len(), 4);
    for bar in 1..4 {
        assert_eq!(shown(&window, bar), ["0 R"]);
    }
    assert_eq!(shown(&window, 4).len(), 0);
    assert_eq!(reading(&window), "3 measures added");
    assert_eq!(toast(&window).as_deref(), Some("3 measures added"));
}

#[test]
fn primary_delete_takes_the_selected_bars_away() {
    // AH3: on every staff though one is selected, one undo step, the number said and shown; the bar
    // that comes there is selected on the same staff. Backspace too. Delete alone only empties.
    let (mut window, mut list) = four_notes();
    select_bar_zero(&mut window, &mut list);
    let before = document(&window).clone();
    let (second, third) = (bar(&window, 1), bar(&window, 2));
    let staff = window.selection().range().unwrap().anchor.staff;
    let steps = undo_steps(&window);
    key(&mut window, &mut list, NamedKey::Delete, PRIMARY);
    assert_eq!((bars(&window), undo_steps(&window)), (7, steps + 1));
    assert_eq!(reading(&window), "Measure deleted");
    assert_eq!(toast(&window).as_deref(), Some("Measure deleted"));
    let here = BarCell { staff, bar: second };
    assert_eq!(window.selection().range().unwrap().focus, here);
    // Two bars.
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY_SHIFT);
    assert_eq!(window.selection().range().unwrap().focus.bar, third);
    key(&mut window, &mut list, NamedKey::Backspace, PRIMARY);
    assert_eq!(bars(&window), 5);
    assert_eq!(reading(&window), "2 measures deleted");
    for _ in 0..2 {
        chord_key(&mut window, &mut list, 'z', PRIMARY);
    }
    assert!(document(&window).same_content(&before));
}

#[test]
fn the_last_bars_and_every_bar() {
    // AH3: when the end of the score goes, the last bar left is selected; the only bars of a score
    // are refused with the reason, and nothing changes.
    let (mut window, mut list) = window();
    let ids = window.actions().unwrap();
    let staff = document(&window).tracks()[0].instrument().staves()[0].id();
    let cell = |window: &MainWindow, i| BarCell {
        staff,
        bar: bar(window, i),
    };
    window.score_click(ScoreClick {
        hit: Some(ScoreHit {
            object: None,
            cell: cell(&window, 6),
        }),
        toggle: false,
        extend: false,
    });
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    let last = cell(&window, 7);
    assert_eq!(window.selection().range().unwrap().focus, last);
    key(&mut window, &mut list, NamedKey::Delete, PRIMARY);
    assert_eq!(bars(&window), 7);
    let left = cell(&window, 6);
    assert_eq!(window.selection().range().unwrap().focus, left);
    for _ in 0..6 {
        key(&mut window, &mut list, NamedKey::ArrowLeft, PRIMARY_SHIFT);
    }
    let range = window.selection().range().unwrap();
    assert_eq!((range.anchor, range.focus), (left, cell(&window, 0)));
    assert!(enabled(&window, ids.delete_bars));
    let steps = undo_steps(&window);
    key(&mut window, &mut list, NamedKey::Delete, PRIMARY);
    assert_eq!((bars(&window), undo_steps(&window)), (7, steps));
    assert_eq!(
        toast(&window).as_deref(),
        Some("A score needs at least one measure")
    );
}

#[test]
fn note_input_goes_on_after_its_bar_is_deleted() {
    // AH3: the caret stands in the bar that goes; it moves to the one that comes there, and the next
    // letter is written in it.
    let (mut window, mut list) = window();
    type_key(&mut window, &mut list, 'n');
    let second = bar(&window, 1);
    key(&mut window, &mut list, NamedKey::Delete, PRIMARY);
    assert_eq!(bars(&window), 7);
    assert_eq!(window.note_input().unwrap().bar, second);
    type_key(&mut window, &mut list, 'c');
    assert_eq!(shown(&window, 0)[0], "0 C5 4");
}

#[test]
fn bars_are_refused_inside_a_bar_repeat() {
    // AH4: before a sign, that is after the bar it repeats.
    let (mut window, mut list) = four_notes();
    let ids = window.actions().unwrap();
    select_bar_zero(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    window.run_action(ids.repeat_bar, &mut list);
    window.layout(WINDOW, &mut list);
    let steps = undo_steps(&window);
    key(
        &mut window,
        &mut list,
        NamedKey::Insert,
        Modifiers::default(),
    );
    assert_eq!((bars(&window), undo_steps(&window)), (8, steps));
    assert_eq!(
        toast(&window).as_deref(),
        Some("Measures cannot be inserted inside a measure repeat")
    );
}

/// The bars drawn: those of the systems on the pages, with none waiting to be placed.
fn drawn_bars(window: &MainWindow) -> usize {
    let view = window.notation().unwrap();
    assert_eq!(view.waiting(), 0);
    assert_eq!(view.systems().len(), view.arrangement().0.len());
    view.arrangement()
        .0
        .iter()
        .map(ExactSizeIterator::len)
        .sum()
}

#[test]
fn the_page_still_shows_the_bars_left() {
    // The owner's hand test of F2.22b1: after Primary+Delete the page was blank until an undo.
    let (mut window, mut list) = four_notes();
    select_bar_zero(&mut window, &mut list);
    key(&mut window, &mut list, NamedKey::ArrowRight, PRIMARY);
    for left in [7, 6, 5] {
        key(&mut window, &mut list, NamedKey::Delete, PRIMARY);
        assert_eq!((bars(&window), drawn_bars(&window)), (left, left));
    }
    key(
        &mut window,
        &mut list,
        NamedKey::Insert,
        Modifiers::default(),
    );
    assert_eq!((bars(&window), drawn_bars(&window)), (6, 6));
    chord_key(&mut window, &mut list, 'z', PRIMARY);
    assert_eq!(drawn_bars(&window), 5);
}
