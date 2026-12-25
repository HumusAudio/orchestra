// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of tuplets in step input (SCALETTA F2.22c2c1, ADR-0066 M11–M12, precisions P2–P8):
//! making a tuplet at a caret, writing inside one, over one and past one, nesting, a new duration
//! inside one, and a tuplet of rests made plain rests again. The random cases are in the property
//! test of `step_input_tests` (its steps 6 and 7).
//!
//! The cases use the small documents of `step_input_tests` ([`score`]); a cell is shown as there,
//! with a `*` per tuplet an event is in ([`show`]): `"1/12 r8*"` is the second rest of a triplet
//! of eighths on beat 1.

use orchestra_core_time::Duration;

use crate::command::{Command, NewBody, NewEvent};
use crate::document::{DocumentError, Placement};
use crate::editor::CommandError;
use crate::event::{BaseValue, EventBody, RestValue, Tuplet};
use crate::id::{BarId, TupletId, VoiceId};
use crate::pitch::Step;
use crate::step_input_tests::{
    Score, cell, chord, meter, p, pitch_text, rest, score, v, value_text,
};
use crate::test_util::d;

/// The events of `voice` in `bar` as in `step_input_tests::show`, each followed by a `*` per
/// tuplet it is in (its depth).
fn show_in(s: &Score, voice: VoiceId, bar: BarId) -> Vec<String> {
    let (_, found) = s.doc().voice(voice).unwrap();
    s.doc()
        .events(voice, bar)
        .unwrap()
        .iter()
        .map(|placed| {
            let offset = placed.offset().as_rational();
            let at = if offset.is_zero() {
                "0".to_owned()
            } else {
                format!("{}/{}", offset.numerator(), offset.denominator())
            };
            let what = match placed.event().body() {
                EventBody::Rest(rest) => match rest.value() {
                    RestValue::WholeBar => "R".to_owned(),
                    RestValue::Value(value) => format!("r{}", value_text(value)),
                },
                EventBody::Chord(chord) => {
                    let notes: Vec<String> = chord.notes().map(|n| pitch_text(n.pitch())).collect();
                    format!("{} {}", notes.join("+"), value_text(chord.value()))
                }
            };
            // The depth: the tuplet links followed up from the event.
            let mut depth = 0;
            let mut next = placed.event().tuplet();
            while let Some(t) = next {
                depth += 1;
                next = found.tuplet(t).and_then(|tu| tu.parent());
            }
            format!("{at} {what}{}", "*".repeat(depth))
        })
        .collect()
}

/// [`show_in`] for the written voice's bar `bar`.
fn show(s: &Score, bar: u32) -> Vec<String> {
    show_in(s, s.voice, s.bar(bar))
}

/// The tuplet command at bar `bar`, offset `offset` of the written voice.
fn tuplet_at(s: &Score, bar: u32, offset: Duration, tuplet: Tuplet) -> Command {
    Command::OverwriteTuplet {
        at: Placement::new(s.voice, s.bar(bar), offset),
        tuplet,
        keep: None,
    }
}

/// `actual:normal` of `base`.
fn t(actual: u8, normal: u8, base: BaseValue) -> Tuplet {
    Tuplet::new(actual, normal, v(base)).unwrap()
}

/// The refusal of `command`, the document unchanged by it.
fn refused(s: &mut Score, command: &Command) -> CommandError {
    let before = s.doc().clone();
    let error = s.editor.execute(command).unwrap_err();
    assert!(s.doc().same_content(&before));
    error
}

/// The written voice's tuplets, by ID.
fn tuplets(s: &Score) -> Vec<TupletId> {
    let (_, found) = s.doc().voice(s.voice).unwrap();
    let mut ids: Vec<TupletId> = found.content.tuplets.keys().copied().collect();
    ids.sort_unstable();
    ids
}

/// An overwrite of the written voice at bar 0, `offset`.
fn entry(s: &Score, offset: Duration, body: NewBody) -> Command {
    Command::Overwrite(NewEvent {
        at: Placement::new(s.voice, s.bar(0), offset),
        body,
    })
}

