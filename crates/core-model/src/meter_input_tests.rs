// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the meters and beat groupings of the window (SCALETTA F2.22b2, ADR-0066 precisions
//! AH5–AH10): the texts, the ways of counting offered, the commands, and the rests of a rewrite.

use orchestra_core_time::{
    BarIndex, BarKind, BeatGrouping, Duration, IrregularBar, MeterChange, MeterSymbol,
};

use crate::command::Command;
use crate::event::BaseValue;
use crate::marks::Clef;
use crate::meter_command::MeterMode;
use crate::meter_input::{
    beats_of, group_beats_commands, grouping_choices, grouping_text, is_mixed, meter_sign_text,
    meter_text, parse_bar_grouping, parse_grouping, parse_meter, remove_meter_command,
    set_meter_command,
};
use crate::pitch::{Interval, Step};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{
    Score, cell, chord, dotted, meter, p, rest, score, score_with, show, staff_of, v,
};
use crate::test_util::d;

/// A selected range of bars `from` to `to` of the first staff.
fn bars(s: &Score, from: u32, to: u32) -> Selection {
    let at = |bar| BarCell {
        staff: staff_of(s),
        bar: s.bar(bar),
    };
    Selection::Range(BarRange {
        anchor: at(from),
        focus: at(to),
    })
}

/// The drawn time signature of bar `bar`, selected.
fn time_signature(s: &Score, bar: u32) -> Selection {
    let selected = s.doc().selectable(s.bar(bar).meter_target());
    assert_eq!(selected, Selected::Meter(s.bar(bar)));
    Selection::Objects(vec![selected])
}

/// Sets the meter `text` at bar `bar` as the dialog does.
fn set(s: &mut Score, bar: u32, text: &str, keep: bool) {
    let (meter, symbol) = parse_meter(text).unwrap();
    let change = MeterChange::new(meter).drawn(symbol);
    let command = set_meter_command(s.doc(), s.bar(bar), change, keep)
        .unwrap()
        .unwrap();
    s.run(&command);
}

/// What the first voice holds, bar by bar.
fn shown(s: &Score) -> Vec<Vec<String>> {
    (0..u32::try_from(s.doc().bars().len()).unwrap())
        .map(|bar| show(s.doc(), s.voice, s.bar(bar)))
        .collect()
}

/// A meter typed, and what is no meter; the text of a meter reads back as itself.
#[test]
fn meters_are_read_from_text() {
    for (text, expected) in [
        ("7/8", Some(meter(&[7], 8))),
        (" 3 + 2+2 / 8 ", Some(meter(&[3, 2, 2], 8))),
        ("4/3", Some(meter(&[4], 3))),
        ("99/128", Some(meter(&[99], 128))),
        ("100/4", None),
        ("4/256", None),
        ("4", None),
        ("", None),
        ("/4", None),
        ("4/", None),
        ("0/4", None),
        ("4/0", None),
        ("3+/8", None),
        ("+3/8", None),
        ("-3/8", None),
        ("3/4/4", None),
        ("300/4", None),
        ("1+1+1+1+1+1+1+1+1/8", None),
    ] {
        let numbers = |meter| (meter, MeterSymbol::Numbers);
        assert_eq!(parse_meter(text), expected.map(numbers), "{text:?}");
        if let Some(meter) = expected {
            assert_eq!(parse_meter(&meter_text(&meter)), Some(numbers(meter)));
        }
    }
}

/// C and the cut C typed (F2.22b4, AI3), and written back as the field shows them; the numbers stay
/// numbers.
#[test]
fn signs_are_read_from_text() {
    let (four, two) = (meter(&[4], 4), meter(&[2], 2));
    for (text, expected) in [
        ("C", Some((four, MeterSymbol::Common, "C"))),
        (" c ", Some((four, MeterSymbol::Common, "C"))),
        ("C|", Some((two, MeterSymbol::Cut, "C|"))),
        ("c|", Some((two, MeterSymbol::Cut, "C|"))),
        ("¢", Some((two, MeterSymbol::Cut, "C|"))),
        ("4/4", Some((four, MeterSymbol::Numbers, "4/4"))),
        ("2/2", Some((two, MeterSymbol::Numbers, "2/2"))),
        ("CC", None),
        ("|", None),
        ("C/4", None),
    ] {
        let read = parse_meter(text);
        assert_eq!(read, expected.map(|(m, s, _)| (m, s)), "{text:?}");
        if let (Some((meter, symbol)), Some((.., back))) = (read, expected) {
            assert_eq!(meter_sign_text(&meter, symbol), back);
        }
    }
}

