// SPDX-License-Identifier: GPL-3.0-or-later

//! **A crash for real** (ADR-0054 AR5, AR9; SCALETTA F2.14b1): a child process, this very test
//! binary started again in a mode of its own, runs the demonstration with a recovery session,
//! changes the project, lets the automatic save copy it, says it is ready, and waits. The parent
//! checks that the running child's session is left alone, **kills** it (`SIGKILL` on Unix,
//! `TerminateProcess` on Windows: no destructor, no clean-up runs), and then finds its copy
//! offered, complete and identical to what the child had. This proves on the three systems of the
//! CI that the lock is dropped by the operating system when a process dies, however it dies.
//!
//! # How the child is told apart
//! The parent starts the binary with `--exact child --nocapture` and the environment variable
//! [`CHILD`] naming the recovery directory; the test `child` does nothing without it, so a normal
//! run of the tests passes it at once.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test helpers: a failed unwrap or index fails the test"
)]
#![allow(clippy::panic, reason = "test helpers: a panic fails the test")]
#![allow(
    clippy::print_stdout,
    reason = "the child tells the parent it is ready on its standard output"
)]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use orchestra_app::{Demo, SceneContext};
use orchestra_core_model::Command as ModelCommand;
use orchestra_core_time::BarIndex;
use orchestra_io::recovery::{self, COPY_FILE, Session};
// `WindowApp` for `advance`, which the window calls at the start of every batch.
use orchestra_ui::{DisplayList, Rect, WindowApp as _};

/// The environment variable that makes the test `child` run, naming the recovery directory.
const CHILD: &str = "ORCHESTRA_CRASH_CHILD";

/// What the child prints when its copy is on disk.
const READY: &str = "orchestra-crash-child-ready";

/// How many bars the child inserts: the parent checks the copy has them (one bar to start with).
const INSERTED: u32 = 3;

/// The child's side (see the module documentation): nothing without [`CHILD`].
#[test]
fn child() {
    let Some(root) = std::env::var_os(CHILD).map(PathBuf::from) else {
        return;
    };
    let context = SceneContext::new().unwrap();
    let mut demo = Demo::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.demo,
    );
    demo.attach_recovery(Session::start(&root, SystemTime::now(), std::process::id()).unwrap());
    let mut list = DisplayList::new();
    demo.layout(Rect::from_origin_size(0.0, 0.0, 640.0, 370.0), &mut list);
    demo.project_mut()
        .unwrap()
        .project_mut()
        .editor_mut()
        .execute(&ModelCommand::InsertBars {
            at: BarIndex::new(0),
            count: INSERTED,
        })
        .unwrap();
    // The timer starts, and two minutes later (made up) the copy is written.
    let start = Instant::now();
    demo.advance(start, &mut list);
    demo.advance(start + Duration::from_mins(2), &mut list);
    demo.wait_for_jobs(&mut list);
    assert!(
        demo.recovery()
            .unwrap()
            .directory()
            .join(COPY_FILE)
            .exists()
    );
    println!("{READY}");
    // Waits to be killed; a bounded wait, so a parent that died first leaves no process behind.
    std::thread::sleep(Duration::from_secs(120));
}

/// A fresh, empty folder, removed when dropped.
struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Starts the child on `root`, waits for its copy, and returns it running.
fn start_child(root: &Path) -> std::process::Child {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child", "--nocapture", "--test-threads=1"])
        .env(CHILD, root)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .unwrap();
    let stdout = child.stdout.take().unwrap();
    let ready = BufReader::new(stdout)
        .lines()
        .map_while(Result::ok)
        // `contains`, not equality: with `--nocapture` the test harness writes `test child ... `
        // on the same line, before what the test prints.
        .any(|line| line.contains(READY));
    assert!(ready, "the child ended before its copy was written");
    child
}

#[test]
fn a_killed_process_leaves_its_copy_to_recover() {
    if std::env::var_os(CHILD).is_some() {
        // Inside the child, only `child` runs (`--exact`); this guard is for a child started by
        // hand without it.
        return;
    }
    let scratch =
        Scratch(std::env::temp_dir().join(format!("orchestra-crash-{}", std::process::id())));
    let _ = std::fs::remove_dir_all(&scratch.0);
    std::fs::create_dir_all(&scratch.0).unwrap();
    let mut child = start_child(&scratch.0);
    // Alive: its lock is held, its session is not offered.
    assert!(recovery::scan(&scratch.0, None, SystemTime::now()).is_empty());
    child.kill().unwrap();
    let _ = child.wait().unwrap();
    // Dead: the system dropped the lock, and the copy is offered.
    let found = recovery::scan(&scratch.0, None, SystemTime::now());
    assert_eq!(found.len(), 1);
    let description = found[0].description().as_ref().unwrap();
    assert_eq!(description.original, None);
    let copy = orchestra_io::load(&found[0].copy_path()).unwrap();
    assert_eq!(copy.bars().len(), 1 + usize::try_from(INSERTED).unwrap());
    // *Discard* leaves nothing behind.
    for f in found {
        f.discard().unwrap();
    }
    assert_eq!(std::fs::read_dir(&scratch.0).unwrap().count(), 0);
}
