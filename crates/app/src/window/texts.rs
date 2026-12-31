// SPDX-License-Identifier: GPL-3.0-or-later

//! The main window's messages and texts (see the parent module).

use orchestra_i18n::{I18nError, Locale, Localizer};
use orchestra_ui::{ActionId, MenuModel, Platform, SystemTexts, WindowButtonNames};

use crate::about::AboutTexts;
use crate::actions::{self, ActionIds, ActionTexts};
use crate::bar_dialog::BarMessage;
use crate::bars_dialog::BarsMessage;
use crate::dynamic_dialog::DynamicMessage;
use crate::files::{FileTexts, ProjectTexts};
use crate::instrument_dialog::InstrumentMessage;
use crate::key_dialog::KeyMessage;
use crate::meter_dialog::MeterMessage;
use crate::names_dialog::NamesMessage;
use crate::notation::{ScoreClick, ZoomRequest};
use crate::preferences::{KeyboardMessage, PreferencesMessage, PreferencesTexts, ThemeMessage};
use crate::project::SaveAnswer;
use crate::recovery::RecoveryAnswer;
use orchestra_core_model::Move;

/// The messages of the main window's widgets (ADR-0045 WA7).
#[derive(Debug, Clone, PartialEq)]
pub enum WindowMessage {
    /// An action ran from its shortcut (ADR-0048 AM4, F2.11d1).
    Action(ActionId),
    /// The About dialog's *Close* was pressed (F2.12a3b): the dialog closes by itself, nothing
    /// else to do.
    AboutClosed,
    /// A control of the Preferences changed, or they closed (F2.12a4a).
    Preferences(PreferencesMessage),
    /// The *OK* of the error "Files can't be chosen" was pressed (F2.12a5a): the dialog closes
    /// by itself, nothing else to do.
    FileErrorClosed,
    /// An answer to "Save the changes?" (F2.12a5b, ADR-0050 DG5).
    SaveChanges(SaveAnswer),
    /// An answer to "Replace it?" (F2.12a5b): `true` for *Replace*.
    Replace(bool),
    /// The *OK* of an error of the open project (F2.12a5b): the dialog closes by itself.
    ProjectErrorClosed,
    /// An answer to the question about a crashed session's copy, or to the error of a copy that
    /// cannot be read (ADR-0054 AR6, F2.14b2a).
    Recovery(RecoveryAnswer),
    /// The shortcut editor of the Preferences' Keyboard section (F2.12c1).
    Keyboard(KeyboardMessage),
    /// The theme editor of the Preferences' Appearance section (F2.12b1).
    Theme(ThemeMessage),
    /// A control or a button of the *Key signature…* dialog (F2.22d2b).
    Key(KeyMessage),
    /// The field or a button of the *Dynamic…* dialog (F2.22f1).
    Dynamic(DynamicMessage),
    /// The field, a place or a button of the *Insert measures…* dialog (F2.22b1).
    Bars(BarsMessage),
    /// A control or a button of the *Time signature…* dialog, or of *Group beats…* (F2.22b2).
    Meter(MeterMessage),
    /// A control or a button of the *Measure properties…* dialog (F2.22b3).
    Bar(BarMessage),
    /// A double click on an object of the score, by the ID its items carry (F2.22b2, ADR-0066
    /// AH9): a time signature opens its dialog, anything else nothing.
    OpenObject(std::num::NonZeroU64),
    /// A control or a button of the *Instruments…* dialog (F2.22e2).
    Instruments(InstrumentMessage),
    /// A field or a button of the dialog that changes an instrument's names (F2.22e3b).
    Names(NamesMessage),
    /// A double click on an instrument's name in the score (F2.22e3b, ADR-0068 AC8): open that
    /// dialog on the instrument this staff belongs to.
    OpenNames(orchestra_core_model::StaffId),
    /// The *Instruments…* button of the notice an empty score shows (F2.22e2, ADR-0068 AA6): it
    /// opens the dialog, as the action does.
    OpenInstruments,
    /// Primary+wheel over the score (F2.21a2, ADR-0061 NV4): zoom the notation view.
    Zoom(ZoomRequest),
    /// A click on the score or on nothing (F2.21c2a, ADR-0063 SL2): change the window's
    /// selection.
    ScoreClick(ScoreClick),
    /// Escape in the view (F2.22a2a, choice J3): it leaves note input when note input is on, and
    /// clears the selection otherwise (ADR-0063 SL2), so a second Escape clears it.
    ScoreEscape,
    /// ↑ or ↓ in the view with notes selected (F2.22a2b, precision K1): the selected notes a
    /// semitone up or down. Without notes the keys scroll, and this never comes.
    ScorePitch(orchestra_core_model::PitchShift),
    /// Enter in the view with something selected (F2.22d1, ADR-0066 precision U7): a system break
    /// after the selected music, or no longer. Enter is a fixed key (ADR-0048 AM8), so it comes
    /// as the score's own message and not as the action *System break*, which does the same.
    ScoreBreak,
    /// A fixed key of the score (an arrow, Shift+arrow) moved the selection (F2.21c2b1, ADR-0064
    /// KS2); the actions with Primary or Alt come as [`WindowMessage::Action`].
    ScoreMove(Move),
    /// The score's column of pages took the keyboard focus (F2.21c2b2a, ADR-0065 RD2): when it
    /// came from the keyboard, the reader says the selection again.
    ScoreFocused,
}

