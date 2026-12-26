// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the bar repeats put and taken away from the window (SCALETTA F2.22d3, ADR-0066
//! precisions R3–R9). The random cases are step 13 of the property test of
//! `step_input_tests`.

use orchestra_core_time::{BarIndex, Duration, MeterChange};

use crate::bar_repeat::BarRepeatSpan;
use crate::command::Command;
use crate::document::DocumentError;
use crate::editor::CommandError;
use crate::event::BaseValue;
use crate::navigate::{Direction, Move};
use crate::pitch::Step;
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{Score, cell, chord, meter, p, score, show, staff_of, v};
use crate::validate::Violation;
use crate::{MarkSpec, MeterMode};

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

/// Six bars of 4/4, a whole note C D E F G A in each.
fn six_bars() -> Score {
    let mut s = score(meter(&[4], 4), 6);
    let steps = [Step::C, Step::D, Step::E, Step::F, Step::G, Step::A];
    for (bar, step) in (0..).zip(steps) {
        s.overwrite(bar, Duration::ZERO, chord(v(BaseValue::Whole), p(step, 4)));
    }
    s
}

/// The runs of signs, as (first bar, count), after checking the whole document.
fn runs(s: &Score) -> Vec<(u32, u32)> {
    let doc = s.doc();
    doc.validate().unwrap();
    doc.instruments()
        .flat_map(crate::Instrument::bar_repeats)
        .map(|r| (doc.bars().index_of(r.first()).unwrap().get(), r.count()))
        .collect()
}

/// The bar whose music each bar plays, for the bars under a sign.
fn sources(s: &Score) -> Vec<Option<u32>> {
    let doc = s.doc();
    (0..6)
        .map(|i| {
            let source = doc.repeated_bar(staff_of(s), BarIndex::new(i))?;
            Some(doc.bars().index_of(source).unwrap().get())
        })
        .collect()
}

/// The refusal of `command`, which must change nothing.
fn refused(s: &mut Score, command: &Command) -> DocumentError {
    let before = s.doc().clone();
    let error = s.editor.execute(command).unwrap_err();
    assert!(s.doc().same_content(&before));
    match error {
        CommandError::Document(error) => error,
        other => panic!("not a document's refusal: {other:?}"),
    }
}