/// A triplet of eighths on beat 1 of an empty 4/4 bar replaces the whole-bar rest: three triplet
/// rests, then a quarter and a half rest by the beats. One undo takes it all back.
#[test]
fn a_triplet_is_written_with_its_rests() {
    let mut s = score(meter(&[4], 4), 1);
    let original = s.doc().clone();
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    assert_eq!(
        show(&s, 0),
        cell(&["0 r8*", "1/12 r8*", "1/6 r8*", "1/4 r4", "1/2 r2"])
    );
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&original));
}

/// Writing inside a triplet (precisions P3, P6): at its start the entry goes into it; a quarter
/// takes two of its eighths; a sixteenth leaves a sixteenth rest aligned to the unit; a quarter on
/// its last eighth does not fit.
#[test]
fn entries_inside_a_tuplet_are_written_in_its_time() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::C, 5)),
    );
    assert_eq!(
        show(&s, 0),
        cell(&["0 C5 8*", "1/12 r8*", "1/6 r8*", "1/4 r4", "1/2 r2"])
    );
    s.overwrite(0, d(1, 12), chord(v(BaseValue::Quarter), p(Step::D, 5)));
    assert_eq!(
        show(&s, 0),
        cell(&["0 C5 8*", "1/12 D5 4*", "1/4 r4", "1/2 r2"])
    );
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Sixteenth), p(Step::E, 5)),
    );
    assert_eq!(
        show(&s, 0),
        cell(&["0 E5 16*", "1/24 r16*", "1/12 D5 4*", "1/4 r4", "1/2 r2"])
    );
    // A quarter on the last eighth of a fresh triplet would end after it.
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    let late = entry(&s, d(1, 6), chord(v(BaseValue::Quarter), p(Step::F, 5)));
    let error = refused(&mut s, &late);
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::DoesNotFitTuplet(_))
    ));
}

/// An entry starting before a tuplet removes it when it covers all of it, and is refused when it
/// covers part of it (precision P6). A whole-bar rest removes every tuplet of its bar.
#[test]
fn a_tuplet_goes_whole_or_refuses() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::C, 5)),
    );
    s.run(&tuplet_at(&s, 0, d(1, 4), t(3, 2, BaseValue::Eighth)));
    assert_eq!(tuplets(&s).len(), 1);
    // A dotted quarter from beat 1 reaches 3/8: two of the triplet's three eighths.
    let cut = entry(
        &s,
        Duration::ZERO,
        chord(
            crate::step_input_tests::dotted(BaseValue::Quarter),
            p(Step::D, 5),
        ),
    );
    let error = refused(&mut s, &cut);
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::OverwritesTuplet(_))
    ));
    // A half from beat 1 covers it all: it goes with its rests.
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::D, 5)));
    assert_eq!(show(&s, 0), cell(&["0 D5 2", "1/2 r2"]));
    assert_eq!(tuplets(&s), Vec::new());
    // A whole-bar rest over a bar with a tuplet.
    s.run(&tuplet_at(&s, 0, d(1, 2), t(3, 2, BaseValue::Eighth)));
    s.overwrite(0, Duration::ZERO, NewBody::Rest(RestValue::WholeBar));
    assert_eq!(show(&s, 0), cell(&["0 R"]));
    assert_eq!(tuplets(&s), Vec::new());
}

/// A tuplet may not cross the barline (ADR-0066 M11); at the end of the score it adds a bar, as an
/// entry does.
#[test]
fn a_tuplet_stays_in_its_bar() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::C, 5)));
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Quarter), p(Step::D, 5)));
    // A triplet of quarters (a half) on beat 4.
    let across = tuplet_at(&s, 0, d(3, 4), t(3, 2, BaseValue::Quarter));
    let error = refused(&mut s, &across);
    assert_eq!(
        error,
        CommandError::Document(DocumentError::TupletCrossesBarline)
    );
    // At the end of the score: a new bar, the triplet at its start.
    s.run(&tuplet_at(&s, 0, d(1, 1), t(3, 2, BaseValue::Quarter)));
    assert_eq!(s.doc().bars().len(), 2);
    assert_eq!(
        show(&s, 1),
        cell(&["0 r4*", "1/6 r4*", "1/3 r4*", "1/2 r2"])
    );
}

