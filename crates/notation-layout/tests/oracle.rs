// SPDX-License-Identifier: GPL-3.0-or-later

//! The property-based oracle of the incremental engine (F2.18b2b, decisions O1–O5; ADR-0056
//! EG13): for **any** sequence of commands, undos and redos, the engraver's caches updated from
//! the editor's `ChangeSet`s equal a fresh engraving of the document, cell by cell and bar by bar.
//!
//! # How the commands are chosen (O1)
//! Like `core-model`'s own property test: each step is three random numbers `(op, a, b)`, turned
//! into a command built on the document **as it is now** (an existing voice, bar, event or mark is
//! picked with `a` and `b`), so that most commands are valid. A command the editor refuses is
//! skipped; the test counts the accepted ones and fails if fewer than half of all commands were
//! accepted, so that a generator that only produces refusals cannot pass unnoticed. Two more
//! ops undo and redo.
//!
//! The commands cover everything the cells and columns read (ADR-0056 EG2): events (enter,
//! delete, pitch, value, staff, tie, and since F2.19a1 their marks: articulations, ornaments,
//! fermatas, arpeggios; since F2.19a2 tuplets, created, filled, changed and removed; since
//! F2.19a3 grace notes before and after events), clefs (added, removed, the initial one), keys (added,
//! removed, the initial one, an instrument's own override), and the bars' **beat layout** (meter
//! changes in both modes, additive meters, a section or a single bar regrouped, pickups aligned
//! at either end, free bars), plus bars inserted and deleted. Since F2.19c1 dynamics and
//! hairpins too, and the check also places every bar in rows of three from both engines and
//! compares the rows item for item, so what the row draws (beams, ties, slurs, tuplets, dynamics,
//! hairpins) is covered as well. Since F2.19c2b ottava lines too (op 26): added on any staff, over
//! a part of a bar or several bars (so across the rows), moved, given another kind and removed;
//! the cells under them change (their noteheads move by the line's octaves) and the rows draw
//! the lines. Since F2.20a3b forced breaks too (op 27): a system break, a page break or none
//! before any bar (the first bar's is refused), which the page view's breaking must follow like
//! a fresh one. Since F2.20b2 the spacing too (op 30): the global spacing and the factors of
//! passages of bars, which rescale or rebuild the columns and move the systems' breaks. Since F2.22e1 the instruments
//! too (op 32): added and removed, down to none. The beat layout is there because
//! the oracle's first run found a bug in it: a 3/4 bar rewritten as 6/8 keeps its length, so no
//! note moves, yet every beam changes; the cell's context now carries the bar's beat counting.
//!
//! # The document (O2)
//! Eight bars of 4/4 in C major, a piano (two staves, a voice on each) and a B♭ clarinet (one
//! staff, written a major second above its sound), with notes, chords and rests in every bar:
//! varied enough for every rule of S1 and S2, small enough that a full engraving after every step
//! stays cheap. The clarinet makes the written key differ from the concert key, and every case
//! picks at random whether the score is engraved at written or at concert pitch. Since F2.20a1
//! the clarinet has a second voice on its staff, written in every other bar, so voiced cells and
//! shared columns are compared too.
//!
//! # How many cases
//! 64 by default, so `cargo xtask check` stays fast; `PROPTEST_CASES=5000` (for example) runs
//! more by hand when the engine changes.
//!
//! # Failures (O5)
//! `proptest` shrinks a failure to a minimal sequence and saves its seed in
//! `tests/oracle.proptest-regressions`, which is committed: the case then runs forever.

#![expect(
    clippy::expect_used,
    reason = "test setup with known-valid inputs: a failure is a bug in the test"
)]

use std::sync::atomic::{AtomicUsize, Ordering};

use orchestra_core_model::{
    Alteration, Arpeggio, Articulation, ArticulationSet, BarCell, BarId, BarRange, BarRepeatSpan,
    BaseValue, BreakKind, Clef, ClefSign, Command, Document, DocumentBuilder, DynamicLevel,
    DynamicMark, DynamicPlacement, Editor, EventChange, EventId, Fermata, Grace, GraceAttach,
    GraceKind, HairpinKind, HairpinShape, HairpinStyle, Initial, InstrumentKind, Interval, Key,
    KeyOverride, KeySignature, MarkSpec, MeterMode, Metronome, Mode, NewBody, NewEvent,
    NewInstrument, NoteId, NoteValue, ObjectRef, Ornament, OtherDynamic, OttavaKind, Pitch,
    Placement, RestValue, ScorePoint, SlurPlacement, Spacing, SpacingFactor, StaffId, Step,
    TempoMark, Tie, TremoloStrokes, Tuplet, TupletBracket, TupletDisplay, TupletId, TupletNumber,
    VoiceId,
};
use orchestra_core_time::{
    BarIndex, BarKind, BeatGrouping, Duration, IrregularBar, Meter, MeterChange, MeterMap,
    MeterSymbol, Rational, Tempo,
};
use orchestra_notation_layout::breaking::Breaker;
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::line::{
    BarInput, PlacedRow, PrefixGaps, RowSetting, place, place_row,
};
use orchestra_notation_layout::names::Names;
use orchestra_notation_layout::numbers;
use orchestra_notation_layout::page::{PageGeometry, PageView, PlacedSystem};
use orchestra_notation_layout::text::Words;
use proptest::prelude::*;
use proptest::test_runner::{Config, FileFailurePersistence, TestRunner};

/// How many kinds of step there are (see [`step`]): `0..UNDO` are commands, then undo and redo.
const OPS: u8 = 33;

/// The op that undoes the last command.
const UNDO: u8 = 18;

/// The op that redoes the last undone command.
const REDO: u8 = 19;

/// The number of cases when `PROPTEST_CASES` is not set: enough to cover every op many times in
/// a run of `cargo xtask check` (about a second in release, a few in debug).
const DEFAULT_CASES: u32 = 64;

/// A whole-note fraction.
fn d(num: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(num, den).expect("valid fraction"))
}

/// A pitch from a table of 21 (seven steps around C4–B5, flat, natural or sharp).
fn pitch(k: usize) -> Pitch {
    let steps = [
        Step::C,
        Step::D,
        Step::E,
        Step::F,
        Step::G,
        Step::A,
        Step::B,
    ];
    let step = steps[k % 7];
    let octave = if (k / 7).is_multiple_of(2) { 4 } else { 5 };
    let semitones = i64::try_from(k % 3).expect("small") - 1;
    Pitch::new(
        step,
        Alteration::chromatic(semitones).expect("valid"),
        octave,
    )
}

