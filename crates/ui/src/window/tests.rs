// SPDX-License-Identifier: GPL-3.0-or-later

//! Tests of the window's logic, without a display (ADR-0040 W9): the input translation (with the
//! primary modifier of each platform), the pixel conversion, the choice between partial and whole
//! copies, the damage rectangles for `present_with_damage`, the order of window creation, and how
//! the theme in use follows the system's answers (F2.04b).

use std::cell::RefCell;

use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, MouseScrollDelta};
use winit::keyboard::{Key as WinitKey, ModifiersState, NamedKey as WinitNamedKey, SmolStr};

use super::appearance::{ThemeState, appearance_from_winit};
use super::input::{
    self, ButtonState, Key, Modifiers, NamedKey, PointerButton, WheelDelta, to_logical, typed_text,
};
use super::order::{Showable, open_in_order};
use super::present::{CopyPlan, copy_region, copy_whole, softbuffer_rect, to_0rgb};
use crate::draw::device::{DeviceRect, DeviceRegions};
use crate::{Appearance, BuiltInTheme, ColorToken, Damage, Image, Rect, ScorePaper, ThemeMode};

#[test]
fn the_primary_modifier_is_ctrl_except_on_macos() {
    // Ctrl held: primary on Linux and Windows, secondary on macOS.
    let ctrl = Modifiers::from_keys(true, false, false, false, false);
    assert!(ctrl.primary && !ctrl.secondary);
    let ctrl_mac = Modifiers::from_keys(true, false, false, false, true);
    assert!(!ctrl_mac.primary && ctrl_mac.secondary);
    // Cmd (the logo key) held: primary on macOS only.
    let cmd_mac = Modifiers::from_keys(false, true, false, false, true);
    assert!(cmd_mac.primary && !cmd_mac.secondary);
    let logo = Modifiers::from_keys(false, true, false, false, false);
    assert!(!logo.primary && logo.secondary);
    // Shift and Alt are the same everywhere.
    let shift_alt = Modifiers::from_keys(false, false, true, true, true);
    assert!(shift_alt.shift && shift_alt.alt && !shift_alt.primary);
}

#[test]
fn winit_modifiers_use_this_platforms_primary() {
    let held = Modifiers::from_winit(ModifiersState::CONTROL | ModifiersState::SHIFT);
    assert!(held.shift);
    assert_eq!(held.primary, !cfg!(target_os = "macos"));
    let none = Modifiers::from_winit(ModifiersState::empty());
    assert_eq!(none, Modifiers::default());
}

#[test]
fn keys_keep_their_character_or_name() {
    assert_eq!(
        input::key(&WinitKey::Character(SmolStr::new("é"))),
        Key::Character("é".to_owned())
    );
    assert_eq!(
        input::key(&WinitKey::Named(WinitNamedKey::Enter)),
        Key::Named(NamedKey::Enter)
    );
    assert_eq!(
        input::key(&WinitKey::Named(WinitNamedKey::Space)),
        Key::Named(NamedKey::Space)
    );
    assert_eq!(
        input::key(&WinitKey::Named(WinitNamedKey::F12)),
        Key::Named(NamedKey::Function(12))
    );
    assert_eq!(
        input::key(&WinitKey::Named(WinitNamedKey::F24)),
        Key::Named(NamedKey::Function(24))
    );
    // Keys we do not use yet are "unknown", not an error.
    assert_eq!(
        input::key(&WinitKey::Named(WinitNamedKey::MediaPlayPause)),
        Key::Unknown
    );
}

#[test]
fn typed_text_drops_control_characters_and_shortcuts() {
    // ADR-0047 TF5. Plain typing, a dead key's result, several characters.
    let none = Modifiers::default();
    assert_eq!(typed_text(Some("a"), none).as_deref(), Some("a"));
    assert_eq!(typed_text(Some("é"), none).as_deref(), Some("é"));
    assert_eq!(typed_text(Some("ab"), none).as_deref(), Some("ab"));
    // Control characters (Ctrl+A, Backspace, Enter, Tab, Escape, DEL) type nothing.
    for control in ["\u{1}", "\u{8}", "\r", "\t", "\u{1b}", "\u{7f}"] {
        assert_eq!(typed_text(Some(control), none), None, "{control:?}");
    }
    assert_eq!(typed_text(Some("a\u{7f}"), none).as_deref(), Some("a"));
    assert_eq!(typed_text(None, none), None);
    // The primary modifier alone: a shortcut (⌘A reports "a" on macOS).
    let primary = Modifiers {
        primary: true,
        ..Modifiers::default()
    };
    assert_eq!(typed_text(Some("a"), primary), None);
    // Primary with Alt: `AltGr` on Windows, which types "@" on many layouts.
    let alt_gr = Modifiers {
        primary: true,
        alt: true,
        ..Modifiers::default()
    };
    assert_eq!(typed_text(Some("@"), alt_gr).as_deref(), Some("@"));
    // Shift and Alt alone type as usual (capitals, Option characters on macOS).
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    assert_eq!(typed_text(Some("A"), shift).as_deref(), Some("A"));
}