/// A tuplet made inside a tuplet is nested in it (precision P4): a triplet of eighths on the first
/// quarter of a triplet of quarters takes that quarter's place; one that would end after its
/// parent is refused.
#[test]
fn a_tuplet_inside_a_tuplet_is_nested() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    assert_eq!(
        show(&s, 0),
        cell(&[
            "0 r8**",
            "1/18 r8**",
            "1/9 r8**",
            "1/6 r4*",
            "1/3 r4*",
            "1/2 r2"
        ])
    );
    // A triplet of quarters (a third of a whole note in the parent's time) on the parent's last
    // quarter, which leaves a sixth.
    let deep = tuplet_at(&s, 0, d(1, 3), t(3, 2, BaseValue::Quarter));
    let error = refused(&mut s, &deep);
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::DoesNotFitTuplet(_))
    ));
}

/// A new duration inside a tuplet (precision P8): longer, it takes the next member; shorter, the
/// space it frees gets rests aligned to the unit.
#[test]
fn a_new_duration_inside_a_tuplet() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::C, 5)),
    );
    let event = s.event_at(0, Duration::ZERO);
    s.run(&Command::ChangeDuration {
        event,
        value: v(BaseValue::Quarter),
    });
    assert_eq!(
        show(&s, 0),
        cell(&["0 C5 4*", "1/6 r8*", "1/4 r4", "1/2 r2"])
    );
    s.run(&Command::ChangeDuration {
        event,
        value: v(BaseValue::Sixteenth),
    });
    assert_eq!(
        show(&s, 0),
        cell(&[
            "0 C5 16*",
            "1/24 r16*",
            "1/12 r8*",
            "1/6 r8*",
            "1/4 r4",
            "1/2 r2"
        ])
    );
}

/// A tuplet of rests becomes plain rests (precision P7): by the beats at the top level, a
/// whole-bar rest when it filled the bar alone, aligned to the parent's unit when nested; one with
/// a note is refused.
#[test]
fn a_tuplet_of_rests_becomes_plain_rests() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    let triplet = tuplets(&s)[0];
    s.run(&Command::ClearTuplet(triplet));
    assert_eq!(show(&s, 0), cell(&["0 r4", "1/4 r4", "1/2 r2"]));
    assert_eq!(tuplets(&s), Vec::new());

    // A triplet of halves fills the bar alone: a whole-bar rest.
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(&s, 0, Duration::ZERO, t(3, 2, BaseValue::Half)));
    let triplet = tuplets(&s)[0];
    s.run(&Command::ClearTuplet(triplet));
    assert_eq!(show(&s, 0), cell(&["0 R"]));

    // Nested: the inner triplet becomes a quarter rest of the outer one.
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    let inner = tuplets(&s)[1];
    s.run(&Command::ClearTuplet(inner));
    assert_eq!(
        show(&s, 0),
        cell(&["0 r4*", "1/6 r4*", "1/3 r4*", "1/2 r2"])
    );

    // With a note it stays.
    let outer = tuplets(&s)[0];
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::G, 4)),
    );
    let error = refused(&mut s, &Command::ClearTuplet(outer));
    assert_eq!(
        error,
        CommandError::Document(DocumentError::TupletHasNotes(outer))
    );
}

/// A rest entered inside a tuplet stays in it, and a caret inside an event refuses the tuplet
/// command as it refuses an entry.
#[test]
fn rests_and_refusals_of_the_tuplet_command() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    s.overwrite(0, d(1, 12), rest(v(BaseValue::Eighth)));
    assert_eq!(
        show(&s, 0),
        cell(&["0 r8*", "1/12 r8*", "1/6 r8*", "1/4 r4", "1/2 r2"])
    );
    s.overwrite(0, d(1, 4), chord(v(BaseValue::Half), p(Step::A, 4)));
    let inside = tuplet_at(&s, 0, d(1, 2), t(3, 2, BaseValue::Eighth));
    let error = refused(&mut s, &inside);
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::InsideEvent(_))
    ));
}

/// The event at `offset` of the written voice's bar `bar`, the first that starts there.
fn event_at(s: &Score, bar: u32, offset: Duration) -> crate::id::EventId {
    s.doc()
        .events(s.voice, s.bar(bar))
        .unwrap()
        .iter()
        .find(|placed| placed.offset() == offset && placed.event().grace().is_none())
        .map(|placed| placed.event().id())
        .unwrap()
}

