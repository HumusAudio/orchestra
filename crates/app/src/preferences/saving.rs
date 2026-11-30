// SPDX-License-Identifier: GPL-3.0-or-later

//! The Preferences' **Saving** section (ADR-0054 AR2, AR4, precision AQ7; SCALETTA F2.14b2b): the
//! automatic save's switch and interval, and where the recovery copies are kept.
//!
//! # The layout
//! A column in a vertical scroll area (with large text and a long reason it may not fit), from
//! the top:
//! - a muted sentence saying what the automatic save does and that the copy never replaces the
//!   user's file (`prefs-saving-intro`);
//! - the switch **Save automatically** (on by default, AR4);
//! - the interval written as a sentence, *Save a copy every 2 minutes*, above its **slider** of
//!   1 to 60 minutes (the sentence is the slider's value said in words, so no number is drawn
//!   beside it, and its plural is the catalogue's); the slider is disabled while the switch is
//!   off, since its value then does nothing;
//! - **where the copies are kept**: a muted sentence and the recovery directory's path, in the
//!   code font, shortened with an ellipsis if the pane is narrow (the full path stays readable
//!   by assistive technologies: a shortened label gives its whole text as its description, WJ5).
//!
//! When automatic saving is **not available** in this run (AR2: no directory, or the session
//! could not start in it), the title *Automatic saving isn't available* and the reason are
//! written under the introduction instead of the folder, and the switch and the slider are
//! disabled: the user sees why nothing happens, and the settings keep their values for a run
//! where it works.
//!
//! # Why no *Restore defaults*
//! Two controls, both visible, the default named in the guides: a button would weigh more than
//! what it restores (owner's choice D of F2.14b2b).
//!
//! # Changes apply at once (DG8)
//! The switch and the slider write the settings ([`super::apply`]); the demonstration gives the
//! new values to the timer at once (a new interval restarts a running timer from the change,
//! AQ4), and the sentence above the slider follows the value ([`SavingTexts::every`]).

use orchestra_i18n::{FluentArgs, I18nError, Localizer};
use orchestra_io::settings::AutosaveSettings;
use orchestra_ui::{
    ColorToken, DisplayList, FamilyToken, Flex, Label, LayoutProps, Length, ScrollArea, SizeToken,
    Slider, Space, Toggle, Ui, UiError, Weight, WidgetId,
};

use super::PreferencesMessage;
use crate::autosave_dialogs::{AutosavePlace, UNAVAILABLE_REASONS, unavailable_reason};
use crate::demo::DemoMessage;
use crate::template::ISOLATION_MARKS;

/// The texts of the Saving section (CLAUDE.md §7).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavingTexts {
    /// `prefs-saving-intro`.
    intro: String,
    /// `prefs-autosave`: the switch.
    switch: String,
    /// `prefs-autosave-interval`: the slider's name for assistive technologies.
    interval: String,
    /// `prefs-autosave-every` for every interval, from 1 minute (index 0) to 60: formatted once
    /// per language, because the number selects a plural form, which needs the localizer, and the
    /// slider's changes have none at hand. Sixty short sentences, a few kilobytes.
    every: Vec<String>,
    /// `prefs-saving-folder`.
    folder: String,
    /// `autosave-unavailable-title`.
    unavailable: String,
    /// The reasons automatic saving may not be available, in
    /// [`UNAVAILABLE_REASONS`]' order.
    reasons: Vec<String>,
}

impl SavingTexts {
    /// The texts in `localizer`'s language.
    ///
    /// # Errors
    /// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
    pub fn new(localizer: &Localizer) -> Result<Self, I18nError> {
        let text = |key: &str| -> Result<String, I18nError> {
            Ok(localizer.format(key, None)?.replace(ISOLATION_MARKS, ""))
        };
        let mut every = Vec::with_capacity(usize::from(AutosaveSettings::MAX_MINUTES));
        for minutes in AutosaveSettings::MIN_MINUTES..=AutosaveSettings::MAX_MINUTES {
            let mut args = FluentArgs::new();
            args.set("count", minutes);
            every.push(
                localizer
                    .format("prefs-autosave-every", Some(&args))?
                    .replace(ISOLATION_MARKS, ""),
            );
        }
        let mut reasons = Vec::with_capacity(UNAVAILABLE_REASONS.len());
        for key in UNAVAILABLE_REASONS {
            reasons.push(text(key)?);
        }
        Ok(Self {
            intro: text("prefs-saving-intro")?,
            switch: text("prefs-autosave")?,
            interval: text("prefs-autosave-interval")?,
            every,
            folder: text("prefs-saving-folder")?,
            unavailable: text("autosave-unavailable-title")?,
            reasons,
        })
    }

