// SPDX-License-Identifier: GPL-3.0-or-later

//! The program's actions (ADR-0048 AM6, AM10; F2.11d1): the registry builds on the three
//! platforms with the defaults of AM6 and the initial states of choice E, every action's name is
//! in the six catalogues, and in the main window Quit and Full screen reach the window
//! while the other actions, disabled, do nothing. Since F2.11d2a: the shortcuts written in each
//! language and platform's style, the ellipsis of the items that open a window, and the track
//! name field's context menu. Since F2.11e2: the names of macOS's own menu items in the six
//! catalogues, with the program's name and without Fluent's isolation marks; ⌘H, ⌥⌘H and ⌘M given
//! to no action on macOS.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap fails the test"
)]

use orchestra_app::{ActionIds, SceneContext, action_texts, registry, system_texts};
use orchestra_i18n::{Locale, Localizer};
use orchestra_ui::{
    Context, FileRequestKind, Key, Modifiers, NamedKey, Platform, Shortcut, ShortcutKey, WindowApp,
    WindowRequest,
};

mod common;
use common::{PRIMARY, demo, press};

/// The shortcut of a character key.
fn ch(modifiers: Modifiers, character: char) -> Shortcut {
    Shortcut::new(modifiers, ShortcutKey::Character(character)).unwrap()
}

/// The defaults of chords and pitch (F2.22a2b, ADR-0066 SI4, precision K1): Shift+letter,
/// Alt+digit and Primary+↑/↓ in the notation view's context, on every platform.
#[test]
fn chords_and_pitch_have_their_keys() {
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    let alt = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    for platform in [Platform::Linux, Platform::Windows, Platform::MacOs] {
        let (registry, ids) = registry(platform).unwrap();
        let notation = registry.context("notation").unwrap();
        assert_eq!(registry.lookup(notation, ch(shift, 'e')), Some(ids.add_e));
        assert_eq!(
            registry.lookup(notation, ch(alt, '3')),
            Some(ids.interval_3)
        );
        assert_eq!(
            registry.lookup(notation, ch(alt, '9')),
            Some(ids.interval_9)
        );
        let up = Shortcut::new(PRIMARY, ShortcutKey::Named(NamedKey::ArrowUp)).unwrap();
        assert_eq!(registry.lookup(notation, up), Some(ids.octave_up));
        let down = Shortcut::new(PRIMARY, ShortcutKey::Named(NamedKey::ArrowDown)).unwrap();
        assert_eq!(registry.lookup(notation, down), Some(ids.octave_down));
        assert!(registry.spec(ids.interval_3).unwrap().repeatable, "K6");
    }
}

