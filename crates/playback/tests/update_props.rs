// SPDX-License-Identifier: GPL-3.0-or-later

//! Property test of the incremental update of the played notes (ADR-0027 §9, §11 and §14, H11 and
//! H12; SCALETTA F1.13c part 2): on random scores with every extra and dynamics, a random sequence
//! of commands of the editor (entering, deleting, moving and changing events, ties, articulations,
//! offsets, dynamics, hairpins, inserted bars, DAW moves of every pass or of one pass, DAW resizes
//! and moves split at barlines, ADR-0028, instruments added and removed, ADR-0068)
//! with undos and redos; after each one the path is
//! updated, then the performance, and the result must be **identical** to a performance computed
//! from scratch on the new document: the same notes in the same order, the same extras, the same
//! timelines.

#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test helpers over their own small tables: a failure fails the test"
)]

mod common;

use common::{Extras, random};
use orchestra_core_model::{
    Alteration, Articulation, ArticulationSet, BarId, BaseValue, ChangeSet, Command, Document,
    DynamicLevel, DynamicMark, DynamicPlacement, Editor, EventChange, EventId, Grace, GraceAttach,
    GraceKind, HairpinShape, InstrumentKind, MarkSpec, MoveMode, MovePlayed, NewBody, NewEvent,
    NewInstrument, NoteId, NoteValue, ObjectRef, PerformanceOffsets, Pitch, Placement,
    ResizePlayed, ScorePoint, Step, Tie,
};
use orchestra_core_time::{BarIndex, Duration, Rational};
use orchestra_playback::{Performance, Unrolled};
use proptest::prelude::*;

/// `n/den` of a whole note.
fn d(n: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(n, den).unwrap())
}

/// Every event of the instrument's voice, in bar order, with the first notehead of chords.
fn events(doc: &Document) -> Vec<(BarId, EventId, Option<NoteId>)> {
    let voice = doc.tracks()[0].instrument().voices()[0].id();
    let mut out = Vec::new();
    for &bar in doc.bars().ids() {
        for placed in doc.events(voice, bar).unwrap() {
            let event = placed.event();
            let note = event
                .chord()
                .and_then(|c| c.notes().next())
                .map(orchestra_core_model::Note::id);
            out.push((bar, event.id(), note));
        }
    }
    out
}

