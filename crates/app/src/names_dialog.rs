// SPDX-License-Identifier: GPL-3.0-or-later

//! The dialog that changes an instrument's two names (SCALETTA F2.22e3b, ADR-0068 AC8, AC9 and
//! precisions AE1–AE8).
//!
//! # What it shows
//! A form (`Ui::open_form`) with the **name**, printed before the first system, and the
//! **abbreviation**, printed before the others. Under them *Suggest*, when the program knows what
//! the instrument is, and the line that says what is missing.
//!
//! # Where it comes from ([`NamesTarget`])
//! A double click on a name in the score: *OK* changes the document at once, one undo step. Or
//! *Names…* in the *Instruments…* dialog, over which it opens: *OK* changes that dialog's plan, and
//! the document only with that dialog's own *OK* (AE1).
//!
//! # A name is required (AC9, AE3)
//! *OK* is **checked** (`DialogSpec::checked`): with an empty name the dialog stays open, says "Type
//! a name." in a live line that screen readers hear, and puts the focus back on the name. Spaces
//! at both ends are taken away (AE6).
//!
//! # Suggest (AE4)
//! Projects made before file version 8 have no abbreviations. *Suggest* writes the usual one of
//! the instrument's kind in the interface's language, with the number the name ends with
//! ("Violin 2" gives "Vln. 2"). It is a button, not a text already there: whoever only corrects a
//! name must not change the score's other systems without knowing.

use orchestra_core_model::{InstrumentKind, TrackId};
use orchestra_i18n::Localizer;
use orchestra_ui::{
    Button, ButtonRole, ColorToken, DialogKind, DialogSpec, DisplayList, Label, LayoutProps,
    Length, MenuModel, TextField, Ui, WidgetId,
};

use crate::instrument_dialog::{KindName, kind_name};
use crate::preferences::{set_label, with_menu};
use crate::template::Template;
use crate::window::WindowMessage;

/// What a field or a button of the dialog says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NamesMessage {
    /// The name's field holds this text now.
    Name(String),
    /// The abbreviation's field holds this text now.
    Abbreviation(String),
    /// *Suggest*.
    Suggest,
    /// *OK*, or Enter.
    Confirmed,
    /// *Cancel*, or Escape: the dialog has closed.
    Cancelled,
}

/// Whose names the dialog changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NamesTarget {
    /// A track of the document.
    Track(TrackId),
    /// The instrument at this place of the *Instruments…* dialog's plan. The place cannot change
    /// meanwhile: that dialog is behind this one.
    Planned(usize),
}

/// The message of the name's field.
fn name_typed(text: &str) -> WindowMessage {
    WindowMessage::Names(NamesMessage::Name(text.to_owned()))
}

/// The message of the abbreviation's field.
fn abbreviation_typed(text: &str) -> WindowMessage {
    WindowMessage::Names(NamesMessage::Abbreviation(text.to_owned()))
}

/// The open dialog.
#[derive(Debug)]
pub(crate) struct NamesDialog {
    /// Whose names.
    target: NamesTarget,
    /// What the instrument is, for *Suggest*; `None` when the program does not know.
    kind: Option<InstrumentKind>,
    /// The texts of the two fields now.
    names: KindName,
    /// The dialog's panel, to close it.
    panel: WidgetId,
    /// The name's field.
    name: WidgetId,
    /// The abbreviation's field.
    abbreviation: WidgetId,
    /// The line that says what is missing.
    problem: WidgetId,
}

impl NamesDialog {
    /// Opens the dialog on `names`, the present ones of an instrument of `kind`, with the focus in
    /// the name's field; `menu` is the fields' context menu. `None` if a text or a widget is
    /// missing (never expected: the catalogues are checked by the tests).
    pub(crate) fn open(
        ui: &mut Ui<WindowMessage>,
        (target, kind, names): (NamesTarget, Option<InstrumentKind>, KindName),
        menu: Option<&MenuModel>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let labels = (
            text("names-dialog-name")?,
            text("names-dialog-abbreviation")?,
        );
        let suggest = text("names-dialog-suggest")?;
        let spec = DialogSpec::new(
            DialogKind::Question,
            text("names-dialog-title")?,
            text("names-dialog-message")?,
        )
        .button(
            text("dialog-ok")?,
            ButtonRole::Affirmative,
            WindowMessage::Names(NamesMessage::Confirmed),
        )
        .button(
            text("dialog-cancel")?,
            ButtonRole::Cancel,
            WindowMessage::Names(NamesMessage::Cancelled),
        )
        .checked();
        let (panel, content) = ui.open_form(spec, list).ok()?;
        let wide = LayoutProps::default().width(Length::Fill(1.0));
        let mut field = |label: String, value: &str, typed: fn(&str) -> WindowMessage| {
            // The label is drawn above the field, and is its accessible name too.
            ui.add(content, Label::new(label.clone()), wide).ok()?;
            let field = TextField::new(value, typed)
                .on_change(typed)
                .labelled(label);
            ui.add(content, with_menu(field, menu), wide).ok()
        };
        let name = field(labels.0, &names.name, name_typed)?;
        let abbreviation = field(labels.1, &names.abbreviation, abbreviation_typed)?;
        if kind.is_some() {
            let button = Button::new(suggest, WindowMessage::Names(NamesMessage::Suggest));
            ui.add(content, button, LayoutProps::default()).ok()?;
        }
        // Empty until something is missing; a live node, so its text is announced when it comes.
        let problem = Label::new(String::new()).color(ColorToken::Text).status();
        let problem = ui.add(content, problem, wide).ok()?;
        ui.set_focus(Some(name), list).ok()?;
        Some(Self {
            target,
            kind,
            names,
            panel,
            name,
            abbreviation,
            problem,
        })
    }