#[test]
fn the_registry_builds_on_every_platform_with_its_defaults() {
    for platform in [Platform::Linux, Platform::Windows, Platform::MacOs] {
        let (registry, ids) = registry(platform).unwrap();
        // Ctrl+Z (⌘Z) undoes everywhere; Ctrl+Y redoes on Windows only.
        assert_eq!(
            registry.lookup(Context::GLOBAL, ch(PRIMARY, 'z')),
            Some(ids.undo)
        );
        assert_eq!(
            registry.lookup(Context::GLOBAL, ch(PRIMARY, 'y')),
            (platform == Platform::Windows).then_some(ids.redo)
        );
        // Quit has no shortcut of ours on Windows (Alt+F4 is the window's close request).
        assert_eq!(
            registry.shortcuts(ids.quit).is_empty(),
            platform == Platform::Windows
        );
        let f11 = Shortcut::new(
            Modifiers::default(),
            ShortcutKey::Named(NamedKey::Function(11)),
        )
        .unwrap();
        assert_eq!(
            registry.lookup(Context::GLOBAL, f11),
            (platform != Platform::MacOs).then_some(ids.full_screen)
        );
        // The zoom (F2.21a2, ADR-0061 NV4): Primary+= and Primary++ zoom in, Primary+- out,
        // Primary+0 to actual size, on every platform.
        assert_eq!(
            registry.lookup(Context::GLOBAL, ch(PRIMARY, '=')),
            Some(ids.zoom_in)
        );
        assert_eq!(
            registry.lookup(Context::GLOBAL, ch(PRIMARY, '+')),
            Some(ids.zoom_in)
        );
        assert_eq!(
            registry.lookup(Context::GLOBAL, ch(PRIMARY, '-')),
            Some(ids.zoom_out)
        );
        assert_eq!(
            registry.lookup(Context::GLOBAL, ch(PRIMARY, '0')),
            Some(ids.actual_size)
        );
        // Choice E: only Quit, Full screen, the zoom (F2.21a2), About (F2.12a3b), Preferences
        // (F2.12a4a), Open and Save as (F2.12a5a), New and Save (F2.12a5b) and the notation
        // view's movements (F2.21c2b1), the Instruments dialog (F2.22e2: a new score has none)
        // and note input's toggle (F2.22a2a, unchecked) are enabled
        // outside a field; note input's other keys wait for it to be on, Undo and Redo for a
        // step to undo or redo (choices J2, J6).
        for id in ids.all() {
            let enabled = registry.state(id).unwrap().enabled;
            let expected = [
                ids.previous_bar,
                ids.next_bar,
                ids.extend_previous_bar,
                ids.extend_next_bar,
                ids.note_up,
                ids.note_down,
                ids.first_event,
                ids.last_event,
                ids.quit,
                ids.full_screen,
                ids.zoom_in,
                ids.zoom_out,
                ids.actual_size,
                ids.about,
                ids.preferences,
                ids.new,
                ids.open,
                ids.save,
                ids.save_as,
                ids.instruments,
                ids.note_input,
                ids.octave_up,
                ids.octave_down,
            ]
            .contains(&id);
            assert_eq!(enabled, expected, "{id:?}");
        }
        assert_eq!(registry.state(ids.note_input).unwrap().checked, Some(false));
        // Note input's defaults (ADR-0066 SI4): N, the digits by their place, the full stop, the
        // letters and 0, without modifiers, in the notation view's context.
        let notation = registry.context("notation").unwrap();
        let plain = Modifiers::default();
        for (key, id) in [
            ('n', ids.note_input),
            ('1', ids.duration_64th),
            ('5', ids.duration_quarter),
            ('9', ids.duration_longa),
            ('.', ids.dot),
            ('a', ids.enter_a),
            ('g', ids.enter_g),
            ('0', ids.enter_rest),
        ] {
            assert_eq!(registry.lookup(notation, ch(plain, key)), Some(id), "{key}");
            assert_eq!(
                registry.lookup(Context::GLOBAL, ch(plain, key)),
                None,
                "{key}"
            );
        }
        // The toggles and the durations never repeat; the letters and the rest do, as typing.
        assert!(!registry.spec(ids.note_input).unwrap().repeatable);
        assert!(!registry.spec(ids.dot).unwrap().repeatable);
        assert!(!registry.spec(ids.duration_quarter).unwrap().repeatable);
        assert!(registry.spec(ids.enter_c).unwrap().repeatable);
        // About has no shortcut on any platform (ADR-0050 DG10).
        assert_eq!(registry.shortcuts(ids.about), []);
    }
}

#[test]
fn every_action_has_its_name_in_the_six_languages() {
    let (registry, ids) = registry(Platform::Linux).unwrap();
    for locale in Locale::ALL {
        let localizer = Localizer::new(locale).unwrap();
        for id in ids.all() {
            let key = registry.spec(id).unwrap().name;
            let name = localizer.format(key, None).unwrap();
            assert!(!name.is_empty(), "{key} in {locale:?}");
        }
    }
}