/// The starting document (O2).
fn start() -> Document {
    let meter = Meter::new(&[4], 4).expect("4/4");
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
    let mut b = DocumentBuilder::new(
        MeterMap::new(MeterChange::new(meter)).expect("map"),
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
        Key::traditional(0, Mode::Major).expect("key"),
    )
    .expect("builder");
    let bars: Vec<BarId> = (0..8).map(|_| b.add_bar().expect("bar")).collect();
    let unison = Interval::new(0, Rational::ZERO);
    let piano = b
        .add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])
        .expect("piano");
    let clarinet = b
        .add_instrument_track(
            "Clarinet in B-flat",
            // Written to sounding: a major second down (one diatonic step, two semitones).
            Interval::new(-1, Rational::from_integer(-2).expect("-2")),
            &[Clef::TREBLE],
        )
        .expect("clarinet");
    let mut voices: Vec<VoiceId> = [piano, clarinet]
        .iter()
        .flat_map(|t| {
            b.document()
                .track(*t)
                .expect("track")
                .instrument()
                .voices()
                .iter()
                .map(orchestra_core_model::Voice::id)
                .collect::<Vec<_>>()
        })
        .collect();
    // A second voice on the clarinet's staff (F2.20a1), written in every other bar: the cells of
    // those bars are voiced (stems by voice, shared columns), the others not, and the commands
    // move notes in and out of them.
    let clarinet_staff = b
        .document()
        .track(clarinet)
        .expect("clarinet")
        .instrument()
        .staves()
        .first()
        .expect("staff")
        .id();
    voices.push(b.add_voice(clarinet_staff).expect("second voice"));
    // The last bar stays empty (F2.19a2): room for tuplets to be entered note by note.
    for (bar_index, &bar) in bars.iter().enumerate().take(bars.len() - 1) {
        for (v, &voice) in voices.iter().enumerate() {
            if v == 3 && bar_index % 2 == 1 {
                continue;
            }
            let k = bar_index * 3 + v;
            // A quarter, two eighths, a half (or a rest for variety): a full 4/4 bar.
            let mut at = |offset: Duration, value: BaseValue, pitches: &[Pitch]| {
                let place = Placement::new(voice, bar, offset);
                if pitches.is_empty() {
                    b.add_rest(place, RestValue::Value(NoteValue::plain(value)))
                        .expect("rest");
                } else {
                    b.add_chord(place, NoteValue::plain(value), pitches)
                        .expect("chord");
                }
            };
            let low = if v == 1 { 7 } else { 0 }; // the piano's left hand a little lower
            at(d(0, 1), BaseValue::Quarter, &[pitch(k + low)]);
            at(d(1, 4), BaseValue::Eighth, &[pitch(k + 2 + low)]);
            at(d(3, 8), BaseValue::Eighth, &[pitch(k + 4 + low)]);
            if k % 4 == 0 {
                at(d(1, 2), BaseValue::Half, &[]);
            } else {
                at(
                    d(1, 2),
                    BaseValue::Half,
                    &[pitch(k + low), pitch(k + 2 + low)],
                );
            }
        }
    }
    b.build().expect("valid document")
}

/// Every event of the document: (voice, its staff, event, first note if a chord).
fn events(doc: &Document) -> Vec<(VoiceId, StaffId, EventId, Option<NoteId>)> {
    let mut out = Vec::new();
    for track in doc.tracks() {
        for voice in track.instrument().voices() {
            for b in 0..doc.bars().len() {
                let bar = BarIndex::new(u32::try_from(b).expect("small"));
                for placed in voice.events_at(bar) {
                    let event = placed.event();
                    let note = event
                        .chord()
                        .and_then(|c| c.notes().next())
                        .map(orchestra_core_model::Note::id);
                    out.push((voice.id(), event.staff(), event.id(), note));
                }
            }
        }
    }
    out
}

/// One random step turned into a command on the current document, or `None` for an undo or a
/// redo (handled by the caller: [`UNDO`] and [`REDO`]) or when nothing fits.
///
/// `a` and `b` pick what the command acts on (an event, a bar, a staff…) and its parameters, each
/// modulo the number of choices, so every value is meaningful whatever the document holds.
fn step(doc: &Document, op: u8, a: usize, b: usize, known: &[TupletId]) -> Option<Command> {
    // The bar the command acts on, for every kind of step.
    let bars = doc.bars().ids();
    let bar = *bars.get(b % bars.len())?;
    if op == 32 {
        return instrument_step(doc, a, b);
    }
    // Every other step picks a staff, a voice or an event: nothing fits a score without tracks.
    if doc.tracks().is_empty() {
        return None;
    }
    match op {
        0..=5 => event_step(doc, op, a, b, bar),
        17 => marks_step(doc, a, b),
        20..=23 => tuplet_step(doc, op, a, b, bar, known),
        24 => grace_step(doc, a, b, bar),
        25 => dynamics_step(doc, a, b, bar),
        26 => ottava_step(doc, a, b, bar),
        27 => Some(break_step(a, bar)),
        28 => slur_step(doc, a, b, bar),
        29 => tempo_step(doc, a, b, bar),
        30 => spacing_step(doc, a, b),
        31 => repeat_step(doc, a, b, bar),
        6..=9 | 15 | 16 => mark_step(doc, op, a, b, bar),
        10..=14 => bar_step(doc, op, a, b, bar),
        _ => None,
    }
}

/// The slurs (op 28, F2.20a4): one added from an event to one of the next six of its voice (so
/// often across bars, and across the systems of the narrow page), above, below or automatic; one
/// removed; or an event moved to another bar, which moves the slurs on it without naming them in
/// the `ChangeSet` (the index of drawn objects must follow them). Often refused (a slur already
/// there, an event without a slot), which the acceptance count tolerates.
fn slur_step(doc: &Document, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let all = events(doc);
    let slurs: Vec<_> = doc
        .tracks()
        .iter()
        .flat_map(|t| t.instrument().slurs().iter().map(|s| (s.id(), s.start())))
        .collect();
    Some(match a % 4 {
        0 | 1 => {
            let (voice, _, start, _) = *all.get(b % all.len().max(1))?;
            // The (1 + a/4 % 6)-th event after the start in the same voice.
            let end = all
                .iter()
                .skip_while(|e| e.2 != start)
                .filter(|e| e.0 == voice)
                .nth(1 + (a / 4) % 6)?
                .2;
            let placement = match b % 3 {
                0 => SlurPlacement::Above,
                1 => SlurPlacement::Below,
                _ => SlurPlacement::Auto,
            };
            Command::AddMark(MarkSpec::Slur {
                start,
                end,
                placement,
            })
        }
        2 => Command::RemoveMark(ObjectRef::Slur(slurs.get(b % slurs.len().max(1))?.0)),
        _ => {
            // A slurred event (its start) moved to the first beat of `bar`.
            let (_, event) = *slurs.get(b % slurs.len().max(1))?;
            Command::ChangeEvent {
                event,
                change: EventChange::Move {
                    bar,
                    offset: d(0, 1),
                },
            }
        }
    })
}

