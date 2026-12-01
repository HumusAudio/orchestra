// SPDX-License-Identifier: GPL-3.0-or-later

//! The **recovery description**, `recovery.json` (ADR-0054 AR3): a small versioned file beside
//! each recovery copy that says what the copy is.
//!
//! # The file
//! UTF-8 JSON, two-space indentation, a final newline, its first field the format's version
//! (ADR-0010 §1, so that `crate::migration::leading_version` finds it before anything is parsed):
//!
//! ```json
//! {
//!   "orchestra_recovery": 1,
//!   "original": "/home/u/Scores/Song.orchestra",
//!   "name": "Song",
//!   "copied_at": 1764412345,
//!   "written_by": "Orchestra 0.0.0"
//! }
//! ```
//!
//! - `original`: the project's file when the copy was made, or `null` for a project never saved.
//! - `name`: the project's name as the interface shows it, or `null` (*Untitled*).
//! - `copied_at`: when the copy was made, in whole **seconds since the Unix epoch, UTC**: a plain
//!   integer, the same on every system, with no time zone to get wrong (the interface shows an
//!   age, "5 minutes ago", computed from it; owner's choice of F2.14b).
//! - `written_by`: the program's name and version, for information only, as in the project file
//!   (ADR-0029 S5).
//!
//! # Paths that are not UTF-8
//! JSON strings are Unicode. A path that is not valid Unicode (possible on Unix, where a file name
//! is any bytes) cannot be written as it is; rather than invent an escaping of our own, such a
//! path is **not recorded**: [`Description::new`] keeps `original` as `None`, and a recovered
//! project then comes back as *Untitled*, its content intact, to be saved under a name of the
//! user's choice. A recorded limit (ADR-0054 precision AQ5): file names that are not Unicode are
//! rare on the desktop, and nothing of the work is lost.
//!
//! # Strict reading
//! Unlike the settings file, a description is never written by a person: anything unexpected
//! means the file is damaged, and the copy is offered as "cannot be read" (AR6) rather than
//! guessed at. An unknown field, a missing one, a wrong type, a version newer than this program's
//! are all errors ([`DescriptionError`]); an older version would go through the migration chain
//! (empty today: version 1 is the first), with the engine every format shares.
//!
//! # Cost
//! A description is about 200 bytes: reading and writing are O(size), done once per automatic
//! save on the worker thread and once per crashed session at start-up.

use std::fmt;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

use crate::SaveError;
use crate::migration::{Migration, MigrationError};
use crate::versioned::{Format, ParseFailure};

/// The version of the description this program writes, and the newest it reads.
pub const FORMAT_VERSION: u32 = 1;

/// The largest description read: 64 KiB. A real one is about 200 bytes (a long path included);
/// the limit, checked before reading, bounds the work spent on a damaged file at start-up.
pub const MAX_DESCRIPTION_BYTES: u64 = 64 << 10;

/// The key of the version.
const KEY: &str = "orchestra_recovery";

/// The format's constants, for the steps every small versioned file shares
/// (`crate::versioned::parse`).
const FORMAT: Format = Format {
    key: KEY,
    key_quoted: b"\"orchestra_recovery\"",
    version: FORMAT_VERSION,
    max_bytes: MAX_DESCRIPTION_BYTES,
    migrations: &MIGRATIONS,
};

/// The migrations: `MIGRATIONS[k]` migrates version `k + 1` to `k + 2`. Empty while version 1 is
/// the only one; its length is always `FORMAT_VERSION - 1` (checked by a unit test).
const MIGRATIONS: [Migration; 0] = [];

/// What wrote the description (informational only), as the project file writes it.
const WRITTEN_BY: &str = concat!("Orchestra ", env!("CARGO_PKG_VERSION"));

/// What a recovery copy is (see the module documentation).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    /// The project's file when the copy was made; `None` for a project never saved (or one whose
    /// path is not Unicode, see the module documentation).
    pub original: Option<PathBuf>,
    /// The project's name as the interface shows it; `None` for *Untitled*.
    pub name: Option<String>,
    /// When the copy was made, in seconds since the Unix epoch (UTC).
    pub copied_at: u64,
    /// The program that wrote it, for information.
    pub written_by: String,
}

impl Description {
    /// The description of a copy made now by this program: of the project at `original` (if it
    /// was ever saved) named `name`, at `copied_at` seconds since the epoch. A path that is not
    /// Unicode is not recorded (see the module documentation). O(path length).
    #[must_use]
    pub fn new(original: Option<&Path>, name: Option<String>, copied_at: u64) -> Self {
        Self {
            original: original
                .filter(|path| path.to_str().is_some())
                .map(Path::to_path_buf),
            name,
            copied_at,
            written_by: WRITTEN_BY.to_owned(),
        }
    }
}

