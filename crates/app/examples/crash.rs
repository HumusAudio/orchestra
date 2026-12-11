// SPDX-License-Identifier: GPL-3.0-or-later

//! # `crash` — a crash made on purpose, for the check by hand of the recovery (ADR-0054 AR9)
//!
//! ```text
//! cargo run -p orchestra-app --example crash                       # a project never saved
//! cargo run -p orchestra-app --example crash -- Song.orchestra     # an existing project
//! cargo run -p orchestra-app                                       # then: the question
//! ```
//!
//! ## What it does
//! It runs the very code of the program, headless: the main window with a recovery session in
//! the **real** recovery directory of this system (`orchestra_io::recovery::directory`, the
//! one the program uses: that is the point of the check), the project opened from the file given
//! (through the real *Open* path, the worker included) or a new one, a change (three bars
//! inserted at the start), the automatic save's timer run to its due time (the time is made up,
//! so nobody waits two minutes), the copy written by the real job, and then
//! [`std::process::abort`]: no destructor runs, the session's directory is not removed, and the
//! system drops the lock, exactly what a crash leaves. The next start of the program asks
//! *Recover unsaved changes?*.
//!
//! The file given is never written: the change lives only in the copy, as after a real crash.
//!
//! ## Why an example and not a hidden option of the program
//! The program must not carry a "crash now" switch: an example is built only by developers
//! (precision AQ7 of ADR-0054).

#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a developer's tool: it says what it did on the terminal"
)]

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime};

use orchestra_app::{MainWindow, SceneContext};
use orchestra_core_model::Command;
use orchestra_core_time::BarIndex;
use orchestra_io::recovery::{COPY_FILE, Session};
use orchestra_ui::{DisplayList, FileChoice, Rect, WindowApp as _};

/// How many bars the change inserts at the start of the project.
const INSERTED: u32 = 3;

/// The automatic save's longest interval (60 minutes, ADR-0054 AR4): advancing the made-up time
/// by it makes the copy due whatever the settings say (the example uses the defaults anyway).
const DUE: Duration = Duration::from_mins(60);

/// Prepares the crash and aborts; says why on the standard error if it could not.
fn main() -> ExitCode {
    match run() {
        // Never reached when the copy was written: `run` aborts.
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("crash: {message}");
            ExitCode::FAILURE
        }
    }
}

/// Gives the session back and removes it (a normal exit, AR5), then answers `message`: used when
/// the crash could not be prepared, so nothing is left behind in the recovery directory.
fn give_up(demo: &mut MainWindow, message: String) -> Result<(), String> {
    if let Some(session) = demo.finish_recovery() {
        let _ = session.close();
    }
    Err(message)
}

/// Everything up to the abort; an `Err` says why the crash could not be prepared (this process's
/// session is then removed, [`give_up`]).
fn run() -> Result<(), String> {
    let root = orchestra_io::recovery::directory()
        .ok_or("this system names no recovery directory (see ADR-0054 AR2)")?;
    let session = Session::start(&root, SystemTime::now(), std::process::id())
        .map_err(|e| format!("cannot start a recovery session in {}: {e}", root.display()))?;
    let directory = session.directory().to_path_buf();
    let context = SceneContext::new().map_err(|e| format!("cannot load the interface: {e}"))?;
    let mut demo = MainWindow::new(
        &context.faces,
        &orchestra_app::theme(),
        "Orchestra",
        &context.window_texts,
    );
    demo.attach_recovery(session);
    let mut list = DisplayList::new();
    demo.layout(Rect::from_origin_size(0.0, 0.0, 640.0, 370.0), &mut list);

    // The project: the file given, opened as *Open* does (chooser answer, worker, flow).
    if let Some(file) = std::env::args_os().nth(1).map(PathBuf::from) {
        let Some(ids) = demo.actions() else {
            return give_up(&mut demo, "the program's actions are missing".to_owned());
        };
        demo.run_action(ids.open, &mut list);
        demo.file_chosen(FileChoice::Chosen(file.clone()), &mut list);
        demo.wait_for_project(&mut list);
        let opened = demo
            .project_mut()
            .is_some_and(|flow| flow.project().path() == Some(file.as_path()));
        if !opened {
            return give_up(&mut demo, format!("{} could not be opened", file.display()));
        }
    }

    // The change, through the editor as a view's edit will go.
    let changed = demo.project_mut().map(|flow| {
        flow.project_mut()
            .editor_mut()
            .execute(&Command::InsertBars {
                at: BarIndex::FIRST,
                count: INSERTED,
            })
            .is_ok()
    });
    if changed != Some(true) {
        return give_up(&mut demo, "the project could not be changed".to_owned());
    }

    // The timer starts at the first batch after the change and is due one interval later; the
    // copy is the worker's, and is waited for.
    let start = Instant::now();
    demo.advance(start, &mut list);
    demo.advance(start + DUE, &mut list);
    demo.wait_for_jobs(&mut list);
    if !directory.join(COPY_FILE).is_file() {
        return give_up(&mut demo, "the automatic save wrote no copy".to_owned());
    }
    println!(
        "crash: a copy of the changed project is in {}; aborting now. Start Orchestra to be \
         asked about it.",
        directory.display()
    );
    std::process::abort()
}