/// The tempo marks (op 29, F2.20a4): one added on any quarter of `bar`, or one removed. A mark on
/// the very first point is refused (that is the initial tempo).
fn tempo_step(doc: &Document, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let marks = doc.tempo_marks().as_slice();
    if a.is_multiple_of(3) {
        let id = marks.get(b % marks.len().max(1))?.id();
        return Some(Command::RemoveMark(ObjectRef::TempoMark(id)));
    }
    let tempo = Tempo::new(
        d(1, 4),
        Rational::from_integer(i64::try_from(60 + a % 80).ok()?).ok()?,
    )
    .ok()?;
    Some(Command::AddMark(MarkSpec::Tempo {
        at: ScorePoint::new(bar, d(i64::try_from(b % 4).ok()?, 4)),
        mark: TempoMark::immediate(None, Metronome::shown(tempo)).ok()?,
    }))
}

/// The step on the spacing (op 30, F2.20b2, ADR-0060): one time in four the global spacing (a
/// density, a contrast and a padding each picked among three values, so that the same spacing
/// comes back and an edit that changes only the density, or only the padding, is drawn too);
/// otherwise a factor (or none) on a passage of one to four bars from bar `b`, so that passages
/// overlap, shrink and are removed, and bars inserted inside one join it. Some are refused (the
/// spacing already there), which the acceptance count tolerates.
fn spacing_step(doc: &Document, a: usize, b: usize) -> Option<Command> {
    if a.is_multiple_of(4) {
        let density = [80, 100, 150][(a / 4) % 3];
        let contrast = [50, 70, 100][(a / 12) % 3];
        let padding = [30, 45, 80][b % 3];
        return Some(Command::SetSpacing(
            Spacing::new(density, contrast, padding).ok()?,
        ));
    }
    let bars = doc.bars().ids();
    let first = b % bars.len();
    let passage: Vec<BarId> = bars.iter().skip(first).take(1 + a % 4).copied().collect();
    let factor = match (a / 4) % 4 {
        0 => None,
        k => Some(SpacingFactor::new([60, 100, 150][k - 1]).ok()?),
    };
    Some(Command::SetBarSpacing {
        bars: passage,
        factor,
    })
}

/// The step on instruments (op 32, F2.22e1, ADR-0068): one renamed, one of any kind added anywhere in the
/// score, or one removed with its music, down to a score without instruments, which the engine
/// and the page views must follow like a fresh one.
fn instrument_step(doc: &Document, a: usize, b: usize) -> Option<Command> {
    let tracks = doc.tracks();
    // Another name or short name (F2.22e3a): only the first system's names, only the others', both,
    // none; short and long enough to change the indentation, on one line and on several.
    if b % 7 == 1 {
        let track = tracks.get(a % tracks.len().max(1))?;
        return Some(Command::RenameInstrument {
            track: track.id(),
            name: ["New", "Clarinetto basso in Si♭", "Flute"][a / 3 % 3].to_owned(),
            abbreviation: ["", "Fl.", "Cl. b. 2"][b / 7 % 3].to_owned(),
        });
    }
    if b.is_multiple_of(3) {
        let track = tracks.get(a % tracks.len().max(1))?;
        return Some(Command::RemoveInstrument(track.id()));
    }
    let kind = InstrumentKind::ALL[a % InstrumentKind::ALL.len()];
    Some(Command::AddInstrument {
        instrument: NewInstrument::of_kind(kind, "New").ok()?,
        at: b % (tracks.len() + 1),
    })
}

/// The step on forced breaks (op 27, F2.20a3b, ADR-0059): a system break, a page break or none
/// before `bar`. On the first bar a break is refused, which the acceptance count tolerates.
const fn break_step(a: usize, bar: BarId) -> Command {
    let kind = match a % 3 {
        0 => Some(BreakKind::System),
        1 => Some(BreakKind::Page),
        _ => None,
    };
    Command::SetBreak { bar, kind }
}

/// The steps on events (ops 0–5): enter, delete, pitch, value, staff, tie.
fn event_step(doc: &Document, op: u8, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let voices: Vec<VoiceId> = doc
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .voices()
                .iter()
                .map(orchestra_core_model::Voice::id)
        })
        .collect();
    let all = events(doc);
    let event = all.get(a % all.len().max(1)).copied();
    let values = [
        BaseValue::Sixteenth,
        BaseValue::Eighth,
        BaseValue::Quarter,
        BaseValue::Half,
    ];
    Some(match op {
        0 => Command::EnterEvent(NewEvent {
            at: Placement::new(
                *voices.get(a % voices.len())?,
                bar,
                d(i64::try_from(a % 8).ok()?, 8),
            ),
            body: NewBody::Chord {
                value: NoteValue::plain(values[b % 4]),
                pitches: vec![pitch(a + b)],
                grace: None,
            },
        }),
        1 => Command::DeleteEvent(event?.2),
        2 => Command::ChangeEvent {
            event: event?.2,
            change: EventChange::Pitch {
                note: event?.3?,
                pitch: pitch(b),
            },
        },
        3 => Command::ChangeEvent {
            event: event?.2,
            change: EventChange::Value(NoteValue::plain(values[b % 4])),
        },
        4 => {
            // Move a piano event to its other staff (cross-staff notation).
            let (_, staff, id, _) = event?;
            let piano = doc.tracks().first()?.instrument();
            let other = piano
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
                .find(|s| *s != staff)?;
            piano.staff(staff)?;
            Command::ChangeEvent {
                event: id,
                change: EventChange::Staff(other),
            }
        }
        5 => {
            // Tie a note to the next event's first note in the same voice.
            let (voice, _, id, note) = event?;
            let next = all
                .iter()
                .skip_while(|e| e.2 != id)
                .skip(1)
                .find(|e| e.0 == voice)?;
            Command::ChangeEvent {
                event: id,
                change: EventChange::Tie {
                    note: note?,
                    tie: Tie::To(next.3?),
                },
            }
        }
        _ => return None,
    })
}

