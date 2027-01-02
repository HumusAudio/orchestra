// SPDX-License-Identifier: GPL-3.0-or-later

//! # The main window (F2.21a1, SCALETTA; was the demonstration window of F2.09c–F2.20)
//!
//! [`MainWindow`] is what `cargo run -p orchestra-app` opens: the menu bar (or our own title bar,
//! ADR-0049) along the top and, under it, the **score area**, where the notation view of the open
//! project arrives in F2.21a2. Until F2.21a1 the window held a demonstration of the widgets (a
//! preview of the Playback options, a *Track name* field and a hand-drawn staff); the owner chose
//! to remove it (choice V1 of F2.21a): the same controls live in the Preferences, which the guides
//! show instead.
//!
//! `MainWindow` is only the **link** between the parts of the program (choice V2 of F2.21a, P4
//! of the sixth codebase review): it owns the interface ([`Ui`]), the settings, the open project
//! and its worker, the recovery session and the Preferences while they are open, and turns the
//! widgets' messages into calls on them. Each concern lives in a module of its own:
//!
//! | Module | What |
//! |---|---|
//! | `texts` | the window's messages ([`WindowMessage`]) and texts ([`WindowTexts`]), the macOS menu |
//! | `frame` | the menu bar or our title bar, the actions handed to the interface, the score area |
//! | `flow` | the open project: its steps, the worker's answers, the automatic save, the recovery offer, the notices |
//! | `prefs` | the Preferences: opening them, their changes, the theme and shortcut editors, the file choosers they ask for |
//! | `note_input` | note input (F2.22a2a, ADR-0066): the caret, the duration, its keys, Undo and Redo, the one path of every edit |
//! | `app` | [`WindowApp`]: what the window's event loop calls |
//!
//! Nothing here is business logic (the crate's rule): the document changes only through the
//! editor's commands (ADR-0026), the settings through their store.

use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::Arc;
use std::time::SystemTime;

use orchestra_core_model::{
    Caret, Command, CommandError, Document, EventId, Fragment, Move, Selected, Selection,
};
use orchestra_core_time::BarIndex;
use orchestra_i18n::{I18nError, Locale, Localizer};
use orchestra_invariant::ok_or_bug;
use orchestra_text::Faces;
use orchestra_ui::{
    ActionId, DisplayList, DropDown, Flex, Space, Theme, Ui, WidgetId, WindowRequest,
};
use orchestra_ui::{Decorations, FixedLanguages, LanguageSource};

use crate::about::{AboutTexts, about_dialog};
use crate::actions::{self, ActionIds};
use crate::autosave_dialogs::AutosavePlace;
use crate::bar_dialog::BarDialog;
use crate::bars_dialog::BarsDialog;
use crate::dynamic_dialog::DynamicDialog;
use crate::files::{FileTexts, ProjectTexts};
use crate::instrument_dialog::InstrumentDialog;
use crate::key_dialog::KeyDialog;
use crate::meter_dialog::MeterDialog;
use crate::names_dialog::NamesDialog;
use crate::notation::{ACTUAL_SIZE, NotationView, ScoreClick, ZoomRequest};
use crate::preferences::{
    self, PreferencesTexts, PreferencesView, SavingWidgets, Section, ShortcutEditor, ThemeEditor,
};
use crate::project::{
    Autosave, CopyError, OpenProject, ProjectEffect, ProjectFlow, ProjectWorker, SaveAnswer,
};
use crate::settings::SettingsStore;
use crate::settings::convert::{
    SettingsProblem, apply_settings_shortcuts, fine_modifier_from_settings,
};
use orchestra_io::IoFailure;
use orchestra_io::recovery::{Found, Session};

mod app;
mod clipboard;
mod flow;
mod frame;
mod meter;
mod note_input;
mod prefs;
mod texts;

use frame::{Frame, frame_window};
use note_input::{InputValue, PendingVoice, ScoreInput, input_step};
use texts::MacMenu;
pub use texts::{WindowMessage, WindowTexts};

