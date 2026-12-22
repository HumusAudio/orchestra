// SPDX-License-Identifier: GPL-3.0-or-later

//! # Note input in the main window (F2.22a2a, ADR-0066)
//!
//! The window's side of step input: the **mode** (on or off), the **caret** while it is on, the
//! **duration** of the next entry, and the keys that drive them. The model decides everything
//! musical (where the caret stops, which octave a letter means, which rests fill a bar:
//! `orchestra_core_model::step_input`); this module only turns keys into those calls and into
//! commands, and keeps the view and the screen reader in step.
//!
//! # The state (ADR-0066 SI1, owner's choices J2–J9 of F2.22a2)
//! - [`MainWindow::note_input`]: the caret, `Some` while note input is on. View state, like the
//!   selection: never in the document, never in the undo history, never saved (ADR-0026 §3).
//! - [`MainWindow::input_value`]: the duration of the next entry, a quarter note when the window
//!   opens (J9), kept while the window is open, also across leaving and entering note input.
//!
//! # The keys (SI4)
//! | Key | Off | On |
//! |---|---|---|
//! | N | note input on, the caret at the selection | note input off |
//! | 1–9, . | disabled | the duration; the dot toggles (a digit removes it, as in MuseScore) |
//! | A–G, 0 | disabled | a note or a rest of the duration at the caret, then the caret after it |
//! | ← → | the selection by an event | the caret by a stop, the event there selected |
//! | Escape | clears the selection | note input off, the selection kept (J3) |
//! | Shift+A–G, Alt+2–9 | disabled | a note or an interval above the selected chord, the added note selected (F2.22a2b, K3–K4) |
//! | ↑ ↓, Primary+↑ ↓ | the selected notes a semitone, an octave (K1); without notes ↑ ↓ scroll | the same |
//! | Primary+Z, Primary+Shift+Z | undo, redo (J6) | the same; the caret starts again if its place went |
//!
//! The durations, the dot, the letters and the rest are **disabled** while note input is off
//! (J2): their keys do nothing then, so a stray letter never writes a note. Every other move of
//! the selection while note input is on (a click, Primary+→, Shift+→…) moves the caret to the
//! selection's cursor (J5), as entering note input does.
//!
//! # One undo step per entry (SI7)
//! A letter or a rest is one [`Command::Overwrite`]: one transaction, one step of undo, whatever
//! rests and bars it writes. The entered event becomes the selection (SI4), so the screen reader
//! reads it (ADR-0065) and ↑/↓ will change it (F2.22a2b).
//!
//! # A refused entry
//! The model refuses an entry it cannot write (inside a tuplet, a bar repeat): nothing changes,
//! the caret stays. The program says nothing about it yet (no sound, no message): noted in
//! `ROADMAP.md` for the step that brings feedback for refusals.
//!
//! # Cost
//! A key costs its command (the benchmark `overwrite_note`: about 24 000 instructions per entry
//! on the reference scores) plus the view's incremental re-layout (ADR-0056 EG5) and the
//! recording of the systems in sight; the whole path, key to recorded frame, is measured by the
//! benchmark `note_entry` (`notation_view`).

use orchestra_core_model::Command;
use orchestra_core_model::{
    BaseValue, Caret, ChangeSet, CommandError, EventChange, EventId, Move, NewBody, NewEvent,
    NoteValue, Pitch, PitchShift, RestValue, Selected, Step, interval_above, note_above,
};
use orchestra_core_time::BarIndex;
use orchestra_invariant::ok_or_bug;
use orchestra_ui::{ActionId, ActionState, DisplayList};

use super::MainWindow;
use crate::actions::ActionIds;
use crate::notation::ScoreClick;
use crate::notation::reading::{self, InputNews};

/// The duration of the next entry (ADR-0066 SI4): a base value and whether it is dotted. The
/// keys reach the sixty-fourth to the longa and one dot (MuseScore's palette; a second dot comes
/// with the toolbar of F2.24).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct InputValue {
    /// The undotted value.
    base: BaseValue,
    /// One dot.
    dotted: bool,
}

impl InputValue {
    /// The duration a window starts with: a quarter note (choice J9), as MuseScore and Dorico.
    pub(super) const START: Self = Self {
        base: BaseValue::Quarter,
        dotted: false,
    };

