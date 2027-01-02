// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of step input in the model (SCALETTA F2.22a1, ADR-0066 SI8): the rests written by the
//! beats, the overwrite command, the caret, the pitch of a letter, the semitone and the octave, and
//! a property test that mixes the new commands with the random commands of `command_tests`.
//!
//! The cases build small documents with [`score`]: one instrument written into (its first voice)
//! and a second one, so that the bars added at the end of the score can be seen getting their
//! whole-bar rests on every staff. A cell is shown as a list of short strings ([`show`]), so that
//! a failing assertion reads like music: `"1/4 r4"` is a quarter rest on the second beat.

use orchestra_core_time::{
    BarIndex, BarKind, Duration, IrregularBar, Meter, MeterChange, MeterMap, Rational, Tempo,
};
use proptest::prelude::*;

use crate::command::{Command, NewBody, NewEvent};
use crate::command_tests::{OPS, expected_refusal, random_command};
use crate::document::{Document, DocumentBuilder, DocumentError, Placement};
use crate::edit::{Edit, Object, ObjectRef};
use crate::editor::{CommandError, Editor};
use crate::editor_tests::{assert_consistent, rich};
use crate::event::{BaseValue, EventBody, NoteValue, RestValue, Tuplet};
use crate::id::{BarId, EventId, NoteId, StaffId, TupletId, VoiceId};
use crate::marks::Clef;
use crate::navigate::Direction;
use crate::pitch::{Alteration, Interval, Key, Mode, Pitch, Step};
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input::{
    Caret, PitchShift, interval_above, note_above, staff_voice, staff_voice_for_entry, voice_rank,
};
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;

/// A small document for the cases.
pub(crate) struct Score {
    /// The editor holding it.
    pub(crate) editor: Editor,
    /// The first voice of the instrument written into.
    pub(crate) voice: VoiceId,
    /// The first voice of the second instrument.
    pub(crate) other: VoiceId,
}

impl Score {
    /// The document.
    pub(crate) fn doc(&self) -> &Document {
        self.editor.document()
    }

    /// The ID of bar `i`.
    pub(crate) fn bar(&self, i: u32) -> BarId {
        self.doc().bars().id_at(BarIndex::new(i)).unwrap()
    }

    /// Overwrites at bar `bar`, offset `offset` of the written voice; panics on a refusal, checks
    /// the whole document afterwards.
    pub(crate) fn overwrite(&mut self, bar: u32, offset: Duration, body: NewBody) {
        let command = Command::Overwrite(NewEvent {
            at: Placement::new(self.voice, self.bar(bar), offset),
            body,
        });
        self.editor.execute(&command).unwrap();
        self.doc().validate().unwrap();
        assert_consistent(self.doc());
    }

    /// The refusal of an overwrite, and the document unchanged by it.
    pub(crate) fn refused(&mut self, bar: u32, offset: Duration, body: NewBody) -> CommandError {
        let before = self.doc().clone();
        let command = Command::Overwrite(NewEvent {
            at: Placement::new(self.voice, self.bar(bar), offset),
            body,
        });
        let error = self.editor.execute(&command).unwrap_err();
        assert!(self.doc().same_content(&before));
        error
    }

    /// The non-grace event of the written voice at bar `bar`, offset `offset`.
    pub(crate) fn event_at(&self, bar: u32, offset: Duration) -> EventId {
        self.doc()
            .events(self.voice, self.bar(bar))
            .unwrap()
            .iter()
            .find(|placed| placed.offset() == offset && placed.event().grace().is_none())
            .unwrap()
            .event()
            .id()
    }

    /// Runs `command`; panics on a refusal, checks the whole document afterwards.
    pub(crate) fn run(&mut self, command: &Command) {
        self.editor.execute(command).unwrap();
        self.doc().validate().unwrap();
        assert_consistent(self.doc());
    }

    /// The written voice's bar `bar`, shown.
    fn show(&self, bar: u32) -> Vec<String> {
        show(self.doc(), self.voice, self.bar(bar))
    }
}

/// A tempo of `bpm` quarter notes a minute.
fn tempo(bpm: i64) -> Tempo {
    Tempo::new(d(1, 4), Rational::from_integer(bpm).unwrap()).unwrap()
}

/// A document of `bars` bars of `meter` (bar 0 made `first` if given) in the key of `fifths`
/// major, with an instrument of `transposition` on `clef` and a second one on a treble clef.
pub(crate) fn score_with(
    meter: Meter,
    first: Option<IrregularBar>,
    bars: usize,
    fifths: i8,
    transposition: Interval,
    clef: Clef,
) -> Score {
    let mut meters = MeterMap::new(MeterChange::new(meter)).unwrap();
    if let Some(first) = first {
        meters.set_irregular_bar(BarIndex::new(0), first).unwrap();
    }
    let initial = TempoMark::immediate(None, Metronome::shown(tempo(100))).unwrap();
    let mut b = DocumentBuilder::new(
        meters,
        initial,
        Key::traditional(fifths, Mode::Major).unwrap(),
    )
    .unwrap();
    for _ in 0..bars {
        b.add_bar().unwrap();
    }
    let unison = Interval::new(0, Rational::ZERO);
    let main = b
        .add_instrument_track("Main", transposition, &[clef])
        .unwrap();
    let second = b
        .add_instrument_track("Second", unison, &[Clef::TREBLE])
        .unwrap();
    let voice = b.document().track(main).unwrap().instrument().voices()[0].id();
    let other = b.document().track(second).unwrap().instrument().voices()[0].id();
    Score {
        editor: Editor::new(b.build().unwrap()),
        voice,
        other,
    }
}

/// [`score_with`] in C major, concert pitch, treble clef, no irregular bar.
pub(crate) fn score(meter: Meter, bars: usize) -> Score {
    score_with(
        meter,
        None,
        bars,
        0,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    )
}

/// The meter `top/bottom` (a list of groups for an additive one).
pub(crate) fn meter(top: &[u8], bottom: u16) -> Meter {
    Meter::new(top, bottom).unwrap()
}

/// A chord of one note of `value`.
pub(crate) fn chord(value: NoteValue, pitch: Pitch) -> NewBody {
    NewBody::Chord {
        value,
        pitches: vec![pitch],
        grace: None,
    }
}

/// A rest of `value`.
pub(crate) fn rest(value: NoteValue) -> NewBody {
    NewBody::Rest(RestValue::Value(value))
}

/// The plain value of `base`.
pub(crate) const fn v(base: BaseValue) -> NoteValue {
    NoteValue::plain(base)
}

/// The value of `base` with one dot.
pub(crate) fn dotted(base: BaseValue) -> NoteValue {
    NoteValue::new(base, 1).unwrap()
}

/// The natural note `step` in octave `octave`.
pub(crate) const fn p(step: Step, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::NATURAL, octave)
}

/// A note with a chromatic alteration of `semitones`.
fn pa(step: Step, semitones: i64, octave: i8) -> Pitch {
    Pitch::new(step, Alteration::chromatic(semitones).unwrap(), octave)
}

/// A value written short: `4` for a quarter, `4.` for a dotted quarter.
pub(crate) fn value_text(value: NoteValue) -> String {
    let base = match value.base() {
        BaseValue::Maxima => "maxima",
        BaseValue::Longa => "longa",
        BaseValue::Breve => "breve",
        BaseValue::Whole => "1",
        BaseValue::Half => "2",
        BaseValue::Quarter => "4",
        BaseValue::Eighth => "8",
        BaseValue::Sixteenth => "16",
        BaseValue::ThirtySecond => "32",
        BaseValue::SixtyFourth => "64",
        _ => "short",
    };
    format!("{base}{}", ".".repeat(usize::from(value.dots())))
}

/// A pitch written short: `C#4`, `Bb3`.
pub(crate) fn pitch_text(pitch: Pitch) -> String {
    let accidental = match pitch.alteration().semitones().numerator() {
        2 => "##",
        1 => "#",
        -1 => "b",
        -2 => "bb",
        _ => "",
    };
    format!("{:?}{accidental}{}", pitch.step(), pitch.octave())
}