/// The main window: its interface, the parts of the program it links, and the IDs of the widgets
/// it changes (see the module documentation).
#[derive(Debug)]
pub struct MainWindow {
    /// The widgets.
    ui: Ui<WindowMessage>,
    /// The score area under the menu bar (F2.21a1, [`crate::notation`]).
    score_area: WidgetId,
    /// The notation view in the score area (F2.21a2, ADR-0061): the open project's score on
    /// pages. `None` only without a project (its new document could not be made, never in
    /// practice) or if the score area could not take it (an inconsistent tree, never).
    notation: Option<NotationView>,
    /// What the window has selected (F2.21c2a, ADR-0063 SL3): one selection per window, shared by
    /// its views (the notation view today, the DAW view later), by IDs, never saved and never in
    /// the undo history. Pruned after every edit, cleared when the document is replaced.
    selection: Selection,
    /// The note-input caret (F2.22a2a, ADR-0066 SI1): `Some` while note input is on. View state
    /// like the selection: never saved, never in the undo history (module `note_input`).
    caret: Option<Caret>,
    /// A voice chosen with Primary+Alt+2–4 that the caret's staff does not have yet (F2.22c2a,
    /// ADR-0066 precisions M1–M2): the next entry creates it. `None` when the caret's own voice
    /// is the one written into. View state like the caret.
    pending_voice: Option<PendingVoice>,
    /// The music copied last (F2C.01b, ADR-0070 CP10), for *Paste*; `None` until the first copy. It
    /// belongs to the window, not to the project: it stays when another one is opened (AO9).
    copied: Option<Arc<Fragment>>,
    /// The note a slur opened with S in note input starts on (F2.22f2, ADR-0066 precision AB8), until
    /// S closes it on a later note. The slur enters the document only then; leaving note input, or
    /// losing the note, forgets it. View state like the caret.
    open_slur: Option<EventId>,
    /// The duration of the next entry of note input (choice J9 of F2.22a2): a quarter note when
    /// the window opens, kept while it is open.
    input_value: InputValue,
    /// The language the interface is shown in now (F2.13).
    locale: Locale,
    /// The catalogues of [`MainWindow::locale`], loaded once and again at each change of language, for
    /// the dialogs formatted when shown (recovery, the automatic save's notices). Building them
    /// costs about 0.23 ms (Italian, release build, measured 2026-12-01); until the fourth
    /// codebase review (D1) every such dialog built them again. Shared through an `Rc` so a
    /// caller can hold them while it changes the window. `None` only if the catalogues
    /// cannot be loaded, which the program checked at start-up already.
    localizer: Option<Rc<Localizer>>,
    /// Where the user's languages come from (ADR-0053 LR2): the system's in the program
    /// ([`MainWindow::set_language_source`]), none in the tests and the screenshots (then en-US).
    languages: Box<dyn LanguageSource>,
    /// The date and time of day, for what is written with a date (the recovery copies' times, the
    /// age of an offered copy): the system's in the program, a fixed one in the tests
    /// ([`MainWindow::set_wall_clock`]). The window reads no clock of its own: the monotonic
    /// time is the interface's ([`Ui::now`], moved by `advance`), the date is this (sixth codebase
    /// review, P1.4: five direct reads of the clocks made some tests depend on the real time).
    wall_clock: fn() -> SystemTime,
    /// The interface language that *System language* means now: [`MainWindow::languages`] brought
    /// down to ours, read at start-up and again whenever *System language* is chosen
    /// (ADR-0053 LR4).
    system_locale: Locale,
    /// The menu bar (F2.11d2b), on Linux and Windows.
    menu_bar: Option<WidgetId>,
    /// What the system's bar needs (macOS only, F2.11e1), handed to the window when it asks.
    mac_menu: Option<MacMenu>,
    /// The program's actions (F2.11d1), `None` if their tables were wrong (the tests prevent it).
    actions: Option<ActionIds>,
    /// What the actions asked of the window, waiting for it ([`WindowApp::take_window_request`]).
    requests: VecDeque<WindowRequest>,
    /// The About dialog's texts, for `help.about` (F2.12a3b).
    about: AboutTexts,
    /// The Preferences' texts, for `edit.preferences` (F2.12a4a).
    preferences_texts: PreferencesTexts,
    /// The open Preferences, while they are open.
    preferences: Option<PreferencesView>,
    /// The labels of the playback values while the Playback section is shown, in
    /// `TuningValue::ALL`'s order (F2.12a4b2); empty otherwise.
    playback_labels: Vec<WidgetId>,
    /// The shortcut editor while the Keyboard section is shown (F2.12c1).
    shortcut_editor: Option<ShortcutEditor>,
    /// Who asked for the file chooser that is open (F2.12c2): its answer goes back there.
    chooser: Option<ChooserOwner>,
    /// The theme editor while the Appearance section is shown (F2.12b1).
    theme_editor: Option<ThemeEditor>,
    /// The language's drop-down while the Language section is shown (F2.13): its first value
    /// follows the system's language when that is read again.
    language_choice: Option<WidgetId>,
    /// The *Key signature…* dialog while it is open (F2.22d2b).
    key_dialog: Option<KeyDialog>,
    /// The *Insert measures…* dialog while it is open (F2.22b1).
    bars_dialog: Option<BarsDialog>,
    /// The *Time signature…* or the *Group beats…* dialog while it is open (F2.22b2).
    meter_dialog: Option<MeterDialog>,
    /// The *Measure properties…* dialog while it is open (F2.22b3).
    bar_dialog: Option<BarDialog>,
    /// The *Dynamic…* dialog while it is open (F2.22f1).
    dynamic_dialog: Option<DynamicDialog>,
    /// The *Instruments…* dialog while it is open (F2.22e2).
    instrument_dialog: Option<InstrumentDialog>,
    /// The open dialog of an instrument's names (F2.22e3b), if any.
    names_dialog: Option<NamesDialog>,
    /// The settings of the session (ADR-0050 DG6): the program hands its store in with
    /// [`MainWindow::attach_settings`]; until then (tests, screenshots) defaults that are never written.
    settings: SettingsStore,
    /// The file choosers' texts, for *Open* and *Save as* (F2.12a5a).
    files: FileTexts,
    /// The open project's texts (F2.12a5b).
    project_texts: ProjectTexts,
    /// The open project and its flow (F2.12a5b, ADR-0050 DG5): `None` only if the new document
    /// could not be made, which its constant values never cause (the tests check it); the file
    /// actions then do nothing, as the actions do without their tables.
    flow: Option<ProjectFlow>,
    /// The worker thread that reads and writes the project's files (ADR-0054 AR1, F2.14a): the
    /// flow's jobs go there, and their answers come back in [`WindowApp::advance`].
    worker: ProjectWorker,
    /// This process's recovery session (ADR-0054 AR3, AR5; F2.14b1): the program hands it in with
    /// [`MainWindow::attach_recovery`]; without one (no recovery directory, tests, screenshots) there is
    /// no automatic save.
    session: Option<Session>,
    /// The automatic save's timer (ADR-0054 AR4), with the interval of the settings.
    autosave: Autosave,
    /// The first failure of the automatic save not yet shown (ADR-0054 AR7): its error opens as
    /// soon as nothing else holds the user (`MainWindow::show_notices`, owner's choice B of F2.14b2b).
    autosave_failure: Option<CopyError>,
    /// Where this run keeps its recovery copies (F2.14b2b): the folder the Saving section names,
    /// or why automatic saving is not available; `None` until the program says (tests,
    /// screenshots).
    autosave_place: Option<AutosavePlace>,
    /// Whether the notice "Automatic saving isn't available" waits to be shown (ADR-0054 AR2,
    /// once per start).
    unavailable_notice: bool,
    /// The Saving section's switch, slider and sentence while it is shown (F2.14b2b).
    saving_widgets: Option<SavingWidgets>,
    /// The crashed session's copy offered at start-up (ADR-0054 AR6, F2.14b2a), locked by this
    /// process until it is answered; `None` when there is none, or once answered.
    offer: Option<Offer>,
    /// What went wrong while moving a recovered copy under this session (owner's choice C of
    /// F2.14b2a): the project stays recovered, the copy stays where it was; the program writes
    /// these to the standard error at exit (no log yet, ADR-0054 AR8).
    recovery_problems: Vec<IoFailure>,
}

