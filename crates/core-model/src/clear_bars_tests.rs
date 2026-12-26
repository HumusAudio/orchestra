// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of emptying bars (SCALETTA F2.22d1, ADR-0066 precisions U5–U6) and of the bars a break
//! acts on (U8). The random cases are step 9 of the property test of `step_input_tests`.

use orchestra_core_time::Duration;

use crate::command::Command;
use crate::dynamic::{DynamicLevel, DynamicMark, DynamicPlacement, HairpinShape};
use crate::event::BaseValue;
use crate::id::StaffId;
use crate::marks::ScorePoint;
use crate::pitch::Step;
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{
    Score, cell, chord, enter_in_voice, meter, p, score, show, staff_of, v,
};
use crate::test_util::d;
use crate::{Document, MarkSpec};

/// The range of bars `from` to `to` of `staff`.
fn range(s: &Score, staff: StaffId, from: u32, to: u32) -> BarRange {
    let at = |bar| BarCell {
        staff,
        bar: s.bar(bar),
    };
    BarRange {
        anchor: at(from),
        focus: at(to),
    }
}

/// Four bars of 4/4 with a whole note in each.
fn four_bars() -> Score {
    let mut s = score(meter(&[4], 4), 4);
    for bar in 0..4 {
        s.overwrite(
            bar,
            Duration::ZERO,
            chord(v(BaseValue::Whole), p(Step::C, 5)),
        );
    }
    s
}

/// The instrument's dynamics and hairpins, counted.
fn marks(doc: &Document) -> (usize, usize) {
    let instrument = doc.instruments().next().unwrap();
    (instrument.dynamics().len(), instrument.hairpins().len())
}

/// Voice 1 gets whole-bar rests, voice 2 is left empty, the bars and their neighbours stay (U5); one
/// undo brings everything back; emptying again records nothing.
#[test]
fn a_range_is_emptied() {
    let mut s = four_bars();
    let two = enter_in_voice(
        &mut s,
        1,
        1,
        Duration::ZERO,
        chord(v(BaseValue::Half), p(Step::E, 4)),
    );
    let before = s.doc().clone();
    // The focus before the anchor: the same range.
    let staff = staff_of(&s);
    let clear = Command::ClearBars(range(&s, staff, 2, 1));
    s.run(&clear);
    for (bar, shown) in [(0, "0 C5 1"), (1, "0 R"), (2, "0 R"), (3, "0 C5 1")] {
        assert_eq!(show(s.doc(), s.voice, s.bar(bar)), cell(&[shown]));
    }
    assert_eq!(show(s.doc(), two, s.bar(1)), Vec::<String>::new());
    assert_eq!(s.doc().bars().len(), 4);
    let steps = s.editor.undo_steps();
    s.run(&clear);
    assert_eq!(s.editor.undo_steps(), steps);
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// The dynamic in the range and the hairpin inside it go, up to the closing barline; the dynamic
/// outside and the hairpin reaching out stay (U6).
#[test]
fn marks_inside_go_and_marks_reaching_out_stay() {
    let mut s = four_bars();
    let staff = staff_of(&s);
    let placement = DynamicPlacement::instrument(staff);
    let instrument = s.doc().instruments().next().unwrap().id();
    let point = |s: &Score, bar, offset| ScorePoint::new(s.bar(bar), offset);
    for bar in [0, 1] {
        let at = point(&s, bar, Duration::ZERO);
        s.run(&Command::AddMark(MarkSpec::Dynamic {
            instrument,
            at,
            placement,
            mark: DynamicMark::Level(DynamicLevel::P),
        }));
    }
    // Bar 2 to its closing barline (the start of bar 3), then bar 3 into bar 4.
    for (from, to, end) in [(1, 2, Duration::ZERO), (2, 3, d(1, 4))] {
        let (start, end) = (point(&s, from, Duration::ZERO), point(&s, to, end));
        s.run(&Command::AddMark(MarkSpec::Hairpin {
            instrument,
            start,
            end,
            placement,
            shape: HairpinShape::CRESCENDO,
        }));
    }
    assert_eq!(marks(s.doc()), (2, 2));
    s.run(&Command::ClearBars(range(&s, staff, 1, 1)));
    assert_eq!(marks(s.doc()), (1, 1));
}

/// A break goes after the selected music and around a range of several bars, never before the
/// first bar nor after the last (U8).
#[test]
fn the_bars_a_break_acts_on() {
    let s = four_bars();
    let staff = staff_of(&s);
    let bars = |selection: &Selection| selection.break_bars(s.doc());
    let event = |bar| Selection::Objects(vec![Selected::Event(s.event_at(bar, Duration::ZERO))]);
    assert_eq!(bars(&event(1)), [s.bar(2)]);
    assert_eq!(bars(&event(3)), []);
    assert_eq!(bars(&Selection::None), []);
    let of = |from, to| Selection::Range(range(&s, staff, from, to));
    assert_eq!(bars(&of(1, 1)), [s.bar(2)]);
    assert_eq!(bars(&of(1, 2)), [s.bar(1), s.bar(3)]);
    assert_eq!(bars(&of(0, 1)), [s.bar(2)]);
    assert_eq!(bars(&of(2, 3)), [s.bar(2)]);
}