/// Why a description could not be read: the copy is then offered as one that cannot be read
/// (AR6). Typed, so that the interface can say it in the user's language and the tests can match
/// it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DescriptionError {
    /// Larger than [`MAX_DESCRIPTION_BYTES`].
    TooLarge {
        /// Its size.
        bytes: u64,
    },
    /// It does not begin with `{ "orchestra_recovery": <version>`.
    NotDescription,
    /// It is not valid JSON.
    Syntax {
        /// The line of the error, from 1.
        line: usize,
        /// The column of the error, from 1.
        column: usize,
    },
    /// Written by a newer Orchestra.
    NewerFormat {
        /// The file's version.
        found: u64,
        /// The newest this program reads.
        supported: u32,
    },
    /// An older version whose migration failed.
    Migration {
        /// The version at which the migration stopped.
        from: u64,
        /// Why.
        reason: MigrationError,
    },
    /// A field this version does not know.
    UnknownField(String),
    /// A field every description has is missing.
    MissingField(&'static str),
    /// A field has a value of the wrong type (or an empty name or path).
    WrongType(&'static str),
}

impl fmt::Display for DescriptionError {
    /// A short English description, for developers (the interface maps the variants to Fluent
    /// keys).
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLarge { bytes } => {
                write!(f, "the recovery description has {bytes} bytes, too many")
            }
            Self::NotDescription => f.write_str("not an Orchestra recovery description"),
            Self::Syntax { line, column } => {
                write!(f, "invalid JSON at line {line}, column {column}")
            }
            Self::NewerFormat { found, supported } => write!(
                f,
                "written by a newer Orchestra (version {found}; this one reads up to {supported})"
            ),
            Self::Migration { from, reason } => {
                write!(f, "cannot migrate from version {from}: {reason}")
            }
            Self::UnknownField(name) => write!(f, "unknown field `{name}`"),
            Self::MissingField(name) => write!(f, "the field `{name}` is missing"),
            Self::WrongType(name) => write!(f, "the field `{name}` has the wrong type"),
        }
    }
}

impl std::error::Error for DescriptionError {}

/// The file in its written order (`serde` keeps the declared order; a `Value` object would sort
/// the keys and put the version after `copied_at`).
#[derive(Serialize)]
struct File<'a> {
    /// The version, first.
    orchestra_recovery: u32,
    /// The original file, or `null`.
    original: Option<&'a str>,
    /// The name, or `null`.
    name: Option<&'a str>,
    /// Seconds since the epoch.
    copied_at: u64,
    /// The program.
    written_by: &'a str,
}

