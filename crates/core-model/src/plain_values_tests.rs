// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of tuplets turned into plain values (SCALETTA F2.22d2a, ADR-0066 precision V8). The random
//! cases are step 10 of the property test of `step_input_tests`.

use orchestra_core_time::Duration;

use crate::command::{Command, NewBody, NewEvent};
use crate::document::{DocumentError, Placement};
use crate::editor::CommandError;
use crate::event::{BaseValue, NoteValue, Tuplet};
use crate::id::{EventId, NoteId, TupletId};
use crate::pitch::Step;
use crate::step_input_tests::{Score, cell, chord, meter, p, score, show, v};
use crate::test_util::d;
use crate::{
    Grace, GraceAttach, GraceKind, MarkSpec, SlurPlacement, StemDirection, plain_value_runs,
};

/// A tuplet of `actual` notes in the time of `normal` eighths at `offset` of bar `bar`, filled
/// with the steps from C5 up; answers its members.
fn tuplet(
    s: &mut Score,
    bar: u32,
    offset: Duration,
    (actual, normal): (u8, u8),
    step: Duration,
) -> Vec<EventId> {
    s.run(&Command::OverwriteTuplet {
        at: Placement::new(s.voice, s.bar(bar), offset),
        tuplet: Tuplet::new(actual, normal, v(BaseValue::Eighth)).unwrap(),
        keep: None,
    });
    let mut at = offset;
    let mut out = Vec::new();
    for i in 0..actual {
        let pitch = p(Step::from_index(i64::from(i % 7)), 5);
        s.overwrite(bar, at, chord(v(BaseValue::Eighth), pitch));
        out.push(s.event_at(bar, at));
        at = at.checked_add(step).unwrap();
    }
    out
}

/// A triplet of eighths at `offset`.
fn triplet(s: &mut Score, bar: u32, offset: Duration) -> Vec<EventId> {
    tuplet(s, bar, offset, (3, 2), d(1, 12))
}

/// The only run of `events`, as the command.
fn command(s: &Score, events: &[EventId]) -> Command {
    let mut runs = plain_value_runs(s.doc(), events);
    assert_eq!(runs.len(), 1);
    Command::PlainValues(runs.remove(0))
}

/// The bar shown.
fn shown(s: &Score, bar: u32) -> Vec<String> {
    show(s.doc(), s.voice, s.bar(bar))
}

/// The first notehead of an event.
fn note(s: &Score, event: EventId) -> NoteId {
    let found = s.doc().event(event).unwrap();
    found.event().chord().unwrap().notes().next().unwrap().id()
}

