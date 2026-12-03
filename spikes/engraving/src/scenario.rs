// SPDX-License-Identifier: GPL-3.0-or-later

//! The edits measured by the prototype (`ANALYSIS.md` §12), shared by the oracle tests, the
//! measuring program and the Gungraun benchmarks. Every edit goes through the real `Editor`, so
//! the `ChangeSet` the engraver receives is the real one.

use orchestra_core_model::{
    Alteration, Clef, ClefSign, Command, Document, Editor, EventChange, MarkSpec, Pitch,
    ScorePoint, Step,
};
use orchestra_core_time::BarIndex;
use orchestra_test_scores::{Instruments, Size, plain};

/// The plain reference score (ADR-0031): 100 bars × 10 staves, or 1 000 bars × 30 staves.
pub fn score(heavy: bool) -> Document {
    plain(
        if heavy { Size::Heavy } else { Size::Normal },
        Instruments::Plain,
    )
}

/// The middle bar of the document.
pub fn middle(doc: &Document) -> u32 {
    (doc.bars().len() / 2) as u32
}

/// The edit of one note: the first note of the first chord of the middle staff's first voice in
/// bar `bar`, moved to an F sharp in octave 5 (a new accidental, a new stem, maybe a ledger
/// line). Returns `None` if that voice has no chord there.
pub fn note_edit(doc: &Document, bar: u32) -> Option<Command> {
    let tracks = doc.tracks();
    let track = &tracks[tracks.len() / 2];
    let voice = &track.instrument().voices()[0];
    let placed = voice
        .events_at(BarIndex::new(bar))
        .iter()
        .find(|p| p.event().chord().is_some())?;
    let chord = placed.event().chord()?;
    let note = chord.notes().next()?;
    let target = Pitch::new(Step::F, Alteration::chromatic(1).ok()?, 5);
    let pitch = if note.pitch() == target {
        Pitch::new(Step::G, Alteration::chromatic(-1).ok()?, 4)
    } else {
        target
    };
    Some(Command::ChangeEvent {
        event: placed.event().id(),
        change: EventChange::Pitch {
            note: note.id(),
            pitch,
        },
    })
}

/// A clef change at the start of bar `bar` on the middle track's first staff.
pub fn clef_edit(doc: &Document, bar: u32, sign: ClefSign) -> Command {
    let tracks = doc.tracks();
    let staff = tracks[tracks.len() / 2].instrument().staves()[0].id();
    let line = match sign {
        ClefSign::F => 4,
        ClefSign::C => 3,
        _ => 2,
    };
    Command::AddMark(MarkSpec::Clef {
        staff,
        at: ScorePoint::start_of(doc.bars().id_at(BarIndex::new(bar)).expect("bar")),
        clef: Clef::new(sign, line, 0).expect("valid clef"),
    })
}

/// One empty bar inserted before bar `at`.
pub fn insert_bar(at: u32) -> Command {
    Command::InsertBars {
        at: BarIndex::new(at),
        count: 1,
    }
}

/// An editor over the score, with a clef change already at `bar` (setup of the early-cutoff
/// measurement: a clef change before it must stop there).
pub fn editor_with_clef_at(heavy: bool, bar: u32) -> Editor {
    let mut editor = Editor::new(score(heavy));
    let command = clef_edit(editor.document(), bar, ClefSign::C);
    editor.execute(&command).expect("clef change accepted");
    editor
}
