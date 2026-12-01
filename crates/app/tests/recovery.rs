// SPDX-License-Identifier: GPL-3.0-or-later

//! The question at start-up after a crash (ADR-0054 AR6, SCALETTA F2.14b2a), headless and on
//! real files: a crashed session is made by hand in a scratch recovery directory (a session
//! started, a copy written, the session dropped without closing it, which is what a crash leaves:
//! the directory, unlocked), found by `scan` as the program does, and offered to the
//! demonstration. Then every answer: *Recover* (the copy becomes the project, modified, for the
//! user's file, and moves under this session only once read), *Discard* (the copy is removed),
//! *Later* (the copy stays, offered again), a copy whose description cannot be read, a copy whose
//! project cannot be read (it must **not** move into this session, owner's choice B), saving a
//! recovered project over the user's file, and the dialogs' texts in the six languages.

#![expect(
    clippy::unwrap_used,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use orchestra_app::{
    CopyAge, Demo, DemoMessage, OpenProject, RecoveryFailure, RecoveryOffer, SceneContext,
    Unreadable, question_dialog, unix_seconds, unreadable_dialog,
};
use orchestra_core_model::Command;
use orchestra_core_time::BarIndex;
use orchestra_i18n::{Locale, Localizer};
use orchestra_io::LoadError;
use orchestra_io::recovery::{
    self, COPY_FILE, DESCRIPTION_FILE, Description, DescriptionError, Session,
};
use orchestra_ui::{
    AccessAction, AccessActionKind, Button, ButtonState, DisplayList, InputEvent, Key, Label,
    Modifiers, NamedKey, PhysicalKey, Rect, WidgetId, WindowApp,
};

/// A fresh, empty folder for the test `name`, removed when dropped.
struct Scratch(PathBuf);

