// SPDX-License-Identifier: GPL-3.0-or-later

//! The scenes of the guides' chapter *Your first piece* (SCALETTA F2.24a, AL3): four bars for
//! piano, written from an empty project with the keys the chapter tells the reader to press.
//!
//! # Why the piece is typed
//! The chapter is a list of instructions, and instructions go wrong in silence when the program
//! changes. Here every key of the chapter goes through the real window, one stage after the other,
//! and the tests at the end check the music each stage leaves: if a key does something else one day,
//! a test fails before a reader finds out.
//!
//! # The one difference from the chapter
//! Where the chapter says "click the first note", these scenes get there with the keyboard
//! (Primary+Home, Primary+→, Alt+↑ and ↓): a click needs the place of a note on the screen, and the
//! selection it leaves is the same.

use orchestra_core_model::InstrumentKind;
use orchestra_ui::{DisplayList, Key, Modifiers, NamedKey, Rect};

use super::{SceneContext, finish_typed, new_project_window, type_keys};
use crate::MainWindow;

/// No modifier.
const PLAIN: Modifiers = Modifiers {
    primary: false,
    secondary: false,
    alt: false,
    shift: false,
};

/// *Primary* alone: Ctrl, or ⌘ on macOS.
const PRIMARY: Modifiers = Modifiers {
    primary: true,
    ..PLAIN
};

/// Alt alone (⌥ on macOS).
const ALT: Modifiers = Modifiers { alt: true, ..PLAIN };

/// Shift alone: the selection one note longer, with the arrows.
const SHIFT: Modifiers = Modifiers {
    shift: true,
    ..PLAIN
};

/// Primary and Shift: a range one bar longer, with the arrows.
const PRIMARY_SHIFT: Modifiers = Modifiers {
    shift: true,
    ..PRIMARY
};

/// Primary and Alt: a voice, with a digit.
const PRIMARY_ALT: Modifiers = Modifiers {
    alt: true,
    ..PRIMARY
};

/// The melody, in note input from the first bar: four quarters; a triplet and a half note; four
/// quarters; a whole note.
const MELODY: &[(char, Modifiers)] = &[
    ('n', PLAIN),
    ('g', PLAIN),
    ('c', PLAIN),
    ('d', PLAIN),
    ('e', PLAIN),
    ('3', PRIMARY),
    ('f', PLAIN),
    ('e', PLAIN),
    ('d', PLAIN),
    ('6', PLAIN),
    ('c', PLAIN),
    ('5', PLAIN),
    ('a', PLAIN),
    ('b', PLAIN),
    ('c', PLAIN),
    ('d', PLAIN),
    ('7', PLAIN),
    ('c', PLAIN),
    ('\u{1b}', PLAIN),
];

/// The second voice under the last two bars of the melody: the first note of the third bar selected,
/// then two half notes and a whole note, the first an octave lower than it comes out.
const SECOND_VOICE: &[(char, Modifiers)] = &[
    ('↖', PRIMARY),
    ('→', PRIMARY),
    ('→', PRIMARY),
    ('n', PLAIN),
    ('2', PRIMARY_ALT),
    ('6', PLAIN),
    ('f', PLAIN),
    ('↓', PRIMARY),
    ('g', PLAIN),
    ('7', PLAIN),
    ('e', PLAIN),
    ('\u{1b}', PLAIN),
];

/// The left hand: the first bar of the lower staff selected, then a whole note tied to another, two
/// half notes and a whole note, the last an octave lower than it comes out.
const LEFT_HAND: &[(char, Modifiers)] = &[
    // Twice: from the whole chord to its note, then to the staff below.
    ('↖', PRIMARY),
    ('↓', ALT),
    ('↓', ALT),
    ('n', PLAIN),
    ('7', PLAIN),
    ('c', PLAIN),
    ('+', PLAIN),
    ('6', PLAIN),
    ('f', PLAIN),
    ('g', PLAIN),
    ('7', PLAIN),
    ('c', PLAIN),
    ('↓', PRIMARY),
    ('\u{1b}', PLAIN),
];

/// The expression: a slur over the first two bars, *mf* on the first note, a crescendo over the third
/// bar's melody and *f* on its last note; then nothing selected.
const EXPRESSION: &[(char, Modifiers)] = &[
    // The first note of the upper staff (from the chord to its note, then up), then a range of its
    // first two bars.
    ('↖', PRIMARY),
    ('↑', ALT),
    ('↑', ALT),
    ('→', PRIMARY_SHIFT),
    ('s', PLAIN),
    ('↖', PRIMARY),
    ('d', PRIMARY),
    ('m', PLAIN),
    ('f', PLAIN),
    ('\n', PLAIN),
    // The third bar's first note, then the other three.
    ('→', PRIMARY),
    ('→', PRIMARY),
    ('→', SHIFT),
    ('→', SHIFT),
    ('→', SHIFT),
    ('<', PLAIN),
    ('→', PRIMARY),
    ('d', PRIMARY),
    ('f', PLAIN),
    ('\n', PLAIN),
    ('\u{1b}', PLAIN),
];

