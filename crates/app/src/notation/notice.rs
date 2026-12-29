// SPDX-License-Identifier: GPL-3.0-or-later

//! What a score without instruments shows (SCALETTA F2.22e2, ADR-0068 IN8 and AA6).
//!
//! # Why
//! *New* asks nothing and makes a score with no instrument (owner's choice Z8), so its page is
//! blank and nothing can be written on it. Over the middle of the view a small panel says so and
//! holds the button that opens the *Instruments…* dialog. It is there exactly while the
//! document has no track: after *New*, but also after the last instrument was removed or its
//! addition undone. It is derived from the document at every edit, never stored in it.
//!
//! # Its place
//! The third child of the score area, after the scroll area and the screen reader's live node, so
//! it is drawn over the page and does not scroll with it. The button takes the focus in the
//! order of the tree, after the score's column of pages.

use orchestra_i18n::Localizer;
use orchestra_ui::{
    Align, Button, ColorToken, Constraints, DisplayList, EventCx, Flex, Handled, Label, LayoutCx,
    LayoutProps, RecordCx, Recorder, Rect, RoundedRect, Size, Space, StrokeStyle, Ui, Widget,
    WidgetEvent, WidgetId,
};

use super::reading;
use crate::WindowMessage;
use crate::preferences::set_label;

/// The widest the panel may be, logical pixels: about sixty characters a line, a width that reads
/// easily (the dialogs' messages wrap at a similar one).
const WIDEST: f32 = 420.0;

/// The panel's box: an overlay's surface with the menus' corner and a line around it, as large as
/// its one child, a column with its own padding.
#[derive(Debug)]
struct NoticePanel;

impl Widget<WindowMessage> for NoticePanel {
    fn measure(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, constraints: Constraints) -> Size {
        if cx.child_count() == 0 {
            return constraints.constrain(Size::ZERO);
        }
        let room = Size::new(constraints.max.width.min(WIDEST), constraints.max.height);
        let size = cx.measure_child(0, Constraints::loose(room));
        constraints.constrain(size)
    }

    fn arrange(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, rect: Rect) {
        if cx.child_count() > 0 {
            cx.place_child(0, rect);
        }
    }

    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        let radius = f32::from(cx.shape.corner_radius);
        recorder.fill_rounded_rect(
            RoundedRect::new(cx.rect, radius),
            ColorToken::SurfaceOverlay,
        );
        // The line inside the box's edge, so nothing is drawn outside the widget.
        let width = f32::from(cx.shape.line_width.max(1));
        recorder.stroke_rounded_rect(
            RoundedRect::new(cx.rect.inflate(-width / 2.0), radius),
            StrokeStyle::new(width),
            ColorToken::Border,
        );
    }

    /// A press on the panel stays here: it is no click on the page under it, which would clear
    /// the selection.
    fn event(&mut self, _cx: &mut EventCx<'_, WindowMessage>, event: &WidgetEvent<'_>) -> Handled {
        match event {
            WidgetEvent::PointerButton { .. } | WidgetEvent::PointerMoved { .. } => Handled::Yes,
            _ => Handled::No,
        }
    }
}

/// The notice while it is shown: the IDs of its widgets.
#[derive(Debug, Clone, Copy)]
pub(super) struct Notice {
    /// The panel, removed with everything in it.
    panel: WidgetId,
    /// The sentence.
    label: WidgetId,
    /// The *Instruments…* button.
    button: WidgetId,
}

impl Notice {
    /// Adds the notice to `area`, in `localizer`'s language. `None` if a text is missing (the
    /// catalogues' parity tests prevent it) or `area` is not there: the page is then just blank.
    pub(super) fn show(
        ui: &mut Ui<WindowMessage>,
        area: WidgetId,
        localizer: &Localizer,
    ) -> Option<Self> {
        let (sentence, name) = texts(localizer)?;
        let props = LayoutProps::default();
        let panel = ui.add(area, NoticePanel, props).ok()?;
        let column = ui
            .add(panel, Flex::column(Space::M, Space::L), props)
            .ok()?;
        let label = ui
            .add(column, Label::new(sentence).wrapping(), props)
            .ok()?;
        let button = ui
            .add(
                column,
                Button::new(name, WindowMessage::OpenInstruments),
                props.align(Align::Center, Align::Start),
            )
            .ok()?;
        Some(Self {
            panel,
            label,
            button,
        })
    }

    /// The button.
    pub(super) const fn button(self) -> WidgetId {
        self.button
    }

    /// Takes the notice away.
    pub(super) fn hide(self, ui: &mut Ui<WindowMessage>, list: &mut DisplayList) {
        // Fails only for a widget that is not there: nothing to take away then.
        let _ = ui.remove(self.panel, list);
    }

    /// The texts again, in `localizer`'s language (F2.13); the old ones if one is missing.
    pub(super) fn set_texts(self, ui: &mut Ui<WindowMessage>, localizer: &Localizer) {
        let Some((sentence, name)) = texts(localizer) else {
            return;
        };
        set_label(ui, self.label, &sentence);
        let changed = ui
            .widget_mut::<Button<WindowMessage>>(self.button)
            .is_some_and(|button| {
                let changed = button.text() != name;
                button.set_text(&name);
                changed
            });
        if changed {
            ui.request_layout(self.button);
        }
    }
}

/// The sentence and the button's name: the menu's own, so the two are always the same command.
fn texts(localizer: &Localizer) -> Option<(String, String)> {
    Some((
        reading::no_instruments(localizer)?,
        localizer.format("menu-add-instruments", None).ok()?,
    ))
}