impl Scratch {
    /// The folder of the test `name`.
    fn new(name: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("orchestra-recovery-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    /// The scratch recovery directory.
    fn root(&self) -> PathBuf {
        self.0.join("recovery")
    }

    /// The path of `file` in the folder (a user's file).
    fn join(&self, file: &str) -> PathBuf {
        self.0.join(file)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// How many bars the crashed project has (a new document has one; the crash inserted these).
const INSERTED: u32 = 4;

/// Makes a crashed session under `root`: a session of process `pid`, a copy of a project with
/// [`INSERTED`] bars more than a new one, described as belonging to `original`, made
/// `minutes_ago` minutes ago; then the session is dropped **without closing**: its lock is
/// released and its directory stays, as after a crash. Returns the session's directory.
fn crashed(root: &Path, pid: u32, original: Option<&Path>, minutes_ago: u64) -> PathBuf {
    let started = SystemTime::now() - Duration::from_secs(minutes_ago * 60 + 30);
    let session = Session::start(root, started, pid).unwrap();
    let mut project = OpenProject::new().unwrap();
    project
        .editor_mut()
        .execute(&Command::InsertBars {
            at: BarIndex::new(0),
            count: INSERTED,
        })
        .unwrap();
    let copied_at = unix_seconds(SystemTime::now()).unwrap() - minutes_ago * 60;
    let name = original.and_then(orchestra_app::project_name);
    let description = Description::new(original, name, copied_at);
    recovery::write_copy(
        session.directory(),
        project.editor().document(),
        &description,
    )
    .unwrap();
    let directory = session.directory().to_path_buf();
    // No `close`: what a crash leaves.
    drop(session);
    directory
}

/// The demonstration laid out in en-US, with its own recovery session under `root`, offered
/// the most recent crashed session found there (as `main.rs` does), and one batch run, which
/// opens the question.
fn demo(root: &Path) -> (Demo, DisplayList) {
    let context = SceneContext::new().unwrap();
    let mut demo = Demo::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.demo,
    );
    let now = SystemTime::now();
    let session = Session::start(root, now, 1).unwrap();
    if let Some(first) = recovery::scan(root, Some(session.directory()), now)
        .into_iter()
        .next()
    {
        demo.offer_recovery(first);
    }
    demo.attach_recovery(session);
    let mut list = DisplayList::new();
    demo.layout(Rect::from_origin_size(0.0, 0.0, 640.0, 370.0), &mut list);
    // The offer wakes the window at once; its batch opens the question.
    assert!(
        !demo.recovery_offered() || demo.next_wakeup().is_some(),
        "an offer waiting wakes the window"
    );
    demo.advance(std::time::Instant::now(), &mut list);
    (demo, list)
}

/// Presses and releases the named `key`.
fn press(demo: &mut Demo, list: &mut DisplayList, key: NamedKey) {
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

/// The widget under `id` (depth first) for which `matches` holds.
fn find(demo: &Demo, id: WidgetId, matches: &dyn Fn(&Demo, WidgetId) -> bool) -> Option<WidgetId> {
    if matches(demo, id) {
        return Some(id);
    }
    demo.ui()
        .children(id)
        .into_iter()
        .find_map(|child| find(demo, child, matches))
}

/// Clicks the button of the topmost dialog whose text is `text`, as an assistive technology
/// does (the dialogs' destructive buttons answer neither Enter nor Escape).
fn click(demo: &mut Demo, list: &mut DisplayList, text: &str) {
    let top = demo.ui().dialogs().last().unwrap();
    let button = find(demo, top, &|demo, id| {
        demo.ui()
            .widget::<Button<DemoMessage>>(id)
            .is_some_and(|button| button.text() == text)
    })
    .unwrap();
    demo.access_action(
        AccessAction {
            target: button,
            kind: AccessActionKind::Click,
        },
        list,
    );
}

/// Every label's text in the topmost dialog, depth first.
fn dialog_texts(demo: &Demo) -> Vec<String> {
    /// The labels under `id`.
    fn walk(demo: &Demo, id: WidgetId, out: &mut Vec<String>) {
        if let Some(label) = demo.ui().widget::<Label>(id) {
            out.push(label.text().to_owned());
        }
        for child in demo.ui().children(id) {
            walk(demo, child, out);
        }
    }
    let mut out = Vec::new();
    if let Some(top) = demo.ui().dialogs().last() {
        walk(demo, top, &mut out);
    }
    out
}

/// The session directories under `root` other than `own`.
fn others(root: &Path, own: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path != own)
        .collect()
}

/// The demonstration's own session directory.
fn own(demo: &Demo) -> PathBuf {
    demo.recovery().unwrap().directory().to_path_buf()
}

#[test]
fn nothing_is_asked_without_a_crashed_session() {
    let scratch = Scratch::new("none");
    let (demo, _list) = demo(&scratch.root());
    assert!(!demo.recovery_offered());
    assert_eq!(demo.ui().dialogs().count(), 0);
}

#[test]
fn the_question_names_the_project_and_the_age() {
    let scratch = Scratch::new("question");
    let original = scratch.join("Sonata.orchestra");
    crashed(&scratch.root(), 7, Some(&original), 5);
    let (demo, _list) = demo(&scratch.root());
    assert_eq!(demo.ui().dialogs().count(), 1);
    let texts = dialog_texts(&demo);
    assert!(
        texts.contains(&"Recover unsaved changes?".to_owned()),
        "{texts:?}"
    );
    assert!(
        texts.contains(
            &"Orchestra closed unexpectedly. Do you want to recover the unsaved changes to \
              “Sonata”?"
                .to_owned()
        ),
        "{texts:?}"
    );
    assert!(
        texts.contains(&"Saved automatically 5 minutes ago.".to_owned()),
        "{texts:?}"
    );
    // The user's file does not exist: nothing said about it.
    assert!(!texts.iter().any(|t| t.contains("since then")), "{texts:?}");
}

#[test]
fn recover_opens_the_copy_modified_for_the_original_and_moves_it_here() {
    let scratch = Scratch::new("recover");
    let original = scratch.join("Sonata.orchestra");
    let crashed_dir = crashed(&scratch.root(), 7, Some(&original), 3);
    let (mut demo, mut list) = demo(&scratch.root());
    // Enter answers Recover, the default.
    press(&mut demo, &mut list, NamedKey::Enter);
    // The copy is read on the worker (whether it has already answered depends on the thread's
    // speed, so it is not asserted); the answer is waited for.
    // Waits for the job if it is still out. Not asserted: a fast worker may already have
    // answered within the batch that sent it, which is just as right (sixth codebase review,
    // P1.4: the assertion made the test depend on the machine's speed). The effects below
    // are what the test checks.
    demo.wait_for_project(&mut list);
    assert_eq!(demo.ui().dialogs().count(), 0);
    let project = demo.project_mut().unwrap().project();
    assert_eq!(project.path(), Some(original.as_path()));
    assert!(project.is_modified(), "modified until saved (AQ7)");
    assert_eq!(
        project.editor().document().bars().len(),
        1 + INSERTED as usize
    );
    assert_eq!(demo.window_title(), "• Sonata — Orchestra");
    // The copy moved under this session; the crashed session is gone; the user's file was not
    // written.
    assert!(own(&demo).join(COPY_FILE).is_file());
    assert!(own(&demo).join(DESCRIPTION_FILE).is_file());
    assert!(!crashed_dir.exists());
    assert!(!original.exists());
    assert!(!demo.recovery_offered());
    assert_eq!(demo.take_recovery_problems().len(), 0);
}

#[test]
fn a_recovered_project_is_saved_over_the_original_and_its_copy_goes() {
    let scratch = Scratch::new("recover-save");
    let original = scratch.join("Sonata.orchestra");
    crashed(&scratch.root(), 7, Some(&original), 3);
    let (mut demo, mut list) = demo(&scratch.root());
    press(&mut demo, &mut list, NamedKey::Enter);
    // Waits for the job if it is still out. Not asserted: a fast worker may already have
    // answered within the batch that sent it, which is just as right (sixth codebase review,
    // P1.4: the assertion made the test depend on the machine's speed). The effects below
    // are what the test checks.
    demo.wait_for_project(&mut list);
    // Ctrl+S (Cmd+S): the project has a file, so it is written there without a chooser.
    let primary = Modifiers {
        primary: true,
        ..Modifiers::default()
    };
    for state in [ButtonState::Pressed, ButtonState::Released] {
        demo.input(
            &InputEvent::Key {
                key: Key::Character("s".into()),
                physical: PhysicalKey::Other,
                state,
                repeat: false,
                modifiers: primary,
            },
            &mut list,
        );
    }
    assert!(demo.take_file_request().is_none());
    // Waits for the job if it is still out. Not asserted: a fast worker may already have
    // answered within the batch that sent it, which is just as right (sixth codebase review,
    // P1.4: the assertion made the test depend on the machine's speed). The effects below
    // are what the test checks.
    demo.wait_for_jobs(&mut list);
    let saved = orchestra_io::load(&original).unwrap();
    assert_eq!(saved.bars().len(), 1 + INSERTED as usize);
    assert_eq!(demo.window_title(), "Sonata — Orchestra");
    // A manual save puts the copy away (AR4).
    assert!(!own(&demo).join(COPY_FILE).exists());
}

#[test]
fn a_project_never_saved_comes_back_untitled() {
    let scratch = Scratch::new("untitled");
    crashed(&scratch.root(), 7, None, 1);
    let (mut demo, mut list) = demo(&scratch.root());
    assert!(
        dialog_texts(&demo).iter().any(|t| t.contains("“Untitled”")),
        "{:?}",
        dialog_texts(&demo)
    );
    press(&mut demo, &mut list, NamedKey::Enter);
    // Waits for the job if it is still out. Not asserted: a fast worker may already have
    // answered within the batch that sent it, which is just as right (sixth codebase review,
    // P1.4: the assertion made the test depend on the machine's speed). The effects below
    // are what the test checks.
    demo.wait_for_project(&mut list);
    let project = demo.project_mut().unwrap().project();
    assert_eq!(project.path(), None);
    assert!(project.is_modified());
    assert_eq!(demo.window_title(), "• Untitled — Orchestra");
}

#[test]
fn discard_removes_the_copy_and_keeps_the_new_project() {
    let scratch = Scratch::new("discard");
    let crashed_dir = crashed(&scratch.root(), 7, None, 2);
    let (mut demo, mut list) = demo(&scratch.root());
    click(&mut demo, &mut list, "Discard");
    assert_eq!(demo.ui().dialogs().count(), 0);
    assert!(!crashed_dir.exists());
    assert!(!demo.recovery_offered());
    assert_eq!(demo.window_title(), "Untitled — Orchestra");
    assert_eq!(others(&scratch.root(), &own(&demo)), Vec::<PathBuf>::new());
}

#[test]
fn later_leaves_the_copy_for_the_next_start() {
    let scratch = Scratch::new("later");
    let crashed_dir = crashed(&scratch.root(), 7, None, 2);
    let (mut demo, mut list) = demo(&scratch.root());
    // Escape answers Later, the cancel role.
    press(&mut demo, &mut list, NamedKey::Escape);
    assert_eq!(demo.ui().dialogs().count(), 0);
    assert!(!demo.recovery_offered());
    assert!(crashed_dir.join(COPY_FILE).is_file());
    // Unlocked again: the next start finds it.
    let found = recovery::scan(&scratch.root(), Some(&own(&demo)), SystemTime::now());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].directory(), crashed_dir);
}

#[test]
fn only_the_most_recent_copy_is_offered() {
    let scratch = Scratch::new("several");
    let older = crashed(&scratch.root(), 7, Some(&scratch.join("Old.orchestra")), 30);
    let newer = crashed(&scratch.root(), 8, Some(&scratch.join("New.orchestra")), 2);
    let (mut demo, mut list) = demo(&scratch.root());
    assert!(
        dialog_texts(&demo).iter().any(|t| t.contains("“New”")),
        "{:?}",
        dialog_texts(&demo)
    );
    click(&mut demo, &mut list, "Discard");
    assert!(!newer.exists());
    // The older one waits for the next start, unlocked.
    let found = recovery::scan(&scratch.root(), Some(&own(&demo)), SystemTime::now());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].directory(), older);
}

