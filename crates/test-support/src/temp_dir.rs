// SPDX-License-Identifier: GPL-3.0-or-later

//! A temporary folder for one test, removed when it goes out of scope (sixth codebase review,
//! P3.1).
//!
//! # Why one helper
//! About twenty test files wrote their own: `std::env::temp_dir()` joined with a name and the
//! process id. Half of them never removed the folder (a failing test left it in the system's
//! temporary directory), and a name made of the test's name and the process id only is the same
//! for two tests of one process that pass the same name (`cargo test` runs the tests of a file as
//! threads of one process). [`TempDir`] adds a counter to the name, so every folder is new, and
//! removes it in `Drop`, also when the test fails.
//!
//! # Why not the `tempfile` crate
//! It would do the same, but it is one more dependency (CLAUDE.md §10: every dependency is
//! weighed) for thirty lines; this crate already exists for test helpers.

use std::io;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// The counter that makes every folder's name new within the process.
static NEXT: AtomicU64 = AtomicU64::new(0);

/// A fresh, empty folder under the system's temporary directory, removed when dropped (see the
/// module documentation). It dereferences to its [`Path`], so it goes wherever a `&Path` does.
#[derive(Debug)]
pub struct TempDir {
    /// The folder.
    path: PathBuf,
}

impl TempDir {
    /// A new, empty folder named after `name` (letters, digits and dashes read best), the process
    /// and a counter: `orchestra-<name>-<pid>-<n>`. A folder left there by an earlier run that
    /// crashed (same process id reused) is emptied first. O(1) system calls, plus the removal of
    /// such a leftover.
    ///
    /// # Errors
    /// The operating system's, if the folder cannot be made.
    pub fn new(name: &str) -> io::Result<Self> {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("orchestra-{name}-{}-{n}", std::process::id()));
        // A leftover of a crashed run with the same process id: start empty. Its absence is the
        // normal case, so the error is not looked at.
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path)?;
        Ok(Self { path })
    }

    /// The folder. O(1).
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The path of `name` inside the folder (nothing is created). O(length of the path).
    #[must_use]
    pub fn join(&self, name: impl AsRef<Path>) -> PathBuf {
        self.path.join(name)
    }
}

impl Deref for TempDir {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.path
    }
}

impl AsRef<Path> for TempDir {
    fn as_ref(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    /// Removes the folder and everything in it. A failure (a file still open on Windows) leaves
    /// it to the system's cleaning of its temporary directory: a test must not fail for that.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_folder_is_new_and_removed_when_dropped() {
        let first = TempDir::new("temp-dir-test").unwrap();
        let second = TempDir::new("temp-dir-test").unwrap();
        assert_ne!(
            first.path(),
            second.path(),
            "the same name twice gives two folders"
        );
        std::fs::write(first.join("file"), b"x").unwrap();
        let path = first.path().to_path_buf();
        drop(first);
        assert!(!path.exists(), "removed with what it held");
        assert!(second.is_dir(), "the other one is still there");
    }
}
