// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the spacing as an engraving choice in the model: the values, the two commands, what
//! the change set reports and what happens to a bar's factor when bars come and go (ADR-0060;
//! SCALETTA F2.20b1, the owner's choices S1–S9 and option 1 of 2026-12-10).
//!
//! # What is checked
//! - S1: every value is refused outside its range, at construction, with its typed violation.
//! - S2: `SetSpacing` sets the global spacing; setting the same spacing records no step.
//! - S3, S4: `SetBarSpacing` sets, changes and removes the factors of a passage in one undo step;
//!   bars that already have what is asked get no edit, a bar named twice counts once; an unknown
//!   bar refuses the whole command.
//! - S5: bars inserted inside a passage get its factor, bars inserted at its end or between two
//!   different factors get none.
//! - S6: deleting bars deletes their factors; a meter rewrite that drops bars drops theirs.
//! - The change set names a bar's factor by its bar and the global spacing as `Spacing`, and
//!   reports nothing about sound or cells.
//! - The builder and the loader keep the factors in score order.
//!
//! Every successful command goes through `execute_checked` (valid and consistent after it, the
//! saved description loads back to it, undo and redo exact); every refusal through `refused`
//! (nothing changed, no step recorded). The property test of `crate::command_tests` adds random
//! spacing commands to every other command.

use orchestra_core_time::{BarIndex, Meter, MeterChange, MeterMap, Rational, Tempo};

use crate::change::ChangeSet;
use crate::command::Command;
use crate::document::{Document, DocumentBuilder, DocumentError};
use crate::edit::ObjectRef;
use crate::editor::{CommandError, Editor};
use crate::editor_tests::assert_consistent;
use crate::id::BarId;
use crate::marks::Clef;
use crate::meter_command::MeterMode;
use crate::pitch::{Interval, Key, Mode};
use crate::spacing::{Spacing, SpacingFactor};
use crate::tempo_mark::{Metronome, TempoMark};
use crate::test_util::d;
use crate::validate::Violation;

