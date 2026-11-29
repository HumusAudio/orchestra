// SPDX-License-Identifier: GPL-3.0-or-later

//! **Recovery copies** after a crash (ADR-0054 AR2–AR5, SCALETTA F2.14b1): where they live, what
//! they are, and how a crashed session is told from a running one.
//!
//! # The pieces
//! - [`directory`]: the recovery directory of this system (AR2: XDG's state directory on Linux,
//!   the local application data on Windows, Application Support on macOS), from the module
//!   `crate::platform::state_dir`.
//! - [`Session`]: this process's session directory, `recovery/<start time>-<pid>/`, and the lock
//!   held on it for the life of the process (AR5).
//! - [`write_copy`] and [`remove_copy`]: the copy (`project.orchestra`, the project file v1 of
//!   ADR-0029) and its [`Description`] (`recovery.json`, a format of its own, versioned,
//!   [`description`]), written safely, the description after the copy (AR3).
//! - [`scan`]: at start-up, the crashed sessions holding a copy ([`Found`]), most recent first;
//!   [`Found::adopt`] (*Recover*), [`Found::discard`] (*Discard*), or dropping it (*Later*).
//!
//! # What this module does not do
//! It decides nothing about **when** to save (the timer of AR4 is the application's, in
//! `orchestra-app`) nor about questions and dialogs (AR6). It never opens or validates the copy
//! itself: a recovered copy is opened like any project file, with [`crate::load`] and its full
//! validation (ADR-0029 S8).
//!
//! # Threads
//! Everything here is synchronous file work. The application runs [`write_copy`] and
//! [`remove_copy`] on its project worker thread, in order with the other jobs (ADR-0054 AR1,
//! precision AQ1); [`Session::start`], [`scan`] and the answers run at start-up and at exit.

pub mod description;
mod session;

use std::path::PathBuf;

pub use description::{Description, DescriptionError};
pub use session::{
    COPY_FILE, DESCRIPTION_FILE, Found, LOCK_FILE, Session, YOUNG, remove_copy, scan, session_name,
    write_copy,
};

/// The recovery directory on this system (AR2), or `None` when the environment names none: the
/// program then runs without automatic saving and says so (AR2). O(1).
#[must_use]
pub fn directory() -> Option<PathBuf> {
    crate::platform::state_dir::recovery_directory(
        crate::platform::config_dir::System::CURRENT,
        |name| std::env::var_os(name),
    )
}