/// [`tuplet_at`] keeping the event that starts there as the first member (precision T1).
fn tuplet_keeping(s: &Score, bar: u32, offset: Duration, tuplet: Tuplet) -> Command {
    Command::OverwriteTuplet {
        at: Placement::new(s.voice, s.bar(bar), offset),
        tuplet,
        keep: Some(event_at(s, bar, offset)),
    }
}

/// A selected chord becomes the first member of a tuplet of its own value (F2.22c2c2,
/// precisions P5 and T1): it keeps its ID, and so its stem choice, while the next quarter is
/// overwritten by the tuplet's rests. One undo gives the chord back as it was.
#[test]
fn a_kept_chord_becomes_the_first_member() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::C, 5)),
    );
    s.overwrite(0, d(1, 4), chord(v(BaseValue::Quarter), p(Step::D, 5)));
    let kept = event_at(&s, 0, Duration::ZERO);
    s.run(&Command::SetStem {
        events: vec![kept],
        direction: Some(crate::stem::StemDirection::Up),
    });
    let before = s.doc().clone();
    s.run(&tuplet_keeping(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    assert_eq!(
        show(&s, 0),
        cell(&["0 C5 4*", "1/6 r4*", "1/3 r4*", "1/2 r2"])
    );
    assert_eq!(event_at(&s, 0, Duration::ZERO), kept);
    assert_eq!(s.doc().stem(kept), Some(crate::stem::StemDirection::Up));
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// A kept rest inside a tuplet nests the new tuplet there, the rest still first (precisions P4,
/// T1); a kept event of another value, and a whole-bar rest, are refused (precision T3).
#[test]
fn a_kept_event_nests_or_refuses() {
    let mut s = score(meter(&[4], 4), 1);
    // A whole-bar rest has no value to be the unit.
    s.overwrite(0, Duration::ZERO, NewBody::Rest(RestValue::WholeBar));
    let whole = tuplet_keeping(&s, 0, Duration::ZERO, t(3, 2, BaseValue::Quarter));
    let error = refused(&mut s, &whole);
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::NotTupletStart(_))
    ));
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    let kept = event_at(&s, 0, Duration::ZERO);
    s.run(&tuplet_keeping(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    assert_eq!(
        show(&s, 0),
        cell(&["0 r4**", "1/9 r4**", "2/9 r4**", "1/3 r4*", "1/2 r2"])
    );
    assert_eq!(event_at(&s, 0, Duration::ZERO), kept);
    // The half rest at beat 3 is no eighth.
    let wrong = tuplet_keeping(&s, 0, d(1, 2), t(3, 2, BaseValue::Eighth));
    let error = refused(&mut s, &wrong);
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::NotTupletStart(_))
    ));
}

/// [`crate::holds_only_rests`] (precision T6): a fresh tuplet holds only rests, its parent too;
/// a note inside the nested one makes both answer no.
#[test]
fn a_tuplet_of_rests_is_recognised() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Eighth),
    ));
    let all = tuplets(&s);
    assert!(all.iter().all(|&id| crate::holds_only_rests(s.doc(), id)));
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::C, 5)),
    );
    assert!(all.iter().all(|&id| !crate::holds_only_rests(s.doc(), id)));
}

/// The caret after an entry inside a triplet moves by the entry's length in the tuplet's time (a
/// triplet quarter: a sixth), so three letters fill the triplet one after the other (the bug found
/// by the `score-window-tuplet` screenshot of F2.22c2c2: the caret moved by a quarter and the
/// second letter fell inside the next member).
#[test]
fn the_caret_walks_a_tuplet_in_its_time() {
    let mut s = score(meter(&[4], 4), 1);
    s.run(&tuplet_at(
        &s,
        0,
        Duration::ZERO,
        t(3, 2, BaseValue::Quarter),
    ));
    let mut caret = crate::Caret {
        voice: s.voice,
        bar: s.bar(0),
        offset: Duration::ZERO,
    };
    for step in [Step::C, Step::D, Step::E] {
        s.overwrite(0, caret.offset, chord(v(BaseValue::Quarter), p(step, 5)));
        caret = caret.after(s.doc(), v(BaseValue::Quarter)).unwrap();
    }
    assert_eq!(
        show(&s, 0),
        cell(&["0 C5 4*", "1/6 D5 4*", "1/3 E5 4*", "1/2 r2"])
    );
    assert_eq!(caret.offset, d(1, 2));
}
