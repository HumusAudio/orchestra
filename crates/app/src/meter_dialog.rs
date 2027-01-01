// SPDX-License-Identifier: GPL-3.0-or-later

//! The *Time signature…* and *Group beats…* dialogs (SCALETTA F2.22b2, ADR-0066 precisions AH5–AH7,
//! AH10).
//!
//! # *Time signature…* (AH5–AH7)
//! A large form. On the left the common meters; on the right a field with the meter, a field with
//! the grouping of its beats and the ways of counting it, and the check box *Keep the contents of
//! the measures*. Under them a line says what is missing, or that the grouping can be changed later.
//!
//! # *Group beats…* (AH10)
//! A small form: the same field and list of groupings, for the selected bars, whose meter stays.
//!
//! # The fields hold the answer, the lists fill them
//! Choosing a row writes its text into the field beside it; typing selects the row that says the
//! same, and a text that no row says gets a row of its own at the end. So there is one answer,
//! always visible as text, and nothing to keep in step by hand but the row shown.
//!
//! # C and the cut C (F2.22b4, AI3, AI4)
//! They are typed `C` and `C|` and have a row each, "4/4, common time" and "2/2, cut time". From 4/4 to C
//! nothing but the sign changes, so the grouping stays in its field.
//!
//! # A mixed meter must be asked about (AH6, ADR-0019)
//! For 5/8, 7/8, 11/8… no counting is usual. The first row then says *Choose a grouping* and the
//! field is empty: *OK* and Enter are off until a grouping is there, the whole bar (`7`) included.
//! For every other meter the empty field is the usual counting, and *OK* is on at once.
//!
//! # Cost
//! A key typed: O(rows) texts (a dozen) and a layout of the dialog, only when the rows change.

use orchestra_core_model::{
    BarId, grouping_choices, grouping_text, is_mixed, meter_sign_text, meter_text,
    parse_bar_grouping, parse_grouping, parse_meter,
};
use orchestra_core_time::{BeatGrouping, Meter, MeterChange, MeterSymbol};
use orchestra_i18n::{FluentArgs, Localizer};
use orchestra_ui::{
    ButtonRole, ColorToken, DialogKind, DialogSpec, DisplayList, Flex, Label, LayoutProps, Length,
    ListBox, MenuModel, ScrollArea, Space, TextField, Toggle, Ui, WidgetId,
};

use crate::preferences::{set_label, with_menu};
use crate::window::WindowMessage;

/// The meters offered in the list: the usual simple ones, the compound ones, then the mixed ones.
/// Any other can be typed. The notation is the same in every language; C and the cut C stand beside the
/// meter they are (F2.22b4, AI3).
const COMMON: [&str; 16] = [
    "2/4", "3/4", "4/4", "C", "5/4", "6/4", "2/2", "C|", "3/2", "3/8", "6/8", "9/8", "12/8", "5/8",
    "7/8", "11/8",
];

/// What the controls and the buttons of the two dialogs say.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MeterMessage {
    /// The text of the meter's field changed: the whole of it.
    Meter(String),
    /// Another row of the common meters was chosen.
    Common(usize),
    /// The text of the grouping's field changed: the whole of it.
    Beats(String),
    /// Another row of the groupings was chosen.
    Way(usize),
    /// *Keep the contents of the measures* turned on or off.
    Keep(bool),
    /// *OK*, or Enter.
    Confirmed,
    /// *Cancel*, or Escape.
    Cancelled,
}

/// The message of the meter's field.
fn meter_typed(text: &str) -> WindowMessage {
    WindowMessage::Meter(MeterMessage::Meter(text.to_owned()))
}

/// The message of the grouping's field.
fn beats_typed(text: &str) -> WindowMessage {
    WindowMessage::Meter(MeterMessage::Beats(text.to_owned()))
}

/// What a dialog is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Subject {
    /// The meter from the start of this bar on.
    Meter(BarId),
    /// The beats of the selected bars, all of this meter.
    Beats(Meter),
}

