// SPDX-License-Identifier: GPL-3.0-or-later

//! What every versioned file of the crate does the same way before reading its own fields
//! (fourth codebase review, A5): reading the file with a size limit, and recognising a small JSON
//! file by the version it declares first.
//!
//! # Reading with a limit: [`read_bounded`]
//! The project file, the settings, the shortcut and theme files and the recovery description all
//! open the file once, check its size on the open handle, and read at most one byte more than
//! their limit: a huge file chosen by mistake costs no more than the limit, and a file that grows
//! between the check and the read is still caught. Until the review each kept its own copy of
//! those lines; each now maps [`ReadFailure`] to its own public error (ADR-0034: the public error
//! types stay those of each file, exhaustive).
//!
//! # The small JSON formats: [`parse`]
//! The shortcut file, the theme file and the recovery description share the steps before their
//! own fields: the size, the leading version (`{ "orchestra_…": n`, through
//! `crate::migration::leading_version`), a version newer than this program, the byte order mark,
//! the JSON syntax, and the migration chain for an older version. A [`Format`] names a file's
//! constants; [`ParseFailure`] says which step refused the bytes, and each file turns it into its
//! own error. The project file (typed reading, ADR-0029) and the settings file (lenient, ADR-0050
//! DG6) read differently after the version and keep their own steps; they share
//! [`read_bounded`].
//!
//! # Cost
//! O(size of the file), bounded by the limit; one allocation for the bytes (sized from the
//! handle's length) and the JSON tree.

use std::fs;
use std::io;
use std::path::Path;

use serde_json::Value;

use crate::migration::{BOM, Migration, MigrationError, leading_version};

/// Why [`read_bounded`] gave no bytes.
#[derive(Debug)]
pub(crate) enum ReadFailure {
    /// The operating system's error (opening, asking the size, or reading).
    Io(io::Error),
    /// The file is larger than the limit: its size, or what was read of it when it grew after
    /// the check.
    TooLarge(u64),
}

/// The bytes of the file at `path`, at most `max_bytes` of them: opened once, its size checked
/// on the open handle before reading, the read itself capped at one byte more than the limit (so
/// a file that grew after the check ends as [`ReadFailure::TooLarge`] too). O(size, bounded).
///
/// # Errors
/// [`ReadFailure`]: the file cannot be opened or read, or it is larger than `max_bytes`.
pub(crate) fn read_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, ReadFailure> {
    use std::io::Read as _;
    let file = fs::File::open(path).map_err(ReadFailure::Io)?;
    let size = file.metadata().map_err(ReadFailure::Io)?.len();
    if size > max_bytes {
        return Err(ReadFailure::TooLarge(size));
    }
    // The size sizes the buffer (one allocation for a file that does not change). Every limit of
    // the crate is at most 1 GiB, which fits a `usize` on 32- and 64-bit platforms, so the
    // fallback (no reservation) is never taken.
    let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(ReadFailure::Io)?;
    let read = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if read > max_bytes {
        return Err(ReadFailure::TooLarge(read));
    }
    Ok(bytes)
}

/// The constants of one small versioned JSON format, as [`parse`] needs them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Format {
    /// The key of the version (`"orchestra_shortcuts"`), written by each migration step.
    pub(crate) key: &'static str,
    /// The same key in quotes, as the version scanner looks for it.
    pub(crate) key_quoted: &'static [u8],
    /// The version this program writes, and the newest it reads.
    pub(crate) version: u32,
    /// The largest file read, bytes.
    pub(crate) max_bytes: u64,
    /// The migration chain: `migrations[k]` migrates version `k + 1` to `k + 2`.
    pub(crate) migrations: &'static [Migration],
}

/// Which step of [`parse`] refused the bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ParseFailure {
    /// Larger than the format's limit: the number of bytes.
    TooLarge(u64),
    /// The bytes do not begin with the format's key and a version: not a file of this format.
    NotThisFormat,
    /// Written by a newer program.
    Newer {
        /// The version the file declares.
        found: u64,
        /// The newest version this program reads.
        supported: u32,
    },
    /// Not valid JSON, at this line and column (from 1).
    Syntax {
        /// The line.
        line: usize,
        /// The column.
        column: usize,
    },
    /// An older version whose migration failed.
    Migration {
        /// The version at which the migration stopped.
        from: u64,
        /// Why.
        reason: MigrationError,
    },
}

