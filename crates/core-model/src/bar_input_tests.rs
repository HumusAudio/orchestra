// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the bars put in and taken away from the window (SCALETTA F2.22b1, ADR-0066 precisions
//! AH1–AH4). The random cases are step 16 of the property test of `step_input_tests`.

use orchestra_core_time::{BarIndex, BarKind, Duration, IrregularBar};

use crate::bar_input::delete_bars_commands;
use crate::bar_repeat::BarRepeatSpan;
use crate::command::Command;
use crate::document::DocumentError;
use crate::editor::CommandError;
use crate::event::BaseValue;
use crate::marks::Clef;
use crate::pitch::{Interval, Step};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{Score, cell, chord, meter, p, score, score_with, show, staff_of, v};
use crate::test_util::d;

/// `bars` bars of 4/4 with a whole note C5 in each, in the first instrument only.
fn notes(bars: u32) -> Score {
    let mut s = score(meter(&[4], 4), usize::try_from(bars).unwrap());
    for bar in 0..bars {
        s.overwrite(
            bar,
            Duration::ZERO,
            chord(v(BaseValue::Whole), p(Step::C, 5)),
        );
    }
    s
}

/// The command that adds `count` bars before bar `at`.
fn add(at: u32, count: u32) -> Command {
    Command::AddBars {
        at: BarIndex::new(at),
        count,
    }
}

/// The range of bars `from` to `to` of the first staff.
fn range(s: &Score, from: u32, to: u32) -> BarRange {
    let at = |bar| BarCell {
        staff: staff_of(s),
        bar: s.bar(bar),
    };
    BarRange {
        anchor: at(from),
        focus: at(to),
    }
}

/// Every new bar has a whole-bar rest on every staff, wherever it goes; the bars around it stay,
/// and one undo takes the bars and their rests away (AH2).
#[test]
fn new_bars_have_rests_on_every_staff() {
    for (at, expected) in [
        (0, ["0 R", "0 R", "0 C5 1", "0 C5 1"]),
        (1, ["0 C5 1", "0 R", "0 R", "0 C5 1"]),
        (2, ["0 C5 1", "0 C5 1", "0 R", "0 R"]),
    ] {
        let mut s = notes(2);
        let before = s.doc().clone();
        s.run(&add(at, 2));
        assert_eq!(s.doc().bars().len(), 4);
        for (bar, shown) in (0..).zip(expected) {
            assert_eq!(show(s.doc(), s.voice, s.bar(bar)), cell(&[shown]), "{at}");
        }
        // The other instrument, never written, has them in the new bars alone.
        for bar in at..at + 2 {
            assert_eq!(show(s.doc(), s.other, s.bar(bar)), cell(&["0 R"]), "{at}");
        }
        s.editor.undo().unwrap().unwrap();
        assert!(s.doc().same_content(&before));
    }
}

/// Bars put before a pickup are whole ones, and no bars at all change nothing.
#[test]
fn bars_before_a_pickup_are_whole() {
    let mut s = score_with(
        meter(&[4], 4),
        Some(IrregularBar {
            length: d(1, 4),
            kind: BarKind::AlignEnd,
        }),
        2,
        0,
        Interval::new(0, orchestra_core_time::Rational::ZERO),
        Clef::TREBLE,
    );
    let changes = s.editor.execute(&add(0, 0)).unwrap();
    assert!(changes.is_empty());
    s.run(&add(0, 1));
    assert_eq!(show(s.doc(), s.voice, s.bar(0)), cell(&["0 R"]));
    let length = |bar| s.doc().meter_map().bar_length(BarIndex::new(bar)).unwrap();
    assert_eq!((length(0), length(1)), (d(1, 1), d(1, 4)));
    // One time signature, not a second one on the old first bar.
    assert_eq!(s.doc().meter_map().meter_changes().len(), 1);
}

/// Inside a bar repeat (its source included) the bars are refused with a reason of their own;
/// before the source and after the sign they go in (AH4).
#[test]
fn bars_inside_a_bar_repeat_are_refused() {
    let mut s = notes(4);
    // The sign on bar 2 repeats bar 1.
    let sign = Command::RepeatBars {
        range: range(&s, 2, 2),
        span: BarRepeatSpan::One,
    };
    s.run(&sign);
    let before = s.doc().clone();
    let error = s.editor.execute(&add(2, 1)).unwrap_err();
    assert!(
        matches!(
            error,
            CommandError::Document(DocumentError::InsertInBarRepeat(_))
        ),
        "{error:?}"
    );
    assert!(s.doc().same_content(&before));
    s.run(&add(3, 1));
    s.run(&add(1, 1));
    assert_eq!(s.doc().bars().len(), 6);
}

/// More bars than a score may have are refused before anything is made.
#[test]
fn too_many_bars_are_refused() {
    let mut s = notes(1);
    let error = s.editor.execute(&add(1, u32::MAX)).unwrap_err();
    assert_eq!(error, CommandError::Document(DocumentError::TooManyBars));
}

/// The bars a selection names: a range's, whichever end came first; those of the selected events,
/// from the first to the last; none without a selection.
#[test]
fn the_span_of_a_selection() {
    let s = notes(4);
    let span = |selection: &Selection| {
        selection
            .bar_span(s.doc())
            .map(|(first, last)| (first.get(), last.get()))
    };
    assert_eq!(span(&Selection::default()), None);
    assert_eq!(span(&Selection::Range(range(&s, 2, 1))), Some((1, 2)));
    let events = [3, 1].map(|bar| Selected::Event(s.event_at(bar, Duration::ZERO)));
    assert_eq!(span(&Selection::Objects(events.to_vec())), Some((1, 3)));
}

/// Deleting takes the bars that hold something selected, on every staff, and not those between
/// them; one undo step each time here, since each command runs alone. All of them: refused (AH3).
#[test]
fn the_bars_of_the_selection_are_deleted() {
    let mut s = notes(5);
    assert_eq!(delete_bars_commands(s.doc(), &Selection::None), []);
    let ids = s.doc().bars().ids().to_vec();
    // Bars 4, 1 and 0, one of them twice: two runs, the last first.
    let picked = [4, 1, 0, 1].map(|bar| Selected::Event(s.event_at(bar, Duration::ZERO)));
    let commands = delete_bars_commands(s.doc(), &Selection::Objects(picked.to_vec()));
    let delete = |at, count| Command::DeleteBars {
        at: BarIndex::new(at),
        count,
    };
    assert_eq!(commands, [delete(4, 1), delete(0, 2)]);
    for command in &commands {
        s.run(command);
    }
    assert_eq!(s.doc().bars().ids(), &ids[2..4]);
    // A range of every bar left.
    let all = delete_bars_commands(s.doc(), &Selection::Range(range(&s, 1, 0)));
    assert_eq!(all, [delete(0, 2)]);
    let error = s.editor.execute(&all[0]).unwrap_err();
    assert_eq!(error, CommandError::Document(DocumentError::NoBarsLeft));
}
