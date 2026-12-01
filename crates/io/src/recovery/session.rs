// SPDX-License-Identifier: GPL-3.0-or-later

//! Sessions, their locks and the crashed sessions found at start-up (ADR-0054 AR3, AR5).
//!
//! # A session
//! Each running Orchestra owns one directory under the recovery directory, named after its start
//! time and its process ID (`20261129T101500Z-4242`: unique on this computer, and readable to a
//! person looking at the folder). In it:
//! - `session.lock`, an empty file held with an exclusive [`File::try_lock`] for the life of the
//!   process;
//! - `project.orchestra`, the copy, and `recovery.json`, its description, once an automatic save
//!   has run ([`write_copy`]).
//!
//! # How a crash is recognised (AR5)
//! The lock belongs to the open file handle, and the operating system drops it when the process
//! ends, **however it ends**: a normal exit, a crash, `kill -9`, a task manager's *End task*
//! (`flock` on Unix, `LockFileEx` on Windows; the standard library's `try_lock`, stable since
//! Rust 1.89, needs no `unsafe` and no crate). A normal exit also removes the directory
//! ([`Session::close`]). So at start-up, for every other session directory:
//! - the lock **cannot** be taken: that Orchestra is running; left alone;
//! - the lock **can** be taken: that Orchestra ended without cleaning up, it crashed. A complete
//!   copy is returned as a [`Found`] (still locked, so a second Orchestra starting at the same
//!   moment cannot offer it too); a session without a complete copy (it crashed before its first
//!   automatic save) is removed.
//!
//! # Starting at the same moment as another Orchestra (precision AQ3)
//! Creating a directory and locking the file in it are two steps, not one. Between them a second
//! Orchestra scanning the recovery directory could take the new lock for a moment, find no copy
//! and, without care, remove the directory of a process that is only starting. Two rules close
//! that window:
//! - a scan **never removes** a session without a copy whose lock file is younger than
//!   [`YOUNG`] (one minute): it releases the lock at once and leaves the directory for a later
//!   start (an automatic save never comes sooner than one minute, so a crashed session younger
//!   than that has nothing to lose);
//! - a starting session that finds its own new lock taken **tries again** a few times
//!   ([`LOCK_ATTEMPTS`] × [`LOCK_PAUSE`], at most 100 ms, a bounded wait at start-up only): the
//!   scanner holding it releases it within microseconds.
//!
//! # Removing a directory on Windows
//! Windows does not remove a directory while a file inside it is open. Every removal here closes
//! the lock's handle **first**, then removes the directory. A second Orchestra may open the lock
//! file in that instant, and the removal then fails; the directory, without a copy, is removed by
//! a later start. Nothing is lost either way.
//!
//! # Network file systems (recorded limit, AR5)
//! The recovery directories of AR2 are local by design. On a network file system whose locks do
//! not work, every session would look crashed (or never crashed).

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::description::{self, Description, DescriptionError, MAX_DESCRIPTION_BYTES};
use crate::safe_write::IoFailure;
use crate::versioned::ReadFailure;
use crate::{SaveError, to_bytes};

/// The lock file's name in a session directory.
pub const LOCK_FILE: &str = "session.lock";

/// The recovery copy's name in a session directory: the project file v1 of ADR-0029.
pub const COPY_FILE: &str = "project.orchestra";

/// The description's name in a session directory.
pub const DESCRIPTION_FILE: &str = "recovery.json";

/// How young a lock file is when a scan leaves its session alone even if the lock could be taken
/// and there is no copy (see "Starting at the same moment" in the module documentation): one
/// minute, the shortest interval of the automatic save (ADR-0054 AR4).
pub const YOUNG: Duration = Duration::from_secs(60);

/// How many times a starting session tries to lock its own new lock file.
const LOCK_ATTEMPTS: u32 = 20;

/// The pause between two attempts: 20 × 5 ms = 100 ms at most, once, at start-up.
const LOCK_PAUSE: Duration = Duration::from_millis(5);

/// How many names a session tries when its first choice exists already (two processes with the
/// same process ID in the same second cannot both be running; the suffix only covers a leftover
/// whose ID the system gave back to us).
const NAME_ATTEMPTS: u32 = 16;

/// The session of this process: its directory and the lock held on it (see the module
/// documentation).
#[derive(Debug)]
pub struct Session {
    /// The session's directory.
    directory: PathBuf,
    /// The open lock file, locked. Dropping it releases the lock.
    lock: File,
}

