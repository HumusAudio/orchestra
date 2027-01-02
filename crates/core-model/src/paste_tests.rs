// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the fragment and of its paste (SCALETTA F2C.01a, ADR-0070): a case for every rule that
//! the model answers for (CP1–CP8, CP10), and a property test that copies random selections of
//! random scores and pastes them at random places (CP12). Random pastes mixed with the other commands
//! are step 19 of the property test of `step_input_tests`.

use std::sync::Arc;

use orchestra_core_time::{
    BarIndex, BarKind, Duration, IrregularBar, Meter, MeterChange, MeterMap, Rational, Tempo,
};
use proptest::prelude::*;

use crate::bar_repeat::BarRepeatSpan;
use crate::change::ChangeSet;
use crate::command::{Command, NewBody};
use crate::command_tests::{OPS, expected_refusal, random_command};
use crate::document::{Document, DocumentBuilder, DocumentError, Placement};
use crate::dynamic::{DynamicLevel, DynamicMark, DynamicPlacement, HairpinShape};
use crate::editor::{CommandError, Editor};
use crate::editor_tests::{assert_consistent, rich};
use crate::event::{BaseValue, NoteValue, RestValue, Tie, Tuplet};
use crate::fragment::{
    EventPlace, Fragment, FragmentBody, FragmentKind, FragmentRepeat, FragmentTie, NotePlace,
    VoicePlace,
};
use crate::id::{EventId, StaffId, VoiceId};
use crate::marking::{
    Articulation, ArticulationSet, Fermata, Grace, GraceAttach, GraceKind, PerformanceOffsets,
};
use crate::marks::{Clef, ScorePoint};
use crate::ottava::OttavaKind;
use crate::paste::PastePlace;
use crate::pitch::{Interval, Key, Mode, Step};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::slur::SlurPlacement;
use crate::stem::StemDirection;
use crate::step_input::{Caret, staff_voice};
use crate::step_input_tests::{
    Score, cell, chord, dotted, meter, p, rest, score, score_with, show, staff_of, v,
};
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;
use crate::validate::Violation;

// ------------------------------------------------------------------------------------------------
// Helpers
// ------------------------------------------------------------------------------------------------

/// A quarter note.
const QUARTER: NoteValue = NoteValue::plain(BaseValue::Quarter);

/// A score of `bars` bars of 4/4 whose content `fill` writes with the builder: the written voice and
/// the second instrument's are the first ones of the two instruments.
fn built(bars: usize, fill: impl FnOnce(&mut DocumentBuilder, VoiceId, &[crate::BarId])) -> Score {
    let meters = MeterMap::new(MeterChange::new(meter(&[4], 4))).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
    let initial = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let key = Key::traditional(0, Mode::Major).unwrap();
    let mut builder = DocumentBuilder::new(meters, initial, key).unwrap();
    let ids: Vec<crate::BarId> = (0..bars).map(|_| builder.add_bar().unwrap()).collect();
    let mut first_voice = |name: &str| {
        let unison = Interval::new(0, Rational::ZERO);
        let track = builder
            .add_instrument_track(name, unison, &[Clef::TREBLE])
            .unwrap();
        let track = builder.document().track(track).unwrap();
        track.instrument().voices()[0].id()
    };
    let (voice, other) = (first_voice("Main"), first_voice("Second"));
    fill(&mut builder, voice, &ids);
    Score {
        editor: Editor::new(builder.build().unwrap()),
        voice,
        other,
    }
}

/// The selection of the events of the written voice at these (bar, offset).
fn events(s: &Score, at: &[(u32, Duration)]) -> Selection {
    Selection::Objects(
        at.iter()
            .map(|&(bar, offset)| Selected::Event(s.event_at(bar, offset)))
            .collect(),
    )
}

/// The range of the bars `from..=to` over the staves of these two voices.
fn range(doc: &Document, from: (VoiceId, u32), to: (VoiceId, u32)) -> BarRange {
    let at = |(voice, bar): (VoiceId, u32)| BarCell {
        staff: doc.voice(voice).unwrap().1.home_staff(),
        bar: doc.bars().id_at(BarIndex::new(bar)).unwrap(),
    };
    BarRange {
        anchor: at(from),
        focus: at(to),
    }
}

/// Bars `from..=to` of the written voice's staff, copied.
fn bars(s: &Score, from: u32, to: u32) -> Fragment {
    let range = range(s.doc(), (s.voice, from), (s.voice, to));
    Fragment::copy(s.doc(), &Selection::Range(range)).unwrap()
}

/// The command that pastes `fragment` in the first voice of `staff`.
fn paste_on(s: &Score, staff: StaffId, bar: u32, offset: Duration, fragment: &Fragment) -> Command {
    Command::Paste {
        at: PastePlace {
            staff,
            rank: 0,
            bar: s.bar(bar),
            offset,
        },
        fragment: Arc::new(fragment.clone()),
    }
}

/// Pastes `fragment` on the written staff; checks the document, the undo and the redo.
fn paste(s: &mut Score, bar: u32, offset: Duration, fragment: &Fragment) -> ChangeSet {
    let command = paste_on(s, staff_of(s), bar, offset, fragment);
    done(s, &command)
}

/// Runs `command`; checks the document, the undo and the redo, and that it is one step.
fn done(s: &mut Score, command: &Command) -> ChangeSet {
    let before = s.doc().clone();
    let steps = s.editor.undo_steps();
    let changes = s.editor.execute(command).unwrap();
    assert_eq!(s.editor.undo_steps(), steps + 1);
    s.doc().validate().unwrap();
    assert_consistent(s.doc());
    let after = s.doc().clone();
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
    s.editor.redo().unwrap().unwrap();
    assert!(s.doc().same_content(&after));
    changes
}

/// The refusal of `command`, which must change nothing.
fn refused(s: &mut Score, command: &Command) -> CommandError {
    let before = s.doc().clone();
    let error = s.editor.execute(command).unwrap_err();
    assert!(s.doc().same_content(&before));
    error
}

