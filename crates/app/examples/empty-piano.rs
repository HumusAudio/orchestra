// SPDX-License-Identifier: GPL-3.0-or-later

//! # `empty-piano` — a project to write into, for the check by hand of note input (F2.22a2a)
//!
//! ```text
//! cargo run -p orchestra-app --example empty-piano                  # writes Piano.orchestra
//! cargo run -p orchestra-app --example empty-piano -- Prova.orchestra
//! cargo run -p orchestra-app                                        # then: File → Open…
//! ```
//!
//! ## What it does
//! It writes, with the program's own project format (`orchestra_io::save`), a score of
//! sixteen empty bars for a piano (treble and bass staves, 4/4, C major): the empty piano of
//! `orchestra-test-scores`, the same score note input's tests write into. Open it, click a bar,
//! press N and type.
//!
//! ## Why an example
//! *New* makes a score without instruments, and adding instruments comes with F2.22e: until then a
//! score to write into must come from somewhere (owner's choice A of F2.22a2). An example is built
//! only by developers and leaves no trace in the program, as `crash` (ADR-0054 AQ7). It refuses to
//! write over a file that exists.

#![expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a developer's tool: it says what it did on the terminal"
)]

use std::path::PathBuf;
use std::process::ExitCode;

use orchestra_app::with_project_extension;

/// How many bars the score has: enough for a few lines of music on the first page.
const BARS: u32 = 16;

/// Writes the project at the path given (or `Piano.orchestra` in the current directory).
fn main() -> ExitCode {
    let path = with_project_extension(
        std::env::args_os()
            .nth(1)
            .map_or_else(|| PathBuf::from("Piano"), PathBuf::from),
    );
    if path.exists() {
        eprintln!(
            "empty-piano: {} exists already; give another name",
            path.display()
        );
        return ExitCode::FAILURE;
    }
    let document = orchestra_test_scores::empty_piano(BARS);
    match orchestra_io::save(&document, &path) {
        Ok(()) => {
            println!("empty-piano: wrote {}", path.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("empty-piano: cannot write {}: {error}", path.display());
            ExitCode::FAILURE
        }
    }
}
