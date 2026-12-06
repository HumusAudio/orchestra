// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the ottava lines in the model: the rules, the commands and what the change set reports
//! (ADR-0024 §14; SCALETTA F2.19c2a, the owner's choices O1–O8).
//!
//! # Why inside the crate
//! They start from the rich document of `crate::editor_tests`, which holds an ottava bassa under
//! the piano's left hand from bar 3 to the middle of bar 4, and use its crate-private helpers.
//!
//! # What is checked
//! - O4: two lines of one staff never overlap (refused with the typed violation, nothing
//!   shortened); lines that touch, or lie on different staves, are fine; a line must go forwards.
//! - O5: adding, changing and removing a line are ordinary mark commands with undo; deleting bars
//!   clips or removes a line like a hairpin; inserting bars inside a line lengthens it, and at
//!   its exclusive end leaves it before the new bars (ADR-0026 Y8).
//! - O6: the change set names the passage of every line inserted, removed or replaced, the old
//!   one included, and reports no change of loudness (a line changes no sound).
//!
//! Every successful command goes through `execute_checked` (valid and consistent after it, undo
//! and redo exact, the saved description loads back); every refusal through `refused` (nothing
//! changed, no step recorded). The property test of `crate::command_tests` adds random ottava
//! commands (its `op` 23) to every other command.

use orchestra_core_time::BarIndex;

use crate::change::{ChangeSet, OttavaReach};
use crate::command::Command;
use crate::document::{Document, DocumentError};
use crate::dynamic::{DynamicPlacement, HairpinShape};
use crate::edit::ObjectRef;
use crate::editor::{CommandError, Editor};
use crate::editor_tests::{assert_consistent, rich};
use crate::id::{BarId, StaffId};
use crate::mark_command::MarkSpec;
use crate::marks::ScorePoint;
use crate::ottava::{Ottava, OttavaKind};
use crate::test_util::d;
use crate::validate::Violation;

/// The IDs of the rich document these tests use.
struct Ids {
    /// The bars, in order.
    bars: Vec<BarId>,
    /// The piano's upper staff.
    rh_staff: StaffId,
    /// The piano's lower staff, which holds the rich document's ottava bassa.
    lh_staff: StaffId,
    /// The flute's staff.
    fl_staff: StaffId,
}

/// Reads the IDs of a rich document.
fn ids(doc: &Document) -> Ids {
    let mut instruments = doc.instruments();
    let piano = instruments.next().unwrap();
    let flute = instruments.next().unwrap();
    Ids {
        bars: doc.bars().ids().to_vec(),
        rh_staff: piano.staves()[0].id(),
        lh_staff: piano.staves()[1].id(),
        fl_staff: flute.staves()[0].id(),
    }
}

/// The ottava lines of the document, every instrument, in list order.
fn lines(doc: &Document) -> Vec<Ottava> {
    doc.instruments()
        .flat_map(|i| i.ottavas().iter().copied())
        .collect()
}

/// A line description on `staff` from `start` to `end`.
const fn line(staff: StaffId, start: ScorePoint, end: ScorePoint, kind: OttavaKind) -> MarkSpec {
    MarkSpec::Ottava {
        staff,
        start,
        end,
        kind,
    }
}

/// Executes a command, then checks the document is valid and consistent (the saved description
/// loads back), that undo gives back the document from before and redo the one after. Returns
/// what the command changed.
fn execute_checked(editor: &mut Editor, command: &Command) -> ChangeSet {
    let before = editor.document().clone();
    let changes = editor.execute(command).unwrap();
    let after = editor.document().clone();
    after.validate().unwrap();
    assert_consistent(&after);
    editor.undo().unwrap().unwrap();
    assert!(editor.document().same_content(&before), "undo differs");
    assert_consistent(editor.document());
    editor.redo().unwrap().unwrap();
    assert!(editor.document().same_content(&after), "redo differs");
    changes
}

/// The error of a refused command, after checking it changed nothing and recorded no step.
fn refused(editor: &mut Editor, command: &Command) -> CommandError {
    let before = editor.document().clone();
    let steps = editor.undo_steps();
    let error = editor.execute(command).unwrap_err();
    assert!(
        editor.document().same_content(&before),
        "a refusal changed the document"
    );
    assert_eq!(editor.undo_steps(), steps);
    error
}