#[test]
fn a_damaged_description_is_said_and_can_be_kept_or_discarded() {
    let scratch = Scratch::new("bad-description");
    let crashed_dir = crashed(&scratch.root(), 7, None, 2);
    std::fs::write(
        crashed_dir.join(DESCRIPTION_FILE),
        b"{ \"orchestra_recovery\": 1, ",
    )
    .unwrap();
    let (mut demo, mut list) = demo(&scratch.root());
    assert_eq!(demo.ui().dialogs().count(), 1);
    let texts = dialog_texts(&demo);
    assert!(
        texts.contains(&"The unsaved changes can't be recovered".to_owned()),
        "{texts:?}"
    );
    assert!(
        texts.contains(&"The copy saved automatically is damaged.".to_owned()),
        "{texts:?}"
    );
    // Enter and Escape both keep it (no default: the focus starts on Later).
    press(&mut demo, &mut list, NamedKey::Enter);
    assert_eq!(demo.ui().dialogs().count(), 0);
    assert!(crashed_dir.join(COPY_FILE).is_file());
    // At the next start, Discard removes it.
    drop(demo);
    let (mut demo, mut list) = self::demo(&scratch.root());
    click(&mut demo, &mut list, "Discard");
    assert!(!crashed_dir.exists());
}

#[test]
fn an_unreadable_copy_is_not_moved_into_this_session() {
    let scratch = Scratch::new("bad-copy");
    let crashed_dir = crashed(
        &scratch.root(),
        7,
        Some(&scratch.join("Sonata.orchestra")),
        2,
    );
    std::fs::write(crashed_dir.join(COPY_FILE), b"not a project at all").unwrap();
    let (mut demo, mut list) = demo(&scratch.root());
    // The description is fine: the question is asked, and Recover tries to read the copy.
    press(&mut demo, &mut list, NamedKey::Enter);
    // Waits for the job if it is still out. Not asserted: a fast worker may already have
    // answered within the batch that sent it, which is just as right (sixth codebase review,
    // P1.4: the assertion made the test depend on the machine's speed). The effects below
    // are what the test checks.
    demo.wait_for_project(&mut list);
    assert_eq!(demo.ui().dialogs().count(), 1);
    let texts = dialog_texts(&demo);
    assert!(
        texts.contains(&"The unsaved changes can't be recovered".to_owned()),
        "{texts:?}"
    );
    // The project is the new one, untouched; the copy is still in the crashed session, not in
    // this one, whose directory a normal exit removes (owner's choice B).
    assert_eq!(demo.window_title(), "Untitled — Orchestra");
    assert!(crashed_dir.join(COPY_FILE).is_file());
    assert!(!own(&demo).join(COPY_FILE).exists());
    press(&mut demo, &mut list, NamedKey::Escape);
    assert_eq!(demo.ui().dialogs().count(), 0);
    let found = recovery::scan(&scratch.root(), Some(&own(&demo)), SystemTime::now());
    assert_eq!(found.len(), 1, "offered again at the next start");
}

