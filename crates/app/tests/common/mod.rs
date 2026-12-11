// SPDX-License-Identifier: GPL-3.0-or-later

//! Helpers that several test files of `orchestra-app` wrote identically (fourth codebase review,
//! B1). Only helpers with the **same body and the same meaning** live here; same-named helpers
//! that differ (a `press` of a named key alone, another window size) stay in their files.

// Helper functions are outside the scope of clippy.toml's `allow-unwrap-in-tests`.
#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap fails the test"
)]
// A module shared by several test crates: each uses only some of its helpers, so `dead_code` fires
// in some of them and not in others. `expect` would fail wherever every helper happens to be used;
// this is the one place where `allow` is the right tool (ADR-0055).
#![allow(dead_code, reason = "each test crate uses its own part of the helpers")]

use orchestra_app::{MainWindow, SceneContext};
use orchestra_ui::{
    ButtonState, DisplayList, InputEvent, Key, Modifiers, PhysicalKey, Rect, WindowApp,
};

/// The main window in en-US, laid out in a 640 × 370 window.
pub(crate) fn demo() -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut demo = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let mut list = DisplayList::new();
    demo.layout(Rect::from_origin_size(0.0, 0.0, 640.0, 370.0), &mut list);
    (demo, list)
}

/// Presses and releases `key` with `modifiers`.
pub(crate) fn press(
    demo: &mut MainWindow,
    list: &mut DisplayList,
    key: &Key,
    modifiers: Modifiers,
) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        demo.input(
            &InputEvent::Key {
                key: key.clone(),
                physical: PhysicalKey::Other,
                state,
                repeat: false,
                modifiers,
            },
            list,
        );
    }
}

/// *Primary* alone (Ctrl on Linux and Windows, ⌘ on macOS: the tests hold on the three).
pub(crate) const PRIMARY: Modifiers = Modifiers {
    primary: true,
    secondary: false,
    shift: false,
    alt: false,
};
