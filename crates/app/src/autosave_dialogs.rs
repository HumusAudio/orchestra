// SPDX-License-Identifier: GPL-3.0-or-later

//! What the automatic save says to the user (ADR-0054 AR2, AR7; SCALETTA F2.14b2b): the notice
//! at start-up when automatic saving is **not available**, and the error of its **first
//! failure**. Both are dialog descriptions built from plain values, so the tests check every
//! reason without a disk; the demonstration ([`crate::Demo`]) decides when they are shown.
//!
//! # Why automatic saving may not be available (AR2, owner's choice C of F2.14b2b)
//! Two cases, one notice ([`Unavailable`]):
//! - the system names **no directory** for the program's state (on Linux neither
//!   `XDG_STATE_HOME` nor `HOME` is usable; on Windows no `LOCALAPPDATA`; on macOS no `HOME`):
//!   [`Unavailable::NoDirectory`];
//! - the directory is named, but **this run's session could not be started** in it (permission
//!   refused, a read-only disk, a full disk, a file where the directory should be):
//!   [`Unavailable::Unusable`], with the directory and the failure.
//!
//! In both cases the program runs without automatic saving: the notice says so once per start
//! (an information dialog with *OK*), and the Preferences' Saving section shows the same title
//! and reason with its controls disabled. The crashed sessions are not looked at then: without a
//! session of its own the program could not take a recovered copy in (owner's choice C), and
//! they wait on the disk for a start that can.
//!
//! # The reason the user can act on
//! As for the project's errors (choice 6 of F2.12a5b), the message names what the user can do
//! something about, and never the system's own text (that goes to developers, AR8):
//! - **permission** refused or a **read-only** file system: [`PERMISSION`], *Orchestra isn't
//!   allowed to write in the folder for its recovery copies*: the save's own sentence speaks of
//!   "this file or its folder", and the user never chose this one;
//! - the disk **full** or a quota exceeded: the save's `project-save-error-full`, which fits
//!   as it is;
//! - anything else: a sentence of its own, for the notice ("couldn't use the folder") and for the
//!   failure ("the recovery copy couldn't be written");
//! - a copy that could not be **encoded** or a job **stopped** by a mistake of the program: the
//!   save's `project-save-error-internal`, which asks to report it.
//!
//! Every dialog ends with the folder's path, for whoever wants to look (the same detail as the
//! errors of the question after a crash, F2.14b2a).

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use orchestra_i18n::{I18nError, Localizer};
use orchestra_io::{IoFailure, SaveError};
use orchestra_ui::{ButtonRole, DialogKind, DialogSpec};

use crate::project::CopyError;
use crate::recovery::text;

/// Why automatic saving is not available in this run (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Unavailable {
    /// The system names no directory for the recovery copies.
    NoDirectory,
    /// The recovery directory is named, but this run's session could not be started in it.
    Unusable {
        /// The recovery directory (`orchestra_io::recovery::directory`).
        directory: PathBuf,
        /// What went wrong.
        failure: IoFailure,
    },
}

impl Unavailable {
    /// The recovery directory, when the system names one.
    #[must_use]
    pub fn directory(&self) -> Option<&Path> {
        match self {
            Self::NoDirectory => None,
            Self::Unusable { directory, .. } => Some(directory),
        }
    }
}

/// Where this run keeps its recovery copies, as the program found out at start-up: the
/// Preferences' Saving section names the folder, or says why there is none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutosavePlace {
    /// The session started in this recovery directory: automatic saving works.
    Ready(PathBuf),
    /// Automatic saving is not available in this run.
    Unavailable(Unavailable),
}

/// `autosave-permission`: the reason for a permission refused in the folder of the recovery
/// copies, shared by the notice and the failure.
const PERMISSION: &str = "autosave-permission";

/// `project-save-error-full`: the disk is full (the save's own sentence fits as it is).
const FULL: &str = "project-save-error-full";

/// The reasons [`Unavailable`] can give, by catalogue key, in [`unavailable_reason`]'s numbering:
/// the Preferences format them once per language (they have no variables), the notice when it is
/// shown.
pub const UNAVAILABLE_REASONS: [&str; 4] = [
    "autosave-unavailable-none",
    PERMISSION,
    FULL,
    "autosave-unavailable-folder",
];

/// The kind of an input/output failure as the user can act on it: `Some` of the key for a
/// permission refused (a read-only file system included) or a full disk (a quota included),
/// `None` for anything else. O(1).
const fn actionable(kind: ErrorKind) -> Option<&'static str> {
    match kind {
        ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem => Some(PERMISSION),
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Some(FULL),
        _ => None,
    }
}

/// The index in [`UNAVAILABLE_REASONS`] of the reason for `reason`. O(1).
#[must_use]
pub fn unavailable_reason(reason: &Unavailable) -> usize {
    match reason {
        Unavailable::NoDirectory => 0,
        Unavailable::Unusable { failure, .. } => match actionable(failure.kind()) {
            Some(PERMISSION) => 1,
            Some(_) => 2,
            None => 3,
        },
    }
}