/// Three triplet eighths become three plain eighths, which overwrite the quarter after them and
/// leave a rest before the next one (V8); IDs, a slur, a stem choice stay; one undo step.
#[test]
fn a_triplet_grows_over_what_follows() {
    let mut s = score(meter(&[4], 4), 1);
    let members = triplet(&mut s, 0, Duration::ZERO);
    for (offset, step) in [(d(1, 4), Step::G), (d(1, 2), Step::A)] {
        s.overwrite(0, offset, chord(v(BaseValue::Quarter), p(step, 4)));
    }
    s.run(&Command::AddMark(MarkSpec::Slur {
        start: members[0],
        end: members[2],
        placement: SlurPlacement::Auto,
    }));
    s.run(&Command::SetStem {
        events: vec![members[1]],
        direction: Some(StemDirection::Up),
    });
    let before = s.doc().clone();
    let steps = s.editor.undo_steps();
    // One member is enough to name the tuplet.
    let command = command(&s, &members[1..2]);
    s.run(&command);
    assert_eq!(
        shown(&s, 0),
        cell(&[
            "0 C5 8", "1/8 D5 8", "1/4 E5 8", "3/8 r8", "1/2 A4 4", "3/4 r4"
        ])
    );
    assert_eq!(s.event_at(0, d(1, 4)), members[2]);
    assert_eq!(s.doc().slurs_at(members[2]).len(), 1);
    assert_eq!(s.doc().stem(members[1]), Some(StemDirection::Up));
    assert!(s.doc().voice(s.voice).unwrap().1.content.tuplets.is_empty());
    assert_eq!(s.editor.undo_steps(), steps + 1);
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// Triplets that follow one another are one run: nothing of them is lost, and at the end of the
/// score a bar is added. An eighth across the barline would be tied.
#[test]
fn adjacent_triplets_are_written_one_after_the_other() {
    let mut s = score(meter(&[2], 4), 1);
    let mut members = triplet(&mut s, 0, Duration::ZERO);
    members.extend(triplet(&mut s, 0, d(1, 4)));
    let command = command(&s, &members);
    s.run(&command);
    assert_eq!(
        shown(&s, 0),
        cell(&["0 C5 8", "1/8 D5 8", "1/4 E5 8", "3/8 C5 8"])
    );
    assert_eq!(shown(&s, 1), cell(&["0 D5 8", "1/8 E5 8", "1/4 r4"]));
}

/// A member that crosses the barline becomes two tied notes, the first with its ID.
#[test]
fn a_member_across_the_barline_is_tied() {
    let mut s = score(meter(&[5], 16), 2);
    let members = triplet(&mut s, 0, d(1, 16));
    let command = command(&s, &members);
    s.run(&command);
    // 1/16 + 1/8 + 1/8 fills the bar of five sixteenths exactly; the third eighth is in the next.
    assert_eq!(shown(&s, 0), cell(&["0 r16", "1/16 C5 8", "3/16 D5 8"]));
    assert_eq!(shown(&s, 1)[0], "0 E5 8");

    // From the start of the bar the third eighth crosses the barline.
    let mut s = score(meter(&[5], 16), 2);
    let members = triplet(&mut s, 0, Duration::ZERO);
    let command = self::command(&s, &members);
    s.run(&command);
    assert_eq!(shown(&s, 0), cell(&["0 C5 8", "1/8 D5 8", "1/4 E5 16~"]));
    assert_eq!(shown(&s, 1)[0], "0 E5 16");
    assert_eq!(s.event_at(0, d(1, 4)), members[2]);
}

/// A duplet of 6/8 takes less room as plain values: the rest of its span is a rest.
#[test]
fn a_duplet_leaves_a_rest() {
    let mut s = score(meter(&[6], 8), 1);
    let members = tuplet(&mut s, 0, Duration::ZERO, (2, 3), d(3, 16));
    let command = command(&s, &members);
    s.run(&command);
    assert_eq!(
        shown(&s, 0),
        cell(&["0 C5 8", "1/8 D5 8", "1/4 r8", "3/8 r4."])
    );
}

/// The outermost tuplet goes with what is nested in it; grace notes follow their event.
#[test]
fn nested_tuplets_and_grace_notes() {
    let mut s = score(meter(&[4], 4), 1);
    let members = triplet(&mut s, 0, Duration::ZERO);
    // A triplet nested on the second member (an eighth's room: three sixteenths).
    s.run(&Command::OverwriteTuplet {
        at: Placement::new(s.voice, s.bar(0), d(1, 12)),
        tuplet: Tuplet::new(3, 2, v(BaseValue::Sixteenth)).unwrap(),
        keep: None,
    });
    for (offset, attach) in [
        (d(1, 6), GraceAttach::Before),
        (d(1, 4), GraceAttach::After),
    ] {
        s.run(&Command::EnterEvent(NewEvent {
            at: Placement::new(s.voice, s.bar(0), offset),
            body: NewBody::Chord {
                value: v(BaseValue::Eighth),
                pitches: vec![p(Step::B, 5)],
                grace: Some(Grace {
                    kind: GraceKind::Acciaccatura,
                    attach,
                }),
            },
        }));
    }
    let nested = s.event_at(0, d(1, 12));
    let command = command(&s, &[nested]);
    s.run(&command);
    // C, three sixteenth rests, then E between its two grace notes.
    assert_eq!(
        shown(&s, 0),
        cell(&[
            "0 C5 8",
            "1/8 r16",
            "3/16 r16",
            "1/4 r16",
            "5/16 B5 8",
            "5/16 E5 8",
            "7/16 B5 8",
            "7/16 r16",
            "1/2 r2",
        ])
    );
    assert_eq!(s.event_at(0, d(5, 16)), members[2]);
}

/// A tuplet that would be cut refuses the whole command; tuplets with something between them are
/// two runs, and one command cannot take both.
#[test]
fn refusals_and_runs() {
    let mut s = score(meter(&[4], 4), 1);
    let first = triplet(&mut s, 0, Duration::ZERO);
    let second = triplet(&mut s, 0, d(1, 4));
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Quarter), p(Step::C, 4)));
    let third = triplet(&mut s, 0, d(3, 4));
    let before = s.doc().clone();
    let refused = |s: &mut Score, command: &Command| {
        let CommandError::Document(error) = s.editor.execute(command).unwrap_err() else {
            panic!("a document error");
        };
        error
    };
    let alone = command(&s, &first);
    assert!(matches!(
        refused(&mut s, &alone),
        DocumentError::OverwritesTuplet(_)
    ));
    // The selection's order does not matter.
    let all: Vec<EventId> = [&third[..], &second, &first].concat();
    let runs = plain_value_runs(s.doc(), &all);
    let sizes: Vec<usize> = runs.iter().map(Vec::len).collect();
    assert_eq!(sizes, [2, 1]);
    let apart: Vec<TupletId> = runs.concat();
    assert_eq!(
        refused(&mut s, &Command::PlainValues(apart)),
        DocumentError::TupletsApart
    );
    assert!(s.doc().same_content(&before));
    // Nothing outside tuplets.
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::C, 5)));
    let plain = s.event_at(0, Duration::ZERO);
    assert_eq!(plain_value_runs(s.doc(), &[plain]).len(), 0);
}

/// A tie into the tuplet, between its members and out of it to a note that is overwritten: the
/// first two stay, the last goes with its note.
#[test]
fn ties_follow_the_notes() {
    let mut s = score(meter(&[4], 4), 1);
    let quarter = |step| chord(v(BaseValue::Quarter), p(step, 5));
    s.overwrite(0, Duration::ZERO, quarter(Step::C));
    let members = triplet(&mut s, 0, d(1, 4));
    s.overwrite(0, d(1, 2), quarter(Step::E));
    let before = s.event_at(0, Duration::ZERO);
    let notes = vec![note(&s, before), note(&s, members[2])];
    s.run(&Command::TieForward { notes });
    let command = command(&s, &members);
    s.run(&command);
    assert_eq!(
        shown(&s, 0),
        cell(&[
            "0 C5 4~", "1/4 C5 8", "3/8 D5 8", "1/2 E5 8", "5/8 r8", "3/4 r4"
        ])
    );
}

/// The dotted unit keeps its dot: every written value stays as it is.
#[test]
fn dotted_values_stay_dotted() {
    let mut s = score(meter(&[4], 4), 1);
    let unit = NoteValue::new(BaseValue::Eighth, 1).unwrap();
    s.run(&Command::OverwriteTuplet {
        at: Placement::new(s.voice, s.bar(0), Duration::ZERO),
        tuplet: Tuplet::new(2, 3, unit).unwrap(),
        keep: None,
    });
    let first = s.event_at(0, Duration::ZERO);
    let command = command(&s, &[first]);
    s.run(&command);
    assert_eq!(shown(&s, 0)[..2], cell(&["0 r8.", "3/16 r8."]));
}
