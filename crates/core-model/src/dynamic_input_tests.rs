// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of dynamics and hairpins from the window (SCALETTA F2.22f1, ADR-0066 precisions AB1–AB6):
//! what a typed text means, where the signs go, what they replace and what is refused. The random
//! cases are step 14 of the property test of `step_input_tests`.

use std::num::NonZeroU64;

use orchestra_core_time::Duration;

use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::dynamic::{DynamicLevel, DynamicMark, DynamicScope, HairpinKind, HairpinShape};
use crate::editor::CommandError;
use crate::event::BaseValue;
use crate::id::StaffId;
use crate::instrument::{InstrumentKind, NewInstrument};
use crate::marks::ScorePoint;
use crate::pitch::Step;
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{Score, chord, meter, p, score, staff_of, v};
use crate::test_util::d;
use crate::validate::Violation;
use crate::{dynamic_commands, hairpin_commands};

/// The level `level` as a sign.
const fn level(level: DynamicLevel) -> DynamicMark {
    DynamicMark::Level(level)
}

/// Two bars of 4/4: quarters C5 D5 E5 F5, then a whole G5.
fn quarters() -> Score {
    let mut s = score(meter(&[4], 4), 2);
    for (i, step) in [Step::C, Step::D, Step::E, Step::F].into_iter().enumerate() {
        let at = d(i64::try_from(i).unwrap(), 4);
        s.overwrite(0, at, chord(v(BaseValue::Quarter), p(step, 5)));
    }
    s.overwrite(1, Duration::ZERO, chord(v(BaseValue::Whole), p(Step::G, 5)));
    s
}

/// Runs `commands` in one transaction, as the window does; checks the document afterwards.
fn run(s: &mut Score, commands: &[Command]) -> Result<(), CommandError> {
    s.editor.transact(|tx| {
        for command in commands {
            tx.execute(command)?;
        }
        Ok(())
    })?;
    s.doc().validate().unwrap();
    Ok(())
}

/// Puts the dynamic `mark` on `selection`.
fn dynamic(s: &mut Score, selection: &Selection, mark: &DynamicMark) {
    let commands = dynamic_commands(s.doc(), selection, mark).unwrap();
    run(s, &commands).unwrap();
}

/// Puts a hairpin of `shape` on `selection`.
fn hairpin(s: &mut Score, selection: &Selection, shape: HairpinShape) -> Result<(), CommandError> {
    let commands = hairpin_commands(s.doc(), selection, shape)?;
    run(s, &commands)
}

/// The events at `offsets` of bar 0, selected.
fn events(s: &Score, offsets: &[Duration]) -> Selection {
    Selection::Objects(
        offsets
            .iter()
            .map(|&at| Selected::Event(s.event_at(0, at)))
            .collect(),
    )
}

/// The range from bar `from` of staff `a` to bar `to` of staff `b`.
fn range(s: &Score, (a, from): (StaffId, u32), (b, to): (StaffId, u32)) -> Selection {
    Selection::Range(BarRange {
        anchor: BarCell {
            staff: a,
            bar: s.bar(from),
        },
        focus: BarCell {
            staff: b,
            bar: s.bar(to),
        },
    })
}

/// Every dynamic of the score: where, on which staff, what.
fn dynamics(doc: &Document) -> Vec<(ScorePoint, StaffId, DynamicMark)> {
    doc.instruments()
        .flat_map(crate::Instrument::dynamics)
        .map(|x| (x.at(), x.placement().staff, x.mark().clone()))
        .collect()
}

/// Every hairpin of the score: from where, to where, which way.
fn hairpins(doc: &Document) -> Vec<(ScorePoint, ScorePoint, HairpinKind)> {
    doc.instruments()
        .flat_map(crate::Instrument::hairpins)
        .map(|x| (x.start(), x.end(), x.shape().kind))
        .collect()
}