/// The events of `voice` in `bar`, each as "offset what": `"0 C4 4~"` (a quarter C4 tied on),
/// `"1/4 r4"` (a quarter rest), `"0 R"` (a whole-bar rest).
pub(crate) fn show(doc: &Document, voice: VoiceId, bar: BarId) -> Vec<String> {
    doc.events(voice, bar)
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
                    let tied = chord
                        .notes()
                        .any(|n| matches!(n.tie(), crate::event::Tie::To(_)));
                    format!(
                        "{} {}{}",
                        notes.join("+"),
                        value_text(chord.value()),
                        if tied { "~" } else { "" }
                    )
                }
            };
            format!("{at} {what}")
        })
        .collect()
}

/// `show` written as literals.
pub(crate) fn cell(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_owned()).collect()
}

// ------------------------------------------------------------------------------------------------
// The rests (ADR-0066 SI3)
// ------------------------------------------------------------------------------------------------

/// 4/4: a quarter on beat 1 leaves a quarter rest on beat 2 and a half rest on beat 3 (never a
/// half on beat 2); a sixteenth leaves a sixteenth, an eighth, a quarter and a half.
#[test]
fn rests_in_four_four() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::C, 5)),
    );
    assert_eq!(s.show(0), cell(&["0 C5 4", "1/4 r4", "1/2 r2"]));
    s.overwrite(
        1,
        Duration::ZERO,
        chord(v(BaseValue::Sixteenth), p(Step::D, 5)),
    );
    assert_eq!(
        s.show(1),
        cell(&["0 D5 16", "1/16 r16", "1/8 r8", "1/4 r4", "1/2 r2"])
    );
}

/// 3/4: beats 2 and 3 are two quarter rests; 6/8: an eighth leaves two eighths, then a dotted
/// quarter for the second beat; 12/8: a dotted half leaves a dotted half (beats 3–4 joined).
#[test]
fn rests_in_three_four_and_compound_time() {
    let mut s = score(meter(&[3], 4), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::C, 5)),
    );
    assert_eq!(s.show(0), cell(&["0 C5 4", "1/4 r4", "1/2 r4"]));

    let mut s = score(meter(&[6], 8), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::C, 5)),
    );
    assert_eq!(s.show(0), cell(&["0 C5 8", "1/8 r8", "1/4 r8", "3/8 r4."]));

    let mut s = score(meter(&[12], 8), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(dotted(BaseValue::Half), p(Step::C, 5)),
    );
    assert_eq!(s.show(0), cell(&["0 C5 2.", "3/4 r2."]));
}

/// 5/8 counted 2+3: after an eighth, an eighth rest ends the first beat and a dotted quarter is
/// the second (one beat is one rest even off the bar's halves).
#[test]
fn rests_in_an_additive_meter() {
    let mut s = score(meter(&[2, 3], 8), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::C, 5)),
    );
    assert_eq!(s.show(0), cell(&["0 C5 8", "1/8 r8", "1/4 r4."]));
}

/// A quarter-note pickup in 4/4: an eighth leaves an eighth rest; a free bar is filled with the
/// longest values first (seven eighths are one double-dotted half, ADR-0026 V3's palette).
#[test]
fn rests_in_a_pickup_and_a_free_bar() {
    let pickup = IrregularBar {
        length: d(1, 4),
        kind: BarKind::AlignEnd,
    };
    let mut s = score_with(
        meter(&[4], 4),
        Some(pickup),
        2,
        0,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    );
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::G, 4)),
    );
    assert_eq!(s.show(0), cell(&["0 G4 8", "1/8 r8"]));

    let free = IrregularBar {
        length: d(1, 1),
        kind: BarKind::Free,
    };
    let mut s = score_with(
        meter(&[4], 4),
        Some(free),
        2,
        0,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    );
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Eighth), p(Step::G, 4)),
    );
    assert_eq!(s.show(0), cell(&["0 G4 8", "1/8 r2.."]));
}

// ------------------------------------------------------------------------------------------------
// Overwriting (ADR-0066 SI2)
// ------------------------------------------------------------------------------------------------

/// A short note over a long one removes it whole and writes rests after; a long note over short
/// ones removes every event starting inside it; a rest overwrites like a note.
#[test]
fn overwriting_shorter_and_longer() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Whole), p(Step::C, 5)));
    assert_eq!(s.show(0), cell(&["0 C5 1"]));
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::E, 5)));
    assert_eq!(s.show(0), cell(&["0 E5 2", "1/2 r2"]));
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Quarter), p(Step::F, 5)));
    assert_eq!(s.show(0), cell(&["0 E5 2", "1/2 F5 4", "3/4 r4"]));
    // A dotted half from the start removes the half and the quarter, leaves the last rest.
    s.overwrite(
        0,
        Duration::ZERO,
        chord(dotted(BaseValue::Half), p(Step::G, 5)),
    );
    assert_eq!(s.show(0), cell(&["0 G5 2.", "3/4 r4"]));
    s.overwrite(0, Duration::ZERO, rest(v(BaseValue::Quarter)));
    assert_eq!(s.show(0), cell(&["0 r4", "1/4 r4", "1/2 r4", "3/4 r4"]));
}

/// A note across a barline is a tie chain; the next bar's whole-bar rest gives way to it and its
/// rest of the bar is written.
#[test]
fn overwriting_across_a_barline() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(1, Duration::ZERO, rest(v(BaseValue::Whole)));
    s.overwrite(1, Duration::ZERO, NewBody::Rest(RestValue::WholeBar));
    assert_eq!(s.show(1), cell(&["0 R"]));
    s.overwrite(0, d(3, 4), chord(v(BaseValue::Half), p(Step::A, 4)));
    // The empty bar before the note gets its rests too (precision M4).
    assert_eq!(s.show(0), cell(&["0 r2.", "3/4 A4 4~"]));
    assert_eq!(s.show(1), cell(&["0 A4 4", "1/4 r4", "1/2 r2"]));
}

/// At the end of the score, bars are added: the caret at the last bar's end writes into a new bar,
/// and every staff's first voice gets a whole-bar rest in it; a note longer than what is left adds
/// bars and ties across them. One undo takes it all back.
#[test]
fn overwriting_at_the_end_adds_bars() {
    let mut s = score(meter(&[4], 4), 1);
    let original = s.doc().clone();
    s.overwrite(0, d(1, 1), chord(v(BaseValue::Quarter), p(Step::C, 5)));
    assert_eq!(s.doc().bars().len(), 2);
    assert_eq!(s.show(1), cell(&["0 C5 4", "1/4 r4", "1/2 r2"]));
    assert_eq!(show(s.doc(), s.other, s.bar(1)), cell(&["0 R"]));
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&original));

    // A breve from beat 3 of the only bar: two bars added, a chain of three parts.
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Breve), p(Step::D, 5)));
    assert_eq!(s.doc().bars().len(), 3);
    assert_eq!(s.show(0), cell(&["0 r2", "1/2 D5 2~"]));
    assert_eq!(s.show(1), cell(&["0 D5 1~"]));
    assert_eq!(s.show(2), cell(&["0 D5 2", "1/2 r2"]));
    assert_eq!(show(s.doc(), s.other, s.bar(2)), cell(&["0 R"]));
}

/// The refusals: inside an event, past the end of the tuplet the caret writes into (F2.22c2c,
/// precision P6; the cut tuplet is `tuplet_input_tests`').
#[test]
fn overwriting_refusals() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::C, 5)));
    let inside = s.refused(0, d(1, 4), chord(v(BaseValue::Quarter), p(Step::D, 5)));
    assert!(matches!(
        inside,
        CommandError::Document(DocumentError::InsideEvent(_))
    ));

    // The rich document's right hand has a triplet of eighths in bar 1 (members at 0, 1/12 and
    // 1/6): a quarter on its last eighth would last 1/6 in its time and end after it.
    let mut editor = Editor::new(rich());
    let doc = editor.document();
    let rh = doc.tracks()[0].instrument().voices()[0].id();
    let bar = doc.bars().id_at(BarIndex::new(1)).unwrap();
    let before = doc.clone();
    let error = editor
        .execute(&Command::Overwrite(NewEvent {
            at: Placement::new(rh, bar, d(1, 6)),
            body: chord(v(BaseValue::Quarter), p(Step::C, 5)),
        }))
        .unwrap_err();
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::DoesNotFitTuplet(_))
    ));
    assert!(editor.document().same_content(&before));
}

