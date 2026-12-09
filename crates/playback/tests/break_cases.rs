// SPDX-License-Identifier: GPL-3.0-or-later

//! Forced breaks change no sound (ADR-0059, decision B9; SCALETTA F2.20a3b).
//!
//! A forced system or page break is an **engraving choice** (ADR-0056 EG11): it says where a new
//! line of music starts on paper, never what is played. These tests hold playback to it: on
//! random scores with every extra, setting system and page breaks before every bar, changing
//! their kind and removing them leaves the performance identical, computed from scratch and
//! updated incrementally from the change set alike. If a later step ever made the performance or
//! the unrolled path read the breaks, these tests would fail and say so.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers over their own small tables: a failure fails the test"
)]

mod common;

use common::{Extras, random};
use orchestra_core_model::{BreakKind, ChangeSet, Command, Document, Editor};
use orchestra_playback::{Performance, Unrolled};

/// The performance of a document computed from scratch, with its unrolled path.
fn performed(doc: &Document) -> (Unrolled, Performance) {
    let path = Unrolled::new(doc).unwrap();
    let performance = Performance::new(doc, &path).unwrap();
    (path, performance)
}

/// The commands of one round: a system break before every bar but the first, then every other
/// one turned into a page break, then every break removed. `after` sees each change set.
fn round(editor: &mut Editor, after: &mut impl FnMut(&Editor, &ChangeSet)) {
    let bars = editor.document().bars().ids().to_vec();
    let rest = bars.get(1..).unwrap_or_default();
    for (kind, step) in [
        (Some(BreakKind::System), 1),
        (Some(BreakKind::Page), 2),
        (None, 1),
    ] {
        for &bar in rest.iter().step_by(step) {
            let changes = editor.execute(&Command::SetBreak { bar, kind }).unwrap();
            after(editor, &changes);
        }
    }
}

/// On random scores with every extra (ties, grace notes, articulations, offsets, dynamics,
/// hairpins, a repeat), every step of a round of break commands, and every undo and redo of
/// them, leaves the performance computed from scratch exactly as it was without breaks.
#[test]
fn breaks_never_change_the_performance() {
    for seed in 0_u8..16 {
        let bytes: Vec<u8> = (0..48)
            .map(|i| seed.wrapping_mul(53).wrapping_add(i))
            .collect();
        let doc = random(
            3 + usize::from(seed % 4),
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

/// The incremental update from a break's change set keeps the path and the performance as they
/// were: the change set reports the break's bar and nothing playback reads (no loudness, no
/// cell, no form, no tempo, no meter).
#[test]
fn the_update_after_a_break_changes_nothing() {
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
        assert!(changes.meter_from().is_none());
        assert_ne!(changes.breaks_changed(), &[]);
        let doc = editor.document();
        assert!(!path.update(doc, changes).unwrap(), "the path changed");
        performance.update(doc, &path, changes).unwrap();
        assert_eq!(performance, original);
    };
    round(&mut editor, &mut update);
}