/// The step on an event's marks (op 17, F2.19a1).
fn marks_step(doc: &Document, a: usize, b: usize) -> Option<Command> {
    let all = events(doc);
    let event = all.get(a % all.len().max(1)).copied();
    // The marks of an event (F2.19a1): articulations from the bits of `b`, or an
    // ornament, a fermata or an arpeggio, each sometimes removed again.
    let (_, _, id, _) = event?;
    let change = match a % 4 {
        0 => EventChange::Articulations(
            Articulation::ALL
                .into_iter()
                .enumerate()
                .filter(|(k, _)| (b >> k) & 1 == 1)
                .map(|(_, articulation)| articulation)
                .collect::<ArticulationSet>(),
        ),
        1 => EventChange::Ornament(match b % 4 {
            0 => None,
            1 => Some(Ornament::Trill {
                auxiliary: Some(Alteration::chromatic(1).ok()?),
            }),
            2 => Some(Ornament::Mordent),
            _ => Some(Ornament::Tremolo(TremoloStrokes::new(2).ok()?)),
        }),
        2 => EventChange::Fermata(if b.is_multiple_of(2) {
            None
        } else {
            Some(Fermata::Normal)
        }),
        _ => EventChange::Arpeggio(match b % 3 {
            0 => None,
            1 => Some(Arpeggio::Up),
            _ => Some(Arpeggio::NonArpeggio),
        }),
    };
    Some(Command::ChangeEvent { event: id, change })
}

/// The first free twelfth of a whole note in `bar` of `voice`, starting from twelfth `from` (mod
/// 12) and wrapping: an offset k/12 such that no event of the voice sounds during [k/12,
/// (k+1)/12). `None` if the bar is full.
fn free_twelfth(doc: &Document, voice: VoiceId, bar: BarId, from: usize) -> Option<Duration> {
    let (_, v) = doc.voice(voice)?;
    let index = doc.bars().index_of(bar)?;
    let length = doc.meter_map().bar_length(index).ok()?;
    let busy: Vec<(Duration, Duration)> = v
        .events_at(index)
        .iter()
        .filter_map(|placed| {
            let len = v.metric_duration(placed.event(), length).ok()?;
            Some((placed.offset(), placed.offset().checked_add(len).ok()?))
        })
        .collect();
    (0..12).map(|k| (from + k) % 12).find_map(|k| {
        let start = d(i64::try_from(k).ok()?, 12);
        let end = d(i64::try_from(k + 1).ok()?, 12);
        let free = end <= length && busy.iter().all(|(s, e)| *e <= start || *s >= end);
        free.then_some(start)
    })
}

/// The step on grace notes (op 24, F2.19a3): an acciaccatura or an appoggiatura, eighth or
/// sixteenth, entered `Before` an event of the step's bar (at its offset) or `After` one (where it
/// ends, the bar's end included).
fn grace_step(doc: &Document, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let voices: Vec<&orchestra_core_model::Voice> = doc
        .tracks()
        .iter()
        .flat_map(|t| t.instrument().voices().iter())
        .collect();
    let voice = *voices.get(a % voices.len())?;
    let index = doc.bars().index_of(bar)?;
    let length = doc.meter_map().bar_length(index).ok()?;
    let main: Vec<(Duration, Duration)> = voice
        .events_at(index)
        .iter()
        .filter(|p| p.event().grace().is_none())
        .filter_map(|p| {
            let len = voice.metric_duration(p.event(), length).ok()?;
            Some((p.offset(), p.offset().checked_add(len).ok()?))
        })
        .collect();
    let &(start, end) = main.get(b % main.len().max(1))?;
    let after = a % 2 == 1;
    let grace = Grace {
        kind: if b.is_multiple_of(2) {
            GraceKind::Acciaccatura
        } else {
            GraceKind::Appoggiatura
        },
        attach: if after {
            GraceAttach::After
        } else {
            GraceAttach::Before
        },
    };
    let value = if (a / 2).is_multiple_of(2) {
        BaseValue::Eighth
    } else {
        BaseValue::Sixteenth
    };
    Some(Command::EnterEvent(NewEvent {
        at: Placement::new(voice.id(), bar, if after { end } else { start }),
        body: NewBody::Chord {
            value: NoteValue::plain(value),
            pitches: vec![pitch(a + 2 * b)],
            grace: Some(grace),
        },
    }))
}

/// The steps on tuplets (ops 20–23, F2.19a2): a new empty tuplet (sometimes nested in one
/// already there), a note entered into a tuplet, a tuplet's ratio or look changed, a tuplet
/// removed. A new tuplet has no notes until op 21 enters some: the oracle sees tuplets grow note
/// by note, as while typing, incomplete ones included. `known` are the tuplets created so far;
/// only those that still exist are used.
fn tuplet_step(
    doc: &Document,
    op: u8,
    a: usize,
    b: usize,
    bar: BarId,
    known: &[TupletId],
) -> Option<Command> {
    let voices: Vec<&orchestra_core_model::Voice> = doc
        .tracks()
        .iter()
        .flat_map(|t| t.instrument().voices().iter())
        .collect();
    // The known tuplets that still exist, with their voice.
    let alive: Vec<(VoiceId, TupletId)> = known
        .iter()
        .filter_map(|t| {
            voices
                .iter()
                .find(|v| v.tuplet(*t).is_some())
                .map(|v| (v.id(), *t))
        })
        .collect();
    let looks = [
        TupletDisplay {
            bracket: TupletBracket::Auto,
            number: TupletNumber::Actual,
        },
        TupletDisplay {
            bracket: TupletBracket::Shown,
            number: TupletNumber::Ratio,
        },
        TupletDisplay {
            bracket: TupletBracket::Hidden,
            number: TupletNumber::Hidden,
        },
    ];
    let eighth = NoteValue::plain(BaseValue::Eighth);
    Some(match op {
        20 => {
            let (actual, normal) = [(3, 2), (5, 4), (2, 3)][b % 3];
            let voice = voices.get(a % voices.len())?.id();
            // Sometimes nested in a tuplet of the same voice.
            let parent = alive
                .iter()
                .filter(|(v, _)| *v == voice)
                .nth(b % 4)
                .map(|(_, t)| *t);
            Command::AddTuplet {
                voice,
                tuplet: Tuplet::new(actual, normal, eighth)
                    .ok()?
                    .with_display(looks[a % 3]),
                parent,
            }
        }
        21 => {
            let (voice, tuplet) = *alive.get(a % alive.len().max(1))?;
            // The first offset on the grid of 3:2 eighths (1/12) whose twelfth is free in this
            // voice and bar: entering over a note is refused, which would test nothing.
            // Every other time the last bar, which starts empty, else the step's bar.
            let bar = if (b / 2).is_multiple_of(2) {
                *doc.bars().ids().last()?
            } else {
                bar
            };
            let offset = free_twelfth(doc, voice, bar, b)?;
            Command::EnterEvent(NewEvent {
                at: Placement::new(voice, bar, offset).in_tuplet(tuplet),
                body: NewBody::Chord {
                    value: eighth,
                    pitches: vec![pitch(a + b)],
                    grace: None,
                },
            })
        }
        22 => {
            let (_, tuplet) = *alive.get(a % alive.len().max(1))?;
            let (actual, normal) = [(3, 2), (6, 4), (2, 3)][b % 3];
            Command::ChangeTuplet {
                tuplet,
                to: Tuplet::new(actual, normal, eighth)
                    .ok()?
                    .with_display(looks[b % 3]),
            }
        }
        _ => {
            let (_, tuplet) = *alive.get(a % alive.len().max(1))?;
            Command::RemoveTuplet(tuplet)
        }
    })
}