/// What *OK* answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MeterAnswer {
    /// This meter from the start of this bar on; `keep`: every bar keeps its contents.
    Meter {
        /// The bar.
        bar: BarId,
        /// The meter and its grouping.
        change: MeterChange,
        /// The check box.
        keep: bool,
    },
    /// The selected bars counted by this grouping, or as their time signature with `None`.
    Beats(Option<BeatGrouping>),
}

/// The texts that change while a dialog is open, read once when it opens.
#[derive(Debug)]
struct Texts {
    /// The first row of the groupings when the meter has a usual counting (or, for *Group beats…*,
    /// follows the time signature).
    usual: String,
    /// The first row for a mixed meter: nothing chosen yet.
    choose: String,
    /// The row of C: the meter it is, and its name.
    common_time: String,
    /// The row of the cut C.
    cut_time: String,
    /// Under a text that is no meter.
    wrong_meter: String,
    /// Under a mixed meter without a grouping.
    missing: String,
    /// Under a mixed meter with its grouping: it can be changed bar by bar.
    later: String,
}

impl Texts {
    /// The texts in `localizer`'s language; `None` if one is missing. `usual` is the key of the
    /// first row.
    fn new(usual: &str, localizer: &Localizer) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        Some(Self {
            usual: text(usual)?,
            choose: text("meter-dialog-choose")?,
            common_time: sign_row(MeterSymbol::Common, localizer)?,
            cut_time: sign_row(MeterSymbol::Cut, localizer)?,
            wrong_meter: text("meter-dialog-wrong")?,
            missing: text("meter-dialog-missing")?,
            later: text("meter-dialog-later")?,
        })
    }
}

/// What the list says of the time signature drawn with `symbol`: "4/4, common time". The field holds
/// the sign itself (`C`), which alone would say little in a list, and nothing to a screen reader.
/// `None` for numbers or a missing message.
fn sign_row(symbol: MeterSymbol, localizer: &Localizer) -> Option<String> {
    let text = match symbol {
        MeterSymbol::Numbers => return None,
        MeterSymbol::Common => "C",
        MeterSymbol::Cut => "C|",
    };
    let (meter, _) = parse_meter(text)?;
    let mut args = FluentArgs::new();
    args.set("meter", meter_text(&meter));
    args.set("name", symbol_name(symbol, localizer)?);
    let row = localizer.format("meter-dialog-sign", Some(&args)).ok()?;
    Some(row.replace(['\u{2068}', '\u{2069}'], ""))
}

/// The name of the sign of a time signature, "common time"; `None` for numbers, which have none.
pub(crate) fn symbol_name(symbol: MeterSymbol, localizer: &Localizer) -> Option<String> {
    let key = match symbol {
        MeterSymbol::Numbers => return None,
        MeterSymbol::Common => "meter-common-time",
        MeterSymbol::Cut => "meter-cut-time",
    };
    localizer.format(key, None).ok()
}

/// One of the two dialogs while it is open.
#[derive(Debug)]
pub(crate) struct MeterDialog {
    /// What it is about.
    subject: Subject,
    /// The text of the meter's field now (the meter of the bars, in *Group beats…*).
    meter: String,
    /// The text of the grouping's field now.
    beats: String,
    /// The meter the grouping is for: the last text of the field that was one. While the user empties the
    /// field and types there is none, and a return to the same meter, or from 4/4 to C, keeps the
    /// grouping (AI4).
    counted: Meter,
    /// The check box.
    keep: bool,
    /// What each row of the common meters writes into the field, the typed one at the end if it is
    /// another.
    meters: Vec<String>,
    /// The text each row of the groupings writes into the field; the first is empty.
    ways: Vec<String>,
    /// The texts that change.
    texts: Texts,
    /// The dialog's panel.
    panel: WidgetId,
    /// The common meters and the meter's field; `None` in *Group beats…*.
    meter_widgets: Option<(WidgetId, WidgetId)>,
    /// The groupings.
    way_list: WidgetId,
    /// The grouping's field.
    beats_field: WidgetId,
    /// The line under everything.
    status: WidgetId,
}

