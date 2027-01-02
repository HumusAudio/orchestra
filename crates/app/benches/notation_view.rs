// SPDX-License-Identifier: GPL-3.0-or-later

//! Instruction-count benchmark of the notation view's hot paths (ADR-0061 NV8, SCALETTA
//! F2.21a2).
//!
//! # The cases
//! - `open`: a project's document becomes the window's ([`MainWindow::open_document`]) and the
//!   window is laid out and recorded: the engraving of every cell and column and the breaking
//!   (S1–S3), an estimate of every system's height, one widget per page and system, then only
//!   the systems in sight and a margin around it placed (S4) and recorded (F2.21b, ADR-0056 EG6;
//!   before F2.21b every system was placed here).
//! - `idle_work`: one wake-up of the window right after the opening, while systems wait: one call
//!   of the notation view's idle work (F2.21b L4, `IDLE_BUDGET` cells placed, the pages stacked
//!   again, the widgets refreshed). Its share of a frame while the window catches up.
//! - `scroll_step`: one notch of the wheel over the score at 100 %, every system already placed
//!   (the idle work over): the scroll area arranges its content again and the systems in view
//!   are recorded again (ADR-0045 WF1, option A; NV5).
//! - `zoom_step`: one step of *Zoom in* (100 → 110 %) with the viewport's centre kept still, then
//!   the layout: every page and system measured and arranged again, the systems in view recorded
//!   at the new size (NV3).
//! - `click_note` (F2.21c2a, ADR-0063): a click (press and release) on a notehead of the first
//!   system, every system placed, then the layout: the hit test over that system's items
//!   (`hit::hit`), the selection changed, what is drawn as selected derived again, the systems in
//!   sight recorded again in two passes (ink and selected ink), the accessibility texts.
//! - `select_range` (F2.21c2a): a range of two bars on every staff selected (a click on a bar,
//!   then Shift on another), then the layout: the systems in sight recorded again with the tint.
//! - `arrow_step` (F2.21c2b1, ADR-0064): one press of → in the focused score, the first event of
//!   the first staff already selected: the key through the column, the move in the document
//!   (`Selection::navigate`), what is drawn as selected derived again, the systems in sight
//!   recorded again, the view asked to keep the selection in sight, the layout.
//! - `note_entry` (F2.22a2a, ADR-0066): one letter typed in note input, the caret on the first
//!   event of the first staff (a press of →, then N, outside the measured region): the key through
//!   the notation view's context to its action, the pitch of the letter, the overwrite
//!   (`Command::Overwrite`, one transaction with the rests it writes), the incremental re-layout,
//!   the entered event selected and read, the caret moved and drawn, the systems in sight
//!   recorded again, the layout. The whole path of one keystroke of step input.
//! - `pitch_step` (F2.22a2b, ADR-0066 SI4): one press of ↑ in the focused score, the first event
//!   of the first staff selected (a chord, after a press of → outside the measured region): the
//!   key through the column, the selection's notes, the shift (`Command::ShiftPitch`, the spelling
//!   by the key), the incremental re-layout, the selection read again with the new pitch, the
//!   systems in sight recorded again, the layout.
//! - `delete_step` (F2.22c1, ADR-0066 precision L1): one press of Delete on the selected first
//!   chord of the first staff: the chord deleted and a rest of its value entered in its place (one
//!   transaction), the incremental re-layout, the rest selected and read, the layout.
//! - `duration_step` (F2.22c1, precision L2): one press of 6 (a half note) on the same chord out
//!   of note input: `Command::ChangeDuration` (what it now covers overwritten, the rests after it),
//!   the re-layout, the selection read again, the layout.
//! - `voice_entry` (F2.22c2a, ADR-0066 precisions M1–M4): the first letter typed in the first voice
//!   the first staff does not have yet (voice 2 or 3: the reference scores give a staff one or
//!   two voices), chosen with Primary+Alt and its digit outside the measured region (the choice
//!   alone changes nothing): the voice created in the same transaction as the overwrite, the rests before and
//!   after the note, the incremental re-layout of a cell now holding two voices, the caret moved
//!   into the new voice and drawn with its number, the layout.
//! - `stem_flip` (F2.22c2b, ADR-0066 M10, ADR-0067; owner's choice N6): one press of X on the
//!   selected first chord of the first staff, out of note input: the engraver asked which
//!   direction is drawn (one cell computed again), one `Command::SetStem` in a transaction (the
//!   choice, the editor's clearing step, the local check), the incremental re-layout of the
//!   chord's cell, the sentence said, the layout.
//! - `tuplet_step` (F2.22c2c2, ADR-0066 M11, precision P4): one press of Primary+3 in note input,
//!   the caret on the first event of the first staff with a quarter as the duration: a triplet of
//!   quarters written at the caret (`Command::OverwriteTuplet`: what it covers overwritten, the
//!   tuplet, its three rests, the rests after it), the incremental re-layout of the cell, the
//!   first rest selected and read, the caret moved onto it and drawn, the layout.
//! - `clear_tuplet_step` (F2.22c2c2, precisions P7, T6): one press of Delete on the first rest of
//!   that triplet, out of note input: the question whether the tuplet holds only rests, the
//!   tuplet made plain rests (`Command::ClearTuplet`), the re-layout, the rest now there selected
//!   and read, the layout.
//!
//! - `move_voice_step` (F2.22d1, ADR-0066 M7): one press of Primary+Alt+3 on the selected first
//!   chord of the first staff, out of note input: the units found, voice 3 created (the
//!   heavy score has two voices there already, so voice 2 would only be refused), the chord
//!   moved with rests around it and a rest left behind (`Command::MoveToVoice`), the re-layout of
//!   the cell, the sentence said, the layout.
//! - `clear_range_step` (F2.22d1, precision U5): one press of Delete on the range of `select_range`
//!   (two bars on every staff): the music and the dynamics deleted, whole-bar rests written
//!   (`Command::ClearBars`), the re-layout of those cells, the layout.
//! - `break_step` (F2.22d1, precision U7): one press of Enter on the selected first chord: a system
//!   break after the first bar (`Command::SetBreak`), the lines broken again from there, the
//!   systems in sight placed and recorded, the layout.
//! - `ottava_step` (F2.22d2a, precisions V3–V4): *8va alta* chosen in the open Add menu over the
//!   range of `select_range`: a line on every staff and every note under it an octave higher, all
//!   in one transaction, the re-layout of those cells, the menu closed, the layout.
//! - `plain_values_step` (F2.22d2a, precision V8): *Turn into normal notes* chosen in the open Add
//!   menu on the triplet of `clear_tuplet_step` (`Command::PlainValues`), the re-layout of the
//!   cell, the menu closed, the layout.
//! - `key_step` (F2.22d2b, precisions Q2–Q3): Enter in the *Key signature…* dialog opened on the
//!   first bar, one sharp more chosen: the initial key changed, so **every bar** up to the next key
//!   change is engraved again, on every staff; the systems in sight placed and recorded, the
//!   dialog closed. The heaviest edit of all: it is measured against the budget below.
//! - `respell_step` (F2.22d2b, precision Q6): *Respell by key signature* over the range of
//!   `select_range`, each note looked at and those foreign to the key respelled, the re-layout of
//!   those cells, the layout.
//! - `repeat_bar_step` (F2.22d3, precisions R3–R5): *Repeat previous measure* over the bars of
//!   `select_range` (`Command::RepeatBars`): their music gone on every staff, a sign in each cell,
//!   the re-layout of those cells, the layout.
//! - `repeat_two_bars_step` (F2.22g, ADR-0066 AG2–AG7): *Repeat previous two measures* over the third and
//!   fourth bars on every staff: as above, plus the systems broken again so that no pair is cut.
//! - `paste_step` (F2C.01b, ADR-0070 CP2–CP4): *Paste* of four chords and rests over the start of the
//!   second bar of the first staff: what they cover overwritten, their signs, the rests after
//!   them (`Command::Paste`), the re-layout of the cells, the pasted music selected and read, the
//!   layout.
//! - `repeat_selection_step` (F2C.01b, ADR-0070 CP6, AO4): *Repeat selection* on the range of
//!   `select_range` (two bars on every staff): the range copied with its signs and pasted over the
//!   two bars after it, the re-layout of those cells, the copy selected, the layout.
//! - `insert_bar_step` (F2.22b1, ADR-0066 AH2): Insert before the range of `select_range`, near the
//!   start: a bar with a whole-bar rest on every staff, every bar after it one place on, the
//!   systems broken again, those in sight placed, the message shown, the layout.
//! - `delete_bars_step` (F2.22b1, AH3): Primary+Delete on the same range: its bars gone on every staff
//!   with all that was in them, the rest as above.
//! - `meter_step` (F2.22b2, ADR-0066 AH5–AH8): 3/4 typed in the *Time signature…* dialog opened on the
//!   same range, near the start, and Enter: the music of every voice up to the next meter change
//!   written again in the new bars, those bars engraved, the layout. With `key_step` the heaviest:
//!   the whole score changes.
//! - `dynamic_step` (F2.22f1, precisions AB2–AB4): *mf* over the range of `select_range`: a sign for
//!   each instrument in one transaction, their rows engraved again, the layout.
//! - `hairpin_step` (F2.22f1, precision AB5): `<` over the same range.
//! - `slur_step` (F2.22f2, ADR-0066 precision AB7): S over the range of `select_range`: a slur for
//!   each voice in one transaction, their rows engraved again, the layout.
//! - `spelling_step` (F2.22f2, precision AB10): J on every note of the same range.
//! - `refusal_step` (F2.22h, ADR-0066 W1–W3): *Repeat previous measure* in the first bar, refused: the
//!   reason said and shown at the bottom of the score, the layout.
//!
//! # Budget
//! CLAUDE.md §5: from input to frame ≤ 50 ms, scrolling at 60 fps with the GPU and ≥ 30 fps with
//! the software renderer, measured on the reference laptop in F2.23 (about 1.5 instructions per
//! nanosecond: 16 ms ≈ 24 M instructions for a frame at 60 fps). These numbers are the view's
//! share of a frame, without the drawing of the pixels (the renderer's, measured apart).
//!
//! # The scores
//! The normal and heavy plain scores of `orchestra-test-scores` (ADR-0031) in a window of
//! 1280 × 800 logical pixels. One operation per run (millions of instructions need no batch,
//! ADR-0017 §4); the window is prepared outside the measured region and returned, so dropping it
//! is not measured.