#[test]
fn full_screen_and_quit_reach_the_window() {
    let (mut demo, mut list) = demo();
    assert_eq!(demo.take_window_request(), None);
    // Full screen: F11, or ⌃⌘F on macOS (the platform this test runs on).
    if Platform::CURRENT == Platform::MacOs {
        let modifiers = Modifiers {
            secondary: true,
            ..PRIMARY
        };
        press(&mut demo, &mut list, &Key::Character("f".into()), modifiers);
    } else {
        press(
            &mut demo,
            &mut list,
            &Key::Named(NamedKey::Function(11)),
            Modifiers::default(),
        );
    }
    assert_eq!(
        demo.take_window_request(),
        Some(WindowRequest::ToggleFullScreen)
    );
    // Quit: Ctrl+Q (⌘Q); on Windows the system's Alt+F4 closes the window instead.
    press(&mut demo, &mut list, &Key::Character("q".into()), PRIMARY);
    let expected = (Platform::CURRENT != Platform::Windows).then_some(WindowRequest::Close);
    assert_eq!(demo.take_window_request(), expected);
    assert_eq!(demo.take_window_request(), None);
}

/// *About Orchestra* opens its dialog (F2.12a3b): an information dialog with the logo, the
/// version and the repository's address, the focus on *Close*; Escape closes it.
#[test]
fn about_opens_its_dialog_and_escape_closes_it() {
    let (mut demo, mut list) = demo();
    let ids = demo.actions().unwrap();
    demo.run_action(ids.about, &mut list);
    let dialogs: Vec<_> = demo.ui().dialogs().collect();
    assert_eq!(dialogs.len(), 1);
    // The dialog's texts are the catalogue's, with the version and the address filled in.
    let texts = &SceneContext::new().unwrap().window_texts.about;
    assert_eq!(texts.title, "About Orchestra");
    assert_eq!(texts.version, format!("Version {}", orchestra_app::VERSION));
    assert!(texts.source.ends_with(orchestra_app::REPOSITORY));
    assert!(!texts.source.contains(['\u{2068}', '\u{2069}']));
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::Escape),
        Modifiers::default(),
    );
    assert_eq!(demo.ui().dialogs().count(), 0);
    assert_eq!(demo.take_window_request(), None);
}

/// The Preferences (F2.12a4a, ADR-0050 DG8–DG9): Ctrl+, opens them; a mode chosen applies at
/// once (a request to the window) and goes into the settings, written later; so does a score paper
/// (ADR-0062, F2.21c1); the blink turned off reaches the interface; Ctrl+, again closes them.
#[test]
fn the_preferences_apply_at_once_and_their_shortcut_closes_them() {
    let (mut demo, mut list) = demo();
    let ids = demo.actions().unwrap();
    demo.run_action(ids.preferences, &mut list);
    let panel = demo.preferences().expect("the Preferences are open");
    assert_eq!(demo.ui().dialogs().collect::<Vec<_>>(), vec![panel]);
    // The first control has the focus: the list of sections.
    assert!(demo.ui().focused().is_some());
    // Tab to the mode's group (sections → theme → mode), End chooses Dark.
    for key in [NamedKey::Tab, NamedKey::Tab, NamedKey::End] {
        press(&mut demo, &mut list, &Key::Named(key), Modifiers::default());
    }
    match demo.take_window_request() {
        Some(WindowRequest::SetTheme { mode, .. }) => {
            assert_eq!(mode, orchestra_ui::ThemeMode::Dark);
        }
        other => panic!("expected a theme request, got {other:?}"),
    }
    assert_eq!(
        demo.settings().settings().theme.mode,
        orchestra_io::settings::Mode::Dark
    );
    // Tab to the paper's group (under the mode), End chooses *Follow theme*; the mode stays.
    for key in [NamedKey::Tab, NamedKey::End] {
        press(&mut demo, &mut list, &Key::Named(key), Modifiers::default());
    }
    match demo.take_window_request() {
        Some(WindowRequest::SetTheme { mode, paper, .. }) => {
            assert_eq!(mode, orchestra_ui::ThemeMode::Dark);
            assert_eq!(paper, orchestra_ui::ScorePaper::FollowTheme);
        }
        other => panic!("expected a theme request, got {other:?}"),
    }
    assert_eq!(
        demo.settings().settings().theme.paper,
        orchestra_io::settings::Paper::Theme
    );
    // Tab to the blinking cursor's check box, Space turns it off.
    for key in [NamedKey::Tab, NamedKey::Space] {
        press(&mut demo, &mut list, &Key::Named(key), Modifiers::default());
    }
    assert!(!demo.ui().caret_blink());
    assert!(!demo.settings().settings().caret_blink);
    // Ctrl+, (⌘, on macOS) closes them instead of opening them again.
    press(&mut demo, &mut list, &Key::Character(",".into()), PRIMARY);
    assert_eq!(demo.ui().dialogs().count(), 0);
    assert_eq!(demo.preferences(), None);
}