#[test]
fn buttons_states_and_wheels_translate() {
    assert_eq!(
        input::pointer_button(MouseButton::Left),
        PointerButton::Left
    );
    assert_eq!(
        input::pointer_button(MouseButton::Back),
        PointerButton::Back
    );
    assert_eq!(
        input::pointer_button(MouseButton::Other(9)),
        PointerButton::Other(9)
    );
    assert_eq!(
        input::button_state(ElementState::Pressed),
        ButtonState::Pressed
    );
    assert_eq!(
        input::wheel_delta(MouseScrollDelta::LineDelta(0.0, 1.0), 2.0),
        WheelDelta::Lines { x: 0.0, y: 1.0 }
    );
    // Pixel deltas become logical: 30 physical pixels at scale 2 are 15 logical.
    assert_eq!(
        input::wheel_delta(
            MouseScrollDelta::PixelDelta(PhysicalPosition::new(0.0, 30.0)),
            2.0
        ),
        WheelDelta::Pixels { x: 0.0, y: 15.0 }
    );
    assert!((to_logical(150.0, 1.5) - 100.0).abs() < 1e-4);
    assert!(
        (to_logical(7.0, 0.0) - 7.0).abs() < 1e-6,
        "a zero scale is ignored"
    );
}

#[test]
fn pixels_become_0rgb() {
    assert_eq!(to_0rgb([0x12, 0x34, 0x56, 0xff]), 0x0012_3456);
    assert_eq!(to_0rgb([0xff, 0xff, 0xff, 0xff]), 0x00ff_ffff);
}

/// A 4 × 3 frame whose pixel (x, y) is red = x, green = y, blue = 9, opaque.
fn numbered_frame() -> Image {
    let mut data = Vec::new();
    for y in 0..3_u8 {
        for x in 0..4_u8 {
            data.extend_from_slice(&[x, y, 9, 255]);
        }
    }
    Image::from_premultiplied_rgba(4, 3, data).unwrap()
}

#[test]
fn copying_a_region_touches_only_that_region() {
    let frame = numbered_frame();
    let mut buffer = vec![u32::MAX; 12];
    let region = DeviceRect {
        x: 1,
        y: 1,
        width: 2,
        height: 2,
    };
    copy_region(&frame, &region, &mut buffer);
    for y in 0..3_u32 {
        for x in 0..4_u32 {
            let value = buffer[(y * 4 + x) as usize];
            let inside = (1..3).contains(&x) && (1..3).contains(&y);
            if inside {
                assert_eq!(value, (x << 16) | (y << 8) | 9, "({x}, {y})");
            } else {
                assert_eq!(value, u32::MAX, "({x}, {y}) must be untouched");
            }
        }
    }
    let mut whole = vec![0; 12];
    copy_whole(&frame, &mut whole);
    assert_eq!(whole[11], (3 << 16) | (2 << 8) | 9);
}

#[test]
fn only_a_buffer_of_age_one_gets_a_partial_copy() {
    let mut damage = Damage::none();
    damage.add(Rect::new(10.0, 10.0, 20.0, 20.0));
    let partial = DeviceRegions::new(&damage, 1.0, 200, 100);
    assert_eq!(
        CopyPlan::choose(1, &partial, 200, 100, false),
        CopyPlan::Damage
    );
    // Unknown contents (after a resize) or an older buffer: everything is copied.
    assert_eq!(
        CopyPlan::choose(0, &partial, 200, 100, false),
        CopyPlan::Whole
    );
    assert_eq!(
        CopyPlan::choose(2, &partial, 200, 100, false),
        CopyPlan::Whole
    );
    // Damage that is already the whole frame is a whole copy at any age.
    let all = DeviceRegions::new(&Damage::all(), 1.0, 200, 100);
    assert_eq!(CopyPlan::choose(1, &all, 200, 100, false), CopyPlan::Whole);
    // No damage: the system asked for a frame (a window restored on X11 lost its pixels), so the
    // whole frame is presented again even when the buffer reports age 1.
    let none = DeviceRegions::new(&Damage::none(), 1.0, 200, 100);
    assert_eq!(CopyPlan::choose(1, &none, 200, 100, false), CopyPlan::Whole);
    // Pixels lost (the window became visible again), with a pointer move damaging a little at
    // the same time (KDE Plasma on X11): a whole copy, not just the damage.
    assert_eq!(
        CopyPlan::choose(1, &partial, 200, 100, true),
        CopyPlan::Whole
    );
}

