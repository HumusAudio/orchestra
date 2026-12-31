// SPDX-License-Identifier: GPL-3.0-or-later

//! The properties of a bar (F2.22b3, ADR-0066 AH11, AH12, AH14): texts there and back, the rests that
//! follow a new length, notes never lost, the numbering of a pickup, the refusal in a bar repeat,
//! which bars are fuller or shorter than their meter. Undo and redo of each command are checked by
//! `Score::run`; the property test of step input draws the command with all the others.

use orchestra_core_time::{BarIndex, BarKind, Duration, IrregularBar};

use crate::bar_properties::{
    BarFullness, BarProperties, bar_fullness, bar_properties, bar_properties_commands, length_text,
    parse_length,
};
use crate::command::Command;
use crate::document::DocumentError;
use crate::editor::CommandError;
use crate::event::BaseValue;
use crate::pitch::Step;
use crate::step_input_tests::{Score, cell, chord, meter, p, rest, score, show, v};
use crate::test_util::d;

/// An irregular bar, as the properties hold it.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the properties and the command take an option"
)]
fn irregular(length: Duration, kind: BarKind) -> Option<IrregularBar> {
    Some(IrregularBar { length, kind })
}

/// Gives bar `bar` the length and kind `to`, the rest of its properties unchanged.
fn resize(s: &mut Score, bar: u32, to: Option<IrregularBar>) {
    let new = BarProperties {
        irregular: to,
        ..bar_properties(s.doc(), s.bar(bar)).unwrap()
    };
    for command in bar_properties_commands(s.doc(), s.bar(bar), new).unwrap() {
        s.run(&command);
    }
}

/// What the first voice holds in bar `bar`.
fn shown(s: &Score, bar: u32) -> Vec<String> {
    show(s.doc(), s.voice, s.bar(bar))
}

/// A length typed and read back in the units of its meter; what is no length.
#[test]
fn lengths_as_text() {
    let four = meter(&[4], 4);
    for (text, length, back) in [
        ("1/4", d(1, 4), "1/4"),
        (" 3 / 8 ", d(3, 8), "3/8"),
        ("4/8", d(1, 2), "2/4"),
        ("2/2", d(1, 1), "4/4"),
        ("1/3", d(1, 3), "1/3"),
        ("9/4", d(9, 4), "9/4"),
    ] {
        let read = parse_length(text).unwrap();
        assert_eq!(read, length, "{text}");
        assert_eq!(length_text(read, &four), back);
        assert_eq!(parse_length(back), Some(length));
    }
    for text in [
        "", "1", "0/4", "1/0", "/4", "1/", "-1/4", "+1/4", "a/4", "2041/4", "1/70000",
    ] {
        assert_eq!(parse_length(text), None, "{text}");
    }
}

/// Rests follow the length: a longer bar is filled up, a shorter one loses what no longer fits, the
/// rest across its end is cut, a silent bar keeps its one whole-bar rest.
#[test]
fn rests_follow_the_length() {
    let mut s = score(meter(&[4], 4), 3);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Quarter), p(Step::C, 5)));
    s.overwrite(0, d(1, 4), rest(v(BaseValue::Quarter)));
    s.overwrite(0, d(1, 2), rest(v(BaseValue::Half)));
    s.overwrite(1, d(0, 1), rest(v(BaseValue::Half)));
    s.overwrite(1, d(1, 2), rest(v(BaseValue::Half)));
    resize(&mut s, 0, irregular(d(3, 4), BarKind::AlignStart));
    assert_eq!(shown(&s, 0), cell(&["0 C5 4", "1/4 r4", "1/2 r4"]));
    resize(&mut s, 0, irregular(d(5, 4), BarKind::AlignStart));
    assert_eq!(
        shown(&s, 0),
        cell(&["0 C5 4", "1/4 r4", "1/2 r4", "3/4 r4", "1/1 r4"])
    );
    resize(&mut s, 0, irregular(d(1, 4), BarKind::AlignEnd));
    assert_eq!(shown(&s, 0), cell(&["0 C5 4"]));
    // Rests alone: one whole-bar rest, whatever the length.
    resize(&mut s, 1, irregular(d(2, 4), BarKind::AlignStart));
    assert_eq!(shown(&s, 1), cell(&["0 R"]));
    resize(&mut s, 1, None);
    assert_eq!(shown(&s, 1), cell(&["0 R"]));
    // A bar with nothing in it stays so.
    resize(&mut s, 2, irregular(d(2, 4), BarKind::Free));
    assert_eq!(shown(&s, 2), Vec::<String>::new());
}

