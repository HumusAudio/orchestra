// SPDX-License-Identifier: GPL-3.0-or-later

//! What the automatic save shows (ADR-0054 AR2, AR4, AR7, precision AQ7; SCALETTA F2.14b2b),
//! headless, on real files in scratch recovery directories, with made-up instants for the timer:
//! - the **first failure's error** opens once, waits while a dialog, a menu, a captured pointer
//!   or a gesture of the project holds the user (owner's choice B), and comes back only after a
//!   copy succeeded again;
//! - the **notice** "Automatic saving isn't available" at start-up, for no directory and for a
//!   directory where the session cannot start (owner's choice C);
//! - the Preferences' **Saving** section: the switch and the slider write the settings and reach
//!   the timer at once, the sentence follows the slider, the slider is disabled with the switch
//!   off, the folder is named, and both controls are disabled with the reason when automatic
//!   saving is not available;
//! - the texts in the six languages.
//!
//! The engine itself (the timer, the copies, a killed process) is tested in `tests/autosave.rs`
//! and `tests/recovery_crash.rs`.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use orchestra_app::{
    AutosavePlace, CopyError, MainWindow, SavingTexts, SceneContext, SettingsStore,
    UNAVAILABLE_REASONS, Unavailable, WindowMessage, autosave_error_dialog,
    autosave_unavailable_dialog,
};
use orchestra_core_model::Command;
use orchestra_core_time::BarIndex;
use orchestra_i18n::{Locale, Localizer};
use orchestra_io::recovery::{COPY_FILE, Session};
use orchestra_io::settings::{AutosaveSettings, Settings};
use orchestra_test_support::TempDir;
use orchestra_ui::{
    ButtonState, DialogKind, DisplayList, InputEvent, Key, Label, Modifiers, NamedKey, PhysicalKey,
    Point, PointerButton, Rect, Slider, Toggle, WidgetId, WindowApp,
};

/// A fresh, empty folder for the test `name`, removed when dropped.
struct Scratch(TempDir);

impl Scratch {
    /// The folder of the test `name`.
    fn new(name: &str) -> Self {
        Self(TempDir::new(&format!("autosave-ui-{name}")).unwrap())
    }
}

/// Two minutes, the default interval.
const EVERY: Duration = Duration::from_mins(2);

/// The window's size in these tests: large enough for the Preferences.
const WINDOW: Rect = Rect::new(0.0, 0.0, 960.0, 600.0);

/// The main window laid out in en-US, with default settings, and a recovery session under
/// `root` when given.
fn demo(root: Option<&Path>) -> (MainWindow, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut demo = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    let _ = demo.attach_settings(SettingsStore::with(Settings::default(), None));
    if let Some(root) = root {
        demo.attach_recovery(Session::start(root, SystemTime::now(), 1).unwrap());
    }
    let mut list = DisplayList::new();
    demo.layout(WINDOW, &mut list);
    (demo, list)
}

/// The session's directory.
fn session(demo: &MainWindow) -> PathBuf {
    demo.recovery().unwrap().directory().to_path_buf()
}

/// Inserts one bar at the start: a change, as an edit of a view will be.
fn modify(demo: &mut MainWindow) {
    demo.project_mut()
        .unwrap()
        .project_mut()
        .editor_mut()
        .execute(&Command::InsertBars {
            at: BarIndex::new(0),
            count: 1,
        })
        .unwrap();
}

/// One batch at `now` (the window calls `advance` first), then every job's answer, then the
/// batch the worker's wake-up starts (which shows what the answers asked for).
fn batch(demo: &mut MainWindow, list: &mut DisplayList, now: Instant) {
    demo.advance(now, list);
    demo.wait_for_jobs(list);
    demo.advance(now, list);
}

/// A change, then the interval run out: the automatic save tries a copy, at `start + EVERY`.
fn copy_due(demo: &mut MainWindow, list: &mut DisplayList, start: Instant) {
    modify(demo);
    batch(demo, list, start);
    batch(demo, list, start + EVERY);
}

/// Presses and releases the named `key`.
fn press(demo: &mut MainWindow, list: &mut DisplayList, key: NamedKey) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        demo.input(
            &InputEvent::Key {
                key: Key::Named(key),
                physical: PhysicalKey::Other,
                state,
                repeat: false,
                modifiers: Modifiers::default(),
            },
            list,
        );
    }
}

/// Every label's text under `id`, depth first.
fn texts_under(demo: &MainWindow, id: WidgetId) -> Vec<String> {
    /// The labels under `id`.
    fn walk(demo: &MainWindow, id: WidgetId, out: &mut Vec<String>) {
        if let Some(label) = demo.ui().widget::<Label>(id) {
            out.push(label.text().to_owned());
        }
        for child in demo.ui().children(id) {
            walk(demo, child, out);
        }
    }
    let mut out = Vec::new();
    walk(demo, id, &mut out);
    out
}