/// A random command from three random bytes, or `None` for an undo (`Some(None)`: a redo is
/// signalled separately by the caller). The commands may be refused by the editor (an overlap, a
/// tie between different pitches…): refused ones are skipped, which is also what an interface
/// would do.
#[expect(
    clippy::too_many_lines,
    reason = "one random choice per kind of command"
)]
fn command(doc: &Document, kind: u8, x: u8, y: u8) -> Option<Command> {
    let instrument = doc.tracks()[0].instrument();
    let (voice, staff, piano) = (
        instrument.voices()[0].id(),
        instrument.staves()[0].id(),
        instrument.id(),
    );
    let bars = doc.bars().ids();
    let bar = bars[usize::from(x) % bars.len()];
    let list = events(doc);
    let pick = |k: u8| list.get(usize::from(k) % list.len().max(1)).copied();
    let eighth = d(i64::from(y % 8), 8);
    let beat = d(i64::from(y % 4), 4);
    Some(match kind % 16 {
        0 => Command::DeleteEvent(pick(x)?.1),
        1 => Command::ChangeEvent {
            event: pick(x)?.1,
            change: EventChange::Articulations(match y % 4 {
                0 => ArticulationSet::EMPTY,
                1 => ArticulationSet::EMPTY.with(Articulation::Accent),
                2 => ArticulationSet::EMPTY.with(Articulation::Staccato),
                _ => ArticulationSet::EMPTY.with(Articulation::Marcato),
            }),
        },
        2 => {
            // A tie from one note to the next event's first note (refused if the pitches
            // differ or it does not start later), or a tie removed.
            let i = usize::from(x) % list.len().max(1);
            let (_, _, from) = *list.get(i)?;
            let to = list.get(i + 1).and_then(|e| e.2);
            Command::ChangeEvent {
                event: list.get(i)?.1,
                change: EventChange::Tie {
                    note: from?,
                    tie: match to {
                        Some(to) if !y.is_multiple_of(3) => Tie::To(to),
                        _ => Tie::None,
                    },
                },
            }
        }
        3 => Command::ChangeEvent {
            event: pick(x)?.1,
            change: if y.is_multiple_of(2) {
                EventChange::Value(NoteValue::plain(match y % 6 {
                    0 => BaseValue::Eighth,
                    2 => BaseValue::Quarter,
                    _ => BaseValue::Half,
                }))
            } else {
                EventChange::Move {
                    bar,
                    offset: eighth,
                }
            },
        },
        4 => Command::EnterEvent(NewEvent {
            at: Placement::new(voice, bar, eighth),
            body: NewBody::Chord {
                value: NoteValue::plain(BaseValue::Eighth),
                pitches: vec![Pitch::new(Step::E, Alteration::NATURAL, 4)],
                grace: match y % 3 {
                    0 => Some(Grace {
                        kind: GraceKind::Acciaccatura,
                        attach: GraceAttach::Before,
                    }),
                    1 => Some(Grace {
                        kind: GraceKind::Appoggiatura,
                        attach: GraceAttach::Before,
                    }),
                    _ => None,
                },
            },
        }),
        5 => {
            let (_, event, note) = pick(x)?;
            Command::ChangeEvent {
                event,
                change: EventChange::Offsets {
                    note: note?,
                    offsets: PerformanceOffsets {
                        onset: d(i64::from(y % 5) - 2, 64),
                        length: d(i64::from(y % 7) - 3, 16),
                        velocity: i32::from(y) * 300 - 30_000,
                    },
                },
            }
        }
        6 => Command::AddMark(MarkSpec::Dynamic {
            instrument: piano,
            at: ScorePoint::new(bar, beat),
            placement: DynamicPlacement::instrument(staff),
            mark: match y % 5 {
                0 => DynamicMark::Level(DynamicLevel::Pp),
                1 => DynamicMark::Level(DynamicLevel::Ff),
                2 => DynamicMark::Sfz,
                3 => DynamicMark::Fp,
                _ => DynamicMark::Level(DynamicLevel::Mp),
            },
        }),
        7 => {
            let i = usize::from(x) % bars.len();
            let end = if y.is_multiple_of(2) && i + 1 < bars.len() {
                ScorePoint::new(bars[i + 1], Duration::ZERO)
            } else {
                ScorePoint::new(bar, d(3, 4))
            };
            Command::AddMark(MarkSpec::Hairpin {
                instrument: piano,
                start: ScorePoint::new(bar, beat),
                end,
                placement: DynamicPlacement::instrument(staff),
                shape: if y.is_multiple_of(3) {
                    HairpinShape::DIMINUENDO
                } else {
                    HairpinShape::CRESCENDO
                },
            })
        }
        8 => {
            // Removes a dynamic or a hairpin, if there is one.
            let dynamics = instrument.dynamics();
            let hairpins = instrument.hairpins();
            if y.is_multiple_of(2) && !dynamics.is_empty() {
                Command::RemoveMark(ObjectRef::Dynamic(
                    dynamics[usize::from(x) % dynamics.len()].id(),
                ))
            } else if !hairpins.is_empty() {
                Command::RemoveMark(ObjectRef::Hairpin(
                    hairpins[usize::from(x) % hairpins.len()].id(),
                ))
            } else {
                return None;
            }
        }
        9 => Command::ChangeEvent {
            event: pick(x)?.1,
            change: EventChange::AddNote(Pitch::new(Step::G, Alteration::NATURAL, 5)),
        },
        // A DAW move of one pass (ADR-0028 §5): a pass-offset entry, recomputed through the cell
        // of its note (ADR-0028 T7).
        10 => Command::MovePlayed(MovePlayed {
            note: pick(x)?.2?,
            pass: Some(u32::from(y % 3)),
            onset: d(i64::from(y % 16) - 8, 64),
            grid: d(1, 16),
            mode: MoveMode::ByThreshold,
        }),
        // A DAW move of every pass: an offset or a written move, by the threshold.
        11 => Command::MovePlayed(MovePlayed {
            note: pick(x)?.2?,
            pass: None,
            onset: d(i64::from(y % 32) - 16, 32),
            grid: d(1, 16),
            mode: MoveMode::ByThreshold,
        }),
        // A DAW resize (ADR-0028 §11): a length offset, or the tie chain rewritten.
        12 => Command::ResizePlayed(ResizePlayed {
            note: pick(x)?.2?,
            pass: None,
            length: d(i64::from(y % 32) - 16, 32),
            scale: Rational::ONE,
            grid: d(1, 16),
            mode: MoveMode::ByThreshold,
        }),
        // "Move anyway" (ADR-0028 U5): split at the barlines.
        13 => Command::MovePlayed(MovePlayed {
            note: pick(x)?.2?,
            pass: None,
            onset: d(i64::from(y % 32) - 16, 16),
            grid: d(1, 16),
            mode: MoveMode::SplitAtBarlines,
        }),
        14 => Command::InsertBars {
            at: BarIndex::new(u32::from(x) % 3),
            count: 1,
        },
        // An instrument added below or above, or the first one removed while another is there
        // (F2.22e1, ADR-0068): the other commands then go on with the new first one.
        _ => {
            if doc.tracks().len() > 1 && y.is_multiple_of(2) {
                Command::RemoveInstrument(doc.tracks()[0].id())
            } else {
                Command::AddInstrument {
                    instrument: NewInstrument::of_kind(InstrumentKind::Clarinet, "New").ok()?,
                    at: usize::from(x) % (doc.tracks().len() + 1),
                }
            }
        }
    })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(384))]

    /// After every command, undo or redo, the updated performance is the performance computed
    /// from scratch.
    #[test]
    fn an_update_equals_a_full_computation(
        n in 3_usize..7,
        seed in prop::collection::vec(any::<u8>(), 8..64),
        ops in prop::collection::vec((any::<u8>(), any::<u8>(), any::<u8>(), any::<u8>()), 1..16),
    ) {
        let doc = random(n, &seed, Extras { any: true, dynamics: true });
        let mut editor = Editor::new(doc);
        let mut path = Unrolled::new(editor.document()).unwrap();
        let mut performance = Performance::new(editor.document(), &path).unwrap();
        for (what, kind, x, y) in ops {
            let changes = match what % 8 {
                0 => editor.undo().unwrap(),
                1 => editor.redo().unwrap(),
                _ => match command(editor.document(), kind, x, y) {
                    Some(c) => editor.execute(&c).ok(),
                    None => None,
                },
            };
            let Some(changes) = changes else { continue };
            let doc = editor.document();
            path.update(doc, &changes).unwrap();
            performance.update(doc, &path, &changes).unwrap();
            let full = Performance::new(doc, &path).unwrap();
            prop_assert_eq!(&performance, &full, "after {:?}", changes);
        }
    }
}