    /// The note value. A dotted longa or sixty-fourth is as valid as any (`NoteValue::new`
    /// refuses only more dots than `MAX_DOTS`), so the plain value is only a formal fallback.
    pub(super) fn value(self) -> NoteValue {
        NoteValue::new(self.base, u8::from(self.dotted))
            .unwrap_or_else(|_| NoteValue::plain(self.base))
    }
}

/// One step of note input, asked by an action of the notation view (or Undo and Redo).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InputStep {
    /// N: note input on or off.
    Toggle,
    /// A digit: the duration of the next entries.
    Duration(BaseValue),
    /// The full stop: the dot on or off.
    Dot,
    /// A letter: a note of that step at the caret.
    Note(Step),
    /// 0: a rest at the caret.
    Rest,
    /// Shift+letter (F2.22a2b): a note of that step above the selected chord.
    AddNote(Step),
    /// Alt+digit (F2.22a2b): the interval of that number (2 = a second … 9 = a ninth) above the
    /// selected chord's highest note.
    Interval(u8),
    /// ↑, ↓, Primary+↑, Primary+↓ (F2.22a2b): the selected notes a semitone or an octave.
    Shift(PitchShift),
    /// *Undo* (Primary+Z).
    Undo,
    /// *Redo* (Primary+Shift+Z; Ctrl+Y on Windows too).
    Redo,
}

/// What the score asked in one batch of messages, kept **in the order it came**: a fast typist's
/// "C, →, D" must enter C, move, then enter D, whatever batch the keys arrive in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ScoreInput {
    /// A click on the score or on nothing.
    Click(ScoreClick),
    /// A move of the selection from the keyboard (or of the caret, in note input).
    Move(Move),
    /// Escape in the view.
    Escape,
    /// A step of note input, or Undo and Redo.
    Input(InputStep),
}

/// The step of note input the action `id` asks for, if it is one (F2.22a2a). O(1) per action of
/// the list (38 comparisons at most).
pub(super) fn input_step(ids: &ActionIds, id: ActionId) -> Option<InputStep> {
    let durations = [
        (ids.duration_64th, BaseValue::SixtyFourth),
        (ids.duration_32nd, BaseValue::ThirtySecond),
        (ids.duration_16th, BaseValue::Sixteenth),
        (ids.duration_eighth, BaseValue::Eighth),
        (ids.duration_quarter, BaseValue::Quarter),
        (ids.duration_half, BaseValue::Half),
        (ids.duration_whole, BaseValue::Whole),
        (ids.duration_breve, BaseValue::Breve),
        (ids.duration_longa, BaseValue::Longa),
    ];
    let letters = [
        (ids.enter_a, Step::A),
        (ids.enter_b, Step::B),
        (ids.enter_c, Step::C),
        (ids.enter_d, Step::D),
        (ids.enter_e, Step::E),
        (ids.enter_f, Step::F),
        (ids.enter_g, Step::G),
    ];
    let added = [
        (ids.add_a, Step::A),
        (ids.add_b, Step::B),
        (ids.add_c, Step::C),
        (ids.add_d, Step::D),
        (ids.add_e, Step::E),
        (ids.add_f, Step::F),
        (ids.add_g, Step::G),
    ];
    let intervals = [
        (ids.interval_2, 2),
        (ids.interval_3, 3),
        (ids.interval_4, 4),
        (ids.interval_5, 5),
        (ids.interval_6, 6),
        (ids.interval_7, 7),
        (ids.interval_8, 8),
        (ids.interval_9, 9),
    ];
    if let Some(&(_, step)) = added.iter().find(|(a, _)| *a == id) {
        return Some(InputStep::AddNote(step));
    }
    if let Some(&(_, number)) = intervals.iter().find(|(i, _)| *i == id) {
        return Some(InputStep::Interval(number));
    }
    if id == ids.octave_up {
        return Some(InputStep::Shift(PitchShift::OctaveUp));
    }
    if id == ids.octave_down {
        return Some(InputStep::Shift(PitchShift::OctaveDown));
    }
    if id == ids.note_input {
        Some(InputStep::Toggle)
    } else if id == ids.dot {
        Some(InputStep::Dot)
    } else if id == ids.enter_rest {
        Some(InputStep::Rest)
    } else if id == ids.undo {
        Some(InputStep::Undo)
    } else if id == ids.redo {
        Some(InputStep::Redo)
    } else if let Some(&(_, base)) = durations.iter().find(|(d, _)| *d == id) {
        Some(InputStep::Duration(base))
    } else {
        letters
            .iter()
            .find(|(l, _)| *l == id)
            .map(|&(_, step)| InputStep::Note(step))
    }
}

