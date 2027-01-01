// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Measure properties…* dialog (SCALETTA F2.22b3, ADR-0066 precisions AH11, AH12).
//!
//! # What it shows
//! For the first selected bar: what kind of bar it is (normal, a pickup, incomplete or longer, free),
//! its actual length, whether the numbering counts it, and the number the numbering restarts from.
//! A line at the bottom says what is wrong, and *OK* is off meanwhile.
//!
//! # The kind and the length follow each other
//! *Normal* writes the meter's length into the field; another length typed into a normal bar makes it
//! *incomplete or longer*; *Pickup* on a bar as long as its meter proposes one unit of it (`1/4` in
//! 4/4), since a pickup is always shorter. So no choice leaves the two at odds.
//!
//! # A pickup is not counted (AH12)
//! Choosing *Pickup* on the first bar of the score turns the check box on, so that the first full bar
//! is number 1. The user can turn it off; if they have not touched it, another kind takes it back,
//! also when the bar was a pickup already when the dialog opened (F2.22b5).
//!
//! # Cost
//! A key typed: O(1) texts and a layout of the dialog.

use orchestra_core_model::{BarId, BarProperties, length_text, meter_text, parse_length};
use orchestra_core_time::{BarKind, Duration, IrregularBar, Meter};
use orchestra_i18n::Localizer;
use orchestra_ui::{
    ButtonRole, ColorToken, DialogKind, DialogSpec, DisplayList, Label, LayoutProps, Length,
    ListBox, MenuModel, Toggle, Ui, WidgetId,
};

use crate::meter_dialog::{field, named, write};
use crate::preferences::set_label;
use crate::window::WindowMessage;

/// The highest number the numbering can restart from: beyond any real piece, and four digits still
/// stand over a clef.
const MOST: u32 = 9999;

/// What the controls and the buttons of the dialog say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BarMessage {
    /// Another kind of bar was chosen, by its row.
    Kind(usize),
    /// The text of the length's field changed: the whole of it.
    Length(String),
    /// The check box that leaves the bar out of the numbering.
    Uncounted(bool),
    /// The text of the number's field changed: the whole of it.
    Restart(String),
    /// *OK*, or Enter.
    Confirmed,
    /// *Cancel*, or Escape.
    Cancelled,
}

/// The message of the length's field.
fn length_typed(text: &str) -> WindowMessage {
    WindowMessage::Bar(BarMessage::Length(text.to_owned()))
}

/// The message of the number's field.
fn restart_typed(text: &str) -> WindowMessage {
    WindowMessage::Bar(BarMessage::Restart(text.to_owned()))
}

/// What a bar can be, in the list's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// As long as its meter.
    Normal,
    /// The end of a bar that began before the music.
    Pickup,
    /// Counted from its start, shorter or longer than its meter.
    Irregular,
    /// Without a measure: a cadenza.
    Free,
}

impl Kind {
    /// Every kind, in the list's order.
    const ALL: [Self; 4] = [Self::Normal, Self::Pickup, Self::Irregular, Self::Free];

    /// The Fluent key of its name.
    const fn key(self) -> &'static str {
        match self {
            Self::Normal => "bar-dialog-normal",
            Self::Pickup => "bar-dialog-pickup",
            Self::Irregular => "bar-dialog-irregular",
            Self::Free => "bar-dialog-free",
        }
    }

    /// The kind of a bar with this entry in the meter map.
    fn of(irregular: Option<IrregularBar>) -> Self {
        match irregular.map(|i| i.kind) {
            None => Self::Normal,
            Some(BarKind::AlignEnd) => Self::Pickup,
            Some(BarKind::AlignStart) => Self::Irregular,
            Some(BarKind::Free) => Self::Free,
        }
    }

    /// Its row in the list.
    fn row(self) -> usize {
        Self::ALL.iter().position(|k| *k == self).unwrap_or(0)
    }
}

/// The widgets the dialog changes while it is open.
#[derive(Debug)]
struct Widgets {
    /// The panel.
    panel: WidgetId,
    /// The list of the kinds.
    kinds: WidgetId,
    /// The length's field.
    length: WidgetId,
    /// The check box.
    uncounted: WidgetId,
    /// The line at the bottom.
    status: WidgetId,
}

