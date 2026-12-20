// SPDX-License-Identifier: GPL-3.0-or-later

//! The Preferences, seen from the main window: their changes, the theme and shortcut editors, the
//! file choosers they ask for (see the parent module).

use orchestra_invariant::ok_or_bug;
use orchestra_ui::FileRequest;
use orchestra_ui::{DisplayList, WidgetId, WindowRequest};

use super::{ChooserOwner, MainWindow};
use crate::autosave_dialogs::AutosavePlace;
use crate::preferences::{
    self, Effect, KeyboardMessage, KeyboardOutcome, PreferencesMessage, ShortcutEditor,
    ThemeEditor, ThemeMessage, ThemeOutcome,
};

impl MainWindow {
    /// The shortcut editor, while the Preferences show their Keyboard section (F2.12c1).
    #[must_use]
    pub const fn shortcut_editor(&self) -> Option<&ShortcutEditor> {
        self.shortcut_editor.as_ref()
    }

    /// The theme editor, while the Preferences show their Appearance section (F2.12b1): the
    /// integration tests reach its fields and buttons through it, as they reach the shortcut
    /// editor's through [`MainWindow::shortcut_editor`].
    #[must_use]
    pub const fn theme_editor(&self) -> Option<&ThemeEditor> {
        self.theme_editor.as_ref()
    }

    /// The language's drop-down, while the Preferences show their Language section (F2.13): the
    /// integration tests choose a language through it, as the user does.
    #[must_use]
    pub const fn language_choice(&self) -> Option<WidgetId> {
        self.language_choice
    }

    /// The open Preferences' panel, while they are open.
    #[must_use]
    pub fn preferences(&self) -> Option<WidgetId> {
        self.preferences.map(|view| view.panel)
    }

    /// A change in the Preferences (DG8): written into the settings (the store writes them half a
    /// second later, DG6) and applied at once: a theme to the window (its colours) and to the
    /// interface (density, text and shape tokens), the cursor's blink to the interface.
    pub(super) fn preference_changed(
        &mut self,
        message: PreferencesMessage,
        list: &mut DisplayList,
    ) {
        if message == PreferencesMessage::Closed {
            self.forget_preferences();
            return;
        }
        let chose_theme = matches!(message, PreferencesMessage::Theme(_));
        let now = self.ui.now();
        let mut effect = Effect::None;
        self.settings.update(now, |settings| {
            effect = preferences::apply(settings, message);
        });
        match effect {
            Effect::None => {}
            Effect::Theme(pair, mode, paper) => {
                self.apply_theme(&pair, mode, paper, list);
                // Another theme chosen in the drop-down: the theme editor shows it (F2.12b1).
                if chose_theme && let Some(editor) = self.theme_editor.as_mut() {
                    editor.chosen_changed(
                        &mut self.ui,
                        &self.preferences_texts.theme_editor,
                        &self.preferences_texts.pairs,
                        self.settings.settings(),
                        list,
                    );
                }
            }
            Effect::CaretBlink(on) => self.ui.set_caret_blink(on),
            Effect::FineModifier(fine) => self.ui.set_fine_modifier(fine),
            Effect::Autosave(autosave) => {
                // The timer takes the new switch and interval at once (a new interval restarts a
                // running timer from now, AQ4); the section's sentence and slider follow.
                self.autosave.set(autosave, now);
                if let Some(widgets) = self.saving_widgets {
                    let available =
                        !matches!(self.autosave_place, Some(AutosavePlace::Unavailable(_)));
                    preferences::refresh_saving(
                        &mut self.ui,
                        widgets,
                        &self.preferences_texts,
                        (autosave, available),
                        list,
                    );
                }
            }
            Effect::Language(choice) => self.language_chosen(choice, list),
            Effect::Section(section) => {
                if let Some(view) = self.preferences.as_mut() {
                    view.section = section;
                }
                if let Some(view) = self.preferences {
                    // Fails only if the interface's own tree is inconsistent: the pane then keeps
                    // what it showed.
                    let appearance = self.ui.appearance();
                    let widgets = preferences::show_section(
                        &mut self.ui,
                        view,
                        section,
                        &self.preferences_texts,
                        (self.settings.settings(), self.autosave_place.as_ref()),
                        appearance,
                        list,
                    )
                    .unwrap_or_default();
                    self.playback_labels = widgets.playback_labels;
                    self.shortcut_editor = widgets.keyboard;
                    self.theme_editor = widgets.theme;
                    self.language_choice = widgets.language;
                    self.saving_widgets = widgets.saving;
                }
            }
            Effect::PlaybackValue(index, n) => {
                // The value's label follows the slider (choice 4 of F2.12a4b2). The performance
                // will take the new tuning when the program plays (F3); there is none yet.
                if let Some(&label) = self.playback_labels.get(index) {
                    let text = preferences::playback_value_text(&self.preferences_texts, index, n);
                    preferences::set_label(&mut self.ui, label, &text);
                    self.ui.frame(list);
                }
            }
        }
    }

