// SPDX-License-Identifier: GPL-3.0-or-later

//! The automatic save in the demonstration (ADR-0054 AR3–AR5, AR7; SCALETTA F2.14b1), headless, on
//! real files in a scratch recovery directory, with made-up instants for the timer:
//! - a change starts the timer, the window asks to wake at once for it, and when the interval is
//!   over the copy and its description are in the session; nothing while a gesture is open;
//! - a manual save removes the copy, and the timer waits for the next change;
//! - off in the settings: no copy ever;
//! - a failure (the session's directory gone) is said once, not at every interval (the error's
//!   details are in `tests/autosave_interface.rs`);
//! - at exit the worker finishes and the session's directory is removed; without a session
//!   (no recovery directory) nothing is copied.
//!
//! The crash of a real process is in `tests/recovery_crash.rs`.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use orchestra_app::{Demo, SceneContext, SettingsStore};
use orchestra_core_model::Command;
use orchestra_core_time::BarIndex;
use orchestra_io::recovery::{self, COPY_FILE, DESCRIPTION_FILE, Session, description};
use orchestra_io::settings::{AutosaveSettings, Settings};
use orchestra_ui::{ButtonState, DisplayList, FileChoice, InputEvent, Key, Modifiers, Rect};
use orchestra_ui::{PhysicalKey, WindowApp};

/// A fresh, empty folder for the test `name`, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// The folder of the test `name`.
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("orchestra-autosave-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Two minutes, the default interval.
const EVERY: Duration = Duration::from_mins(2);

/// The demonstration laid out in en-US, with `autosave` in its settings and a recovery session
/// under `root`.
fn demo(root: &Path, autosave: AutosaveSettings) -> (Demo, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut demo = Demo::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.demo,
    );
    let settings = Settings {
        autosave,
        ..Settings::default()
    };
    let _ = demo.attach_settings(SettingsStore::with(settings, None));
    demo.attach_recovery(Session::start(root, SystemTime::now(), 1).unwrap());
    let mut list = DisplayList::new();
    demo.layout(Rect::from_origin_size(0.0, 0.0, 640.0, 370.0), &mut list);
    (demo, list)
}

/// The session's directory.
fn session(demo: &Demo) -> PathBuf {
    demo.recovery().unwrap().directory().to_path_buf()
}

