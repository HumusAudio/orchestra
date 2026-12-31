// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Insert measures…* dialog (SCALETTA F2.22b1, ADR-0066 precision AH1).
//!
//! # What it shows
//! A question with a field for how many bars, open on 1 and selected, so typing replaces it at
//! once, and where they go: before or after the selection, at the start or at the end of the
//! score. The first two are there only when something is selected; without a selection the end is
//! chosen, as a score mostly grows there.
//!
//! # What it answers
//! *OK* answers the number and the place. A number that is not one from 1 to [`MOST`] keeps the
//! dialog open, which says so (`DialogSpec::checked`), with the focus back in the field: a wrong
//! number is never silently turned into another.
//!
//! # Why the text comes by messages
//! As in `dynamic_dialog`: the field sends every change, and the text is kept here.

use orchestra_i18n::Localizer;
use orchestra_ui::{
    ButtonRole, ColorToken, DialogKind, DialogSpec, DisplayList, Label, LayoutProps, Length,
    ListBox, MenuModel, TextField, Ui, WidgetId,
};

use crate::preferences::{set_label, with_menu};
use crate::window::WindowMessage;

/// The most bars one *OK* puts in: enough for any piece, and few enough that a slip of the
/// keyboard ("1000000") does not fill the memory. The number is written in `bars-dialog-wrong`
/// through its `$most` variable.
pub(crate) const MOST: u32 = 999;

/// What the dialog's controls and buttons say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarsMessage {
    /// The text of the field changed: the whole of it.
    Count(String),
    /// Another place was chosen, by its position in the list.
    Place(usize),
    /// *OK*, or Enter.
    Confirmed,
    /// *Cancel*, or Escape.
    Cancelled,
}

/// Where the new bars go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BarsPlace {
    /// Before the first selected bar.
    Before,
    /// After the last selected bar.
    After,
    /// Before the first bar of the score.
    Start,
    /// After the last bar of the score.
    End,
}

impl BarsPlace {
    /// The places offered when something is selected, in the list's order.
    const WITH_SELECTION: [Self; 4] = [Self::Before, Self::After, Self::Start, Self::End];
    /// The places offered when nothing is selected.
    const WITHOUT: [Self; 2] = [Self::Start, Self::End];

    /// The Fluent key of its name.
    const fn key(self) -> &'static str {
        match self {
            Self::Before => "bars-dialog-before",
            Self::After => "bars-dialog-after",
            Self::Start => "bars-dialog-start",
            Self::End => "bars-dialog-end",
        }
    }
}

/// The message of the field, at every change and when it is committed.
fn typed(text: &str) -> WindowMessage {
    WindowMessage::Bars(BarsMessage::Count(text.to_owned()))
}

/// The dialog while it is open.
#[derive(Debug)]
pub(crate) struct BarsDialog {
    /// The text of the field now.
    count: String,
    /// The places the list offers.
    places: &'static [BarsPlace],
    /// The one chosen, by its position in `places`.
    chosen: usize,
    /// The dialog's panel, to close it.
    panel: WidgetId,
    /// The field.
    field: WidgetId,
    /// The line that says what is wrong with the number.
    problem: WidgetId,
}