/// The settings applied when the program hands them in (F2.12a4b1): a saved shortcut replaces
/// the default (Quit on Ctrl+Shift+Q, so Ctrl+Q does nothing), the fine modifier and the blink
/// reach the interface, and an unreadable shortcut is reported, not fatal.
#[test]
fn the_saved_settings_apply_when_handed_in() {
    use orchestra_io::settings::{FineModifier, Settings, ShortcutEntry};
    let (mut demo, mut list) = demo();
    let settings = Settings {
        shortcuts: vec![
            ShortcutEntry {
                action: "file.quit".to_owned(),
                keys: vec!["Primary+Shift+q".to_owned()],
            },
            ShortcutEntry {
                action: "file.new".to_owned(),
                keys: vec!["Nonsense+".to_owned()],
            },
        ],
        fine_modifier: FineModifier::Alt,
        caret_blink: false,
        ..Settings::default()
    };
    let problems = demo.attach_settings(orchestra_app::SettingsStore::with(settings, None));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(demo.ui().fine_modifier(), orchestra_ui::FineModifier::Alt);
    assert!(!demo.ui().caret_blink());
    press(&mut demo, &mut list, &Key::Character("q".into()), PRIMARY);
    assert_eq!(demo.take_window_request(), None);
    let primary_shift = Modifiers {
        shift: true,
        ..PRIMARY
    };
    press(
        &mut demo,
        &mut list,
        &Key::Character("q".into()),
        primary_shift,
    );
    assert_eq!(demo.take_window_request(), Some(WindowRequest::Close));
    // The shortcut's text in the menus follows (Linux's style on Linux, ⇧⌘Q on macOS).
    let ids = demo.actions().unwrap();
    let text = demo
        .ui()
        .actions()
        .unwrap()
        .shortcut_text(ids.quit)
        .to_owned();
    assert!(text.contains('Q'), "{text}");
    assert_ne!(text, "Ctrl+Q");
}

/// The list of sections changes the pane (F2.12a4b1): Down shows Language (its drop-down of
/// seven values), Down again Keyboard; a language chosen is saved for the next start.
#[test]
fn the_sections_change_the_pane() {
    use orchestra_ui::DropDown;
    let (mut demo, mut list) = demo();
    let ids = demo.actions().unwrap();
    demo.run_action(ids.preferences, &mut list);
    // The focus starts on the list of sections; Down chooses Language.
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::ArrowDown),
        Modifiers::default(),
    );
    // Tab to the language's drop-down, Enter opens it on the value in use, Down and Enter
    // choose the next value (English (US)).
    for key in [
        NamedKey::Tab,
        NamedKey::Enter,
        NamedKey::ArrowDown,
        NamedKey::Enter,
    ] {
        press(&mut demo, &mut list, &Key::Named(key), Modifiers::default());
    }
    let focused = demo.ui().focused().unwrap();
    let drop = demo
        .ui()
        .widget::<DropDown<orchestra_app::WindowMessage>>(focused)
        .expect("the language's drop-down has the focus");
    assert_eq!(drop.selected(), 1);
    assert_eq!(
        demo.settings().settings().language,
        orchestra_io::settings::Language::Tag("en-US".to_owned())
    );
}

