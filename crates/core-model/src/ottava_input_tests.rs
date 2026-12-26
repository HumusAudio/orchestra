// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of ottava lines from the window (SCALETTA F2.22d2a, ADR-0066 precisions V3–V6): where a
//! line goes, and the notes that stay where they are on the staff while their sound moves. The
//! random cases are step 11 of the property test of `step_input_tests`.

use orchestra_core_time::Duration;

use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::editor::CommandError;
use crate::event::BaseValue;
use crate::id::{EventId, NoteId, OttavaId, StaffId};
use crate::marks::ScorePoint;
use crate::ottava::OttavaKind;
use crate::pitch::Step;
use crate::selection::{BarCell, BarRange, Selected, Selection};
use crate::step_input_tests::{
    Score, cell, chord, enter_in_voice, meter, p, score, show, staff_of, v,
};
use crate::test_util::d;
use crate::validate::Violation;
use crate::{add_ottava_commands, remove_ottava_commands};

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

/// Puts a line of `kind` over the selection, on every staff it touches.
fn add(s: &mut Score, selection: &Selection, kind: OttavaKind) -> Result<(), CommandError> {
    let mut commands = Vec::new();
    for (staff, start, end) in selection.ottava_spans(s.doc())? {
        commands.extend(add_ottava_commands(s.doc(), staff, start, end, kind)?);
    }
    run(s, &commands)
}

/// The first line of the first instrument.
fn line(doc: &Document) -> OttavaId {
    doc.instruments().next().unwrap().ottavas()[0].id()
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

/// The range from bar `from` to `to` of `a`'s and `b`'s staves.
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

/// The first notehead of `event`.
fn note(s: &Score, event: EventId) -> NoteId {
    let found = s.doc().event(event).unwrap();
    found.event().chord().unwrap().notes().next().unwrap().id()
}

/// From the first to the last selected note, whatever their order: the notes under the line sound
/// an octave higher (they stay in place on the staff), an unselected one between them too, in
/// every voice; removing the line gives the pitches back; each is one undo step.
#[test]
fn notes_stay_in_place_and_sound_an_octave_away() {
    let mut s = quarters();
    let two = enter_in_voice(
        &mut s,
        1,
        0,
        d(1, 4),
        chord(v(BaseValue::Quarter), p(Step::A, 4)),
    );
    let before = s.doc().clone();
    let steps = s.editor.undo_steps();
    let selection = events(&s, &[d(1, 2), Duration::ZERO]);
    add(&mut s, &selection, OttavaKind::OttavaAlta).unwrap();
    assert_eq!(s.editor.undo_steps(), steps + 1);
    let high = cell(&["0 C6 4", "1/4 D6 4", "1/2 E6 4", "3/4 F5 4"]);
    assert_eq!(show(s.doc(), s.voice, s.bar(0)), high);
    assert!(show(s.doc(), two, s.bar(0)).contains(&"1/4 A5 4".to_owned()));
    let found = s.doc().instruments().next().unwrap().ottavas()[0];
    assert_eq!(found.start(), ScorePoint::start_of(s.bar(0)));
    assert_eq!(found.end(), ScorePoint::new(s.bar(0), d(3, 4)));
    let commands = remove_ottava_commands(s.doc(), found.id()).unwrap();
    run(&mut s, &commands).unwrap();
    // The same music as before the line; only the counter of IDs went on.
    assert_eq!(
        show(s.doc(), s.voice, s.bar(0)),
        show(&before, s.voice, s.bar(0))
    );
    assert_eq!(show(s.doc(), two, s.bar(0)), show(&before, two, s.bar(0)));
    assert_eq!(s.doc().instruments().next().unwrap().ottavas().len(), 0);
}

/// 15ma and the "bassa" kinds move by their octaves; a range takes its whole bars, up to the
/// closing barline, on every staff of it, a line each.
#[test]
fn kinds_and_ranges() {
    for (kind, octave) in [
        (OttavaKind::OttavaBassa, 4),
        (OttavaKind::QuindicesimaAlta, 7),
        (OttavaKind::QuindicesimaBassa, 3),
    ] {
        let mut s = quarters();
        let staff = staff_of(&s);
        let other = s.doc().voice(s.other).unwrap().1.home_staff();
        let selection = range(&s, (other, 1), (staff, 1));
        add(&mut s, &selection, kind).unwrap();
        let lines: Vec<(StaffId, ScorePoint, ScorePoint)> = s
            .doc()
            .instruments()
            .flat_map(crate::Instrument::ottavas)
            .map(|o| (o.staff(), o.start(), o.end()))
            .collect();
        let (start, end) = (
            ScorePoint::start_of(s.bar(1)),
            ScorePoint::new(s.bar(1), d(1, 1)),
        );
        assert_eq!(lines, [(staff, start, end), (other, start, end)]);
        assert_eq!(
            show(s.doc(), s.voice, s.bar(1)),
            cell(&[&format!("0 G{octave} 1")])
        );
        assert_eq!(show(s.doc(), s.voice, s.bar(0))[3], "3/4 F5 4");
    }
}

/// A line over another one of the staff is refused and nothing moves, on any staff (V5); one that
/// only touches it is accepted.
#[test]
fn an_overlap_is_refused_and_nothing_moves() {
    let mut s = quarters();
    let first = events(&s, &[Duration::ZERO, d(1, 4)]);
    add(&mut s, &first, OttavaKind::OttavaAlta).unwrap();
    let before = s.doc().clone();
    let staff = staff_of(&s);
    let other = s.doc().voice(s.other).unwrap().1.home_staff();
    let over = range(&s, (staff, 0), (other, 1));
    let error = add(&mut s, &over, OttavaKind::OttavaBassa).unwrap_err();
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::Invalid(Violation::OttavaOverlap(_)))
    ));
    assert!(s.doc().same_content(&before));
    let next = events(&s, &[d(1, 2)]);
    add(&mut s, &next, OttavaKind::OttavaBassa).unwrap();
}