/// The refusal of a paste on the written staff.
fn paste_refused(s: &mut Score, bar: u32, offset: Duration, fragment: &Fragment) -> DocumentError {
    let command = paste_on(s, staff_of(s), bar, offset, fragment);
    match refused(s, &command) {
        CommandError::Document(error) => error,
        other => panic!("another kind of refusal: {other:?}"),
    }
}

/// Bar `bar` of `voice`, shown.
fn bar_of(s: &Score, voice: VoiceId, bar: u32) -> Vec<String> {
    show(s.doc(), voice, s.bar(bar))
}

/// Four quarters C D E F in bar `bar` of the written voice.
fn four_quarters(s: &mut Score, bar: u32) {
    for (i, step) in (0..).zip([Step::C, Step::D, Step::E, Step::F]) {
        s.overwrite(bar, d(i, 4), chord(QUARTER, p(step, 4)));
    }
}

/// The dynamics of the document as (bar, level), in order.
fn dynamics(s: &Score) -> Vec<(u32, DynamicMark)> {
    let doc = s.doc();
    doc.instruments()
        .flat_map(crate::Instrument::dynamics)
        .map(|x| {
            let bar = doc.bars().index_of(x.at().bar).unwrap().get();
            (bar, x.mark().clone())
        })
        .collect()
}

// ------------------------------------------------------------------------------------------------
// What is copied (CP1, CP3)
// ------------------------------------------------------------------------------------------------

/// A passage is copied with its rests and knows no barline; it overwrites its own voice from the
/// place given, the music after it stays (CP1, CP2, CP4).
#[test]
fn a_passage_overwrites_its_voice() {
    let mut s = score(meter(&[4], 4), 3);
    four_quarters(&mut s, 0);
    s.overwrite(1, Duration::ZERO, chord(v(BaseValue::Half), p(Step::G, 4)));
    let chosen = events(&s, &[(0, d(3, 4)), (1, Duration::ZERO), (1, d(1, 2))]);
    let fragment = Fragment::copy(s.doc(), &chosen).unwrap();
    assert_eq!(fragment.kind, FragmentKind::Passage { length: d(5, 4) });
    // The selection's order does not matter.
    let other_way = events(&s, &[(1, d(1, 2)), (0, d(3, 4)), (1, Duration::ZERO)]);
    assert_eq!(Fragment::copy(s.doc(), &other_way).unwrap(), fragment);

    let short = Fragment::copy(s.doc(), &events(&s, &[(0, d(1, 4)), (0, d(1, 2))])).unwrap();
    paste(&mut s, 1, Duration::ZERO, &short);
    assert_eq!(
        bar_of(&s, s.voice, 1),
        cell(&["0 D4 4", "1/4 E4 4", "1/2 r2"])
    );
    // The gaps before and after it become rests.
    paste(&mut s, 2, d(1, 4), &short);
    assert_eq!(
        bar_of(&s, s.voice, 2),
        cell(&["0 r4", "1/4 D4 4", "1/2 E4 4", "3/4 r4"])
    );
    // The other instrument did not change: its bars never had a rest.
    assert_eq!(bar_of(&s, s.other, 1), cell(&[]));
}

/// The refusals of Copy (CP1).
#[test]
fn what_cannot_be_copied() {
    let mut s = score(meter(&[4], 4), 2);
    four_quarters(&mut s, 0);
    let copy = |s: &Score, selection: &Selection| Fragment::copy(s.doc(), selection).unwrap_err();
    assert_eq!(copy(&s, &Selection::None), DocumentError::NothingToCopy);
    // A hole between the two.
    let hole = events(&s, &[(0, Duration::ZERO), (0, d(1, 2))]);
    assert_eq!(copy(&s, &hole), DocumentError::NotAPassage);
    // Two voices.
    let one = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO)])).unwrap();
    let there = s.doc().voice(s.other).unwrap().1.home_staff();
    let command = paste_on(&s, there, 0, d(1, 4), &one);
    done(&mut s, &command);
    let other = s.doc().events(s.other, s.bar(0)).unwrap()[1].event().id();
    let two = Selection::Objects(vec![
        Selected::Event(s.event_at(0, Duration::ZERO)),
        Selected::Event(other),
    ]);
    assert_eq!(copy(&s, &two), DocumentError::NotAPassage);
}

/// Only some noteheads of a chord are copied when only they are selected; a tie to a note left out is
/// dropped.
#[test]
fn some_notes_of_a_chord() {
    let mut notes = Vec::new();
    let s = built(1, |b, voice, bars| {
        let first = b
            .add_chord(
                Placement::new(voice, bars[0], Duration::ZERO),
                QUARTER,
                &[p(Step::C, 4), p(Step::E, 4)],
            )
            .unwrap();
        let second = b
            .add_chord(
                Placement::new(voice, bars[0], d(1, 4)),
                QUARTER,
                &[p(Step::C, 4), p(Step::E, 4)],
            )
            .unwrap();
        for (from, to) in first.notes.iter().zip(&second.notes) {
            b.set_tie(*from, Tie::To(*to)).unwrap();
        }
        notes = vec![first.notes[0], first.notes[1], second.notes[1]];
    });
    let selection = Selection::Objects(notes.iter().map(|n| Selected::Note(*n)).collect());
    let fragment = Fragment::copy(s.doc(), &selection).unwrap();
    let ties: Vec<Vec<FragmentTie>> = fragment.staves[0].voices[0]
        .events
        .iter()
        .map(|event| match &event.body {
            FragmentBody::Chord(chord) => chord.notes.iter().map(|n| n.tie).collect(),
            _ => Vec::new(),
        })
        .collect();
    let place = NotePlace {
        event: EventPlace {
            voice: VoicePlace { staff: 0, voice: 0 },
            event: 1,
        },
        note: 0,
    };
    // The C's tie lost its target; the E's goes to the only note of the second chord.
    assert_eq!(
        ties,
        vec![
            vec![FragmentTie::None, FragmentTie::To(place)],
            vec![FragmentTie::None],
        ]
    );
}