impl Session {
    /// Starts this process's session under `root` (created if needed): a new directory named
    /// after `now` and `process_id`, its lock file created and locked.
    ///
    /// O(1) system calls, plus at most 100 ms of waiting if a scan of another Orchestra holds the
    /// new lock for a moment (see the module documentation).
    ///
    /// # Errors
    /// The operating system's error on the path it concerns: the directory could not be made, or
    /// the lock could not be created or taken. The program then runs without automatic saving.
    pub fn start(root: &Path, now: SystemTime, process_id: u32) -> Result<Self, IoFailure> {
        fs::create_dir_all(root).map_err(|e| IoFailure::new(&e, root))?;
        let base = session_name(now, process_id);
        let mut attempt = 0;
        let directory = loop {
            let name = if attempt == 0 {
                base.clone()
            } else {
                format!("{base}-{attempt}")
            };
            let directory = root.join(name);
            match fs::create_dir(&directory) {
                Ok(()) => break directory,
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists && attempt < NAME_ATTEMPTS => {
                    attempt += 1;
                }
                Err(e) => return Err(IoFailure::new(&e, &directory)),
            }
        };
        let lock_path = directory.join(LOCK_FILE);
        let lock = open_lock(&lock_path).map_err(|e| IoFailure::new(&e, &lock_path))?;
        let mut tries = 0;
        loop {
            match lock.try_lock() {
                Ok(()) => break,
                Err(TryLockError::WouldBlock) if tries + 1 < LOCK_ATTEMPTS => {
                    tries += 1;
                    std::thread::sleep(LOCK_PAUSE);
                }
                Err(TryLockError::WouldBlock) => {
                    let _ = fs::remove_dir_all(&directory);
                    return Err(IoFailure::of_kind(io::ErrorKind::WouldBlock, &lock_path));
                }
                Err(TryLockError::Error(e)) => {
                    let _ = fs::remove_dir_all(&directory);
                    return Err(IoFailure::new(&e, &lock_path));
                }
            }
        }
        Ok(Self { directory, lock })
    }

    /// The session's directory: where [`write_copy`] and [`remove_copy`] work.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// Ends the session normally: the lock is released and the directory removed with what it
    /// holds (AR5: a normal exit leaves nothing to recover).
    ///
    /// # Errors
    /// The operating system's error if the directory could not be removed (it is then removed
    /// by a later start, as a crashed session without a copy, or offered if it holds one).
    pub fn close(self) -> Result<(), IoFailure> {
        let Self { directory, lock } = self;
        // The handle first: Windows does not remove a directory holding an open file.
        drop(lock);
        fs::remove_dir_all(&directory).map_err(|e| IoFailure::new(&e, &directory))
    }
}

/// A crashed session with a recovery copy, found by [`scan`] and still locked by this process
/// until it is answered (AR5, AR6): [`Found::discard`], [`Found::adopt`], or dropped (*Later*:
/// the lock is released and the copy stays for the next start).
#[derive(Debug)]
pub struct Found {
    /// The crashed session's directory.
    directory: PathBuf,
    /// Its lock, taken by this process.
    lock: File,
    /// Its description, or why it could not be read (the copy is then offered as one that cannot
    /// be read, AR6).
    description: Result<Description, DescriptionError>,
}

impl Found {
    /// The crashed session's directory.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// The recovery copy's path, to be opened like any project file.
    #[must_use]
    pub fn copy_path(&self) -> PathBuf {
        self.directory.join(COPY_FILE)
    }

    /// The copy's description, or why it could not be read.
    #[must_use]
    pub const fn description(&self) -> &Result<Description, DescriptionError> {
        &self.description
    }

    /// *Discard*: the crashed session is removed with its copy (AR6). The lock is released first
    /// (see the module documentation on Windows).
    ///
    /// # Errors
    /// The operating system's error if the directory could not be removed.
    pub fn discard(self) -> Result<(), IoFailure> {
        let Self {
            directory, lock, ..
        } = self;
        drop(lock);
        fs::remove_dir_all(&directory).map_err(|e| IoFailure::new(&e, &directory))
    }

    /// *Recover*, the files' part: the copy and its description move into `session` (AR6: "moved
    /// under the new session", so a second crash before saving loses nothing), the copy first so
    /// that a description always names a complete copy; then the crashed session is removed.
    /// The copy's new path is `session.directory()` joined with [`COPY_FILE`].
    ///
    /// Both are renames inside the recovery directory, so they are atomic and cost O(1) whatever
    /// the copy's size.
    ///
    /// # Errors
    /// The operating system's error. A failed rename leaves the files where they were, still
    /// offered at the next start. A failed removal of the emptied directory is harmless: a later
    /// start removes it as a session without a copy.
    pub fn adopt(self, session: &Session) -> Result<(), IoFailure> {
        for name in [COPY_FILE, DESCRIPTION_FILE] {
            let from = self.directory.join(name);
            let to = session.directory.join(name);
            fs::rename(&from, &to).map_err(|e| IoFailure::new(&e, &from))?;
        }
        let Self {
            directory, lock, ..
        } = self;
        drop(lock);
        fs::remove_dir_all(&directory).map_err(|e| IoFailure::new(&e, &directory))
    }
}

