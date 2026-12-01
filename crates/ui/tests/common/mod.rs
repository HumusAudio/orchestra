// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers that several test files of `orchestra-ui` wrote identically (fourth codebase review,
//! B1). Only helpers with the **same body and the same meaning** live here; helpers that share a
//! name but mean something else in each file (a window's size, a bench, a primary modifier with
//! or without other keys) stay in their files, as the third review decided for `core-model`.

// A module shared by several test crates: each uses only some of its helpers, so `dead_code` fires
// in some of them and not in others. `expect` would fail wherever every helper happens to be used;
// this is the one place where `allow` is the right tool (ADR-0055).
#![allow(dead_code, reason = "each test crate uses its own part of the helpers")]

use orchestra_ui::{Appearance, BuiltInTheme, ColorToken, Modifiers, Point, Rect, Theme};

/// Studio light: the theme of the tests that look at pixels or lay text out.
pub(crate) fn theme() -> Theme {
    *BuiltInTheme::Studio.pair().instance(Appearance::Light)
}

/// The opaque pixel of a token in [`theme`], as the renderer writes it (red, green, blue, alpha).
pub(crate) fn rgba(token: ColorToken) -> [u8; 4] {
    let c = theme().color(token);
    [c.r, c.g, c.b, 255]
}

/// Ctrl (the primary modifier on Linux), alone.
pub(crate) fn ctrl() -> Modifiers {
    Modifiers {
        primary: true,
        ..Modifiers::default()
    }
}

/// No modifier.
pub(crate) const NONE: Modifiers = Modifiers {
    primary: false,
    secondary: false,
    shift: false,
    alt: false,
};

/// The middle of `rect`, logical pixels.
pub(crate) fn middle(rect: Rect) -> Point {
    Point::new(
        f32::midpoint(rect.x0, rect.x1),
        f32::midpoint(rect.y0, rect.y1),
    )
}
