// SPDX-License-Identifier: GPL-3.0-or-later

//! # Meters and beats in the main window (F2.22b2, ADR-0066 precisions AH5–AH10)
//!
//! The window's side of the *Time signature…* and *Group beats…* dialogs ([`crate::meter_dialog`])
//! and of a double click on a time signature. The model says what each answer means
//! (`orchestra_core_model::meter_input`); this module opens the dialogs on the selection, runs the
//! commands in one undo step and keeps the selection and the caret on a bar that exists.
//!
//! # Cost
//! A new meter writes again the music up to the next one (ADR-0026 R11: a rare command, which may
//! take more than a frame on a large score); the benchmark `meter_step` measures the whole path.

use std::num::NonZeroU64;

use orchestra_core_model::{
    BarCell, BarId, Caret, Command, Selected, beats_of, group_beats_commands, set_meter_command,
};
use orchestra_ui::DisplayList;

use super::MainWindow;
use crate::meter_dialog::{MeterAnswer, MeterDialog, MeterMessage};
use crate::notation::reading;

impl MainWindow {
    /// *Time signature…*, Shift+M (AH5): the dialog for the first selected bar (in note input
    /// with nothing selected, the caret's). Nothing without one (the action is disabled then).
    pub(super) fn open_meter_dialog(&mut self, list: &mut DisplayList) {
        let selection = self.bars_selection();
        let bar = self.flow.as_ref().and_then(|flow| {
            let document = flow.project().editor().document();
            let (first, _) = selection.bar_span(document)?;
            document.bars().id_at(first)
        });
        if let Some(bar) = bar {
            self.open_meter_at(bar, list);
        }
    }

    /// A double click on the object `raw` (AH9): the dialog of a time signature, on its bar;
    /// nothing for any other object.
    pub(super) fn open_object(&mut self, raw: NonZeroU64, list: &mut DisplayList) {
        let object = self
            .flow
            .as_ref()
            .map(|flow| flow.project().editor().document().selectable(raw));
        if let Some(Selected::Meter(bar)) = object {
            self.open_meter_at(bar, list);
        }
    }

    /// The *Time signature…* dialog on the meter in force at `bar`.
    fn open_meter_at(&mut self, bar: BarId, list: &mut DisplayList) {
        let (Some(flow), Some(localizer)) = (self.flow.as_ref(), self.localizer.as_deref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(present) = document
            .bars()
            .index_of(bar)
            .and_then(|index| document.meter_map().meter_change_in_force(index))
        else {
            return;
        };
        let menu = self.actions.as_ref().map(crate::actions::field_menu);
        self.meter_dialog =
            MeterDialog::open_meter(&mut self.ui, (bar, present), menu.as_ref(), localizer, list);
    }

    /// *Group beats…* (AH10): the dialog for the selected bars; when they are of different meters,
    /// or free, the reason why not is said and shown.
    pub(super) fn open_beats_dialog(&mut self, list: &mut DisplayList) {
        let selection = self.bars_selection();
        let (Some(flow), Some(localizer)) = (self.flow.as_ref(), self.localizer.as_deref()) else {
            return;
        };
        let document = flow.project().editor().document();
        let Some(present) = beats_of(document, &selection) else {
            self.say_and_show(|localizer| reading::plain("score-refused-beats", localizer));
            return;
        };
        let menu = self.actions.as_ref().map(crate::actions::field_menu);
        self.meter_dialog =
            MeterDialog::open_beats(&mut self.ui, present, menu.as_ref(), localizer, list);
    }

    /// A message of either dialog: a choice is shown at once, *OK* carries out the answer (it is
    /// off while there is none).
    pub(super) fn meter_message(&mut self, message: &MeterMessage, list: &mut DisplayList) {
        let (Some(dialog), Some(localizer)) =
            (self.meter_dialog.as_mut(), self.localizer.as_deref())
        else {
            return;
        };
        match message {
            MeterMessage::Cancelled => self.meter_dialog = None,
            MeterMessage::Confirmed => {
                let answer = dialog.answer();
                self.meter_dialog = None;
                match answer {
                    Some(MeterAnswer::Meter { bar, change, keep }) => {
                        self.set_meter(bar, change, keep, list);
                    }
                    Some(MeterAnswer::Beats(grouping)) => self.group_beats(grouping, list),
                    None => {}
                }
            }
            _ => dialog.choose(&mut self.ui, message, localizer, list),
        }
    }

    /// Makes `change` the meter from `bar` on (AH7), in one undo step, and says it. Nothing when
    /// it is what the bar's time signature says already.
    fn set_meter(
        &mut self,
        bar: BarId,
        change: orchestra_core_time::MeterChange,
        keep: bool,
        list: &mut DisplayList,
    ) {
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let staff = Caret::start(document, &self.bars_selection(), None)
            .and_then(|caret| Some(document.voice(caret.voice)?.1.home_staff()));
        let command = match set_meter_command(document, bar, change, keep) {
            Ok(Some(command)) => command,
            Ok(None) => return,
            Err(error) => {
                self.say_refusal(&error.into());
                return;
            }
        };
        if self.run_meter(&[command], staff.map(|staff| BarCell { staff, bar }), list) {
            self.say(|localizer| reading::meter_name(&change, localizer));
        }
    }

    /// Runs `commands`, which may take bars away, in one undo step, and answers whether they ran.
    /// The bars selected may be gone: `cell` is then selected, so that the keyboard always stands
    /// somewhere, and note input goes on there.
    fn run_meter(
        &mut self,
        commands: &[Command],
        cell: Option<BarCell>,
        list: &mut DisplayList,
    ) -> bool {
        let ran = self.run_transaction(list, |tx| {
            for command in commands {
                tx.execute(command)?;
            }
            Ok(())
        });
        if ran.is_err() {
            return false;
        }
        if self.selection.is_empty()
            && let Some(cell) = cell
        {
            self.selection.select_bar(cell);
            self.show_selection_now();
        }
        self.caret_to_selection();
        self.sync_edit_actions();
        true
    }

    /// Counts the selected bars by `grouping` (AH10), in one undo step, and says and shows how many
    /// changed: only the beams show it on the page.
    fn group_beats(
        &mut self,
        grouping: Option<orchestra_core_time::BeatGrouping>,
        list: &mut DisplayList,
    ) {
        let selection = self.bars_selection();
        let Some(flow) = self.flow.as_ref() else {
            return;
        };
        let document = flow.project().editor().document();
        let commands = group_beats_commands(document, &selection, grouping);
        if !commands.is_empty() && self.run_commands(&commands, list) {
            self.say_and_show(|localizer| reading::beats_grouped(commands.len(), localizer));
        }
    }

    /// Whether Delete was asked for the first time signature of the score, which it needs (AH9):
    /// the reason is said and shown.
    pub(super) fn refuse_first_meter(&mut self) {
        let first = self.flow.as_ref().is_some_and(|flow| {
            let document = flow.project().editor().document();
            let bar = document.bars().ids().first().copied();
            self.selection
                .objects()
                .iter()
                .any(|object| matches!(*object, Selected::Meter(at) if Some(at) == bar))
        });
        if first {
            self.say_and_show(|localizer| reading::plain("score-refused-first-meter", localizer));
        }
    }
}
