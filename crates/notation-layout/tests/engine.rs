// SPDX-License-Identifier: GPL-3.0-or-later

//! The incremental engine (F2.18b2a, decision E6): edits through the real `Editor` on the plain
//! reference score (100 bars × 10 staves), each followed by undo and redo. After every step the
//! engraver's caches must equal a fresh engraving of the document, cell by cell and bar by bar,
//! and the work it reports must stay local to the edit. The property-based version, with random
//! commands, is F2.18b2b (`tests/oracle.rs`); the cases it found are fixed tests at the end of this
//! file.

#![expect(
    clippy::expect_used,
    reason = "test helpers: a refused command or a missing object fails the test"
)]

use orchestra_core_model::{
    Alteration, Clef, ClefSign, Command, Editor, EventChange, Initial, Key, KeyOverride,
    KeySignature, MarkSpec, MeterMode, Mode, Pitch, ScorePoint, Step, TupletBracket, TupletDisplay,
    TupletNumber,
};
use orchestra_core_time::{BarIndex, BeatGrouping, Duration, Meter, MeterChange, Rational};
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::{Engraver, Update};
use orchestra_test_scores::{Instruments, Size, plain};

/// Checks that `engraver` holds exactly what a fresh engraving of the editor's document holds.
fn check(engraver: &Engraver, editor: &Editor, step: &str) {
    let doc = editor.document();
    let fresh = Engraver::new(doc, Options::default());
    assert_eq!(engraver.bars(), fresh.bars(), "{step}: bar order");
    assert_eq!(
        engraver.cell_count(),
        fresh.cell_count(),
        "{step}: cell count"
    );
    for &bar in fresh.bars() {
        for &staff in fresh.staves() {
            assert_eq!(
                engraver.cell(staff, bar),
                fresh.cell(staff, bar),
                "{step}: cell of staff {staff:?}, bar {bar:?}"
            );
        }
        assert_eq!(
            engraver.columns(bar),
            fresh.columns(bar),
            "{step}: columns of {bar:?}"
        );
    }
}

/// Runs `command`, applies its change, checks; then undo and redo, each applied and checked.
/// Returns the update of the command itself.
fn run(engraver: &mut Engraver, editor: &mut Editor, command: &Command, step: &str) -> Update {
    let change = editor.execute(command).expect(step);
    let update = engraver.apply(editor.document(), &change);
    check(engraver, editor, step);
    let undo = editor.undo().expect("undo").expect("a step to undo");
    engraver.apply(editor.document(), &undo);
    check(engraver, editor, &format!("{step}, undone"));
    let redo = editor.redo().expect("redo").expect("a step to redo");
    engraver.apply(editor.document(), &redo);
    check(engraver, editor, &format!("{step}, redone"));
    update
}

/// A fresh editor and engraver on the normal plain score.
fn setup() -> (Editor, Engraver) {
    let editor = Editor::new(plain(Size::Normal, Instruments::Plain));
    let engraver = Engraver::new(editor.document(), Options::default());
    (editor, engraver)
}

/// The first chord of the last track's first voice in bar `bar`: (event, its first note, pitch).
fn first_chord(
    editor: &Editor,
    bar: u32,
) -> (orchestra_core_model::EventId, orchestra_core_model::NoteId) {
    let tracks = editor.document().tracks();
    let voice = &tracks.last().expect("a track").instrument().voices()[0];
    let placed = voice
        .events_at(BarIndex::new(bar))
        .iter()
        .find(|p| p.event().chord().is_some())
        .expect("a chord in the bar");
    let note = placed
        .event()
        .chord()
        .and_then(|c| c.notes().next())
        .expect("a note");
    (placed.event().id(), note.id())
}

#[test]
fn one_note_recomputes_one_cell_and_one_column() {
    let (mut editor, mut engraver) = setup();
    let (event, note) = first_chord(&editor, 50);
    let pitch = Pitch::new(Step::F, Alteration::chromatic(1).expect("sharp"), 5);
    let command = Command::ChangeEvent {
        event,
        change: EventChange::Pitch { note, pitch },
    };
    let update = run(&mut engraver, &mut editor, &command, "one note");
    // The last track has one staff: one cell, its bar's columns, one context check for the next
    // bar (unchanged, so the walk stops).
    assert_eq!(update.cells, 1, "{update:?}");
    assert_eq!(update.columns, 1, "{update:?}");
    assert!(update.contexts <= 1, "{update:?}");
    assert_eq!(update.changed_bars.len(), 1);
}