#![expect(
    missing_docs,
    clippy::unwrap_used,
    unused_qualifications,
    reason = "items generated by Gungraun's macros have no docs and use qualified paths; our own \
              items are documented with plain comments because the macro rejects #[doc]; a \
              failed unwrap in a benchmark's setup is a broken benchmark"
)]

use std::hint::black_box;
use std::time::Instant;

use gungraun::prelude::*;
use orchestra_app::{MainWindow, ScoreClick, ZoomRequest};
use orchestra_core_model::Document;
use orchestra_test_scores::Size;
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, NamedKey, Point, PointerButton, WheelDelta, WindowApp,
};

// The prepared windows and the keys, shared with the `timings` example (F2.23a).
mod steps;
use steps::{
    WINDOW, character, named, opened, primary_alt_three, primary_three, right, to_bars, to_click,
    to_entry, to_instruments, to_key, to_marks, to_meter, to_move_voice, to_open, to_ottava,
    to_paste, to_pitched, to_plain_values, to_range, to_refusal, to_repeat_bar,
    to_repeat_selection, to_repeat_two_bars, to_respell, to_selected_range, to_slurs, to_step,
    to_tuplet_of_rests, to_voice_entry, up, waiting,
};

#[library_benchmark]
#[bench::normal(to_open(Size::Normal))]
#[bench::heavy(to_open(Size::Heavy))]
fn open(input: (MainWindow, DisplayList, Document)) -> (MainWindow, DisplayList) {
    let (mut window, mut list, document) = input;
    window.open_document(black_box(document), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(waiting(Size::Normal))]
#[bench::heavy(waiting(Size::Heavy))]
fn idle_work(input: (MainWindow, DisplayList, Instant)) -> (MainWindow, DisplayList) {
    let (mut window, mut list, at) = input;
    window.advance(black_box(at), &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(opened(Size::Normal))]
#[bench::heavy(opened(Size::Heavy))]
fn scroll_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(
        black_box(&InputEvent::Wheel {
            delta: WheelDelta::Lines { x: 0.0, y: -1.0 },
        }),
        &mut list,
    );
    (window, list)
}

#[library_benchmark]
#[bench::normal(opened(Size::Normal))]
#[bench::heavy(opened(Size::Heavy))]
fn zoom_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.zoom(black_box(ZoomRequest {
        steps: 1,
        anchor: None,
    }));
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_step(Size::Normal))]
#[bench::heavy(to_step(Size::Heavy))]
fn arrow_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&right()), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_entry(Size::Normal))]
#[bench::heavy(to_entry(Size::Heavy))]
fn note_entry(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('c')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_pitched(Size::Normal))]
#[bench::heavy(to_pitched(Size::Heavy))]
fn pitch_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&up()), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_click(Size::Normal))]
#[bench::heavy(to_click(Size::Heavy))]
fn click_note(input: (MainWindow, DisplayList, Point)) -> (MainWindow, DisplayList) {
    let (mut window, mut list, at) = input;
    for state in [ButtonState::Pressed, ButtonState::Released] {
        window.input(
            black_box(&InputEvent::PointerButton {
                button: PointerButton::Left,
                state,
                position: at,
                clicks: 1,
            }),
            &mut list,
        );
    }
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_range(Size::Normal))]
#[bench::heavy(to_range(Size::Heavy))]
fn select_range(input: (MainWindow, DisplayList, [ScoreClick; 2])) -> (MainWindow, DisplayList) {
    let (mut window, mut list, clicks) = input;
    for click in clicks {
        window.score_click(black_box(click));
    }
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_pitched(Size::Normal))]
#[bench::heavy(to_pitched(Size::Heavy))]
fn delete_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Delete)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_voice_entry(Size::Normal))]
#[bench::heavy(to_voice_entry(Size::Heavy))]
fn voice_entry(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('c')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_pitched(Size::Normal))]
#[bench::heavy(to_pitched(Size::Heavy))]
fn stem_flip(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('x')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_pitched(Size::Normal))]
#[bench::heavy(to_pitched(Size::Heavy))]
fn duration_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('6')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_entry(Size::Normal))]
#[bench::heavy(to_entry(Size::Heavy))]
fn tuplet_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&primary_three()), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_tuplet_of_rests(Size::Normal))]
#[bench::heavy(to_tuplet_of_rests(Size::Heavy))]
fn clear_tuplet_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Delete)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_move_voice(Size::Normal))]
#[bench::heavy(to_move_voice(Size::Heavy))]
fn move_voice_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&primary_alt_three()), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_selected_range(Size::Normal))]
#[bench::heavy(to_selected_range(Size::Heavy))]
fn clear_range_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Delete)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_pitched(Size::Normal))]
#[bench::heavy(to_pitched(Size::Heavy))]
fn break_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Enter)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_ottava(Size::Normal))]
#[bench::heavy(to_ottava(Size::Heavy))]
fn ottava_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('a')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_marks(Size::Normal))]
#[bench::heavy(to_marks(Size::Heavy))]
fn dynamic_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    let ids = window.actions().unwrap();
    window.run_action(black_box(ids.dynamic_mf), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_marks(Size::Normal))]
