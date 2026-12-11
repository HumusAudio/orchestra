// SPDX-License-Identifier: GPL-3.0-or-later

//! Why a file could not be read or written, said the same way for every file the application
//! opens or saves (fourth codebase review, A7).
//!
//! # One rule for the system's reasons: [`io_reason`]
//! The operating system answers with an error kind; the user can act on a few of them (the file
//! is not there, a permission is refused, the disk is full) and every other one is "could not
//! be read" or "could not be written". *Open* and *Save* (`crate::files`), the recovery of a
//! copy (`crate::recovery`), and the shortcut and theme files' import and export all made that
//! choice with their own `match`; they now ask [`io_reason`] and only pick their own words.
//!
//! # One set of texts for the shortcut and theme files: [`FileFailureTexts`]
//! The two kinds of files the Preferences import and export use the project's sentences for the
//! system's reasons (F2.12c2), and the same question before replacing a file. Those 11 texts were
//! loaded twice, once in each file's texts; they are now one value, kept by both.
//!
//! The automatic save keeps its own short list (`crate::autosave_dialogs`): it names only the
//! reasons that make it stop, in sentences of its own.

use std::io::ErrorKind;
use std::path::Path;

use orchestra_i18n::{I18nError, Localizer};
use orchestra_io::ExchangeFileError;
use orchestra_ui::{ButtonRole, DialogKind, DialogSpec};

use crate::template::{ISOLATION_MARKS, Template};
use crate::window::WindowMessage;

/// A reason the user can act on, for a failed read or write (see the module documentation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum IoReason {
    /// Reading: the file is not there.
    NotFound,
    /// Reading: the system refused the permission.
    ReadPermission,
    /// Reading: any other failure.
    Unreadable,
    /// Writing: the permission was refused, or the file system is read-only.
    WritePermission,
    /// Writing: the disk is full, or a quota is exceeded.
    DiskFull,
    /// Writing: any other failure.
    Unwritable,
}

impl IoReason {
    /// The catalogue key of the project's sentence for this reason (`project-open-error-…`,
    /// `project-save-error-…`), which every file uses. O(1).
    pub(crate) const fn key(self) -> &'static str {
        match self {
            Self::NotFound => "project-open-error-not-found",
            Self::ReadPermission => "project-open-error-permission",
            Self::Unreadable => "project-open-error-read",
            Self::WritePermission => "project-save-error-permission",
            Self::DiskFull => "project-save-error-full",
            Self::Unwritable => "project-save-error-write",
        }
    }
}

/// The reason for an input/output failure of `kind`, while reading or (`writing`) writing.
/// O(1).
pub(crate) const fn io_reason(kind: ErrorKind, writing: bool) -> IoReason {
    match (kind, writing) {
        (ErrorKind::NotFound, false) => IoReason::NotFound,
        (ErrorKind::PermissionDenied, false) => IoReason::ReadPermission,
        (_, false) => IoReason::Unreadable,
        (ErrorKind::PermissionDenied | ErrorKind::ReadOnlyFilesystem, true) => {
            IoReason::WritePermission
        }
        (ErrorKind::StorageFull | ErrorKind::QuotaExceeded, true) => IoReason::DiskFull,
        (_, true) => IoReason::Unwritable,
    }
}

/// The texts every imported or exported file shares, in one language (CLAUDE.md §7): the
/// project's sentences for the system's reasons, and the question before replacing a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileFailureTexts {
    /// `project-open-error-not-found`.
    pub not_found: String,
    /// `project-open-error-permission`.
    pub read_permission: String,
    /// `project-open-error-read`.
    pub unreadable: String,
    /// `project-open-error-too-large`.
    pub too_large: String,
    /// `project-save-error-permission`.
    pub write_permission: String,
    /// `project-save-error-full`.
    pub disk_full: String,
    /// `project-save-error-write`.
    pub unwritable: String,
    /// `project-save-error-internal`.
    pub internal: String,
    /// `project-save-error-kept`: after a failed write, the file there was left as it was.
    pub kept: String,
    /// `project-replace-title`, with `$file`.
    pub replace_title: Template,
    /// `project-replace-message`.
    pub replace_message: String,
}