/// The steps on clefs and keys (ops 6–9, 15, 16): added, removed, an instrument's own key, the
/// initial key or clef.
fn mark_step(doc: &Document, op: u8, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let staves: Vec<StaffId> = doc
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
        })
        .collect();
    Some(match op {
        6 => {
            let clefs = [
                Clef::TREBLE,
                Clef::BASS,
                Clef::new(ClefSign::C, 3, 0).ok()?,
                Clef::new(ClefSign::C, 4, 0).ok()?,
            ];
            Command::AddMark(MarkSpec::Clef {
                staff: *staves.get(a % staves.len())?,
                at: ScorePoint::new(bar, d(i64::try_from(a % 2).ok()?, 2)),
                clef: clefs[a % 4],
            })
        }
        7 => {
            let marks: Vec<ObjectRef> = doc
                .tracks()
                .iter()
                .flat_map(|t| t.instrument().staves().iter())
                .flat_map(|s| {
                    s.clef_changes()
                        .as_slice()
                        .iter()
                        .map(|m| ObjectRef::ClefChange(m.id()))
                })
                .collect();
            Command::RemoveMark(*marks.get(a % marks.len().max(1))?)
        }
        8 => Command::AddMark(MarkSpec::Key {
            // At the start of the bar or in its middle: a key change in the middle leaves its own
            // bar's context (read at the start) unchanged and changes the next bar's.
            at: ScorePoint::new(bar, d(i64::try_from(b % 2).ok()?, 2)),
            key: Key::traditional(i8::try_from(a % 7).ok()? - 3, Mode::Major).ok()?,
        }),
        9 => {
            let marks = doc.key_changes().as_slice();
            Command::RemoveMark(ObjectRef::KeyChange(
                marks.get(a % marks.len().max(1))?.id(),
            ))
        }
        15 => {
            // An instrument's own key from this bar (or back to the score's key).
            let track = doc.tracks().get(a % doc.tracks().len())?;
            let key = if a.is_multiple_of(3) {
                KeyOverride::FollowScore
            } else {
                KeyOverride::Signature(KeySignature::Key(
                    Key::traditional(i8::try_from(a % 5).ok()? - 2, Mode::Minor).ok()?,
                ))
            };
            Command::AddMark(MarkSpec::KeyOverride {
                instrument: track.instrument().id(),
                at: ScorePoint::new(bar, d(i64::try_from(b % 2).ok()?, 4)),
                key,
            })
        }
        16 => {
            // The key at the start of the score, or a staff's first clef.
            if a.is_multiple_of(2) {
                Command::SetInitial(Initial::Key(
                    Key::traditional(i8::try_from(b % 9).ok()? - 4, Mode::Major).ok()?,
                ))
            } else {
                Command::SetInitial(Initial::Clef {
                    staff: *staves.get(b % staves.len())?,
                    clef: if b.is_multiple_of(3) {
                        Clef::BASS
                    } else {
                        Clef::TREBLE
                    },
                })
            }
        }
        _ => return None,
    })
}

/// The dynamics and hairpins (op 25, F2.19c1): added (named dynamics, letters composed, free text;
/// crescendos and diminuendos, some to or from niente, some across several bars and so across the
/// rows `check` places) and removed. They live outside the cells, so the cells must not change;
/// the rows compared by `check` draw them.
fn dynamics_step(doc: &Document, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let track = doc.tracks().get(a % doc.tracks().len())?;
    let instrument = track.instrument();
    let staff = instrument.staves().get(b % instrument.staves().len())?.id();
    let placement = DynamicPlacement::instrument(staff);
    let quarter = |k: usize| d(i64::try_from(k % 4).unwrap_or(0), 4);
    Some(match a % 4 {
        0 => {
            let mark = match b % 6 {
                0 => DynamicMark::Level(DynamicLevel::P),
                1 => DynamicMark::Level(DynamicLevel::Ff),
                2 => DynamicMark::Sfz,
                3 => DynamicMark::Fp,
                4 => DynamicMark::Other(OtherDynamic::new("sfffz", None).ok()?),
                _ => DynamicMark::Other(OtherDynamic::new("più f", None).ok()?),
            };
            Command::AddMark(MarkSpec::Dynamic {
                instrument: instrument.id(),
                at: ScorePoint::new(bar, quarter(b)),
                placement,
                mark,
            })
        }
        1 => {
            // From a quarter of this bar to a quarter of this bar or one up to three bars later.
            let bars = doc.bars().ids();
            let here = bars.iter().position(|x| *x == bar)?;
            let later = (a / 4) % 4;
            let end_bar = *bars.get((here + later).min(bars.len() - 1))?;
            let (start, mut end) = (quarter(b), quarter(b + 1 + a / 16));
            if end_bar == bar && end <= start {
                end = d(1, 1);
            }
            Command::AddMark(MarkSpec::Hairpin {
                instrument: instrument.id(),
                start: ScorePoint::new(bar, start),
                end: ScorePoint::new(end_bar, end),
                placement,
                shape: HairpinShape {
                    kind: if b.is_multiple_of(2) {
                        HairpinKind::Crescendo
                    } else {
                        HairpinKind::Diminuendo
                    },
                    style: HairpinStyle::Wedge,
                    niente: a.is_multiple_of(5),
                },
            })
        }
        2 => {
            let all = instrument.dynamics();
            Command::RemoveMark(ObjectRef::Dynamic(all.get(b % all.len().max(1))?.id()))
        }
        _ => {
            let all = instrument.hairpins();
            Command::RemoveMark(ObjectRef::Hairpin(all.get(b % all.len().max(1))?.id()))
        }
    })
}