/// AB1: the named signs whatever the case and the spaces, anything else as free text without a
/// level, nothing for a blank text.
#[test]
fn a_typed_text_is_a_named_sign_or_free_text() {
    let read = |text| DynamicMark::from_text(text).unwrap();
    assert_eq!(read("mf"), level(DynamicLevel::Mf));
    assert_eq!(read("  PP "), level(DynamicLevel::Pp));
    assert_eq!(read("sfz"), DynamicMark::Sfz);
    assert_eq!(read("n"), DynamicMark::Niente);
    let DynamicMark::Other(free) = read(" più f ") else {
        panic!("a free text");
    };
    assert_eq!((free.text(), free.level()), ("più f", None));
    // Every sign the reader of files knows comes back from its own text.
    for text in [
        "pppppp", "ppp", "mp", "ffffff", "sf", "sffz", "rfz", "sfpp", "pf", "n", "dolce",
    ] {
        assert_eq!(read(text).text(), text);
    }
    for blank in ["", "  "] {
        assert_eq!(DynamicMark::from_text(blank), Err(DocumentError::EmptyText));
    }
}

/// AB2 and AB4: the sign goes on the first selected note, whatever the order of the selection;
/// another one there takes its place and keeps its identity; the same one again changes nothing;
/// each is one undo step.
#[test]
fn a_dynamic_goes_on_the_first_note_and_replaces_the_one_there() {
    let mut s = quarters();
    let staff = staff_of(&s);
    let at = ScorePoint::new(s.bar(0), d(1, 4));
    let selection = events(&s, &[d(1, 2), d(1, 4)]);
    let before = s.doc().clone();
    dynamic(&mut s, &selection, &level(DynamicLevel::P));
    assert_eq!(dynamics(s.doc()), [(at, staff, level(DynamicLevel::P))]);
    let first = s.doc().instruments().next().unwrap().dynamics()[0].clone();
    assert_eq!(first.placement().scope, DynamicScope::Instrument);
    assert_eq!(selection.dynamic(s.doc()).unwrap(), Some(&first));
    assert!(
        !selection.has_dynamic(s.doc()),
        "a note is selected, not the sign"
    );
    let steps = s.editor.undo_steps();
    dynamic(&mut s, &selection, &DynamicMark::Sfz);
    assert_eq!(dynamics(s.doc()), [(at, staff, DynamicMark::Sfz)]);
    assert_eq!(s.editor.undo_steps(), steps + 1);
    let now = s.doc().instruments().next().unwrap().dynamics()[0].id();
    assert_eq!(now, first.id());
    assert_eq!(
        dynamic_commands(s.doc(), &selection, &DynamicMark::Sfz).unwrap(),
        []
    );
    s.editor.undo().unwrap().unwrap();
    s.editor.undo().unwrap().unwrap();
    assert!(s.doc().same_content(&before));
}

/// AB4: a selected sign changes in its place, also when its note is selected with it (one command,
/// not two).
#[test]
fn a_selected_dynamic_changes_in_its_place() {
    let mut s = quarters();
    let note = events(&s, &[d(1, 4)]);
    dynamic(&mut s, &note, &level(DynamicLevel::P));
    let id = s.doc().instruments().next().unwrap().dynamics()[0].id();
    let sign = s.doc().selectable(NonZeroU64::new(id.get()).unwrap());
    let loud = level(DynamicLevel::F);
    let alone = Selection::Objects(vec![sign]);
    assert!(alone.has_dynamic(s.doc()) && !alone.has_hairpin(s.doc()));
    assert_eq!(alone.dynamic(s.doc()).unwrap().unwrap().id(), id);
    let both = Selection::Objects(vec![sign, note.objects()[0]]);
    assert_eq!(dynamic_commands(s.doc(), &both, &loud).unwrap().len(), 1);
    dynamic(&mut s, &Selection::Objects(vec![sign]), &loud);
    let at = ScorePoint::new(s.bar(0), d(1, 4));
    assert_eq!(dynamics(s.doc()), [(at, staff_of(&s), loud)]);
}