/// The Playback section (F2.12a4b2): the first slider (the soft accent's step) moved by an
/// arrow writes its value by name into the settings and its label follows; *Restore defaults*
/// brings the tuning by ear back.
#[test]
fn the_playback_values_are_saved_and_shown() {
    use orchestra_ui::{Button, Label};
    let (mut demo, mut list) = demo();
    let ids = demo.actions().unwrap();
    demo.run_action(ids.preferences, &mut list);
    // Down three times: Playback (after Language and Saving). Tab: the first slider. Right: one
    // step up.
    for key in [
        NamedKey::ArrowDown,
        NamedKey::ArrowDown,
        NamedKey::ArrowDown,
        NamedKey::Tab,
        NamedKey::ArrowRight,
    ] {
        press(&mut demo, &mut list, &Key::Named(key), Modifiers::default());
    }
    assert_eq!(
        demo.settings().settings().playback.get("soft-accent.step"),
        Some(&8)
    );
    assert_eq!(
        demo.tuning()
            .get(orchestra_playback::TuningValue::SoftAccentStep),
        8
    );
    // Its label says "+8"; the section's *Restore defaults* is found among the panel's widgets.
    let panel = demo.preferences().unwrap();
    let mut labels = Vec::new();
    let mut restore = None;
    let mut stack = vec![panel];
    while let Some(id) = stack.pop() {
        if let Some(label) = demo.ui().widget::<Label>(id) {
            labels.push(label.text().to_owned());
        }
        if let Some(button) = demo.ui().widget::<Button<orchestra_app::WindowMessage>>(id)
            && button.text() == "Restore defaults"
        {
            restore = Some(id);
        }
        stack.extend(demo.ui().children(id));
    }
    assert!(labels.iter().any(|text| text == "+8"), "{labels:?}");
    demo.ui_mut()
        .set_focus(Some(restore.expect("Restore defaults")), &mut list)
        .unwrap();
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::Enter),
        Modifiers::default(),
    );
    assert_eq!(
        demo.settings().settings().playback.get("soft-accent.step"),
        None
    );
}

#[test]
fn disabled_actions_do_nothing() {
    let (mut demo, mut list) = demo();
    for key in ['s', 'o', 'n', 'z'] {
        press(
            &mut demo,
            &mut list,
            &Key::Character(key.to_string()),
            PRIMARY,
        );
    }
    assert_eq!(demo.take_window_request(), None);
    assert!(demo.actions().is_some());
}

/// The registry of `platform` with the texts of `locale` (F2.11d2a).
fn named_registry(platform: Platform, locale: Locale) -> (orchestra_ui::Registry, ActionIds) {
    let (mut registry, ids) = registry(platform).unwrap();
    let localizer = Localizer::new(locale).unwrap();
    action_texts(&localizer).unwrap().apply(&mut registry);
    (registry, ids)
}

#[test]
fn shortcuts_are_written_in_each_language_and_platform_style() {
    // Choice S1 of F2.11d2a, with the catalogues' key names (glossary entries key_*).
    let cases = [
        (Locale::EnUs, Platform::Linux, "Ctrl+Shift+S", "F11"),
        (Locale::EnGb, Platform::Windows, "Ctrl+Shift+S", "F11"),
        (Locale::It, Platform::Linux, "Ctrl+Maiusc+S", "F11"),
        (Locale::Fr, Platform::Windows, "Ctrl+Maj+S", "F11"),
        (Locale::De, Platform::Linux, "Strg+Umschalt+S", "F11"),
        (Locale::Es, Platform::Windows, "Ctrl+Mayús+S", "F11"),
        // macOS: Apple's symbols, the same in every language.
        (
            Locale::De,
            Platform::MacOs,
            "\u{21E7}\u{2318}S",
            "\u{2303}\u{2318}F",
        ),
    ];
    for (locale, platform, save_as, full_screen) in cases {
        let (registry, ids) = named_registry(platform, locale);
        assert_eq!(
            registry.shortcut_text(ids.save_as),
            save_as,
            "{locale:?} {platform:?}"
        );
        assert_eq!(
            registry.shortcut_text(ids.full_screen),
            full_screen,
            "{locale:?} {platform:?}"
        );
        // No isolation marks from Fluent's arguments in a shortcut's text.
        assert!(
            !full_screen.contains(['\u{2068}', '\u{2069}'])
                && !registry
                    .shortcut_text(ids.full_screen)
                    .contains(['\u{2068}', '\u{2069}'])
        );
    }
    // Windows: Quit has no shortcut of ours, so no text.
    let (registry, ids) = named_registry(Platform::Windows, Locale::EnUs);
    assert_eq!(registry.shortcut_text(ids.quit), "");
}