/// A crashed session's copy offered at start-up, and where its question stands.
#[derive(Debug)]
struct Offer {
    /// The crashed session, still locked by this process.
    found: Found,
    /// Where the question stands.
    step: OfferStep,
}

/// Where the question about a crashed session's copy stands (ADR-0054 AR6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OfferStep {
    /// Not shown yet: it opens in the next batch, after the window has opened.
    Waiting,
    /// *Recover unsaved changes?* is open.
    Asking,
    /// *Recover* was answered: the copy is being read.
    Recovering,
    /// The error of a copy that cannot be read is open (*Discard* or *Later*).
    Unreadable,
}

impl MainWindow {
    /// The main window in `theme`'s density, text and shape tokens, with `texts`, its window
    /// named `window_title` for assistive technologies, its texts laid out with `faces`.
    ///
    /// # Why the theme is given here
    /// `WindowApp` does not receive the window's theme yet (who owns the widgets' theme is decided
    /// with the Preferences, F2.12); the colours, which follow the system, are applied by the
    /// renderer anyway (ADR-0039 D3), so only density, text and shapes come from here.
    #[must_use]
    pub fn new(faces: &Faces, theme: &Theme, window_title: &str, texts: &WindowTexts) -> Self {
        Self::with_decorations(faces, theme, window_title, texts, Decorations::System, None)
    }

    /// [`MainWindow::new`] for a window whose frame `decorations` draws (F2.11b2, ADR-0049 TB1): with
    /// [`Decorations::Own`] the menus go into our own title bar, with the window's buttons,
    /// instead of a menu bar under the system's frame. The window must be opened with the same
    /// answer ([`WindowOptions::decorations`](orchestra_ui::WindowOptions)). `button_layout` is
    /// GNOME's setting as [`orchestra_ui::button_layout`] read it (`None`: only Close); the
    /// program reads it, so the tests and the screenshots never depend on the desktop.
    #[must_use]
    pub fn with_decorations(
        faces: &Faces,
        theme: &Theme,
        window_title: &str,
        texts: &WindowTexts,
        decorations: Decorations,
        button_layout: Option<&str>,
    ) -> Self {
        // The menu bar (F2.11d2b), or our title bar holding it (F2.11b2), above the content.
        let mut ui = Ui::new(Flex::column(Space::None, Space::None), theme, faces.clone());
        ui.set_title(window_title);
        let frame = Frame::new(texts, window_title, decorations, button_layout);
        let (actions, menu_bar, score_area) = frame_window(&mut ui, &frame);
        let mut window = Self {
            ui,
            score_area,
            notation: None,
            selection: Selection::default(),
            caret: None,
            pending_voice: None,
            copied: None,
            open_slur: None,
            input_value: InputValue::START,
            locale: texts.locale,
            localizer: Localizer::new(texts.locale).ok().map(Rc::new),
            languages: Box::new(FixedLanguages::default()),
            system_locale: Locale::EnUs,
            wall_clock: SystemTime::now,
            actions,
            requests: VecDeque::new(),
            about: texts.about.clone(),
            preferences_texts: texts.preferences.clone(),
            key_dialog: None,
            bars_dialog: None,
            meter_dialog: None,
            bar_dialog: None,
            dynamic_dialog: None,
            instrument_dialog: None,
            names_dialog: None,
            preferences: None,
            playback_labels: Vec::new(),
            shortcut_editor: None,
            chooser: None,
            theme_editor: None,
            language_choice: None,
            settings: SettingsStore::with(orchestra_io::settings::Settings::default(), None),
            files: texts.files.clone(),
            project_texts: texts.project.clone(),
            flow: OpenProject::new().ok().map(ProjectFlow::new),
            worker: ProjectWorker::new(),
            session: None,
            autosave: Autosave::new(orchestra_io::settings::AutosaveSettings::default()),
            autosave_failure: None,
            autosave_place: None,
            unavailable_notice: false,
            saving_widgets: None,
            offer: None,
            recovery_problems: Vec::new(),
            menu_bar,
            mac_menu: MacMenu::new(actions, texts, window_title),
        };
        // *System language* names en-US until the program hands in the system's languages.
        window
            .preferences_texts
            .set_system_language(window.system_locale);
        // The Preferences' text fields get the editing context menu (F2.21a1).
        window
            .preferences_texts
            .set_field_menu(window.actions.as_ref().map(actions::field_menu));
        // The notation view of the project the window starts with (F2.21a2), its accessibility
        // texts in the window's language.
        if let Some(flow) = window.flow.as_ref() {
            window.notation = NotationView::new(
                &mut window.ui,
                score_area,
                flow.project().editor().document(),
                faces.clone(),
            );
        }
        if let (Some(flow), Some(notation)) = (window.flow.as_ref(), window.notation.as_mut()) {
            // A new project has no instrument: the view says how to add one (F2.22e2).
            let document = flow.project().editor().document();
            notation.offer_instruments(&mut window.ui, document, window.localizer.as_deref());
            notation.set_texts(&mut window.ui, window.localizer.as_deref());
        }
        // The window is named after the project from the start: "Untitled — Orchestra".
        window.refresh_title();
        window
    }