impl FileFailureTexts {
    /// The texts in `localizer`'s language.
    ///
    /// # Errors
    /// The localizer's, if a message is missing (the catalogues' parity tests prevent it).
    pub fn new(localizer: &Localizer) -> Result<Self, I18nError> {
        let text = |key: &str| -> Result<String, I18nError> {
            Ok(localizer.format(key, None)?.replace(ISOLATION_MARKS, ""))
        };
        Ok(Self {
            not_found: text(IoReason::NotFound.key())?,
            read_permission: text(IoReason::ReadPermission.key())?,
            unreadable: text(IoReason::Unreadable.key())?,
            too_large: text("project-open-error-too-large")?,
            write_permission: text(IoReason::WritePermission.key())?,
            disk_full: text(IoReason::DiskFull.key())?,
            unwritable: text(IoReason::Unwritable.key())?,
            internal: text("project-save-error-internal")?,
            kept: text("project-save-error-kept")?,
            replace_title: Template::new(localizer, "project-replace-title", &["file"])?,
            replace_message: text("project-replace-message")?,
        })
    }

    /// The sentence for an input/output failure of `kind` while reading or (`writing`) writing.
    /// O(1).
    pub(crate) const fn io_message(&self, kind: ErrorKind, writing: bool) -> &String {
        match io_reason(kind, writing) {
            IoReason::NotFound => &self.not_found,
            IoReason::ReadPermission => &self.read_permission,
            IoReason::Unreadable => &self.unreadable,
            IoReason::WritePermission => &self.write_permission,
            IoReason::DiskFull => &self.disk_full,
            IoReason::Unwritable => &self.unwritable,
        }
    }

    /// The text with a value, with its number of variables (tests: each in place once).
    #[must_use]
    pub fn templates(&self) -> [(&Template, usize); 1] {
        [(&self.replace_title, 1)]
    }
}

/// The sentences of one kind of imported or exported file that its error dialog needs besides
/// the shared ones of [`FileFailureTexts`]: a file of another kind, a newer format, a damaged
/// file, and the button that closes the dialog.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ExchangeTexts<'a> {
    /// "This is not a shortcut file" / "This is not a theme file".
    pub(crate) wrong_kind: &'a str,
    /// The file was made by a newer Orchestra.
    pub(crate) newer: &'a str,
    /// The file is damaged (syntax, or a failed migration).
    pub(crate) damaged: &'a str,
    /// `dialog-ok`.
    pub(crate) ok: &'a str,
}

/// The error dialog of a shortcut or theme file at `path` (ADR-0051 SF4, ADR-0052 TF5): `title`
/// names the file, the message says why in plain words (the system's reasons in the project's
/// sentences), the path is the detail, and for a failed export (`writing`) the note that the
/// file already there was left as it was. One *OK*, which sends `closed`. Until the fifth
/// codebase review (A1) the Keyboard and Theme sections each had a copy of this function, over
/// two error types that were the same. O(1) plus the clones of the texts.
pub(crate) fn exchange_error_dialog(
    files: &FileFailureTexts,
    kind: ExchangeTexts<'_>,
    title: String,
    error: &ExchangeFileError,
    path: &Path,
    writing: bool,
    closed: WindowMessage,
) -> DialogSpec<WindowMessage> {
    let message: &str = match error {
        ExchangeFileError::Io(failure) => files.io_message(failure.kind(), writing),
        ExchangeFileError::TooLarge { .. } => &files.too_large,
        ExchangeFileError::WrongKind => kind.wrong_kind,
        ExchangeFileError::NewerFormat { .. } => kind.newer,
        ExchangeFileError::Syntax { .. } | ExchangeFileError::Migration { .. } => kind.damaged,
        ExchangeFileError::Encode(_) => &files.internal,
    };
    let mut spec = DialogSpec::new(DialogKind::Error, title, message.to_owned())
        .detail(path.display().to_string());
    if writing {
        spec = spec.detail(files.kept.clone());
    }
    spec.button(kind.ok.to_owned(), ButtonRole::Affirmative, closed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reading_and_writing_have_their_own_reasons() {
        assert_eq!(io_reason(ErrorKind::NotFound, false), IoReason::NotFound);
        assert_eq!(
            io_reason(ErrorKind::PermissionDenied, false),
            IoReason::ReadPermission
        );
        assert_eq!(io_reason(ErrorKind::Other, false), IoReason::Unreadable);
        // A missing file while writing is not "not found": the directory went away, a write
        // failure like any other.
        assert_eq!(io_reason(ErrorKind::NotFound, true), IoReason::Unwritable);
        assert_eq!(
            io_reason(ErrorKind::ReadOnlyFilesystem, true),
            IoReason::WritePermission
        );
        assert_eq!(
            io_reason(ErrorKind::QuotaExceeded, true),
            IoReason::DiskFull
        );
        assert_eq!(io_reason(ErrorKind::Other, true), IoReason::Unwritable);
    }
}