impl MainWindow {
    /// The note-input caret (F2.22a2a, ADR-0066 SI1): `Some` while note input is on.
    #[must_use]
    pub const fn note_input(&self) -> Option<&Caret> {
        self.caret.as_ref()
    }

    /// The duration of the next entry (choice J9): a quarter note when the window opens.
    #[must_use]
    pub fn input_value(&self) -> NoteValue {
        self.input_value.value()
    }

    /// Acts on what the score asked in one batch, in order (see [`ScoreInput`]), then says the
    /// selection again when the score took the focus from the keyboard and nothing in the batch
    /// said anything (F2.21c2b2a, ADR-0065 RD2). Each click, move and step of note input says its
    /// own news ([`crate::NotationView::show_selection`], [`reading::note_input`]).
    ///
    /// # Why the repeat is skipped after anything else
    /// A click gives the focus without showing it, and says its new selection itself. A move in
    /// the same batch (the focus arrived, then an arrow, before the window drained its queue) has
    /// just said the new sentence too: saying it "again" on top would send it through the "same
    /// text twice" path (an update without a name, then the sentence), one frame late for
    /// nothing.
    pub(super) fn score_inputs(
        &mut self,
        inputs: Vec<ScoreInput>,
        score_focused: bool,
        list: &mut DisplayList,
    ) {
        let said = !inputs.is_empty();
        for input in inputs {
            match input {
                ScoreInput::Click(click) => {
                    self.score_click(click);
                    self.caret_to_selection();
                }
                ScoreInput::Move(step) => self.move_in_input(step),
                ScoreInput::Escape => self.escape(),
                ScoreInput::Input(step) => self.input(step, list),
            }
        }
        if score_focused
            && !said
            && self.ui.focus_visible()
            && let Some(notation) = self.notation.as_mut()
        {
            notation.announce_again(&mut self.ui);
        }
    }

    /// A move from the keyboard: in note input ← and → move the caret by a stop (ADR-0066 SI1)
    /// and select the event that starts there, or nothing at a gap or at the end (choice J4); any
    /// other move, and every move outside note input, moves the selection (ADR-0064), and the
    /// caret follows it (J5).
    fn move_in_input(&mut self, step: Move) {
        let direction = match step {
            Move::Event(direction) if self.caret.is_some() => direction,
            _ => {
                self.score_move(step);
                self.caret_to_selection();
                return;
            }
        };
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(moved) = self.caret.and_then(|c| c.step(document, direction)) else {
            // Past the first or the last stop: nothing moves (as the selection at the score's
            // ends, ADR-0064 KS2).
            return;
        };
        self.caret = Some(moved);
        match moved.event(document) {
            Some(event) => self.selection.select_only(Selected::Event(event)),
            None => self.selection.clear(),
        }
        self.show_selection_now();
        self.show_input();
    }

    /// Escape in the view (choice J3): note input off, the selection kept; out of note input, the
    /// selection cleared (ADR-0063 SL2).
    fn escape(&mut self) {
        if self.caret.is_some() {
            self.set_note_input(false);
        } else {
            self.score_click(ScoreClick {
                hit: None,
                toggle: false,
                extend: false,
            });
        }
    }