/// The topmost dialog's texts.
fn dialog_texts(demo: &MainWindow) -> Vec<String> {
    demo.ui()
        .dialogs()
        .last()
        .map(|top| texts_under(demo, top))
        .unwrap_or_default()
}

/// Closes the topmost dialog with Enter (its *OK*, the default button).
fn ok(demo: &mut MainWindow, list: &mut DisplayList) {
    press(demo, list, NamedKey::Enter);
}

/// The first widget of type `T` under `id`, depth first.
fn first<T>(demo: &MainWindow, id: WidgetId) -> Option<WidgetId>
where
    T: orchestra_ui::Widget<WindowMessage> + 'static,
{
    if demo.ui().widget::<T>(id).is_some() {
        return Some(id);
    }
    demo.ui()
        .children(id)
        .into_iter()
        .find_map(|child| first::<T>(demo, child))
}

/// Opens the Preferences on the Saving section: their menu item, then Down twice in the list of
/// sections (Appearance, Language, Saving).
fn saving_section(demo: &mut MainWindow, list: &mut DisplayList) -> WidgetId {
    let ids = demo.actions().unwrap();
    demo.run_action(ids.preferences, list);
    press(demo, list, NamedKey::ArrowDown);
    press(demo, list, NamedKey::ArrowDown);
    demo.preferences().unwrap()
}

/// Whether the switch and the slider of the Saving section are enabled.
fn enabled(demo: &MainWindow, panel: WidgetId) -> (bool, bool) {
    let switch = first::<Toggle<WindowMessage>>(demo, panel).unwrap();
    let slider = first::<Slider<WindowMessage>>(demo, panel).unwrap();
    (
        demo.ui()
            .widget::<Toggle<WindowMessage>>(switch)
            .unwrap()
            .is_enabled(),
        demo.ui()
            .widget::<Slider<WindowMessage>>(slider)
            .unwrap()
            .is_enabled(),
    )
}

#[test]
fn the_first_failure_is_said_once_and_again_after_a_success() {
    let scratch = Scratch::new("once");
    let (mut demo, mut list) = demo(Some(&scratch.0));
    let dir = session(&demo);
    // The session's directory disappears: the copy fails.
    std::fs::remove_dir_all(&dir).unwrap();
    let start = Instant::now();
    copy_due(&mut demo, &mut list, start);
    assert_eq!(demo.ui().dialogs().count(), 1, "the error");
    let texts = dialog_texts(&demo);
    assert_eq!(texts[0], "Your work couldn't be saved automatically"); // i18n-ignore: test data
    assert!(
        texts
            .iter()
            .any(|text| text.starts_with("Your work isn't lost")), // i18n-ignore: test data
        "{texts:?}"
    );
    assert!(
        texts.contains(&dir.display().to_string()),
        "the folder: {texts:?}"
    );
    ok(&mut demo, &mut list);
    assert_eq!(demo.ui().dialogs().count(), 0);
    // Another failure: nothing more.
    batch(&mut demo, &mut list, start + EVERY * 2);
    assert_eq!(demo.ui().dialogs().count(), 0, "said once");
    // The directory is back: the next copy succeeds…
    std::fs::create_dir_all(&dir).unwrap();
    modify(&mut demo);
    batch(&mut demo, &mut list, start + EVERY * 3);
    batch(&mut demo, &mut list, start + EVERY * 4);
    assert!(dir.join(COPY_FILE).is_file());
    // …and a failure after it is said again.
    std::fs::remove_dir_all(&dir).unwrap();
    modify(&mut demo);
    batch(&mut demo, &mut list, start + EVERY * 5);
    batch(&mut demo, &mut list, start + EVERY * 6);
    assert_eq!(demo.ui().dialogs().count(), 1, "said again after a success");
}

#[test]
fn the_error_waits_for_a_dialog_to_close() {
    let scratch = Scratch::new("dialog");
    let (mut demo, mut list) = demo(Some(&scratch.0));
    std::fs::remove_dir_all(session(&demo)).unwrap();
    // *About* is open when the failure comes.
    let ids = demo.actions().unwrap();
    demo.run_action(ids.about, &mut list);
    assert_eq!(demo.ui().dialogs().count(), 1);
    let start = Instant::now();
    copy_due(&mut demo, &mut list, start);
    assert_eq!(demo.ui().dialogs().count(), 1, "only About");
    assert!(demo.autosave_failure_waiting());
    ok(&mut demo, &mut list);
    assert_eq!(demo.ui().dialogs().count(), 0);
    // The batch after the close: the window wakes at once, and the error opens.
    assert!(demo.next_wakeup().is_some_and(|at| at <= demo.ui().now()));
    demo.advance(start + EVERY, &mut list);
    assert_eq!(demo.ui().dialogs().count(), 1);
    assert!(!demo.autosave_failure_waiting());
}