/// The music goes and the sign takes its place (R3–R4), in one undo step; asking again records
/// nothing.
#[test]
fn signs_replace_the_music() {
    let mut s = six_bars();
    let before = s.doc().clone();
    let command = Command::RepeatBars(range(&s, 3, 2));
    s.run(&command);
    assert_eq!(runs(&s), [(2, 2)]);
    assert_eq!(sources(&s), [None, None, Some(1), Some(1), None, None]);
    for bar in [2, 3] {
        assert_eq!(show(s.doc(), s.voice, s.bar(bar)), Vec::<String>::new());
    }
    let steps = s.editor.undo_steps();
    s.run(&command);
    assert_eq!(s.editor.undo_steps(), steps);
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// Signs that touch are one run, in whatever order they come, all repeating the last written bar
/// (R5).
#[test]
fn touching_signs_are_one_run() {
    for order in [[2, 3, 4], [4, 3, 2], [2, 4, 3]] {
        let mut s = six_bars();
        for bar in order {
            s.run(&Command::RepeatBars(range(&s, bar, bar)));
        }
        assert_eq!(runs(&s), [(2, 3)], "{order:?}");
        assert_eq!(sources(&s)[2..5], [Some(1); 3]);
    }
    // Over a run and past both its ends.
    let mut s = six_bars();
    s.run(&Command::RepeatBars(range(&s, 3, 3)));
    s.run(&Command::RepeatBars(range(&s, 1, 5)));
    assert_eq!(runs(&s), [(1, 5)]);
}

/// Delete takes the sign and those after it, and leaves whole-bar rests (R8); the signs before
/// stay.
#[test]
fn a_sign_goes_with_those_after_it() {
    let mut s = six_bars();
    s.run(&Command::RepeatBars(range(&s, 1, 4)));
    let before = s.doc().clone();
    let one = range(&s, 3, 3);
    assert_eq!(one.bar_repeats_cleared(s.doc()), 2);
    s.run(&Command::ClearBars(one));
    assert_eq!(runs(&s), [(1, 2)]);
    for (bar, shown) in [(0, "0 C4 1"), (3, "0 R"), (4, "0 R"), (5, "0 A4 1")] {
        assert_eq!(show(s.doc(), s.voice, s.bar(bar)), cell(&[shown]));
    }
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
    // From a written bar into the run: everything goes.
    let wide = range(&s, 0, 1);
    assert_eq!(wide.bar_repeats_cleared(s.doc()), 4);
    s.run(&Command::ClearBars(wide));
    assert_eq!(runs(&s), []);
    assert_eq!(show(s.doc(), s.voice, s.bar(4)), cell(&["0 R"]));
    assert_eq!(range(&s, 0, 5).bar_repeats_cleared(s.doc()), 0);
}

/// Nothing before the first bar, a bar of another length, a repeat barline in between, a two-bar
/// sign beside: refused, and nothing changes (R6). So is a note under a sign (R7).
#[test]
fn what_cannot_be_repeated_is_refused() {
    let mut s = six_bars();
    let first = Command::RepeatBars(range(&s, 0, 2));
    assert_eq!(refused(&mut s, &first), DocumentError::NothingToRepeat);
    s.run(&Command::AddMark(MarkSpec::RepeatStart { bar: s.bar(2) }));
    let across = Command::RepeatBars(range(&s, 2, 2));
    assert!(matches!(
        refused(&mut s, &across),
        DocumentError::Invalid(Violation::BarRepeatAcrossForm(_))
    ));

    let mut s = six_bars();
    s.run(&Command::ChangeMeter {
        bar: s.bar(3),
        change: Some(MeterChange::new(meter(&[3], 4))),
        mode: MeterMode::Rewrite,
    });
    let shorter = Command::RepeatBars(range(&s, 2, 3));
    assert_eq!(
        refused(&mut s, &shorter),
        DocumentError::BarRepeatLength(s.bar(3))
    );

    let mut s = six_bars();
    s.run(&Command::ClearBars(range(&s, 2, 3)));
    for bar in [2, 3] {
        let rest = s.event_at(bar, Duration::ZERO);
        s.run(&Command::DeleteEvent(rest));
    }
    s.run(&Command::AddMark(MarkSpec::BarRepeat {
        staff: staff_of(&s),
        first: s.bar(2),
        count: 2,
        span: BarRepeatSpan::Two,
    }));
    for bar in [1, 2, 4] {
        let beside = Command::RepeatBars(range(&s, bar, bar));
        assert!(
            matches!(refused(&mut s, &beside), DocumentError::InsideBarRepeat(_)),
            "bar {bar}"
        );
    }
    // Half of a two-bar sign takes the whole sign.
    assert_eq!(range(&s, 3, 3).bar_repeats_cleared(s.doc()), 1);
    s.run(&Command::ClearBars(range(&s, 3, 3)));
    assert_eq!(runs(&s), []);
    assert_eq!(show(s.doc(), s.voice, s.bar(2)), cell(&["0 R"]));

    s.run(&Command::RepeatBars(range(&s, 1, 1)));
    let note = chord(v(BaseValue::Quarter), p(Step::C, 4));
    assert!(matches!(
        s.refused(1, Duration::ZERO, note),
        CommandError::Document(DocumentError::Invalid(Violation::BarRepeatNotEmpty(_)))
    ));
}

/// ← and → stop at the sign, selected as its bar; Primary+End lands on a sign that ends the
/// score (R9).
#[test]
fn the_arrows_stop_at_the_signs() {
    let mut s = six_bars();
    s.run(&Command::RepeatBars(range(&s, 1, 2)));
    s.run(&Command::RepeatBars(range(&s, 5, 5)));
    let note =
        |s: &Score, bar| Selection::Objects(vec![Selected::Event(s.event_at(bar, Duration::ZERO))]);
    let sign = |s: &Score, bar| Selection::Range(range(s, bar, bar));
    let stops = [
        note(&s, 0),
        sign(&s, 1),
        sign(&s, 2),
        note(&s, 3),
        note(&s, 4),
        sign(&s, 5),
    ];
    for step in [Move::Event as fn(Direction) -> Move, Move::Bar] {
        let mut selection = stops[0].clone();
        for stop in &stops[1..] {
            assert!(selection.navigate(s.doc(), step(Direction::Next), None));
            // A range goes on bar by bar as a cell (KS5): the same bar.
            assert_eq!(
                selection.repeat_ranges(s.doc()),
                stop.repeat_ranges(s.doc())
            );
        }
        assert!(!selection.navigate(s.doc(), step(Direction::Next), None));
    }
    let mut selection = stops[5].clone();
    for stop in stops[..5].iter().rev() {
        assert!(selection.navigate(s.doc(), Move::Event(Direction::Previous), None));
        assert_eq!(selection, *stop);
    }
    assert!(selection.navigate(s.doc(), Move::Last, None));
    assert_eq!(selection, stops[5]);
    assert_eq!(
        selection.bar_repeat_cell(s.doc()),
        Some(range(&s, 5, 5).anchor)
    );
    assert_eq!(stops[0].bar_repeat_cell(s.doc()), None);
}

/// Picked notes give their own bars, neighbours together, never the bars between them (R3).
#[test]
fn picked_notes_give_their_bars() {
    let s = six_bars();
    let picked = [4, 1, 2]
        .map(|bar| Selected::Event(s.event_at(bar, Duration::ZERO)))
        .to_vec();
    assert_eq!(
        Selection::Objects(picked).repeat_ranges(s.doc()),
        [range(&s, 1, 2), range(&s, 4, 4)]
    );
    assert_eq!(Selection::None.repeat_ranges(s.doc()), []);
}