/// The dialog while it is open.
#[derive(Debug)]
pub(crate) struct BarDialog {
    /// The bar it is about.
    bar: BarId,
    /// Whether it is the first of the score (AH12).
    first: bool,
    /// The bar's meter, and how long it says the bar is.
    meter: Meter,
    /// See `meter`.
    nominal: Duration,
    /// The kind chosen.
    kind: Kind,
    /// The text of the length's field now.
    length: String,
    /// The check box.
    uncounted: bool,
    /// Whether the check box goes with *Pickup*, and so goes off with another kind: turned on by
    /// choosing it, now or before the dialog opened, and not touched by the user since.
    automatic: bool,
    /// The text of the number's field now.
    restart: String,
    /// The widgets.
    widgets: Widgets,
}

impl BarDialog {
    /// Opens the dialog on `bar`, in `meter`, with the properties `present`; `first`: it is the first
    /// bar of the score. The focus is on the kinds; `menu` is the fields' context menu. `None` if a
    /// message is missing (the catalogues' parity tests prevent it) or the interface's own tree is
    /// inconsistent (never expected).
    pub(crate) fn open(
        ui: &mut Ui<WindowMessage>,
        (bar, first): (BarId, bool),
        (meter, present): (Meter, BarProperties),
        menu: Option<&MenuModel>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let names: Vec<String> = Kind::ALL
            .iter()
            .map(|kind| text(kind.key()))
            .collect::<Option<_>>()?;
        let (kind_label, length_label) = (text("bar-dialog-kind")?, text("bar-dialog-length")?);
        let (uncounted, restart_label) =
            (text("bar-dialog-uncounted")?, text("bar-dialog-restart")?);
        let spec = DialogSpec::new(
            DialogKind::Question,
            text("bar-dialog-title")?,
            named(
                "bar-dialog-message",
                "meter",
                &meter_text(&meter),
                localizer,
            ),
        )
        .button(
            text("dialog-ok")?,
            ButtonRole::Affirmative,
            WindowMessage::Bar(BarMessage::Confirmed),
        )
        .button(
            text("dialog-cancel")?,
            ButtonRole::Cancel,
            WindowMessage::Bar(BarMessage::Cancelled),
        );
        let nominal = meter.nominal_length().ok()?;
        let kind = Kind::of(present.irregular);
        let length = length_text(present.irregular.map_or(nominal, |i| i.length), &meter);
        let restart = present.restart.map_or_else(String::new, |n| n.to_string());
        let (panel, content) = ui.open_form(spec, list).ok()?;
        let wide = LayoutProps::default().width(Length::Fill(1.0));
        ui.add(content, Label::new(kind_label.clone()), wide).ok()?;
        let kinds = ListBox::new(names, kind.row(), |index| {
            WindowMessage::Bar(BarMessage::Kind(index))
        })
        .label(kind_label);
        let kinds = ui.add(content, kinds, wide).ok()?;
        let length_field = field(ui, content, length_label, (&length, length_typed), menu)?;
        let uncounted = Toggle::checkbox(uncounted, present.uncounted, |on| {
            WindowMessage::Bar(BarMessage::Uncounted(on))
        });
        let uncounted = ui.add(content, uncounted, wide).ok()?;
        field(ui, content, restart_label, (&restart, restart_typed), menu)?;
        let status = Label::new(String::new())
            .color(ColorToken::Text)
            .wrapping()
            .status();
        let status = ui.add(content, status, wide).ok()?;
        ui.set_focus(Some(kinds), list).ok()?;
        let dialog = Self {
            bar,
            first,
            meter,
            nominal,
            kind,
            length,
            uncounted: present.uncounted,
            // A pickup already left out of the numbering was saved by this dialog, or is as if it had
            // been: nothing in the file says who chose it, and the full bar it becomes counts.
            automatic: first && kind == Kind::Pickup && present.uncounted,
            restart,
            widgets: Widgets {
                panel,
                kinds,
                length: length_field,
                uncounted,
                status,
            },
        };
        dialog.show_state(ui, localizer);
        Some(dialog)
    }

    /// Takes a change of the user's and shows what follows from it. The buttons change nothing here.
    pub(crate) fn choose(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        message: &BarMessage,
        localizer: &Localizer,
    ) {
        match message {
            BarMessage::Kind(row) => {
                if let Some(kind) = Kind::ALL.get(*row) {
                    self.set_kind(ui, *kind);
                }
            }
            BarMessage::Length(text) => {
                self.length.clone_from(text);
                // A normal bar is as long as its meter: with another length it is no longer one.
                if self.kind == Kind::Normal
                    && parse_length(text).is_some_and(|length| length != self.nominal)
                {
                    self.kind = Kind::Irregular;
                    if let Some(list) = ui.widget_mut::<ListBox<WindowMessage>>(self.widgets.kinds)
                    {
                        list.set_selected(self.kind.row());
                        ui.request_record(self.widgets.kinds);
                    }
                }
            }
            BarMessage::Uncounted(on) => {
                self.uncounted = *on;
                self.automatic = false;
            }
            BarMessage::Restart(text) => self.restart.clone_from(text),
            BarMessage::Confirmed | BarMessage::Cancelled => return,
        }
        self.show_state(ui, localizer);
    }

