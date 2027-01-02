// SPDX-License-Identifier: GPL-3.0-or-later

//! # Cut, copy, paste and repeat in the score (F2C.01b, ADR-0070)
//!
//! The window's side of copying music. What is copied, what a paste overwrites and where the pasted
//! music ends are the model's ([`Fragment`], [`Command::Paste`], [`PastePlace`]); this module turns
//! the four commands into those calls, keeps what was copied, and tells the user what happened.
//!
//! # The commands
//! | Command | Key | What it does |
//! |---|---|---|
//! | *Cut* | Primary+X | copies, then does what Delete does to the same music (CP9) |
//! | *Copy* | Primary+C | keeps a [`Fragment`] of the selection; the document does not change |
//! | *Paste* | Primary+V | at the note-input caret, or at the start of the selection (AO1) |
//! | *Repeat selection* | R | the selection pasted right after itself (AO4) |
//!
//! Cut, Copy and Paste are also the commands of the text fields: while a field has the focus they are
//! its own (ADR-0048 AM13), and its text and the copied music do not mix.
//!
//! # Where the music is kept
//! In the window, in memory, until F2C.01c brings the system's clipboard. A fragment names no object of
//! the document it came from, so it stays good after any edit and in another project opened in the
//! same window (AO9).
//!
//! # What the user is told (AO6–AO8)
//! The screen reader says what was copied, cut or pasted, with its size. On the screen that is seen,
//! so only what cannot be seen is written at the bottom of the score: why a command was refused, and
//! how many signs a paste left out.
//!
//! # Cost
//! Copying is O(events and signs of the selection). Pasting is one command and the view's incremental
//! re-layout, measured by the benchmarks `paste_step` and `repeat_selection_step` (`notation_view`).

use std::sync::Arc;

use orchestra_core_model::{Command, Document, Fragment, PastePlace, Selected, Selection};
use orchestra_ui::DisplayList;

use super::MainWindow;
use crate::notation::reading::{self, CopyNews};

impl MainWindow {
    /// The music copied last, if any (ADR-0070 CP10).
    #[must_use]
    pub fn copied_music(&self) -> Option<&Fragment> {
        self.copied.as_deref()
    }

    /// The window's document, if a project is open. O(1).
    fn score(&self) -> Option<&Document> {
        self.flow
            .as_ref()
            .map(|flow| flow.project().editor().document())
    }

    /// The selection copied into a fragment; a refusal is told ([`MainWindow::say_refusal`]) and
    /// answers `None`. O(events and signs of the selection).
    fn fragment_of_selection(&mut self) -> Option<Fragment> {
        match Fragment::copy(self.score()?, &self.selection) {
            Ok(fragment) => Some(fragment),
            Err(error) => {
                self.say_refusal(&error.into());
                None
            }
        }
    }

    /// Keeps the selection as the copied music and answers it. What was copied before stays when this
    /// is refused.
    fn keep_copy(&mut self) -> Option<Arc<Fragment>> {
        let fragment = Arc::new(self.fragment_of_selection()?);
        self.copied = Some(Arc::clone(&fragment));
        // *Paste* may have been waiting for something to paste.
        self.sync_edit_actions();
        Some(fragment)
    }

    /// *Copy*.
    pub(super) fn copy_music(&mut self) {
        if let Some(fragment) = self.keep_copy() {
            self.say(|localizer| reading::copied(CopyNews::Copied, &fragment, 0, localizer));
        }
    }

    /// *Cut* (CP9): a copy, then Delete on what was copied. Refused as a copy, it deletes nothing. Other
    /// objects selected with the notes are not in the copy, so they are not deleted: they leave the
    /// selection.
    pub(super) fn cut_music(&mut self, list: &mut DisplayList) {
        let Some(fragment) = self.keep_copy() else {
            return;
        };
        if self.selection.range().is_none() {
            let music: Vec<Selected> = self
                .selection
                .objects()
                .iter()
                .copied()
                .filter(|object| matches!(object, Selected::Event(_) | Selected::Note(_)))
                .collect();
            self.selection = Selection::Objects(music);
        }
        // A refusal is told by Delete itself; the music stays copied.
        if self.delete(list) {
            self.say(|localizer| reading::copied(CopyNews::Cut, &fragment, 0, localizer));
        }
    }

    /// *Paste* (CP2, AO1): at the caret in note input, in the voice chosen even if the staff does not
    /// have it yet; otherwise at the start of the selection. With neither, the user is told to select
    /// a place first.
    pub(super) fn paste_music(&mut self, list: &mut DisplayList) {
        let (Some(fragment), Some(document)) = (self.copied.clone(), self.score()) else {
            return;
        };
        let place = match self.caret.as_ref() {
            Some(caret) => {
                PastePlace::at_caret(document, caret).map(|at| match self.pending_voice {
                    Some(voice) => voice.place(at),
                    None => at,
                })
            }
            None => PastePlace::at_selection(document, &self.selection),
        };
        match place {
            Some(at) => self.paste_at(at, &fragment, list),
            None => self.say_and_show(reading::no_place_to_paste),
        }
    }

    /// *Repeat selection* (CP10, AO4): the selection copied and pasted right after itself, without
    /// touching what *Copy* kept. The copy becomes the selection, so the command can be given again.
    pub(super) fn repeat_selection(&mut self, list: &mut DisplayList) {
        let Some(fragment) = self.fragment_of_selection() else {
            return;
        };
        let after = self.score().and_then(|document| {
            PastePlace::at_selection(document, &self.selection)?
                .after(document, &fragment)
                .ok()
        });
        if let Some(at) = after {
            self.paste_at(at, &Arc::new(fragment), list);
        }
    }

    /// Pastes `fragment` at `at` as one [`Command::Paste`] (one undo step); then the pasted music is
    /// selected (AO3) and, in note input, the caret stands after it. The screen reader says what was
    /// pasted; the signs left out are written at the bottom of the score too (AO7).
    fn paste_at(&mut self, at: PastePlace, fragment: &Arc<Fragment>, list: &mut DisplayList) {
        let command = Command::Paste {
            at,
            fragment: Arc::clone(fragment),
        };
        let Some(flow) = self.flow.as_mut() else {
            return;
        };
        let change = match flow.project_mut().editor_mut().execute(&command) {
            Ok(change) => change,
            Err(error) => {
                self.say_refusal(&error);
                return;
            }
        };
        let left = fragment.left_out(&change);
        // Selected before the view follows, so that it shows (and reads) the new selection once.
        if let Some(document) = self.score() {
            let pasted = at.pasted(document, fragment);
            let after = at
                .after(document, fragment)
                .ok()
                .and_then(|end| end.caret(document));
            if let Some(pasted) = pasted {
                self.selection = pasted;
            }
            if self.caret.is_some() {
                self.caret = after.or(self.caret);
                // The voice still to create exists now, or the music went to another one.
                self.pending_voice = None;
            }
        }
        self.follow_edit(&change, list);
        self.show_input();
        // Last: showing the selection or the caret takes an older message away.
        if left > 0 {
            self.say_and_show(|localizer| reading::signs_left_out(left, localizer));
        }
        self.say(|localizer| reading::copied(CopyNews::Pasted, fragment, left, localizer));
    }
}