/// The ottava lines (op 26, F2.19c2b): one added on any staff, from a quarter of this bar to a
/// quarter of this bar or up to three bars later (across the rows of three `check` places), of
/// any of the six kinds; one moved to another end and kind; one removed. Often refused (an
/// overlap on the staff), which the acceptance count tolerates.
fn ottava_step(doc: &Document, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let staves: Vec<StaffId> = doc
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
        })
        .collect();
    let lines: Vec<_> = doc
        .tracks()
        .iter()
        .flat_map(|t| t.instrument().ottavas().iter().copied())
        .collect();
    let bars = doc.bars().ids();
    let here = bars.iter().position(|x| *x == bar)?;
    let quarter = |k: usize| d(i64::try_from(k % 4).unwrap_or(0), 4);
    let end_bar = *bars.get((here + (a / 4) % 4).min(bars.len() - 1))?;
    let (start, mut end) = (quarter(b), quarter(b + 1 + a / 16));
    if end_bar == bar && end <= start {
        end = d(1, 1);
    }
    let kind = OttavaKind::ALL[(a / 3) % OttavaKind::ALL.len()];
    Some(match a % 3 {
        0 => Command::AddMark(MarkSpec::Ottava {
            staff: *staves.get(b % staves.len())?,
            start: ScorePoint::new(bar, start),
            end: ScorePoint::new(end_bar, end),
            kind,
        }),
        1 => {
            let line = lines.get(b % lines.len().max(1))?;
            Command::ChangeMark {
                mark: ObjectRef::Ottava(line.id()),
                to: MarkSpec::Ottava {
                    staff: line.staff(),
                    start: ScorePoint::new(bar, start),
                    end: ScorePoint::new(end_bar, end),
                    kind,
                },
            }
        }
        _ => Command::RemoveMark(ObjectRef::Ottava(lines.get(b % lines.len().max(1))?.id())),
    })
}

/// Bar-repeat signs over one to four bars of a staff (of one, two or four bars each: F2.22g), or a range of bars emptied, the signs in it
/// and after it included (op 31, F2.22d3).
fn repeat_step(doc: &Document, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let staves: Vec<_> = doc
        .tracks()
        .iter()
        .flat_map(|t| {
            t.instrument()
                .staves()
                .iter()
                .map(orchestra_core_model::Staff::id)
        })
        .collect();
    let staff = *staves.get(b % staves.len().max(1))?;
    let bars = doc.bars().ids();
    let here = bars.iter().position(|x| *x == bar)?;
    let end = *bars.get((here + a / 4 % 4).min(bars.len() - 1))?;
    let range = BarRange {
        anchor: BarCell { staff, bar },
        focus: BarCell { staff, bar: end },
    };
    Some(if a.is_multiple_of(4) {
        Command::ClearBars(range)
    } else {
        Command::RepeatBars {
            range,
            span: match b % 3 {
                0 => BarRepeatSpan::One,
                1 => BarRepeatSpan::Two,
                _ => BarRepeatSpan::Four,
            },
        }
    })
}

/// The steps on bars and their beats (ops 10–14): meters, bars inserted and deleted, one bar
/// regrouped, irregular bars.
fn bar_step(doc: &Document, op: u8, a: usize, b: usize, bar: BarId) -> Option<Command> {
    let bars = doc.bars().ids();
    Some(match op {
        10 => {
            // Simple, compound and additive meters; 3/4 and 6/8 have the same length but beats in
            // different places, the case the first run of the oracle caught. 4/4 also comes
            // counted [2, 2]/4 for the whole section (a grouping that changes no beat length but
            // turns off the half-bar beaming of plain 4/4).
            // C and the cut C (F2.22b4): a time signature drawn anew while no beat changes.
            let change = match a % 9 {
                6 => MeterChange::new(Meter::new(&[4], 4).ok()?).drawn(MeterSymbol::Common),
                7 => MeterChange::new(Meter::new(&[2], 2).ok()?).drawn(MeterSymbol::Cut),
                8 => MeterChange::new(Meter::new(&[2], 2).ok()?),
                0 => MeterChange::new(Meter::new(&[3], 4).ok()?),
                1 => MeterChange::new(Meter::new(&[4], 4).ok()?),
                2 => MeterChange::new(Meter::new(&[6], 8).ok()?),
                3 => MeterChange::new(Meter::new(&[2], 4).ok()?),
                4 => MeterChange::new(Meter::new(&[3, 2], 8).ok()?),
                _ => MeterChange::with_grouping(
                    Meter::new(&[4], 4).ok()?,
                    BeatGrouping::new(&[2, 2], 4).ok()?,
                ),
            };
            Command::ChangeMeter {
                bar,
                change: Some(change),
                mode: if a.is_multiple_of(2) {
                    MeterMode::Rewrite
                } else {
                    MeterMode::KeepBars
                },
            }
        }
        11 => Command::InsertBars {
            at: BarIndex::new(u32::try_from(b % (bars.len() + 1)).ok()?),
            count: 1,
        },
        12 if bars.len() > 2 => Command::DeleteBars {
            at: BarIndex::new(u32::try_from(b % bars.len()).ok()?),
            count: 1,
        },
        13 => {
            // One bar regrouped (only the groupings that fit its meter are accepted; 4/4 is the
            // most common meter here, so most of them are), or given back its section's counting.
            let grouping = match a % 4 {
                0 => Some(BeatGrouping::new(&[3, 1], 4).ok()?),
                1 => Some(BeatGrouping::new(&[1, 3], 4).ok()?),
                2 => Some(BeatGrouping::new(&[3, 3, 2], 8).ok()?),
                _ => None,
            };
            Command::SetBarGrouping { bar, grouping }
        }
        14 => {
            // An irregular bar: a pickup aligned at the end (the beats shift), the same length
            // aligned at the start, a longer bar, a free bar; or a regular bar again.
            let irregular = match a % 5 {
                0 => Some(IrregularBar {
                    length: d(3, 8),
                    kind: BarKind::AlignEnd,
                }),
                1 => Some(IrregularBar {
                    length: d(3, 8),
                    kind: BarKind::AlignStart,
                }),
                2 => Some(IrregularBar {
                    length: d(5, 4),
                    kind: BarKind::AlignStart,
                }),
                3 => Some(IrregularBar {
                    length: d(1, 1),
                    kind: BarKind::Free,
                }),
                _ => None,
            };
            Command::SetIrregularBar {
                bar,
                irregular,
                mode: if b.is_multiple_of(2) {
                    MeterMode::Rewrite
                } else {
                    MeterMode::KeepBars
                },
            }
        }
        _ => return None,
    })
}