/// Inside a tuplet the command enters into free space, as `EnterEvent`: an empty triplet gets its
/// first note, and nothing is overwritten or filled.
#[test]
fn overwriting_inside_a_tuplet_enters() {
    let mut s = score(meter(&[4], 4), 1);
    let tuplet = Tuplet::new(3, 2, v(BaseValue::Eighth)).unwrap();
    let changes = s
        .editor
        .execute(&Command::AddTuplet {
            voice: s.voice,
            tuplet,
            parent: None,
        })
        .unwrap();
    // The new tuplet is the one object the command inserted.
    let id = changes
        .inserted()
        .iter()
        .find_map(|object| match object {
            ObjectRef::Tuplet(id) => Some(*id),
            _ => None,
        })
        .unwrap();
    let command = Command::Overwrite(NewEvent {
        at: Placement::new(s.voice, s.bar(0), Duration::ZERO).in_tuplet(id),
        body: chord(v(BaseValue::Eighth), p(Step::C, 5)),
    });
    s.editor.execute(&command).unwrap();
    assert_eq!(s.show(0), cell(&["0 C5 8"]));
}

// ------------------------------------------------------------------------------------------------
// The caret (ADR-0066 SI1)
// ------------------------------------------------------------------------------------------------

/// Where the caret starts: a selected event, a note, a range, nothing.
#[test]
fn the_caret_starts_at_the_selection() {
    let doc = rich();
    let rh = doc.tracks()[0].instrument().voices()[0].id();
    let bar0 = doc.bars().id_at(BarIndex::new(0)).unwrap();
    let third: EventId = doc.events(rh, bar0).unwrap()[3].event().id();
    let event = Caret::start(
        &doc,
        &Selection::Objects(vec![Selected::Event(third)]),
        None,
    );
    assert_eq!(
        event,
        Some(Caret {
            voice: rh,
            bar: bar0,
            offset: d(1, 4),
        })
    );
    // From nothing: the first bar in sight, the first staff's first voice.
    let bar3 = doc.bars().id_at(BarIndex::new(3)).unwrap();
    let nothing = Caret::start(&doc, &Selection::default(), Some(BarIndex::new(3)));
    assert_eq!(
        nothing,
        Some(Caret {
            voice: rh,
            bar: bar3,
            offset: Duration::ZERO,
        })
    );
    // A range on the left hand's staff: its voice (the second of the piano).
    let lh = doc.tracks()[0].instrument().voices()[1].id();
    let lh_staff = doc.tracks()[0].instrument().staves()[1].id();
    let mut range = Selection::default();
    range.select_bar(BarCell {
        staff: lh_staff,
        bar: bar3,
    });
    range.extend_to(BarCell {
        staff: lh_staff,
        bar: bar0,
    });
    assert_eq!(
        Caret::start(&doc, &range, None),
        Some(Caret {
            voice: lh,
            bar: bar0,
            offset: Duration::ZERO,
        })
    );
}

/// The stops: event starts, gap starts, an empty bar's start, the end of the score; `after`
/// moves past an entry, into the next bar on a barline, staying at the score's end.
#[test]
fn the_caret_walks_its_stops() {
    let mut s = score(meter(&[4], 4), 2);
    // Bar 0: a half note at 0, then a gap (nothing written after it by hand).
    let command = Command::EnterEvent(NewEvent {
        at: Placement::new(s.voice, s.bar(0), Duration::ZERO),
        body: chord(v(BaseValue::Half), p(Step::C, 5)),
    });
    s.editor.execute(&command).unwrap();
    let doc = s.doc();
    let at = |bar: u32, offset: Duration| Caret {
        voice: s.voice,
        bar: s.bar(bar),
        offset,
    };
    let mut caret = at(0, Duration::ZERO);
    let mut walked = vec![caret];
    while let Some(next) = caret.step(doc, Direction::Next) {
        walked.push(next);
        caret = next;
    }
    // Bar 0: the half and the gap after it; bar 1 (empty): its start, then the score's end.
    assert_eq!(
        walked,
        vec![
            at(0, Duration::ZERO),
            at(0, d(1, 2)),
            at(1, Duration::ZERO),
            at(1, d(1, 1)),
        ]
    );
    let mut back = vec![caret];
    while let Some(previous) = caret.step(doc, Direction::Previous) {
        back.push(previous);
        caret = previous;
    }
    back.reverse();
    assert_eq!(back, walked);

    let half = v(BaseValue::Half);
    assert_eq!(
        at(0, d(1, 2)).after(doc, half).unwrap(),
        at(1, Duration::ZERO)
    );
    assert_eq!(at(1, d(1, 2)).after(doc, half).unwrap(), at(1, d(1, 1)));
    assert!(at(1, d(1, 1)).is_valid(doc));
    assert!(!at(1, d(5, 4)).is_valid(doc));

    // The event under the caret (F2.22a2a): the half note at 0; nothing at the gap, in the empty
    // bar or at the end of the score (no bar after it).
    let half_id = doc.voice(s.voice).unwrap().1.events_at(BarIndex::new(0))[0]
        .event()
        .id();
    assert_eq!(at(0, Duration::ZERO).event(doc), Some(half_id));
    assert_eq!(at(0, d(1, 2)).event(doc), None);
    assert_eq!(at(1, Duration::ZERO).event(doc), None);
    assert_eq!(at(1, d(1, 1)).event(doc), None);
    // An entry at the end of the score adds a bar: the caret it started from names the entered
    // event, at the new bar's start.
    let end = at(1, d(1, 1));
    s.overwrite(1, d(1, 1), chord(v(BaseValue::Quarter), p(Step::E, 5)));
    let entered = s
        .doc()
        .voice(s.voice)
        .unwrap()
        .1
        .events_at(BarIndex::new(2))[0]
        .event()
        .id();
    assert_eq!(end.event(s.doc()), Some(entered));
}

// ------------------------------------------------------------------------------------------------
// The pitch of a letter (ADR-0066 SI5)
// ------------------------------------------------------------------------------------------------

/// The first note goes near the clef's middle line; the next ones near the previous note, within
/// a fourth; the key's alteration is taken.
#[test]
fn a_letter_takes_the_nearest_octave_and_the_key() {
    // G major, treble clef: the middle line is B4.
    let mut s = score_with(
        meter(&[4], 4),
        None,
        1,
        1,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    );
    let caret = Caret {
        voice: s.voice,
        bar: s.bar(0),
        offset: Duration::ZERO,
    };
    assert_eq!(caret.letter(s.doc(), Step::E).unwrap(), p(Step::E, 5));
    assert_eq!(caret.letter(s.doc(), Step::F).unwrap(), pa(Step::F, 1, 4));
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::G, 4)),
    );
    let next = caret.after(s.doc(), v(BaseValue::Quarter)).unwrap();
    // From G4: C up a fourth to C5, D down a fourth to D4.
    assert_eq!(next.letter(s.doc(), Step::C).unwrap(), p(Step::C, 5));
    assert_eq!(next.letter(s.doc(), Step::D).unwrap(), p(Step::D, 4));

    // Bass clef: the middle line is D3.
    let s = score_with(
        meter(&[4], 4),
        None,
        1,
        0,
        Interval::new(0, Rational::ZERO),
        Clef::BASS,
    );
    let caret = Caret {
        voice: s.voice,
        bar: s.bar(0),
        offset: Duration::ZERO,
    };
    assert_eq!(caret.letter(s.doc(), Step::A).unwrap(), p(Step::A, 2));
}