/// The dialogs' texts in each language: every message formats (the parity tests check the keys,
/// this checks the plural forms and the variables), the counts appear, the name appears once.
#[test]
fn the_dialogs_speak_every_language() {
    let description = Description::new(
        Some(Path::new("/music/Sonata.orchestra")),
        Some("Sonata".to_owned()),
        1_000_000,
    );
    let ages = [
        (0, CopyAge::JustNow),
        (60, CopyAge::Minutes(1)),
        (2 * 60, CopyAge::Minutes(2)),
        (21 * 60, CopyAge::Minutes(21)),
        (3600, CopyAge::Hours(1)),
        (5 * 3600, CopyAge::Hours(5)),
        (86_400, CopyAge::Days(1)),
        (11 * 86_400, CopyAge::Days(11)),
    ];
    for locale in Locale::ALL {
        let localizer = Localizer::new(locale).unwrap();
        for (elapsed, age) in ages {
            let offer = RecoveryOffer::new(&description, 1_000_000 + elapsed, Some(1_000_001));
            assert_eq!(offer.age, age);
            assert!(offer.original_changed);
            let spec = question_dialog(&localizer, &offer, 0, 1, 2).unwrap();
            let debug = format!("{spec:?}");
            assert_eq!(debug.matches("Sonata").count(), 2, "{locale:?}: {debug}");
            if let CopyAge::Minutes(n) | CopyAge::Hours(n) | CopyAge::Days(n) = age {
                assert!(debug.contains(&n.to_string()), "{locale:?}: {debug}");
            }
            assert!(!debug.contains('\u{2068}'), "no isolation marks");
        }
        for reason in [
            Unreadable::Description(DescriptionError::NotDescription),
            Unreadable::Description(DescriptionError::NewerFormat {
                found: 9,
                supported: 1,
            }),
            Unreadable::Project(RecoveryFailure::Open(LoadError::NotAProject)),
            Unreadable::Project(RecoveryFailure::Stopped),
        ] {
            unreadable_dialog(&localizer, &reason, Path::new("/state/recovery/x"), 0, 1).unwrap();
        }
    }
}