/// Checks the engraver against a fresh engraving of `doc` with the same options; `Err` with a
/// description if they differ. O(cells): the fresh engraving dominates.
fn check(engraver: &Engraver, doc: &Document) -> Result<(), String> {
    let fresh = Engraver::new(doc, engraver.options());
    if engraver.bars() != fresh.bars() {
        return Err("bar order differs".to_owned());
    }
    for &bar in fresh.bars() {
        for &staff in fresh.staves() {
            if engraver.cell(staff, bar) != fresh.cell(staff, bar) {
                return Err(format!("cell of staff {staff:?}, bar {bar:?} differs"));
            }
        }
        if engraver.columns(bar) != fresh.columns(bar) {
            return Err(format!("columns of bar {bar:?} differ"));
        }
    }
    // The index of drawn objects (F2.20a4, EG3): kept in step, it equals one built afresh.
    if engraver.drawn() != fresh.drawn() {
        return Err("the index of drawn objects differs".to_owned());
    }
    // The rows (S4 seed): every bar in rows of three, so spanners cross rows. Built from both
    // engines' caches, they must be identical item for item, dynamics and hairpins included
    // (F2.19c1): a row reads only the cells, the columns and the document.
    if rows(engraver, doc) != rows(&fresh, doc) {
        return Err("a placed row differs".to_owned());
    }
    Ok(())
}

/// Every bar of the document placed in rows of three by `engraver`'s cells and columns, each
/// staff's items in its own list and coordinates (F2.20a2a1).
fn rows(engraver: &Engraver, doc: &Document) -> Vec<PlacedRow> {
    let staves = engraver.staves();
    engraver
        .bars()
        .chunks(3)
        .enumerate()
        .map(|(chunk, bars)| {
            let inputs: Vec<BarInput<'_>> = bars
                .iter()
                .enumerate()
                .filter_map(|(k, bar)| {
                    Some(BarInput {
                        bar: BarIndex::new(u32::try_from(chunk * 3 + k).ok()?),
                        cells: staves
                            .iter()
                            .filter_map(|staff| engraver.cell(*staff, *bar))
                            .collect(),
                        columns: engraver.columns(*bar)?,
                    })
                })
                .collect();
            place(
                doc,
                &mut Words::new(
                    &orchestra_text::Faces::bundled().expect("the bundled faces parse"),
                ),
                staves,
                &inputs,
                1.0,
                PrefixGaps::default(),
                engraver.options(),
            )
        })
        .collect()
}

/// A page narrow enough that the oracle's eight bars need three or four systems (F2.20a3a).
fn narrow_page() -> PageGeometry {
    PageGeometry {
        width: 120.0,
        ..PageGeometry::default()
    }
}

/// The bar number and the bars fuller or shorter than their meter of a placed system (F2.22b3), like
/// fresh ones; draws the number on `again`, the fresh placement of the same system.
fn check_marks(
    placed: &PlacedSystem,
    doc: &Document,
    again: &mut PlacedRow,
    words: &mut Words,
) -> Result<(), String> {
    let system = placed.system;
    let number = placed
        .bars
        .first()
        .and_then(|bar| numbers::of_system(doc, system.first, *bar));
    if let Some(label) = number {
        numbers::draw(label, again, words);
    }
    let fullness: Vec<_> = (0..system.bars)
        .filter_map(|k| {
            let index = BarIndex::new(u32::try_from(system.first + k).ok()?);
            Some((k, orchestra_core_model::bar_fullness(doc, index)?))
        })
        .collect();
    if placed.number != number || placed.fullness != fullness {
        return Err(format!(
            "the number or the marks of the system at bar {} are stale",
            system.first
        ));
    }
    Ok(())
}

/// Checks the page view against a fresh breaking of the document (F2.20a3a, EG5): the same
/// measures, the same kept optima from where they are valid, every kept system still the fit of
/// its bars, the systems from the first one at or after the valid bar exactly the fresh
/// optimum's; and every placed system equal to a fresh placement of the same system, item for
/// item (the cautious reuse of placed systems must never keep a stale one).
fn check_pages(
    view: &PageView,
    engraver: &Engraver,
    doc: &Document,
    words: &mut Words,
) -> Result<(), String> {
    let breaker = view.breaker();
    let fresh = Breaker::new(doc, engraver, breaker.setting());
    if breaker.bars() != fresh.bars() {
        return Err("the breaking's bars differ".to_owned());
    }
    if let Some((b, (kept, now))) = breaker
        .metrics()
        .iter()
        .zip(fresh.metrics())
        .enumerate()
        .find(|(_, (a, b))| a != b)
    {
        return Err(format!(
            "the measures of bar {b} differ: {kept:?}, fresh {now:?}"
        ));
    }
    for i in breaker.valid_from()..doc.bars().len() {
        if breaker.optimum(i) != fresh.optimum(i) {
            return Err(format!("the kept optimum at bar {i} differs"));
        }
    }
    for (k, system) in breaker.systems().iter().enumerate() {
        if system.first >= breaker.valid_from() {
            if breaker.systems().get(k..) != Some(fresh.path_from(system.first).as_slice()) {
                return Err(format!("the systems from bar {} differ", system.first));
            }
            break;
        }
        let force = fresh
            .fit_of(engraver, system.first, system.bars)
            .map(|f| f.force.to_bits());
        if force != Some(system.force.to_bits()) {
            return Err(format!("the kept system at bar {} is stale", system.first));
        }
    }
    // The names and the widths they leave to the systems (F2.22e3a), like fresh ones.
    let line = view.geometry().line_width();
    let names = Names::new(doc, engraver.staves(), words, line);
    if names != *view.names() {
        return Err("the names are stale".to_owned());
    }
    let setting = breaker.setting();
    if (setting.first_width, setting.line_width)
        != (line - names.first().indent(), line - names.rest().indent())
    {
        return Err("the breaking has not the widths the names leave".to_owned());
    }
    if view.systems().len() != breaker.systems().len() {
        return Err("placed systems and breaking disagree".to_owned());
    }
    for (placed, system) in view.systems().iter().zip(breaker.systems()) {
        let inputs: Vec<BarInput<'_>> = (system.first..system.first + system.bars)
            .filter_map(|b| {
                let bar = *engraver.bars().get(b)?;
                Some(BarInput {
                    bar: BarIndex::new(u32::try_from(b).ok()?),
                    cells: engraver
                        .staves()
                        .iter()
                        .filter_map(|staff| engraver.cell(*staff, bar))
                        .collect(),
                    columns: engraver.columns(bar)?,
                })
            })
            .collect();
        let mut again = place_row(
            doc,
            words,
            engraver.staves(),
            &inputs,
            system.force,
            RowSetting {
                gaps: PrefixGaps::default(),
                options: engraver.options(),
                ends_system: system.ends_at_break,
                // Every slur read from the document, not from the index (F2.20a4): the placed
                // system, drawn with the kept index, must equal it.
                drawn: None,
            },
        );
        names.of_system(system.first).draw(&mut again);
        check_marks(placed, doc, &mut again, words)?;
        if placed.row.as_ref() != Some(&again) {
            return Err(format!(
                "the placed system at bar {} is stale",
                system.first
            ));
        }
    }
    Ok(())
}

