// SPDX-License-Identifier: GPL-3.0-or-later

//! Ottava lines change no sound (ADR-0024 §14 and C1; SCALETTA F2.19c2a, the owner's
//! confirmation of the brief).
//!
//! Pitches are stored as they sound (ADR-0004), so a line "8va" or "15mb" only says where the notes
//! are **drawn**. These tests hold playback to it: on random scores with every extra, adding,
//! moving, changing and removing lines of every kind leaves the performance identical, computed
//! from scratch and updated incrementally from the change set alike. If a later step ever made
//! the performance read the lines, these tests would fail and say so.

#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test helpers over their own small tables: a failure fails the test"
)]

mod common;

use common::{Extras, random};
use orchestra_core_model::{
    ChangeSet, Command, Document, Editor, MarkSpec, ObjectRef, OttavaKind, ScorePoint,
};
use orchestra_core_time::{Duration, Rational};
use orchestra_playback::{Performance, Unrolled};

/// `n/den` of a whole note.
fn d(n: i64, den: i64) -> Duration {
    Duration::from_rational(Rational::new(n, den).unwrap())
}

/// The performance of a document computed from scratch, with its unrolled path.
fn performed(doc: &Document) -> (Unrolled, Performance) {
    let path = Unrolled::new(doc).unwrap();
    let performance = Performance::new(doc, &path).unwrap();
    (path, performance)
}

/// The commands of one round on a score of `bars` bars: a line of each kind on the staff, one
/// after the other without overlapping (from the second beat of a bar to the third of the next),
/// then every line moved half a bar later and given the opposite direction, then every line
/// removed. Built from the document as it is when each is needed, because the IDs of the lines
/// are only known once they exist.
fn round(editor: &mut Editor, after: &mut impl FnMut(&Editor, &ChangeSet)) {
    let doc = editor.document();
    let staff = doc.tracks()[0].instrument().staves()[0].id();
    let bars = doc.bars().ids().to_vec();
    // One line per pair of bars, as many as the score holds, cycling through the six kinds.
    for (k, pair) in bars.as_chunks::<2>().0.iter().enumerate() {
        let command = Command::AddMark(MarkSpec::Ottava {
            staff,
            start: ScorePoint::new(pair[0], d(1, 4)),
            end: ScorePoint::new(pair[1], d(3, 4)),
            kind: OttavaKind::ALL[k % OttavaKind::ALL.len()],
        });
        let changes = editor.execute(&command).unwrap();
        after(editor, &changes);
    }
    let lines: Vec<_> = editor.document().tracks()[0]
        .instrument()
        .ottavas()
        .to_vec();
    for line in &lines {
        // The opposite direction: alta ↔ bassa, same number of octaves.
        let kind = OttavaKind::ALL
            .into_iter()
            .find(|k| k.octaves() == -line.kind().octaves())
            .unwrap();
        let command = Command::ChangeMark {
            mark: ObjectRef::Ottava(line.id()),
            to: MarkSpec::Ottava {
                staff,
                start: ScorePoint::new(line.start().bar, d(1, 2)),
                end: line.end(),
                kind,
            },
        };
        let changes = editor.execute(&command).unwrap();
        after(editor, &changes);
    }
    for line in &lines {
        let changes = editor
            .execute(&Command::RemoveMark(ObjectRef::Ottava(line.id())))
            .unwrap();
        after(editor, &changes);
    }
}

/// On random scores with every extra (ties, grace notes, articulations, offsets, dynamics,
/// hairpins, a repeat), every step of a round of ottava commands, and every undo and redo of
/// them, leaves the performance computed from scratch exactly as it was without lines.
#[test]
fn lines_never_change_the_performance() {
    for seed in 0_u8..24 {
        let bytes: Vec<u8> = (0..48)
            .map(|i| seed.wrapping_mul(37).wrapping_add(i))
            .collect();
        let doc = random(
            4 + usize::from(seed % 4),
            &bytes,
            Extras {
                any: true,
                dynamics: true,
            },
        );
        let (_, original) = performed(&doc);
        let mut editor = Editor::new(doc);
        let mut check = |editor: &Editor, _: &ChangeSet| {
            assert_eq!(performed(editor.document()).1, original, "seed {seed}");
        };
        round(&mut editor, &mut check);
        while let Some(changes) = editor.undo().unwrap() {
            check(&editor, &changes);
        }
        while let Some(changes) = editor.redo().unwrap() {
            check(&editor, &changes);
        }
    }
}

/// The incremental update from an ottava command's change set keeps the performance identical
/// to the original one too: playback has nothing to recompute for a line (the change set reports
/// no change of loudness, no cell, no form, no tempo).
#[test]
fn the_update_after_a_line_changes_nothing() {
    let doc = random(
        6,
        &[
            7, 3, 250, 18, 99, 42, 5, 160, 77, 31, 8, 200, 64, 12, 141, 90,
        ],
        Extras {
            any: true,
            dynamics: true,
        },
    );
    let (mut path, mut performance) = performed(&doc);
    let original = performance.clone();
    let mut editor = Editor::new(doc);
    let mut update = |editor: &Editor, changes: &ChangeSet| {
        assert_eq!(changes.dynamics_changed(), &[]);
        assert_eq!(changes.cells(), &[]);
        assert!(!changes.form_changed());
        assert!(changes.tempo_from().is_none());
        assert_ne!(changes.ottavas_changed(), &[]);
        let doc = editor.document();
        assert!(!path.update(doc, changes).unwrap(), "the path changed");
        performance.update(doc, &path, changes).unwrap();
        assert_eq!(performance, original);
    };
    round(&mut editor, &mut update);
}