/// A document of `bars` empty bars of 4/4 with one flute. Returns it with its bar IDs.
fn score(bars: usize) -> (Document, Vec<BarId>) {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
    let initial = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let mut b =
        DocumentBuilder::new(meters, initial, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    for _ in 0..bars {
        b.add_bar().unwrap();
    }
    b.add_instrument_track("Flute", Interval::new(0, Rational::ZERO), &[Clef::TREBLE])
        .unwrap();
    let doc = b.build().unwrap();
    let ids = doc.bars().ids().to_vec();
    (doc, ids)
}

/// A factor of `hundredths`.
fn factor(hundredths: u16) -> SpacingFactor {
    SpacingFactor::new(hundredths).unwrap()
}

/// The command that gives `bars` the factor `hundredths`, or takes their factors away with `None`.
fn set(bars: &[BarId], hundredths: Option<u16>) -> Command {
    Command::SetBarSpacing {
        bars: bars.to_vec(),
        factor: hundredths.map(factor),
    }
}

/// The factors of the document as (bar position, hundredths), in score order.
fn factors(doc: &Document) -> Vec<(u32, u16)> {
    doc.bar_spacings()
        .map(|(bar, f)| (doc.bar_index(bar).unwrap().get(), f.hundredths()))
        .collect()
}

/// Executes a command, then checks the document is valid and consistent, that its saved
/// description loads back to it, that undo gives back the document from before and redo the one
/// after. Returns what the command changed.
fn execute_checked(editor: &mut Editor, command: &Command) -> ChangeSet {
    let before = editor.document().clone();
    let changes = editor.execute(command).unwrap();
    let after = editor.document().clone();
    after.validate().unwrap();
    assert_consistent(&after);
    assert!(
        Document::from_parts(&after.to_parts())
            .unwrap()
            .same_content(&after)
    );
    editor.undo().unwrap().unwrap();
    assert!(editor.document().same_content(&before), "undo differs");
    editor.redo().unwrap().unwrap();
    assert!(editor.document().same_content(&after), "redo differs");
    changes
}

/// The error of a refused command, after checking it changed nothing and recorded no step.
fn refused(editor: &mut Editor, command: &Command) -> CommandError {
    let before = editor.document().clone();
    let steps = editor.undo_steps();
    let error = editor.execute(command).unwrap_err();
    assert!(editor.document().same_content(&before));
    assert_eq!(editor.undo_steps(), steps);
    error
}

/// S1: every value is checked against its range when it is built, both ends included.
#[test]
fn values_outside_their_ranges_cannot_be_built() {
    let out = Err(DocumentError::Invalid(Violation::SpacingOutOfRange));
    assert_eq!(SpacingFactor::new(49), out);
    assert_eq!(SpacingFactor::new(201), out);
    assert_eq!(
        SpacingFactor::new(50).map(SpacingFactor::hundredths),
        Ok(50)
    );
    assert_eq!(
        SpacingFactor::new(200).map(SpacingFactor::hundredths),
        Ok(200)
    );
    assert_eq!(Spacing::new(49, 70, 45).map(|_| ()), out.map(|_| ()));
    assert_eq!(Spacing::new(100, 29, 45).map(|_| ()), out.map(|_| ()));
    assert_eq!(Spacing::new(100, 101, 45).map(|_| ()), out.map(|_| ()));
    assert_eq!(Spacing::new(100, 70, 19).map(|_| ()), out.map(|_| ()));
    assert_eq!(Spacing::new(100, 70, 101).map(|_| ()), out.map(|_| ()));
    assert_eq!(Spacing::new(100, 70, 45), Ok(Spacing::DEFAULT));
    assert_eq!(Spacing::default(), Spacing::DEFAULT);
    let edges = Spacing::new(200, 30, 100).unwrap();
    assert_eq!(
        (
            edges.density().hundredths(),
            edges.contrast(),
            edges.padding()
        ),
        (200, 30, 100)
    );
}

/// S2: the global spacing is set in one step, reported as `Spacing`; the same spacing again
/// records nothing.
#[test]
fn the_global_spacing_is_set_once() {
    let (doc, _) = score(2);
    assert_eq!(doc.spacing(), Spacing::DEFAULT);
    let mut editor = Editor::new(doc);
    let looser = Spacing::new(130, 70, 45).unwrap();
    let changes = execute_checked(&mut editor, &Command::SetSpacing(looser));
    assert_eq!(editor.document().spacing(), looser);
    assert_eq!(changes.replaced(), [ObjectRef::Spacing]);
    // Nothing that playback or the cells would redo.
    assert_eq!(changes.cells().len(), 0);
    assert!(changes.meter_from().is_none());
    assert!(changes.tempo_from().is_none());
    assert!(!changes.form_changed());
    let steps = editor.undo_steps();
    let again = editor.execute(&Command::SetSpacing(looser)).unwrap();
    assert!(again.is_empty());
    assert_eq!(editor.undo_steps(), steps);
}

/// S3, S4: a passage is set, changed in part and removed, each in one undo step; bars that already
/// have what is asked get no edit; a bar named twice counts once.
#[test]
fn a_passage_is_set_changed_and_removed() {
    let (doc, bars) = score(6);
    let mut editor = Editor::new(doc);
    let changes = execute_checked(&mut editor, &set(&bars[1..4], Some(80)));
    assert_eq!(factors(editor.document()), [(1, 80), (2, 80), (3, 80)]);
    assert_eq!(
        changes.inserted(),
        [
            ObjectRef::BarSpacing(bars[1]),
            ObjectRef::BarSpacing(bars[2]),
            ObjectRef::BarSpacing(bars[3]),
        ]
    );
    assert_eq!(changes.cells().len(), 0);

    // Bars 2–4 to 120, bar 3 named twice: bars 2 and 3 replaced, bar 4 inserted, bar 1 untouched.
    let changes = execute_checked(
        &mut editor,
        &set(&[bars[2], bars[3], bars[3], bars[4]], Some(120)),
    );
    assert_eq!(
        factors(editor.document()),
        [(1, 80), (2, 120), (3, 120), (4, 120)]
    );
    assert_eq!(
        changes.replaced(),
        [
            ObjectRef::BarSpacing(bars[2]),
            ObjectRef::BarSpacing(bars[3])
        ]
    );
    assert_eq!(changes.inserted(), [ObjectRef::BarSpacing(bars[4])]);

    // The same again changes nothing and records no step.
    let steps = editor.undo_steps();
    let again = editor.execute(&set(&bars[2..5], Some(120))).unwrap();
    assert!(again.is_empty());
    assert_eq!(editor.undo_steps(), steps);

    // Removed from every bar, those without a factor included.
    let changes = execute_checked(&mut editor, &set(&bars, None));
    assert_eq!(factors(editor.document()).len(), 0);
    assert_eq!(changes.removed().len(), 4);
}

/// S4: one unknown bar refuses the whole command, before any edit.
#[test]
fn an_unknown_bar_refuses_the_passage() {
    let (doc, bars) = score(3);
    let (_, others) = score(5);
    let mut editor = Editor::new(doc);
    let stranger = *others.iter().find(|b| !bars.contains(b)).unwrap();
    let error = refused(&mut editor, &set(&[bars[0], stranger], Some(90)));
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::UnknownBar(b)) if b == stranger
    ));
}