/// Markings, offsets, graces, stem, tie and slur go with the music (CP3). Graces alone are not music to
/// copy.
#[test]
fn everything_on_the_notes_is_copied() {
    let articulations = ArticulationSet::EMPTY.with(Articulation::Staccato);
    let offsets = PerformanceOffsets {
        velocity: 7,
        ..PerformanceOffsets::default()
    };
    let mut grace_event = None;
    let mut s = built(3, |b, voice, bars| {
        let grace = |attach| Grace {
            kind: GraceKind::Acciaccatura,
            attach,
        };
        let eighth = v(BaseValue::Eighth);
        let at = |offset| Placement::new(voice, bars[0], offset);
        let before = b
            .add_grace_chord(
                at(Duration::ZERO),
                grace(GraceAttach::Before),
                eighth,
                &[p(Step::B, 3)],
            )
            .unwrap();
        grace_event = Some(before.event);
        let first = b
            .add_chord(at(Duration::ZERO), v(BaseValue::Half), &[p(Step::C, 4)])
            .unwrap();
        let second = b
            .add_chord(at(d(1, 2)), v(BaseValue::Half), &[p(Step::C, 4)])
            .unwrap();
        b.add_grace_chord(
            at(d(1, 1)),
            grace(GraceAttach::After),
            eighth,
            &[p(Step::D, 4)],
        )
        .unwrap();
        b.set_articulations(first.event, articulations).unwrap();
        b.set_offsets(first.notes[0], offsets).unwrap();
        b.set_tie(first.notes[0], Tie::To(second.notes[0])).unwrap();
        b.set_fermata(second.event, Some(Fermata::Normal)).unwrap();
        b.add_slur(first.event, second.event, SlurPlacement::Above)
            .unwrap();
    });
    let stemmed = s.event_at(0, Duration::ZERO);
    s.run(&Command::SetStem {
        events: vec![stemmed],
        direction: Some(StemDirection::Down),
    });
    let only_grace = Selection::Objects(vec![Selected::Event(grace_event.unwrap())]);
    assert_eq!(
        Fragment::copy(s.doc(), &only_grace),
        Err(DocumentError::NothingToCopy)
    );
    let chosen = events(&s, &[(0, Duration::ZERO), (0, d(1, 2))]);
    let fragment = Fragment::copy(s.doc(), &chosen).unwrap();
    // At the start of a bar: the same bar.
    paste(&mut s, 2, Duration::ZERO, &fragment);
    let copied = bars(&s, 2, 2);
    assert_eq!(copied, bars(&s, 0, 0));
    assert_eq!(copied.slurs.len(), 1);
    assert_eq!(copied.staves[0].voices[0].events.len(), 4);
    // Across the barline: the second note is cut in two; its Nachschlag and the slur's end go to
    // the last part, its fermata stays on the first (ADR-0026 R5).
    paste(&mut s, 1, d(1, 4), &fragment);
    let (voice, doc) = (s.voice, s.doc());
    assert_eq!(
        bar_of(&s, voice, 1),
        cell(&["0 r4", "1/4 B3 8", "1/4 C4 2~", "3/4 C4 4~"])
    );
    let last = doc.events(voice, s.bar(2)).unwrap();
    assert_eq!(last[1].event().grace().unwrap().attach, GraceAttach::After);
    assert_eq!(last[1].offset(), d(1, 4));
    let first = doc.event(s.event_at(1, d(1, 4))).unwrap();
    let note = first.event().chord().unwrap().notes().next().unwrap();
    assert_eq!(note.offsets(), offsets);
    assert_eq!(
        first.event().chord().unwrap().articulations(),
        articulations
    );
    assert_eq!(doc.stem(first.event().id()), Some(StemDirection::Down));
    let split = doc.event(s.event_at(1, d(3, 4))).unwrap();
    assert!(split.event().fermata().is_some());
    assert!(last[0].event().fermata().is_none());
    let slur = doc.slurs_at(first.event().id())[0];
    assert_eq!(doc.slur(slur).unwrap().1.end(), last[0].event().id());
}

/// A bar with more music than it has room for is not copied (CP1), as a range or as a passage.
#[test]
fn an_overfull_bar_is_not_copied() {
    let s = built(2, |b, voice, bars| {
        b.add_chord(
            Placement::new(voice, bars[0], d(3, 4)),
            v(BaseValue::Half),
            &[p(Step::C, 4)],
        )
        .unwrap();
    });
    let overfull = Err(DocumentError::CopyOverfullBar(s.bar(0)));
    let chosen = events(&s, &[(0, d(3, 4))]);
    assert_eq!(Fragment::copy(s.doc(), &chosen), overfull);
    let chosen = Selection::Range(range(s.doc(), (s.voice, 0), (s.voice, 1)));
    assert_eq!(Fragment::copy(s.doc(), &chosen), overfull);
}

// ------------------------------------------------------------------------------------------------
// Where it goes (CP2, CP4, CP5)
// ------------------------------------------------------------------------------------------------

/// A passage is refused in the middle of a note and in the middle of a tuplet; at the tuplet's start
/// only if it covers it whole (CP2, CP6).
#[test]
fn a_passage_does_not_cut_what_is_there() {
    let mut s = score(meter(&[4], 4), 2);
    four_quarters(&mut s, 0);
    let one = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO)])).unwrap();
    let two = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO), (0, d(1, 4))])).unwrap();
    let inside = s.event_at(0, Duration::ZERO);
    assert_eq!(
        paste_refused(&mut s, 0, d(1, 8), &one),
        DocumentError::InsideEvent(inside)
    );
    // Three quarters in the time of two at the start of bar 1.
    let at = Placement::new(s.voice, s.bar(1), Duration::ZERO);
    s.run(&Command::OverwriteTuplet {
        at,
        tuplet: Tuplet::new(3, 2, QUARTER).unwrap(),
        keep: None,
    });
    for (at, fragment) in [(d(1, 6), &one), (Duration::ZERO, &one)] {
        assert!(matches!(
            paste_refused(&mut s, 1, at, fragment),
            DocumentError::OverwritesTuplet(_)
        ));
    }
    paste(&mut s, 1, Duration::ZERO, &two);
    assert_eq!(
        bar_of(&s, s.voice, 1),
        cell(&["0 C4 4", "1/4 D4 4", "1/2 r2"])
    );
}