    /// The notation view (F2.21a2, ADR-0061), to read it (tests, screenshots).
    #[must_use]
    pub const fn notation(&self) -> Option<&NotationView> {
        self.notation.as_ref()
    }

    /// Runs `command` on the open project's document through its editor (ADR-0026: one undo
    /// history) and makes the notation view follow it (ADR-0061 NV1): the path every edit from
    /// the interface takes from F2.22 on; today the tests and the screenshots use it.
    ///
    /// Answers how many systems the view placed again (`Some(0)` without a view), or `None` for a
    /// window without a project (never in practice: its new document is made from constants).
    ///
    /// # Errors
    /// The editor's, when the command is refused (nothing changed then).
    pub fn execute(
        &mut self,
        command: &Command,
        list: &mut DisplayList,
    ) -> Result<Option<usize>, CommandError> {
        // The same path as an entry of note input (module `note_input`).
        self.run_edit(command, list)
    }

    /// Places the notation view's waiting systems that are in sight (F2.21b, EG6, L3:
    /// [`NotationView::follow`]), after anything that may have scrolled, zoomed, resized or
    /// replaced the view. Nothing without a view or a project; O(log systems) when nothing in
    /// sight waits.
    pub(super) fn follow_view(&mut self, list: &mut DisplayList) {
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            let _ = notation.follow(
                &mut self.ui,
                list,
                flow.project().editor().document(),
                self.localizer.as_deref(),
            );
        }
    }

    /// Whether the notation view has systems waiting to be placed (F2.21b L4): the window then
    /// wakes itself up at once to place some ([`Self::view_work`]).
    pub(super) fn view_waiting(&self) -> bool {
        // A sentence of the screen reader waiting for its update (F2.21c2b2a) wakes it too.
        self.flow.is_some()
            && self
                .notation
                .as_ref()
                .is_some_and(|notation| notation.waiting() > 0 || notation.reading_waiting())
    }

    /// One call of the notation view's idle work (F2.21b L4, [`NotationView::work`]): a few
    /// waiting systems placed, the nearest to the view first.
    pub(super) fn view_work(&mut self, list: &mut DisplayList) {
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            // The screen reader's sentence first (F2.21c2b2a): the update without a name went
            // with the last frame, this one carries the sentence.
            notation.say_waiting(&mut self.ui, list);
            let _ = notation.work(
                &mut self.ui,
                list,
                flow.project().editor().document(),
                self.localizer.as_deref(),
            );
        }
    }

    /// Places every waiting system of the notation view now (F2.21b L6,
    /// [`NotationView::finish`]): the screenshots' scenes and the tests call it to see the score
    /// as it is once the idle work is over. Nothing without a view or a project.
    pub fn finish_view(&mut self, list: &mut DisplayList) {
        if let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) {
            let _ = notation.finish(
                &mut self.ui,
                list,
                flow.project().editor().document(),
                self.localizer.as_deref(),
            );
        }
    }

    /// What the window has selected (F2.21c2a, ADR-0063 SL3).
    #[must_use]
    pub const fn selection(&self) -> &Selection {
        &self.selection
    }

    /// Changes the selection by `click` (F2.21c2a, ADR-0063 SL2) and shows it. The press that made
    /// the click gave the keyboard focus to the view's column of pages (the interface focuses the
    /// first focusable widget above a press, F2.21c2b1), so Escape and the arrows go to it; the
    /// focus so given is not visible (ADR-0064 KS6: no ring after a click). The rules:
    ///
    /// | Click | on an object | on a bar's empty part (or its barline) | on nothing, or Escape |
    /// |---|---|---|---|
    /// | plain | the object alone | that bar on that staff | clears |
    /// | Primary (Ctrl, ⌘) | adds or removes the object | nothing | nothing |
    /// | Shift | extends a range to its bar; without a range, the object alone | extends the range to that bar | nothing |
    ///
    /// Nothing without a project. O(selected objects) besides the view's recording.
    pub fn score_click(&mut self, click: ScoreClick) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let extending = click.extend && self.selection.range().is_some();
        match click.hit {
            None => {
                if !click.toggle && !click.extend {
                    self.selection.clear();
                }
            }
            Some(hit) => match hit.object {
                // An object, unless Shift extends a range (then its bar counts).
                Some(raw) if !extending => {
                    let object = document.selectable(raw);
                    if click.toggle {
                        self.selection.toggle(object);
                    } else {
                        self.selection.select_only(object);
                    }
                }
                _ => {
                    if click.extend {
                        self.selection.extend_to(hit.cell);
                    } else if !click.toggle {
                        // Every bar of a two- or four-bar repeat sign (F2.22g, AG9).
                        self.selection.select_bar_or_sign(document, hit.cell);
                    }
                }
            },
        }
        if let Some(notation) = self.notation.as_mut() {
            let changed = notation.show_selection(
                &mut self.ui,
                document,
                &self.selection,
                self.localizer.as_deref(),
            );
            // The message about an earlier command is out of date (F2.22h, W4).
            if changed {
                self.ui.hide_toast();
            }
        }
    }

    /// Moves the selection from the keyboard by `step` (F2.21c2b1, ADR-0064 KS2–KS5;
    /// [`Selection::navigate`]), shows it, and scrolls the view, as little as possible, so the
    /// moved end of the selection is in sight (the cursor's bar: the last object's, or a range's
    /// focus). With nothing selected, ← and → start from the first bar in sight. Nothing without a
    /// project or a view.
    ///
    /// # Cost
    /// The move (O(staves + bars skipped + events of a bar)), the view's
    /// [`NotationView::show_selection`] (the systems in sight recorded again) and, when the view
    /// scrolls, a scroll step's arrangement at the next layout. Measured by the benchmark
    /// `arrow_step` (`notation_view`).
    pub fn score_move(&mut self, step: Move) {
        let (Some(flow), Some(notation)) = (self.flow.as_ref(), self.notation.as_mut()) else {
            return;
        };
        let document = flow.project().editor().document();
        let in_sight = notation
            .first_bar_in_sight(&self.ui)
            .and_then(|bar| u32::try_from(bar).ok())
            .map(BarIndex::new);
        if !self.selection.navigate(document, step, in_sight) {
            return;
        }
        let changed = notation.show_selection(
            &mut self.ui,
            document,
            &self.selection,
            self.localizer.as_deref(),
        );
        // The message about an earlier command is out of date (F2.22h, W4).
        if changed {
            self.ui.hide_toast();
        }
        if let Some(bar) = cursor_bar(document, &self.selection) {
            let _ = notation.reveal_bar(&mut self.ui, bar);
        }
    }

    /// Zooms the notation view by `request` (F2.21a2, ADR-0061 NV3–NV4); nothing without a view.
    pub fn zoom(&mut self, request: ZoomRequest) {
        if let Some(notation) = self.notation.as_mut() {
            let _ = notation.zoom_by(&mut self.ui, request);
        }
    }

    /// Sets the notation view's zoom to *Actual size*, 100 % (F2.21a2, ADR-0061 NV4), keeping the
    /// viewport's centre still.
    pub fn actual_size(&mut self) {
        if let Some(notation) = self.notation.as_mut() {
            let _ = notation.zoom_to(&mut self.ui, ACTUAL_SIZE, None);
        }
    }

    /// The program's actions (F2.11d1), if their tables were valid.
    #[must_use]
    pub const fn actions(&self) -> Option<ActionIds> {
        self.actions
    }

    /// The interface, to read its widgets (tests, screenshots).
    #[must_use]
    pub const fn ui(&self) -> &Ui<WindowMessage> {
        &self.ui
    }

    /// The interface, to drive it from the screenshots' scenes and the tests (focus a widget,
    /// open a menu).
    pub const fn ui_mut(&mut self) -> &mut Ui<WindowMessage> {
        &mut self.ui
    }

    /// The score area under the menu bar (F2.21a1): where the notation view arrives (F2.21a2).
    #[must_use]
    pub const fn score_area(&self) -> WidgetId {
        self.score_area
    }

    /// The menu bar (F2.11d2b): `None` on macOS, where the system's bar is used instead (F2.11e).
    #[must_use]
    pub const fn menu_bar(&self) -> Option<WidgetId> {
        self.menu_bar
    }

    /// Hands the program's settings store in (ADR-0050 DG6, F2.12a4a): the Preferences change
    /// it, and the window wakes to write it ([`WindowApp::next_wakeup`]). What it holds applies at
    /// once (F2.12a4b1): the cursor's blink, the modifier of fine adjustment and the user's
    /// shortcuts (ADR-0048 AM7; the menus and their shortcuts' texts follow the registry). Its
    /// theme was given to the window when it opened, its language to the texts before this.
    /// Answers what in the settings could not be used (a shortcut that cannot be read, a conflict),
    /// for the program to report (choice S4 of F2.12a2: the standard error, no log yet).
    pub fn attach_settings(&mut self, store: SettingsStore) -> Vec<SettingsProblem> {
        let settings = store.settings();
        // The automatic save's switch and interval (ADR-0054 AR4, settings version 2).
        self.autosave.set(settings.autosave, self.ui.now());
        self.ui.set_caret_blink(settings.caret_blink);
        self.ui
            .set_fine_modifier(fine_modifier_from_settings(settings.fine_modifier));
        let mut problems = Vec::new();
        // The playback values are read once here only to report the ones out of range: the
        // tuning itself is read from the settings when needed (`MainWindow::tuning`).
        let _ = crate::settings::convert::tuning_from_settings(&settings.playback, &mut problems);
        if let Some(registry) = self.ui.actions_mut() {
            apply_settings_shortcuts(&settings.shortcuts, registry, &mut problems);
        }
        self.settings = store;
        problems
    }

    /// Hands in where the user's languages come from (ADR-0053 LR2): the program gives the
    /// system's ([`orchestra_ui::SystemLanguages`]); until then (tests, screenshots) there are
    /// none, and *System language* means en-US. They are read at once, so *System language*
    /// names the language they give, and again whenever *System language* is chosen (LR4).
    pub fn set_language_source(&mut self, languages: Box<dyn LanguageSource>) {
        self.languages = languages;
        self.system_locale = self.languages.locale();
        self.preferences_texts
            .set_system_language(self.system_locale);
    }

    /// The language the interface is shown in now (F2.13).
    #[must_use]
    pub const fn locale(&self) -> Locale {
        self.locale
    }

    /// The language *System language* means now (ADR-0053 LR4).
    #[must_use]
    pub const fn system_locale(&self) -> Locale {
        self.system_locale
    }

    /// A language was chosen in the Preferences (F2.13): `Some` for one of the six, `None` for
    /// *System language*, whose languages are read again first (ADR-0053 LR4; the drop-down's
    /// first value follows what they give now). The interface changes only when the language does.
    fn language_chosen(&mut self, choice: Option<Locale>, list: &mut DisplayList) {
        let locale = choice.unwrap_or_else(|| {
            let system = self.languages.locale();
            if system != self.system_locale {
                self.system_locale = system;
                self.preferences_texts.set_system_language(system);
                // The drop-down is rebuilt below anyway when the language changes; when it does
                // not, only its first value's text changes.
                if let Some(choice) = self.language_choice
                    && let Some(drop_down) = self.ui.widget_mut::<DropDown<WindowMessage>>(choice)
                {
                    let selected = drop_down.selected();
                    drop_down.set_values(self.preferences_texts.languages.clone(), selected);
                    self.ui.request_layout(choice);
                    self.ui.frame(list);
                }
            }
            system
        });
        // A catalogue fails to load only if the build is broken (the catalogues' tests prevent
        // it): the interface then stays in the language it has.
        let _ = self.set_language(locale, list);
    }

    /// Shows the whole interface in `locale` from now on (F2.13, ADR-0053 LR1), while the program
    /// runs, and answers whether it did: `Ok(false)` when it is already in `locale`, or when a
    /// dialog other than the Preferences or a file chooser is open (the language is chosen in
    /// the Preferences, where neither can be open; a question waiting for its answer would be
    /// lost if it were closed, so the change waits for the user instead).
    ///
    /// # What happens
    /// 1. The texts are made in `locale` from its catalogue ([`WindowTexts::new`]).
    /// 2. The Preferences, if open, close; the actions' registry gets its new names, mnemonics
    ///    and key names in place ([`ActionTexts::apply`]): the user's shortcuts and the actions'
    ///    states stay as they are, so the menus and the shortcut texts follow.
    /// 3. The menu bar is renamed in place ([`Ui::set_menu_bar_model`]), and our title bar's
    ///    buttons ([`Ui::set_window_button_names`]); on macOS the window builds the system's bar
    ///    again ([`WindowRequest::RebuildSystemMenu`]).
    /// 4. The window title follows the open project in the new language. The notation view is
    ///    drawn from the document (ADR-0053 LR1) and stays as it is, zoom and scrolling included;
    ///    only its accessibility node's name and description are formatted again (F2.21a2).
    /// 5. The Preferences open again on the section they showed, the focus on the language's
    ///    drop-down when they showed Language.
    ///
    /// The open project, its undo history, the settings, the theme and the registry are never
    /// touched: they are the model and the settings, which the interface only shows.
    ///
    /// # Errors
    /// The localizer's, if `locale`'s catalogue cannot be loaded or a message is missing (the
    /// catalogues' parity tests prevent both); the interface is then left as it was.
    ///
    /// # Cost
    /// One catalogue parsed (two with en-US's fallback), every text formatted once, and the
    /// interface's widgets made again and laid out: measured by the benchmark `language` of this
    /// crate against the 50 ms budget from input to frame (CLAUDE.md §5).
    pub fn set_language(
        &mut self,
        locale: Locale,
        list: &mut DisplayList,
    ) -> Result<bool, I18nError> {
        if locale == self.locale {
            return Ok(false);
        }
        let preferences = self.preferences.map(|view| view.panel);
        let other_dialog = self.ui.dialogs().any(|dialog| Some(dialog) != preferences);
        if other_dialog || self.chooser.is_some() {
            return Ok(false);
        }
        let localizer = Localizer::new(locale)?;
        let texts = WindowTexts::new(&localizer)?;
        self.retranslate(&texts, list);
        self.locale = locale;
        // The catalogues just built serve the dialogs formatted later (D1 of the fourth review).
        self.localizer = Some(Rc::new(localizer));
        // The notation view's accessibility texts in the new language (F2.21a2, ADR-0061 NV6).
        if let Some(notation) = self.notation.as_ref() {
            notation.set_texts(&mut self.ui, self.localizer.as_deref());
            self.ui.frame(list);
        }
        Ok(true)
    }

    /// Steps 2–5 of [`MainWindow::set_language`] with `texts`.
    fn retranslate(&mut self, texts: &WindowTexts, list: &mut DisplayList) {
        // The Preferences go first, so their widgets never point at texts of the old language;
        // the section is remembered to open them again on it.
        let reopen = self.preferences.map(|view| view.section);
        if let Some(view) = self.preferences {
            // Fails only for a dialog that is not open: it is, `preferences` says so.
            ok_or_bug(self.ui.close_dialog(view.panel, list));
        }
        self.forget_preferences();
        // The registry renamed in place: names, mnemonics, the keys' names in shortcuts.
        if let Some(registry) = self.ui.actions_mut() {
            texts.actions.apply(registry);
        }
        if let Some(ids) = self.actions {
            self.ui
                .set_menu_bar_model(&actions::menu_bar(&ids, &texts.actions), list);
        }
        self.ui.set_window_button_names(&texts.window_buttons);
        // The texts the window keeps for later (dialogs, choosers, the window title).
        self.about = texts.about.clone();
        self.preferences_texts = texts.preferences.clone();
        self.preferences_texts
            .set_system_language(self.system_locale);
        self.preferences_texts
            .set_field_menu(self.actions.as_ref().map(actions::field_menu));
        self.files = texts.files.clone();
        self.project_texts = texts.project.clone();
        self.refresh_title();
        // macOS: the system's bar is built again from the new model (the window asks
        // `system_menu`, which reads `mac_menu`).
        self.mac_menu = MacMenu::new(self.actions, texts, &texts.app_name);
        if self.mac_menu.is_some() {
            self.requests.push_back(WindowRequest::RebuildSystemMenu);
        }
        if let Some(section) = reopen {
            self.open_preferences(section, list);
        }
        self.ui.frame(list);
    }

    /// Opens the Preferences on `section` and keeps what they show (F2.12a4a; on a section other
    /// than the first after a change of language, F2.13). Fails only if the interface's own tree
    /// is inconsistent: the Preferences then stay closed, and the user opens them again.
    fn open_preferences(&mut self, section: Section, list: &mut DisplayList) {
        let closed_by = self.actions.map(|ids| ids.preferences);
        let appearance = self.ui.appearance();
        if let Ok((view, widgets)) = preferences::open_preferences(
            &mut self.ui,
            &self.preferences_texts,
            (self.settings.settings(), self.autosave_place.as_ref()),
            (section, closed_by),
            appearance,
            list,
        ) {
            self.preferences = Some(view);
            self.playback_labels = widgets.playback_labels;
            self.shortcut_editor = widgets.keyboard;
            self.theme_editor = widgets.theme;
            self.language_choice = widgets.language;
            self.saving_widgets = widgets.saving;
        }
    }

    /// Forgets the Preferences' widgets: they closed, or are about to be built again.
    fn forget_preferences(&mut self) {
        self.preferences = None;
        self.saving_widgets = None;
        self.playback_labels.clear();
        self.shortcut_editor = None;
        self.theme_editor = None;
        self.language_choice = None;
    }

    /// Takes the settings store back (at exit, to close it: `SettingsStore::close`), leaving
    /// defaults that are never written.
    pub fn take_settings(&mut self) -> SettingsStore {
        std::mem::replace(
            &mut self.settings,
            SettingsStore::with(orchestra_io::settings::Settings::default(), None),
        )
    }

    /// The settings of the session.
    #[must_use]
    pub const fn settings(&self) -> &SettingsStore {
        &self.settings
    }

    /// Acts on the widgets' messages (ADR-0045 WA7): the actions, the dialogs' answers, the
    /// Preferences' changes, each handed to the part it concerns once the queue is drained.
    fn handle_messages(&mut self, list: &mut DisplayList) {
        let mut about = false;
        let mut open_preferences = false;
        // The steps of the open project (F2.12a5b), run after the queue is drained (they open
        // dialogs and choosers, which borrow the interface), in the order they came.
        let mut steps: Vec<ProjectInput> = Vec::new();
        // The Preferences' changes, applied after the queue is drained (it borrows the interface).
        let mut changes = Vec::new();
        // The shortcut editor's messages (F2.12c1), likewise.
        let mut keyboard = Vec::new();
        // The theme editor's messages (F2.12b1), likewise.
        let mut theme = Vec::new();
        // The answers about a crashed session's copy (F2.14b2a), likewise.
        let mut recovery = Vec::new();
        // The notation view's zooms (F2.21a2), likewise: `None` is *Actual size*.
        let mut zooms: Vec<Option<ZoomRequest>> = Vec::new();
        // What the score asked (F2.21c2a clicks, F2.21c2b1 moves, F2.22a2a Escape and note
        // input), likewise, in the one order they came (`note_input::ScoreInput`).
        let mut inputs: Vec<ScoreInput> = Vec::new();
        // The score took the keyboard focus in this batch (F2.21c2b2a, ADR-0065 RD2).
        let mut score_focused = false;
        for message in self.ui.take_messages() {
            match message {
                WindowMessage::Preferences(message) => changes.push(message),
                WindowMessage::Keyboard(message) => keyboard.push(message),
                WindowMessage::Theme(message) => theme.push(message),
                WindowMessage::SaveChanges(answer) => steps.push(ProjectInput::SaveChanges(answer)),
                WindowMessage::Replace(replace) => steps.push(ProjectInput::Replace(replace)),
                WindowMessage::Recovery(answer) => recovery.push(answer),
                // Primary+wheel over the score (F2.21a2): applied once the queue is drained, it
                // only changes the view (the interface lays it out at the next frame).
                WindowMessage::Zoom(request) => zooms.push(Some(request)),
                message @ (WindowMessage::Key(_)
                | WindowMessage::Dynamic(_)
                | WindowMessage::Bars(_)
                | WindowMessage::Meter(_)
                | WindowMessage::Bar(_)
                | WindowMessage::OpenObject(_)
                | WindowMessage::Instruments(_)
                | WindowMessage::Names(_)
                | WindowMessage::OpenNames(_)
                | WindowMessage::OpenInstruments
                | WindowMessage::ScoreClick(_)
                | WindowMessage::ScoreMove(_)
                | WindowMessage::ScoreEscape
                | WindowMessage::ScorePitch(_)
                | WindowMessage::ScoreBreak) => inputs.extend(note_input::score_message(
                    &mut self.dynamic_dialog,
                    &mut self.names_dialog,
                    &mut self.bars_dialog,
                    message,
                )),
                WindowMessage::ScoreFocused => score_focused = true,
                // Full screen asks the window (F2.11d1), About opens its dialog (F2.12a3b), the
                // file actions and Quit go through the open project (F2.12a5b: Quit asks about
                // unsaved changes first); the other actions are disabled until they exist, so
                // their messages never come.
                WindowMessage::Action(id) => {
                    if let Some(ids) = self.actions {
                        if id == ids.quit {
                            steps.push(ProjectInput::Close);
                        } else if id == ids.full_screen {
                            self.requests.push_back(WindowRequest::ToggleFullScreen);
                        } else if id == ids.zoom_in || id == ids.zoom_out {
                            // The menu's zoom keeps the viewport's centre still (NV4).
                            let steps = if id == ids.zoom_in { 1 } else { -1 };
                            zooms.push(Some(ZoomRequest {
                                steps,
                                anchor: None,
                            }));
                        } else if id == ids.actual_size {
                            zooms.push(None);
                        } else if id == ids.about {
                            about = true;
                        } else if id == ids.preferences {
                            open_preferences = true;
                        } else if id == ids.new {
                            steps.push(ProjectInput::New);
                        } else if id == ids.open {
                            steps.push(ProjectInput::Open);
                        } else if id == ids.save {
                            steps.push(ProjectInput::Save);
                        } else if id == ids.save_as {
                            steps.push(ProjectInput::SaveAs);
                        } else if let Some(step) = notation_move(&ids, id) {
                            inputs.push(ScoreInput::Move(step));
                        } else if let Some(step) = input_step(&ids, id) {
                            // Note input's keys, Undo and Redo (F2.22a2a).
                            inputs.push(ScoreInput::Input(step));
                        }
                    }
                }
                _ => {}
            }
        }
        for change in changes {
            self.preference_changed(change, list);
        }
        for message in keyboard {
            self.keyboard_message(message, list);
        }
        for message in theme {
            self.theme_message(message, list);
        }
        for answer in recovery {
            self.recovery_answer(answer, list);
        }
        for zoom in zooms {
            match zoom {
                Some(request) => self.zoom(request),
                None => self.actual_size(),
            }
        }
        self.score_inputs(inputs, score_focused, list);
        self.open_asked(about, open_preferences, list);
        // The flow ignores a command while a question or a chooser is open (and the interface's
        // modal layers keep it from coming), so a batch with two shortcuts runs only the first.
        for input in steps {
            self.project_step(|flow| input.run(flow), list);
        }
    }

    /// Opens what a batch of messages asked for: the About dialog, the Preferences.
    fn open_asked(&mut self, about: bool, preferences: bool, list: &mut DisplayList) {
        // A dialog blocks the menus and the shortcuts while it is open (ADR-0050 DG1), so About
        // cannot be asked twice; `open_dialog` fails only if the interface's own tree is
        // inconsistent, and then the dialog is simply not shown.
        if about {
            ok_or_bug(
                self.ui
                    .open_dialog(about_dialog(&self.about, WindowMessage::AboutClosed), list),
            );
        }
        // The Preferences (F2.12a4a): open once at a time; their own shortcut closes them while
        // they are open (the interface turns it into their Escape), so it never comes here then.
        if preferences && self.preferences.is_none() {
            self.open_preferences(Section::Appearance, list);
        }
    }
}