    /// Draws with `pair` in `mode`, the score on `paper` (ADR-0062), from now on: the window's
    /// colours (the request) and the
    /// interface's density, text and shape tokens (the light half's: the same in both halves of
    /// every built-in pair, see `main.rs`; a custom theme changes colours only, F2.12b1).
    pub(super) fn apply_theme(
        &mut self,
        pair: &orchestra_ui::ThemePair,
        mode: orchestra_ui::ThemeMode,
        paper: orchestra_ui::ScorePaper,
        list: &mut DisplayList,
    ) {
        self.requests.push_back(WindowRequest::SetTheme {
            pair: *pair,
            mode,
            paper,
        });
        self.ui
            .set_theme(pair.instance(orchestra_ui::Appearance::Light));
        self.ui.frame(list);
    }

    /// A message of the theme editor (F2.12b1): the editor changes the settings (saved half a
    /// second later, DG6) and its widgets; a changed theme is applied at once (the whole window
    /// is the preview), a question opens over the Preferences.
    pub(super) fn theme_message(&mut self, message: ThemeMessage, list: &mut DisplayList) {
        let Some(editor) = self.theme_editor.as_mut() else {
            return;
        };
        let now = self.ui.now();
        let ui = &mut self.ui;
        let texts = &self.preferences_texts;
        let mut outcome = ThemeOutcome::None;
        self.settings.update(now, |settings| {
            outcome = editor.handle(
                ui,
                &texts.theme_editor,
                &texts.pairs,
                settings,
                message,
                list,
            );
        });
        self.theme_outcome(outcome, list);
    }

    /// What the theme editor asked for (F2.12b1, F2.12b2b): the settings' theme applied (the
    /// window's colours, the interface's tokens), a question, report or error opened over the
    /// Preferences, or the system's file chooser, whose answer comes back to the editor.
    pub(super) fn theme_outcome(&mut self, outcome: ThemeOutcome, list: &mut DisplayList) {
        let apply = |demo: &mut Self, list: &mut DisplayList| {
            let (pair, mode, paper) = crate::settings::convert::theme_from_settings(
                &demo.settings.settings().theme,
                &mut Vec::new(),
            );
            demo.apply_theme(&pair, mode, paper, list);
        };
        match outcome {
            ThemeOutcome::None => {}
            ThemeOutcome::Theme => apply(self, list),
            // `open_dialog` fails only if the interface's own tree is inconsistent: the dialog is
            // then not shown, and nothing else happens.
            ThemeOutcome::Ask(spec) => {
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
            ThemeOutcome::ThemeAndReport(spec) => {
                apply(self, list);
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
            ThemeOutcome::Choose(request) => self.choose(ChooserOwner::Theme, request, list),
        }
        self.ui.frame(list);
    }

    /// A message of the shortcut editor (F2.12c1): the editor changes the registry and its
    /// widgets; a change is written into the settings (ADR-0050 DG8, ADR-0048 AM7: only the
    /// differences from the defaults), a conflict opens its question over the Preferences.
    pub(super) fn keyboard_message(&mut self, message: KeyboardMessage, list: &mut DisplayList) {
        let Some(editor) = self.shortcut_editor.as_mut() else {
            return;
        };
        let outcome = editor.handle(
            &mut self.ui,
            &self.preferences_texts.keyboard,
            message,
            list,
        );
        self.keyboard_outcome(outcome, list);
    }

    /// Carries out what the shortcut editor answered (F2.12c1–c2): the settings written after a
    /// change (only the differences from the defaults, AM7), a dialog opened over the
    /// Preferences, a file chooser opened for the editor.
    pub(super) fn keyboard_outcome(&mut self, outcome: KeyboardOutcome, list: &mut DisplayList) {
        match outcome {
            KeyboardOutcome::None => {}
            KeyboardOutcome::Changed { report } => {
                if let Some(registry) = self.ui.actions() {
                    let entries = crate::settings::convert::shortcuts_to_settings(registry);
                    let now = self.ui.now();
                    self.settings
                        .update(now, |settings| settings.shortcuts = entries);
                }
                // Fails only if the interface's own tree is inconsistent: then not shown.
                if let Some(spec) = report {
                    ok_or_bug(self.ui.open_dialog(spec, list));
                }
            }
            // Fails only if the interface's own tree is inconsistent; the answer then never
            // comes, and the editor keeps its question pending, harmlessly.
            KeyboardOutcome::Ask(spec) => {
                ok_or_bug(self.ui.open_dialog(spec, list));
            }
            KeyboardOutcome::Choose(request) => {
                self.choose(ChooserOwner::Shortcuts, request, list);
            }
        }
        self.ui.frame(list);
    }

    /// Opens the system's file chooser with `request` for `owner`, who gets the answer
    /// ([`WindowApp::file_chosen`]). The interface refuses a second chooser while one is open
    /// (its blocking layer keeps one from being asked anyway); the owner then stays as it was.
    pub(super) fn choose(
        &mut self,
        owner: ChooserOwner,
        request: FileRequest,
        list: &mut DisplayList,
    ) {
        if self.ui.choose_file(request, list) {
            self.chooser = Some(owner);
        }
    }
}