/// A passage in a voice the staff does not have creates it (CP2, M2); under a repeat sign it is
/// refused (CP7, R7).
#[test]
fn a_passage_creates_its_voice() {
    let mut s = score(meter(&[4], 4), 2);
    four_quarters(&mut s, 0);
    let one = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO)])).unwrap();
    let command = Command::Paste {
        at: PastePlace {
            staff: staff_of(&s),
            rank: 1,
            bar: s.bar(0),
            offset: d(1, 2),
        },
        fragment: Arc::new(one.clone()),
    };
    done(&mut s, &command);
    let second = staff_voice(s.doc(), staff_of(&s), 1).unwrap();
    assert_eq!(bar_of(&s, second, 0), cell(&["0 r2", "1/2 C4 4", "3/4 r4"]));
    // The place of a caret is the same place.
    let caret = Caret {
        voice: second,
        bar: s.bar(0),
        offset: d(1, 2),
    };
    let Command::Paste { at, .. } = command else {
        panic!("a paste");
    };
    assert_eq!(PastePlace::at_caret(s.doc(), &caret), Some(at));

    let sign = range(s.doc(), (s.voice, 1), (s.voice, 1));
    s.run(&Command::RepeatBars {
        range: sign,
        span: BarRepeatSpan::One,
    });
    let command = paste_on(&s, staff_of(&s), 1, Duration::ZERO, &one);
    assert!(matches!(
        refused(&mut s, &command),
        CommandError::Document(DocumentError::Invalid(Violation::BarRepeatNotEmpty(_)))
    ));
}

/// A passage lengthens a free bar; a range is refused there (CP5).
#[test]
fn free_bars() {
    let free = IrregularBar {
        length: d(1, 4),
        kind: BarKind::Free,
    };
    let mut s = score_with(
        meter(&[4], 4),
        Some(free),
        3,
        0,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    );
    four_quarters(&mut s, 1);
    let two = Fragment::copy(s.doc(), &events(&s, &[(1, Duration::ZERO), (1, d(1, 4))])).unwrap();
    paste(&mut s, 0, Duration::ZERO, &two);
    assert_eq!(bar_of(&s, s.voice, 0), cell(&["0 C4 4", "1/4 D4 4"]));
    let length = s.doc().meter_map().bar_length(BarIndex::new(0)).unwrap();
    assert_eq!(length, d(1, 2));
    let bar = bars(&s, 1, 1);
    let first = s.bar(0);
    assert_eq!(
        paste_refused(&mut s, 0, Duration::ZERO, &bar),
        DocumentError::PasteInFreeBar(first)
    );
}

/// A range overwrites every voice of its staves, creates the voices it brings, empties those it does
/// not have, and starts at the start of the bar (CP2, CP4). Pasted over the same bars it changes
/// nothing.
#[test]
fn a_range_replaces_every_voice() {
    let mut s = score(meter(&[4], 4), 3);
    four_quarters(&mut s, 0);
    let staff = staff_of(&s);
    let one = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO)])).unwrap();
    let in_voice_two = Command::Paste {
        at: PastePlace {
            staff,
            rank: 1,
            bar: s.bar(1),
            offset: Duration::ZERO,
        },
        fragment: Arc::new(one),
    };
    done(&mut s, &in_voice_two);
    let second = staff_voice(s.doc(), staff, 1).unwrap();
    assert_eq!(bar_of(&s, second, 1).len(), 3);
    // Bar 0 has no voice 2: pasted on bar 1, in the middle of it, it empties it.
    let first = bars(&s, 0, 0);
    assert_eq!(first.staves[0].voices.len(), 1);
    paste(&mut s, 1, d(1, 2), &first);
    assert_eq!(bar_of(&s, s.voice, 1), bar_of(&s, s.voice, 0));
    assert_eq!(bar_of(&s, second, 1), cell(&[]));
    // And back, with the voice, on the other instrument, which gets a second voice.
    s.editor.undo().unwrap();
    let both = bars(&s, 0, 1);
    let there = s.doc().voice(s.other).unwrap().1.home_staff();
    let command = paste_on(&s, there, 1, Duration::ZERO, &both);
    done(&mut s, &command);
    let created = staff_voice(s.doc(), there, 1).unwrap();
    assert_eq!(bar_of(&s, created, 1), cell(&[]));
    assert_eq!(bar_of(&s, created, 2), bar_of(&s, second, 1));
    assert_eq!(bar_of(&s, s.other, 1), bar_of(&s, s.voice, 0));
    // On itself: once every bar says something, nothing changes.
    let whole = bars(&s, 0, 2);
    paste(&mut s, 0, Duration::ZERO, &whole);
    assert_eq!(bar_of(&s, s.voice, 2), cell(&["0 R"]));
    let whole = bars(&s, 0, 2);
    paste(&mut s, 0, Duration::ZERO, &whole);
    assert_eq!(bars(&s, 0, 2), whole);
}

/// Staves go downward in score order; with too few the paste is refused (CP2). Bars are added at the
/// end (CP4).
#[test]
fn staves_and_bars_of_the_destination() {
    let mut s = score(meter(&[4], 4), 2);
    four_quarters(&mut s, 0);
    let both = Selection::Range(range(s.doc(), (s.voice, 0), (s.other, 1)));
    let both = Fragment::copy(s.doc(), &both).unwrap();
    assert_eq!(both.staves.len(), 2);
    let below = s.doc().voice(s.other).unwrap().1.home_staff();
    let command = paste_on(&s, below, 0, Duration::ZERO, &both);
    assert_eq!(
        refused(&mut s, &command),
        CommandError::Document(DocumentError::NotEnoughStaves)
    );
    paste(&mut s, 1, Duration::ZERO, &both);
    assert_eq!(s.doc().bars().len(), 3);
    assert_eq!(bar_of(&s, s.voice, 1), bar_of(&s, s.voice, 0));
    assert_eq!(bar_of(&s, s.voice, 2), cell(&["0 R"]));
    // At the very end of the score: after the last bar.
    let bar = bars(&s, 0, 0);
    paste(&mut s, 2, d(1, 1), &bar);
    assert_eq!(s.doc().bars().len(), 4);
    assert_eq!(bar_of(&s, s.voice, 2), cell(&["0 R"]));
    assert_eq!(bar_of(&s, s.voice, 3), bar_of(&s, s.voice, 0));
}

