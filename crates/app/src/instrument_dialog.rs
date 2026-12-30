// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Instruments…* dialog (SCALETTA F2.22e2, ADR-0068 IN8 and precisions AA1–AA9).
//!
//! # What it shows (AA1)
//! A large form (`Ui::open_large_form`) with two lists side by side. On the left the thirty kinds
//! of instrument in score order under the names of their five families, the transposing ones with
//! their key ("in B flat"); on the right the instruments of the score. *Add* under the first list,
//! *Remove* under the second, and a line saying what was just done, which screen readers hear.
//!
//! # How it is used (AA2)
//! A double click or Space on the left adds, Delete on the right removes; the buttons do the same.
//! Enter is *OK*, as in every dialog.
//!
//! # A plan, not an edit (AA3)
//! The dialog holds a [`Plan`]: the list the score will have, in its final order and with its
//! final names, computed again at each change. The document is untouched until *OK*, which turns
//! the plan into commands that the window runs in one transaction; a plan that ends as it began
//! answers nothing, so there is no empty undo step.
//!
//! # Names (Z10, AA4, AA5)
//! A new instrument is called as the interface calls its kind now, and from then on the name is
//! the user's text. Several new ones of the same kind are numbered from 1; next to one the score
//! already has they go on from its number, and that one keeps its name. The key of a transposing
//! instrument is not in its name. A new one gets its usual abbreviation too, with the same number
//! (F2.22e3b, AC10, AD1–AD5).
//!
//! *Names…*, a double click or Space on the right (F2.22e3b, AE1–AE2) open the dialog of the names
//! ([`crate::names_dialog`]) over this one; its *OK* changes the plan ([`InstrumentDialog::rename`]).
//!
//! # Cost
//! Opening: about forty short messages. A change: O(n) for n instruments in the plan, and one
//! layout of the dialog: far below a frame for any real score.

mod plan;

use orchestra_core_model::{Document, InstrumentFamily, InstrumentKind};
use orchestra_i18n::Localizer;
use orchestra_ui::{
    Button, ButtonRole, ColorToken, DialogKind, DialogSpec, DisplayList, FamilyToken, Flex, Label,
    LayoutProps, Length, ListBox, ScrollArea, SizeToken, Space, Ui, Weight, WidgetId,
};

use crate::names_dialog::NamesTarget;
use crate::preferences::set_label;
use crate::template::Template;
use crate::window::WindowMessage;
pub(crate) use plan::InstrumentChanges;
use plan::Plan;

/// What the dialog's controls and buttons say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstrumentMessage {
    /// Another row of a list was selected: the lists keep it, nothing to do.
    Selected,
    /// *Add*: the kind selected on the left.
    Add,
    /// *Remove*: the instrument selected on the right.
    Remove,
    /// *Names…*, a double click or Space on the right (F2.22e3b).
    Names,
    /// *OK*.
    Confirmed,
    /// *Cancel*, or Escape.
    Cancelled,
}

/// The dialog while it is open.
#[derive(Debug)]
pub(crate) struct InstrumentDialog {
    /// What *OK* will do.
    plan: Plan,
    /// The names of the kinds, in [`InstrumentKind::ALL`]'s order.
    names: Vec<KindName>,
    /// The list of kinds.
    kinds: WidgetId,
    /// The list of the score's instruments.
    score: WidgetId,
    /// *Remove*, disabled while the score's list is empty.
    remove: WidgetId,
    /// *Names…*, disabled with *Remove* when the list is empty.
    rename: WidgetId,
    /// The line that says what was just done.
    status: WidgetId,
}

/// The two names of an instrument: a kind's own in the interface's language, or the user's.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct KindName {
    /// The full name, printed before the first system.
    pub(crate) name: String,
    /// The abbreviation, printed before the others; empty for none.
    pub(crate) abbreviation: String,
}