/// The texts of the main window, from the catalogues (CLAUDE.md §7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WindowTexts {
    /// The language these texts are in (F2.13): the window compares it with a newly
    /// chosen one, so choosing the language already shown rebuilds nothing.
    pub locale: Locale,
    /// `app-name`: the program's name, the system menu's application menu title (macOS).
    pub app_name: String,
    /// The actions' and the keys' names, for the registry (F2.11d2a).
    pub actions: ActionTexts,
    /// The names of macOS's own menu items (F2.11e2); unused on Linux and Windows.
    pub system: SystemTexts,
    /// The names of our title bar's window buttons (F2.11b2), used only where the system draws
    /// no frame.
    pub window_buttons: WindowButtonNames,
    /// The About dialog's texts (F2.12a3b).
    pub about: AboutTexts,
    /// The Preferences' texts (F2.12a4a).
    pub preferences: PreferencesTexts,
    /// The file choosers' texts (F2.12a5a).
    pub files: FileTexts,
    /// The open project's texts: the window title, the questions, the errors (F2.12a5b).
    pub project: ProjectTexts,
}

impl WindowTexts {
    /// The texts in `localizer`'s language.
    ///
    /// # Errors
    /// The localizer's error if a message is missing (the catalogues' parity tests prevent it).
    pub fn new(localizer: &Localizer) -> Result<Self, I18nError> {
        // The actions' texts first: the Preferences write the modifiers' names with their keys.
        let actions = actions::action_texts(localizer)?;
        Ok(Self {
            locale: localizer.locale(),
            app_name: localizer.format("app-name", None)?,
            actions: actions.clone(),
            system: actions::system_texts(localizer)?,
            window_buttons: WindowButtonNames {
                close: localizer.format("window-close", None)?,
                maximize: localizer.format("window-maximize", None)?,
                restore: localizer.format("window-restore", None)?,
                minimize: localizer.format("window-minimize", None)?,
            },
            about: AboutTexts::new(localizer)?,
            preferences: PreferencesTexts::new(localizer, Platform::CURRENT, actions.keys())?,
            files: FileTexts::new(localizer)?,
            project: ProjectTexts::new(localizer)?,
        })
    }
}

/// What macOS's system menu bar is built from (F2.11e1, F2.11e2): kept by the main window on
/// macOS only, `None` elsewhere (the drawn bar is used there).
#[derive(Debug)]
pub(super) struct MacMenu {
    /// The menus: the same model as the drawn bar of Linux and Windows.
    pub(super) model: MenuModel,
    /// The program's name, the title of the application menu.
    pub(super) app_name: String,
    /// The names of macOS's own menu items.
    pub(super) texts: SystemTexts,
}

impl MacMenu {
    /// On macOS, with valid actions: the bar's model, `app_name` and the system's names of
    /// `texts`. Elsewhere, or without actions, `None`.
    pub(super) fn new(
        actions: Option<ActionIds>,
        texts: &WindowTexts,
        app_name: &str,
    ) -> Option<Self> {
        if Platform::CURRENT != Platform::MacOs {
            return None;
        }
        let ids = actions?;
        Some(Self {
            model: actions::menu_bar(&ids, &texts.actions),
            app_name: app_name.to_owned(),
            texts: texts.system.clone(),
        })
    }
}
