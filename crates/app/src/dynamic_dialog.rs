// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Dynamic…* dialog (SCALETTA F2.22f1, ADR-0066 precisions AB1–AB4).
//!
//! # What it shows
//! A question with one text field (`Ui::open_form`): a sign's letters (*mf*, *sfz*) or any words
//! ("più f"). It opens on the text of the dynamic it would replace, selected, so typing replaces
//! it at once; empty when there is none. Enter is *OK*, Escape *Cancel*, as in every dialog.
//!
//! # What it answers
//! *OK* answers the sign the text means ([`DynamicMark::from_text`]), or nothing for a blank text:
//! an empty dynamic could not be seen, and taking one away is what Delete does.
//!
//! # Why the text comes by messages
//! A dialog closes, with its widgets, before its answer is read: the field sends every change, and
//! the text is kept here.

use orchestra_core_model::DynamicMark;
use orchestra_i18n::Localizer;
use orchestra_ui::{
    ButtonRole, DialogKind, DialogSpec, DisplayList, LayoutProps, Length, MenuModel, TextField, Ui,
};

use crate::preferences::with_menu;
use crate::window::WindowMessage;

/// What the dialog's field and buttons say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DynamicMessage {
    /// The text of the field changed: the whole of it.
    Text(String),
    /// *OK*.
    Confirmed,
    /// *Cancel*, or Escape.
    Cancelled,
}

/// The message of the field, at every change and when it is committed.
fn typed(text: &str) -> WindowMessage {
    WindowMessage::Dynamic(DynamicMessage::Text(text.to_owned()))
}

/// The dialog while it is open.
#[derive(Debug)]
pub(crate) struct DynamicDialog {
    /// The text of the field now.
    text: String,
}

impl DynamicDialog {
    /// Opens the dialog on `text`, the focus in the field, whose context menu is `menu`. `None` if a
    /// message is missing (the catalogues' parity tests prevent it) or the interface's own tree is
    /// inconsistent (never expected).
    pub(crate) fn open(
        ui: &mut Ui<WindowMessage>,
        text: &str,
        menu: Option<&MenuModel>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let message = |key: &str| localizer.format(key, None).ok();
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let label = message("dynamic-dialog-label")?;
        let spec = DialogSpec::new(
            DialogKind::Question,
            message("dynamic-dialog-title")?,
            message("dynamic-dialog-message")?,
        )
        .button(
            message("dialog-ok")?,
            ButtonRole::Affirmative,
            WindowMessage::Dynamic(DynamicMessage::Confirmed),
        )
        .button(
            message("dialog-cancel")?,
            ButtonRole::Cancel,
            WindowMessage::Dynamic(DynamicMessage::Cancelled),
        );
        let (_, content) = ui.open_form(spec, list).ok()?;
        let field = with_menu(
            TextField::new(text, typed).on_change(typed).labelled(label),
            menu,
        );
        let props = LayoutProps::default().width(Length::Fill(1.0));
        let field = ui.add(content, field, props).ok()?;
        ui.set_focus(Some(field), list).ok()?;
        Some(Self {
            text: text.to_owned(),
        })
    }

    /// Keeps the text of the field.
    pub(crate) fn set_text(&mut self, text: String) {
        self.text = text;
    }

    /// The dynamic typed; `None` for a blank text.
    pub(crate) fn answer(&self) -> Option<DynamicMark> {
        DynamicMark::from_text(&self.text).ok()
    }
}