/// The frame of a dialog whose title and message have the keys `title` and `message`.
fn spec(title: &str, message: &str, localizer: &Localizer) -> Option<DialogSpec<WindowMessage>> {
    let text = |key: &str| localizer.format(key, None).ok();
    Some(
        DialogSpec::new(DialogKind::Question, text(title)?, text(message)?)
            .button(
                text("dialog-ok")?,
                ButtonRole::Affirmative,
                WindowMessage::Meter(MeterMessage::Confirmed),
            )
            .button(
                text("dialog-cancel")?,
                ButtonRole::Cancel,
                WindowMessage::Meter(MeterMessage::Cancelled),
            ),
    )
}

/// A label in `parent`, and under it the text field it names, holding `text`; `menu` is the field's
/// context menu. Answers the field.
pub(crate) fn field(
    ui: &mut Ui<WindowMessage>,
    parent: WidgetId,
    label: String,
    (text, typed): (&str, fn(&str) -> WindowMessage),
    menu: Option<&MenuModel>,
) -> Option<WidgetId> {
    let wide = LayoutProps::default().width(Length::Fill(1.0));
    ui.add(parent, Label::new(label.clone()), wide).ok()?;
    let field = TextField::new(text, typed).on_change(typed).labelled(label);
    ui.add(parent, with_menu(field, menu), wide).ok()
}

/// `list` in a scroll area that takes the height left in `parent`. The small padding keeps the
/// list's focus ring inside the viewport, as in the *Instruments…* dialog.
fn scrolled(
    ui: &mut Ui<WindowMessage>,
    parent: WidgetId,
    list: ListBox<WindowMessage>,
) -> Option<WidgetId> {
    let wide = LayoutProps::default().width(Length::Fill(1.0));
    let fill = wide.height(Length::Fill(1.0));
    let scroll = ui.add(parent, ScrollArea::vertical(), fill).ok()?;
    let padded = ui
        .add(scroll, Flex::column(Space::None, Space::S), wide)
        .ok()?;
    ui.add(padded, list, wide).ok()
}

/// The list of the groupings, empty until [`MeterDialog::show_ways`] fills it.
fn way_list(label: String) -> ListBox<WindowMessage> {
    ListBox::new(Vec::new(), 0, |index| {
        WindowMessage::Meter(MeterMessage::Way(index))
    })
    .label(label)
}

impl MeterDialog {
    /// Opens *Time signature…* on the meter `present` (the one in force there) for the bar `bar`,
    /// the focus in the meter's field, whose context menu is `menu`. `None` if a message is missing
    /// (the catalogues' parity tests prevent it) or the interface's own tree is inconsistent
    /// (never expected).
    pub(crate) fn open_meter(
        ui: &mut Ui<WindowMessage>,
        (bar, present): (BarId, MeterChange),
        menu: Option<&MenuModel>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let text = |key: &str| localizer.format(key, None).ok();
        // Every text before the dialog opens: a missing one leaves nothing half built.
        let texts = Texts::new("meter-dialog-usual", localizer)?;
        let (common, label) = (text("meter-dialog-common")?, text("meter-dialog-meter")?);
        let (beats_label, keep) = (text("meter-dialog-beats")?, text("meter-dialog-keep")?);
        let frame = spec("meter-dialog-title", "meter-dialog-message", localizer)?;
        let (panel, content) = ui.open_large_form(frame, list).ok()?;
        let wide = LayoutProps::default().width(Length::Fill(1.0));
        let fill = wide.height(Length::Fill(1.0));
        let row = ui
            .add(content, Flex::row(Space::L, Space::None), fill)
            .ok()?;
        // The common meters are short: they take less room than the other side.
        let left = fill.width(Length::Fill(0.6));
        let left = ui
            .add(row, Flex::column(Space::S, Space::None), left)
            .ok()?;
        ui.add(left, Label::new(common.clone()), wide).ok()?;
        let meters = ListBox::new(Vec::new(), 0, |index| {
            WindowMessage::Meter(MeterMessage::Common(index))
        })
        .label(common);
        let meters = scrolled(ui, left, meters)?;
        let right = ui
            .add(row, Flex::column(Space::S, Space::None), fill)
            .ok()?;
        let meter = meter_sign_text(&present.meter, present.symbol);
        let meter_field = field(ui, right, label, (&meter, meter_typed), menu)?;
        let beats = present
            .grouping
            .map(|grouping| grouping_text(&grouping, &present.meter))
            // A mixed meter without a grouping is counted whole: that was the choice.
            .or_else(|| is_mixed(&present.meter).then(|| present.meter.numerator().to_string()))
            .unwrap_or_default();
        let beats_field = field(ui, right, beats_label.clone(), (&beats, beats_typed), menu)?;
        let ways = scrolled(ui, right, way_list(beats_label))?;
        let keep = Toggle::checkbox(keep, false, |on| {
            WindowMessage::Meter(MeterMessage::Keep(on))
        });
        ui.add(right, keep, wide).ok()?;
        let status = Label::new(String::new())
            .color(ColorToken::Text)
            .wrapping()
            .status();
        let status = ui.add(content, status, wide).ok()?;
        let mut dialog = Self {
            subject: Subject::Meter(bar),
            meter,
            beats,
            counted: present.meter,
            keep: false,
            meters: Vec::new(),
            ways: Vec::new(),
            texts,
            panel,
            meter_widgets: Some((meters, meter_field)),
            way_list: ways,
            beats_field,
            status,
        };
        dialog.show_meters(ui);
        dialog.show_ways(ui, localizer);
        dialog.show_state(ui, localizer);
        ui.set_focus(Some(meter_field), list).ok()?;
        dialog.show_rows(ui, list);
        Some(dialog)
    }