    /// Runs one step of note input (see the module documentation). Nothing without a project.
    pub(super) fn input(&mut self, step: InputStep, list: &mut DisplayList) {
        match step {
            InputStep::Toggle => self.set_note_input(self.caret.is_none()),
            InputStep::Duration(base) => {
                // A new duration drops the dot, as in MuseScore: "dotted quarter" is 5 then the
                // full stop.
                self.input_value = InputValue {
                    base,
                    dotted: false,
                };
                self.say_duration();
            }
            InputStep::Dot => {
                self.input_value.dotted = !self.input_value.dotted;
                self.say_duration();
            }
            InputStep::Note(letter) => {
                self.enter(
                    |document, caret, value| {
                        let pitch = caret.letter(document, letter).ok()?;
                        Some(NewBody::Chord {
                            value,
                            pitches: vec![pitch],
                            grace: None,
                        })
                    },
                    list,
                );
            }
            InputStep::Rest => {
                self.enter(
                    |_, _, value| Some(NewBody::Rest(RestValue::Value(value))),
                    list,
                );
            }
            InputStep::AddNote(step) => {
                self.add_to_chord(
                    |document, event| note_above(document, event, step).ok(),
                    list,
                );
            }
            InputStep::Interval(number) => {
                self.add_to_chord(
                    |document, event| interval_above(document, event, number).ok(),
                    list,
                );
            }
            InputStep::Shift(shift) => self.shift_pitch(shift, list),
            InputStep::Undo => self.undo_or_redo(true, list),
            InputStep::Redo => self.undo_or_redo(false, list),
        }
    }

    /// Switches note input on (the caret at the selection's cursor, ADR-0066 SI1) or off, says so
    /// (choice J8), and enables or disables its actions (J2). Switching on does nothing without a
    /// project or a document without voices (no caret can be placed).
    fn set_note_input(&mut self, on: bool) {
        if on == self.caret.is_some() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        if on {
            let in_sight = self
                .notation
                .as_ref()
                .and_then(|n| n.first_bar_in_sight(&self.ui))
                .and_then(|bar| u32::try_from(bar).ok())
                .map(BarIndex::new);
            let Some(caret) = Caret::start(document, &self.selection, in_sight) else {
                return;
            };
            self.caret = Some(caret);
        } else {
            self.caret = None;
        }
        let news = if on { InputNews::On } else { InputNews::Off };
        self.say_input(news);
        self.show_input();
        self.sync_edit_actions();
    }

    /// Enters at the caret the event `body` builds from the document, the caret and the
    /// duration, as one [`Command::Overwrite`] (one undo step, ADR-0066 SI7); then the caret
    /// after it and the event selected (SI4). `body` answers `None` when the entry cannot be
    /// built (a letter whose octave leaves the range): nothing happens, as for a refusal.
    fn enter(
        &mut self,
        body: impl FnOnce(&orchestra_core_model::Document, &Caret, NoteValue) -> Option<NewBody>,
        list: &mut DisplayList,
    ) {
        let (Some(caret), Some(flow)) = (self.caret, self.flow.as_ref()) else {
            return;
        };
        let value = self.input_value.value();
        let Some(body) = body(flow.project().editor().document(), &caret, value) else {
            return;
        };
        let command = Command::Overwrite(NewEvent {
            at: caret.placement(),
            body,
        });
        // A refusal changes nothing (see the module documentation).
        if self.run_edit(&command, list).is_err() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        // The caret the entry started from names the entered event in the new document (also
        // after bars were added at the end of the score: `Caret::event`).
        if let Some(event) = caret.event(document) {
            self.selection.select_only(Selected::Event(event));
        }
        self.caret = Some(caret.after(document, value).unwrap_or(caret));
        self.show_selection_now();
        self.show_input();
    }