impl BarsDialog {
    /// Opens the dialog, the focus in the field, whose context menu is `menu`; `selected` says
    /// whether there is a selection to put bars before or after. `None` if a message is missing
    /// (the catalogues' parity tests prevent it) or the interface's own tree is inconsistent
    /// (never expected).
    pub(crate) fn open(
        ui: &mut Ui<WindowMessage>,
        selected: bool,
        menu: Option<&MenuModel>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        // Before the selection first, as the Insert key does; without one, the end.
        let (places, chosen): (&'static [BarsPlace], usize) = if selected {
            (&BarsPlace::WITH_SELECTION, 0)
        } else {
            (&BarsPlace::WITHOUT, 1)
        };
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let names: Vec<String> = places
            .iter()
            .map(|place| text(place.key()))
            .collect::<Option<_>>()?;
        let (count_label, place_label) = (text("bars-dialog-count")?, text("bars-dialog-place")?);
        let spec = DialogSpec::new(
            DialogKind::Question,
            text("bars-dialog-title")?,
            text("bars-dialog-message")?,
        )
        .button(
            text("dialog-ok")?,
            ButtonRole::Affirmative,
            WindowMessage::Bars(BarsMessage::Confirmed),
        )
        .button(
            text("dialog-cancel")?,
            ButtonRole::Cancel,
            WindowMessage::Bars(BarsMessage::Cancelled),
        )
        .checked();
        let (panel, content) = ui.open_form(spec, list).ok()?;
        let wide = LayoutProps::default().width(Length::Fill(1.0));
        // The label is drawn above the field, and is its accessible name too.
        ui.add(content, Label::new(count_label.clone()), wide)
            .ok()?;
        let count = "1".to_owned();
        let field = TextField::new(&count, typed)
            .on_change(typed)
            .labelled(count_label);
        let field = ui.add(content, with_menu(field, menu), wide).ok()?;
        // A list and not the row of a `RadioGroup`: four phrases do not fit side by side, least of
        // all in German.
        ui.add(content, Label::new(place_label.clone()), wide)
            .ok()?;
        let group = ListBox::new(names, chosen, |index| {
            WindowMessage::Bars(BarsMessage::Place(index))
        })
        .label(place_label);
        ui.add(content, group, wide).ok()?;
        // Empty until the number is wrong; a live node, so its text is announced when it comes.
        let problem = Label::new(String::new()).color(ColorToken::Text).status();
        let problem = ui.add(content, problem, wide).ok()?;
        ui.set_focus(Some(field), list).ok()?;
        Some(Self {
            count,
            places,
            chosen,
            panel,
            field,
            problem,
        })
    }

    /// Keeps what the user typed or chose; the buttons change nothing here.
    pub(crate) fn choose(&mut self, message: &BarsMessage) {
        match message {
            BarsMessage::Count(text) => self.count.clone_from(text),
            BarsMessage::Place(index) => self.chosen = *index,
            BarsMessage::Confirmed | BarsMessage::Cancelled => {}
        }
    }

    /// Takes the problem's line away once the number is a good one.
    pub(crate) fn clear_problem(&self, ui: &mut Ui<WindowMessage>) {
        if number(&self.count).is_some() {
            set_label(ui, self.problem, "");
        }
    }

    /// *OK*: how many bars, and where; `None` when the number is not one from 1 to [`MOST`]: the
    /// dialog then says so, and the focus goes back to the field.
    pub(crate) fn answer(
        &self,
        ui: &mut Ui<WindowMessage>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<(u32, BarsPlace)> {
        let place = self.places.get(self.chosen).copied();
        if let Some(answer) = number(&self.count).zip(place) {
            return Some(answer);
        }
        if let Some(text) = crate::notation::reading::wrong_count(MOST, localizer) {
            set_label(ui, self.problem, &text);
        }
        // Fails only for a widget that is not there: the field is.
        let _ = ui.set_focus(Some(self.field), list);
        None
    }

    /// Closes the dialog; the focus goes back where it was before.
    pub(crate) fn close(self, ui: &mut Ui<WindowMessage>, list: &mut DisplayList) {
        // Fails only if the dialog has closed already.
        let _ = ui.close_dialog(self.panel, list);
    }
}

/// The number written in `text`, spaces around it apart: digits alone (no sign, no separator),
/// from 1 to [`MOST`]. O(its length).
fn number(text: &str) -> Option<u32> {
    let text = text.trim();
    if !text.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    // An empty text is no number either, and one too long for `u32` is refused by `parse`.
    text.parse().ok().filter(|n| (1..=MOST).contains(n))
}

#[cfg(test)]
mod tests {
    //! What counts as a number.
    use super::*;

    /// Digits from 1 to the most, spaces around them allowed; nothing else.
    #[test]
    fn only_digits_from_one_to_the_most() {
        for (text, expected) in [
            ("1", Some(1)),
            (" 12 ", Some(12)),
            ("999", Some(999)),
            ("1000", None),
            ("0", None),
            ("", None),
            ("+3", None),
            ("3.5", None),
            ("99999999999", None),
        ] {
            assert_eq!(number(text), expected, "{text:?}");
        }
    }
}