/// A new project with a piano, then the keys of `stages` in turn.
fn piece(
    bounds: Rect,
    list: &mut DisplayList,
    context: &SceneContext,
    stages: &[&[(char, Modifiers)]],
) -> MainWindow {
    // I, down the list to the piano, the space bar to add it, Enter for *OK*.
    let piano = InstrumentKind::ALL
        .iter()
        .position(|kind| *kind == InstrumentKind::Piano)
        .unwrap_or(0);
    let mut keys = vec![Key::Character("i".to_owned())];
    keys.extend(std::iter::repeat_n(Key::Named(NamedKey::ArrowDown), piano));
    keys.extend([Key::Named(NamedKey::Space), Key::Named(NamedKey::Enter)]);
    let mut window = new_project_window(bounds, list, context, &keys);
    for stage in stages {
        type_keys(&mut window, bounds, list, stage);
    }
    window
}

/// The melody written (the chapter's *The melody*).
pub(super) fn record_melody(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut window = piece(bounds, list, context, &[MELODY]);
    finish_typed(&mut window, bounds, list);
}

/// The second voice and the left hand added (the chapter's *The left hand*).
pub(super) fn record_two_hands(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut window = piece(bounds, list, context, &[MELODY, SECOND_VOICE, LEFT_HAND]);
    finish_typed(&mut window, bounds, list);
}

/// The piece finished (the chapter's *Slurs and dynamics*).
pub(super) fn record_finished(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let stages = [MELODY, SECOND_VOICE, LEFT_HAND, EXPRESSION];
    let mut window = piece(bounds, list, context, &stages);
    finish_typed(&mut window, bounds, list);
}

#[cfg(test)]
mod tests {
    use orchestra_core_model::{Document, EventBody, Selection, Tie};
    use orchestra_core_time::BarIndex;

    use super::*;

    /// The size of the scenes, logical pixels.
    const BOUNDS: Rect = Rect::new(0.0, 0.0, 960.0, 250.0);

    /// The open project's document.
    fn document(window: &MainWindow) -> &Document {
        window.project().unwrap().project().editor().document()
    }

    /// The events of voice `v` in every bar: a note as its name and octave (`G4`), with `~` when tied
    /// to the next; a rest as `r`.
    fn shown(doc: &Document, v: usize) -> Vec<String> {
        let voice = &doc.tracks()[0].instrument().voices()[v];
        (0..u32::try_from(doc.bars().len()).unwrap())
            .map(|bar| {
                voice
                    .events_at(BarIndex::new(bar))
                    .iter()
                    .map(|placed| match placed.event().body() {
                        EventBody::Chord(chord) => {
                            let note = chord.notes().next().unwrap();
                            let pitch = note.pitch();
                            let tied = matches!(note.tie(), Tie::To(_));
                            format!(
                                "{:?}{}{}",
                                pitch.step(),
                                pitch.octave(),
                                if tied { "~" } else { "" }
                            )
                        }
                        EventBody::Rest(_) => "r".to_owned(),
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .collect()
    }

    /// The keys of the chapter write the music the chapter says: if this fails, either the program
    /// has changed and the chapter must follow, or a command is broken.
    #[test]
    fn the_keys_of_the_chapter_write_its_piece() {
        let context = SceneContext::new().unwrap();
        let mut list = DisplayList::new();
        let stages = [MELODY, SECOND_VOICE, LEFT_HAND, EXPRESSION];
        let window = piece(BOUNDS, &mut list, &context, &stages);
        let doc = document(&window);
        assert_eq!(
            shown(doc, 0),
            ["G4 C5 D5 E5", "F5 E5 D5 C5", "A4 B4 C5 D5", "C5"]
        );
        assert_eq!(shown(doc, 1), ["C3~", "C3", "F3 G3", "C3"]);
        assert_eq!(shown(doc, 2), ["", "", "F4 G4", "E4"]);
        let instrument = doc.tracks()[0].instrument();
        assert_eq!(instrument.slurs().len(), 1);
        assert_eq!(instrument.dynamics().len(), 2);
        assert_eq!(instrument.hairpins().len(), 1);
        assert_eq!(*window.selection(), Selection::default());
    }

    /// The chapter's *Undo*: taking every step back leaves the empty score, putting every step again
    /// gives the same piece.
    #[test]
    fn the_piece_is_undone_and_redone() {
        let context = SceneContext::new().unwrap();
        let mut list = DisplayList::new();
        let stages = [MELODY, SECOND_VOICE, LEFT_HAND, EXPRESSION];
        let mut window = piece(BOUNDS, &mut list, &context, &stages);
        let finished = document(&window).clone();
        let redo = Modifiers {
            shift: true,
            ..PRIMARY
        };
        // More presses than steps: the ones left over do nothing.
        type_keys(&mut window, BOUNDS, &mut list, &[('z', PRIMARY); 80]);
        assert_eq!(document(&window).tracks().len(), 0);
        type_keys(&mut window, BOUNDS, &mut list, &[('z', redo); 80]);
        // The same music: the revision number goes on counting.
        assert!(document(&window).same_content(&finished));
    }
}
