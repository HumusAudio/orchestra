// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Key signature…* dialog (SCALETTA F2.22d2b, ADR-0066 precisions V9, Q1–Q5).
//!
//! # What it shows
//! A question with controls (`Ui::open_form`): how far the key reaches and what happens to
//! instruments with a key of their own, the mode (*Major*, *Minor*), and the **fifteen keys**,
//! from seven flats to seven sharps, each with its number of accidentals. The names follow the mode
//! and the row stays, so from D major to minor the choice is B minor: the same signature. It opens
//! on the key in force where the new one will go; a church mode or "no mode" (only a file can
//! hold them) shows as the major key of the same signature.
//!
//! # What it answers
//! *OK* answers the key only if the user chose **another** one than it opened on ([`KeyDialog::answer`],
//! Q3): pressing OK at once never turns a Dorian key into a major one. The window then runs the
//! commands; nothing changes on the score while the dialog is open.
//!
//! # Cost
//! Thirty short messages formatted when it opens, fifteen when the mode changes: far below a
//! frame.

use orchestra_core_model::{BarId, Key, Mode};
use orchestra_i18n::Localizer;
use orchestra_ui::{
    ButtonRole, DialogKind, DialogSpec, DisplayList, LayoutProps, Length, ListBox, RadioGroup, Ui,
    WidgetId,
};

use crate::notation::reading::{key_accidentals, key_name};
use crate::window::WindowMessage;

/// What the dialog's controls and buttons say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyMessage {
    /// A mode was chosen: 0 major, 1 minor.
    Mode(usize),
    /// A row of the list was chosen: 0 is seven flats, 14 seven sharps.
    Signature(usize),
    /// *OK*.
    Confirmed,
    /// *Cancel*, or Escape.
    Cancelled,
}

/// The most sharps or flats offered.
const MOST: i8 = 7;

/// The dialog while it is open.
#[derive(Debug, Clone, Copy)]
pub(crate) struct KeyDialog {
    /// The bar at whose start the key goes.
    bar: BarId,
    /// The list of keys.
    keys: WidgetId,
    /// The choice it opened on: fifths, and whether minor.
    opened: (i8, bool),
    /// The choice now.
    chosen: (i8, bool),
}

impl KeyDialog {
    /// Opens the dialog for a key at the start of `bar`, where `key` is in force, with the focus
    /// on the list. `None` if a message is missing (the catalogues' parity tests prevent it) or
    /// the interface's own tree is inconsistent (never expected).
    pub(crate) fn open(
        ui: &mut Ui<WindowMessage>,
        (bar, key): (BarId, Key),
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        let Key::Traditional(key) = key;
        // More than seven (a file may hold up to fourteen) shows as seven, the nearest row.
        let opened = (key.fifths().clamp(-MOST, MOST), key.mode() == Mode::Minor);
        let (names, accidentals) = rows(opened.1, localizer)?;
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let modes = vec![text("key-dialog-major")?, text("key-dialog-minor")?];
        let (mode_label, keys_label) = (text("key-dialog-mode")?, text("key-dialog-keys")?);
        let spec = DialogSpec::new(
            DialogKind::Question,
            text("key-dialog-title")?,
            text("key-dialog-message")?,
        )
        .detail(text("key-dialog-instruments")?)
        .button(
            text("dialog-ok")?,
            ButtonRole::Affirmative,
            WindowMessage::Key(KeyMessage::Confirmed),
        )
        .button(
            text("dialog-cancel")?,
            ButtonRole::Cancel,
            WindowMessage::Key(KeyMessage::Cancelled),
        );
        let (_, content) = ui.open_form(spec, list).ok()?;
        ui.add(
            content,
            RadioGroup::new(modes, usize::from(opened.1), |index| {
                WindowMessage::Key(KeyMessage::Mode(index))
            })
            .label(mode_label),
            LayoutProps::default(),
        )
        .ok()?;
        let keys = ui
            .add(
                content,
                ListBox::new(names, row(opened.0), |index| {
                    WindowMessage::Key(KeyMessage::Signature(index))
                })
                .details(accidentals)
                .label(keys_label),
                LayoutProps::default().width(Length::Fill(1.0)),
            )
            .ok()?;
        ui.set_focus(Some(keys), list).ok()?;
        Some(Self {
            bar,
            keys,
            opened,
            chosen: opened,
        })
    }

    /// Keeps a choice of the user; a new mode renames the keys of the list, the row staying.
    pub(crate) fn choose(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        message: KeyMessage,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) {
        match message {
            KeyMessage::Signature(index) => {
                if let Some(fifths) = i8::try_from(index).ok().and_then(|i| i.checked_sub(MOST)) {
                    self.chosen.0 = fifths;
                }
            }
            KeyMessage::Mode(index) => {
                self.chosen.1 = index == 1;
                if let Some((names, accidentals)) = rows(self.chosen.1, localizer)
                    && let Some(keys) = ui.widget_mut::<ListBox<WindowMessage>>(self.keys)
                {
                    keys.set_items(names, accidentals, row(self.chosen.0));
                    // Names of other widths: laid out again.
                    ui.request_layout(self.keys);
                    ui.frame(list);
                }
            }
            KeyMessage::Confirmed | KeyMessage::Cancelled => {}
        }
    }

    /// The bar and the key chosen; `None` if it is the choice the dialog opened on (Q3).
    pub(crate) fn answer(&self) -> Option<(BarId, Key)> {
        if self.chosen == self.opened {
            return None;
        }
        let (fifths, minor) = self.chosen;
        key(fifths, minor).map(|key| (self.bar, key))
    }
}

/// The key of `fifths`, major or minor; `None` beyond fourteen (never: at most [`MOST`]).
fn key(fifths: i8, minor: bool) -> Option<Key> {
    Key::traditional(fifths, if minor { Mode::Minor } else { Mode::Major }).ok()
}

/// The row of the list for `fifths` in `−7..=7`.
fn row(fifths: i8) -> usize {
    usize::try_from(fifths.saturating_add(MOST)).unwrap_or(0)
}

/// The names of the fifteen keys, from seven flats to seven sharps, and their accidentals.
fn rows(minor: bool, localizer: &Localizer) -> Option<(Vec<String>, Vec<String>)> {
    (-MOST..=MOST)
        .map(|fifths| {
            let key = key(fifths, minor)?;
            Some((key_name(key, localizer)?, key_accidentals(key, localizer)?))
        })
        .collect()
}