/// A voice that ended before its bar did gets no rests from a longer bar, and still loses those that
/// a shorter one has no room for.
#[test]
fn a_short_voice_is_cut_too() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Quarter), p(Step::C, 5)));
    s.overwrite(0, d(1, 4), rest(v(BaseValue::Half)));
    // The rest that filled the bar goes: the voice ends at three quarters.
    let voice = s.doc().voice(s.voice).unwrap().1;
    let events = voice.events_at(BarIndex::new(0));
    assert_eq!(events.len(), 3);
    let last = events[2].event().id();
    s.editor
        .transact(|tx| tx.apply(crate::Edit::Remove(crate::ObjectRef::Event(last))))
        .unwrap();
    let short = shown(&s, 0);
    resize(&mut s, 0, irregular(d(5, 4), BarKind::AlignStart));
    assert_eq!(shown(&s, 0), short);
    resize(&mut s, 0, irregular(d(2, 4), BarKind::AlignStart));
    assert_eq!(shown(&s, 0), cell(&["0 C5 4", "1/4 r4"]));
    assert_eq!(
        bar_fullness(s.doc(), BarIndex::new(0)),
        Some(BarFullness::Less)
    );
}

/// A pickup that grows gets its rests at the start, in every voice: the notes keep their place before
/// the barline, with the dynamic and the hairpin on them; a hairpin that ends on the barline stays.
#[test]
fn a_pickup_grows_at_its_start() {
    let mut s = score(meter(&[4], 4), 2);
    resize(&mut s, 0, irregular(d(1, 4), BarKind::AlignEnd));
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Eighth), p(Step::C, 5)));
    s.overwrite(0, d(1, 8), chord(v(BaseValue::Eighth), p(Step::D, 5)));
    let instrument = s.doc().voice(s.voice).unwrap().0.id();
    let at = |s: &Score, bar, offset| crate::ScorePoint::new(s.bar(bar), offset);
    let (first, second) = (at(&s, 0, d(0, 1)), at(&s, 0, d(1, 8)));
    let next = at(&s, 1, d(0, 1));
    let placement = crate::DynamicPlacement::instrument(crate::step_input_tests::staff_of(&s));
    for spec in [
        crate::MarkSpec::Dynamic {
            instrument,
            at: first,
            placement,
            mark: crate::DynamicMark::from_text("p").unwrap(),
        },
        crate::MarkSpec::Hairpin {
            instrument,
            start: second,
            end: next,
            placement,
            shape: crate::HairpinShape::CRESCENDO,
        },
    ] {
        s.run(&Command::AddMark(spec));
    }
    resize(&mut s, 0, None);
    assert_eq!(shown(&s, 0), cell(&["0 r2.", "3/4 C5 8", "7/8 D5 8"]));
    let owner = s.doc().voice(s.voice).unwrap().0;
    assert_eq!(owner.dynamics()[0].at(), at(&s, 0, d(3, 4)));
    let hairpin = &owner.hairpins()[0];
    assert_eq!((hairpin.start(), hairpin.end()), (at(&s, 0, d(7, 8)), next));
    assert_eq!(bar_fullness(s.doc(), BarIndex::new(0)), None);
}

/// A silent pickup has rests of its own length, also after its bar is emptied or the meter changes; a
/// normal bar has its whole-bar rest again. A length no values write keeps the whole-bar rest.
#[test]
fn a_silent_pickup_has_its_own_rests() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(0, 1), rest(v(BaseValue::Half)));
    resize(&mut s, 0, None);
    for (length, rests) in [
        (d(1, 4), vec!["0 r4"]),
        (d(1, 8), vec!["0 r8"]),
        (d(3, 8), vec!["0 r8", "1/8 r4"]),
        (d(1, 2), vec!["0 r2"]),
        (d(1, 3), vec!["0 R"]),
        (d(1, 4), vec!["0 r4"]),
    ] {
        resize(&mut s, 0, irregular(length, BarKind::AlignEnd));
        assert_eq!(shown(&s, 0), cell(&rests), "{length:?}");
    }
    // The same length, no longer a pickup, and back.
    resize(&mut s, 0, irregular(d(1, 4), BarKind::AlignStart));
    assert_eq!(shown(&s, 0), cell(&["0 R"]));
    resize(&mut s, 0, irregular(d(1, 4), BarKind::AlignEnd));
    assert_eq!(shown(&s, 0), cell(&["0 r4"]));
    // A note put in and taken out with the whole bar.
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Eighth), p(Step::C, 5)));
    let at = crate::BarCell {
        staff: crate::step_input_tests::staff_of(&s),
        bar: s.bar(0),
    };
    s.run(&Command::ClearBars(crate::BarRange {
        anchor: at,
        focus: at,
    }));
    assert_eq!(shown(&s, 0), cell(&["0 r4"]));
    // Another meter for the whole score: the pickup is kept, and so are its rests.
    let first = s.bar(0);
    let change = orchestra_core_time::MeterChange::new(meter(&[3], 4));
    let command = crate::set_meter_command(s.doc(), first, change, false)
        .unwrap()
        .unwrap();
    s.run(&command);
    assert_eq!(shown(&s, 0), cell(&["0 r4"]));
    resize(&mut s, 0, None);
    assert_eq!(shown(&s, 0), cell(&["0 R"]));
}

