// SPDX-License-Identifier: GPL-3.0-or-later

//! What the window's event loop calls ([`WindowApp`], ADR-0040), see the parent module.

use std::time::Instant;

use orchestra_invariant::ok_or_bug;
use orchestra_ui::{
    AccessAction, AccessUpdate, ClipboardSource, DisplayList, InputEvent, PointerShape, Rect,
    TextInput, WindowApp, WindowRequest, WindowWaker,
};
use orchestra_ui::{ActionId, ActionState, FileChoice, FileRequest, SystemMenu};

use super::{ChooserOwner, MainWindow, OfferStep, WindowMessage};
use crate::files::unavailable_dialog;
use crate::preferences::ThemeOutcome;
use crate::project::ProjectEffect;

impl WindowApp for MainWindow {
    fn attach_clipboard(&mut self, clipboard: Box<dyn ClipboardSource>) {
        // The system's clipboard, created once by the window (ADR-0047 TF12): the fields of the
        // interface copy to it and paste from it.
        self.ui.set_clipboard(clipboard);
    }

    fn layout(&mut self, bounds: Rect, list: &mut DisplayList) {
        self.ui.layout(bounds, list);
        // A new size may bring waiting systems into sight (F2.21b); the first layout is the first
        // time the view knows its viewport at all.
        self.follow_view(list);
    }

    fn input(&mut self, event: &InputEvent, list: &mut DisplayList) {
        self.ui.input(event, list);
        // The window shows another half (F2.12b1): the theme editor's fields follow it.
        if let InputEvent::Appearance(half) = event
            && let Some(editor) = self.theme_editor.as_mut()
        {
            editor.show_half(
                &mut self.ui,
                &self.preferences_texts.theme_editor,
                self.settings.settings(),
                *half,
                list,
            );
        }
        self.handle_messages(list);
        // A scroll or a zoom may bring waiting systems into sight (F2.21b); placed now, before
        // the frame is shown.
        self.follow_view(list);
    }

    fn access_update(&mut self, full: bool) -> Option<AccessUpdate> {
        if full {
            self.ui.reset_access();
        }
        Some(self.ui.take_access_update())
    }

    fn access_action(&mut self, action: AccessAction, list: &mut DisplayList) {
        // An action on a widget that no longer exists is ignored: the assistive technology will
        // get the current tree with the next update.
        let _ = self.ui.access_action(action, list);
        self.handle_messages(list);
        // An assistive technology may scroll the view (F2.21b).
        self.follow_view(list);
    }

    fn pointer_shape(&self) -> PointerShape {
        // The interface decides (F2.09e): the resize shape over the splitter's divider, the text
        // beam over the field, the arrow elsewhere.
        self.ui.pointer_shape()
    }

    fn advance(&mut self, now: Instant, list: &mut DisplayList) {
        // The field's caret blinks with the interface's wake-ups (F2.10b2); the settings are
        // written when their delay is over (ADR-0050 DG6, F2.12a4a).
        self.ui.advance(now, list);
        self.settings.advance(now);
        // The worker woke the window because a job answered (ADR-0054 AR1); a batch started for
        // any other reason finds nothing and costs one empty channel check.
        self.take_project_answers(list);
        // The automatic save (ADR-0054 AR4): started, postponed or sent now; a copy the worker ran
        // here at once (no thread) answers at once.
        self.autosave_tick(now);
        self.take_project_answers(list);
        // The question about a crashed session's copy (ADR-0054 AR6), once, in the first batch.
        self.show_offer(list);
        // The automatic save's notices (AR2, AR7), when nothing holds the user.
        self.show_notices(list);
        // The notation view (F2.21b, EG6): a document replaced in this batch shows its systems in
        // sight at once; then, while systems wait, a few more are placed in each batch (L4).
        // Every input event of the batch comes after this, so the work holds the user up for
        // one call at most.
        self.follow_view(list);
        if self.view_waiting() {
            self.view_work(list);
        }
    }

    fn attach_waker(&mut self, waker: WindowWaker) {
        // The project worker wakes the window after every answer (ADR-0054 AR1).
        self.worker.set_waker(move || waker.wake());
    }

    fn next_wakeup(&self) -> Option<Instant> {
        // The earliest of the interface's wake-up, the settings' write and the automatic save
        // (ADR-0054 AR4). A change the timer has not seen yet (it came with an event, after this
        // batch's `advance`) wakes the window at once, so that the timer starts from it.
        let autosave = match (self.session.as_ref(), self.project_state()) {
            (Some(_), Some(state)) if self.autosave.needs_tick(state) => Some(self.ui.now()),
            (Some(_), _) => self.autosave.next_wakeup(),
            (None, _) => None,
        };
        // A question about a crashed session's copy waiting to be shown wakes the window at once.
        let offer = self
            .offer
            .as_ref()
            .filter(|offer| offer.step == OfferStep::Waiting)
            .map(|_| self.ui.now());
        // A notice that may open now wakes the window at once; one that waits for a dialog, a
        // menu or a drag to end is looked at again in the batch that ends it (an input).
        let notice = (self.notice_waiting() && self.calm()).then(|| self.ui.now());
        // Systems of the notation view waiting to be placed wake the window at once (F2.21b L4);
        // each wake-up places a few, so the waking stops once none waits.
        let view = self.view_waiting().then(|| self.ui.now());
        [
            self.ui.next_wakeup(),
            self.settings.next_wakeup(),
            autosave,
            offer,
            notice,
            view,
        ]
        .into_iter()
        .flatten()
        .min()
    }