/// Looks at every session directory under `root` except `own` (this process's), as AR5 says:
/// running sessions are left alone, crashed ones without a complete copy are removed (unless
/// younger than [`YOUNG`] at `now`), and crashed ones with a copy are returned, **most recent
/// copy first** (by `copied_at`; copies whose description cannot be read come last, in the
/// directory's order).
///
/// Entries that are not directories, and names starting with a dot, are ignored: they are not
/// sessions. A `root` that does not exist yet holds no session.
///
/// # Complexity
/// O(sessions) directory reads and lock attempts, plus one description read (at most
/// [`MAX_DESCRIPTION_BYTES`]) per crashed session; once, at start-up.
#[must_use]
pub fn scan(root: &Path, own: Option<&Path>, now: SystemTime) -> Vec<Found> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let directory = entry.path();
        let hidden = entry.file_name().to_string_lossy().starts_with('.');
        let is_dir = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if hidden || !is_dir || own == Some(directory.as_path()) {
            continue;
        }
        if let Some(crashed) = examine(directory, now) {
            found.push(crashed);
        }
    }
    // Most recent first; the unreadable ones, which have no time, last (a stable sort keeps
    // their order among themselves).
    found.sort_by_key(|f| {
        std::cmp::Reverse(
            f.description
                .as_ref()
                .map_or(0, |d| d.copied_at.saturating_add(1)),
        )
    });
    found
}

/// One session directory: `Some` for a crashed session with a copy, `None` otherwise (running,
/// young, or removed now for having no copy). See [`scan`].
fn examine(directory: PathBuf, now: SystemTime) -> Option<Found> {
    let lock_path = directory.join(LOCK_FILE);
    // A directory without a lock file is opened with one created: it is either a leftover of a
    // crash between the two steps of `Session::start` (young: left alone below) or not a
    // session at all (then treated as one without a copy).
    let lock = open_lock(&lock_path).ok()?;
    match lock.try_lock() {
        Ok(()) => {}
        // A running Orchestra holds it, or the lock could not be asked: left alone either way.
        Err(_) => return None,
    }
    let complete = directory.join(COPY_FILE).is_file();
    let description = match read_description(&directory.join(DESCRIPTION_FILE)) {
        Ok(Some(description)) => Ok(description),
        // No description: no complete copy (the description is written after the copy, AR3).
        Ok(None) => return remove_unless_young(&directory, lock, &lock_path, now),
        Err(error) => Err(error),
    };
    if !complete {
        // A description without its copy: not something to offer (the copy is removed after the
        // description, so this is a damage from outside); removed like a session without a copy.
        return remove_unless_young(&directory, lock, &lock_path, now);
    }
    Some(Found {
        directory,
        lock,
        description,
    })
}

/// A crashed session without a copy: removed, unless its lock file is younger than [`YOUNG`]
/// (a process may be starting right now; see the module documentation). Always `None`.
fn remove_unless_young(
    directory: &Path,
    lock: File,
    lock_path: &Path,
    now: SystemTime,
) -> Option<Found> {
    let young = fs::metadata(lock_path)
        .and_then(|m| m.modified())
        .is_ok_and(|modified| now.duration_since(modified).unwrap_or(Duration::ZERO) < YOUNG);
    drop(lock);
    if !young {
        let _ = fs::remove_dir_all(directory);
    }
    None
}

/// The description at `path`: `Ok(None)` when there is none, the error when it cannot be read or
/// is damaged. Reads at most one byte more than [`MAX_DESCRIPTION_BYTES`].
fn read_description(path: &Path) -> Result<Option<Description>, DescriptionError> {
    let bytes = match crate::versioned::read_bounded(path, MAX_DESCRIPTION_BYTES) {
        Ok(bytes) => bytes,
        Err(ReadFailure::Io(e)) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        // Present but unreadable (permissions): offered as a copy that cannot be read.
        Err(ReadFailure::Io(_)) => return Err(DescriptionError::NotDescription),
        Err(ReadFailure::TooLarge(bytes)) => return Err(DescriptionError::TooLarge { bytes }),
    };
    description::from_bytes(&bytes).map(Some)
}