    /// Adds to the selected chord the note `pitch` names from the document and the chord's event
    /// (Shift+letter, Alt+digit; ADR-0066 SI4, precisions K3–K4): one
    /// [`EventChange::AddNote`], one undo step; then the added note alone is selected, so ↑ and ↓
    /// move it and the screen reader reads it ("E5, note 2 of 2"). The chord is the selection's
    /// cursor: its last object, a chord or a note of one. With a rest, nothing or another object
    /// selected, or a pitch out of range, nothing happens. The caret does not move: the chord
    /// already ends where it stands.
    fn add_to_chord(
        &mut self,
        pitch: impl FnOnce(&orchestra_core_model::Document, EventId) -> Option<Pitch>,
        list: &mut DisplayList,
    ) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let event = match self.selection.objects().last() {
            Some(Selected::Event(id)) => *id,
            Some(Selected::Note(id)) => match document.note(*id) {
                Some((event, _)) => event.event().id(),
                None => return,
            },
            _ => return,
        };
        let Some(pitch) = pitch(document, event) else {
            return;
        };
        let command = Command::ChangeEvent {
            event,
            change: EventChange::AddNote(pitch),
        };
        if self.run_edit(&command, list).is_err() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        // The added note: the chord's note of that pitch (a chord holds a pitch once).
        let added = document
            .event(event)
            .and_then(|e| e.event().chord())
            .and_then(|chord| chord.notes().find(|n| n.pitch() == pitch))
            .map(orchestra_core_model::Note::id);
        if let Some(note) = added {
            self.selection.select_only(Selected::Note(note));
            self.show_selection_now();
        }
        self.show_input();
    }

    /// Moves the selected notes by `shift` (↑, ↓, Primary+↑, Primary+↓; ADR-0066 SI4, SI6,
    /// precisions K1–K2): every note the selection names ([`orchestra_core_model::Selection::notes`]: notes, chords, a
    /// range's chords), in or out of note input, as one [`Command::ShiftPitch`] (one undo step).
    /// The selection keeps the same notes, and is read again with their new pitches (K5, done by
    /// `follow_edit`). Nothing without notes; a refusal (a pitch out of range) changes nothing.
    pub(super) fn shift_pitch(&mut self, shift: PitchShift, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let notes = self.selection.notes(flow.project().editor().document());
        if notes.is_empty() {
            return;
        }
        let _ = self.run_edit(&Command::ShiftPitch { notes, shift }, list);
        // The caret's drawing may lean on the moved noteheads: shown again.
        self.show_input();
    }

    /// Undoes (`undo`) or redoes the last step of the editor (choice J6) and makes everything
    /// follow, as after any edit; a caret whose place went (an undo removed its bar) starts again
    /// at the selection. Nothing when there is nothing to undo or redo.
    fn undo_or_redo(&mut self, undo: bool, list: &mut DisplayList) {
        let Some(flow) = self.flow.as_mut() else {
            return;
        };
        let editor = flow.project_mut().editor_mut();
        let result = if undo { editor.undo() } else { editor.redo() };
        // A refusal of the history (an open transaction: never from the interface) and nothing
        // to undo both leave everything as it was.
        let Ok(Some(change)) = result else {
            return;
        };
        self.follow_edit(&change, list);
        if let (Some(caret), Some(flow)) = (self.caret, self.flow.as_ref())
            && !caret.is_valid(flow.project().editor().document())
        {
            self.caret = None;
            self.caret = Caret::start(flow.project().editor().document(), &self.selection, None);
        }
        self.show_input();
    }

    /// Runs `command` through the editor and makes the window follow it (see
    /// [`MainWindow::execute`], which answers the systems placed again instead).
    ///
    /// # Errors
    /// The editor's refusal; nothing changed then.
    pub(super) fn run_edit(
        &mut self,
        command: &Command,
        list: &mut DisplayList,
    ) -> Result<Option<usize>, CommandError> {
        let Some(flow) = self.flow.as_mut() else {
            return Ok(None);
        };
        let change = flow.project_mut().editor_mut().execute(command)?;
        Ok(Some(self.follow_edit(&change, list)))
    }

    /// What every change of the document is followed by (an edit, an undo, a redo): the
    /// selection pruned of what went (ADR-0063 SL3), the view's incremental re-layout (ADR-0061
    /// NV1), the selection shown again, the title (unsaved changes) and the states of Undo and
    /// Redo. Answers how many systems the view placed again.
    pub(super) fn follow_edit(&mut self, change: &ChangeSet, list: &mut DisplayList) -> usize {
        let mut placed = 0;
        if let Some(flow) = self.flow.as_ref() {
            let document = flow.project().editor().document();
            let _ = self.selection.prune(document, change);
            if let Some(notation) = self.notation.as_mut() {
                placed = notation.apply(
                    &mut self.ui,
                    list,
                    document,
                    change,
                    self.localizer.as_deref(),
                );
                // Shown again even when nothing was pruned: an edited chord may have other notes.
                let changed = notation.show_selection(
                    &mut self.ui,
                    document,
                    &self.selection,
                    self.localizer.as_deref(),
                );
                // The same objects selected, but the edit may have changed them (↑ moved a note):
                // the screen reader hears them again (precision K5 of F2.22a2b).
                if !changed {
                    notation.read_selection(
                        &mut self.ui,
                        document,
                        &self.selection,
                        self.localizer.as_deref(),
                    );
                }
            }
        }
        self.refresh_title();
        self.sync_edit_actions();
        placed
    }

    /// Moves the caret to the selection's cursor while note input is on (choice J5): after a
    /// click or a move of the selection. An empty selection keeps the caret where it was.
    fn caret_to_selection(&mut self) {
        if self.caret.is_none() || self.selection.is_empty() {
            return;
        }
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        if let Some(caret) = Caret::start(flow.project().editor().document(), &self.selection, None)
        {
            self.caret = Some(caret);
            self.show_input();
        }
    }

    /// Shows the selection as it is now (after note input changed it): drawn, and read.
    fn show_selection_now(&mut self) {
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            let _ = notation.show_selection(
                &mut self.ui,
                flow.project().editor().document(),
                &self.selection,
                self.localizer.as_deref(),
            );
        }
    }

    /// Shows the caret as it is now, or none (ADR-0066 SI7), and keeps its bar in sight.
    pub(super) fn show_input(&mut self) {
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            let _ = notation.show_caret(
                &mut self.ui,
                flow.project().editor().document(),
                self.caret.as_ref(),
                self.input_value.value(),
            );
        }
    }

    /// Says the new duration (choice J8) while note input is on, and draws it on the caret. Out
    /// of note input the digits and the dot are disabled, so this is never reached then.
    fn say_duration(&mut self) {
        self.say_input(InputNews::Duration);
        self.show_input();
    }

    /// Gives the screen reader what changed in note input (choice J8).
    fn say_input(&mut self, news: InputNews) {
        if let (Some(flow), Some(notation), Some(localizer)) = (
            self.flow.as_ref(),
            self.notation.as_mut(),
            self.localizer.as_deref(),
        ) {
            let text = reading::note_input(
                flow.project().editor().document(),
                news,
                self.input_value.value(),
                localizer,
            );
            notation.announce(&mut self.ui, text);
        }
    }

    /// Sets the states of the actions that depend on the document and on note input (choices J2
    /// and J6): N checked while note input is on; the durations, the dot, the letters and the
    /// rest enabled only then; Undo and Redo enabled when the editor has a step to undo or redo.
    /// The registry marks what changed, and the menus (the macOS bar) follow at the next update.
    /// O(actions of note input).
    pub(super) fn sync_edit_actions(&mut self) {
        let Some(ids) = self.actions else {
            return;
        };
        let on = self.caret.is_some();
        let (undo, redo) = self.flow.as_ref().map_or((false, false), |flow| {
            let editor = flow.project().editor();
            (editor.undo_steps() > 0, editor.redo_steps() > 0)
        });
        let Some(registry) = self.ui.actions_mut() else {
            return;
        };
        let input = [
            ids.duration_64th,
            ids.duration_32nd,
            ids.duration_16th,
            ids.duration_eighth,
            ids.duration_quarter,
            ids.duration_half,
            ids.duration_whole,
            ids.duration_breve,
            ids.duration_longa,
            ids.dot,
            ids.enter_a,
            ids.enter_b,
            ids.enter_c,
            ids.enter_d,
            ids.enter_e,
            ids.enter_f,
            ids.enter_g,
            ids.enter_rest,
            ids.add_a,
            ids.add_b,
            ids.add_c,
            ids.add_d,
            ids.add_e,
            ids.add_f,
            ids.add_g,
            ids.interval_2,
            ids.interval_3,
            ids.interval_4,
            ids.interval_5,
            ids.interval_6,
            ids.interval_7,
            ids.interval_8,
            ids.interval_9,
        ];
        let state = |enabled: bool| ActionState {
            enabled,
            checked: None,
        };
        let toggle = ActionState {
            enabled: true,
            checked: Some(on),
        };
        let changes = input.iter().map(|&id| (id, state(on))).chain([
            (ids.note_input, toggle),
            (ids.undo, state(undo)),
            (ids.redo, state(redo)),
        ]);
        for (id, new) in changes {
            // The IDs are the registry's own (built with it): an unknown one is a bug.
            let _ = ok_or_bug(registry.set_state(id, new));
        }
    }
}