/// From 4/4 to C and back only the sign changes (AI4): the music, a bar's own grouping and the
/// section's stay, also inside a bar repeat, where another meter is refused. To the cut C is another
/// meter.
#[test]
fn only_the_sign_changes() {
    let mut s = score(meter(&[4], 4), 4);
    s.overwrite(0, d(0, 1), chord(dotted(BaseValue::Quarter), p(Step::C, 5)));
    let grouping = BeatGrouping::new(&[2, 2], 4).unwrap();
    s.run(&Command::SetBarGrouping {
        bar: s.bar(1),
        grouping: Some(grouping),
    });
    let at = BarCell {
        staff: staff_of(&s),
        bar: s.bar(1),
    };
    s.run(&Command::RepeatBars {
        range: BarRange {
            anchor: at,
            focus: at,
        },
        span: crate::BarRepeatSpan::One,
    });
    let music = shown(&s);
    for (text, symbol) in [("C", MeterSymbol::Common), ("4/4", MeterSymbol::Numbers)] {
        set(&mut s, 0, text, false);
        let map = s.doc().meter_map();
        let change = map.meter_change_at(BarIndex::FIRST).unwrap();
        assert_eq!((change.meter, change.symbol), (meter(&[4], 4), symbol));
        assert_eq!(map.bar_groupings(), [(BarIndex::new(1), grouping)]);
        assert_eq!(shown(&s), music);
    }
    set(&mut s, 3, "C|", false);
    let change = s.doc().meter_map().meter_change_at(BarIndex::new(3));
    assert_eq!(change.unwrap().meter, meter(&[2], 2));
}

/// A grouping typed for its meter: its total must be the bar's; blank and the whole number are the
/// usual counting, which on a single bar are two different things.
#[test]
fn groupings_are_read_from_text() {
    let seven = meter(&[7], 8);
    let grouping = |groups: &[u8], unit| Some(Some(BeatGrouping::new(groups, unit).unwrap()));
    for (text, expected) in [
        ("2+2+3", grouping(&[2, 2, 3], 8)),
        (" 3 + 4 ", grouping(&[3, 4], 8)),
        ("4+4+6/16", grouping(&[4, 4, 6], 16)),
        ("", Some(None)),
        ("7", Some(None)),
        ("2+2+2", None),
        ("2+2+3/4", None),
        ("2+2+x", None),
        ("2+2+3/0", None),
    ] {
        assert_eq!(parse_grouping(text, &seven), expected, "{text:?}");
    }
    assert_eq!(parse_bar_grouping("", &seven), Some(None));
    assert_eq!(parse_bar_grouping("7", &seven), grouping(&[1; 7], 8));
    assert_eq!(
        parse_bar_grouping("9", &meter(&[9], 8)),
        grouping(&[3, 3, 3], 8)
    );
    let hemiola = BeatGrouping::new(&[3, 3], 8).unwrap();
    let three = meter(&[3], 4);
    assert_eq!(grouping_text(&hemiola, &three), "3+3/8");
    assert_eq!(parse_grouping("3+3/8", &three), Some(Some(hemiola)));
}

/// The owner's cases of ADR-0019 (5/8, 7/8, 9/8), the hemiola, and that every offer fits its meter
/// and none is there twice.
#[test]
fn the_ways_of_counting_offered() {
    let texts = |m: &orchestra_core_time::Meter| -> Vec<String> {
        grouping_choices(m)
            .iter()
            .map(|g| grouping_text(g, m))
            .collect()
    };
    assert_eq!(texts(&meter(&[5], 8)), ["2+3", "3+2"]);
    assert_eq!(texts(&meter(&[7], 8)), ["2+2+3", "3+2+2", "2+3+2"]);
    assert_eq!(
        texts(&meter(&[9], 8)),
        ["2+2+2+3", "3+2+2+2", "2+2+3+2", "2+3+2+2"]
    );
    assert_eq!(texts(&meter(&[6], 8)), ["2+2+2"]);
    assert_eq!(texts(&meter(&[3], 4)), ["3+3/8"]);
    assert_eq!(texts(&meter(&[4], 4)), ["2+3+3/8", "3+3+2/8", "3+2+3/8"]);
    assert_eq!(texts(&meter(&[11], 8)).len(), 9);
    for n in 1..=99 {
        let m = meter(&[n], 8);
        let choices = grouping_choices(&m);
        assert!(choices.len() < 40, "{n}: {}", choices.len());
        for (i, choice) in choices.iter().enumerate() {
            assert_eq!(choice.total().unwrap(), m.nominal_length().unwrap(), "{n}");
            assert!(!choices[..i].contains(choice), "{n}: {choice:?} twice");
        }
    }
    let mixed: Vec<u8> = (1..=20).filter(|n| is_mixed(&meter(&[*n], 8))).collect();
    assert_eq!(mixed, [5, 7, 11, 13, 17, 19]);
    assert!(!is_mixed(&meter(&[3, 2, 2], 8)), "it says its groups");
}