/// The move of the selection the notation view's action `id` asks for (F2.21c2b1, ADR-0064 KS2),
/// if it is one of them. O(1).
fn notation_move(ids: &ActionIds, id: ActionId) -> Option<Move> {
    use orchestra_core_model::Direction::{Next, Previous};
    Some(if id == ids.previous_bar {
        Move::Bar(Previous)
    } else if id == ids.next_bar {
        Move::Bar(Next)
    } else if id == ids.extend_previous_bar {
        Move::ExtendBar(Previous)
    } else if id == ids.extend_next_bar {
        Move::ExtendBar(Next)
    } else if id == ids.note_up {
        Move::Vertical(Previous)
    } else if id == ids.note_down {
        Move::Vertical(Next)
    } else if id == ids.first_event {
        Move::First
    } else if id == ids.last_event {
        Move::Last
    } else {
        return None;
    })
}

/// The index of the bar the selection's moved end is in (F2.21c2b1): the last object's bar for a
/// note or an event, a range's focus; `None` for nothing or another kind of object (the view then
/// does not scroll). O(1) average plus the scan of a chunk.
fn cursor_bar(document: &Document, selection: &Selection) -> Option<usize> {
    let bar = if let Some(range) = selection.range() {
        range.focus.bar
    } else {
        match selection.objects().last()? {
            Selected::Event(event) => document.event(*event)?.bar(),
            Selected::Note(note) => document.note(*note)?.0.bar(),
            Selected::Meter(bar) => *bar,
            Selected::Object(_) => return None,
        }
    };
    usize::try_from(document.bars().index_of(bar)?.get()).ok()
}

