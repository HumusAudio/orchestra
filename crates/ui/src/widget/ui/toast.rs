// SPDX-License-Identifier: GPL-3.0-or-later

//! The toast (F2.22h, ADR-0066 precisions W1–W8): one short message at the bottom of a part of the
//! window, which goes away by itself. The application shows it to say why a command did nothing.
//!
//! # What it is
//! The tooltip's widget ([`Tooltip`]) with another look: wider, body-size text, a border in the
//! `warning` colour (W3). A root of its own in the arena, like the tooltip and the menus,
//! recorded in the layer just above the main interface ([`TOAST_LAYER`]), so menus and dialogs
//! cover it.
//!
//! # It never gets in the way (W6)
//! Hit testing starts from the main interface, a modal layer or a menu, never from the toast: the
//! pointer, presses and the wheel reach what is under it. It takes no focus and no key.
//!
//! # One at a time, for a while (W4, W5)
//! [`Ui::show_toast`] replaces the message shown, if any, and starts [`TOAST_TIME`] again. When it
//! is over, [`Ui::advance`] hides it; [`Ui::next_wakeup`] counts it, so an idle window sleeps until
//! then. The application hides it earlier with [`Ui::hide_toast`] when the message is out of date.
//!
//! # Not for assistive technologies (W7)
//! Its nodes are left out of the accessibility tree, as the tooltip's: the application says the same
//! words through its own live node, and a second node would have them read twice.
//!
//! # Cost
//! Showing: one string copied (its capacity is kept), one text laid out, one segment recorded.
//! Hiding: one empty segment. While nothing is shown, a test of a flag per frame. The widget is made
//! the first time and kept, hidden, so nothing allocates once a text as long has been shown.

use std::time::{Duration, Instant};

use crate::draw::geometry::Rect;
use crate::widget::layout::{Constraints, LayoutProps, Size};
use crate::widget::tooltip::Tooltip;
use crate::widget::tree::WidgetId;

use super::Ui;

/// How long a toast stays (owner's choice W4 = A): long enough to read a sentence of a dozen
/// words, short enough not to cover the music for long.
pub const TOAST_TIME: Duration = Duration::from_secs(5);

/// The display-list layer of the toast: above the main interface (0), below every dialog and menu
/// ([`super::FIRST_MENU_LAYER`]).
pub(super) const TOAST_LAYER: u32 = 1;

/// The space left between the toast and the edges of the part of the window it is over, logical
/// pixels: clear of a scroll bar along the bottom or the right edge.
const MARGIN: f32 = 24.0;

/// What the interface knows about the toast (see the module documentation).
#[derive(Debug, Default)]
pub(super) struct ToastState {
    /// Its widget's slot, once one has been shown; kept, hidden, afterwards.
    pub(super) root: Option<usize>,
    /// While one is shown: the widget it is over, and when it goes away.
    shown: Option<(WidgetId, Instant)>,
}

impl ToastState {
    /// When the toast goes away, while one is shown.
    pub(super) fn until(&self) -> Option<Instant> {
        self.shown.map(|(_, until)| until)
    }
}

impl<M: 'static> Ui<M> {
    /// Shows `text` (already localised) for [`TOAST_TIME`] at the bottom centre of the widget
    /// `over`, in place of the message shown before. It is laid out and recorded at the next
    /// frame. Nothing if `over` is not in the interface.
    pub fn show_toast(&mut self, text: &str, over: WidgetId) {
        if self.tree.slot_of(over).is_none() {
            return;
        }
        let root = if let Some(root) = self.toast.root {
            root
        } else {
            let root = self
                .tree
                .insert(None, Box::new(Tooltip::toast()), LayoutProps::default());
            if let Some(slot) = self.tree.slot_mut(root) {
                slot.layer = TOAST_LAYER;
            }
            self.toast.root = Some(root);
            root
        };
        self.change_toast(root, |toast| {
            toast.set_text(text);
            toast.set_visible(true);
        });
        // A new text may have another size.
        self.tree.invalidate_layout(root);
        self.toast.shown = Some((over, self.now + TOAST_TIME));
    }

    /// Hides the toast, if one is shown: its pixels are repainted at the next frame.
    pub fn hide_toast(&mut self) {
        if self.toast.shown.take().is_none() {
            return;
        }
        if let Some(root) = self.toast.root {
            self.change_toast(root, |toast| toast.set_visible(false));
        }
    }

    /// Changes the toast's widget, in the slot `root`, and has it recorded again.
    fn change_toast(&mut self, root: usize, change: impl FnOnce(&mut Tooltip)) {
        let Some(slot) = self.tree.slot_mut(root) else {
            return;
        };
        // The downcast cannot fail: the slot holds the interface's own widget.
        if let Some(toast) = slot
            .widget
            .as_deref_mut()
            .and_then(|widget| widget.as_any_mut().downcast_mut::<Tooltip>())
        {
            change(toast);
        }
        slot.needs_record = true;
    }

    /// Hides the toast if its time is over; answers whether it did ([`Ui::advance`]).
    pub(super) fn toast_due(&mut self) -> bool {
        let due = self.toast.until().is_some_and(|until| until <= self.now);
        if due {
            self.hide_toast();
        }
        due
    }

    /// Places the toast, while one is shown: at the bottom centre of the widget it is over, at
    /// most as wide as that widget less the margins. On whole pixels, as the tooltip
    /// ([`super::popup::tooltip_anchor`]), so its text finds its glyphs in the cache and its
    /// border is sharp. O(1) when nothing changed: one cached measure, one skipped arrange.
    pub(super) fn lay_out_toast(&mut self) {
        let (Some(root), Some((over, _))) = (self.toast.root, self.toast.shown) else {
            return;
        };
        let Some(area) = self
            .tree
            .slot_of(over)
            .and_then(|slot| self.tree.slot(slot))
            .map(|slot| slot.rect)
        else {
            // The part of the window it spoke about is gone.
            self.hide_toast();
            return;
        };
        let room = Size::new(
            (area.width() - 2.0 * MARGIN).max(0.0),
            (area.height() - 2.0 * MARGIN).max(0.0),
        );
        let size = self.tree.measure(root, Constraints::loose(room));
        let x = (area.x0 + (area.width() - size.width) / 2.0).round();
        // Never above the area, should it be too low for the text.
        let y = (area.y1 - MARGIN - size.height).max(area.y0).round();
        self.tree
            .arrange(root, Rect::from_origin_size(x, y, size.width, size.height));
    }

    /// The text of the toast shown now, if any: for tests and for the screenshots' scenes.
    #[must_use]
    pub fn toast_text(&self) -> Option<&str> {
        self.toast.shown?;
        self.tree
            .slot(self.toast.root?)?
            .widget
            .as_deref()?
            .as_any()
            .downcast_ref::<Tooltip>()
            .map(Tooltip::text)
    }

    /// The rectangle of the toast shown now, if any, logical pixels of the window, from the last
    /// frame.
    #[must_use]
    pub fn toast_rect(&self) -> Option<Rect> {
        self.toast.shown?;
        self.tree.slot(self.toast.root?).map(|slot| slot.rect)
    }
}