    /// Opens *Group beats…* for bars of `meter`, counted by `present` now (`None`: as their time
    /// signature says), the focus on the ways of counting. `None` as [`Self::open_meter`].
    pub(crate) fn open_beats(
        ui: &mut Ui<WindowMessage>,
        (meter, present): (Meter, Option<BeatGrouping>),
        menu: Option<&MenuModel>,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) -> Option<Self> {
        let texts = Texts::new("beats-dialog-section", localizer)?;
        let label = localizer.format("meter-dialog-beats", None).ok()?;
        let frame = spec("beats-dialog-title", "beats-dialog-message", localizer)?;
        let (panel, content) = ui.open_form(frame, list).ok()?;
        let wide = LayoutProps::default().width(Length::Fill(1.0));
        let beats = present.map_or_else(String::new, |g| grouping_text(&g, &meter));
        let beats_field = field(ui, content, label.clone(), (&beats, beats_typed), menu)?;
        // The form scrolls as a whole.
        let ways = ui.add(content, way_list(label), wide).ok()?;
        let status = Label::new(String::new())
            .color(ColorToken::Text)
            .wrapping()
            .status();
        let status = ui.add(content, status, wide).ok()?;
        let mut dialog = Self {
            subject: Subject::Beats(meter),
            meter: meter_text(&meter),
            beats,
            counted: meter,
            keep: false,
            meters: Vec::new(),
            ways: Vec::new(),
            texts,
            panel,
            meter_widgets: None,
            way_list: ways,
            beats_field,
            status,
        };
        dialog.show_ways(ui, localizer);
        dialog.show_state(ui, localizer);
        ui.set_focus(Some(ways), list).ok()?;
        dialog.show_rows(ui, list);
        Some(dialog)
    }

    /// Takes a change of the user's and shows what follows from it. A new meter empties the
    /// grouping, which was the old one's. The buttons change nothing here.
    pub(crate) fn choose(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        message: &MeterMessage,
        localizer: &Localizer,
        list: &mut DisplayList,
    ) {
        match message {
            MeterMessage::Meter(text) => self.set_meter(ui, text.clone(), localizer),
            MeterMessage::Common(index) => {
                let Some(text) = self.meters.get(*index).cloned() else {
                    return;
                };
                if let Some((_, field)) = self.meter_widgets {
                    write(ui, field, &text);
                }
                self.set_meter(ui, text, localizer);
            }
            MeterMessage::Beats(text) => {
                if *text == self.beats {
                    return;
                }
                self.beats.clone_from(text);
                self.show_ways(ui, localizer);
            }
            MeterMessage::Way(index) => {
                let Some(text) = self.ways.get(*index).cloned() else {
                    return;
                };
                write(ui, self.beats_field, &text);
                self.beats = text;
            }
            MeterMessage::Keep(on) => self.keep = *on,
            MeterMessage::Confirmed | MeterMessage::Cancelled => return,
        }
        self.show_state(ui, localizer);
        self.show_rows(ui, list);
    }