#[test]
fn the_error_waits_for_the_pointer_and_for_a_gesture() {
    let scratch = Scratch::new("drag");
    let (mut demo, mut list) = demo(Some(&scratch.0));
    std::fs::remove_dir_all(session(&demo)).unwrap();
    // A press on a button captures the pointer until its release. The window has no button of
    // its own outside the menus since F2.21a1 (the demonstration's *Restore defaults* is gone):
    // the test adds one at its root, which is all a capture needs.
    let root = demo.ui().root();
    let button = demo
        .ui_mut()
        .add(
            root,
            orchestra_ui::Button::new("Test".to_owned(), WindowMessage::AboutClosed),
            orchestra_ui::LayoutProps::default(),
        )
        .unwrap();
    demo.layout(WINDOW, &mut list);
    let rect = demo.ui().rect(button).unwrap();
    let at = Point::new(rect.x0.midpoint(rect.x1), rect.y0.midpoint(rect.y1));
    let pointer = |state| InputEvent::PointerButton {
        button: PointerButton::Left,
        state,
        position: at,
        clicks: 1,
    };
    demo.input(&pointer(ButtonState::Pressed), &mut list);
    assert!(demo.ui().pointer_captured());
    let start = Instant::now();
    copy_due(&mut demo, &mut list, start);
    assert!(demo.autosave_failure_waiting(), "the pointer is captured");
    assert_eq!(demo.ui().dialogs().count(), 0);
    demo.input(&pointer(ButtonState::Released), &mut list);
    demo.advance(start + EVERY, &mut list);
    assert_eq!(demo.ui().dialogs().count(), 1);
    ok(&mut demo, &mut list);
    // A gesture of the project (a drag in a view, ADR-0026 §4) holds the error as well. The
    // failure is made to come again after a success, while *About* is open (so it waits whatever
    // the worker's speed: a copy can be answered in the very batch that sends it); the drag
    // starts, *About* closes, and the error still waits for the drag to end.
    std::fs::create_dir_all(session(&demo)).unwrap();
    modify(&mut demo);
    batch(&mut demo, &mut list, start + EVERY * 2);
    batch(&mut demo, &mut list, start + EVERY * 3);
    std::fs::remove_dir_all(session(&demo)).unwrap();
    let ids = demo.actions().unwrap();
    demo.run_action(ids.about, &mut list);
    modify(&mut demo);
    batch(&mut demo, &mut list, start + EVERY * 4);
    batch(&mut demo, &mut list, start + EVERY * 5);
    assert!(demo.autosave_failure_waiting(), "About is open");
    demo.project_mut()
        .unwrap()
        .project_mut()
        .editor_mut()
        .begin_gesture()
        .unwrap();
    ok(&mut demo, &mut list);
    demo.advance(start + EVERY * 5, &mut list);
    assert!(demo.autosave_failure_waiting(), "a drag in progress");
    assert_eq!(demo.ui().dialogs().count(), 0);
    demo.project_mut()
        .unwrap()
        .project_mut()
        .editor_mut()
        .end_gesture()
        .unwrap();
    demo.advance(start + EVERY * 5, &mut list);
    assert_eq!(
        demo.ui().dialogs().count(),
        1,
        "the error after the gesture"
    );
}

#[test]
fn the_notice_says_why_automatic_saving_is_not_available() {
    // No directory at all.
    let (mut demo, mut list) = demo(None);
    demo.autosave_unavailable(Unavailable::NoDirectory);
    assert!(demo.next_wakeup().is_some_and(|at| at <= demo.ui().now()));
    demo.advance(Instant::now(), &mut list);
    assert_eq!(demo.ui().dialogs().count(), 1);
    let texts = dialog_texts(&demo);
    assert_eq!(texts[0], "Automatic saving isn't available"); // i18n-ignore: test data
    assert!(texts[1].starts_with("This system doesn't name a folder")); // i18n-ignore: test data
    ok(&mut demo, &mut list);
    // Once per start.
    demo.advance(Instant::now(), &mut list);
    assert_eq!(demo.ui().dialogs().count(), 0);
    // A directory where the session cannot start (a file stands there): the folder is named.
    let scratch = Scratch::new("unusable");
    let root = scratch.0.join("recovery");
    std::fs::write(&root, b"not a directory").unwrap();
    let failure = Session::start(&root, SystemTime::now(), 1).unwrap_err();
    let (mut demo, mut list) = self::demo(None);
    demo.autosave_unavailable(Unavailable::Unusable {
        directory: root.clone(),
        failure,
    });
    demo.advance(Instant::now(), &mut list);
    let texts = dialog_texts(&demo);
    assert!(texts.contains(&root.display().to_string()), "{texts:?}");
    ok(&mut demo, &mut list);
    // The Saving section: the reason, both controls disabled, no folder line.
    let panel = saving_section(&mut demo, &mut list);
    let texts = texts_under(&demo, panel);
    assert!(texts.contains(&"Automatic saving isn't available".to_owned())); // i18n-ignore: test data
    assert_eq!(enabled(&demo, panel), (false, false));
}

