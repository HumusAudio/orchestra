// SPDX-License-Identifier: GPL-3.0-or-later

//! The open project, seen from the main window: its steps, the worker's answers, the automatic
//! save, the recovery offer and the notices (see the parent module).

use std::rc::Rc;
use std::time::{Instant, SystemTime};

use orchestra_i18n::Localizer;
use orchestra_invariant::ok_or_bug;
use orchestra_ui::{DisplayList, WindowRequest};

use super::{ChooserOwner, MainWindow, Offer, OfferStep, WindowMessage, unix_seconds};
use crate::autosave_dialogs::{
    AutosavePlace, Unavailable, autosave_error_dialog, autosave_unavailable_dialog,
};
use crate::files::{
    open_request, project_error_dialog, replace_dialog, save_changes_dialog, save_request,
    window_title,
};
use crate::project::{
    Autosave, Job, JobAnswer, OpenProject, ProjectEffect, ProjectFlow, ProjectState, ProjectWorker,
    SaveAnswer, Tick,
};
use crate::recovery::{
    RecoveryAnswer, RecoveryOffer, Unreadable, discard_error_dialog, modified_seconds,
    question_dialog, unreadable_dialog,
};
use orchestra_core_model::Document;
use orchestra_io::IoFailure;
use orchestra_io::recovery::{Found, Session};

impl MainWindow {
    /// The playback's tuning the settings choose now (ADR-0027 §14–§15, F2.12a4b2): what the
    /// performance will be computed with when the program plays (F3). Values out of range are
    /// clamped (and were reported when the settings were handed in).
    #[must_use]
    pub fn tuning(&self) -> orchestra_playback::Tuning {
        crate::settings::convert::tuning_from_settings(
            &self.settings.settings().playback,
            &mut Vec::new(),
        )
    }

    /// The open project and its flow (F2.12a5b): `None` only if the new document could not be
    /// made (never, see the field).
    #[must_use]
    pub const fn project(&self) -> Option<&ProjectFlow> {
        self.flow.as_ref()
    }

    /// The open project and its flow, to change the document (the tests: nothing in the
    /// main window changes it yet, F2.21). Call [`MainWindow::refresh_title`] after a change.
    pub const fn project_mut(&mut self) -> Option<&mut ProjectFlow> {
        self.flow.as_mut()
    }

    /// The window title of the open project now: `Name — Orchestra`, with the modification mark
    /// while it has unsaved changes (ADR-0050 DG5).
    #[must_use]
    pub fn window_title(&self) -> &str {
        self.ui.title()
    }

    /// Gives the interface the open project's title (see [`MainWindow::window_title`]): the window, our
    /// title bar and the accessibility tree follow it, and nothing happens when it did not
    /// change. Called after every step of the flow.
    pub fn refresh_title(&mut self) {
        if let Some(flow) = self.flow.as_ref() {
            let project = flow.project();
            let title = window_title(
                &self.project_texts,
                project.name().as_deref(),
                project.is_modified(),
            );
            self.ui.set_title(&title);
        }
    }