/// A B♭ clarinet: the letter is the written note (D written in E major's part for a D major
/// concert key… here C major concert, D major written), stored at concert pitch a tone lower.
#[test]
fn a_letter_is_written_pitch_on_a_transposing_instrument() {
    let clarinet = Interval::new(-1, Rational::from_integer(-2).unwrap());
    let s = score_with(meter(&[4], 4), None, 1, 0, clarinet, Clef::TREBLE);
    let caret = Caret {
        voice: s.voice,
        bar: s.bar(0),
        offset: Duration::ZERO,
    };
    // Written D major: F is F♯ written, E concert; D written is C concert.
    assert_eq!(caret.letter(s.doc(), Step::D).unwrap(), p(Step::C, 5));
    assert_eq!(caret.letter(s.doc(), Step::F).unwrap(), p(Step::E, 4));
}

/// Shift+letter adds above the highest note; Alt+number an interval above it, the octave keeping
/// its alteration.
#[test]
fn notes_added_above_a_chord() {
    let mut s = score_with(
        meter(&[4], 4),
        None,
        1,
        2,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    );
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), pa(Step::F, 1, 4)),
    );
    let event = s.doc().events(s.voice, s.bar(0)).unwrap()[0].event().id();
    // D major: the next A above F♯4 is A4; the next F is F♯5.
    assert_eq!(note_above(s.doc(), event, Step::A).unwrap(), p(Step::A, 4));
    assert_eq!(
        note_above(s.doc(), event, Step::F).unwrap(),
        pa(Step::F, 1, 5)
    );
    // A third above F♯4 is A4; a sixth D5; an octave F♯5; a ninth G5.
    assert_eq!(interval_above(s.doc(), event, 3).unwrap(), p(Step::A, 4));
    assert_eq!(interval_above(s.doc(), event, 6).unwrap(), p(Step::D, 5));
    assert_eq!(
        interval_above(s.doc(), event, 8).unwrap(),
        pa(Step::F, 1, 5)
    );
    assert_eq!(interval_above(s.doc(), event, 9).unwrap(), p(Step::G, 5));
    assert!(interval_above(s.doc(), event, 1).is_err());
    assert!(interval_above(s.doc(), event, 10).is_err());
}

// ------------------------------------------------------------------------------------------------
// A semitone, an octave (ADR-0066 SI6)
// ------------------------------------------------------------------------------------------------

/// The first note of the written voice in bar 0.
fn first_note(s: &Score) -> NoteId {
    s.doc().events(s.voice, s.bar(0)).unwrap()[0]
        .event()
        .chord()
        .unwrap()
        .notes()
        .next()
        .unwrap()
        .id()
}

/// Shifts the first note of bar 0 and answers its new pitch.
fn shift(s: &mut Score, shift: PitchShift) -> Pitch {
    let note = first_note(s);
    s.editor
        .execute(&Command::ShiftPitch {
            notes: vec![note],
            shift,
        })
        .unwrap();
    s.doc().validate().unwrap();
    s.doc().note(note).unwrap().1.pitch()
}

/// In C major: C up is C♯, then D; D down is D♭; E up is F; the octave keeps the spelling.
/// In F major: A up is B♭.
#[test]
fn semitones_are_spelled_by_the_key() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::C, 5)),
    );
    assert_eq!(shift(&mut s, PitchShift::SemitoneUp), pa(Step::C, 1, 5));
    assert_eq!(shift(&mut s, PitchShift::SemitoneUp), p(Step::D, 5));
    assert_eq!(shift(&mut s, PitchShift::SemitoneDown), pa(Step::D, -1, 5));
    assert_eq!(shift(&mut s, PitchShift::OctaveDown), pa(Step::D, -1, 4));
    assert_eq!(shift(&mut s, PitchShift::OctaveUp), pa(Step::D, -1, 5));
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::E, 5)),
    );
    assert_eq!(shift(&mut s, PitchShift::SemitoneUp), p(Step::F, 5));

    let mut s = score_with(
        meter(&[4], 4),
        None,
        1,
        -1,
        Interval::new(0, Rational::ZERO),
        Clef::TREBLE,
    );
    s.overwrite(
        0,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::A, 4)),
    );
    assert_eq!(shift(&mut s, PitchShift::SemitoneUp), pa(Step::B, -1, 4));
    assert_eq!(shift(&mut s, PitchShift::SemitoneUp), p(Step::B, 4));
}

/// A tie chain moves whole, and once even when two of its notes are listed.
#[test]
fn a_tie_chain_moves_once() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(3, 4), chord(v(BaseValue::Half), p(Step::C, 5)));
    let tail = s.doc().events(s.voice, s.bar(1)).unwrap()[0]
        .event()
        .chord()
        .unwrap()
        .notes()
        .next()
        .unwrap()
        .id();
    // The bar's first event is now the rest before the note (precision M4).
    let head = first_note_of(&s, s.event_at(0, d(3, 4)));
    s.editor
        .execute(&Command::ShiftPitch {
            notes: vec![head, tail],
            shift: PitchShift::SemitoneUp,
        })
        .unwrap();
    s.doc().validate().unwrap();
    assert_eq!(s.doc().note(head).unwrap().1.pitch(), pa(Step::C, 1, 5));
    assert_eq!(s.doc().note(tail).unwrap().1.pitch(), pa(Step::C, 1, 5));
}

// ------------------------------------------------------------------------------------------------
// Property test (ADR-0066 SI8)
// ------------------------------------------------------------------------------------------------

// ------------------------------------------------------------------------------------------------
// A new duration (F2.22c1, ADR-0066 precision L2)
// ------------------------------------------------------------------------------------------------

/// Shorter, the freed space becomes rests by the beats; longer, what follows is overwritten and
/// the rest of the bar written again; the event keeps its ID all along.
#[test]
fn a_new_duration_shorter_and_longer() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, Duration::ZERO, chord(v(BaseValue::Half), p(Step::C, 5)));
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Quarter), p(Step::D, 5)));
    assert_eq!(s.show(0), cell(&["0 C5 2", "1/2 D5 4", "3/4 r4"]));
    let c = s.event_at(0, Duration::ZERO);
    s.run(&Command::ChangeDuration {
        event: c,
        value: v(BaseValue::Eighth),
    });
    assert_eq!(
        s.show(0),
        cell(&["0 C5 8", "1/8 r8", "1/4 r4", "1/2 D5 4", "3/4 r4"])
    );
    assert_eq!(s.event_at(0, Duration::ZERO), c, "the same event");
    // A dotted half: over the rests and the D, the last quarter rest kept.
    s.run(&Command::ChangeDuration {
        event: c,
        value: dotted(BaseValue::Half),
    });
    assert_eq!(s.show(0), cell(&["0 C5 2.", "3/4 r4"]));
    // A whole-bar rest takes a value: a quarter rest and the rests of the bar.
    s.overwrite(1, Duration::ZERO, NewBody::Rest(RestValue::WholeBar));
    let whole = s.event_at(1, Duration::ZERO);
    s.run(&Command::ChangeDuration {
        event: whole,
        value: v(BaseValue::Quarter),
    });
    assert_eq!(s.show(1), cell(&["0 r4", "1/4 r4", "1/2 r2"]));
}

