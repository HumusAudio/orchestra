// SPDX-License-Identifier: GPL-3.0-or-later

//! The pointer side of a clickable control (fourth codebase review, A3): hover, press, and a
//! click that is a press and a release **on** the control.
//!
//! # The rule every button follows
//! - The pointer entering or leaving the control sets its hover (when the hover shows).
//! - A left press arms the control; nothing happens yet.
//! - A left release clicks only if the control was armed and the pointer is still inside it:
//!   dragging off before releasing cancels, as on every desktop. The release always disarms.
//! - Moves while the pointer is over the control are the control's (it answers them so they do
//!   not reach the area behind it); the press is captured by the interface, so the release comes
//!   back to the same control even outside it.
//!
//! Buttons, the title bar's window buttons, check boxes and switches, and the theme editor's
//! swatch buttons all followed this rule with their own copy of the same `match` arms until the
//! fourth codebase review; each now keeps a [`Clickable`] and asks it first. What a click *does*
//! (send a message, ask the window to close, flip a switch) and the keys (Enter, Space, an
//! assistive technology's click) stay in each widget.
//!
//! # Why a helper and not a widget
//! The controls differ in what they draw and what they answer to the keyboard; only the pointer's
//! state machine is shared. A wrapper widget would add a level to the tree (and to the
//! accessibility tree) for every button; a plain value inside each widget costs nothing.

use super::tree::{EventCx, WidgetEvent};
use crate::window::input::{ButtonState, PointerButton};

/// Which of the pointer's states change how a control is drawn: a state that is drawn asks the
/// interface to record the control again when it changes; one that is not drawn does not, so no
/// frame is spent on a picture that stays the same.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Looks {
    /// The control shows the pointer over it (buttons, toggles): entering and leaving are its
    /// events. When `false` they are not answered at all ([`Click::NotMine`]), as before.
    pub(crate) hover: bool,
    /// The control looks different while pressed (buttons, window buttons).
    pub(crate) press: bool,
}

/// What a pointer event meant for the control.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Click {
    /// Not a pointer event of the click (a key, a right button, the focus…): the widget's own
    /// `match` decides.
    NotMine,
    /// Handled (the hover, the press, a move, a release that cancelled): answer `Handled::Yes`
    /// and do nothing else.
    Handled,
    /// A click: the release came on the control after a press on it. The widget acts, then
    /// answers `Handled::Yes`.
    Clicked,
}

/// The hover and press of a clickable control (see the module documentation). Two flags, no
/// allocation; every method is O(1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Clickable {
    /// The pointer is over the control (only kept when the hover is drawn).
    hovered: bool,
    /// Pressed by the pointer and not yet released.
    pressed: bool,
}

impl Clickable {
    /// Neither hovered nor pressed (usable in `const` constructors, unlike `Default`).
    pub(crate) const fn new() -> Self {
        Self {
            hovered: false,
            pressed: false,
        }
    }

    /// The pointer is over the control.
    pub(crate) const fn hovered(self) -> bool {
        self.hovered
    }

    /// The control is pressed and not yet released.
    pub(crate) const fn pressed(self) -> bool {
        self.pressed
    }

    /// Forgets a press in progress (a control disabled while pressed must not click on the
    /// release).
    pub(crate) const fn cancel(&mut self) {
        self.pressed = false;
    }

    /// Reads `event` as the rule of the module documentation, with `looks` telling which states
    /// are drawn. O(1).
    pub(crate) fn pointer<M>(
        &mut self,
        cx: &mut EventCx<'_, M>,
        event: &WidgetEvent<'_>,
        looks: Looks,
    ) -> Click {
        match *event {
            WidgetEvent::PointerEntered | WidgetEvent::PointerLeft if looks.hover => {
                self.hovered = matches!(event, WidgetEvent::PointerEntered);
                cx.request_record();
                Click::Handled
            }
            WidgetEvent::PointerButton {
                button: PointerButton::Left,
                state: ButtonState::Pressed,
                ..
            } => {
                self.pressed = true;
                if looks.press {
                    cx.request_record();
                }
                Click::Handled
            }
            WidgetEvent::PointerButton {
                button: PointerButton::Left,
                state: ButtonState::Released,
                position,
                ..
            } => {
                // Released over the control: a click; dragged off first: cancelled. Either way
                // the press is over.
                if !std::mem::take(&mut self.pressed) {
                    return Click::Handled;
                }
                if looks.press {
                    cx.request_record();
                }
                if cx.rect().contains(position) {
                    Click::Clicked
                } else {
                    Click::Handled
                }
            }
            WidgetEvent::PointerMoved { .. } => Click::Handled,
            _ => Click::NotMine,
        }
    }
}