/// Many bars are added in one go, each with its rests on every staff.
#[test]
fn many_bars_are_added() {
    let mut s = score(meter(&[4], 4), 40);
    four_quarters(&mut s, 39);
    let all = bars(&s, 0, 39);
    paste(&mut s, 39, Duration::ZERO, &all);
    assert_eq!(s.doc().bars().len(), 79);
    assert_eq!(bar_of(&s, s.other, 60), cell(&["0 R"]));
    assert_eq!(bar_of(&s, s.voice, 78).len(), 4);
}

/// Bars of 4/4 over bars of 3/4 (CP5): the notes flow over the barlines as tie chains, the whole-bar
/// rest becomes rests by the beats, what the last bar had after the end stays.
#[test]
fn a_range_in_another_meter() {
    let mut source = score(meter(&[4], 4), 3);
    source.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::C, 4)));
    source.overwrite(0, d(1, 2), chord(v(BaseValue::Half), p(Step::D, 4)));
    source.overwrite(1, Duration::ZERO, NewBody::Rest(RestValue::WholeBar));
    let fragment = bars(&source, 0, 1);
    let mut s = score(meter(&[3], 4), 4);
    for (i, step) in (0..).zip([Step::E, Step::F, Step::G]) {
        s.overwrite(2, d(i, 4), chord(QUARTER, p(step, 4)));
    }
    paste(&mut s, 0, Duration::ZERO, &fragment);
    let voice = s.voice;
    assert_eq!(bar_of(&s, voice, 0), cell(&["0 C4 2", "1/2 D4 4~"]));
    assert_eq!(bar_of(&s, voice, 1), cell(&["0 D4 4", "1/4 r4", "1/2 r4"]));
    assert_eq!(bar_of(&s, voice, 2), cell(&["0 r2", "1/2 G4 4"]));
    // Back in 4/4 the chain is not joined again (R5).
    let back = bars(&s, 0, 1);
    paste(&mut source, 2, Duration::ZERO, &back);
    assert_eq!(
        bar_of(&source, source.voice, 2),
        cell(&["0 C4 2", "1/2 D4 4~", "3/4 D4 4"])
    );
}

/// A whole-bar rest keeps filling exactly a bar; elsewhere a tuplet must not cross a barline (CP5,
/// CP6), and part of one is not copied.
#[test]
fn tuplets_and_whole_bar_rests() {
    let mut s = score(meter(&[4], 4), 3);
    let at = Placement::new(s.voice, s.bar(0), d(1, 2));
    s.run(&Command::OverwriteTuplet {
        at,
        tuplet: Tuplet::new(3, 2, QUARTER).unwrap(),
        keep: None,
    });
    s.overwrite(0, d(1, 2), chord(QUARTER, p(Step::C, 4)));
    let part = events(&s, &[(0, d(1, 2))]);
    assert!(matches!(
        Fragment::copy(s.doc(), &part),
        Err(DocumentError::CopyPartOfTuplet(_))
    ));
    let whole = events(&s, &[(0, d(1, 2)), (0, d(2, 3)), (0, d(5, 6))]);
    let whole = Fragment::copy(s.doc(), &whole).unwrap();
    assert_eq!(whole.staves[0].voices[0].tuplets.len(), 1);
    paste(&mut s, 1, d(1, 4), &whole);
    assert_eq!(
        bar_of(&s, s.voice, 1),
        cell(&["0 r4", "1/4 C4 4", "5/12 r4", "7/12 r4", "3/4 r4"])
    );
    assert_eq!(
        paste_refused(&mut s, 2, d(3, 4), &whole),
        DocumentError::TupletCrossesBarline
    );
    let empty = bars(&s, 2, 2);
    paste(&mut s, 0, Duration::ZERO, &empty);
    assert_eq!(bar_of(&s, s.voice, 0), cell(&["0 R"]));
}

// ------------------------------------------------------------------------------------------------
// Bar repeats (CP7)
// ------------------------------------------------------------------------------------------------

/// The signs of a range are pasted as signs, over bars of the same length only; those already there
/// are cut as Delete cuts them.
#[test]
fn bar_repeats() {
    let mut s = score(meter(&[4], 4), 6);
    four_quarters(&mut s, 0);
    let signs = |s: &Score, from, to, span| Command::RepeatBars {
        range: range(s.doc(), (s.voice, from), (s.voice, to)),
        span,
    };
    let command = signs(&s, 1, 2, BarRepeatSpan::One);
    s.run(&command);
    let fragment = bars(&s, 0, 1);
    let sign = FragmentRepeat {
        staff: 0,
        first: 1,
        count: 1,
        span: BarRepeatSpan::One,
    };
    assert_eq!(fragment.repeats, vec![sign]);
    let runs = |s: &Score| -> Vec<(u32, u32)> {
        s.doc()
            .instruments()
            .flat_map(crate::Instrument::bar_repeats)
            .map(|r| {
                let first = s.doc().bars().index_of(r.first()).unwrap();
                (first.get(), r.count())
            })
            .collect()
    };
    paste(&mut s, 3, Duration::ZERO, &fragment);
    assert_eq!(runs(&s), vec![(1, 2), (4, 1)]);
    assert_eq!(bar_of(&s, s.voice, 4), cell(&[]));
    // Over the first sign of a run: it goes, and the one after it becomes a whole-bar rest.
    let notes = bars(&s, 0, 0);
    paste(&mut s, 1, Duration::ZERO, &notes);
    assert_eq!(runs(&s), vec![(4, 1)]);
    assert_eq!(bar_of(&s, s.voice, 2), cell(&["0 R"]));
    // Other lengths.
    let mut waltz = score(meter(&[3], 4), 6);
    let first = waltz.bar(0);
    assert_eq!(
        paste_refused(&mut waltz, 0, Duration::ZERO, &fragment),
        DocumentError::BarRepeatLength(first)
    );
    // Half of a two-bar group.
    let command = signs(&waltz, 2, 3, BarRepeatSpan::Two);
    waltz.run(&command);
    let half = Selection::Range(range(waltz.doc(), (waltz.voice, 3), (waltz.voice, 3)));
    assert!(matches!(
        Fragment::copy(waltz.doc(), &half),
        Err(DocumentError::CopyPartOfBarRepeat(_))
    ));
}