/// A tie that leaves the line refuses it; with the whole tied note under it the line is added. A
/// line a tie leaves (as a file may have) can still be removed: the tied notes keep their sound,
/// the others stay in place.
#[test]
fn ties_reaching_outside() {
    let mut s = quarters();
    s.overwrite(1, Duration::ZERO, chord(v(BaseValue::Half), p(Step::F, 5)));
    let last = s.event_at(0, d(3, 4));
    let notes = vec![note(&s, last)];
    s.run(&Command::TieForward { notes });
    let selection = events(&s, &[d(1, 2), d(3, 4)]);
    let error = add(&mut s, &selection, OttavaKind::OttavaAlta).unwrap_err();
    assert_eq!(
        error,
        CommandError::Document(DocumentError::TieLeavesOttava(note(&s, last)))
    );
    let staff = staff_of(&s);
    let (start, end) = (
        ScorePoint::new(s.bar(0), d(1, 2)),
        ScorePoint::new(s.bar(0), d(1, 1)),
    );
    // The line alone, as a file may hold it.
    let commands = add_ottava_commands(s.doc(), staff, start, end, OttavaKind::OttavaAlta);
    assert!(commands.is_err());
    s.run(&Command::AddMark(crate::MarkSpec::Ottava {
        staff,
        start,
        end,
        kind: OttavaKind::OttavaAlta,
    }));
    let commands = remove_ottava_commands(s.doc(), line(s.doc())).unwrap();
    run(&mut s, &commands).unwrap();
    assert_eq!(
        show(s.doc(), s.voice, s.bar(0))[2..],
        cell(&["1/2 E4 4", "3/4 F5 4~"])
    );
    // Whole ties: accepted.
    let whole = range(&s, (staff, 0), (staff, 1));
    add(&mut s, &whole, OttavaKind::OttavaAlta).unwrap();
    assert_eq!(show(s.doc(), s.voice, s.bar(1))[0], "0 F6 2");
}

/// Nothing selected, or only a drawn object, names no place.
#[test]
fn a_selection_without_music() {
    let mut s = quarters();
    let first = events(&s, &[Duration::ZERO]);
    add(&mut s, &first, OttavaKind::OttavaAlta).unwrap();
    let raw = std::num::NonZeroU64::new(line(s.doc()).get()).unwrap();
    for selection in [
        Selection::None,
        Selection::Objects(vec![Selected::Object(raw)]),
    ] {
        assert_eq!(selection.ottava_spans(s.doc()).unwrap(), []);
    }
}