/// An empty score takes any meter with one whole-bar rest per bar (AH8), one no written rests add
/// up to included; one undo step.
#[test]
fn an_empty_score_keeps_whole_bar_rests() {
    for (text, count) in [("3/4", 6), ("7/8", 5), ("4/3", 3), ("6/4", 3), ("4/4", 4)] {
        // Four bars with their rests, in place of the bar without anything the score starts from.
        let mut s = score(meter(&[2], 2), 1);
        s.run(&Command::AddBars {
            at: BarIndex::new(1),
            count: 4,
        });
        s.run(&Command::DeleteBars {
            at: BarIndex::new(0),
            count: 1,
        });
        let before = s.doc().clone();
        set(&mut s, 0, text, false);
        let bars = shown(&s);
        assert_eq!(bars.len(), count, "{text}");
        assert!(
            bars.iter().all(|b| *b == cell(&["0 R"])),
            "{text}: {bars:?}"
        );
        s.editor.undo().unwrap().unwrap();
        assert!(s.doc().same_content(&before));
    }
}

/// Music and rests in the same bar keep written rests, a bar of rests alone gets a whole-bar rest,
/// and the last bar, longer than what was left, is filled up (AH8).
#[test]
fn rests_beside_music_are_written() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Quarter), p(Step::C, 5)));
    s.overwrite(0, d(1, 4), rest(dotted(BaseValue::Half)));
    s.overwrite(1, d(0, 1), rest(v(BaseValue::Half)));
    s.overwrite(1, d(1, 2), chord(v(BaseValue::Half), p(Step::D, 5)));
    set(&mut s, 0, "3/4", false);
    assert_eq!(
        shown(&s),
        [
            cell(&["0 C5 4", "1/4 r2"]),
            // The rest of the first bar goes on for a quarter, then the half rest.
            cell(&["0 R"]),
            cell(&["0 D5 2", "1/2 r4"]),
        ]
    );
}

/// The music of an overfull bar that lies over a bar of rests is never swallowed by the whole-bar
/// rest: the rewrite is refused, as every overlap (ADR-0026 R8), and nothing changes.
#[test]
fn music_over_rests_is_not_lost() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Whole), p(Step::C, 5)));
    s.overwrite(1, d(0, 1), rest(v(BaseValue::Half)));
    s.overwrite(1, d(1, 2), rest(v(BaseValue::Quarter)));
    set(&mut s, 0, "3/4", true);
    let before = shown(&s);
    assert_eq!(before[0], ["0 C5 1"], "a quarter too much");
    let change = MeterChange::new(meter(&[6], 8));
    let command = set_meter_command(s.doc(), s.bar(0), change, false)
        .unwrap()
        .unwrap();
    assert!(s.editor.execute(&command).is_err());
    assert_eq!(shown(&s), before);
}

/// With the bars kept (AH7) the contents stay where they are and the music after moves; the same
/// time signature again is nothing, and only its counting changes nothing in the bars.
#[test]
fn bars_kept_and_nothing_to_do() {
    let mut s = score(meter(&[4], 4), 2);
    for bar in 0..2 {
        s.overwrite(
            bar,
            Duration::ZERO,
            chord(v(BaseValue::Half), p(Step::C, 5)),
        );
    }
    let same = MeterChange::new(meter(&[4], 4));
    assert_eq!(
        set_meter_command(s.doc(), s.bar(0), same, false),
        Ok(None),
        "there already"
    );
    let counted =
        MeterChange::with_grouping(meter(&[4], 4), BeatGrouping::new(&[3, 3, 2], 8).unwrap());
    assert_eq!(
        set_meter_command(s.doc(), s.bar(0), counted, false),
        Ok(Some(Command::ChangeMeter {
            bar: s.bar(0),
            change: Some(counted),
            mode: MeterMode::KeepBars,
        }))
    );
    set(&mut s, 0, "2/4", true);
    let bars = shown(&s);
    assert_eq!(bars.len(), 2);
    assert!(bars.iter().all(|bar| bar[0] == "0 C5 2"), "{bars:?}");
}