/// Longer across the barline: a tie chain whose first part is the event itself; at the end of
/// the score bars are added; one undo takes it back.
#[test]
fn a_new_duration_across_the_barline() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, d(1, 2), chord(v(BaseValue::Quarter), p(Step::E, 5)));
    let before = s.doc().clone();
    let e = s.event_at(0, d(1, 2));
    s.run(&Command::ChangeDuration {
        event: e,
        value: v(BaseValue::Whole),
    });
    assert_eq!(s.doc().bars().len(), 2);
    assert_eq!(s.show(0), cell(&["0 r2", "1/2 E5 2~"]));
    assert_eq!(s.event_at(0, d(1, 2)), e, "the first part keeps the ID");
    assert_eq!(s.show(1), cell(&["0 E5 2", "1/2 r2"]));
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// A tuplet member's new value must fit in its tuplet (F2.22c2c, precision P8): a half in a
/// triplet of eighths (1/3 in its time, the triplet lasting 1/4) is refused, and nothing changes.
#[test]
fn a_new_duration_must_fit_its_tuplet() {
    let mut s = score(meter(&[4], 4), 1);
    let changes = s
        .editor
        .execute(&Command::AddTuplet {
            voice: s.voice,
            tuplet: Tuplet::new(3, 2, v(BaseValue::Eighth)).unwrap(),
            parent: None,
        })
        .unwrap();
    let id = changes
        .inserted()
        .iter()
        .find_map(|object| match object {
            ObjectRef::Tuplet(id) => Some(*id),
            _ => None,
        })
        .unwrap();
    s.editor
        .execute(&Command::Overwrite(NewEvent {
            at: Placement::new(s.voice, s.bar(0), Duration::ZERO).in_tuplet(id),
            body: chord(v(BaseValue::Eighth), p(Step::C, 5)),
        }))
        .unwrap();
    let member = s.event_at(0, Duration::ZERO);
    let before = s.doc().clone();
    let error = s
        .editor
        .execute(&Command::ChangeDuration {
            event: member,
            value: v(BaseValue::Half),
        })
        .unwrap_err();
    assert_eq!(
        error,
        CommandError::Document(DocumentError::DoesNotFitTuplet(id))
    );
    assert!(s.doc().same_content(&before));
}

// ------------------------------------------------------------------------------------------------
// Ties forward (F2.22c1, ADR-0066 precision L4)
// ------------------------------------------------------------------------------------------------

/// `+` ties a note to the same pitch right after it, also across the barline; `+` again unties;
/// without a neighbour of that pitch it is refused and nothing changes.
#[test]
fn ties_forward_and_back() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(3, 4), chord(v(BaseValue::Quarter), p(Step::G, 4)));
    s.overwrite(
        1,
        Duration::ZERO,
        chord(v(BaseValue::Quarter), p(Step::G, 4)),
    );
    s.overwrite(1, d(1, 4), chord(v(BaseValue::Quarter), p(Step::A, 4)));
    let g = first_note_of(&s, s.event_at(0, d(3, 4)));
    s.run(&Command::TieForward { notes: vec![g] });
    assert_eq!(s.show(0).last().unwrap(), "3/4 G4 4~");
    s.run(&Command::TieForward { notes: vec![g] });
    assert_eq!(s.show(0).last().unwrap(), "3/4 G4 4");
    // The second G is followed by an A: nothing to tie.
    let second = first_note_of(&s, s.event_at(1, Duration::ZERO));
    let before = s.doc().clone();
    let error = s
        .editor
        .execute(&Command::TieForward {
            notes: vec![second],
        })
        .unwrap_err();
    assert_eq!(error, CommandError::Document(DocumentError::NothingToTie));
    assert!(s.doc().same_content(&before));
}

/// The first notehead of event `event`.
pub(crate) fn first_note_of(s: &Score, event: EventId) -> NoteId {
    s.doc()
        .event(event)
        .unwrap()
        .event()
        .chord()
        .unwrap()
        .notes()
        .next()
        .unwrap()
        .id()
}

// ------------------------------------------------------------------------------------------------
// Voices (F2.22c2a, ADR-0066 precisions M1–M4)
// ------------------------------------------------------------------------------------------------

/// The home staff of the written voice.
pub(crate) fn staff_of(s: &Score) -> StaffId {
    s.doc().voice(s.voice).unwrap().1.home_staff()
}

/// Enters `body` in voice `rank` of the written voice's staff at bar `bar`, offset `offset`, as
/// the window does: the voices the staff lacks created, the caret moved into the voice (M3),
/// then the overwrite, all in one transaction. Returns the voice; checks the whole document.
pub(crate) fn enter_in_voice(
    s: &mut Score,
    rank: usize,
    bar: u32,
    offset: Duration,
    body: NewBody,
) -> VoiceId {
    let staff = staff_of(s);
    let caret = Caret {
        voice: s.voice,
        bar: s.bar(bar),
        offset,
    };
    let mut voice = None;
    s.editor
        .transact(|tx| {
            let id = staff_voice_for_entry(tx, staff, rank)?;
            let at = caret.in_voice(tx.document(), id)?;
            tx.execute(&Command::Overwrite(NewEvent {
                at: at.placement(),
                body,
            }))?;
            voice = Some(id);
            Ok(())
        })
        .unwrap();
    s.doc().validate().unwrap();
    assert_consistent(s.doc());
    voice.unwrap()
}

/// Voice 1 is the staff's first voice; voice 2 does not exist until its first note creates it,
/// with rests before the note on beats 1–2 (M4) and after it (SI3); one undo takes away the note
/// and the voice, the redo gives both back.
#[test]
fn the_first_note_of_voice_two_creates_it() {
    let mut s = score(meter(&[4], 4), 2);
    s.overwrite(0, d(0, 1), chord(v(BaseValue::Whole), p(Step::C, 4)));
    let staff = staff_of(&s);
    assert_eq!(staff_voice(s.doc(), staff, 0), Some(s.voice));
    assert_eq!(staff_voice(s.doc(), staff, 1), None);
    assert_eq!(voice_rank(s.doc(), s.voice), Some(0));
    let before = s.doc().clone();

    let two = enter_in_voice(
        &mut s,
        1,
        0,
        d(1, 2),
        chord(v(BaseValue::Quarter), p(Step::E, 5)),
    );
    assert_eq!(staff_voice(s.doc(), staff, 1), Some(two));
    assert_eq!(voice_rank(s.doc(), two), Some(1));
    assert_eq!(
        show(s.doc(), two, s.bar(0)),
        cell(&["0 r2", "1/2 E5 4", "3/4 r4"])
    );
    // Voice 1 is untouched.
    assert_eq!(s.show(0), cell(&["0 C4 1"]));
    let after = s.doc().clone();

    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
    assert_eq!(staff_voice(s.doc(), staff, 1), None);
    s.editor.redo().unwrap().unwrap();
    assert!(s.doc().same_content(&after));
}

/// Voice 3 of a staff with one voice creates voices 2 and 3; voice 2 stays empty. A second entry
/// into an existing voice creates nothing.
#[test]
fn voice_three_creates_the_voices_before_it() {
    let mut s = score(meter(&[4], 4), 1);
    let staff = staff_of(&s);
    let three = enter_in_voice(
        &mut s,
        2,
        0,
        d(0, 1),
        chord(v(BaseValue::Half), p(Step::G, 4)),
    );
    let two = staff_voice(s.doc(), staff, 1).unwrap();
    assert_eq!(staff_voice(s.doc(), staff, 2), Some(three));
    assert_eq!(show(s.doc(), two, s.bar(0)), Vec::<String>::new());
    assert_eq!(show(s.doc(), three, s.bar(0)), cell(&["0 G4 2", "1/2 r2"]));
    let voices = s.doc().voice(s.voice).unwrap().0.voices().len();
    let again = enter_in_voice(
        &mut s,
        2,
        0,
        d(1, 2),
        chord(v(BaseValue::Half), p(Step::A, 4)),
    );
    assert_eq!(again, three);
    assert_eq!(s.doc().voice(s.voice).unwrap().0.voices().len(), voices);
}

/// The caret moved into another voice keeps its place (M3), except inside an event of that voice,
/// where it goes back to the event's start.
#[test]
fn the_caret_keeps_its_place_in_another_voice() {
    let mut s = score(meter(&[4], 4), 1);
    let two = enter_in_voice(
        &mut s,
        1,
        0,
        d(0, 1),
        chord(v(BaseValue::Half), p(Step::E, 5)),
    );
    let caret = Caret {
        voice: s.voice,
        bar: s.bar(0),
        offset: d(1, 4),
    };
    // Inside the half note of voice 2: back to its start.
    assert_eq!(caret.in_voice(s.doc(), two).unwrap().offset, d(0, 1));
    // On the half rest after it: the same place.
    let on_rest = Caret {
        offset: d(1, 2),
        ..caret
    };
    let moved = on_rest.in_voice(s.doc(), two).unwrap();
    assert_eq!((moved.voice, moved.offset), (two, d(1, 2)));
    // Voice 1 has nothing in the bar: the place is kept.
    assert_eq!(caret.in_voice(s.doc(), s.voice).unwrap().offset, d(1, 4));
}