/// Inserts one bar at the start: a change, as an edit of a view will be.
fn modify(demo: &mut Demo) {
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

/// One batch at `now` (the window calls `advance` first), then every job's answer.
fn batch(demo: &mut Demo, list: &mut DisplayList, now: Instant) {
    demo.advance(now, list);
    demo.wait_for_jobs(list);
}

#[test]
fn a_change_is_copied_after_the_interval() {
    let scratch = Scratch::new("copied");
    let (mut demo, mut list) = demo(&scratch.0, AutosaveSettings::default());
    let dir = session(&demo);
    let start = Instant::now();
    batch(&mut demo, &mut list, start);
    assert_eq!(WindowApp::next_wakeup(&demo), demo.ui().next_wakeup());
    modify(&mut demo);
    // The change came after the batch's `advance`: the window is asked to wake at once.
    assert!(WindowApp::next_wakeup(&demo).is_some_and(|at| at <= demo.ui().now()));
    batch(&mut demo, &mut list, start);
    assert_eq!(demo.autosave().next_wakeup(), Some(start + EVERY));
    assert!(!dir.join(COPY_FILE).exists());
    batch(&mut demo, &mut list, start + EVERY);
    // The copy is the document as it is (compared as the file encodes it: the revision is not
    // saved, ADR-0029), and its description names an untitled project.
    let copy = orchestra_io::load(&dir.join(COPY_FILE)).unwrap();
    let document = demo.project().unwrap().project().editor().document();
    assert_eq!(
        orchestra_io::to_bytes(&copy).unwrap(),
        orchestra_io::to_bytes(document).unwrap()
    );
    let text = std::fs::read(dir.join(DESCRIPTION_FILE)).unwrap();
    let description = description::from_bytes(&text).unwrap();
    assert_eq!(description.original, None);
    assert_eq!(description.name, None);
    let revision = demo
        .project()
        .unwrap()
        .project()
        .editor()
        .document()
        .revision();
    assert_eq!(demo.autosave().copied(), Some(revision));
    // Nothing new: nothing due.
    batch(&mut demo, &mut list, start + EVERY * 2);
    assert_eq!(demo.autosave().next_wakeup(), None);
    assert!(!demo.autosave_failure_waiting());
    assert_eq!(demo.ui().dialogs().count(), 0);
}

#[test]
fn a_gesture_postpones_the_copy() {
    let scratch = Scratch::new("gesture");
    let (mut demo, mut list) = demo(&scratch.0, AutosaveSettings::default());
    let dir = session(&demo);
    let start = Instant::now();
    let editor = demo.project_mut().unwrap().project_mut().editor_mut();
    editor.begin_gesture().unwrap();
    editor
        .update_gesture(&Command::InsertBars {
            at: BarIndex::new(0),
            count: 1,
        })
        .unwrap();
    batch(&mut demo, &mut list, start);
    batch(&mut demo, &mut list, start + EVERY);
    assert!(
        !dir.join(COPY_FILE).exists(),
        "a drag is not a state to keep"
    );
    assert_eq!(
        demo.autosave().next_wakeup(),
        Some(start + EVERY + orchestra_app::AUTOSAVE_RETRY)
    );
    demo.project_mut()
        .unwrap()
        .project_mut()
        .editor_mut()
        .end_gesture()
        .unwrap();
    batch(
        &mut demo,
        &mut list,
        start + EVERY + orchestra_app::AUTOSAVE_RETRY,
    );
    assert!(dir.join(COPY_FILE).exists());
}

#[test]
fn a_manual_save_removes_the_copy() {
    let scratch = Scratch::new("manual");
    let root = scratch.0.join("recovery");
    let (mut demo, mut list) = demo(&root, AutosaveSettings::default());
    let dir = session(&demo);
    let start = Instant::now();
    modify(&mut demo);
    batch(&mut demo, &mut list, start);
    batch(&mut demo, &mut list, start + EVERY);
    assert!(dir.join(COPY_FILE).exists());
    // Ctrl+S, a name, the save: the copy goes with it.
    for state in [ButtonState::Pressed, ButtonState::Released] {
        demo.input(
            &InputEvent::Key {
                key: Key::Character("s".into()),
                physical: PhysicalKey::Other,
                state,
                repeat: false,
                modifiers: Modifiers {
                    primary: true,
                    ..Modifiers::default()
                },
            },
            &mut list,
        );
    }
    assert!(demo.take_file_request().is_some());
    demo.file_chosen(FileChoice::Chosen(scratch.0.join("Song")), &mut list);
    // Waits for the job if it is still out. Not asserted: a fast worker may already have
    // answered within the batch that sent it, which is just as right (sixth codebase review,
    // P1.4: the assertion made the test depend on the machine's speed). The effects below
    // are what the test checks.
    demo.wait_for_jobs(&mut list);
    assert!(scratch.0.join("Song.orchestra").exists());
    assert!(!dir.join(COPY_FILE).exists());
    assert!(!dir.join(DESCRIPTION_FILE).exists());
    assert_eq!(demo.autosave().copied(), None);
    // Saved: nothing to copy. The next change starts the timer again, and the description now
    // names the project's file.
    batch(&mut demo, &mut list, start + EVERY * 2);
    assert_eq!(demo.autosave().next_wakeup(), None);
    modify(&mut demo);
    let later = start + EVERY * 3;
    batch(&mut demo, &mut list, later);
    batch(&mut demo, &mut list, later + EVERY);
    let text = std::fs::read(dir.join(DESCRIPTION_FILE)).unwrap();
    let described = description::from_bytes(&text).unwrap();
    assert_eq!(described.original, Some(scratch.0.join("Song.orchestra")));
    assert_eq!(described.name.as_deref(), Some("Song"));
}

#[test]
fn off_means_never() {
    let scratch = Scratch::new("off");
    let off = AutosaveSettings {
        enabled: false,
        minutes: 1,
    };
    let (mut demo, mut list) = demo(&scratch.0, off);
    let dir = session(&demo);
    let start = Instant::now();
    modify(&mut demo);
    assert_eq!(WindowApp::next_wakeup(&demo), demo.ui().next_wakeup());
    for minutes in 0..5 {
        batch(&mut demo, &mut list, start + Duration::from_mins(minutes));
    }
    assert!(!dir.join(COPY_FILE).exists());
}

#[test]
fn a_failure_is_kept_once() {
    let scratch = Scratch::new("failure");
    let (mut demo, mut list) = demo(&scratch.0, AutosaveSettings::default());
    let dir = session(&demo);
    // The session's directory disappears (deleted by hand, a disk unplugged): every copy fails,
    // and the directory is not made again.
    std::fs::remove_dir_all(&dir).unwrap();
    let start = Instant::now();
    modify(&mut demo);
    batch(&mut demo, &mut list, start);
    batch(&mut demo, &mut list, start + EVERY);
    // The error opens in the batch that takes the failure: the one that sent the copy if the
    // worker answered at once, otherwise the next one (the worker wakes the window for its
    // answer, and a waiting notice asks to wake at once). It is closed as `OK` would.
    if demo.autosave_failure_waiting() {
        assert_eq!(
            WindowApp::next_wakeup(&demo).map(|at| at <= demo.ui().now()),
            Some(true)
        );
        demo.advance(start + EVERY, &mut list);
    }
    assert!(!demo.autosave_failure_waiting());
    assert_eq!(demo.ui().dialogs().count(), 1, "the first failure's error");
    let error = demo.ui().dialogs().next().unwrap();
    demo.ui_mut().close_dialog(error, &mut list).unwrap();
    assert!(!dir.exists());
    // The next interval tries again, and fails silently.
    batch(&mut demo, &mut list, start + EVERY);
    assert_eq!(demo.autosave().next_wakeup(), Some(start + EVERY * 2));
    batch(&mut demo, &mut list, start + EVERY * 2);
    assert!(!demo.autosave_failure_waiting());
    assert_eq!(demo.ui().dialogs().count(), 0, "said once");
}

#[test]
fn a_normal_exit_removes_the_session() {
    let scratch = Scratch::new("exit");
    let (mut demo, mut list) = demo(&scratch.0, AutosaveSettings::default());
    let dir = session(&demo);
    let start = Instant::now();
    modify(&mut demo);
    batch(&mut demo, &mut list, start);
    // The copy is sent and not waited for: the exit finishes it, then removes everything.
    demo.advance(start + EVERY, &mut list);
    let session = demo.finish_recovery().unwrap();
    session.close().unwrap();
    assert!(!dir.exists());
    assert!(recovery::scan(&scratch.0, None, SystemTime::now()).is_empty());
    assert!(demo.recovery().is_none());
}

#[test]
fn without_a_session_nothing_is_copied() {
    let scratch = Scratch::new("no-session");
    let (mut demo, mut list) = demo(&scratch.0, AutosaveSettings::default());
    demo.finish_recovery().unwrap().close().unwrap();
    let start = Instant::now();
    modify(&mut demo);
    assert_eq!(WindowApp::next_wakeup(&demo), demo.ui().next_wakeup());
    batch(&mut demo, &mut list, start);
    batch(&mut demo, &mut list, start + EVERY);
    assert_eq!(std::fs::read_dir(&scratch.0).unwrap().count(), 0);
}