/// O4: a line over the rich document's ottava bassa on the same staff is refused, whatever its
/// kind; one that only touches it is accepted, and so is the same passage on another staff, of the
/// same or another instrument. Stretching the touching line back into the first is refused too.
#[test]
fn lines_of_one_staff_never_overlap() {
    let mut editor = Editor::new(rich());
    let i = ids(editor.document());
    let existing = ScorePoint::start_of(i.bars[3]);
    let existing_end = ScorePoint::new(i.bars[4], d(1, 2));
    for kind in OttavaKind::ALL {
        let error = refused(
            &mut editor,
            &Command::AddMark(line(
                i.lh_staff,
                ScorePoint::new(i.bars[4], d(1, 4)),
                ScorePoint::start_of(i.bars[6]),
                kind,
            )),
        );
        assert!(
            matches!(
                error,
                CommandError::Document(DocumentError::Invalid(Violation::OttavaOverlap(_)))
            ),
            "{kind:?}: {error:?}"
        );
    }
    // Touching: it starts exactly where the other ends (the end is exclusive).
    let changes = execute_checked(
        &mut editor,
        &Command::AddMark(line(
            i.lh_staff,
            existing_end,
            ScorePoint::start_of(i.bars[6]),
            OttavaKind::QuindicesimaBassa,
        )),
    );
    let touching = changes.inserted()[0];
    // The same passage on the piano's other staff and on the flute's staff.
    for staff in [i.rh_staff, i.fl_staff] {
        execute_checked(
            &mut editor,
            &Command::AddMark(line(staff, existing, existing_end, OttavaKind::OttavaAlta)),
        );
    }
    let error = refused(
        &mut editor,
        &Command::ChangeMark {
            mark: touching,
            to: line(
                i.lh_staff,
                ScorePoint::new(i.bars[4], d(1, 4)),
                ScorePoint::start_of(i.bars[6]),
                OttavaKind::QuindicesimaBassa,
            ),
        },
    );
    assert!(matches!(
        error,
        CommandError::Document(DocumentError::Invalid(Violation::OttavaOverlap(_)))
    ));
    assert_eq!(lines(editor.document()).len(), 4);
}

/// A line must end after it starts: an empty or backwards line is refused by the edit, and
/// `validate` names the line of a document that has one. A line cannot become another kind of
/// mark (ADR-0026 X5), and a line on a staff the document lacks is refused.
#[test]
fn a_line_goes_forwards_and_stays_a_line() {
    let mut editor = Editor::new(rich());
    let i = ids(editor.document());
    let at = ScorePoint::start_of(i.bars[6]);
    for end in [at, ScorePoint::start_of(i.bars[5])] {
        assert_eq!(
            refused(
                &mut editor,
                &Command::AddMark(line(i.rh_staff, at, end, OttavaKind::OttavaAlta))
            ),
            CommandError::Document(DocumentError::OttavaNotForward)
        );
    }
    let existing = ObjectRef::Ottava(lines(editor.document())[0].id());
    let into_hairpin = MarkSpec::Hairpin {
        instrument: editor.document().instruments().next().unwrap().id(),
        start: at,
        end: ScorePoint::start_of(i.bars[7]),
        placement: DynamicPlacement::instrument(i.lh_staff),
        shape: HairpinShape::CRESCENDO,
    };
    assert_eq!(
        refused(
            &mut editor,
            &Command::ChangeMark {
                mark: existing,
                to: into_hairpin,
            }
        ),
        CommandError::Document(DocumentError::MarkKindMismatch(existing))
    );
    // A staff of nobody: its ID was never handed out by this document's counter.
    let nobody = StaffId::from_raw(u64::MAX).unwrap();
    assert_eq!(
        refused(
            &mut editor,
            &Command::AddMark(line(
                nobody,
                at,
                ScorePoint::start_of(i.bars[7]),
                OttavaKind::OttavaAlta
            ))
        ),
        CommandError::Document(DocumentError::UnknownStaff(nobody))
    );
}

/// O6: adding, moving and removing a line report its passage (the old one too, for a move and
/// for a removal, whose line the document no longer holds), and the passage is reported again by
/// the undo; no instrument's loudness changes, because a line changes no sound.
#[test]
fn the_change_set_names_the_passages() {
    let mut editor = Editor::new(rich());
    let i = ids(editor.document());
    let reach = |first: usize, last: usize| OttavaReach {
        staff: i.rh_staff,
        first: i.bars[first],
        last: i.bars[last],
    };
    let added = execute_checked(
        &mut editor,
        &Command::AddMark(line(
            i.rh_staff,
            ScorePoint::start_of(i.bars[1]),
            ScorePoint::new(i.bars[2], d(1, 4)),
            OttavaKind::OttavaAlta,
        )),
    );
    assert_eq!(added.ottavas_changed(), &[reach(1, 2)]);
    assert_eq!(added.dynamics_changed(), &[]);
    let name = added.inserted()[0];
    assert!(matches!(name, ObjectRef::Ottava(_)));

    let moved = execute_checked(
        &mut editor,
        &Command::ChangeMark {
            mark: name,
            to: line(
                i.rh_staff,
                ScorePoint::start_of(i.bars[5]),
                ScorePoint::start_of(i.bars[7]),
                OttavaKind::QuindicesimaAlta,
            ),
        },
    );
    assert_eq!(moved.replaced(), &[name]);
    // Sorted by (staff, first bar ID, last bar ID): bar IDs grow with the bars of the rich
    // document, built in order.
    assert_eq!(moved.ottavas_changed(), &[reach(1, 2), reach(5, 7)]);

    let removed = execute_checked(&mut editor, &Command::RemoveMark(name));
    assert_eq!(removed.removed(), &[name]);
    assert_eq!(removed.ottavas_changed(), &[reach(5, 7)]);
    let undone = editor.undo().unwrap().unwrap();
    assert_eq!(undone.ottavas_changed(), &[reach(5, 7)]);
    assert_eq!(undone.dynamics_changed(), &[]);
}