/// A voice is removed only by the undo of its creation: one with events, or one that is not the
/// last of its instrument, is refused by the edit.
#[test]
fn a_voice_is_removed_only_when_last_and_empty() {
    let mut s = score(meter(&[4], 4), 1);
    let staff = staff_of(&s);
    let three = enter_in_voice(
        &mut s,
        2,
        0,
        d(0, 1),
        chord(v(BaseValue::Whole), p(Step::G, 4)),
    );
    let two = staff_voice(s.doc(), staff, 1).unwrap();
    for voice in [two, three] {
        let before = s.doc().clone();
        let error = s
            .editor
            .transact(|tx| tx.apply(Edit::Remove(ObjectRef::Voice(voice))))
            .unwrap_err();
        assert_eq!(
            error,
            CommandError::Document(DocumentError::VoiceNotRemovable(voice))
        );
        assert!(s.doc().same_content(&before));
    }
    // A voice cannot be inserted twice, nor on a staff the document does not have.
    let error = s
        .editor
        .transact(|tx| {
            tx.apply(Edit::Insert(Object::Voice {
                id: three,
                home_staff: staff,
            }))
        })
        .unwrap_err();
    assert_eq!(
        error,
        CommandError::Document(DocumentError::DuplicateObject(ObjectRef::Voice(three)))
    );
    let raw = std::num::NonZeroU64::new(three.get()).unwrap();
    assert_eq!(s.doc().object(raw), Some(ObjectRef::Voice(three)));
}

/// An entry in the middle of a gap of voice 1 (a place the caret reaches only by changing voice)
/// writes the rests before it too (M4).
#[test]
fn an_entry_inside_a_gap_writes_rests_before_it() {
    let mut s = score(meter(&[4], 4), 1);
    s.overwrite(0, d(3, 4), chord(v(BaseValue::Eighth), p(Step::D, 4)));
    // Beats 1–3 joined into one dotted half rest (SI3).
    assert_eq!(s.show(0), cell(&["0 r2.", "3/4 D4 8", "7/8 r8"]));
}

/// Bars with their rests (F2.22b1): up to three, anywhere from the start to the end.
fn random_add_bars(doc: &Document, a: usize, b: usize) -> Option<Command> {
    let at = u32::try_from(a % doc.bars().len().saturating_add(1)).ok()?;
    Some(Command::AddBars {
        at: BarIndex::new(at),
        count: u32::try_from(b % 4).ok()?,
    })
}

/// Bar repeats over the bars of [`random_clear_bars`] (F2.22d3), with each of the three signs
/// (F2.22g).
fn random_repeat_bars(doc: &Document, a: usize, b: usize) -> Option<Command> {
    match random_clear_bars(doc, a, b)? {
        Command::ClearBars(range) => Some(Command::RepeatBars {
            range,
            // From bits the range does not use alone.
            span: match (a / 7 + b) % 3 {
                0 => crate::BarRepeatSpan::Two,
                1 => crate::BarRepeatSpan::Four,
                _ => crate::BarRepeatSpan::One,
            },
        }),
        _ => None,
    }
}

/// A random step-input command on `doc`: an overwrite at one of the caret's stops of a random
/// voice (a note, a chord or a rest of a random value), or a semitone or octave shift of random
/// notes. `None` when the document offers nothing to act on.
fn random_step(doc: &Document, op: u8, a: usize, b: usize) -> Option<Command> {
    let voices: Vec<VoiceId> = doc
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .voices()
                .iter()
                .map(crate::document::Voice::id)
        })
        .collect();
    let voice = *voices.get(a % voices.len().max(1))?;
    if op == 9 {
        return random_clear_bars(doc, a, b);
    }
    if op == 13 {
        return random_repeat_bars(doc, a, b);
    }
    if op == 16 {
        return random_add_bars(doc, a, b);
    }
    if op == 0 || op == 8 {
        // Notes to shift, or to move to another voice (F2.22d1): every note of the voice's first non-empty bar, a few of them.
        let notes: Vec<NoteId> = doc
            .bars()
            .ids()
            .iter()
            .filter_map(|&bar| doc.events(voice, bar).ok())
            .flatten()
            .filter_map(|placed| placed.event().chord())
            .flat_map(|chord| chord.notes().map(crate::event::Note::id))
            .skip(b % 7)
            .take(1 + b % 3)
            .collect();
        if notes.is_empty() {
            return None;
        }
        if op == 8 {
            // Whole units half of the time, as the window sends them; otherwise the notes as they
            // are, which may name a part of a chord or of a tuplet.
            let rank = b % 3;
            let units = crate::voice_move_units(doc, &notes, rank);
            let notes = match units.first() {
                Some(unit) if a >= 32 => unit.clone(),
                _ => notes,
            };
            return Some(Command::MoveToVoice { notes, rank });
        }
        let shift = [
            PitchShift::SemitoneUp,
            PitchShift::SemitoneDown,
            PitchShift::OctaveUp,
            PitchShift::OctaveDown,
        ][b % 4];
        return Some(Command::ShiftPitch { notes, shift });
    }
    if op == 3 || op == 4 {
        return random_event_step(doc, voice, op, a, b);
    }
    if op == 7 {
        return random_clear(doc, voice, b);
    }
    if op == 10 {
        return random_plain_values(doc, voice, a, b);
    }
    // A caret walked from the start of a random bar to a random stop.
    let bar = *doc.bars().ids().get(b % doc.bars().len().max(1))?;
    let mut caret = Caret {
        voice,
        bar,
        offset: Duration::ZERO,
    };
    for _ in 0..(a % 4) {
        if let Some(next) = caret.step(doc, Direction::Next) {
            caret = next;
        }
    }
    let base = [
        BaseValue::Whole,
        BaseValue::Half,
        BaseValue::Quarter,
        BaseValue::Eighth,
        BaseValue::Sixteenth,
    ][b % 5];
    let value = NoteValue::new(base, u8::try_from(a % 2).ok()?).ok()?;
    if op == 6 {
        return random_tuplet(doc, &caret, a, b);
    }
    let body = match op {
        1 => NewBody::Rest(RestValue::Value(value)),
        _ => NewBody::Chord {
            value,
            pitches: vec![
                caret
                    .letter(doc, Step::from_index(i64::try_from(a % 7).ok()?))
                    .ok()?,
            ],
            grace: None,
        },
    };
    Some(Command::Overwrite(NewEvent {
        at: caret.placement(),
        body,
    }))
}

/// Step 9 of [`random_step`]: one or two bars emptied, on one staff or several (F2.22d1, precision
/// U5). The focus may come before the anchor, as after a Shift+click.
fn random_clear_bars(doc: &Document, a: usize, b: usize) -> Option<Command> {
    let staves = crate::navigate::staves(doc);
    let bars = doc.bars().ids();
    let cell = |staff: usize, bar: usize| -> Option<BarCell> {
        Some(BarCell {
            staff: *staves.get(staff % staves.len().max(1))?,
            bar: *bars.get(bar % bars.len().max(1))?,
        })
    };
    Some(Command::ClearBars(BarRange {
        anchor: cell(a, b)?,
        focus: cell(a + a % 2, b + b % 2)?,
    }))
}

