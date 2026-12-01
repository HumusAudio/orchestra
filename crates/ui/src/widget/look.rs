// SPDX-License-Identifier: GPL-3.0-or-later

//! What every control draws the same way (F2.09c, choice WD4): the keyboard focus ring, and the
//! border drawn just inside a control's or a panel's edge (fourth codebase review, A2).
//!
//! One place, so that every control's focus looks the same and a change of the focus tokens
//! (`focus` colour, `focus-width`) reaches all of them; likewise every inner border follows the
//! same geometry.

use crate::draw::geometry::{Rect, RoundedRect};
use crate::draw::list::Recorder;
use crate::draw::paint::StrokeStyle;
use crate::theme::token::{ColorToken, Shape};

/// Draws the focus ring around `rect` (a control's shape with corner `radius`): a `focus` line of
/// `focus-width`, one pixel outside the shape, so it never covers the control itself.
pub(crate) fn focus_ring(recorder: &mut Recorder<'_>, rect: Rect, radius: f32, shape: Shape) {
    let width = f32::from(shape.focus_width.max(1));
    let gap = 1.0 + width / 2.0;
    recorder.stroke_rounded_rect(
        RoundedRect::new(rect.inflate(gap), radius + gap),
        StrokeStyle::new(width),
        ColorToken::Focus,
    );
}

/// Strokes a border of `width` logical pixels in `token` just **inside** the edge of `rect`, a
/// shape with corner `radius`: the line is centred half its width inside the edge, so its outer
/// side lies exactly on it and nothing is drawn outside the rectangle, and its own radius shrinks
/// by the same half width (never below 0), so the line runs parallel to the rounded edge.
///
/// Used by every control and panel that draws its own frame: buttons, fields, drop-downs, the
/// shortcut capture, swatches, menus, tooltips and dialogs (each passes its own width: the line
/// width, or the dialog frame's). Until the fourth codebase review each kept a copy of this
/// formula.
pub(crate) fn inner_border(
    recorder: &mut Recorder<'_>,
    rect: Rect,
    radius: f32,
    width: f32,
    token: ColorToken,
) {
    let half = width / 2.0;
    recorder.stroke_rounded_rect(
        RoundedRect::new(rect.inflate(-half), (radius - half).max(0.0)),
        StrokeStyle::new(width),
        token,
    );
}