    /// Brings the selected rows into sight: a meter typed may be far down the list. Laid out first,
    /// since a row's place is only known then.
    fn show_rows(&self, ui: &mut Ui<WindowMessage>, list: &mut DisplayList) {
        ui.frame(list);
        if let Some((meters, _)) = self.meter_widgets {
            ui.bring_into_view(meters);
        }
        ui.bring_into_view(self.way_list);
        ui.frame(list);
    }

    /// The meter's field says `text` now.
    fn set_meter(&mut self, ui: &mut Ui<WindowMessage>, text: String, localizer: &Localizer) {
        let before = parse_meter(&self.meter);
        self.meter = text;
        let now = parse_meter(&self.meter);
        // The field sends its text again when it is committed, and "7 / 8" is 7/8 still.
        if now == before {
            return;
        }
        self.show_meters(ui);
        // 4/4 and C are the same meter: its grouping stays (AI4).
        if let Some((meter, _)) = now
            && meter != self.counted
        {
            self.counted = meter;
            if !self.beats.is_empty() {
                self.beats.clear();
                write(ui, self.beats_field, "");
            }
        }
        self.show_ways(ui, localizer);
    }

    /// The rows of the common meters, the meter typed selected; a text that is no meter leaves
    /// them as they were.
    fn show_meters(&mut self, ui: &mut Ui<WindowMessage>) {
        let (Some((list, _)), Some((meter, symbol))) =
            (self.meter_widgets, parse_meter(&self.meter))
        else {
            return;
        };
        let rows = COMMON.iter().map(|text| (*text).to_owned()).collect();
        let (signs, at) = with_typed(rows, meter_sign_text(&meter, symbol));
        let rows = signs
            .iter()
            .map(|sign| match parse_meter(sign) {
                Some((_, MeterSymbol::Common)) => self.texts.common_time.clone(),
                Some((_, MeterSymbol::Cut)) => self.texts.cut_time.clone(),
                _ => sign.clone(),
            })
            .collect();
        self.meters = signs;
        set_rows(ui, list, rows, at);
    }

    /// The rows of the ways of counting the meter typed, the grouping typed selected; none for a
    /// text that is no meter.
    fn show_ways(&mut self, ui: &mut Ui<WindowMessage>, localizer: &Localizer) {
        let Some((meter, _)) = parse_meter(&self.meter) else {
            self.ways = Vec::new();
            set_rows(ui, self.way_list, Vec::new(), 0);
            return;
        };
        let mixed = is_mixed(&meter);
        let mut ways = vec![String::new()];
        ways.extend(
            grouping_choices(&meter)
                .iter()
                .map(|grouping| grouping_text(grouping, &meter)),
        );
        let whole = meter.numerator().to_string();
        if mixed {
            ways.push(whole.clone());
        }
        // The grouping typed as its row would write it, so that "2 + 2+3" is 2+2+3.
        let typed = match parse_grouping(&self.beats, &meter) {
            Some(Some(grouping)) => grouping_text(&grouping, &meter),
            Some(None) if !self.beats.trim().is_empty() => whole.clone(),
            // Nothing, or no grouping: the first row.
            _ => String::new(),
        };
        let (ways, at) = with_typed(ways, typed);
        let first = if mixed && matches!(self.subject, Subject::Meter(_)) {
            &self.texts.choose
        } else {
            &self.texts.usual
        };
        let rows = ways
            .iter()
            .map(|way| {
                if way.is_empty() {
                    first.clone()
                } else if *way == whole {
                    named("meter-dialog-whole", "number", &whole, localizer)
                } else {
                    way.clone()
                }
            })
            .collect();
        self.ways = ways;
        set_rows(ui, self.way_list, rows, at);
    }

