// SPDX-License-Identifier: GPL-3.0-or-later

//! Recovery copies (ADR-0054 AR3, AR5; SCALETTA F2.14b1), on real files in scratch directories:
//! - the **golden files** of the description, version 1 (`tests/golden/recovery-v1/`): read to
//!   the expected description and written back byte for byte (CLAUDE.md §9);
//! - a **session**: started with its lock, left alone by a scan while it runs, removed on close;
//! - **crashed sessions** (made by hand: a directory whose lock nobody holds, the state a killed
//!   process leaves): with a copy they are found, most recent first, damaged ones last; without
//!   one they are removed, unless young; *Discard*, *Later* and *Recover* (adopt);
//! - the **copy** written and removed, and never written into a session directory that is gone.
//!
//! The crash of a real process, killed, is tested in `orchestra-app` (`tests/recovery_crash.rs`),
//! where the whole program's path runs.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "test code: a failed unwrap, index or panic fails the test"
)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use orchestra_io::recovery::{
    self, COPY_FILE, DESCRIPTION_FILE, Description, DescriptionError, LOCK_FILE, Session, YOUNG,
    description,
};
use orchestra_test_scores::{Instruments, Size};

/// A golden file of version 1.
fn golden(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join("recovery-v1")
        .join(name)
}

/// An empty scratch directory for one test.
fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("orchestra-recovery-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// A small valid document for the copies.
fn document() -> orchestra_core_model::Document {
    orchestra_test_scores::plain(Size::Normal, Instruments::Plain)
}

/// Makes by hand what a killed process leaves: `root/name/` with a lock file nobody holds, and
/// (if `copied_at` is given) a copy with its description. The lock file is made `old` (two
/// minutes before now) or left as just created.
fn crashed(root: &Path, name: &str, copied_at: Option<u64>, old: bool) -> PathBuf {
    let dir = root.join(name);
    fs::create_dir_all(&dir).unwrap();
    let lock = File::create(dir.join(LOCK_FILE)).unwrap();
    if old {
        lock.set_modified(SystemTime::now() - Duration::from_mins(2))
            .unwrap();
    }
    if let Some(at) = copied_at {
        let description = Description::new(None, Some(name.to_owned()), at);
        recovery::write_copy(&dir, &document(), &description).unwrap();
    }
    dir
}

/// The golden descriptions read to what they hold and are written back identical.
#[test]
fn golden_files_of_version_1() {
    for (name, expected) in [
        (
            "saved.json",
            Description {
                original: Some(PathBuf::from("/home/user/Scores/Song.orchestra")),
                name: Some("Song".to_owned()),
                copied_at: 1_764_412_345,
                written_by: "Orchestra 0.0.0".to_owned(),
            },
        ),
        (
            "untitled.json",
            Description {
                original: None,
                name: None,
                copied_at: 1_764_400_000,
                written_by: "Orchestra 0.0.0".to_owned(),
            },
        ),
    ] {
        // A Windows checkout may have CRLF despite `.gitattributes`: compared on the meaning.
        let bytes: Vec<u8> = fs::read(golden(name))
            .unwrap()
            .into_iter()
            .filter(|&b| b != b'\r')
            .collect();
        assert_eq!(
            description::from_bytes(&bytes).as_ref(),
            Ok(&expected),
            "{name}"
        );
        assert_eq!(description::to_bytes(&expected).unwrap(), bytes, "{name}");
    }
}

/// A running session: its directory and lock exist, a scan of another process leaves it alone,
/// and closing removes it.
#[test]
fn a_running_session_is_left_alone() {
    let root = scratch("running");
    let session = Session::start(&root, SystemTime::now(), 4242).unwrap();
    assert!(session.directory().join(LOCK_FILE).is_file());
    assert!(
        session
            .directory()
            .file_name()
            .unwrap()
            .to_string_lossy()
            .ends_with("Z-4242")
    );
    // A copy in it makes no difference: the session is alive.
    let description = Description::new(None, None, 10);
    recovery::write_copy(session.directory(), &document(), &description).unwrap();
    // Another process's scan (here a second open of the lock file: a lock belongs to the open
    // file, so the same process conflicts with itself as two processes do).
    assert!(recovery::scan(&root, None, SystemTime::now()).is_empty());
    assert!(session.directory().join(COPY_FILE).is_file());
    let dir = session.directory().to_path_buf();
    session.close().unwrap();
    assert!(!dir.exists());
}

/// Two sessions started in the same second by the same process ID get different directories.
#[test]
fn names_never_collide() {
    let root = scratch("names");
    let now = SystemTime::now();
    let a = Session::start(&root, now, 7).unwrap();
    let b = Session::start(&root, now, 7).unwrap();
    assert_ne!(a.directory(), b.directory());
    a.close().unwrap();
    b.close().unwrap();
}

/// Crashed sessions with a copy are found most recent first, the damaged one last; this
/// process's own session is not looked at.
#[test]
fn crashed_sessions_are_found_most_recent_first() {
    let root = scratch("found");
    let own = Session::start(&root, SystemTime::now(), 1).unwrap();
    crashed(&root, "older", Some(100), true);
    crashed(&root, "newer", Some(300), true);
    let damaged = crashed(&root, "damaged", Some(200), true);
    fs::write(
        damaged.join(DESCRIPTION_FILE),
        b"{\"orchestra_recovery\": 1, oops",
    )
    .unwrap();
    let found = recovery::scan(&root, Some(own.directory()), SystemTime::now());
    let names: Vec<String> = found
        .iter()
        .map(|f| {
            f.directory()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert_eq!(names, ["newer", "older", "damaged"]);
    assert_eq!(found[0].description().as_ref().unwrap().copied_at, 300);
    assert!(matches!(
        found[2].description(),
        Err(DescriptionError::Syntax { .. })
    ));
    assert_eq!(found[0].copy_path(), root.join("newer").join(COPY_FILE));
    // While this scan holds them, a second scan (another Orchestra) finds nothing to offer.
    assert!(recovery::scan(&root, Some(own.directory()), SystemTime::now()).is_empty());
    drop(found);
    own.close().unwrap();
}

/// *Later* leaves the copy for the next start, *Discard* removes it, *Recover* moves it into
/// this process's session and removes the crashed one.
#[test]
fn later_discard_and_recover() {
    let root = scratch("answers");
    let own = Session::start(&root, SystemTime::now(), 1).unwrap();
    crashed(&root, "a", Some(100), true);
    crashed(&root, "b", Some(200), true);
    let now = SystemTime::now();
    // *Later*: dropped, so released; found again.
    drop(recovery::scan(&root, Some(own.directory()), now));
    let mut found = recovery::scan(&root, Some(own.directory()), now);
    assert_eq!(found.len(), 2);
    // *Discard* the most recent (b).
    let b = found.remove(0);
    let b_dir = b.directory().to_path_buf();
    b.discard().unwrap();
    assert!(!b_dir.exists());
    // *Recover* a: its files move into this session, and its directory is gone.
    let a = found.remove(0);
    let a_dir = a.directory().to_path_buf();
    a.adopt(&own).unwrap();
    assert!(!a_dir.exists());
    assert!(own.directory().join(COPY_FILE).is_file());
    let moved = fs::read(own.directory().join(DESCRIPTION_FILE)).unwrap();
    assert_eq!(description::from_bytes(&moved).unwrap().copied_at, 100);
    // The adopted copy opens as a project, identical to what was copied.
    assert_eq!(
        orchestra_io::load(&own.directory().join(COPY_FILE)).unwrap(),
        document()
    );
    assert!(recovery::scan(&root, Some(own.directory()), now).is_empty());
    own.close().unwrap();
}

/// A crashed session without a copy is removed silently, unless its lock file is young (a process
/// may be starting right now): then it is only released.
#[test]
fn sessions_without_a_copy() {
    let root = scratch("empty");
    let old = crashed(&root, "old", None, true);
    let young = crashed(&root, "young", None, false);
    // A description without its copy is not offered either.
    let half = crashed(&root, "half", Some(5), true);
    fs::remove_file(half.join(COPY_FILE)).unwrap();
    assert!(recovery::scan(&root, None, SystemTime::now()).is_empty());
    assert!(!old.exists());
    assert!(!half.exists());
    assert!(young.exists());
    // Once old enough, the young one goes too.
    assert!(recovery::scan(&root, None, SystemTime::now() + YOUNG + YOUNG).is_empty());
    assert!(!young.exists());
}

/// Files, hidden directories and a missing root are not sessions.
#[test]
fn what_is_not_a_session() {
    let root = scratch("others");
    fs::write(root.join("notes.txt"), b"x").unwrap();
    let hidden = crashed(&root, ".hidden", Some(1), true);
    assert!(recovery::scan(&root, None, SystemTime::now()).is_empty());
    assert!(hidden.exists());
    assert!(recovery::scan(&root.join("missing"), None, SystemTime::now()).is_empty());
}

/// The copy is written, replaced, removed (twice is fine), and never written where the session
/// directory is gone.
#[test]
fn the_copy_is_written_and_removed() {
    let root = scratch("copy");
    let session = Session::start(&root, SystemTime::now(), 1).unwrap();
    let dir = session.directory().to_path_buf();
    recovery::write_copy(&dir, &document(), &Description::new(None, None, 1)).unwrap();
    recovery::write_copy(&dir, &document(), &Description::new(None, None, 2)).unwrap();
    let text = fs::read(dir.join(DESCRIPTION_FILE)).unwrap();
    assert_eq!(description::from_bytes(&text).unwrap().copied_at, 2);
    recovery::remove_copy(&dir).unwrap();
    recovery::remove_copy(&dir).unwrap();
    assert!(!dir.join(COPY_FILE).exists());
    assert!(!dir.join(DESCRIPTION_FILE).exists());
    assert!(dir.join(LOCK_FILE).exists());
    session.close().unwrap();
    // The session is gone: the copy fails instead of making a directory without a lock.
    assert!(recovery::write_copy(&dir, &document(), &Description::new(None, None, 3)).is_err());
    assert!(!dir.exists());
}