/// S5: bars inserted inside a passage take its factor; at its end, at the start of the score and
/// between two different factors they take none.
#[test]
fn bars_inserted_inside_a_passage_join_it() {
    let (doc, bars) = score(6);
    let mut editor = Editor::new(doc);
    execute_checked(&mut editor, &set(&bars[1..3], Some(80)));
    execute_checked(&mut editor, &set(&bars[3..4], Some(150)));
    // Inside the passage (between bars 1 and 2): two new bars at position 2 take 80.
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(2),
            count: 2,
        },
    );
    assert_eq!(
        factors(editor.document()),
        [(1, 80), (2, 80), (3, 80), (4, 80), (5, 150)]
    );
    // Between 80 and 150 (position 5): none.
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(5),
            count: 1,
        },
    );
    // After the passage of 150, before a bar without a factor (position 7): none.
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(7),
            count: 1,
        },
    );
    // At the start and at the end of the score: none.
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(0),
            count: 1,
        },
    );
    let end = u32::try_from(editor.document().bars().len()).unwrap();
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(end),
            count: 1,
        },
    );
    assert_eq!(
        factors(editor.document()),
        [(2, 80), (3, 80), (4, 80), (5, 80), (7, 150)]
    );
}

/// S6: deleting bars deletes their factors and keeps the others; the change set names them.
#[test]
fn a_factor_goes_with_its_bar() {
    let (doc, bars) = score(6);
    let mut editor = Editor::new(doc);
    execute_checked(&mut editor, &set(&bars[1..5], Some(70)));
    let changes = execute_checked(
        &mut editor,
        &Command::DeleteBars {
            at: BarIndex::new(2),
            count: 2,
        },
    );
    assert!(changes.removed().contains(&ObjectRef::BarSpacing(bars[2])));
    assert!(changes.removed().contains(&ObjectRef::BarSpacing(bars[3])));
    assert_eq!(factors(editor.document()), [(1, 70), (2, 70)]);
}

/// S6 in a meter rewrite: four bars of 4/4 rewritten as 8/4 need two bars; the factor of a bar
/// that stays is kept, the factor of a bar dropped goes.
#[test]
fn a_rewrite_drops_the_factors_of_the_bars_it_drops() {
    let (doc, bars) = score(4);
    let mut editor = Editor::new(doc);
    execute_checked(&mut editor, &set(&[bars[1], bars[3]], Some(60)));
    execute_checked(
        &mut editor,
        &Command::ChangeMeter {
            bar: bars[0],
            change: Some(MeterChange::new(Meter::new(&[8], 4).unwrap())),
            mode: MeterMode::Rewrite,
        },
    );
    let doc = editor.document();
    assert_eq!(doc.bars().len(), 2);
    assert_eq!(factors(doc), [(1, 60)]);
}

/// The builder sets the spacing and the factors; the saved description lists the factors in score
/// order whatever order they were set in, and the loader refuses a factor on an unknown bar and a
/// description whose factors are out of score order (not canonical).
#[test]
fn builder_and_loader_keep_score_order() {
    let meters = MeterMap::new(MeterChange::new(Meter::new(&[4], 4).unwrap())).unwrap();
    let tempo = Tempo::new(d(1, 4), Rational::from_integer(100).unwrap()).unwrap();
    let initial = TempoMark::immediate(None, Metronome::shown(tempo)).unwrap();
    let mut b =
        DocumentBuilder::new(meters, initial, Key::traditional(0, Mode::Major).unwrap()).unwrap();
    let bars: Vec<BarId> = (0..4).map(|_| b.add_bar().unwrap()).collect();
    b.set_spacing(Spacing::new(110, 60, 30).unwrap());
    b.set_bar_spacing(bars[3], factor(140)).unwrap();
    b.set_bar_spacing(bars[1], factor(90)).unwrap();
    let doc = b.build().unwrap();
    let parts = doc.to_parts();
    assert_eq!(
        parts.bar_spacing,
        [(bars[1], factor(90)), (bars[3], factor(140))]
    );
    assert_eq!(parts.spacing, Spacing::new(110, 60, 30).unwrap());
    assert!(Document::from_parts(&parts).unwrap().same_content(&doc));

    let mut reversed = parts.clone();
    reversed.bar_spacing.reverse();
    assert_eq!(
        Document::from_parts(&reversed).map(|_| ()),
        Err(DocumentError::NotCanonical)
    );
    let (_, others) = score(6);
    let stranger = *others.iter().find(|x| !bars.contains(x)).unwrap();
    let mut unknown = parts;
    unknown.bar_spacing.push((stranger, factor(100)));
    assert_eq!(
        Document::from_parts(&unknown).map(|_| ()),
        Err(DocumentError::UnknownBar(stranger))
    );
}
