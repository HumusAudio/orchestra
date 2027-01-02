// SPDX-License-Identifier: GPL-3.0-or-later

//! # Cut, copy, paste and repeat in the score (F2C.01b, F2C.01c, ADR-0070)
//!
//! The window's side of copying music. What is copied, what a paste overwrites and where the pasted
//! music ends are the model's ([`Fragment`], [`Command::Paste`], [`PastePlace`]); this module turns
//! the four commands into those calls, puts the music on the clipboard and takes it from there, and tells
//! the user what happened.
//!
//! # The commands
//! | Command | Key | What it does |
//! |---|---|---|
//! | *Cut* | Primary+X | copies, then does what Delete does to the same music (CP9) |
//! | *Copy* | Primary+C | puts the selection's music on the clipboard; the document does not change |
//! | *Paste* | Primary+V | at the note-input caret, or at the start of the selection (AO1) |
//! | *Repeat selection* | R | the selection pasted right after itself (AO4) |
//!
//! Cut, Copy and Paste are also the commands of the text fields: while a field has the focus they are
//! its own (ADR-0048 AM13). The clipboard is the same one, but a field does not paste music
//! ([`Ui::set_not_words`](orchestra_ui::Ui::set_not_words), AP6) and the score does not paste words.
//!
//! # Where the music is kept
//! On the system's clipboard **only** (CP11, AP1), as the text of [`orchestra_io::music_text`]: another
//! window of Orchestra pastes it, and there is no second copy here that could disagree with it. Without
//! a system clipboard the interface's own, in memory, takes its place. A fragment names no object of the
//! document it came from, so it can be pasted after any edit and in any project.
//!
//! The clipboard is read only when the user pastes: reading can wait for the program that owns it. So
//! *Paste* is enabled whenever there is a staff, and says why when there is nothing to paste (AP2).
//!
//! # What the user is told (AO6–AO8)
//! The screen reader says what was copied, cut or pasted, with its size. On the screen that is seen,
//! so only what cannot be seen is written at the bottom of the score: why a command was refused, and
//! how many signs a paste left out.
//!
//! # Cost
//! Copying and reading back are O(events and signs of the selection) (benchmarks `music_to_text` and
//! `music_from_text` of `orchestra-io`). Pasting is one command and the view's incremental re-layout,
//! measured by the benchmarks `paste_step` and `repeat_selection_step` (`notation_view`).

use std::sync::Arc;

use orchestra_core_model::{Command, Document, Fragment, PastePlace, Selected, Selection};
use orchestra_io::music_text::{self, MusicTextError};
use orchestra_ui::{ClipboardError, DisplayList};

use super::MainWindow;
use crate::notation::reading::{self, CopyNews};

/// Why there is no music to paste (ADR-0070 precision AP7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoMusic {
    /// The clipboard is empty, or holds no text (an image).
    Empty,
    /// It holds a text that is not music this program reads.
    Text(MusicTextError),
    /// It could not be asked.
    Clipboard(ClipboardError),
}

/// Why music was not copied, apart from the model's refusals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum NotCopied {
    /// It has no text: it would be too large.
    Text(MusicTextError),
    /// The clipboard did not take it.
    Clipboard(ClipboardError),
}

impl MainWindow {
    /// The music on the clipboard.
    ///
    /// # Errors
    /// Why there is none to paste.
    ///
    /// # Complexity
    /// O(text), plus the wait for the program that owns the clipboard.
    pub fn copied_music(&mut self) -> Result<Fragment, NoMusic> {
        match self.ui.clipboard().read_text() {
            Ok(None) => Err(NoMusic::Empty),
            Ok(Some(text)) if text.is_empty() => Err(NoMusic::Empty),
            Ok(Some(text)) => music_text::from_text(&text).map_err(NoMusic::Text),
            Err(error) => Err(NoMusic::Clipboard(error)),
        }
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

    /// Puts the selection's music on the clipboard and answers it. Refused, or if the clipboard does not
    /// take it, the user is told, the answer is `None` and what was there stays.
    fn keep_copy(&mut self) -> Option<Fragment> {
        let fragment = self.fragment_of_selection()?;
        let failure = match music_text::to_text(&fragment) {
            Ok(text) => match self.ui.clipboard().write_text(&text) {
                Ok(()) => return Some(fragment),
                Err(error) => NotCopied::Clipboard(error),
            },
            Err(error) => NotCopied::Text(error),
        };
        self.say_and_show(|localizer| reading::not_copied(&failure, localizer));
        None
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
    /// a place first, and the clipboard is not asked; then, if it has no music, why.
    pub(super) fn paste_music(&mut self, list: &mut DisplayList) {
        let Some(document) = self.score() else {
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
        let Some(at) = place else {
            self.say_and_show(reading::no_place_to_paste);
            return;
        };
        match self.copied_music() {
            Ok(fragment) => self.paste_at(at, &Arc::new(fragment), list),
            Err(reason) => self.say_and_show(|localizer| reading::no_music(&reason, localizer)),
        }
    }

    /// *Repeat selection* (CP10, AO4): the selection copied and pasted right after itself, without
    /// touching the clipboard (AP9). The copy becomes the selection, so the command can be given again.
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