/// The JSON tree of a file of `format`, of the current version (migrated when it was older).
/// O(size of the bytes), plus the migrations.
///
/// # Errors
/// [`ParseFailure`]: the step that refused the bytes.
pub(crate) fn parse(bytes: &[u8], format: &Format) -> Result<Value, ParseFailure> {
    let size = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    if size > format.max_bytes {
        return Err(ParseFailure::TooLarge(size));
    }
    // The version first: it decides how the rest is read, before any parsing that could fail on
    // a field of another version.
    let found = leading_version(bytes, format.key_quoted).ok_or(ParseFailure::NotThisFormat)?;
    let current = u64::from(format.version);
    if found > current {
        return Err(ParseFailure::Newer {
            found,
            supported: format.version,
        });
    }
    let body = bytes.strip_prefix(BOM).unwrap_or(bytes);
    let tree: Value = serde_json::from_slice(body).map_err(|e| ParseFailure::Syntax {
        line: e.line(),
        column: e.column(),
    })?;
    if found == current {
        return Ok(tree);
    }
    crate::migration::run(tree, found, current, format.migrations, format.key)
        .map_err(|(from, reason)| ParseFailure::Migration { from, reason })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        reason = "test code: a failed unwrap fails the test"
    )]

    use super::*;

    /// A format of version 2 whose only migration adds a field, limited to 64 bytes.
    const FORMAT: Format = Format {
        key: "orchestra_test",
        key_quoted: b"\"orchestra_test\"",
        version: 2,
        max_bytes: 64,
        migrations: &[add_field],
    };

    /// The migration of [`FORMAT`] from version 1 to 2: adds `"added": true`.
    #[allow(
        clippy::unnecessary_wraps,
        reason = "the signature of every migration step"
    )]
    fn add_field(mut tree: Value) -> Result<Value, MigrationError> {
        if let Value::Object(map) = &mut tree {
            map.insert("added".to_owned(), Value::Bool(true));
        }
        Ok(tree)
    }

    #[test]
    fn each_step_refuses_what_it_must() {
        assert_eq!(parse(&[b' '; 65], &FORMAT), Err(ParseFailure::TooLarge(65)));
        assert_eq!(
            parse(b"{\"other\": 1}", &FORMAT),
            Err(ParseFailure::NotThisFormat)
        );
        assert_eq!(
            parse(b"{\"orchestra_test\": 3}", &FORMAT),
            Err(ParseFailure::Newer {
                found: 3,
                supported: 2
            })
        );
        assert_eq!(
            parse(b"{\"orchestra_test\": 2,", &FORMAT),
            Err(ParseFailure::Syntax {
                line: 1,
                column: 21
            })
        );
    }

    #[test]
    fn the_current_version_is_read_as_is_and_an_older_one_migrated() {
        let current = parse(b"\xEF\xBB\xBF{\"orchestra_test\": 2}", &FORMAT).unwrap();
        assert_eq!(current, serde_json::json!({ "orchestra_test": 2 }));
        let older = parse(b"{\"orchestra_test\": 1}", &FORMAT).unwrap();
        assert_eq!(
            older,
            serde_json::json!({ "orchestra_test": 2, "added": true })
        );
    }

    #[test]
    fn a_bounded_read_stops_at_the_limit() {
        let dir = std::env::temp_dir().join(format!("orchestra-versioned-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("file.json");
        fs::write(&path, [b'x'; 10]).unwrap();
        assert_eq!(read_bounded(&path, 10).unwrap().len(), 10);
        assert!(matches!(
            read_bounded(&path, 9),
            Err(ReadFailure::TooLarge(10))
        ));
        assert!(matches!(
            read_bounded(&dir.join("missing"), 9),
            Err(ReadFailure::Io(e)) if e.kind() == io::ErrorKind::NotFound
        ));
        fs::remove_dir_all(&dir).unwrap();
    }
}
