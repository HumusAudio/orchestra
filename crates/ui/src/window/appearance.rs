// SPDX-License-Identifier: GPL-3.0-or-later

//! Following the system's light/dark preference while the window is open (ADR-0038 S3, ADR-0040
//! W3, step F2.04b).
//!
//! # One path for every platform
//! Whatever the platform, a change of the system's preference reaches the window the same way:
//!
//! ```text
//! Linux:          portal thread ──┐
//!                                 ├─▶ Reporter (repeats dropped) ─▶ callback
//! Windows/macOS:  ThemeChanged ───┘        ─▶ EventLoopProxy::send_event(ShellEvent)
//!                 (fed by the loop)        ─▶ user_event ─▶ ThemeState::set_system ─▶ redraw all
//! ```
//!
//! The portal's thread cannot touch the interface (its state lives on the event loop's thread and
//! has no locks, W3), so it must go through the proxy. On Windows and macOS `ThemeChanged` already
//! arrives on the loop's thread and could be applied at once; it takes the same detour on purpose,
//! so the rules of the reporter (repeats dropped, nothing after the watch is dropped) and the code
//! that applies a change are one and the same everywhere. The cost is one more wake-up of the
//! loop per theme change, which happens a few times a day at most.
//!
//! # What this file holds
//! - [`ShellEvent`]: our own user event for `winit`'s proxy (W3);
//! - [`ThemeState`]: the pair, the mode, the score's paper and the half in use, the instance drawn
//!   (the shown half with the paper's paper and ink, ADR-0062), and the rule that decides whether a
//!   new system answer changes what is drawn (pure logic, tested without a display);
//! - [`appearance_from_winit`]: `winit`'s theme as ours (`winit` lives only in this module, W1).

use winit::window::Theme as WinitTheme;

use crate::{Appearance, ScorePaper, Theme, ThemeMode, ThemePair};

/// Our own event, sent to the event loop from any thread through `winit`'s `EventLoopProxy`
/// (ADR-0040 W3). Later variants will carry the audio engine's meters and transport.
///
/// Exhaustive (ADR-0034 D2), and crate-private: only the window module sends and receives it.
/// Not `Clone`: AccessKit's event is not.
#[derive(Debug)]
pub(crate) enum ShellEvent {
    /// The system's preference changed to this answer (`None`: the system stopped answering).
    SystemAppearance(Option<Appearance>),
    /// AccessKit's adapter needs something (ADR-0045 WA5, WC6): the whole tree, an action carried
    /// out, or nothing more (assistive technology gone).
    Access(accesskit_winit::WindowEvent),
    /// The user chose this action in the system's menu bar (macOS, F2.11e1, ADR-0048 AM9): it
    /// runs as the drawn menus and the shortcuts run theirs.
    MenuAction(crate::ActionId),
    /// The open file chooser answered (ADR-0050 DG4, F2.12a5a), from its worker thread.
    FileChosen(crate::FileChoice),
    /// A thread of the app finished something ([`WindowWaker`](crate::WindowWaker), ADR-0054
    /// AR1): the batch it starts lets the app look at it.
    Wake,
}

/// AccessKit's adapter sends its requests through our proxy (`with_event_loop_proxy` requires
/// this conversion). There is one window, so the window ID is not kept.
impl From<accesskit_winit::Event> for ShellEvent {
    fn from(event: accesskit_winit::Event) -> Self {
        Self::Access(event.window_event)
    }
}

/// The theme the window draws with, and how it follows the system (ADR-0037 T1, ADR-0038).
///
/// The user's choice is a pair, a mode (ADR-0037 T1) and the score's paper (ADR-0062); the half
/// shown depends on the mode and, for *System*, on the system's answer. This struct keeps them
/// together so the window always draws with the half they select, its paper and ink replaced by
/// those of the paper's half.
///
/// # The instance drawn is kept, not computed per frame
/// [`ThemePair::drawn`] copies an instance and writes two tokens: cheap, but the renderer asks for
/// the theme every frame. The state computes it whenever one of its inputs changes (a few times a
/// day) and lends it by reference, as it lent the pair's half before ADR-0062.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ThemeState {
    /// The pair chosen by the user.
    pair: ThemePair,
    /// The user's mode: *System*, *Light* or *Dark*.
    mode: ThemeMode,
    /// The system's last answer (`None` before it gave one, or when it has no preference), kept
    /// so that a change of mode back to *System* resolves at once (F2.12a4a).
    system: Option<Appearance>,
    /// The half in use, `mode.resolve(system)`.
    appearance: Appearance,
    /// The user's choice of the score's paper (ADR-0062).
    paper: ScorePaper,
    /// The instance drawn: `pair.drawn(appearance, paper)`, kept in step by every setter.
    drawn: Theme,
}