    /// Runs one step of the open project's flow (F2.12a5b), then shows what it answered and
    /// updates the title. Nothing without a flow.
    pub(super) fn project_step(
        &mut self,
        step: impl FnOnce(&mut ProjectFlow) -> Option<ProjectEffect>,
        list: &mut DisplayList,
    ) {
        let effect = self.flow.as_mut().and_then(step);
        // Saved by the user, or replaced by another project: the recovery copy goes, through the
        // worker so that it follows any copy still being written (ADR-0054 AR4, precision AQ1).
        if self.flow.as_mut().is_some_and(ProjectFlow::take_put_away) {
            self.put_copy_away();
        }
        // A recovery copy became the project (ADR-0054 AR6): only now, the copy read, is it moved
        // under this session (owner's choice B of F2.14b2a).
        if self.flow.as_mut().is_some_and(ProjectFlow::take_recovered) {
            self.adopt_offer();
        }
        // A new, opened or recovered project replaced the document: the notation view is built
        // again from it (F2.21a2, ADR-0061 NV1), at 100 % and at the top (NV7).
        if self.flow.as_mut().is_some_and(ProjectFlow::take_replaced)
            && let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut())
        {
            // The old document's selection names nothing in the new one (F2.21c2a, ADR-0063 SL3);
            // the view's state starts again with nothing drawn as selected.
            self.selection.clear();
            // Note input ends with the document it was writing into (F2.22a2a).
            self.caret = None;
            self.pending_voice = None;
            notation.replace(
                &mut self.ui,
                list,
                flow.project().editor().document(),
                self.localizer.as_deref(),
            );
        }
        if let Some(effect) = effect {
            self.show_effect(effect, list);
        }
        self.refresh_title();
        // A new history (another document) or note input ended: Undo, Redo and note input's
        // actions follow (F2.22a2a).
        self.sync_edit_actions();
    }

    /// Makes `document` the open project at once, as an opened project that has no file yet
    /// (`OpenProject::with_document` without a path, not modified), and builds the notation view
    /// of it (F2.21a2): for the screenshots' scenes and the tests, which have no file chooser and
    /// no worker to read with. The program opens files through the flow (*Open*), never this.
    /// Whatever the window held is dropped without a question.
    pub fn open_document(&mut self, document: Document, list: &mut DisplayList) {
        self.flow = Some(ProjectFlow::new(OpenProject::with_document(document, None)));
        self.selection.clear();
        self.caret = None;
        self.pending_voice = None;
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            notation.replace(
                &mut self.ui,
                list,
                flow.project().editor().document(),
                self.localizer.as_deref(),
            );
        }
        self.refresh_title();
        self.sync_edit_actions();
    }

    /// Removes the recovery copy (ADR-0054 AR4) and resets the timer; nothing without a session.
    pub(super) fn put_copy_away(&mut self) {
        self.autosave.put_away();
        if let Some(session) = &self.session {
            self.worker.submit(Job::RemoveCopy {
                directory: session.directory().to_path_buf(),
            });
        }
    }

    /// What the automatic save needs to know of the open project now, if there is one.
    pub(super) fn project_state(&self) -> Option<ProjectState> {
        let flow = self.flow.as_ref()?;
        let editor = flow.project().editor();
        Some(ProjectState {
            revision: editor.document().revision(),
            modified: flow.project().is_modified(),
            in_gesture: editor.in_gesture(),
            busy: flow.is_busy(),
        })
    }

    /// The automatic save's turn (ADR-0054 AR4), after every batch: the timer starts at the first
    /// change, and when it is due the snapshot goes to the worker with the copy's description
    /// (made now, in seconds since the epoch). Nothing without a session.
    pub(super) fn autosave_tick(&mut self, now: Instant) {
        let (Some(session), Some(state)) = (self.session.as_ref(), self.project_state()) else {
            return;
        };
        if self.autosave.tick(now, state) == Tick::Copy
            && let Some(flow) = self.flow.as_ref()
        {
            let job = flow.project().copy_job(
                session.directory().to_path_buf(),
                unix_seconds((self.wall_clock)()),
            );
            self.worker.submit(job);
        }
    }

    /// Hands this process's recovery session in (ADR-0054 AR3; the program starts it, F2.14b1):
    /// from now on the open project is copied into it automatically, as the settings say.
    pub fn attach_recovery(&mut self, session: Session) {
        // The recovery directory holds the sessions' directories: the Saving section names it.
        let directory = session
            .directory()
            .parent()
            .unwrap_or_else(|| session.directory())
            .to_path_buf();
        self.autosave_place = Some(AutosavePlace::Ready(directory));
        self.session = Some(session);
    }

    /// The recovery session, if one was handed in.
    #[must_use]
    pub const fn recovery(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// The automatic save's timer (the tests).
    #[must_use]
    pub const fn autosave(&self) -> &Autosave {
        &self.autosave
    }

    /// Whether the error of the automatic save's first failure waits to be shown (ADR-0054 AR7;
    /// the tests: it waits while a dialog, a chooser, a menu or a drag holds the user).
    #[must_use]
    pub const fn autosave_failure_waiting(&self) -> bool {
        self.autosave_failure.is_some()
    }

    /// Says that automatic saving is not available in this run (ADR-0054 AR2; the program finds
    /// it out at start-up, F2.14b2b): the notice opens in the first batch, and the Preferences'
    /// Saving section shows the reason with its controls disabled.
    pub fn autosave_unavailable(&mut self, reason: Unavailable) {
        self.autosave_place = Some(AutosavePlace::Unavailable(reason));
        self.unavailable_notice = true;
    }

    /// Names `directory` as the folder of the recovery copies **without a session** (the
    /// screenshots: a path that does not depend on the machine they are made on). Nothing is
    /// copied: automatic saving still needs [`MainWindow::attach_recovery`].
    pub fn show_recovery_folder(&mut self, directory: std::path::PathBuf) {
        self.autosave_place = Some(AutosavePlace::Ready(directory));
    }

    /// Where this run keeps its recovery copies, as the program said (`None` before it did).
    #[must_use]
    pub const fn autosave_place(&self) -> Option<&AutosavePlace> {
        self.autosave_place.as_ref()
    }

    /// Whether nothing holds the user now, so a notice of the program's own accord may open
    /// (owner's choice B of F2.14b2b): no dialog (a question would close it with its answer, the
    /// Preferences included), no file chooser, no busy layer, no menu (the dialog would close it
    /// under the user's pointer), no captured pointer and no gesture of the project (a drag
    /// would be cut off). O(dialogs + menus), a handful.
    pub(super) fn calm(&self) -> bool {
        self.ui.dialogs().next().is_none()
            && !self.ui.choosing_file()
            && !self.ui.is_busy()
            && self.ui.menus().next().is_none()
            && !self.ui.pointer_captured()
            && self.project_state().is_none_or(|state| !state.in_gesture)
    }

    /// Whether a notice waits to be shown (the unavailable automatic save, or its first
    /// failure).
    pub(super) const fn notice_waiting(&self) -> bool {
        self.unavailable_notice || self.autosave_failure.is_some()
    }

    /// Opens the notices that wait, when nothing holds the user ([`MainWindow::calm`]): first that
    /// automatic saving is not available (start-up), then the error of its first failure (AR7).
    /// One at a time: the second waits for the first to close. Called in every batch; O(1) when
    /// nothing waits.
    pub(super) fn show_notices(&mut self, list: &mut DisplayList) {
        if !self.notice_waiting() || !self.calm() {
            return;
        }
        // A missing message (the parity tests rule it out) drops the notice: nothing is shown.
        let localizer = self.localizer();
        if self.unavailable_notice {
            self.unavailable_notice = false;
            let spec = match (&localizer, &self.autosave_place) {
                (Some(localizer), Some(AutosavePlace::Unavailable(reason))) => {
                    autosave_unavailable_dialog(
                        localizer,
                        reason,
                        WindowMessage::ProjectErrorClosed,
                    )
                    .ok()
                }
                _ => None,
            };
            if let Some(spec) = spec {
                ok_or_bug(self.ui.open_dialog(spec, list));
                return;
            }
        }
        if let Some(error) = self.autosave_failure.take() {
            let spec = match (&localizer, &self.session) {
                (Some(localizer), Some(session)) => autosave_error_dialog(
                    localizer,
                    &error,
                    session.directory(),
                    WindowMessage::ProjectErrorClosed,
                )
                .ok(),
                _ => None,
            };
            if let Some(spec) = spec {
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
        }
    }

    /// Offers a crashed session's copy (ADR-0054 AR6; the program finds it with
    /// `orchestra_io::recovery::scan`, the most recent first): the question opens in the next
    /// batch, once the window is open, before anything else. Replaces an offer not answered yet
    /// (its lock is released: it stays for the next start).
    pub fn offer_recovery(&mut self, found: Found) {
        self.offer = Some(Offer {
            found,
            step: OfferStep::Waiting,
        });
    }

    /// Whether a crashed session's copy is offered and not answered yet (the tests).
    #[must_use]
    pub const fn recovery_offered(&self) -> bool {
        self.offer.is_some()
    }

    /// Takes what went wrong while moving recovered copies (owner's choice C of F2.14b2a), for
    /// Reads the date and time of day from `clock` from now on instead of the system's (see
    /// [`MainWindow::wall_clock`]): for the tests and the screenshots, whose copies and questions must
    /// not depend on when they run.
    pub fn set_wall_clock(&mut self, clock: fn() -> SystemTime) {
        self.wall_clock = clock;
    }

    /// the program to write to the standard error.
    pub fn take_recovery_problems(&mut self) -> Vec<IoFailure> {
        std::mem::take(&mut self.recovery_problems)
    }

    /// The localizer of the interface's language, for the recovery dialogs, which are formatted
    /// when shown (see `crate::recovery`): the one kept in [`MainWindow::localizer`], shared (an `Rc`
    /// clone, O(1)). `None` only if the catalogues cannot be loaded, which the program checked at
    /// start-up already.
    pub(super) fn localizer(&self) -> Option<Rc<Localizer>> {
        self.localizer.clone()
    }

    /// Opens the question about the offered copy if it waits (ADR-0054 AR6): the question
    /// itself when its description could be read, the error of a copy that cannot be read
    /// otherwise. Called in every batch; O(1) when nothing waits.
    pub(super) fn show_offer(&mut self, list: &mut DisplayList) {
        if self
            .offer
            .as_ref()
            .is_none_or(|offer| offer.step != OfferStep::Waiting)
        {
            return;
        }
        let Some(localizer) = self.localizer() else {
            // Nothing can be said: the offer is dropped, its lock released, as with *Later*.
            self.offer = None;
            return;
        };
        let Some(offer) = self.offer.as_mut() else {
            return;
        };
        let spec = match offer.found.description() {
            Ok(description) => {
                // The few facts the question needs, read now: the time, and when the user's file
                // was last changed (one metadata read, see `crate::recovery`).
                let now = crate::recovery::unix_seconds((self.wall_clock)()).unwrap_or(0);
                let original_modified = description.original.as_deref().and_then(modified_seconds);
                let facts = RecoveryOffer::new(description, now, original_modified);
                offer.step = OfferStep::Asking;
                question_dialog(
                    &localizer,
                    &facts,
                    WindowMessage::Recovery(RecoveryAnswer::Recover),
                    WindowMessage::Recovery(RecoveryAnswer::Discard),
                    WindowMessage::Recovery(RecoveryAnswer::Later),
                )
            }
            Err(error) => {
                offer.step = OfferStep::Unreadable;
                unreadable_dialog(
                    &localizer,
                    &Unreadable::Description(error.clone()),
                    offer.found.directory(),
                    WindowMessage::Recovery(RecoveryAnswer::Discard),
                    WindowMessage::Recovery(RecoveryAnswer::Later),
                )
            }
        };
        // A missing message (the parity tests rule it out) or an inconsistent tree: nothing is
        // shown, and the offer is left as *Later* would.
        let shown = spec.is_ok_and(|spec| self.ui.open_dialog(spec, list).is_ok());
        if !shown {
            self.offer = None;
        }
    }

    /// The error of a copy that cannot be read (ADR-0054 AR6), for the offered copy: *Discard*
    /// or *Later*. Nothing without an offer.
    pub(super) fn show_unreadable(&mut self, reason: &Unreadable, list: &mut DisplayList) {
        let Some(localizer) = self.localizer() else {
            self.offer = None;
            return;
        };
        let Some(offer) = self.offer.as_mut() else {
            return;
        };
        offer.step = OfferStep::Unreadable;
        let spec = unreadable_dialog(
            &localizer,
            reason,
            offer.found.directory(),
            WindowMessage::Recovery(RecoveryAnswer::Discard),
            WindowMessage::Recovery(RecoveryAnswer::Later),
        );
        let shown = spec.is_ok_and(|spec| self.ui.open_dialog(spec, list).is_ok());
        if !shown {
            self.offer = None;
        }
    }

    /// An answer about the offered copy (ADR-0054 AR6). *Recover* reads it through the project
    /// flow (only from the question); *Discard* removes it, and says so if it could not;
    /// *Later* releases its lock, leaving it for the next start.
    pub(super) fn recovery_answer(&mut self, answer: RecoveryAnswer, list: &mut DisplayList) {
        let Some(step) = self.offer.as_ref().map(|offer| offer.step) else {
            return;
        };
        match (answer, step) {
            (RecoveryAnswer::Recover, OfferStep::Asking) => {
                let Some(offer) = self.offer.as_mut() else {
                    return;
                };
                offer.step = OfferStep::Recovering;
                let copy = offer.found.copy_path();
                let original = offer
                    .found
                    .description()
                    .as_ref()
                    .ok()
                    .and_then(|description| description.original.clone());
                self.project_step(|flow| flow.recover(copy, original), list);
            }
            (RecoveryAnswer::Discard, OfferStep::Asking | OfferStep::Unreadable) => {
                let Some(offer) = self.offer.take() else {
                    return;
                };
                if let Err(failure) = offer.found.discard() {
                    let spec = self.localizer().and_then(|localizer| {
                        discard_error_dialog(
                            &localizer,
                            &failure,
                            WindowMessage::ProjectErrorClosed,
                        )
                        .ok()
                    });
                    if let Some(spec) = spec {
                        ok_or_bug(self.ui.open_dialog(spec, list));
                    }
                }
            }
            (RecoveryAnswer::Later, OfferStep::Asking | OfferStep::Unreadable) => {
                // Dropping the offer releases the lock: the copy stays for the next start.
                self.offer = None;
            }
            // An answer that does not fit the step (never sent: the dialogs are modal).
            _ => {}
        }
    }

    /// The offered copy was read and became the project (ADR-0054 AR6): it moves under this
    /// session, so a second crash before saving loses nothing. Without a session (never: an
    /// offer needs a recovery directory) or if the move fails, the copy stays where it was, to
    /// be offered again at the next start (owner's choice C of F2.14b2a), and the failure is
    /// kept for the program.
    pub(super) fn adopt_offer(&mut self) {
        let Some(offer) = self.offer.take() else {
            return;
        };
        if let Some(session) = self.session.as_ref()
            && let Err(failure) = offer.found.adopt(session)
        {
            self.recovery_problems.push(failure);
        }
    }

    /// At exit (AR5): waits for every job the worker still holds (a copy being written is
    /// finished, never cut), then gives the recovery session back for the program to close, which
    /// removes it. The main window keeps a fresh worker, idle.
    #[must_use = "the session must be closed (or kept, when a job could not finish)"]
    pub fn finish_recovery(&mut self) -> Option<Session> {
        // Dropping the old worker joins its thread after the jobs already sent.
        drop(std::mem::take(&mut self.worker));
        self.session.take()
    }

    /// An answer of a recovery job, given to the timer (never the flow's, never blocking).
    pub(super) fn recovery_answered(&mut self, answer: JobAnswer) {
        // A copy that could not be removed (`CopyRemoved` with an error) stays until the session
        // ends (a normal exit removes the session's directory with it); a crash before would offer
        // a copy of a project the user saved, which recovering only reopens: nothing is lost, so
        // nothing is said, and that answer is dropped here.
        if let JobAnswer::Copied { result, .. } = answer
            && let Some(error) = self.autosave.written(result)
        {
            self.autosave_failure = Some(error);
        }
    }

    /// Shows what a step of the flow asked for (see `crate::project`): a question, a chooser, an
    /// error, or closing the window. `open_dialog` and `choose_file` fail only if the interface's
    /// own tree is inconsistent; then nothing is shown, and the flow waits for an answer that
    /// never comes, a state the tests rule out.
    pub(super) fn show_effect(&mut self, effect: ProjectEffect, list: &mut DisplayList) {
        match effect {
            ProjectEffect::AskToSave { name } => {
                let spec = save_changes_dialog(
                    &self.project_texts,
                    name.as_deref(),
                    WindowMessage::SaveChanges(SaveAnswer::Save),
                    WindowMessage::SaveChanges(SaveAnswer::Discard),
                    WindowMessage::SaveChanges(SaveAnswer::Cancel),
                );
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
            ProjectEffect::ChooseOpen => {
                self.choose(ChooserOwner::Project, open_request(&self.files), list);
            }
            ProjectEffect::ChooseSave { name } => {
                let request = save_request(&self.files, name.as_deref());
                self.choose(ChooserOwner::Project, request, list);
            }
            ProjectEffect::ConfirmReplace { path } => {
                let spec = replace_dialog(
                    &self.project_texts,
                    &path,
                    WindowMessage::Replace(true),
                    WindowMessage::Replace(false),
                );
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
            ProjectEffect::Failed(error) => {
                let spec = project_error_dialog(
                    &self.project_texts,
                    &error,
                    WindowMessage::ProjectErrorClosed,
                );
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
            // The recovery copy could not be read (ADR-0054 AR6): *Discard* or *Later*.
            ProjectEffect::RecoveryFailed(failure) => {
                self.show_unreadable(&Unreadable::Project(failure), list);
            }
            // The project was put away: the window closes (Quit, or the answer to the question).
            ProjectEffect::Close => self.requests.push_back(WindowRequest::Close),
            // A file to read or write (ADR-0054 AR1): the interface is blocked, with the wait
            // pointer, until the worker answers. A job the worker ran here at once (no thread)
            // answers at once too; the thread's answer is always taken in a later batch, which
            // its waker starts at once (ADR-0054, precision of the sixth codebase review): the
            // busy state then always lasts at least one batch, whatever the machine's speed.
            ProjectEffect::Run(job) => {
                // `false` only while already busy: a job is out, the layer stays, nothing to do.
                let _ = self.ui.begin_busy(list);
                self.worker.submit(job);
                while let Some(answer) = self.worker.take_ran_here() {
                    if answer.is_recovery() {
                        self.recovery_answered(answer);
                    } else {
                        self.project_answered(answer, list);
                    }
                }
            }
        }
    }

    /// Hands every answer the worker has ready to the flow (ADR-0054 AR1): the busy layer goes
    /// first, so a question or an error the answer brings opens over the interface, not under the
    /// layer. Called in every [`WindowApp::advance`] (the worker wakes the window when it
    /// answers). Right after a job is sent only the answers of jobs run here are taken (see
    /// `ProjectEffect::Run`). O(answers ready); nothing when none is.
    pub(super) fn take_project_answers(&mut self, list: &mut DisplayList) {
        while let Some(answer) = self.worker.try_take() {
            if answer.is_recovery() {
                self.recovery_answered(answer);
            } else {
                self.project_answered(answer, list);
            }
        }
    }

    /// One answer of the worker, given to the flow.
    pub(super) fn project_answered(&mut self, answer: JobAnswer, list: &mut DisplayList) {
        self.ui.end_busy(list);
        self.project_step(|flow| flow.finished(answer), list);
    }

    /// Waits for the answer of the job that is out, if any, and hands it to the flow: `false`
    /// when no job was out. For the tests and the screenshots, which have no event loop to wake;
    /// the window never calls it (its loop would stop).
    pub fn wait_for_project(&mut self, list: &mut DisplayList) -> bool {
        // Answers of recovery jobs sent before it come first (one worker, in order): they go to
        // the timer, and the wait goes on.
        while let Some(answer) = self.worker.wait() {
            if answer.is_recovery() {
                self.recovery_answered(answer);
            } else {
                self.project_answered(answer, list);
                return true;
            }
        }
        false
    }

    /// Waits for **every** job out, the recovery jobs included, and hands each answer where it
    /// belongs: `false` when none was out. For the tests (and nothing with an event loop).
    pub fn wait_for_jobs(&mut self, list: &mut DisplayList) -> bool {
        let mut any = false;
        while let Some(answer) = self.worker.wait() {
            any = true;
            if answer.is_recovery() {
                self.recovery_answered(answer);
            } else {
                self.project_answered(answer, list);
            }
        }
        any
    }

    /// Replaces the worker (the tests: [`ProjectWorker::on_this_thread`] checks the path taken
    /// when the system refuses a thread). Only while no job is out; `false`, changing nothing,
    /// otherwise.
    pub fn set_project_worker(&mut self, worker: ProjectWorker) -> bool {
        if self.worker.pending() > 0 {
            return false;
        }
        self.worker = worker;
        true
    }
}