    /// The line under the controls, and whether *OK* can be pressed.
    fn show_state(&self, ui: &mut Ui<WindowMessage>, localizer: &Localizer) {
        let line = match (parse_meter(&self.meter), self.subject) {
            (None, _) => self.texts.wrong_meter.clone(),
            (Some((meter, _)), subject) => {
                let asks = is_mixed(&meter) && matches!(subject, Subject::Meter(_));
                if parse_grouping(&self.beats, &meter).is_none() {
                    named(
                        "meter-dialog-total",
                        "meter",
                        &meter_text(&meter),
                        localizer,
                    )
                } else if asks && self.beats.trim().is_empty() {
                    self.texts.missing.clone()
                } else if asks {
                    self.texts.later.clone()
                } else {
                    String::new()
                }
            }
        };
        set_label(ui, self.status, &line);
        // Fails only for a panel that is not there: the dialog is open.
        let _ = ui.set_default_enabled(self.panel, self.answer().is_some());
    }

    /// What *OK* has to do; `None` while something is missing or wrong, when *OK* is off.
    pub(crate) fn answer(&self) -> Option<MeterAnswer> {
        match self.subject {
            Subject::Meter(bar) => {
                let (meter, symbol) = parse_meter(&self.meter)?;
                if is_mixed(&meter) && self.beats.trim().is_empty() {
                    return None;
                }
                let grouping = parse_grouping(&self.beats, &meter)?;
                Some(MeterAnswer::Meter {
                    bar,
                    change: MeterChange {
                        meter,
                        grouping,
                        symbol,
                    },
                    keep: self.keep,
                })
            }
            Subject::Beats(meter) => {
                parse_bar_grouping(&self.beats, &meter).map(MeterAnswer::Beats)
            }
        }
    }
}

/// `rows` and the place of `typed` among them, added at the end if none says it.
fn with_typed(mut rows: Vec<String>, typed: String) -> (Vec<String>, usize) {
    let at = rows.iter().position(|row| *row == typed);
    let at = at.unwrap_or_else(|| {
        rows.push(typed);
        rows.len().saturating_sub(1)
    });
    (rows, at)
}

/// Shows `rows` in the list `id`, the row `at` selected; a new layout only when they changed.
fn set_rows(ui: &mut Ui<WindowMessage>, id: WidgetId, rows: Vec<String>, at: usize) {
    let Some(list) = ui.widget_mut::<ListBox<WindowMessage>>(id) else {
        return;
    };
    if list.items() == rows.as_slice() {
        list.set_selected(at);
        ui.request_record(id);
    } else {
        list.set_items(rows, Vec::new(), at);
        ui.request_layout(id);
    }
}

/// Writes `text` into the field `id`.
pub(crate) fn write(ui: &mut Ui<WindowMessage>, id: WidgetId, text: &str) {
    if let Some(field) = ui.widget_mut::<TextField<WindowMessage>>(id) {
        field.set_text(text);
        ui.request_layout(id);
    }
}

/// The message `key` with its one argument, without Fluent's isolation marks; empty if it is
/// missing (never: the parity test).
pub(crate) fn named(
    key: &str,
    argument: &'static str,
    value: &str,
    localizer: &Localizer,
) -> String {
    let mut args = FluentArgs::new();
    args.set(argument, value.to_owned());
    localizer
        .format(key, Some(&args))
        .map(|text| text.replace(['\u{2068}', '\u{2069}'], ""))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    //! The rows and the list of common meters; the dialogs themselves are tested in the window
    //! (`tests/note_input.rs`).
    use super::*;

    /// Every common meter is one, written as it is read back, and none is there twice.
    #[test]
    fn the_common_meters_are_meters() {
        for (i, text) in COMMON.iter().enumerate() {
            let (meter, symbol) = parse_meter(text).unwrap();
            assert_eq!(meter_sign_text(&meter, symbol), *text);
            assert!(!COMMON[..i].contains(text), "{text} twice");
        }
    }

    /// A text a row says selects it; another gets a row at the end.
    #[test]
    fn a_typed_text_has_a_row() {
        let rows = || vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(with_typed(rows(), "b".to_owned()), (rows(), 1));
        let (all, at) = with_typed(rows(), "c".to_owned());
        assert_eq!((all.len(), at), (3, 2));
    }
}