    /// Makes the bar of `kind`, with the length and the check box that go with it (see the module
    /// documentation).
    fn set_kind(&mut self, ui: &mut Ui<WindowMessage>, kind: Kind) {
        if kind == self.kind {
            return;
        }
        self.kind = kind;
        let length = match kind {
            Kind::Normal => Some(length_text(self.nominal, &self.meter)),
            Kind::Pickup
                if parse_length(&self.length).is_none_or(|length| length >= self.nominal) =>
            {
                Some(format!("1/{}", self.meter.denominator()))
            }
            _ => None,
        };
        if let Some(length) = length {
            write(ui, self.widgets.length, &length);
            self.length = length;
        }
        let pickup = self.first && kind == Kind::Pickup;
        if pickup && !self.uncounted {
            self.set_uncounted(ui, true);
        } else if !pickup && self.automatic {
            self.set_uncounted(ui, false);
        }
    }

    /// Turns the check box on or off for the user, who may change it.
    fn set_uncounted(&mut self, ui: &mut Ui<WindowMessage>, on: bool) {
        self.uncounted = on;
        self.automatic = on;
        if let Some(toggle) = ui.widget_mut::<Toggle<WindowMessage>>(self.widgets.uncounted) {
            toggle.set_on(on);
            ui.request_record(self.widgets.uncounted);
        }
    }

    /// The length typed, if the kind allows it.
    fn length(&self) -> Option<Duration> {
        parse_length(&self.length)
            .filter(|length| self.kind != Kind::Pickup || *length < self.nominal)
    }

    /// The line at the bottom, and whether *OK* can be pressed.
    fn show_state(&self, ui: &mut Ui<WindowMessage>, localizer: &Localizer) {
        let line = if parse_length(&self.length).is_none() {
            localizer
                .format("bar-dialog-wrong-length", None)
                .unwrap_or_default()
        } else if self.length().is_none() {
            let meter = meter_text(&self.meter);
            named("bar-dialog-wrong-pickup", "meter", &meter, localizer)
        } else if number(&self.restart).is_none() {
            let most = MOST.to_string();
            named("bar-dialog-wrong-restart", "most", &most, localizer)
        } else {
            String::new()
        };
        set_label(ui, self.widgets.status, &line);
        // Fails only for a panel that is not there: the dialog is open.
        let _ = ui.set_default_enabled(self.widgets.panel, self.answer().is_some());
    }

    /// The bar and what *OK* makes of it; `None` while something is wrong, when *OK* is off.
    pub(crate) fn answer(&self) -> Option<(BarId, BarProperties)> {
        let length = self.length()?;
        let kind = match self.kind {
            Kind::Normal => None,
            Kind::Pickup => Some(BarKind::AlignEnd),
            Kind::Irregular => Some(BarKind::AlignStart),
            Kind::Free => Some(BarKind::Free),
        };
        let properties = BarProperties {
            irregular: kind.map(|kind| IrregularBar { length, kind }),
            uncounted: self.uncounted,
            restart: number(&self.restart)?,
        };
        Some((self.bar, properties))
    }
}

/// The number written in `text`: `Some(None)` for an empty one (the numbering goes on), `None` for
/// what is no number from 0 to [`MOST`]. Digits alone, spaces around them apart. O(its length).
#[expect(
    clippy::option_option,
    reason = "a wrong text and an empty one are different answers, as in `parse_grouping`"
)]
fn number(text: &str) -> Option<Option<u32>> {
    let text = text.trim();
    if text.is_empty() {
        return Some(None);
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|n| *n <= MOST).map(Some)
}

#[cfg(test)]
mod tests {
    //! What counts as a number; the dialog itself is tested in the window (`tests/meters.rs`).
    use super::*;

    /// Nothing, or digits up to the most.
    #[test]
    fn a_number_or_nothing() {
        for (text, expected) in [
            ("", Some(None)),
            ("  ", Some(None)),
            ("0", Some(Some(0))),
            (" 12 ", Some(Some(12))),
            ("9999", Some(Some(9999))),
            ("10000", None),
            ("-1", None),
            ("+1", None),
            ("1a", None),
            ("99999999999", None),
        ] {
            assert_eq!(number(text), expected, "{text:?}");
        }
    }
}
