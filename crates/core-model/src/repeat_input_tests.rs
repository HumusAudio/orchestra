// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the bar repeats put and taken away from the window (SCALETTA F2.22d3, ADR-0066
//! precisions R3–R9), the two- and four-bar signs included (F2.22g, precisions AG2–AG5, AG8, AG9).
//! The random cases are step 13 of the property test of `step_input_tests`.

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
use crate::{BreakKind, MarkSpec, MeterMode, bars_inside_repeat_signs};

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

/// The command that puts one-bar signs on `range`.
fn one(range: BarRange) -> Command {
    signs(range, BarRepeatSpan::One)
}

/// The command that puts signs of `span` on `range`.
fn signs(range: BarRange, span: BarRepeatSpan) -> Command {
    Command::RepeatBars { range, span }
}

/// `bars` bars of 4/4, a whole note C4 in each.
fn bars_of_notes(bars: u32) -> Score {
    let mut s = score(meter(&[4], 4), usize::try_from(bars).unwrap());
    for bar in 0..bars {
        s.overwrite(
            bar,
            Duration::ZERO,
            chord(v(BaseValue::Whole), p(Step::C, 4)),
        );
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
    let command = one(range(&s, 3, 2));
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
            s.run(&one(range(&s, bar, bar)));
        }
        assert_eq!(runs(&s), [(2, 3)], "{order:?}");
        assert_eq!(sources(&s)[2..5], [Some(1); 3]);
    }
    // Over a run and past both its ends.
    let mut s = six_bars();
    s.run(&one(range(&s, 3, 3)));
    s.run(&one(range(&s, 1, 5)));
    assert_eq!(runs(&s), [(1, 5)]);
}