/// Steps 3 and 4 of [`random_step`]: an event of `voice`'s bars, by `b`, given a new duration
/// (step 3) or its notes tied on (step 4). `None` for a voice without events or a rest to tie.
fn random_event_step(
    doc: &Document,
    voice: VoiceId,
    op: u8,
    a: usize,
    b: usize,
) -> Option<Command> {
    // An event of the voice's bars, by `b`: a new duration for it, or its notes tied on.
    let events: Vec<EventId> = doc
        .bars()
        .ids()
        .iter()
        .filter_map(|&bar| doc.events(voice, bar).ok())
        .flatten()
        .map(|placed| placed.event().id())
        .collect();
    let event = *events.get(b % events.len().max(1))?;
    if op == 3 {
        let base = [
            BaseValue::Whole,
            BaseValue::Half,
            BaseValue::Quarter,
            BaseValue::Eighth,
            BaseValue::Sixteenth,
        ][a % 5];
        let value = NoteValue::new(base, u8::try_from(a % 3).ok()?).ok()?;
        return Some(Command::ChangeDuration { event, value });
    }
    let notes: Vec<NoteId> = doc
        .event(event)?
        .event()
        .chord()?
        .notes()
        .map(crate::event::Note::id)
        .collect();
    Some(Command::TieForward { notes })
}

/// Step 10 of [`random_step`]: a run of the tuplets of a bar of `voice`, turned into plain values
/// (F2.22d2a, precision V8), refused when it would cut another tuplet. `None` for a bar without.
fn random_plain_values(doc: &Document, voice: VoiceId, a: usize, b: usize) -> Option<Command> {
    let with_tuplets: Vec<Vec<EventId>> = doc
        .bars()
        .ids()
        .iter()
        .filter_map(|&bar| doc.events(voice, bar).ok())
        .map(|events| {
            events
                .iter()
                .filter(|placed| placed.event().tuplet().is_some())
                .map(|placed| placed.event().id())
                .collect()
        })
        .filter(|events: &Vec<EventId>| !events.is_empty())
        .collect();
    let events = with_tuplets.get(b % with_tuplets.len().max(1))?;
    let mut runs = crate::plain_value_runs(doc, events);
    let run = a % runs.len().max(1);
    (run < runs.len()).then(|| Command::PlainValues(runs.swap_remove(run)))
}

/// Step 14 of the property test: a dynamic or (by `a`) a hairpin over one or two random cells, as the
/// window adds them (F2.22f1, precisions AB2–AB6). `None` when there is nothing to act on.
fn dynamic_step(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let Some(Command::ClearBars(range)) = random_clear_bars(doc, a, b) else {
        return None;
    };
    let selection = Selection::Range(range);
    let commands = if a.is_multiple_of(2) {
        let text = ["p", "ff", "sfz", "dolce"][b % 4];
        crate::DynamicMark::from_text(text)
            .and_then(|mark| crate::dynamic_commands(doc, &selection, &mark))
    } else {
        let shape = if b.is_multiple_of(2) {
            crate::HairpinShape::CRESCENDO
        } else {
            crate::HairpinShape::DIMINUENDO
        };
        crate::hairpin_commands(doc, &selection, shape)
    };
    let commands = match commands {
        Ok(commands) => commands,
        Err(error) => return Some(Err(error.into())),
    };
    // The same dynamic is there already: no command, so no undo step to check.
    if commands.is_empty() {
        return None;
    }
    Some(
        editor
            .transact(|tx| {
                for command in &commands {
                    tx.execute(command)?;
                }
                Ok(())
            })
            .map(|_| ()),
    )
}

/// Step 15 of the property test (F2.22f2, precisions AB7–AB10), by `a`: slurs over one or two random
/// cells, the first slur of the document put on a side, or J on the cells' notes. `None` when there is
/// nothing to act on.
fn slur_step(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let Some(Command::ClearBars(range)) = random_clear_bars(doc, a, b) else {
        return None;
    };
    let selection = Selection::Range(range);
    let commands = match a % 3 {
        0 => crate::slur_commands(doc, &selection),
        1 => {
            let slur = doc.instruments().find_map(|i| i.slurs().first())?.id();
            Ok(crate::slur_side_command(doc, slur, b.is_multiple_of(2))
                .into_iter()
                .collect())
        }
        _ => crate::next_spelling_commands(doc, &selection.notes(doc)),
    };
    let commands = match commands {
        Ok(commands) => commands,
        Err(error) => return Some(Err(error.into())),
    };
    let before = doc.clone();
    let ran = editor.transact(|tx| {
        for command in &commands {
            tx.execute(command)?;
        }
        Ok(())
    });
    // Nothing planned, or the side it had already: no undo step to check.
    if ran.is_ok() && editor.document().same_content(&before) {
        return None;
    }
    Some(ran.map(|_| ()))
}

/// Step 11 of the property test: an ottava line over one or two random cells, the notes staying in
/// place (F2.22d2a, precisions V3–V5), or (by `a`) the first line of the document removed the same
/// way (V6), in one transaction as the window does it. Removing always succeeds, save for a pitch
/// that would leave the octaves. `None` when there is nothing to act on.
fn ottava_step(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let commands = if a.is_multiple_of(3) {
        let line = doc.instruments().find_map(|i| i.ottavas().first())?.id();
        crate::remove_ottava_commands(doc, line)
    } else {
        let Some(Command::ClearBars(range)) = random_clear_bars(doc, a, b) else {
            return None;
        };
        let kind = crate::OttavaKind::ALL[b % 4];
        Selection::Range(range).ottava_spans(doc).and_then(|spans| {
            let mut commands = Vec::new();
            for (staff, start, end) in spans {
                commands.extend(crate::add_ottava_commands(doc, staff, start, end, kind)?);
            }
            Ok(commands)
        })
    };
    let commands = match commands {
        Ok(commands) => commands,
        Err(error) => return Some(Err(error.into())),
    };
    Some(
        editor
            .transact(|tx| {
                for command in &commands {
                    tx.execute(command)?;
                }
                Ok(())
            })
            .map(|_| ()),
    )
}

/// Step 17 of the property test (F2.22b2): a random meter at a random bar, rewritten or with the
/// bars kept (AH7), by `a` a time signature taken away (AH9) or a bar grouped (AH10). `None` when
/// there is nothing to do.
fn meter_step(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let bar = *doc.bars().ids().get(b % doc.bars().len().max(1))?;
    let (meter, symbol) =
        crate::parse_meter(["3/4", "7/8", "2/2", "4/4", "3+2/8", "6/8", "C", "C|"][a % 8])?;
    let commands: Vec<Command> = match a % 4 {
        0 => crate::remove_meter_command(doc, bar).into_iter().collect(),
        1 => {
            let index = doc.bars().index_of(bar)?;
            let meter = doc.meter_map().meter_at(index).ok()?;
            let grouping = crate::grouping_choices(&meter).first().copied();
            vec![Command::SetBarGrouping { bar, grouping }]
        }
        _ => {
            let change = MeterChange::new(meter).drawn(symbol);
            crate::set_meter_command(doc, bar, change, b.is_multiple_of(3))
                .ok()?
                .into_iter()
                .collect()
        }
    };
    let command = commands.first()?;
    Some(editor.execute(command).map(|_| ()))
}

/// Step 18 of the property test (F2.22b3): a random bar with another length, kind and numbering, as the
/// *Measure properties…* dialog gives them (AH11), in one transaction. `None` when there is nothing to
/// do.
fn properties_step(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    use orchestra_core_time::{BarKind, IrregularBar};
    let doc = editor.document();
    let bar = *doc.bars().ids().get(b % doc.bars().len().max(1))?;
    let length = crate::parse_length(["1/4", "3/4", "5/4", "1/8", "4/4", "7/8", "1/3"][a % 7])?;
    let kind = [BarKind::AlignStart, BarKind::AlignEnd, BarKind::Free][a % 3];
    let new = crate::BarProperties {
        irregular: (!a.is_multiple_of(5)).then_some(IrregularBar { length, kind }),
        uncounted: a.is_multiple_of(2),
        restart: (a % 4 == 1).then_some(40),
    };
    let commands = crate::bar_properties_commands(doc, bar, new).ok()?;
    if commands.is_empty() {
        return None;
    }
    Some(
        editor
            .transact(|tx| {
                for command in &commands {
                    tx.execute(command)?;
                }
                Ok(())
            })
            .map(|_| ()),
    )
}