    fn text_input(&self) -> Option<TextInput> {
        // The input method is on while the "Track name" field has the focus, with its caret's
        // area for the candidate window (ADR-0047 TF5, TF6; F2.10c2).
        self.ui.text_input()
    }

    fn system_menu(&mut self) -> Option<SystemMenu> {
        // macOS only (the model exists there only): the bar at the top of the screen, with the
        // same actions as the drawn bar of Linux and Windows (F2.11e1), with macOS's own items
        // and Window menu around them (F2.11e2).
        let mac = self.mac_menu.as_ref()?;
        Some(self.ui.system_menu(&mac.model, &mac.app_name, &mac.texts))
    }

    fn run_action(&mut self, action: ActionId, list: &mut DisplayList) {
        // Chosen in the system's menu: the same path as a shortcut, then the app's reaction.
        self.ui.run_action(action, list);
        self.handle_messages(list);
        // A zoom from the menu may bring waiting systems into sight (F2.21b).
        self.follow_view(list);
    }

    fn take_menu_updates(&mut self, out: &mut Vec<(ActionId, ActionState)>) {
        self.ui.take_menu_updates(out);
    }

    fn take_file_request(&mut self) -> Option<FileRequest> {
        // Asked by *Open* or *Save as* (F2.12a5a), kept by the interface with its blocking layer.
        self.ui.take_file_request()
    }

    fn file_chosen(&mut self, choice: FileChoice, list: &mut DisplayList) {
        // The blocking layer goes first, so an error dialog opens over the interface itself.
        self.ui.file_chosen(list);
        // The chosen file goes back to who asked (F2.12c2): the open project opens or saves it
        // (F2.12a5b), the shortcut editor imports or exports it. A cancelled chooser, or one that
        // could not open, puts the asker back to idle.
        let path = match choice {
            FileChoice::Chosen(path) => Some(path),
            FileChoice::Cancelled => None,
            // Never silence (ADR-0036 B4): the error says what to install. `open_dialog` fails
            // only if the interface's own tree is inconsistent; then nothing is shown.
            FileChoice::Unavailable => {
                ok_or_bug(self.ui.open_dialog(
                    unavailable_dialog(&self.files, WindowMessage::FileErrorClosed),
                    list,
                ));
                None
            }
        };
        match self.chooser.take() {
            Some(ChooserOwner::Shortcuts) => {
                if let Some(editor) = self.shortcut_editor.as_mut() {
                    let outcome =
                        editor.file_chosen(&mut self.ui, &self.preferences_texts.keyboard, path);
                    self.keyboard_outcome(outcome, list);
                }
            }
            Some(ChooserOwner::Theme) => {
                if let Some(editor) = self.theme_editor.as_mut() {
                    let now = self.ui.now();
                    let ui = &mut self.ui;
                    let texts = &self.preferences_texts;
                    let mut outcome = ThemeOutcome::None;
                    // The import changes the settings (a new theme, chosen): saved as any change.
                    self.settings.update(now, |settings| {
                        outcome = editor.file_chosen(
                            ui,
                            &texts.theme_editor,
                            &texts.pairs,
                            settings,
                            path,
                            list,
                        );
                    });
                    self.theme_outcome(outcome, list);
                }
            }
            Some(ChooserOwner::Project) | None => {
                self.project_step(|flow| flow.chosen(path), list);
            }
        }
    }

    fn close_requested(&mut self, list: &mut DisplayList) -> bool {
        // As Quit (F2.12a5b): closing now when there is nothing to save; otherwise the question
        // opens and its answer closes the window later (`ProjectEffect::Close`). While a question or a
        // chooser is open the flow answers nothing, and the window stays.
        let Some(flow) = self.flow.as_mut() else {
            return true;
        };
        match flow.close() {
            Some(ProjectEffect::Close) => true,
            Some(effect) => {
                self.show_effect(effect, list);
                self.refresh_title();
                false
            }
            None => false,
        }
    }

    fn title(&self) -> Option<&str> {
        // The open project's (F2.12a5b), kept by the interface.
        Some(self.ui.title())
    }

    fn take_window_request(&mut self) -> Option<WindowRequest> {
        // Our title bar's requests first (F2.11b2): a drag must follow its press closely. Then
        // Quit and Full screen, in the order their shortcuts were pressed (F2.11d1).
        self.ui
            .take_window_request()
            .or_else(|| self.requests.pop_front())
    }
}