/// Who asked for the open file chooser (F2.12c2, ADR-0051 SF6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChooserOwner {
    /// The open project: *Open*, *Save*, *Save as* (F2.12a5b).
    Project,
    /// The shortcut editor: *Import…*, *Export…*.
    Shortcuts,
    /// The theme editor: *Import…*, *Export…* (F2.12b2b, ADR-0052 TF6).
    Theme,
}

/// `time` in whole seconds since the Unix epoch (0 for a clock set before 1970), as the recovery
/// description records it (ADR-0054 AR3). O(1).
fn unix_seconds(time: SystemTime) -> u64 {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// A step of the open project asked by a message, run once the message queue is drained.
#[derive(Debug, Clone, Copy)]
enum ProjectInput {
    /// *New*.
    New,
    /// *Open*.
    Open,
    /// *Save*.
    Save,
    /// *Save as*.
    SaveAs,
    /// Quit.
    Close,
    /// An answer to "Save the changes?".
    SaveChanges(SaveAnswer),
    /// An answer to "Replace it?".
    Replace(bool),
}

impl ProjectInput {
    /// Runs the step on `flow`.
    fn run(self, flow: &mut ProjectFlow) -> Option<ProjectEffect> {
        match self {
            Self::New => flow.new_project(),
            Self::Open => flow.open(),
            Self::Save => flow.save(),
            Self::SaveAs => flow.save_as(),
            Self::Close => flow.close(),
            Self::SaveChanges(answer) => flow.save_answer(answer),
            Self::Replace(replace) => flow.replace_answer(replace),
        }
    }
}