#[test]
fn the_items_that_open_a_window_end_with_an_ellipsis() {
    // Choice S2 of F2.11d2a: Open…, Save as…, Preferences…; New, Save, Quit and the guide don't.
    for locale in Locale::ALL {
        let (registry, ids) = named_registry(Platform::Linux, locale);
        for id in [ids.open, ids.save_as, ids.preferences] {
            let name = registry.name_text(id);
            assert!(name.ends_with('\u{2026}'), "{name:?} in {locale:?}");
            assert!(!name.ends_with(" \u{2026}"), "no space before it: {name:?}");
        }
        for id in [ids.new, ids.save, ids.quit, ids.help, ids.undo] {
            assert!(!registry.name_text(id).ends_with('\u{2026}'));
        }
    }
}

/// The siblings of a menu: each item's name and mnemonic, from the registry for actions and from
/// the model for submenus.
fn siblings(
    registry: &orchestra_ui::Registry,
    model: &orchestra_ui::MenuModel,
) -> Vec<(String, Option<char>)> {
    model
        .items
        .iter()
        .filter_map(|item| match item {
            orchestra_ui::MenuItem::Action { action, .. } => Some((
                registry.name_text(*action).to_owned(),
                registry.mnemonic(*action),
            )),
            orchestra_ui::MenuItem::Submenu { name, mnemonic, .. } => {
                Some((name.clone(), *mnemonic))
            }
            orchestra_ui::MenuItem::Separator | orchestra_ui::MenuItem::Choice { .. } => None,
        })
        .collect()
}

/// Every item has a mnemonic that is a letter of its name, and no two siblings share one.
fn check_siblings(items: &[(String, Option<char>)], locale: Locale) {
    let mut seen = Vec::new();
    for (name, mnemonic) in items {
        assert!(mnemonic.is_some(), "{name:?} in {locale:?}: no mnemonic");
        let letter = mnemonic.unwrap();
        assert!(
            name.to_lowercase()
                .contains(&letter.to_lowercase().to_string()),
            "{locale:?}: {letter:?} is not a letter of {name:?}"
        );
        assert!(
            letter.is_alphanumeric(),
            "{locale:?}: {letter:?} of {name:?} is not a letter"
        );
        let lower = letter.to_lowercase().to_string();
        assert!(
            !seen.contains(&lower),
            "{locale:?}: {letter:?} of {name:?} is taken by a sibling"
        );
        seen.push(lower);
    }
}

#[test]
fn every_mnemonic_is_a_letter_of_its_name_and_unique_among_its_siblings() {
    // ADR-0048 AM10, in the six catalogues (F2.11d2b): the bar's titles, each menu of the bar,
    // and the text field's context menu.
    for locale in Locale::ALL {
        let (registry, ids) = named_registry(Platform::Linux, locale);
        let texts = action_texts(&Localizer::new(locale).unwrap()).unwrap();
        let bar = orchestra_app::menu_bar(&ids, &texts);
        check_siblings(&siblings(&registry, &bar), locale);
        for item in &bar.items {
            if let orchestra_ui::MenuItem::Submenu { items, .. } = item {
                check_siblings(&siblings(&registry, items), locale);
                // The Add menu's submenus (F2.22d2a).
                for item in &items.items {
                    if let orchestra_ui::MenuItem::Submenu { items, .. } = item {
                        check_siblings(&siblings(&registry, items), locale);
                    }
                }
            }
        }
        check_siblings(
            &siblings(&registry, &orchestra_app::field_menu(&ids)),
            locale,
        );
    }
}