#[test]
fn a_clef_change_walks_to_the_next_clef_and_stops() {
    let (mut editor, mut engraver) = setup();
    let staff = editor
        .document()
        .tracks()
        .last()
        .expect("track")
        .instrument()
        .staves()[0]
        .id();
    let at = |editor: &Editor, bar: u32| {
        ScorePoint::start_of(
            editor
                .document()
                .bars()
                .id_at(BarIndex::new(bar))
                .expect("bar"),
        )
    };
    // A clef at bar 60, then one at bar 10: the second walk stops at bar 60.
    let alto = Clef::new(ClefSign::C, 3, 0).expect("alto");
    let bass = Clef::new(ClefSign::F, 4, 0).expect("bass");
    let first = Command::AddMark(MarkSpec::Clef {
        staff,
        at: at(&editor, 60),
        clef: alto,
    });
    run(&mut engraver, &mut editor, &first, "clef at 60");
    let second = Command::AddMark(MarkSpec::Clef {
        staff,
        at: at(&editor, 10),
        clef: bass,
    });
    let update = run(&mut engraver, &mut editor, &second, "clef at 10");
    // Bars 10..59 of one staff, and one context check at bar 60 that stops the walk.
    assert_eq!(update.cells, 50, "{update:?}");
    assert!(update.contexts <= 51, "{update:?}");
}

#[test]
fn a_key_change_walks_every_staff_to_the_end() {
    let (mut editor, mut engraver) = setup();
    let bar = editor
        .document()
        .bars()
        .id_at(BarIndex::new(90))
        .expect("bar 90");
    let command = Command::AddMark(MarkSpec::Key {
        at: ScorePoint::start_of(bar),
        key: Key::traditional(-3, Mode::Major).expect("E flat"),
    });
    let update = run(&mut engraver, &mut editor, &command, "key at 90");
    // Ten staves, bars 90..99.
    assert_eq!(update.cells, 100, "{update:?}");
    assert_eq!(update.widths_from, Some(BarIndex::new(90)));
}

#[test]
fn bars_inserted_and_deleted_touch_only_the_new_bars_and_their_neighbours() {
    let (mut editor, mut engraver) = setup();
    let insert = Command::InsertBars {
        at: BarIndex::new(30),
        count: 2,
    };
    let update = run(&mut engraver, &mut editor, &insert, "insert two bars at 30");
    // Two empty bars on ten staves; the bar after them has an unchanged context.
    assert_eq!(update.cells, 20, "{update:?}");
    let delete = Command::DeleteBars {
        at: BarIndex::new(70),
        count: 3,
    };
    let update = run(
        &mut engraver,
        &mut editor,
        &delete,
        "delete three bars at 70",
    );
    // No cell is engraved again unless a context changed after the hole.
    assert!(update.cells <= 10, "{update:?}");
}

// =================================================================================================
// Cases found by the property-based oracle (F2.18b2b, `tests/oracle.rs`), kept as fixed tests: a
// saved `proptest` seed means another case as soon as the generator changes, these do not.
// =================================================================================================

/// The bar at position `bar` of the editor's document.
fn bar_id(editor: &Editor, bar: u32) -> orchestra_core_model::BarId {
    editor
        .document()
        .bars()
        .id_at(BarIndex::new(bar))
        .expect("bar")
}

#[test]
fn a_meter_rewritten_with_the_same_length_engraves_its_bars_again() {
    // 4/4 rewritten as 8/8 from bar 40: every bar keeps its length (a whole note) and its notes,
    // so no cell is reported and every context (clef, key, length) is unchanged; but the beats
    // are now eighths, so the beams change. The engine must see the new beat layout.
    let (mut editor, mut engraver) = setup();
    let command = Command::ChangeMeter {
        bar: bar_id(&editor, 40),
        change: Some(MeterChange::new(Meter::new(&[8], 8).expect("8/8"))),
        mode: MeterMode::Rewrite,
    };
    // The section reaches the score's next meter change (the reference score has some), or its
    // end: read it before the change.
    let next = editor
        .document()
        .meter_map()
        .meter_changes()
        .iter()
        .map(|(bar, _)| bar.get())
        .find(|&b| b > 40)
        .unwrap_or(100);
    let update = run(&mut engraver, &mut editor, &command, "8/8 from bar 40");
    // Bars 40..next on ten staves, nothing before or after.
    let bars = usize::try_from(next - 40).expect("small");
    assert_eq!(update.cells, 10 * bars, "{update:?}");
    assert_eq!(update.widths_from, Some(BarIndex::new(40)), "{update:?}");
}