/// The names of `kind` in the interface's language, without a number: its message, and the one with
/// `-short` after the key (the tests check all sixty in the six languages). O(1).
pub(crate) fn kind_name(kind: InstrumentKind, localizer: &Localizer) -> Option<KindName> {
    let key = name_message(kind);
    Some(KindName {
        name: localizer.format(key, None).ok()?,
        abbreviation: localizer.format(&format!("{key}-short"), None).ok()?,
    })
}

/// The texts of the list of kinds, one per kind in [`InstrumentKind::ALL`]'s order.
struct KindTexts {
    /// The names.
    names: Vec<KindName>,
    /// The keys of the transposing ones, empty for the others.
    keys: Vec<String>,
    /// The families, each above its first kind.
    families: Vec<(usize, String)>,
}

impl KindTexts {
    /// The texts in `localizer`'s language; `None` if one is missing.
    fn new(localizer: &Localizer) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        let mut texts = Self {
            names: Vec::with_capacity(InstrumentKind::ALL.len()),
            keys: Vec::with_capacity(InstrumentKind::ALL.len()),
            families: Vec::new(),
        };
        let mut last = None;
        for (index, kind) in InstrumentKind::ALL.into_iter().enumerate() {
            texts.names.push(kind_name(kind, localizer)?);
            texts.keys.push(match key_message(kind) {
                Some(key) => text(key)?,
                None => String::new(),
            });
            // The kinds are in score order, so each family is one run of them.
            if last != Some(kind.family()) {
                last = Some(kind.family());
                texts
                    .families
                    .push((index, text(family_message(kind.family()))?));
            }
        }
        Some(texts)
    }
}

/// The dialog's frame: title, message, *OK* and *Cancel*; `None` if a text is missing.
fn spec(localizer: &Localizer) -> Option<DialogSpec<WindowMessage>> {
    let text = |key: &str| localizer.format(key, None).ok();
    Some(
        DialogSpec::new(
            DialogKind::Question,
            text("instruments-dialog-title")?,
            text("instruments-dialog-message")?,
        )
        .button(
            text("dialog-ok")?,
            ButtonRole::Affirmative,
            WindowMessage::Instruments(InstrumentMessage::Confirmed),
        )
        .button(
            text("dialog-cancel")?,
            ButtonRole::Cancel,
            WindowMessage::Instruments(InstrumentMessage::Cancelled),
        ),
    )
}

impl InstrumentDialog {
    /// Opens the dialog on the instruments of `doc`, with the focus on the kinds. `None` if a
    /// message is missing (the catalogues' parity tests prevent it) or the interface's own tree
    /// is inconsistent (never expected).
    pub(crate) fn open(
        ui: &mut Ui<WindowMessage>,
        doc: &Document,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let kinds = KindTexts::new(localizer)?;
        let numbered = Template::new(localizer, "instrument-numbered", &["name", "number"]).ok()?;
        let plan = Plan::new(doc, numbered);
        let (available, in_score) = (
            text("instruments-dialog-available")?,
            text("instruments-dialog-score")?,
        );
        let add = text("instruments-dialog-add")?;
        let (remove, rename) = (
            text("instruments-dialog-remove")?,
            text("instruments-dialog-names")?,
        );
        let (_, content) = ui.open_large_form(spec(localizer)?, list).ok()?;
        let wide = LayoutProps::default().width(Length::Fill(1.0));
        let row = ui
            .add(
                content,
                Flex::row(Space::L, Space::None),
                wide.height(Length::Fill(1.0)),
            )
            .ok()?;
        let names = kinds.names.clone();
        let shown = kinds.names.into_iter().map(|kind| kind.name).collect();
        let kinds = ListBox::new(shown, 0, selected)
            .details(kinds.keys)
            .headings(kinds.families)
            .on_activate(|_| WindowMessage::Instruments(InstrumentMessage::Add))
            .label(available.clone());
        let buttons = [(add, InstrumentMessage::Add)];
        let (kinds, _) = side(ui, row, available, kinds, buttons)?;
        let score = ListBox::new(plan.names(), 0, selected)
            .on_activate(|_| WindowMessage::Instruments(InstrumentMessage::Names))
            .on_remove(|_| WindowMessage::Instruments(InstrumentMessage::Remove))
            .label(in_score.clone());
        let buttons = [
            (remove, InstrumentMessage::Remove),
            (rename, InstrumentMessage::Names),
        ];
        let (score, [remove, rename]) = side(ui, row, in_score, score, buttons)?;
        for button in [remove, rename] {
            if let Some(button) = ui.widget_mut::<Button<WindowMessage>>(button) {
                button.set_enabled(!plan.entries.is_empty());
            }
        }
        let status = Label::new(String::new())
            .color(ColorToken::TextMuted)
            .status();
        let status = ui.add(content, status, wide).ok()?;
        ui.set_focus(Some(kinds), list).ok()?;
        Some(Self {
            plan,
            names,
            kinds,
            score,
            remove,
            rename,
            status,
        })
    }