/// Writes the recovery copy of `document` into the session directory `directory`, then its
/// `description` (AR3: the description after the copy, both with the safe write of ADR-0029 S13,
/// so a crash in the middle leaves the previous copy and description intact, and a description
/// always names a complete copy). Run on the worker thread.
///
/// # Complexity
/// O(size of the document) to encode it, plus the two writes: for the heavy reference score about
/// the time of a manual save (168 ms natively), on the worker thread.
///
/// # Errors
/// [`SaveError`]: the copy or the description could not be encoded or written. The session
/// directory is **not** created again if it is gone: a directory without its lock would look
/// crashed to another Orchestra while this one runs.
pub fn write_copy(
    directory: &Path,
    document: &orchestra_core_model::Document,
    description: &Description,
) -> Result<(), SaveError> {
    let copy = to_bytes(document)?;
    crate::safe_write::write(&directory.join(COPY_FILE), &copy).map_err(SaveError::Io)?;
    let text = description::to_bytes(description)?;
    crate::safe_write::write(&directory.join(DESCRIPTION_FILE), &text).map_err(SaveError::Io)
}

/// Removes the recovery copy from the session directory `directory` (AR4: after a manual save,
/// or when another project replaces this one): the description first, then the copy, so that no scan ever
/// sees a description without its copy. Files already gone are not an error. Run
/// on the worker thread, after any copy still being written (the worker keeps the order).
///
/// # Errors
/// The operating system's error on the file it concerns.
pub fn remove_copy(directory: &Path) -> Result<(), IoFailure> {
    for name in [DESCRIPTION_FILE, COPY_FILE] {
        let path = directory.join(name);
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(IoFailure::new(&e, &path)),
        }
    }
    Ok(())
}

/// Opens (creating it if needed) the lock file at `path`, for writing: `LockFileEx` on Windows
/// needs a handle with read or write access, and `flock` accepts any. Never truncates: the file
/// stays empty anyway.
fn open_lock(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
}

/// The name of a session started at `now` by the process `process_id`:
/// `YYYYMMDDTHHMMSSZ-<pid>`, in UTC (ISO 8601's basic format, which sorts like the time and has
/// no character a file system refuses). A time before the epoch counts as the epoch. O(1).
#[must_use]
pub fn session_name(now: SystemTime, process_id: u32) -> String {
    let seconds = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    let (year, month, day) = civil_from_days(seconds / 86_400);
    let in_day = seconds % 86_400;
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z-{process_id}",
        in_day / 3600,
        in_day % 3600 / 60,
        in_day % 60
    )
}

/// The proleptic Gregorian date (year, month 1–12, day 1–31) of `days` days after 1970-01-01.
///
/// # Why our own
/// The standard library has no calendar, and a crate (`time`, `chrono`, `jiff`) would be a
/// dependency for one folder name. This is Howard Hinnant's `civil_from_days` (the public-domain
/// algorithm of "chrono-Compatible Low-Level Date Algorithms"), restricted to days after the
/// epoch, so every intermediate value is a non-negative `u64`: eras of 400 years (146 097 days),
/// the day of the era, the year of the era, the day of the year counted from 1 March (so the leap
/// day is last), then the month. O(1), checked against known dates in the tests.
const fn civil_from_days(days: u64) -> (u64, u64, u64) {
    // Shift the epoch to 0000-03-01, the start of an era: 719 468 days before 1970-01-01.
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11], March = 0
    let day = doy - (153 * mp + 2) / 5 + 1; // [1, 31]
    let month = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    // January and February belong to the next year in the March-based count.
    let march_year = yoe + era * 400;
    let year = if month <= 2 {
        march_year + 1
    } else {
        march_year
    };
    (year, month, day)
}

#[cfg(test)]
mod tests {
    //! The calendar and the session's name; the sessions themselves are tested on real files in
    //! `tests/recovery_cases.rs`.

    use super::*;

    /// Known dates, leap days and the turn of the centuries included.
    #[test]
    fn civil_dates() {
        for (days, date) in [
            (0, (1970, 1, 1)),
            (59, (1970, 3, 1)),
            (10_957, (2000, 1, 1)),
            (11_016, (2000, 2, 29)),
            (11_017, (2000, 3, 1)),
            (20_513, (2026, 3, 1)),
            (20_786, (2026, 11, 29)),
            (47_540, (2100, 2, 28)),
            (47_541, (2100, 3, 1)),
        ] {
            assert_eq!(civil_from_days(days), date, "{days}");
        }
    }

    /// The name: UTC date and time in the basic ISO 8601 format, then the process.
    #[test]
    fn names() {
        let at = SystemTime::UNIX_EPOCH + Duration::from_mins(20_786 * 1440 + 10 * 60 + 15);
        assert_eq!(session_name(at, 4242), "20261129T101500Z-4242");
        let before = SystemTime::UNIX_EPOCH - Duration::from_secs(5);
        assert_eq!(session_name(before, 1), "19700101T000000Z-1");
    }
}