/// The description encoded as the file holds it (see the module documentation). O(size).
///
/// # Errors
/// [`SaveError::Encode`] if `serde_json` fails (not expected: the values are plain strings and a
/// number) or if `original` is not Unicode (only possible for a description built by hand, not
/// through [`Description::new`]).
pub fn to_bytes(description: &Description) -> Result<Vec<u8>, SaveError> {
    let original = match description.original.as_deref() {
        Some(path) => Some(
            path.to_str()
                .ok_or_else(|| SaveError::Encode("the original path is not Unicode".to_owned()))?,
        ),
        None => None,
    };
    let file = File {
        orchestra_recovery: FORMAT_VERSION,
        original,
        name: description.name.as_deref(),
        copied_at: description.copied_at,
        written_by: &description.written_by,
    };
    let mut bytes =
        serde_json::to_vec_pretty(&file).map_err(|e| SaveError::Encode(e.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

impl From<ParseFailure> for DescriptionError {
    /// The shared step that refused the bytes, as this file's error.
    fn from(failure: ParseFailure) -> Self {
        match failure {
            ParseFailure::TooLarge(bytes) => Self::TooLarge { bytes },
            ParseFailure::NotThisFormat => Self::NotDescription,
            ParseFailure::Newer { found, supported } => Self::NewerFormat { found, supported },
            ParseFailure::Syntax { line, column } => Self::Syntax { line, column },
            ParseFailure::Migration { from, reason } => Self::Migration { from, reason },
        }
    }
}

/// Reads a description from the bytes of its file, strictly (see the module documentation).
/// O(size of the bytes).
///
/// # Errors
/// [`DescriptionError`]: the bytes are not a description this program reads.
pub fn from_bytes(bytes: &[u8]) -> Result<Description, DescriptionError> {
    let tree = crate::versioned::parse(bytes, &FORMAT).map_err(DescriptionError::from)?;
    read(&tree)
}

/// The description in `tree` (of the current version). Every field is required; `original` and
/// `name` may be `null` but never empty. O(fields).
fn read(tree: &Value) -> Result<Description, DescriptionError> {
    let map = tree
        .as_object()
        .ok_or(DescriptionError::WrongType("(file)"))?;
    // Every key must be one of ours: a field we do not know is a damaged (or foreign) file.
    if let Some(unknown) = map.keys().find(|key| {
        !matches!(
            key.as_str(),
            KEY | "original" | "name" | "copied_at" | "written_by"
        )
    }) {
        return Err(DescriptionError::UnknownField(unknown.clone()));
    }
    let field = |name: &'static str| map.get(name).ok_or(DescriptionError::MissingField(name));
    let optional_text = |name: &'static str| -> Result<Option<String>, DescriptionError> {
        match field(name)? {
            Value::Null => Ok(None),
            Value::String(text) if !text.is_empty() => Ok(Some(text.clone())),
            _ => Err(DescriptionError::WrongType(name)),
        }
    };
    let original = optional_text("original")?.map(PathBuf::from);
    let name = optional_text("name")?;
    let copied_at = field("copied_at")?
        .as_u64()
        .ok_or(DescriptionError::WrongType("copied_at"))?;
    let written_by = field("written_by")?
        .as_str()
        .ok_or(DescriptionError::WrongType("written_by"))?
        .to_owned();
    Ok(Description {
        original,
        name,
        copied_at,
        written_by,
    })
}

#[cfg(test)]
mod tests {
    //! The chain's length, the round trip, and each kind of damage.

    use super::*;

    /// The chain covers every version step up to the current one.
    #[test]
    fn the_chain_covers_every_step() {
        assert_eq!(
            u64::try_from(MIGRATIONS.len()).ok(),
            u64::from(FORMAT_VERSION).checked_sub(1)
        );
    }

    /// Written then read: the same description, for a saved project and an untitled one.
    #[test]
    fn round_trip() {
        let saved = Description::new(
            Some(Path::new("/home/u/Song.orchestra")),
            Some("Song".to_owned()),
            1_764_412_345,
        );
        let untitled = Description::new(None, None, 0);
        for description in [saved, untitled] {
            let bytes = to_bytes(&description).unwrap();
            assert_eq!(from_bytes(&bytes), Ok(description));
        }
    }

    /// A path that is not Unicode is not recorded (Unix only: Windows paths are UTF-16, and
    /// every `OsStr` built from bytes there is Unicode).
    #[cfg(unix)]
    #[test]
    fn a_path_that_is_not_unicode_is_not_recorded() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let path = Path::new(OsStr::from_bytes(b"/home/u/caf\xE9.orchestra"));
        let description = Description::new(Some(path), Some("café".to_owned()), 1);
        assert_eq!(description.original, None);
        assert!(to_bytes(&description).is_ok());
    }

    /// Each kind of damage gives its own error, and none panics.
    #[test]
    fn damaged_descriptions() {
        let cases: [(&[u8], DescriptionError); 8] = [
            (b"", DescriptionError::NotDescription),
            (
                br#"{"name": null, "orchestra_recovery": 1}"#,
                DescriptionError::NotDescription,
            ),
            (
                br#"{"orchestra_recovery": 2}"#,
                DescriptionError::NewerFormat {
                    found: 2,
                    supported: 1,
                },
            ),
            (
                br#"{"orchestra_recovery": 1, "original": null"#,
                DescriptionError::Syntax {
                    line: 1,
                    column: 42,
                },
            ),
            (
                br#"{"orchestra_recovery": 1, "original": null, "name": null, "copied_at": 1}"#,
                DescriptionError::MissingField("written_by"),
            ),
            (
                br#"{"orchestra_recovery": 1, "original": "", "name": null, "copied_at": 1, "written_by": "x"}"#,
                DescriptionError::WrongType("original"),
            ),
            (
                br#"{"orchestra_recovery": 1, "original": null, "name": null, "copied_at": -1, "written_by": "x"}"#,
                DescriptionError::WrongType("copied_at"),
            ),
            (
                br#"{"orchestra_recovery": 1, "original": null, "name": null, "copied_at": 1, "written_by": "x", "undo": []}"#,
                DescriptionError::UnknownField("undo".to_owned()),
            ),
        ];
        for (bytes, expected) in cases {
            assert_eq!(
                from_bytes(bytes),
                Err(expected),
                "{}",
                String::from_utf8_lossy(bytes)
            );
        }
        let huge = vec![b' '; usize::try_from(MAX_DESCRIPTION_BYTES).unwrap() + 1];
        assert!(matches!(
            from_bytes(&huge),
            Err(DescriptionError::TooLarge { .. })
        ));
    }

    /// Every truncation of a valid description is an error, never a panic.
    #[test]
    fn truncations_never_panic() {
        let bytes = to_bytes(&Description::new(
            Some(Path::new("/s/Song.orchestra")),
            Some("Song".to_owned()),
            42,
        ))
        .unwrap();
        for len in 0..bytes.len().saturating_sub(1) {
            // The last byte is the final newline: without it the file is still complete.
            assert!(from_bytes(&bytes[..len]).is_err(), "{len}");
        }
    }
}