#[test]
fn one_bar_regrouped_engraves_that_bar_only() {
    // The beat layout is compared bar by bar: a grouping of one bar changes that bar alone.
    let (mut editor, mut engraver) = setup();
    let command = Command::SetBarGrouping {
        bar: bar_id(&editor, 20),
        grouping: Some(BeatGrouping::new(&[3, 1], 4).expect("3+1")),
    };
    let update = run(&mut engraver, &mut editor, &command, "bar 20 counted 3+1");
    assert_eq!(update.cells, 10, "{update:?}");
}

#[test]
fn a_staffs_initial_clef_walks_that_staff_from_the_first_bar() {
    // `SetInitial(Clef)` was not followed at all before F2.18b2b.
    let (mut editor, mut engraver) = setup();
    let staff = editor
        .document()
        .tracks()
        .last()
        .expect("track")
        .instrument()
        .staves()[0]
        .id();
    let command = Command::SetInitial(Initial::Clef {
        staff,
        clef: Clef::new(ClefSign::C, 3, 0).expect("alto"),
    });
    let update = run(&mut engraver, &mut editor, &command, "initial alto clef");
    // That staff's hundred bars, no other staff.
    assert_eq!(update.cells, 100, "{update:?}");
}

#[test]
fn a_key_hidden_by_an_override_is_found_after_it() {
    // The first instrument shows its own key from bar 0 and follows the score again from bar 50.
    // A new initial key leaves its bars 0..49 unchanged (the override hides it), so the early
    // cutoff alone would stop at bar 1 and miss bars 50..99. The key's reach (the whole score:
    // there is no later key change) makes the walk compare every bar.
    let (mut editor, mut engraver) = setup();
    let instrument = editor.document().tracks()[0].instrument();
    let (id, staves) = (instrument.id(), instrument.staves().len());
    let own = Command::AddMark(MarkSpec::KeyOverride {
        instrument: id,
        at: ScorePoint::start_of(bar_id(&editor, 0)),
        key: KeyOverride::Signature(KeySignature::Key(
            Key::traditional(2, Mode::Major).expect("D major"),
        )),
    });
    run(&mut engraver, &mut editor, &own, "own key from bar 0");
    let follow = Command::AddMark(MarkSpec::KeyOverride {
        instrument: id,
        at: ScorePoint::start_of(bar_id(&editor, 50)),
        key: KeyOverride::FollowScore,
    });
    run(
        &mut engraver,
        &mut editor,
        &follow,
        "score's key from bar 50",
    );
    let initial = Command::SetInitial(Initial::Key(
        Key::traditional(-3, Mode::Major).expect("E flat major"),
    ));
    let update = run(&mut engraver, &mut editor, &initial, "initial E flat");
    // Every other staff from bar 0, the first instrument's staves from bar 50.
    let expected = (10 - staves) * 100 + staves * 50;
    assert_eq!(update.cells, expected, "{update:?}");
}

#[test]
fn a_key_change_in_the_middle_of_a_bar_reaches_the_next_bar() {
    // A key change in the middle of bar 30 leaves bar 30's context (read at its start) unchanged:
    // the walk must still go on to bar 31, where the new key is shown; and bar 30 is engraved
    // again because it draws the change (F2.19a1).
    let (mut editor, mut engraver) = setup();
    let half = Duration::from_rational(Rational::new(1, 2).expect("1/2"));
    let command = Command::AddMark(MarkSpec::Key {
        at: ScorePoint::new(bar_id(&editor, 30), half),
        key: Key::traditional(4, Mode::Major).expect("E major"),
    });
    let update = run(
        &mut engraver,
        &mut editor,
        &command,
        "key in the middle of 30",
    );
    // Bars 30..99 on ten staves: bar 30 itself draws the change in its middle (F2.19a1), the
    // others show the new key.
    assert_eq!(update.cells, 700, "{update:?}");
}

#[test]
fn the_full_reference_score_engraves_and_follows_its_edits() {
    // The full reference score (F1.16b) holds everything the model can: marks, arpeggios,
    // ornaments, clef and key changes inside bars (F2.19a1 draws them all). In a debug build any
    // impossible lookup is loud (`ok_or_bug`), so engraving it whole is itself a check; then one
    // note's marks change and the engine must still equal a fresh engraving.
    let mut editor = Editor::new(orchestra_test_scores::full(Size::Normal));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    assert!(engraver.cell_count() > 0);
    let (event, _) = first_chord(&editor, 10);
    let command = Command::ChangeEvent {
        event,
        change: EventChange::Articulations(
            orchestra_core_model::ArticulationSet::EMPTY
                .with(orchestra_core_model::Articulation::Staccato)
                .with(orchestra_core_model::Articulation::Accent),
        ),
    };
    let update = run(
        &mut engraver,
        &mut editor,
        &command,
        "marks on a full-score note",
    );
    assert!(update.cells >= 1, "{update:?}");
}