/// AB3: a range over both staves of a piano and the instruments above gives one sign per
/// instrument, the piano's on its upper staff; from its lower staff alone, on the lower one.
#[test]
fn a_range_gives_one_sign_per_instrument() {
    let mut s = quarters();
    let end = s.doc().tracks().len();
    s.run(&Command::AddInstrument {
        at: end,
        instrument: NewInstrument::of_kind(InstrumentKind::Piano, "Piano").unwrap(),
    });
    let staves: Vec<StaffId> = s
        .doc()
        .instruments()
        .flat_map(crate::Instrument::staves)
        .map(crate::Staff::id)
        .collect();
    let [top, second, upper, lower] = staves[..] else {
        panic!("two instruments of one staff and a piano");
    };
    let all = range(&s, (lower, 1), (top, 0));
    dynamic(&mut s, &all, &level(DynamicLevel::Mf));
    hairpin(&mut s, &all, HairpinShape::CRESCENDO).unwrap();
    let on: Vec<StaffId> = dynamics(s.doc()).into_iter().map(|x| x.1).collect();
    assert_eq!(on, [top, second, upper]);
    assert_eq!(hairpins(s.doc()).len(), 3);
    s.editor.undo().unwrap().unwrap();
    s.editor.undo().unwrap().unwrap();
    let left_hand = range(&s, (lower, 0), (lower, 0));
    dynamic(&mut s, &left_hand, &level(DynamicLevel::Mf));
    let on: Vec<StaffId> = dynamics(s.doc()).into_iter().map(|x| x.1).collect();
    assert_eq!(on, [lower]);
}

/// AB5: from the first selected note to the end of the last one; a single note reaches the next;
/// an end on the barline is the start of the next bar, and at the end of the score its own bar's.
#[test]
fn a_hairpin_reaches_the_note_after_the_selection() {
    let mut s = quarters();
    let point = |s: &Score, bar, offset| ScorePoint::new(s.bar(bar), offset);
    let one = events(&s, &[Duration::ZERO]);
    hairpin(&mut s, &one, HairpinShape::CRESCENDO).unwrap();
    let two = events(&s, &[d(3, 4), d(1, 2)]);
    hairpin(&mut s, &two, HairpinShape::DIMINUENDO).unwrap();
    let staff = staff_of(&s);
    let last = range(&s, (staff, 1), (staff, 1));
    hairpin(&mut s, &last, HairpinShape::CRESCENDO).unwrap();
    let zero = Duration::ZERO;
    assert_eq!(
        hairpins(s.doc()),
        [
            (
                point(&s, 0, zero),
                point(&s, 0, d(1, 4)),
                HairpinKind::Crescendo
            ),
            (
                point(&s, 0, d(1, 2)),
                point(&s, 1, zero),
                HairpinKind::Diminuendo
            ),
            (
                point(&s, 1, zero),
                point(&s, 1, d(1, 1)),
                HairpinKind::Crescendo
            ),
        ]
    );
}

/// AB6: over another hairpin it is refused and nothing changes; a selected hairpin takes the new
/// shape in its place.
#[test]
fn a_hairpin_over_another_is_refused_and_a_selected_one_turned() {
    let mut s = quarters();
    let notes = events(&s, &[Duration::ZERO, d(1, 4)]);
    hairpin(&mut s, &notes, HairpinShape::CRESCENDO).unwrap();
    let before = s.doc().clone();
    let over = events(&s, &[d(1, 4), d(1, 2)]);
    let refused = hairpin(&mut s, &over, HairpinShape::DIMINUENDO).unwrap_err();
    assert!(matches!(
        refused,
        CommandError::Document(DocumentError::Invalid(Violation::HairpinOverlap(_)))
    ));
    assert!(s.doc().same_content(&before));
    let id = s.doc().instruments().next().unwrap().hairpins()[0].id();
    let sign = Selection::Objects(vec![s.doc().selectable(NonZeroU64::new(id.get()).unwrap())]);
    assert!(sign.has_hairpin(s.doc()) && !sign.has_dynamic(s.doc()));
    hairpin(&mut s, &sign, HairpinShape::DIMINUENDO).unwrap();
    let now = hairpins(s.doc());
    assert_eq!((now.len(), now[0].2), (1, HairpinKind::Diminuendo));
    let same = hairpin_commands(s.doc(), &sign, HairpinShape::DIMINUENDO).unwrap();
    assert_eq!(same, []);
}

/// Nothing selected: nothing to do, no error.
#[test]
fn without_a_selection_there_is_nothing_to_do() {
    let s = quarters();
    let none = Selection::None;
    assert_eq!(
        dynamic_commands(s.doc(), &none, &DynamicMark::Sf).unwrap(),
        []
    );
    assert_eq!(
        hairpin_commands(s.doc(), &none, HairpinShape::CRESCENDO).unwrap(),
        []
    );
}