#[bench::heavy(to_marks(Size::Heavy))]
fn hairpin_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('<')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_slurs(Size::Normal))]
#[bench::heavy(to_slurs(Size::Heavy))]
fn slur_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('s')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_slurs(Size::Normal))]
#[bench::heavy(to_slurs(Size::Heavy))]
fn spelling_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('j')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_plain_values(Size::Normal))]
#[bench::heavy(to_plain_values(Size::Heavy))]
fn plain_values_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&character('r')), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_key(Size::Normal))]
#[bench::heavy(to_key(Size::Heavy))]
fn key_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Enter)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_respell(Size::Normal))]
#[bench::heavy(to_respell(Size::Heavy))]
fn respell_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(black_box(window.actions().unwrap().respell), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_repeat_bar(Size::Normal))]
#[bench::heavy(to_repeat_bar(Size::Heavy))]
fn repeat_bar_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(black_box(window.actions().unwrap().repeat_bar), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_repeat_two_bars(Size::Normal))]
#[bench::heavy(to_repeat_two_bars(Size::Heavy))]
fn repeat_two_bars_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(
        black_box(window.actions().unwrap().repeat_two_bars),
        &mut list,
    );
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_paste(Size::Normal))]
#[bench::heavy(to_paste(Size::Heavy))]
fn paste_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(black_box(window.actions().unwrap().paste), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_repeat_selection(Size::Normal))]
#[bench::heavy(to_repeat_selection(Size::Heavy))]
fn repeat_selection_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(
        black_box(window.actions().unwrap().repeat_selection),
        &mut list,
    );
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_bars(Size::Normal, |ids| ids.insert_bar, true))]
#[bench::heavy(to_bars(Size::Heavy, |ids| ids.insert_bar, true))]
fn insert_bar_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(black_box(window.actions().unwrap().insert_bar), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_bars(Size::Normal, |ids| ids.delete_bars, false))]
#[bench::heavy(to_bars(Size::Heavy, |ids| ids.delete_bars, false))]
fn delete_bars_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(black_box(window.actions().unwrap().delete_bars), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_meter(Size::Normal))]
#[bench::heavy(to_meter(Size::Heavy))]
fn meter_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Enter)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_instruments(Size::Normal))]
#[bench::heavy(to_instruments(Size::Heavy))]
fn instruments_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.input(black_box(&named(NamedKey::Enter)), &mut list);
    window.layout(WINDOW, &mut list);
    (window, list)
}