    /// Carries out *Add* or *Remove* on the plan and shows it: the score's list again, the
    /// instrument added selected and in sight (after a removal the one that took its place), and
    /// the status line. The other messages change nothing.
    pub(crate) fn change(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        message: InstrumentMessage,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) {
        let Some((at, key, name)) = (match message {
            InstrumentMessage::Add => self.add(chosen(ui, self.kinds)),
            InstrumentMessage::Remove => self.take_out(chosen(ui, self.score)),
            InstrumentMessage::Selected
            | InstrumentMessage::Names
            | InstrumentMessage::Confirmed
            | InstrumentMessage::Cancelled => None,
        }) else {
            return;
        };
        self.show(ui, (at, key, &name), localizer, list);
    }

    /// Shows the plan as it is now: the list on the right with the item `at` selected and in sight,
    /// the buttons under it, and the message `key` about the instrument `name`, said too.
    fn show(
        &self,
        ui: &mut Ui<WindowMessage>,
        (at, key, name): (usize, &str, &str),
        localizer: &Localizer,
        list: &mut DisplayList,
    ) {
        if let Some(score) = ui.widget_mut::<ListBox<WindowMessage>>(self.score) {
            score.set_items(self.plan.names(), Vec::new(), at);
        }
        ui.request_layout(self.score);
        for id in [self.remove, self.rename] {
            if let Some(button) = ui.widget_mut::<Button<WindowMessage>>(id) {
                button.set_enabled(!self.plan.entries.is_empty());
            }
            ui.request_record(id);
        }
        if let Ok(said) = Template::new(localizer, key, &["name"]) {
            set_label(ui, self.status, &said.fill(&[name]));
        }
        // Laid out first: the row's place is only known then. Then scrolled to it.
        ui.frame(list);
        ui.bring_into_view(self.score);
        ui.frame(list);
    }

    /// Adds the kind of row `index`: its place in the score, the message that says so and its
    /// name. `None` past the end of the list (never).
    fn add(&mut self, index: usize) -> Option<(usize, &'static str, String)> {
        let kind = *InstrumentKind::ALL.get(index)?;
        let at = self.plan.add(kind, self.names.get(index)?);
        let name = self.plan.entries.get(at)?.names.name.clone();
        Some((at, "instruments-dialog-added", name))
    }

    /// Takes the score's instrument in row `at` out, answering as [`Self::add`]; `None` when the
    /// list is empty.
    fn take_out(&mut self, at: usize) -> Option<(usize, &'static str, String)> {
        let name = self.plan.entries.get(at)?.names.name.clone();
        let names = &self.names;
        self.plan.remove(at, |kind| base_of(names, kind));
        Some((at, "instruments-dialog-removed", name))
    }

    /// The instrument selected on the right as the names' dialog needs it: its place, what it is
    /// and its names; `None` in an empty list. O(1).
    pub(crate) fn chosen_names(
        &self,
        ui: &Ui<WindowMessage>,
    ) -> Option<(NamesTarget, Option<InstrumentKind>, KindName)> {
        let at = chosen(ui, self.score);
        let entry = self.plan.entries.get(at)?;
        Some((NamesTarget::Planned(at), entry.kind(), entry.names.clone()))
    }