#[test]
fn the_saving_section_writes_the_settings_and_reaches_the_timer() {
    let scratch = Scratch::new("section");
    let (mut demo, mut list) = demo(Some(&scratch.0));
    let panel = saving_section(&mut demo, &mut list);
    // The folder is named: the recovery directory, which holds the session.
    let texts = texts_under(&demo, panel);
    assert!(
        texts.contains(&scratch.0.display().to_string()),
        "{texts:?}"
    );
    assert!(texts.contains(&"Save a copy every 2 minutes".to_owned())); // i18n-ignore: test data
    assert!(matches!(
        demo.autosave_place(),
        Some(AutosavePlace::Ready(_))
    ));
    assert_eq!(enabled(&demo, panel), (true, true));
    // Tab to the switch, Space turns it off: saved, the timer off, the slider disabled.
    press(&mut demo, &mut list, NamedKey::Tab);
    let switch = first::<Toggle<WindowMessage>>(&demo, panel).unwrap();
    assert_eq!(demo.ui().focused(), Some(switch));
    press(&mut demo, &mut list, NamedKey::Space);
    assert!(!demo.settings().settings().autosave.enabled);
    modify(&mut demo);
    demo.advance(Instant::now(), &mut list);
    assert_eq!(demo.autosave().next_wakeup(), None, "off: no timer");
    assert_eq!(enabled(&demo, panel), (true, false));
    // On again; Tab to the slider; Right: 3 minutes, the sentence follows; Page Up: 13.
    press(&mut demo, &mut list, NamedKey::Space);
    assert_eq!(enabled(&demo, panel), (true, true));
    press(&mut demo, &mut list, NamedKey::Tab);
    press(&mut demo, &mut list, NamedKey::ArrowRight);
    assert_eq!(demo.settings().settings().autosave.minutes, 3);
    assert!(
        texts_under(&demo, panel).contains(&"Save a copy every 3 minutes".to_owned()) // i18n-ignore: test data
    );
    press(&mut demo, &mut list, NamedKey::PageUp);
    assert_eq!(demo.settings().settings().autosave.minutes, 13);
    // The timer takes the new interval from the change (AQ4).
    let now = demo.ui().now();
    demo.advance(now, &mut list);
    assert_eq!(
        demo.autosave().next_wakeup(),
        Some(now + Duration::from_mins(13))
    );
    // Home: one minute, in the singular.
    press(&mut demo, &mut list, NamedKey::Home);
    assert_eq!(
        demo.settings().settings().autosave,
        AutosaveSettings {
            enabled: true,
            minutes: 1
        }
    );
    assert!(
        texts_under(&demo, panel).contains(&"Save a copy every minute".to_owned()) // i18n-ignore: test data
    );
}

#[test]
fn the_texts_exist_in_every_language() {
    let failure = {
        let scratch = Scratch::new("languages");
        let root = scratch.0.join("recovery");
        std::fs::write(&root, b"not a directory").unwrap();
        Session::start(&root, SystemTime::now(), 1).unwrap_err()
    };
    for locale in Locale::ALL {
        let localizer = Localizer::new(locale).unwrap();
        let saving = SavingTexts::new(&localizer).unwrap();
        assert_ne!(saving.every(1), saving.every(2), "{locale:?}: the plural");
        assert!(saving.every(60).contains("60"), "{locale:?}");
        for key in UNAVAILABLE_REASONS {
            assert_ne!(localizer.format(key, None).unwrap(), "");
        }
        let notice = autosave_unavailable_dialog(
            &localizer,
            &Unavailable::Unusable {
                directory: PathBuf::from("recovery"),
                failure: failure.clone(),
            },
            (),
        )
        .unwrap();
        assert_eq!(notice.kind, DialogKind::Information);
        let error =
            autosave_error_dialog(&localizer, &CopyError::Stopped, Path::new("session"), ())
                .unwrap();
        for text in [&notice.title, &notice.message, &error.title, &error.message]
            .into_iter()
            .chain(&notice.details)
            .chain(&error.details)
        {
            assert!(!text.is_empty(), "{locale:?}");
            assert!(
                !text.contains(['\u{2068}', '\u{2069}']),
                "{locale:?}: {text}"
            );
        }
    }
}