#[test]
fn a_tuplets_new_look_is_engraved_again() {
    // A tuplet's look (bracket and number) changes no duration: the engine must still engrave
    // its notes' cells again, since the cell decides the bracket (F2.19a2). The full reference
    // score has tuplets; take the first one found and change its look both ways.
    let mut editor = Editor::new(orchestra_test_scores::full(Size::Normal));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let (voice, tuplet) = editor
        .document()
        .tracks()
        .iter()
        .flat_map(|t| t.instrument().voices().iter())
        .find_map(|v| {
            (0..editor.document().bars().len()).find_map(|b| {
                let bar = BarIndex::new(u32::try_from(b).expect("small"));
                v.events_at(bar)
                    .iter()
                    .find_map(|p| p.event().tuplet())
                    .map(|t| (v.id(), t))
            })
        })
        .expect("the full score has a tuplet");
    let old = *editor
        .document()
        .voice(voice)
        .and_then(|(_, v)| v.tuplet(tuplet))
        .expect("the tuplet");
    for look in [
        TupletDisplay {
            bracket: TupletBracket::Shown,
            number: TupletNumber::Ratio,
        },
        TupletDisplay {
            bracket: TupletBracket::Hidden,
            number: TupletNumber::Hidden,
        },
    ] {
        let command = Command::ChangeTuplet {
            tuplet,
            to: old.with_display(look),
        };
        let update = run(&mut engraver, &mut editor, &command, "a tuplet's look");
        assert!(update.cells >= 1, "{update:?}");
    }
}

#[test]
fn a_tuplet_reaching_the_next_bar_engraves_the_bar_before_again() {
    // Two empty bars of 4/4; a 3:2 of quarters with its bracket shown. Its first note on beat 4
    // of bar 0 alone: a bracket. Its second note at the start of bar 1: the tuplet now crosses
    // the barline, so bar 0 shows its number alone (ADR-0056 R22) although the edit was in bar 1.
    // Found by the oracle in F2.19a3.
    use orchestra_core_model::{
        BaseValue, DocumentBuilder, Interval, Metronome, NewBody, NewEvent, NoteValue, Placement,
        TempoMark, Tuplet,
    };
    use orchestra_core_time::{Duration, Meter, MeterChange, MeterMap, Rational, Tempo};
    let fraction = |n, d| Duration::from_rational(Rational::new(n, d).expect("fraction"));
    let meter = Meter::new(&[4], 4).expect("4/4");
    let tempo =
        Tempo::new(fraction(1, 4), Rational::from_integer(100).expect("100")).expect("tempo");
    let mut builder = DocumentBuilder::new(
        MeterMap::new(MeterChange::new(meter)).expect("map"),
        TempoMark::immediate(None, Metronome::shown(tempo)).expect("tempo mark"),
        Key::traditional(0, Mode::Major).expect("key"),
    )
    .expect("builder");
    let bars: Vec<_> = (0..2).map(|_| builder.add_bar().expect("bar")).collect();
    let track = builder
        .add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
        .expect("track");
    let voice = builder
        .document()
        .track(track)
        .expect("track")
        .instrument()
        .voices()[0]
        .id();
    let mut editor = Editor::new(builder.build().expect("document"));
    let mut engraver = Engraver::new(editor.document(), Options::default());
    let quarter = NoteValue::plain(BaseValue::Quarter);
    let look = TupletDisplay {
        bracket: TupletBracket::Shown,
        number: TupletNumber::Actual,
    };
    let add = Command::AddTuplet {
        voice,
        tuplet: Tuplet::new(3, 2, quarter)
            .expect("tuplet")
            .with_display(look),
        parent: None,
    };
    let change = editor.execute(&add).expect("add tuplet");
    engraver.apply(editor.document(), &change);
    let tuplet = change
        .inserted()
        .iter()
        .find_map(|o| match o {
            orchestra_core_model::ObjectRef::Tuplet(t) => Some(*t),
            _ => None,
        })
        .expect("the new tuplet");
    let a4 = Pitch::new(Step::A, Alteration::NATURAL, 4);
    for (bar, offset) in [(bars[0], fraction(3, 4)), (bars[1], fraction(0, 1))] {
        let command = Command::EnterEvent(NewEvent {
            at: Placement::new(voice, bar, offset).in_tuplet(tuplet),
            body: NewBody::Chord {
                value: quarter,
                pitches: vec![a4],
                grace: None,
            },
        });
        run(&mut engraver, &mut editor, &command, "a tuplet note");
    }
}