#[test]
fn the_main_windows_menu_bar_opens_from_the_keyboard() {
    let (mut demo, mut list) = demo();
    if Platform::CURRENT == Platform::MacOs {
        // The system's bar comes with F2.11e: no drawn bar on macOS.
        assert_eq!(demo.menu_bar(), None);
        return;
    }
    assert!(demo.menu_bar().is_some());
    // F10, then Enter: File's menu, New highlighted (enabled since F2.12a5b); Down moves to
    // Open….
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::Function(10)),
        Modifiers::default(),
    );
    assert_eq!(demo.ui().menu_bar_active(), Some(0));
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::Enter),
        Modifiers::default(),
    );
    let menus: Vec<_> = demo.ui().menus().collect();
    assert_eq!(menus.len(), 1);
    // New, Open…, Save, Save as…, a separator, Quit.
    let items: Vec<_> = demo.ui().menu_items(menus[0]).collect();
    assert_eq!(items.len(), 6);
    assert_eq!(demo.ui().highlighted_menu_item(), Some(items[0]));
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::ArrowDown),
        Modifiers::default(),
    );
    assert_eq!(demo.ui().highlighted_menu_item(), Some(items[1]));
    // Enter asks for the file chooser of *Open* (F2.12a5a).
    press(
        &mut demo,
        &mut list,
        &Key::Named(NamedKey::Enter),
        Modifiers::default(),
    );
    let request = demo.take_file_request().unwrap();
    assert_eq!(request.kind, FileRequestKind::Open);
    assert!(demo.ui().choosing_file());
}

#[test]
fn macos_names_its_own_items_in_every_language_with_the_programs_name() {
    for locale in Locale::ALL {
        let localizer = Localizer::new(locale).unwrap();
        let app = localizer.format("app-name", None).unwrap();
        let texts = system_texts(&localizer).unwrap();
        let all = [
            &texts.settings,
            &texts.services,
            &texts.hide,
            &texts.hide_others,
            &texts.show_all,
            &texts.quit,
            &texts.window,
            &texts.minimize,
            &texts.zoom,
            &texts.bring_all_to_front,
        ];
        for name in all {
            assert!(!name.is_empty(), "{locale:?}: an empty name");
            // The marks Fluent puts around { app-name } are dropped (see `system_texts`).
            assert!(
                !name.contains(['\u{2068}', '\u{2069}']),
                "{locale:?}: {name:?} keeps an isolation mark"
            );
        }
        // Hide and Quit name the program, wherever the language puts it.
        assert!(
            texts.hide.contains(app.as_str()),
            "{locale:?}: {:?}",
            texts.hide
        );
        assert!(
            texts.quit.contains(app.as_str()),
            "{locale:?}: {:?}",
            texts.quit
        );
        // Settings opens a window: it ends with the ellipsis, like Preferences (choice S2).
        assert!(
            texts.settings.ends_with('…'),
            "{locale:?}: {:?}",
            texts.settings
        );
    }
}

#[test]
fn no_action_takes_a_shortcut_of_macos_own_items() {
    let (registry, _) = registry(Platform::MacOs).unwrap();
    let alt_primary = Modifiers {
        alt: true,
        ..PRIMARY
    };
    // ⌘H, ⌥⌘H and ⌘M are the system's (F2.11e2): the defaults leave them free, and the
    // registry refuses them.
    for shortcut in [ch(PRIMARY, 'h'), ch(alt_primary, 'h'), ch(PRIMARY, 'm')] {
        assert!(shortcut.is_fixed(Platform::MacOs), "{shortcut:?}");
        assert!(
            registry.lookup(Context::GLOBAL, shortcut).is_none(),
            "{shortcut:?} is an action's"
        );
    }
}