#[test]
fn presented_rectangles_are_the_drawn_regions_in_device_pixels() {
    // At scale 2, the logical 10..20 becomes 20..40, grown by the 1 px fringe: 19..41.
    let mut damage = Damage::none();
    damage.add(Rect::new(10.0, 10.0, 20.0, 20.0));
    let regions = DeviceRegions::new(&damage, 2.0, 400, 400);
    let rects: Vec<_> = regions.iter().filter_map(softbuffer_rect).collect();
    assert_eq!(rects.len(), 1);
    let rect = rects[0];
    assert_eq!((rect.x, rect.y), (19, 19));
    assert_eq!((rect.width.get(), rect.height.get()), (22, 22));
    // No damage: nothing to present.
    assert_eq!(
        DeviceRegions::new(&Damage::none(), 1.0, 10, 10)
            .iter()
            .count(),
        0
    );
}

/// A fake window recording what happens to it, in order.
struct FakeWindow<'a>(&'a RefCell<Vec<&'static str>>);

impl Showable for FakeWindow<'_> {
    fn show(&self) {
        self.0.borrow_mut().push("show");
    }
}

#[test]
fn a_window_is_set_up_before_it_is_shown() {
    let log = RefCell::new(Vec::new());
    let result: Result<_, ()> = open_in_order(
        || {
            log.borrow_mut().push("create hidden");
            Ok(FakeWindow(&log))
        },
        |_| log.borrow_mut().push("setup"),
    );
    assert!(result.is_ok());
    assert_eq!(*log.borrow(), ["create hidden", "setup", "show"]);
}

#[test]
fn a_window_that_cannot_be_created_is_neither_set_up_nor_shown() {
    let log = RefCell::new(Vec::new());
    let result = open_in_order(
        || -> Result<FakeWindow<'_>, &str> { Err("no display") },
        |_| log.borrow_mut().push("setup"),
    );
    assert_eq!(result.err(), Some("no display"));
    assert!(log.borrow().is_empty());
}

#[test]
fn winit_themes_are_our_appearances() {
    assert_eq!(
        appearance_from_winit(winit::window::Theme::Light),
        Appearance::Light
    );
    assert_eq!(
        appearance_from_winit(winit::window::Theme::Dark),
        Appearance::Dark
    );
}

#[test]
fn the_system_mode_follows_every_answer_and_says_when_to_redraw() {
    let pair = *BuiltInTheme::Studio.pair();
    let mut state = ThemeState::new(&pair, ThemeMode::System, ScorePaper::FollowTheme);
    // Before any answer: dark (ADR-0037 T9).
    assert_eq!(state.appearance(), Appearance::Dark);
    assert_eq!(state.theme(), &pair.dark);
    // Light: a change, so a redraw, and the light half.
    assert!(state.set_system(Some(Appearance::Light)));
    assert_eq!(state.theme(), &pair.light);
    // The same answer again: nothing to redraw.
    assert!(!state.set_system(Some(Appearance::Light)));
    // The system stops answering: back to dark, a change.
    assert!(state.set_system(None));
    assert_eq!(state.theme(), &pair.dark);
    // Dark after "no answer" looks the same: no redraw.
    assert!(!state.set_system(Some(Appearance::Dark)));
}

#[test]
fn a_forced_mode_ignores_the_system() {
    let pair = *BuiltInTheme::Studio.pair();
    for (mode, half) in [
        (ThemeMode::Light, Appearance::Light),
        (ThemeMode::Dark, Appearance::Dark),
    ] {
        let mut state = ThemeState::new(&pair, mode, ScorePaper::FollowTheme);
        assert_eq!(state.appearance(), half);
        for system in [Some(Appearance::Light), Some(Appearance::Dark), None] {
            assert!(
                !state.set_system(system),
                "{mode:?} must not redraw for {system:?}"
            );
            assert_eq!(state.appearance(), half);
        }
    }
}