// ------------------------------------------------------------------------------------------------
// The signs (CP3, CP4)
// ------------------------------------------------------------------------------------------------

/// The signs of a bar follow it, replace those wholly inside the destination, and are left out where
/// one reaches outside, which can be counted (CP4).
#[test]
fn signs_at_the_destination() {
    let level = DynamicMark::Level;
    let mut s = built(6, |b, voice, bars| {
        let (instrument, staff) = {
            let (instrument, voice) = b.document().voice(voice).unwrap();
            (instrument.id(), voice.home_staff())
        };
        let at = |bar: usize| ScorePoint::start_of(bars[bar]);
        let place = DynamicPlacement::instrument(staff);
        for (bar, mark) in [(0, DynamicLevel::F), (2, DynamicLevel::P)] {
            b.add_dynamic(instrument, at(bar), place, level(mark))
                .unwrap();
        }
        // One inside bar 0, one from bar 3 to bar 5.
        for (from, to) in [(0, 1), (3, 5)] {
            b.add_hairpin(instrument, at(from), at(to), place, HairpinShape::CRESCENDO)
                .unwrap();
        }
        b.add_ottava(staff, at(0), at(1), OttavaKind::OttavaAlta)
            .unwrap();
    });
    four_quarters(&mut s, 0);
    let fragment = bars(&s, 0, 0);
    assert_eq!(fragment.signs(), 3);
    // A passage takes the signs of its instrument on its staff too, but not those that reach out.
    let passage = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO)])).unwrap();
    assert_eq!(passage.signs(), 1);
    let changes = paste(&mut s, 2, Duration::ZERO, &fragment);
    assert_eq!(fragment.left_out(&changes), 0);
    let (f, p) = (level(DynamicLevel::F), level(DynamicLevel::P));
    assert_eq!(dynamics(&s), vec![(0, f.clone()), (2, f.clone())]);
    // Inside the long hairpin: that one stays, the pasted one is left out.
    let changes = paste(&mut s, 3, Duration::ZERO, &fragment);
    assert_eq!(fragment.left_out(&changes), 1);
    // An empty bar takes the dynamic away (U6); a passage leaves what it does not conflict with.
    let empty = bars(&s, 5, 5);
    paste(&mut s, 2, Duration::ZERO, &empty);
    assert_eq!(dynamics(&s), vec![(0, f.clone()), (3, f)]);
    assert!(!dynamics(&s).iter().any(|(_, mark)| *mark == p));
}

// ------------------------------------------------------------------------------------------------
// Pitch and untrusted data (CP8, CP10)
// ------------------------------------------------------------------------------------------------

/// Between transposing instruments the sound stays: the stored pitch is the concert one (CP8).
#[test]
fn the_sound_stays_on_a_transposing_instrument() {
    let mut source = score(meter(&[4], 4), 1);
    four_quarters(&mut source, 0);
    let fragment = bars(&source, 0, 0);
    let down_a_tone = Interval::new(-1, Rational::from_integer(-2).unwrap());
    let mut clarinet = score_with(meter(&[4], 4), None, 1, 0, down_a_tone, Clef::TREBLE);
    paste(&mut clarinet, 0, Duration::ZERO, &fragment);
    assert_eq!(
        bar_of(&clarinet, clarinet.voice, 0),
        bar_of(&source, source.voice, 0)
    );
}

/// A fragment that contradicts itself is refused before anything changes (CP10): each case breaks one
/// thing of a good one.
#[test]
fn a_broken_fragment_is_refused() {
    let mut s = score(meter(&[4], 4), 2);
    four_quarters(&mut s, 0);
    let good = bars(&s, 0, 0);
    let passage = Fragment::copy(s.doc(), &events(&s, &[(0, Duration::ZERO)])).unwrap();
    let broken = |from: &Fragment, change: &dyn Fn(&mut Fragment)| {
        let mut fragment = from.clone();
        change(&mut fragment);
        fragment
    };
    let nowhere = EventPlace {
        voice: VoicePlace { staff: 3, voice: 0 },
        event: 0,
    };
    let cases = [
        // No length, a negative bar, no staff.
        broken(&good, &|f| {
            f.kind = FragmentKind::Range { bars: Vec::new() }
        }),
        broken(&good, &|f| {
            f.kind = FragmentKind::Range {
                bars: vec![d(-1, 1)],
            }
        }),
        broken(&good, &|f| f.staves.clear()),
        // Music past the end, out of order, before the start.
        broken(&good, &|f| {
            f.kind = FragmentKind::Range {
                bars: vec![d(1, 2)],
            }
        }),
        broken(&good, &|f| f.staves[0].voices[0].events.swap(0, 1)),
        broken(&good, &|f| f.staves[0].voices[0].events[0].at = d(-1, 4)),
        // A passage with a gap at its end, or with two voices.
        broken(&passage, &|f| {
            f.kind = FragmentKind::Passage { length: d(1, 2) }
        }),
        broken(&passage, &|f| {
            let voice = f.staves[0].voices[0].clone();
            f.staves[0].voices.push(voice);
        }),
        // A chord without notes, a tuplet and a tie that do not exist.
        broken(&good, &|f| {
            if let FragmentBody::Chord(chord) = &mut f.staves[0].voices[0].events[0].body {
                chord.notes.clear();
            }
        }),
        broken(&good, &|f| {
            if let FragmentBody::Chord(chord) = &mut f.staves[0].voices[0].events[0].body {
                chord.tuplet = Some(0);
            }
        }),
        broken(&good, &|f| {
            if let FragmentBody::Chord(chord) = &mut f.staves[0].voices[0].events[0].body {
                chord.notes[0].tie = FragmentTie::To(NotePlace {
                    event: nowhere,
                    note: 0,
                });
            }
        }),
        // A slur from nowhere, a bar repeat past the end.
        broken(&good, &|f| {
            f.slurs.push(crate::FragmentSlur {
                start: nowhere,
                end: nowhere,
                placement: SlurPlacement::Auto,
            });
        }),
        broken(&good, &|f| {
            f.repeats.push(FragmentRepeat {
                staff: 0,
                first: 0,
                count: usize::MAX,
                span: BarRepeatSpan::One,
            });
        }),
    ];
    for (i, fragment) in cases.iter().enumerate() {
        assert_eq!(
            paste_refused(&mut s, 1, Duration::ZERO, fragment),
            DocumentError::BrokenFragment,
            "case {i}"
        );
    }
    // A tie between two pitches is well formed, and refused by the document's own rules.
    let wrong = broken(&good, &|f| {
        if let FragmentBody::Chord(chord) = &mut f.staves[0].voices[0].events[0].body {
            chord.notes[0].tie = FragmentTie::To(NotePlace {
                event: EventPlace {
                    voice: VoicePlace { staff: 0, voice: 0 },
                    event: 1,
                },
                note: 0,
            });
        }
    });
    let command = paste_on(&s, staff_of(&s), 1, Duration::ZERO, &wrong);
    refused(&mut s, &command);
    // Dotted values and rests are values like the others.
    s.overwrite(1, Duration::ZERO, rest(dotted(BaseValue::Half)));
    let bar = bars(&s, 1, 1);
    paste(&mut s, 0, Duration::ZERO, &bar);
    assert_eq!(bar_of(&s, s.voice, 0), cell(&["0 r2.", "3/4 r4"]));
    assert!(s.doc().events(s.voice, s.bar(0)).unwrap().iter().all(|e| {
        !matches!(e.event().body(), crate::EventBody::Rest(r) if r.value() == RestValue::WholeBar)
    }));
}