/// One transaction that removes an instrument and adds another leaves as many tracks as before
/// (F2.22e1, ADR-0068 IN5): the performance must follow the tracks, not their number.
#[test]
fn a_replaced_instrument_is_followed() {
    let extras = Extras {
        any: false,
        dynamics: false,
    };
    let mut editor = Editor::new(random(3, &[7; 24], extras));
    let mut path = Unrolled::new(editor.document()).unwrap();
    let mut performance = Performance::new(editor.document(), &path).unwrap();
    let first = editor.document().tracks()[0].id();
    let changes = editor
        .transact(|tx| {
            tx.execute(&Command::RemoveInstrument(first))?;
            tx.execute(&Command::AddInstrument {
                instrument: NewInstrument::of_kind(InstrumentKind::Flute, "New")?,
                at: 0,
            })
        })
        .unwrap();
    let mut follow = |editor: &Editor, changes: &ChangeSet| {
        path.update(editor.document(), changes).unwrap();
        performance
            .update(editor.document(), &path, changes)
            .unwrap();
        let full = Performance::new(editor.document(), &path).unwrap();
        assert_eq!(performance, full);
    };
    follow(&editor, &changes);
    let undone = editor.undo().unwrap().unwrap();
    follow(&editor, &undone);
}

/// The case found on macOS CI on 2026-11-23 (fixed the same day): after a DAW move of a note with
/// a split at the barlines, an inserted bar and a second move, the note had a negative length
/// before the bounds of ADR-0027 §8, ended before an acciaccatura two bars earlier and was taken as
/// its previous note; the incremental update, which reads at most the bar before, disagreed with
/// the full computation. Kept as a fixed case because the property test draws new cases each run.
#[test]
fn a_note_starting_later_is_never_the_previous_note() {
    let seed: Vec<u8> = vec![
        0, 49, 7, 16, 0, 22, 0, 133, 6, 0, 171, 0, 0, 219, 0, 0, 95, 0, 122, 0, 30, 0, 30, 0, 171,
        0, 0, 135, 0, 251, 0, 0, 2, 0, 183,
    ];
    let ops: [(u8, u8, u8); 3] = [(58, 57, 160), (14, 65, 0), (26, 120, 0)];
    let doc = random(
        3,
        &seed,
        Extras {
            any: true,
            dynamics: true,
        },
    );
    let mut editor = Editor::new(doc);
    let mut path = Unrolled::new(editor.document()).unwrap();
    let mut performance = Performance::new(editor.document(), &path).unwrap();
    for (kind, x, y) in ops {
        let command = command(editor.document(), kind, x, y).unwrap();
        let changes = editor.execute(&command).unwrap();
        let doc = editor.document();
        path.update(doc, &changes).unwrap();
        performance.update(doc, &path, &changes).unwrap();
        assert_eq!(
            performance,
            Performance::new(doc, &path).unwrap(),
            "after {command:?}"
        );
    }
}