/// The notice at start-up when automatic saving is not available (see the module documentation):
/// an information dialog (nothing is asked) with the reason, what it means for the user's work,
/// the folder's path when there is one, and *OK* sending `ok`.
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn autosave_unavailable_dialog<M>(
    localizer: &Localizer,
    reason: &Unavailable,
    ok: M,
) -> Result<DialogSpec<M>, I18nError> {
    let key = UNAVAILABLE_REASONS
        .get(unavailable_reason(reason))
        .copied()
        .unwrap_or(UNAVAILABLE_REASONS[3]);
    let mut spec = DialogSpec::new(
        DialogKind::Information,
        text(localizer, "autosave-unavailable-title", None)?,
        text(localizer, key, None)?,
    )
    .detail(text(localizer, "autosave-unavailable-effect", None)?);
    if let Some(directory) = reason.directory() {
        spec = spec.detail(directory.display().to_string());
    }
    Ok(spec.button(
        text(localizer, "dialog-ok", None)?,
        ButtonRole::Affirmative,
        ok,
    ))
}

/// The catalogue key of the reason a copy failed (see the module documentation). O(1).
#[must_use]
pub fn failure_key(error: &CopyError) -> &'static str {
    match error {
        CopyError::Save(SaveError::Io(failure)) | CopyError::Remove(failure) => {
            actionable(failure.kind()).unwrap_or("autosave-error-write")
        }
        CopyError::Save(SaveError::Encode(_)) | CopyError::Stopped => "project-save-error-internal",
    }
}

/// The error of the automatic save's first failure (ADR-0054 AR7): *Your work couldn't be saved
/// automatically*, the reason, the reassurance that the work is not lost and that the message
/// will not come back until a copy succeeds, the session's `directory`, and *OK* sending `ok`.
///
/// # Errors
/// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
pub fn autosave_error_dialog<M>(
    localizer: &Localizer,
    error: &CopyError,
    directory: &Path,
    ok: M,
) -> Result<DialogSpec<M>, I18nError> {
    Ok(DialogSpec::new(
        DialogKind::Error,
        text(localizer, "autosave-error-title", None)?,
        text(localizer, failure_key(error), None)?,
    )
    .detail(text(localizer, "autosave-error-kept", None)?)
    .detail(directory.display().to_string())
    .button(
        text(localizer, "dialog-ok", None)?,
        ButtonRole::Affirmative,
        ok,
    ))
}

#[cfg(test)]
mod tests {
    //! The reasons chosen for each failure, and the dialogs' texts in en-US.
    use super::*;

    /// A real input/output failure: `IoFailure` is made only by `orchestra-io`, so one is
    /// provoked, a session started where a file stands instead of the recovery directory. Its
    /// kind differs between systems; the kinds themselves are checked through [`actionable`].
    fn real_failure() -> IoFailure {
        let root =
            std::env::temp_dir().join(format!("orchestra-autosave-dialogs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::write(&root, b"a file where the directory should be").unwrap();
        let failure =
            orchestra_io::recovery::Session::start(&root, std::time::SystemTime::now(), 1)
                .unwrap_err();
        let _ = std::fs::remove_file(&root);
        failure
    }

    #[test]
    fn the_kinds_give_the_reasons_the_user_can_act_on() {
        assert_eq!(actionable(ErrorKind::PermissionDenied), Some(PERMISSION));
        assert_eq!(actionable(ErrorKind::ReadOnlyFilesystem), Some(PERMISSION));
        assert_eq!(actionable(ErrorKind::StorageFull), Some(FULL));
        assert_eq!(actionable(ErrorKind::QuotaExceeded), Some(FULL));
        assert_eq!(actionable(ErrorKind::NotFound), None);
        assert_eq!(unavailable_reason(&Unavailable::NoDirectory), 0);
        assert_eq!(
            failure_key(&CopyError::Stopped),
            "project-save-error-internal"
        );
        assert_eq!(
            failure_key(&CopyError::Save(SaveError::Encode(String::new()))),
            "project-save-error-internal"
        );
    }

    #[test]
    fn the_dialogs_say_why_and_where() {
        let localizer = Localizer::new(orchestra_i18n::Locale::EnUs).unwrap();
        let none = autosave_unavailable_dialog(&localizer, &Unavailable::NoDirectory, ()).unwrap();
        assert_eq!(none.kind, DialogKind::Information);
        assert_eq!(none.title, "Automatic saving isn't available"); // i18n-ignore: test data
        assert_eq!(none.details.len(), 1, "no folder to name");
        let failure = real_failure();
        let kind = failure.kind();
        let unusable = Unavailable::Unusable {
            directory: PathBuf::from("/state/orchestra/recovery"),
            failure: failure.clone(),
        };
        let spec = autosave_unavailable_dialog(&localizer, &unusable, ()).unwrap();
        assert_eq!(spec.details.len(), 2);
        assert_eq!(
            spec.details[1],
            Path::new("/state/orchestra/recovery").display().to_string()
        );
        // A file where the directory should be is neither a permission nor a full disk.
        if actionable(kind).is_none() {
            assert_eq!(unavailable_reason(&unusable), 3);
        }
        let error = autosave_error_dialog(
            &localizer,
            &CopyError::Save(SaveError::Io(failure)),
            Path::new("/state/session"),
            (),
        )
        .unwrap();
        assert_eq!(error.kind, DialogKind::Error);
        assert_eq!(
            error.title,
            "Your work couldn't be saved automatically" // i18n-ignore: test data
        );
        assert_eq!(error.buttons.len(), 1);
    }
}