    /// *Save a copy every `minutes` minutes*, the interval clamped to 1–60 (as the timer clamps
    /// it, AQ2). O(1).
    #[must_use]
    pub fn every(&self, minutes: u8) -> &str {
        let minutes = minutes.clamp(AutosaveSettings::MIN_MINUTES, AutosaveSettings::MAX_MINUTES);
        let index = usize::from(minutes - AutosaveSettings::MIN_MINUTES);
        self.every.get(index).map_or("", String::as_str)
    }
}

/// What the section keeps for its changes: the slider (disabled with the switch off) and the
/// sentence above it (it follows the slider's value).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SavingWidgets {
    /// The switch *Save automatically*.
    pub switch: WidgetId,
    /// The interval's slider.
    pub slider: WidgetId,
    /// The sentence *Save a copy every N minutes*.
    pub every: WidgetId,
}

/// The slider's value as whole minutes: its step is 1, so rounding only removes floating-point
/// noise; NaN (never sent: the slider clamps) gives the shortest interval.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "clamped to 1–60 first, exact in u8"
)]
fn minutes(value: f64) -> u8 {
    // `clamp` keeps NaN, and NaN cast to an integer is 0: it is caught first.
    if value.is_nan() {
        return AutosaveSettings::MIN_MINUTES;
    }
    value.round().clamp(
        f64::from(AutosaveSettings::MIN_MINUTES),
        f64::from(AutosaveSettings::MAX_MINUTES),
    ) as u8
}

/// The slider's message (a plain function, ADR-0045 WA7).
fn interval_message(value: f64) -> DemoMessage {
    DemoMessage::Preferences(PreferencesMessage::AutosaveMinutes(minutes(value)))
}

/// The switch's message.
const fn switch_message(on: bool) -> DemoMessage {
    DemoMessage::Preferences(PreferencesMessage::Autosave(on))
}

/// Builds the section in `pane` with `settings`' values and `place`'s folder or reason (`None`:
/// the program said nothing, as in the tests and the screenshots of other sections; the controls
/// are then enabled and no folder is named).
///
/// # Errors
/// The interface's, if its own tree is inconsistent (never expected).
pub(super) fn build(
    ui: &mut Ui<DemoMessage>,
    pane: WidgetId,
    texts: &SavingTexts,
    (settings, place): (AutosaveSettings, Option<&AutosavePlace>),
    list: &mut DisplayList,
) -> Result<SavingWidgets, UiError> {
    let wide = LayoutProps::default().width(Length::Fill(1.0));
    // The section scrolls, as Playback does: with the text at 150% (F2.12b2a), a long reason and
    // a small window it can be taller than the pane. The column inside has a small padding, so
    // the focus rings of the controls at its edges stay inside the viewport, which clips (the
    // rule of `ScrollArea`'s documentation).
    let fill = LayoutProps::default()
        .width(Length::Fill(1.0))
        .height(Length::Fill(1.0));
    let scroll = ui.add(pane, ScrollArea::vertical(), fill)?;
    let column = ui.add(scroll, Flex::column(Space::M, Space::S), wide)?;
    ui.add(
        column,
        Label::new(texts.intro.clone())
            .color(ColorToken::TextMuted)
            .wrapping(),
        wide,
    )?;
    let available = !matches!(place, Some(AutosavePlace::Unavailable(_)));
    if let Some(AutosavePlace::Unavailable(reason)) = place {
        ui.add(
            column,
            Label::new(texts.unavailable.clone())
                .styled(FamilyToken::Ui, SizeToken::Body, Weight::SemiBold)
                .wrapping(),
            wide,
        )?;
        let text = texts
            .reasons
            .get(unavailable_reason(reason))
            .cloned()
            .unwrap_or_default();
        ui.add(column, Label::new(text).wrapping(), wide)?;
    }
    let switch = ui.add(
        column,
        Toggle::switch(texts.switch.clone(), settings.enabled, switch_message),
        LayoutProps::default(),
    )?;
    // The interval: its sentence, then the slider under it, as one block (the convention of the
    // Preferences' rows since F2.12b2a: a name above its control, nothing cut at 150% text).
    let block = ui.add(column, Flex::column(Space::S, Space::None), wide)?;
    let every = ui.add(
        block,
        Label::new(texts.every(settings.minutes).to_owned()).wrapping(),
        wide,
    )?;
    let slider = ui.add(
        block,
        Slider::new(
            f64::from(AutosaveSettings::MIN_MINUTES),
            f64::from(AutosaveSettings::MAX_MINUTES),
            1.0,
            f64::from(settings.minutes),
            interval_message,
        )
        .default_value(f64::from(AutosaveSettings::DEFAULT_MINUTES))
        .labelled(texts.interval.clone()),
        wide,
    )?;
    if let Some(toggle) = ui.widget_mut::<Toggle<DemoMessage>>(switch) {
        toggle.set_enabled(available);
    }
    if let Some(widget) = ui.widget_mut::<Slider<DemoMessage>>(slider) {
        widget.set_enabled(available && settings.enabled);
    }
    if let Some(AutosavePlace::Ready(directory)) = place {
        ui.add(
            column,
            Label::new(texts.folder.clone())
                .color(ColorToken::TextMuted)
                .wrapping(),
            wide,
        )?;
        ui.add(
            column,
            Label::new(directory.display().to_string()).styled(
                FamilyToken::Code,
                SizeToken::Body,
                Weight::Regular,
            ),
            wide,
        )?;
    }
    ui.frame(list);
    Ok(SavingWidgets {
        switch,
        slider,
        every,
    })
}