#[library_benchmark]
#[bench::normal(to_refusal(Size::Normal))]
#[bench::heavy(to_refusal(Size::Heavy))]
fn refusal_step(input: (MainWindow, DisplayList)) -> (MainWindow, DisplayList) {
    let (mut window, mut list) = input;
    window.run_action(black_box(window.actions().unwrap().repeat_bar), &mut list);
    window.layout(WINDOW, &mut list);
    assert!(window.ui().toast_text().is_some());
    (window, list)
}

library_benchmark_group!(
    name = notation_view,
    benchmarks = [
        open,
        idle_work,
        scroll_step,
        zoom_step,
        click_note,
        select_range,
        arrow_step,
        note_entry,
        pitch_step,
        delete_step,
        duration_step,
        voice_entry,
        stem_flip,
        tuplet_step,
        clear_tuplet_step,
        move_voice_step,
        clear_range_step,
        break_step,
        ottava_step,
        plain_values_step,
        dynamic_step,
        hairpin_step,
        slur_step,
        spelling_step,
        key_step,
        respell_step,
        repeat_bar_step,
        repeat_two_bars_step,
        paste_step,
        repeat_selection_step,
        insert_bar_step,
        delete_bars_step,
        meter_step,
        instruments_step,
        refusal_step
    ]
);

main!(library_benchmark_groups = notation_view);