/// The lazy page view (F2.21b) against the eager one after the same edits: its count of waiting
/// systems is right, a waiting system has no row, and a copy with every waiting system placed
/// equals the eager view, systems (rows and inks) and pages alike.
fn check_lazy(
    lazy: &PageView,
    eager: &PageView,
    engraver: &Engraver,
    doc: &Document,
    words: &mut Words,
) -> Result<(), String> {
    let waiting = lazy.systems().iter().filter(|s| !s.is_placed()).count();
    if waiting != lazy.waiting() {
        return Err(format!(
            "the lazy view counts {} waiting systems, {waiting} wait",
            lazy.waiting()
        ));
    }
    let mut done = lazy.clone();
    let near = done.systems().len() / 2;
    let _ = done.place_pending(doc, engraver, words, near, usize::MAX);
    if done.waiting() != 0 {
        return Err("systems still wait after placing every one".to_owned());
    }
    if done.systems() != eager.systems() {
        return Err("the lazy view, once placed, differs from the eager one".to_owned());
    }
    if done.pages() != eager.pages() {
        return Err("the lazy view's pages, once placed, differ from the eager one's".to_owned());
    }
    Ok(())
}

/// Commands tried and accepted over the whole run (O1).
static TRIED: AtomicUsize = AtomicUsize::new(0);
/// See [`TRIED`].
static ACCEPTED: AtomicUsize = AtomicUsize::new(0);

#[test]
fn the_engine_always_equals_a_fresh_engraving() {
    // `Config::default()` reads `PROPTEST_CASES`, but an explicit `cases` would override it: read
    // the variable here so that a longer run by hand still works.
    let cases = std::env::var("PROPTEST_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_CASES);
    let config = Config {
        cases,
        failure_persistence: Some(Box::new(FileFailurePersistence::Direct(
            "tests/oracle.proptest-regressions",
        ))),
        ..Config::default()
    };
    let mut runner = TestRunner::new(config);
    let faces = orchestra_text::Faces::bundled().expect("the bundled faces parse");
    // A case: written or concert pitch, then 1 to 19 steps of `(op, a, b)`.
    let steps = (
        any::<bool>(),
        prop::collection::vec((0_u8..OPS, 0_usize..64, 0_usize..64), 1..20),
    );
    let result = runner.run(&steps, |(concert_pitch, steps)| {
        let mut editor = Editor::new(start());
        let options = Options { concert_pitch };
        let mut engraver = Engraver::new(editor.document(), options);
        // The page view (F2.20a3a): a narrow page, so that the eight bars need several systems.
        let mut words = Words::new(&faces);
        let mut view = PageView::new(
            editor.document(),
            &engraver,
            &mut words,
            narrow_page(),
            PrefixGaps::default(),
        );
        // The lazy page view (F2.21b, ADR-0056 EG6), following the same edits: after each one it
        // places one system (as a view would place the one in sight), and once every waiting
        // system is placed it must equal the eager view above, system for system and page for
        // page.
        let mut lazy = PageView::new_lazy(
            editor.document(),
            &engraver,
            &mut words,
            narrow_page(),
            PrefixGaps::default(),
        );
        let mut known: Vec<TupletId> = Vec::new();
        for (op, a, b) in steps {
            // The `ChangeSet` of the step, or `None` if nothing changed (a refused command, an
            // undo with nothing to undo…): the engine is then left alone.
            let change = match op {
                UNDO => editor.undo().ok().flatten(),
                REDO => editor.redo().ok().flatten(),
                _ => {
                    let Some(command) = step(editor.document(), op, a, b, &known) else {
                        continue;
                    };
                    TRIED.fetch_add(1, Ordering::Relaxed);
                    let accepted = editor.execute(&command).ok();
                    if accepted.is_some() {
                        ACCEPTED.fetch_add(1, Ordering::Relaxed);
                    }
                    accepted
                }
            };
            let Some(change) = change else {
                continue;
            };
            // The tuplets the oracle has seen created (the model lists a voice's tuplets only by
            // ID): later steps pick among those that still exist.
            for object in change.inserted() {
                if let ObjectRef::Tuplet(t) = object
                    && !known.contains(t)
                {
                    known.push(*t);
                }
            }
            let update = engraver.apply(editor.document(), &change);
            check(&engraver, editor.document())
                .map_err(|e| TestCaseError::fail(format!("after op {op} ({a}, {b}): {e}")))?;
            view.apply(editor.document(), &engraver, &mut words, &change, &update);
            check_pages(&view, &engraver, editor.document(), &mut words)
                .map_err(|e| TestCaseError::fail(format!("after op {op} ({a}, {b}): {e}")))?;
            lazy.apply(editor.document(), &engraver, &mut words, &change, &update);
            let count = lazy.systems().len().max(1);
            lazy.place(editor.document(), &engraver, &mut words, [b % count]);
            check_lazy(&lazy, &view, &engraver, editor.document(), &mut words)
                .map_err(|e| TestCaseError::fail(format!("after op {op} ({a}, {b}): {e}")))?;
        }
        Ok(())
    });
    if let Err(error) = result {
        panic!("{error}");
    }
    let (tried, accepted) = (
        TRIED.load(Ordering::Relaxed),
        ACCEPTED.load(Ordering::Relaxed),
    );
    println!("commands tried {tried}, accepted {accepted}");
    assert!(
        accepted * 2 >= tried,
        "only {accepted} of {tried} commands were accepted: the generator mostly makes refusals"
    );
}