// ------------------------------------------------------------------------------------------------
// Places and selections (F2C.01b, precisions AO1, AO3, AO4)
// ------------------------------------------------------------------------------------------------

/// A paste starts at the start of the selection, whatever was picked last; other signs name no place
/// (AO1).
#[test]
fn the_start_of_a_selection() {
    let mut s = score(meter(&[4], 4), 3);
    four_quarters(&mut s, 1);
    let at = |s: &Score, selection: &Selection| PastePlace::at_selection(s.doc(), selection);
    let first = PastePlace {
        staff: staff_of(&s),
        rank: 0,
        bar: s.bar(1),
        offset: d(1, 4),
    };
    for order in [[(1, d(1, 4)), (1, d(1, 2))], [(1, d(1, 2)), (1, d(1, 4))]] {
        assert_eq!(at(&s, &events(&s, &order)), Some(first));
    }
    assert_eq!(at(&s, &Selection::None), None);
    // A range drawn from its lowest staff and last bar.
    let back = range(s.doc(), (s.other, 2), (s.voice, 1));
    let corner = PastePlace {
        offset: Duration::ZERO,
        ..first
    };
    assert_eq!(at(&s, &Selection::Range(back)), Some(corner));
}

/// What was pasted becomes the selection, without the rests around it, and its end is the next place:
/// so *Repeat selection* can be given again and again (AO3, AO4).
#[test]
fn the_pasted_music_is_selected() {
    let mut s = score(meter(&[4], 4), 2);
    four_quarters(&mut s, 0);
    let two = events(&s, &[(0, Duration::ZERO), (0, d(1, 4))]);
    let fragment = Fragment::copy(s.doc(), &two).unwrap();
    assert_eq!((fragment.events(), fragment.bars()), (2, None));
    let mut at = PastePlace::at_selection(s.doc(), &two).unwrap();
    let mut places = Vec::new();
    for _ in 0..4 {
        at = at.after(s.doc(), &fragment).unwrap();
        let command = Command::Paste {
            at,
            fragment: Arc::new(fragment.clone()),
        };
        done(&mut s, &command);
        let selected = at.pasted(s.doc(), &fragment).unwrap();
        assert_eq!(selected.objects().len(), 2);
        assert_eq!(Fragment::copy(s.doc(), &selected).unwrap(), fragment);
        places.push((s.doc().bars().index_of(at.bar).unwrap().get(), at.offset));
    }
    let zero = Duration::ZERO;
    // The last one starts at the end of the score, where a bar was added.
    assert_eq!(
        places,
        [(0, d(1, 2)), (1, zero), (1, d(1, 2)), (1, d(1, 1))]
    );
    assert_eq!(
        bar_of(&s, s.voice, 2),
        cell(&["0 C4 4", "1/4 D4 4", "1/2 r2"])
    );
    // A range in a shorter meter: every bar it touches.
    let bars = bars(&s, 0, 0);
    let mut waltz = score(meter(&[3], 4), 3);
    let at = PastePlace {
        staff: staff_of(&waltz),
        rank: 0,
        bar: waltz.bar(1),
        offset: d(1, 4),
    };
    paste(&mut waltz, 1, d(1, 4), &bars);
    let expected = range(waltz.doc(), (waltz.voice, 1), (waltz.voice, 2));
    assert_eq!(
        at.pasted(waltz.doc(), &bars),
        Some(Selection::Range(expected))
    );
    let end = at.after(waltz.doc(), &bars).unwrap();
    assert_eq!((end.bar, end.offset), (waltz.bar(2), d(1, 4)));
}

// ------------------------------------------------------------------------------------------------
// Random copies (CP12)
// ------------------------------------------------------------------------------------------------

/// A random selection of `doc`: a range of bars and staves, or a run of events of one voice.
fn random_selection(doc: &Document, a: usize, b: usize) -> Option<Selection> {
    let staves = crate::navigate::staves(doc);
    let bars = doc.bars().ids();
    let cell = |staff: usize, bar: usize| -> Option<BarCell> {
        Some(BarCell {
            staff: *staves.get(staff % staves.len().max(1))?,
            bar: *bars.get(bar % bars.len().max(1))?,
        })
    };
    if a.is_multiple_of(2) {
        return Some(Selection::Range(BarRange {
            anchor: cell(a / 2, b)?,
            focus: cell(a / 2 + a / 8 % 2, b + b / 8 % 3)?,
        }));
    }
    let voices: Vec<VoiceId> = doc
        .instruments()
        .flat_map(crate::Instrument::voices)
        .map(crate::document::Voice::id)
        .collect();
    let voice = *voices.get(a / 2 % voices.len().max(1))?;
    let events: Vec<EventId> = bars
        .iter()
        .filter_map(|&bar| doc.events(voice, bar).ok())
        .flatten()
        .map(|placed| placed.event().id())
        .collect();
    let chosen: Vec<Selected> = events
        .iter()
        .skip(b % events.len().max(1))
        .take(1 + a % 5)
        .map(|id| Selected::Event(*id))
        .collect();
    Some(Selection::Objects(chosen))
}