    /// Whose names it changes.
    pub(crate) const fn target(&self) -> NamesTarget {
        self.target
    }

    /// Keeps the text of a field, just typed. The other messages change nothing here.
    pub(crate) fn typed(&mut self, message: &NamesMessage) {
        match message {
            NamesMessage::Name(text) => self.names.name.clone_from(text),
            NamesMessage::Abbreviation(text) => self.names.abbreviation.clone_from(text),
            NamesMessage::Suggest | NamesMessage::Confirmed | NamesMessage::Cancelled => {}
        }
    }

    /// Takes the problem's line away once there is a name again.
    pub(crate) fn clear_problem(&self, ui: &mut Ui<WindowMessage>) {
        if !self.names.name.trim().is_empty() {
            set_label(ui, self.problem, "");
        }
    }

    /// *Suggest* (AE4): the usual abbreviation into its field, which takes the focus.
    pub(crate) fn suggest(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) {
        let Some(text) = self
            .kind
            .and_then(|kind| suggestion(kind, &self.names.name, localizer))
        else {
            return;
        };
        if let Some(field) = ui.widget_mut::<TextField<WindowMessage>>(self.abbreviation) {
            field.set_text(&text);
        }
        ui.request_layout(self.abbreviation);
        self.names.abbreviation = text;
        // Fails only for a widget that is not there: the field is.
        let _ = ui.set_focus(Some(self.abbreviation), list);
    }

    /// *OK*: the two names without the spaces around them, or `None` when the name is empty; the
    /// dialog then says so, and the focus goes back to the name.
    pub(crate) fn answer(
        &self,
        ui: &mut Ui<WindowMessage>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<KindName> {
        let name = self.names.name.trim();
        if name.is_empty() {
            if let Ok(text) = localizer.format("names-dialog-blank", None) {
                set_label(ui, self.problem, &text);
            }
            // As in `suggest`: the field is there.
            let _ = ui.set_focus(Some(self.name), list);
            return None;
        }
        Some(KindName {
            name: name.to_owned(),
            abbreviation: self.names.abbreviation.trim().to_owned(),
        })
    }

    /// Closes the dialog; the focus goes back where it was before.
    pub(crate) fn close(self, ui: &mut Ui<WindowMessage>, list: &mut DisplayList) {
        // Fails only if the dialog has closed already.
        let _ = ui.close_dialog(self.panel, list);
    }
}

/// The usual abbreviation of `kind` in the interface's language, with the number `name` ends with,
/// if it does: "Violin 2" gives "Vln. 2" (AC10). O(1) but for two short messages.
fn suggestion(kind: InstrumentKind, name: &str, localizer: &Localizer) -> Option<String> {
    let short = kind_name(kind, localizer)?.abbreviation;
    let number = name
        .split_whitespace()
        .next_back()
        .filter(|word| word.chars().all(|c| c.is_ascii_digit()));
    match number {
        Some(number) => Template::new(localizer, "instrument-numbered", &["name", "number"])
            .ok()
            .map(|numbered| numbered.fill(&[&short, number])),
        None => Some(short),
    }
}

#[cfg(test)]
mod tests {
    //! What *Suggest* writes.
    use super::*;
    use orchestra_i18n::Locale;

    /// The language is the interface's, the number the name's; other words have no number.
    #[test]
    fn the_suggestion_keeps_the_number() {
        for (locale, name, expected) in [
            (Locale::EnUs, "Violin", "Vln."),
            (Locale::EnUs, "Violin 2", "Vln. 2"),
            (Locale::It, "Violino 12", "Vl. 12"),
            (Locale::It, "Violino II", "Vl."), // i18n-ignore: test data, a name the user typed
            (Locale::De, "", "Vl."),
        ] {
            let localizer = Localizer::new(locale).unwrap();
            let text = suggestion(InstrumentKind::Violin, name, &localizer);
            assert_eq!(text.as_deref(), Some(expected), "{name:?}");
        }
    }
}