/// Step 12 of the property test (F2.22d2b): a key from the start of a random bar to the next change
/// (precisions Q2–Q3), or, by `a`, the notes of one or two random cells respelled by their keys (Q6),
/// in one transaction as the window does it. Respelling is never refused. `None` when there is
/// nothing to do.
fn key_step(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let commands = if a.is_multiple_of(2) {
        let bar = *doc.bars().ids().get(b % doc.bars().len().max(1))?;
        let fifths = i8::try_from(a % 15).ok()? - 7;
        let mode = [Mode::Major, Mode::Minor][b % 2];
        crate::key_commands(doc, bar, Key::traditional(fifths, mode).ok()?).ok()?
    } else {
        let Some(Command::ClearBars(range)) = random_clear_bars(doc, a, b) else {
            return None;
        };
        crate::respell_commands(doc, &Selection::Range(range).notes(doc)).ok()?
    };
    if commands.is_empty() {
        return None;
    }
    Some(
        editor
            .transact(|tx| {
                for command in &commands {
                    tx.execute(command)?;
                }
                Ok(())
            })
            .map(|_| ()),
    )
}

/// Step 7 of [`random_step`]: a tuplet of `voice`, by `b`, made plain rests again (F2.22c2c,
/// precision P7; refused when it holds a note). `None` for a voice without tuplets.
fn random_clear(doc: &Document, voice: VoiceId, b: usize) -> Option<Command> {
    let (_, found) = doc.voice(voice)?;
    let mut tuplets: Vec<TupletId> = found.content.tuplets.keys().copied().collect();
    tuplets.sort_unstable();
    let tuplet = *tuplets.get(b % tuplets.len().max(1))?;
    Some(Command::ClearTuplet(tuplet))
}

/// Step 6 of [`random_step`]: a tuplet at `caret` (F2.22c2c), with MuseScore's ratio for 2…9 by
/// `a`, the unit by `b` (dotted a quarter of the time): nested when the caret is inside one,
/// refused across a barline. Every other time (by `b`), when an event starts at the caret, the
/// tuplet keeps it as its first member with its value as the unit (F2.22c2c2, precision T1: what
/// the window does for Primary+2…9 on a selected chord or rest); a whole-bar rest is kept too, to
/// exercise the refusal (precision T3).
fn random_tuplet(doc: &Document, caret: &Caret, a: usize, b: usize) -> Option<Command> {
    let actual = u8::try_from(2 + a % 8).ok()?;
    let normal = [3, 2, 3, 4, 4, 4, 6, 8][a % 8];
    let mut unit = NoteValue::new(
        [BaseValue::Quarter, BaseValue::Eighth, BaseValue::Sixteenth][b % 3],
        u8::from(b % 4 == 3),
    )
    .ok()?;
    let mut keep = None;
    if b % 2 == 1
        && let Some(event) = caret.event(doc)
    {
        keep = Some(event);
        let own = doc
            .event(event)
            .and_then(|found| match found.event().body() {
                EventBody::Chord(chord) => Some(chord.value()),
                EventBody::Rest(rest) => match rest.value() {
                    RestValue::Value(value) => Some(value),
                    RestValue::WholeBar => None,
                },
            });
        if let Some(own) = own {
            unit = own;
        }
    }
    Some(Command::OverwriteTuplet {
        at: caret.placement(),
        tuplet: Tuplet::new(actual, normal, unit).ok()?,
        keep,
    })
}

/// An entry into voice 2, 3 or 4 (by `a`) of a random staff (by `b`) at the start of a random
/// bar, a quarter note, in one transaction with the voices it creates (F2.22c2a): what the
/// window does for Primary+Alt+2–4 then a letter. `None` when the document has no staff.
fn voice_entry(editor: &mut Editor, a: usize, b: usize) -> Option<Result<(), CommandError>> {
    let doc = editor.document();
    let staves: Vec<StaffId> = doc
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .staves()
                .iter()
                .map(crate::document::Staff::id)
        })
        .collect();
    let staff = *staves.get(b % staves.len().max(1))?;
    let bar = *doc.bars().ids().get(a % doc.bars().len().max(1))?;
    let anchor = staff_voice(doc, staff, 0)?;
    let offset = [d(0, 1), d(1, 4), d(1, 8)][a % 3];
    let caret = Caret {
        voice: anchor,
        bar,
        offset,
    };
    let rank = 1 + a % 3;
    Some(
        editor
            .transact(|tx| {
                let voice = staff_voice_for_entry(tx, staff, rank)?;
                let at = caret.in_voice(tx.document(), voice)?;
                let pitch = at.letter(
                    tx.document(),
                    Step::from_index(i64::try_from(b % 7).unwrap_or(0)),
                )?;
                tx.execute(&Command::Overwrite(NewEvent {
                    at: at.placement(),
                    body: chord(v(BaseValue::Quarter), pitch),
                }))
            })
            .map(|_| ()),
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(96))]

    /// Random step-input commands mixed with the random commands of `command_tests` on the rich
    /// document: valid after every command, unchanged after a refusal, do–undo–redo exact, back to
    /// the original after undoing everything.
    #[test]
    fn step_input_keeps_the_document_valid(
        steps in prop::collection::vec(
            (0_u8..20, any::<bool>(), 0_u8..OPS, 0_usize..64, 0_usize..64, 0_u8..4),
            1..24,
        ),
    ) {
        let mut editor = Editor::new(rich());
        let original = editor.document().clone();
        for (step_op, step, op, a, b, action) in steps {
            if step && matches!(step_op, 5 | 11 | 12 | 14 | 15 | 17 | 18 | 19) {
                // An entry into voice 2–4 of a random staff, as the window does it (F2.22c2a), or
                // an ottava line added or removed (F2.22d2a), or a key or a respelling (F2.22d2b),
                // or a dynamic or a hairpin (F2.22f1), or a slur, its side or a spelling (F2.22f2),
                // or a meter or a grouping (F2.22b2), or a bar's properties (F2.22b3), or a copy and a
                // paste (F2C.01a).
                let before = editor.document().clone();
                let ran = match step_op {
                    5 => voice_entry(&mut editor, a, b),
                    11 => ottava_step(&mut editor, a, b),
                    14 => dynamic_step(&mut editor, a, b),
                    15 => slur_step(&mut editor, a, b),
                    17 => meter_step(&mut editor, a, b),
                    18 => properties_step(&mut editor, a, b),
                    19 => crate::paste_tests::paste_step(&mut editor, a, b),
                    _ => key_step(&mut editor, a, b),
                };
                match ran {
                    Some(Ok(())) => {
                        let after = editor.document().clone();
                        prop_assert!(after.validate().is_ok(), "{:?}", after.validate());
                        assert_consistent(&after);
                        if action == 0 {
                            editor.undo().unwrap().unwrap();
                            prop_assert!(editor.document().same_content(&before));
                            editor.redo().unwrap().unwrap();
                            prop_assert!(editor.document().same_content(&after));
                        }
                    }
                    Some(Err(error)) => {
                        prop_assert!(expected_refusal(error), "step {}: {:?}", step_op, error);
                        prop_assert!(editor.document().same_content(&before));
                    }
                    None => {}
                }
                continue;
            }
            let command = if step {
                random_step(editor.document(), step_op, a, b)
            } else {
                random_command(editor.document(), op, a, b)
            };
            let Some(command) = command else { continue };
            let before = editor.document().clone();
            match editor.execute(&command) {
                Ok(changes) => {
                    let after = editor.document().clone();
                    prop_assert!(
                        after.validate().is_ok(),
                        "{:?} left {:?}", command, after.validate()
                    );
                    assert_consistent(&after);
                    if action == 0 && !changes.is_empty() {
                        editor.undo().unwrap().unwrap();
                        prop_assert!(editor.document().same_content(&before));
                        editor.redo().unwrap().unwrap();
                        prop_assert!(editor.document().same_content(&after));
                    }
                }
                Err(error) => {
                    prop_assert!(expected_refusal(error), "{:?}: {:?}", command, error);
                    prop_assert!(editor.document().same_content(&before));
                }
            }
        }
        while editor.undo().unwrap().is_some() {}
        prop_assert!(editor.document().same_content(&original));
    }
}