/// Delete takes the sign and those after it, and leaves whole-bar rests (R8); the signs before
/// stay.
#[test]
fn a_sign_goes_with_those_after_it() {
    let mut s = six_bars();
    s.run(&one(range(&s, 1, 4)));
    let before = s.doc().clone();
    let third = range(&s, 3, 3);
    assert_eq!(third.bar_repeats_cleared(s.doc()), 2);
    s.run(&Command::ClearBars(third));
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
    let first = one(range(&s, 0, 2));
    assert_eq!(refused(&mut s, &first), DocumentError::NothingToRepeat);
    s.run(&Command::AddMark(MarkSpec::RepeatStart { bar: s.bar(2) }));
    let across = one(range(&s, 2, 2));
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
    let shorter = one(range(&s, 2, 3));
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
        let beside = one(range(&s, bar, bar));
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

    s.run(&one(range(&s, 1, 1)));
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
    s.run(&one(range(&s, 1, 2)));
    s.run(&one(range(&s, 5, 5)));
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
    assert_eq!(selection.bar_repeat_sign(s.doc()), Some(range(&s, 5, 5)));
    assert_eq!(stops[0].bar_repeat_sign(s.doc()), None);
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

/// Whole groups give one sign each, all repeating the last written bars; groups in step join, in
/// any order (AG2, AG4).
#[test]
fn groups_of_two_and_four_bars() {
    use BarRepeatSpan::{Four, Two};
    let mut s = bars_of_notes(12);
    s.run(&signs(range(&s, 7, 4), Two));
    assert_eq!(runs(&s), [(4, 4)]);
    let source = |s: &Score, bar| {
        let bar = s.doc().repeated_bar(staff_of(s), BarIndex::new(bar));
        s.doc().bars().index_of(bar.unwrap()).unwrap().get()
    };
    assert_eq!([4, 5, 6, 7].map(|b| source(&s, b)), [2, 3, 2, 3]);
    // The group before joins, and the run now repeats the bars before that one.
    s.run(&signs(range(&s, 2, 3), Two));
    assert_eq!(runs(&s), [(2, 6)]);
    assert_eq!(source(&s, 7), 1);
    assert_eq!(bars_inside_repeat_signs(s.doc()), [3, 5, 7]);
    // Asked again: nothing to do, no step.
    let steps = s.editor.undo_steps();
    s.run(&signs(range(&s, 4, 5), Two));
    assert_eq!(s.editor.undo_steps(), steps);
    // Out of step, or another sign beside: refused.
    for command in [
        signs(range(&s, 3, 4), Two),
        signs(range(&s, 9, 10), Two),
        one(range(&s, 8, 8)),
        signs(range(&s, 8, 11), Four),
    ] {
        let error = refused(&mut s, &command);
        let expected = matches!(error, DocumentError::InsideBarRepeat(_));
        // Bars 9–10 leave the written bar 8 between, and would repeat the empty bar 7 too.
        assert!(expected, "{command:?}: {error:?}");
    }
    // Delete in the middle of a group takes it whole, and those after it (R8).
    assert_eq!(range(&s, 5, 5).bar_repeats_cleared(s.doc()), 2);
    s.run(&Command::ClearBars(range(&s, 5, 5)));
    assert_eq!(runs(&s), [(2, 2)]);

    let mut s = bars_of_notes(12);
    s.run(&signs(range(&s, 4, 11), Four));
    assert_eq!(runs(&s), [(4, 8)]);
    assert_eq!(source(&s, 11), 3);
    assert_eq!(bars_inside_repeat_signs(s.doc()), [5, 6, 7, 9, 10, 11]);
}

/// One bar stands for the group starting there when the bars after it are free; notes there, the
/// end of the score or a range that is not whole groups refuse it (AG2, choice A).
#[test]
fn one_bar_stands_for_its_group() {
    use BarRepeatSpan::{Four, Two};
    let mut s = bars_of_notes(8);
    let two = signs(range(&s, 4, 4), Two);
    assert_eq!(refused(&mut s, &two), DocumentError::BarRepeatGroup(Two));
    s.run(&Command::ClearBars(range(&s, 5, 5)));
    let steps = s.editor.undo_steps();
    s.run(&two);
    assert_eq!(runs(&s), [(4, 2)]);
    assert_eq!(s.editor.undo_steps(), steps + 1);
    s.editor.undo().unwrap().unwrap();
    // Bars 5–7 free: a group of four from bar 4.
    s.run(&Command::ClearBars(range(&s, 6, 7)));
    assert_eq!(
        range(&s, 4, 4).for_bar_repeats(s.doc(), Four),
        Ok(range(&s, 4, 7))
    );
    s.run(&signs(range(&s, 4, 4), Four));
    assert_eq!(runs(&s), [(4, 4)]);
    s.editor.undo().unwrap().unwrap();
    for (from, to, span) in [(7, 7, Two), (3, 5, Two), (4, 5, Four), (5, 5, Four)] {
        let command = signs(range(&s, from, to), span);
        assert_eq!(
            refused(&mut s, &command),
            DocumentError::BarRepeatGroup(span),
            "{from}..={to}"
        );
    }
    // Not enough bars before.
    let early = signs(range(&s, 1, 2), Two);
    assert_eq!(refused(&mut s, &early), DocumentError::NothingToRepeat);
}

/// Each bar must be as long as the one it repeats, not as the others of its group (AG5).
#[test]
fn a_group_repeats_bars_of_its_own_lengths() {
    let mut s = bars_of_notes(6);
    for (bar, beats) in [(1, 3), (2, 4), (3, 3), (4, 4)] {
        s.run(&Command::ChangeMeter {
            bar: s.bar(bar),
            change: Some(MeterChange::new(meter(&[beats], 4))),
            mode: MeterMode::KeepBars,
        });
    }
    // 4/4 3/4 | 4/4 3/4: the same lengths two by two.
    s.run(&signs(range(&s, 2, 3), BarRepeatSpan::Two));
    assert_eq!(runs(&s), [(2, 2)]);
    s.editor.undo().unwrap().unwrap();
    // Bars 4 and 5, both 4/4, against 4/4 3/4: the second one does not fit.
    let wrong = signs(range(&s, 4, 5), BarRepeatSpan::Two);
    assert_eq!(
        refused(&mut s, &wrong),
        DocumentError::BarRepeatLength(s.bar(5))
    );
}

/// A forced break and a group exclude each other, whichever comes first; between two groups, and
/// before the first, breaks are free (AG8, choice A).
#[test]
fn no_break_inside_a_group() {
    let mut s = bars_of_notes(8);
    let break_at = |s: &Score, bar| Command::SetBreak {
        bar: s.bar(bar),
        kind: Some(BreakKind::System),
    };
    s.run(&signs(range(&s, 2, 5), BarRepeatSpan::Two));
    for bar in [2, 4] {
        s.run(&break_at(&s, bar));
    }
    for bar in [3, 5] {
        let command = break_at(&s, bar);
        assert_eq!(
            refused(&mut s, &command),
            DocumentError::BreakInBarRepeat(s.bar(bar))
        );
    }
    let mut s = bars_of_notes(8);
    s.run(&break_at(&s, 3));
    let over = signs(range(&s, 2, 3), BarRepeatSpan::Two);
    assert_eq!(
        refused(&mut s, &over),
        DocumentError::BreakInBarRepeat(s.bar(3))
    );
    // A one-bar sign has no inside.
    s.run(&one(range(&s, 2, 3)));
    assert_eq!(bars_inside_repeat_signs(s.doc()), Vec::<u32>::new());
}

/// The arrows stop once at a group, a click on any of its bars selects it whole (AG9).
#[test]
fn a_group_is_one_stop() {
    let mut s = bars_of_notes(8);
    s.run(&signs(range(&s, 2, 5), BarRepeatSpan::Two));
    let note =
        |s: &Score, bar| Selection::Objects(vec![Selected::Event(s.event_at(bar, Duration::ZERO))]);
    let sign = |s: &Score, from| Selection::Range(range(s, from, from + 1));
    let mut selection = note(&s, 1);
    for (stop, step) in [
        (sign(&s, 2), Move::Event(Direction::Next)),
        (sign(&s, 4), Move::Bar(Direction::Next)),
        (sign(&s, 2), Move::Bar(Direction::Previous)),
        (sign(&s, 4), Move::Event(Direction::Next)),
        (note(&s, 6), Move::Event(Direction::Next)),
        (sign(&s, 4), Move::Event(Direction::Previous)),
        (sign(&s, 2), Move::Event(Direction::Previous)),
        (note(&s, 1), Move::Event(Direction::Previous)),
    ] {
        assert!(selection.navigate(s.doc(), step, None), "{step:?}");
        assert_eq!(selection, stop, "{step:?}");
    }
    for bar in [4, 5] {
        selection.select_bar_or_sign(s.doc(), range(&s, bar, bar).anchor);
        assert_eq!(selection, sign(&s, 4));
        assert_eq!(selection.bar_repeat_sign(s.doc()), Some(range(&s, 4, 5)));
    }
    // Two signs, or a sign and a written bar, are a range like any other.
    for (from, to) in [(2, 5), (5, 6)] {
        assert_eq!(
            Selection::Range(range(&s, from, to)).bar_repeat_sign(s.doc()),
            None
        );
    }
}