/// The Preferences change the pair and the mode (F2.12a4a): a redraw only when what is drawn
/// changes, and back to *System* the system's last answer is used at once.
#[test]
fn a_new_choice_redraws_only_when_the_drawing_changes() {
    let studio = *BuiltInTheme::Studio.pair();
    let forest = *BuiltInTheme::Forest.pair();
    let mut state = ThemeState::new(&studio, ThemeMode::System, ScorePaper::FollowTheme);
    assert!(state.set_system(Some(Appearance::Light)));
    // The same choice: nothing.
    assert!(!state.set_choice(&studio, ThemeMode::System, ScorePaper::FollowTheme));
    // Light by hand while the system is light: the same half, nothing to redraw.
    assert!(!state.set_choice(&studio, ThemeMode::Light, ScorePaper::FollowTheme));
    assert_eq!(state.mode(), ThemeMode::Light);
    // Dark by hand: another half.
    assert!(state.set_choice(&studio, ThemeMode::Dark, ScorePaper::FollowTheme));
    assert_eq!(state.theme(), &studio.dark);
    // The system turns dark while forced: no redraw, but it is remembered…
    assert!(!state.set_system(Some(Appearance::Dark)));
    // …so back to System the half is already the system's (dark): nothing to redraw.
    assert!(!state.set_choice(&studio, ThemeMode::System, ScorePaper::FollowTheme));
    // Another pair: always a redraw.
    assert!(state.set_choice(&forest, ThemeMode::System, ScorePaper::FollowTheme));
    assert_eq!(state.theme(), &forest.dark);
}

/// The score's paper (ADR-0062): only the paper and the ink come from the paper's half, a new
/// paper redraws only when it changes what is drawn, and the paper stays put while the system
/// turns the interface from one half to the other.
#[test]
fn the_paper_changes_only_the_page() {
    let studio = *BuiltInTheme::Studio.pair();
    // The default: a light page in a dark interface.
    let mut state = ThemeState::new(&studio, ThemeMode::Dark, ScorePaper::Light);
    let paper = |state: &ThemeState| state.theme().color(ColorToken::Paper);
    assert_eq!(paper(&state), studio.light.color(ColorToken::Paper));
    assert_eq!(
        state.theme().color(ColorToken::Ink),
        studio.light.color(ColorToken::Ink)
    );
    assert_eq!(
        state.theme().color(ColorToken::Surface),
        studio.dark.color(ColorToken::Surface)
    );
    // The same choice: nothing to redraw.
    assert!(!state.set_choice(&studio, ThemeMode::Dark, ScorePaper::Light));
    // A dark page in the dark interface: a redraw, and the dark half itself.
    assert!(state.set_choice(&studio, ThemeMode::Dark, ScorePaper::Dark));
    assert_eq!(state.theme(), &studio.dark);
    // Following the theme in the dark interface draws the same: nothing to redraw.
    assert!(!state.set_choice(&studio, ThemeMode::Dark, ScorePaper::FollowTheme));
    // A light page again, then the system: in *System* the interface turns light, the page stays.
    assert!(state.set_choice(&studio, ThemeMode::System, ScorePaper::Light));
    assert!(state.set_system(Some(Appearance::Light)));
    assert_eq!(state.theme(), &studio.light);
    assert!(state.set_system(Some(Appearance::Dark)));
    assert_eq!(paper(&state), studio.light.color(ColorToken::Paper));
    // A dark page in a light interface.
    assert!(state.set_choice(&studio, ThemeMode::Light, ScorePaper::Dark));
    assert_eq!(paper(&state), studio.dark.color(ColorToken::Paper));
    assert_eq!(
        state.theme().color(ColorToken::Surface),
        studio.light.color(ColorToken::Surface)
    );
}

#[test]
fn physical_keys_name_letters_digits_and_the_keypad() {
    use super::input::{PhysicalKey, physical_key};
    use winit::keyboard::{KeyCode, NativeKeyCode, PhysicalKey as Winit};
    assert_eq!(
        physical_key(Winit::Code(KeyCode::KeyA)),
        PhysicalKey::Letter(0)
    );
    assert_eq!(
        physical_key(Winit::Code(KeyCode::KeyZ)),
        PhysicalKey::Letter(25)
    );
    assert_eq!(
        physical_key(Winit::Code(KeyCode::Digit0)),
        PhysicalKey::Digit(0)
    );
    assert_eq!(
        physical_key(Winit::Code(KeyCode::Digit9)),
        PhysicalKey::Digit(9)
    );
    assert_eq!(
        physical_key(Winit::Code(KeyCode::Numpad5)),
        PhysicalKey::Numpad(5)
    );
    // Every other key, and one the system could not place, is `Other`.
    assert_eq!(
        physical_key(Winit::Code(KeyCode::Comma)),
        PhysicalKey::Other
    );
    assert_eq!(
        physical_key(Winit::Unidentified(NativeKeyCode::Unidentified)),
        PhysicalKey::Other
    );
}