/// The time signature in the middle goes and the meter before it goes on; the first stays; and a
/// selected one that goes is not selected any more, while an undo selects nothing by itself (AH9).
#[test]
fn a_time_signature_is_taken_away() {
    let mut s = score(meter(&[4], 4), 6);
    set(&mut s, 3, "3/4", false);
    assert_eq!(s.doc().bars().len(), 7);
    assert_eq!(remove_meter_command(s.doc(), s.bar(0)), None, "the first");
    assert_eq!(remove_meter_command(s.doc(), s.bar(1)), None, "none there");
    // The bar's own ID names its barline, and a bar without a time signature has no target.
    let barline = std::num::NonZeroU64::new(s.bar(3).get()).unwrap();
    assert_eq!(s.doc().selectable(barline), Selected::Object(barline));
    let none = s.bar(1).meter_target();
    assert_eq!(s.doc().selectable(none), Selected::Object(none));
    let mut selection = time_signature(&s, 3);
    let at = BarIndex::new(3);
    assert_eq!(selection.bar_span(s.doc()), Some((at, at)));
    let command = remove_meter_command(s.doc(), s.bar(3)).unwrap();
    let change = s.editor.execute(&command).unwrap();
    assert_eq!(s.doc().meter_map().meter_changes().len(), 1);
    assert_eq!(s.doc().bars().len(), 6);
    assert!(selection.prune(s.doc(), &change));
    assert!(selection.is_empty());
    // An edit elsewhere leaves a selected time signature alone.
    let mut selection = time_signature(&s, 0);
    let change = s
        .editor
        .execute(&Command::AddBars { at, count: 1 })
        .unwrap();
    assert!(!selection.prune(s.doc(), &change));
}

/// *Group beats…* (AH10): only the selected bars, once each, not what the section says already,
/// the usual counting written out against a section's; different meters are not offered.
#[test]
fn beats_of_the_selected_bars() {
    let mut s = score(meter(&[7], 8), 4);
    let twos = BeatGrouping::new(&[2, 2, 3], 8).unwrap();
    let threes = BeatGrouping::new(&[3, 2, 2], 8).unwrap();
    let section = MeterChange::with_grouping(meter(&[7], 8), twos);
    let command = set_meter_command(s.doc(), s.bar(0), section, false)
        .unwrap()
        .unwrap();
    s.run(&command);
    let middle = bars(&s, 1, 2);
    assert_eq!(
        beats_of(s.doc(), &middle),
        Some((meter(&[7], 8), None)),
        "they follow their section"
    );
    assert_eq!(group_beats_commands(s.doc(), &middle, Some(twos)), []);
    let commands = group_beats_commands(s.doc(), &middle, Some(threes));
    assert_eq!(commands.len(), 2);
    for command in &commands {
        s.run(command);
    }
    assert_eq!(group_beats_commands(s.doc(), &middle, Some(threes)), []);
    assert_eq!(beats_of(s.doc(), &middle).unwrap().1, Some(threes));
    let sevens = parse_bar_grouping("7", &meter(&[7], 8)).unwrap();
    assert_eq!(group_beats_commands(s.doc(), &middle, sevens).len(), 2);
    // Back to the section's.
    for command in &group_beats_commands(s.doc(), &middle, None) {
        s.run(command);
    }
    assert_eq!(s.doc().meter_map().bar_groupings(), []);
    set(&mut s, 3, "3/4", false);
    assert_eq!(beats_of(s.doc(), &bars(&s, 2, 3)), None, "two meters");
    assert_eq!(beats_of(s.doc(), &Selection::None), None);
}

/// A free bar has no beats: it is passed over, and alone it offers nothing.
#[test]
fn free_bars_have_no_beats() {
    let s = score_with(
        meter(&[4], 4),
        Some(IrregularBar {
            length: d(2, 1),
            kind: BarKind::Free,
        }),
        2,
        0,
        Interval::new(0, orchestra_core_time::Rational::ZERO),
        Clef::TREBLE,
    );
    assert_eq!(beats_of(s.doc(), &bars(&s, 0, 0)), None);
    let both = bars(&s, 0, 1);
    assert_eq!(beats_of(s.doc(), &both), Some((meter(&[4], 4), None)));
    let grouping = BeatGrouping::new(&[3, 3, 2], 8).unwrap();
    assert_eq!(
        group_beats_commands(s.doc(), &both, Some(grouping)),
        [Command::SetBarGrouping {
            bar: s.bar(1),
            grouping: Some(grouping),
        }]
    );
}