/// Shows `settings` in the section's `widgets` after a change: the sentence follows the interval,
/// the slider is enabled only with the switch on (and while automatic saving is `available`).
pub(super) fn refresh(
    ui: &mut Ui<DemoMessage>,
    widgets: SavingWidgets,
    texts: &SavingTexts,
    (settings, available): (AutosaveSettings, bool),
    list: &mut DisplayList,
) {
    if let Some(label) = ui.widget_mut::<Label>(widgets.every) {
        label.set_text(texts.every(settings.minutes));
    }
    ui.request_layout(widgets.every);
    if let Some(slider) = ui.widget_mut::<Slider<DemoMessage>>(widgets.slider) {
        slider.set_enabled(available && settings.enabled);
    }
    ui.request_record(widgets.slider);
    ui.frame(list);
}

#[cfg(test)]
mod tests {
    //! The interval's sentences and the slider's values.
    use super::*;

    #[test]
    fn the_sentences_follow_the_plural_rules() {
        let english =
            SavingTexts::new(&Localizer::new(orchestra_i18n::Locale::EnUs).unwrap()).unwrap();
        assert_eq!(english.every(1), "Save a copy every minute"); // i18n-ignore: test data
        assert_eq!(english.every(2), "Save a copy every 2 minutes"); // i18n-ignore: test data
        assert_eq!(english.every(60), "Save a copy every 60 minutes"); // i18n-ignore: test data
        // Out of range: clamped, as the timer does.
        assert_eq!(english.every(0), english.every(1));
        assert_eq!(english.every(200), english.every(60));
        let italian =
            SavingTexts::new(&Localizer::new(orchestra_i18n::Locale::It).unwrap()).unwrap();
        assert_eq!(italian.every(1), "Salva una copia ogni minuto"); // i18n-ignore: test data
        assert_eq!(italian.every(5), "Salva una copia ogni 5 minuti"); // i18n-ignore: test data
        assert_eq!(italian.reasons.len(), UNAVAILABLE_REASONS.len());
    }

    #[test]
    fn the_slider_sends_whole_minutes() {
        assert_eq!(
            interval_message(4.4),
            DemoMessage::Preferences(PreferencesMessage::AutosaveMinutes(4))
        );
        assert_eq!(minutes(0.0), 1);
        assert_eq!(minutes(99.0), 60);
        assert_eq!(minutes(f64::NAN), 1);
    }
}