    /// The names' dialog answered `names` for the instrument at `at` (AE1): the plan takes them, and
    /// the list and the status line follow. Nothing if they are the ones it had.
    pub(crate) fn rename(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        at: usize,
        names: KindName,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) {
        let name = names.name.clone();
        let own = &self.names;
        if self.plan.rename(at, names, |kind| base_of(own, kind)) {
            self.show(
                ui,
                (at, "instruments-dialog-renamed", &name),
                localizer,
                list,
            );
        }
    }

    /// What *OK* has to do; `None` when the instruments are those the dialog opened on.
    pub(crate) fn answer(&self) -> Option<InstrumentChanges> {
        self.plan.changes()
    }
}

/// The own names of `kind` among `names`, the ones of [`InstrumentKind::ALL`] in order. O(kinds).
fn base_of(names: &[KindName], kind: InstrumentKind) -> KindName {
    let index = InstrumentKind::ALL.iter().position(|k| *k == kind);
    index
        .and_then(|i| names.get(i).cloned())
        .unwrap_or_default()
}

/// The message of both lists when another row is selected.
const fn selected(_: usize) -> WindowMessage {
    WindowMessage::Instruments(InstrumentMessage::Selected)
}

/// The row selected in the list `id`.
fn chosen(ui: &Ui<WindowMessage>, id: WidgetId) -> usize {
    ui.widget::<ListBox<WindowMessage>>(id)
        .map_or(0, ListBox::selected)
}

/// One side of the dialog in `row`: `title`, `list` in a scroll area that takes the height left,
/// and a line of `buttons`. Answers the IDs of the list and of the buttons, in their order.
fn side<const N: usize>(
    ui: &mut Ui<WindowMessage>,
    row: WidgetId,
    title: String,
    list: ListBox<WindowMessage>,
    buttons: [(String, InstrumentMessage); N],
) -> Option<(WidgetId, [WidgetId; N])> {
    let wide = LayoutProps::default().width(Length::Fill(1.0));
    let fill = wide.height(Length::Fill(1.0));
    let side = ui
        .add(row, Flex::column(Space::S, Space::None), fill)
        .ok()?;
    let title = Label::new(title).styled(FamilyToken::Ui, SizeToken::Body, Weight::SemiBold);
    ui.add(side, title, wide).ok()?;
    let scroll = ui.add(side, ScrollArea::vertical(), fill).ok()?;
    // The small padding keeps the list's focus ring inside the viewport, which clips everything
    // (the rule of `ScrollArea`'s documentation).
    let padded = ui
        .add(scroll, Flex::column(Space::None, Space::S), wide)
        .ok()?;
    let list = ui.add(padded, list, wide).ok()?;
    let line = Flex::row(Space::S, Space::None);
    let line = ui.add(side, line, LayoutProps::default()).ok()?;
    let mut ids = [line; N];
    for (id, (name, message)) in ids.iter_mut().zip(buttons) {
        let button = Button::new(name, WindowMessage::Instruments(message));
        *id = ui.add(line, button, LayoutProps::default()).ok()?;
    }
    Some((list, ids))
}

/// The Fluent message of a family's name. Glossary: `instrument_families`.
const fn family_message(family: InstrumentFamily) -> &'static str {
    match family {
        InstrumentFamily::Woodwinds => "instrument-family-woodwinds",
        InstrumentFamily::Brass => "instrument-family-brass",
        InstrumentFamily::KeyboardsAndPlucked => "instrument-family-keyboards-plucked",
        InstrumentFamily::Voices => "instrument-family-voices",
        InstrumentFamily::Strings => "instrument-family-strings",
    }
}

/// The Fluent message of the key a new instrument of `kind` is in ("in B flat"), read from its
/// transposition: the letter a written C sounds as. `None` for one at concert pitch or an octave
/// away, which has no key to name. O(1).
fn key_message(kind: InstrumentKind) -> Option<&'static str> {
    // Letters above C, whatever the octave: the table's instruments are in B♭, E♭ and F only
    // (the test below fails for a kind in another key without a message).
    match kind.transposition().ok()?.steps().rem_euclid(7) {
        2 => Some("instrument-in-e-flat"),
        3 => Some("instrument-in-f"),
        6 => Some("instrument-in-b-flat"),
        _ => None,
    }
}