/// A longer pickup grows at its start too. One made of a whole bar of notes, too many for it, is as it
/// was when it is normal again: nothing is pushed past the barline.
#[test]
fn a_pickup_grows_no_further_than_the_barline() {
    let mut s = score(meter(&[4], 4), 2);
    resize(&mut s, 0, irregular(d(1, 4), BarKind::AlignEnd));
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Quarter), p(Step::C, 5)));
    resize(&mut s, 0, irregular(d(2, 4), BarKind::AlignEnd));
    assert_eq!(shown(&s, 0), cell(&["0 r4", "1/4 C5 4"]));
    s.overwrite(1, d(0, 1), chord(v(BaseValue::Half), p(Step::C, 5)));
    s.overwrite(1, d(1, 2), chord(v(BaseValue::Half), p(Step::D, 5)));
    let full = shown(&s, 1);
    resize(&mut s, 1, irregular(d(1, 4), BarKind::AlignEnd));
    resize(&mut s, 1, None);
    assert_eq!(shown(&s, 1), full);
}

/// Notes are never removed: the bar is overfull, and says so; regular again, it is as it was.
#[test]
fn notes_stay_in_a_short_bar() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Half), p(Step::C, 5)));
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Half), p(Step::D, 5)));
    let before = shown(&s, 0);
    assert_eq!(bar_fullness(s.doc(), BarIndex::new(0)), None);
    resize(&mut s, 0, irregular(d(3, 4), BarKind::AlignStart));
    assert_eq!(shown(&s, 0), before);
    assert_eq!(
        bar_fullness(s.doc(), BarIndex::new(0)),
        Some(BarFullness::More),
        "too much music, though the bar is short"
    );
    resize(&mut s, 0, None);
    assert_eq!(shown(&s, 0), before);
}

/// Which bars are marked (AH14): longer, shorter, not free ones, not regular ones.
#[test]
fn bars_fuller_or_shorter() {
    let mut s = score(meter(&[4], 4), 4);
    resize(&mut s, 0, irregular(d(1, 4), BarKind::AlignEnd));
    resize(&mut s, 1, irregular(d(5, 4), BarKind::AlignStart));
    resize(&mut s, 2, irregular(d(3, 1), BarKind::Free));
    let of = |bar| bar_fullness(s.doc(), BarIndex::new(bar));
    assert_eq!(
        [of(0), of(1), of(2), of(3), of(4)],
        [
            Some(BarFullness::Less),
            Some(BarFullness::More),
            None,
            None,
            None
        ]
    );
}

/// The commands are only those needed, and an irregular bar as long as its meter is a regular one;
/// a pickup left out of the numbering leaves number 1 to the first full bar (AH12).
#[test]
fn only_what_differs() {
    let mut s = score(meter(&[4], 4), 3);
    let first = s.bar(0);
    let same = bar_properties(s.doc(), first).unwrap();
    assert_eq!(bar_properties_commands(s.doc(), first, same), Ok(vec![]));
    let regular = BarProperties {
        irregular: irregular(d(1, 1), BarKind::AlignStart),
        ..same
    };
    assert_eq!(bar_properties_commands(s.doc(), first, regular), Ok(vec![]));
    let pickup = BarProperties {
        irregular: irregular(d(1, 4), BarKind::AlignEnd),
        uncounted: true,
        restart: None,
    };
    let commands = bar_properties_commands(s.doc(), first, pickup).unwrap();
    assert_eq!(commands.len(), 2);
    for command in &commands {
        s.run(command);
    }
    assert_eq!(bar_properties(s.doc(), first), Some(pickup));
    let number = |s: &Score, bar| {
        let label = s.doc().bar_label(s.bar(bar)).unwrap();
        label.map(|label| label.number)
    };
    assert_eq!([number(&s, 0), number(&s, 1)], [None, Some(1)]);
    let third = s.bar(2);
    let restart = BarProperties {
        restart: Some(40),
        ..bar_properties(s.doc(), third).unwrap()
    };
    for command in bar_properties_commands(s.doc(), third, restart).unwrap() {
        s.run(&command);
    }
    assert_eq!(number(&s, 2), Some(40));
}

/// Over a bar repeat, its source included, a new length is refused with a reason of its own.
#[test]
fn refused_in_a_bar_repeat() {
    let mut s = score(meter(&[4], 4), 3);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Whole), p(Step::C, 5)));
    let staff = crate::step_input_tests::staff_of(&s);
    let at = crate::BarCell {
        staff,
        bar: s.bar(1),
    };
    s.run(&Command::RepeatBars {
        range: crate::BarRange {
            anchor: at,
            focus: at,
        },
        span: crate::BarRepeatSpan::One,
    });
    for bar in 0..2 {
        let command = Command::ResizeBar {
            bar: s.bar(bar),
            irregular: irregular(d(1, 4), BarKind::AlignStart),
        };
        assert!(matches!(
            s.editor.execute(&command),
            Err(CommandError::Document(DocumentError::LengthInBarRepeat(_)))
        ));
    }
}
