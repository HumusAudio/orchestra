// SPDX-License-Identifier: GPL-3.0-or-later

//! The error of the files the Preferences import and export: the shortcut files (ADR-0051) and
//! the theme files (ADR-0052) (fifth codebase review, A1).
//!
//! # Why one type
//! Both are small versioned JSON files read through `crate::versioned` and written through
//! `crate::safe_write`, so they fail for exactly the same reasons: the system's (`Io`), the size,
//! a file of another kind, the JSON syntax, a newer format, a failed migration, and the encoding
//! that never fails in practice. Until the review each had its own enum with the same seven
//! variants, its own `Display`, `source` and `From<ParseFailure>`, and the application had two
//! copies of the function that turns it into a dialog. One type, [`ExchangeFileError`], serves
//! both; only the sentence for "a file of another kind" differs, and the application picks it.
//!
//! The type is exhaustive (ADR-0034): the interface maps each variant to a translated text with
//! an exhaustive `match`, so a new variant cannot be forgotten there.

use std::fmt;

use crate::migration::MigrationError;
use crate::safe_write::IoFailure;
use crate::versioned::ParseFailure;

/// Why a shortcut file or a theme file could not be read or written (ADR-0051 SF4, ADR-0052
/// TF5). The `Display` texts are English and for developers; the interface maps each variant to
/// its own translated text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExchangeFileError {
    /// The file could not be read or written.
    Io(IoFailure),
    /// Larger than the format's limit.
    TooLarge {
        /// Its size, or what was read of it.
        bytes: u64,
    },
    /// It does not start with the key and version of the kind of file asked for
    /// (`{ "orchestra_shortcuts": <version>` or `{ "orchestra_theme": <version>`): another kind of
    /// file, or not an Orchestra file at all.
    WrongKind,
    /// It is not valid JSON at this place (1-based).
    Syntax {
        /// The line.
        line: usize,
        /// The column.
        column: usize,
    },
    /// It was written by a newer Orchestra.
    NewerFormat {
        /// The version it declares.
        found: u64,
        /// The newest version this program reads.
        supported: u32,
    },
    /// An older version whose migration failed.
    Migration {
        /// The version at which the migration stopped.
        from: u64,
        /// Why.
        reason: MigrationError,
    },
    /// The content could not be encoded (not expected: it is made of strings and numbers).
    Encode(String),
}

impl fmt::Display for ExchangeFileError {
    /// A short English description, for developers.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(failure) => write!(f, "cannot read or write {failure}"),
            Self::TooLarge { bytes } => write!(f, "the file has {bytes} bytes, more than allowed"),
            Self::WrongKind => f.write_str("not an Orchestra file of the kind asked for"),
            Self::Syntax { line, column } => {
                write!(f, "invalid JSON at line {line}, column {column}")
            }
            Self::NewerFormat { found, supported } => write!(
                f,
                "made with a newer Orchestra (format {found}; this one reads up to {supported})"
            ),
            Self::Migration { from, reason } => {
                write!(f, "cannot migrate from format {from}: {reason}")
            }
            Self::Encode(message) => write!(f, "cannot encode the file: {message}"),
        }
    }
}

impl std::error::Error for ExchangeFileError {
    /// The I/O failure or the migration's error, when there is one.
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(failure) => Some(failure),
            Self::Migration { reason, .. } => Some(reason),
            _ => None,
        }
    }
}

impl From<ParseFailure> for ExchangeFileError {
    /// The shared step that refused the bytes, as this error.
    fn from(failure: ParseFailure) -> Self {
        match failure {
            ParseFailure::TooLarge(bytes) => Self::TooLarge { bytes },
            ParseFailure::NotThisFormat => Self::WrongKind,
            ParseFailure::Newer { found, supported } => Self::NewerFormat { found, supported },
            ParseFailure::Syntax { line, column } => Self::Syntax { line, column },
            ParseFailure::Migration { from, reason } => Self::Migration { from, reason },
        }
    }
}