/// Step 19 of the property test of `step_input_tests`: a random selection copied and pasted at a random
/// place, in one of the first two voices of a random staff. `None` when it cannot be copied; what is
/// copied must be well formed.
pub(crate) fn paste_step(
    editor: &mut Editor,
    a: usize,
    b: usize,
) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let fragment = match Fragment::copy(doc, &random_selection(doc, a, b)?) {
        Ok(fragment) => fragment,
        Err(error) => {
            assert!(
                expected_refusal(CommandError::Document(error)),
                "copying: {error:?}"
            );
            return None;
        }
    };
    fragment.check().unwrap();
    let staves = crate::navigate::staves(doc);
    let at = PastePlace {
        staff: *staves.get((a + b) % staves.len().max(1))?,
        rank: usize::from(b % 5 == 4),
        bar: *doc
            .bars()
            .ids()
            .get((a * 3 + b) % doc.bars().len().max(1))?,
        offset: [d(0, 1), d(0, 1), d(1, 4), d(3, 4), d(1, 2), d(1, 3)][b % 6],
    };
    let command = Command::Paste {
        at,
        fragment: Arc::new(fragment),
    };
    Some(editor.execute(&command).map(|_| ()))
}

/// The meters of the destinations of the property test.
fn any_meter() -> impl Strategy<Value = Meter> {
    prop::sample::select(vec![
        meter(&[4], 4),
        meter(&[3], 4),
        meter(&[6], 8),
        meter(&[2, 3], 8),
    ])
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// Random edits of the rich score, then a random range (CP12): pasted over itself it leaves the same
    /// music there; pasted in another score, of any meter, it is valid or refused, and undone exactly.
    #[test]
    fn a_range_over_itself_and_elsewhere(
        edits in prop::collection::vec((0_u8..OPS, 0_usize..64, 0_usize..64), 0..12),
        a in 0_usize..32,
        b in 0_usize..64,
        target in any_meter(),
    ) {
        let mut editor = Editor::new(rich());
        for (op, x, y) in edits {
            if let Some(command) = random_command(editor.document(), op, x, y) {
                let _ = editor.execute(&command);
            }
        }
        // The edits may have removed every instrument: nothing to select then.
        let Some(selection) = random_selection(editor.document(), a * 2, b) else {
            return Ok(());
        };
        let Selection::Range(chosen) = selection.clone() else {
            panic!("a range");
        };
        let Ok(fragment) = Fragment::copy(editor.document(), &selection) else {
            return Ok(());
        };
        fragment.check().unwrap();
        let doc = editor.document();
        let (low, _) = chosen.bars(doc).unwrap();
        let place = PastePlace {
            staff: chosen.staves(doc).unwrap()[0],
            rank: 0,
            bar: doc.bars().id_at(low).unwrap(),
            offset: Duration::ZERO,
        };
        let before = doc.clone();
        let command = Command::Paste { at: place, fragment: Arc::new(fragment.clone()) };
        match editor.execute(&command) {
            Ok(_) => {
                editor.document().validate().unwrap();
                assert_consistent(editor.document());
                let again = Fragment::copy(editor.document(), &selection).unwrap();
                // The first paste may write rests in the gaps of a first voice; nothing else changes.
                same_but_gaps(&fragment, &again)?;
                editor.execute(&command).unwrap();
                let twice = Fragment::copy(editor.document(), &selection).unwrap();
                prop_assert_eq!(&twice, &again);
                editor.undo().unwrap().unwrap();
                editor.undo().unwrap().unwrap();
            }
            Err(error) => prop_assert!(expected_refusal(error), "{:?}", error),
        }
        prop_assert!(editor.document().same_content(&before));

        let mut s = score(target, 3);
        let empty = s.doc().clone();
        let command = paste_on(&s, staff_of(&s), 1, Duration::ZERO, &fragment);
        match s.editor.execute(&command) {
            Ok(_) => {
                s.doc().validate().unwrap();
                assert_consistent(s.doc());
                s.editor.undo().unwrap().unwrap();
            }
            Err(error) => prop_assert!(expected_refusal(error), "{:?}", error),
        }
        prop_assert!(s.doc().same_content(&empty));
    }
}

/// Checks that `after` is `before` with rests written in the gaps of its first voices: the same events
/// but for plain rests, the same signs, the same number of slurs and tuplets.
fn same_but_gaps(before: &Fragment, after: &Fragment) -> Result<(), TestCaseError> {
    /// The chords of each voice that has some, by staff and rank: without the rests, which may be new,
    /// and without the ties, whose places count them.
    fn notes(fragment: &Fragment) -> Vec<(usize, usize, Vec<String>)> {
        let mut out = Vec::new();
        for (s, staff) in fragment.staves.iter().enumerate() {
            for (v, voice) in staff.voices.iter().enumerate() {
                let chords: Vec<String> = voice
                    .events
                    .iter()
                    .filter_map(|event| {
                        let FragmentBody::Chord(chord) = &event.body else {
                            return None;
                        };
                        let mut event = event.clone();
                        let mut chord = chord.clone();
                        for note in &mut chord.notes {
                            note.tie = FragmentTie::None;
                        }
                        event.body = FragmentBody::Chord(chord);
                        Some(format!("{event:?}"))
                    })
                    .collect();
                if !chords.is_empty() {
                    out.push((s, v, chords));
                }
            }
        }
        out
    }
    prop_assert_eq!(notes(before), notes(after));
    prop_assert_eq!(&before.dynamics, &after.dynamics);
    prop_assert_eq!(&before.hairpins, &after.hairpins);
    prop_assert_eq!(&before.ottavas, &after.ottavas);
    prop_assert_eq!(&before.repeats, &after.repeats);
    prop_assert_eq!(before.slurs.len(), after.slurs.len());
    Ok(())
}