/// The Fluent message of a kind's name. Glossary: `instrument_names`.
const fn name_message(kind: InstrumentKind) -> &'static str {
    match kind {
        InstrumentKind::Piccolo => "instrument-piccolo",
        InstrumentKind::Flute => "instrument-flute",
        InstrumentKind::Oboe => "instrument-oboe",
        InstrumentKind::EnglishHorn => "instrument-english-horn",
        InstrumentKind::Clarinet => "instrument-clarinet",
        InstrumentKind::BassClarinet => "instrument-bass-clarinet",
        InstrumentKind::AltoSaxophone => "instrument-alto-saxophone",
        InstrumentKind::TenorSaxophone => "instrument-tenor-saxophone",
        InstrumentKind::BaritoneSaxophone => "instrument-baritone-saxophone",
        InstrumentKind::Bassoon => "instrument-bassoon",
        InstrumentKind::Horn => "instrument-horn",
        InstrumentKind::Trumpet => "instrument-trumpet",
        InstrumentKind::Trombone => "instrument-trombone",
        InstrumentKind::Euphonium => "instrument-euphonium",
        InstrumentKind::Tuba => "instrument-tuba",
        InstrumentKind::Piano => "instrument-piano",
        InstrumentKind::Harpsichord => "instrument-harpsichord",
        InstrumentKind::Organ => "instrument-organ",
        InstrumentKind::Harp => "instrument-harp",
        InstrumentKind::Guitar => "instrument-guitar",
        InstrumentKind::Soprano => "instrument-soprano-voice",
        InstrumentKind::MezzoSoprano => "instrument-mezzo-soprano-voice",
        InstrumentKind::Alto => "instrument-alto-voice",
        InstrumentKind::Tenor => "instrument-tenor-voice",
        InstrumentKind::Baritone => "instrument-baritone-voice",
        InstrumentKind::Bass => "instrument-bass-voice",
        InstrumentKind::Violin => "instrument-violin",
        InstrumentKind::Viola => "instrument-viola",
        InstrumentKind::Cello => "instrument-cello",
        InstrumentKind::DoubleBass => "instrument-double-bass",
    }
}

#[cfg(test)]
mod tests {
    //! The texts of the kinds, in the six languages.
    use super::*;
    use orchestra_i18n::Locale;

    /// Exactly the transposing kinds that are not an octave away name a key.
    #[test]
    fn transposing_instruments_name_their_key() {
        for kind in InstrumentKind::ALL {
            let steps = kind.transposition().unwrap().steps();
            assert_eq!(key_message(kind).is_some(), steps % 7 != 0, "{kind:?}");
        }
    }

    /// Every kind has a name in every language, two of a family never the same one, under the
    /// five families.
    #[test]
    fn every_kind_has_its_name_under_its_family() {
        for locale in Locale::ALL {
            let texts = KindTexts::new(&Localizer::new(locale).unwrap()).unwrap();
            assert_eq!(texts.families.len(), 5, "{locale:?}");
            // AD1–AD5: every kind has an abbreviation, no two alike, never longer than the name.
            let short: std::collections::BTreeSet<_> = texts
                .names
                .iter()
                .map(|n| n.abbreviation.as_str())
                .collect();
            assert_eq!(short.len(), InstrumentKind::ALL.len(), "{locale:?}");
            assert!(texts.names.iter().all(|n| {
                !n.abbreviation.is_empty()
                    && n.abbreviation.chars().count() <= n.name.chars().count()
            }));
            for (index, kind) in InstrumentKind::ALL.iter().enumerate() {
                for (other, before) in InstrumentKind::ALL.iter().enumerate().take(index) {
                    assert!(
                        kind.family() != before.family()
                            || texts.names[index].name != texts.names[other].name,
                        "{locale:?}: {kind:?} and {before:?}"
                    );
                }
            }
        }
    }
}