impl ThemeState {
    /// The state before the system has said anything: `None`, which for *System* is dark
    /// (ADR-0037 T9). The window replaces it with the first answer before its first frame.
    ///
    /// The pair is taken by reference (F2.21c2a): with the two colour tokens of the selection a
    /// pair is 258 bytes, past what is cheap to copy into every call (clippy's
    /// `large_types_passed_by_value`); it is copied once, into the state.
    pub(crate) fn new(pair: &ThemePair, mode: ThemeMode, paper: ScorePaper) -> Self {
        let appearance = mode.resolve(None);
        Self {
            pair: *pair,
            mode,
            system: None,
            appearance,
            paper,
            drawn: pair.drawn(appearance, paper),
        }
    }

    /// Takes the user's new choice of pair, mode and paper (the Preferences, ADR-0050 DG9,
    /// F2.12a4a, ADR-0062). Returns `true` when what is drawn changed (another pair, another half,
    /// or another paper), so the whole window must be redrawn (ADR-0037 T6).
    ///
    /// The half is resolved with the system's last answer: back to *System*, the window shows the
    /// system's half at once, without waiting for the system to speak again.
    ///
    /// # Complexity
    /// O(1) plus the comparison of two instances (a few hundred bytes of tokens). Comparing the
    /// instance drawn, rather than the inputs, also answers `false` for a change nobody sees (a new
    /// paper equal to the shown half's, a pair edited only in the half not shown).
    #[must_use = "`true` when the theme changed: the window must be drawn again"]
    pub(crate) fn set_choice(
        &mut self,
        pair: &ThemePair,
        mode: ThemeMode,
        paper: ScorePaper,
    ) -> bool {
        self.pair = *pair;
        self.mode = mode;
        self.paper = paper;
        self.appearance = mode.resolve(self.system);
        self.redraw_if_changed()
    }

    /// The user's mode.
    pub(crate) const fn mode(&self) -> ThemeMode {
        self.mode
    }

    /// Takes a new answer of the system. Returns `true` when the half to draw with changed, so
    /// the whole window must be redrawn (ADR-0037 T6: switching theme is a full redraw).
    ///
    /// `false` when nothing visible changes: the same half again, or a mode of *Light* or *Dark*,
    /// which ignores the system. This is the second line of defence against repeats; the
    /// reporter already drops a value equal to the last one it delivered.
    ///
    /// # Complexity
    /// O(1): one `match` and one comparison of two-valued enums.
    #[must_use = "`true` when the theme changed: the window must be drawn again"]
    pub(crate) fn set_system(&mut self, system: Option<Appearance>) -> bool {
        self.system = system;
        let next = self.mode.resolve(system);
        let changed = next != self.appearance;
        self.appearance = next;
        // The instance drawn follows the half; `changed` stays the half's answer, so a system
        // change in a mode that ignores it still reports nothing (the paper cannot change here).
        if changed {
            self.drawn = self.pair.drawn(self.appearance, self.paper);
        }
        changed
    }

    /// Computes the instance drawn again from the inputs and answers whether it differs from the
    /// one kept. O(1): one copy and one comparison of about 112 bytes.
    fn redraw_if_changed(&mut self) -> bool {
        let drawn = self.pair.drawn(self.appearance, self.paper);
        let changed = drawn != self.drawn;
        self.drawn = drawn;
        changed
    }

    /// The theme instance to draw with now: the shown half with the paper's paper and ink
    /// (ADR-0062). O(1), a reference to the instance kept.
    pub(crate) const fn theme(&self) -> &Theme {
        &self.drawn
    }

    /// The half in use: the window tells the application when it changes
    /// ([`InputEvent::Appearance`](crate::InputEvent::Appearance), F2.12b1).
    pub(crate) const fn appearance(&self) -> Appearance {
        self.appearance
    }
}

/// `winit`'s theme as our [`Appearance`]: the two have the same two values.
///
/// `winit`'s enum is not marked non-exhaustive in 0.30, so the match is complete and a new
/// variant in a future `winit` would be a compile error here, not a silent default.
pub(crate) const fn appearance_from_winit(theme: WinitTheme) -> Appearance {
    match theme {
        WinitTheme::Light => Appearance::Light,
        WinitTheme::Dark => Appearance::Dark,
    }
}