/// O5: deleting bars clips a line like a hairpin: the part outside the run stays, ending where the
/// run was; a line wholly inside the run is removed with it.
#[test]
fn deleting_bars_clips_or_removes_lines() {
    let mut editor = Editor::new(rich());
    let i = ids(editor.document());
    // Bar 4 holds the end of the rich document's line (bar 3 to the middle of bar 4): what is
    // left is bar 3, up to the start of old bar 5.
    let clipped = execute_checked(
        &mut editor,
        &Command::DeleteBars {
            at: BarIndex::new(4),
            count: 1,
        },
    );
    let [only] = lines(editor.document())[..] else {
        panic!("one line expected");
    };
    assert_eq!(only.start(), ScorePoint::start_of(i.bars[3]));
    assert_eq!(only.end(), ScorePoint::start_of(i.bars[5]));
    assert_eq!(only.kind(), OttavaKind::OttavaBassa);
    // The change set names the old passage (up to bar 4) and the new one (up to old bar 5).
    assert!(clipped.ottavas_changed().contains(&OttavaReach {
        staff: i.lh_staff,
        first: i.bars[3],
        last: i.bars[4],
    }));
    // Now bar 3 is all that is left of it: deleting it removes the line.
    let removed = execute_checked(
        &mut editor,
        &Command::DeleteBars {
            at: BarIndex::new(3),
            count: 1,
        },
    );
    assert_eq!(lines(editor.document()), []);
    assert!(removed.removed().contains(&ObjectRef::Ottava(only.id())));
}

/// O5: bars inserted inside a line lengthen it (its ends are bar IDs); bars inserted exactly at
/// its exclusive end leave it ending before them, anchored to the start of the first new bar
/// (ADR-0026 Y8), so it never grows into a line of its staff that starts there.
#[test]
fn inserting_bars_inside_lengthens_at_the_end_leaves() {
    let mut editor = Editor::new(rich());
    let i = ids(editor.document());
    // A line that starts where the rich one would end if it reached bar 5: first make the rich
    // line end at (bar 5, 0), then add a touching line from there.
    let rich_line = ObjectRef::Ottava(lines(editor.document())[0].id());
    execute_checked(
        &mut editor,
        &Command::ChangeMark {
            mark: rich_line,
            to: line(
                i.lh_staff,
                ScorePoint::start_of(i.bars[3]),
                ScorePoint::start_of(i.bars[5]),
                OttavaKind::OttavaBassa,
            ),
        },
    );
    execute_checked(
        &mut editor,
        &Command::AddMark(line(
            i.lh_staff,
            ScorePoint::start_of(i.bars[5]),
            ScorePoint::start_of(i.bars[6]),
            OttavaKind::OttavaAlta,
        )),
    );
    // Inside the first line: it now spans one bar more.
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(4),
            count: 1,
        },
    );
    // At the end of the first line (old bar 5, now index 6): the line keeps ending before the
    // new bar, at its start, and the second line still starts at old bar 5.
    execute_checked(
        &mut editor,
        &Command::InsertBars {
            at: BarIndex::new(6),
            count: 1,
        },
    );
    let doc = editor.document();
    let bars = doc.bars().ids();
    let found = lines(doc);
    assert_eq!(found.len(), 2);
    // Bars now: old 0–3, new (4), old 4, new (6), old 5, old 6, old 7.
    assert_eq!(found[0].start(), ScorePoint::start_of(bars[3]));
    assert_eq!(found[0].end(), ScorePoint::start_of(bars[6]));
    assert_eq!(found[1].start(), ScorePoint::start_of(i.bars[5]));
    assert_eq!(bars[7], i.bars[5]);
}
