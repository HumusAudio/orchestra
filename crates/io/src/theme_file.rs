// SPDX-License-Identifier: GPL-3.0-or-later

//! The **theme file** (ADR-0052, SCALETTA F2.12b2b): one custom theme in a file of its own, to
//! carry to another computer, give to someone, or keep aside.
//!
//! # The file (TF1)
//! UTF-8 JSON, indented with two spaces, its first field the format's version:
//!
//! ```json
//! {
//!   "orchestra_theme": 1,
//!   "theme": {
//!     "name": "Night",
//!     "base": "studio",
//!     "light": [{ "color": "accent", "value": "#3366ccff" }],
//!     "dark": [{ "color": "accent", "value": "#5b9bf0ff" }]
//!   }
//! }
//! ```
//!
//! `theme` is exactly a settings file's custom theme ([`CustomTheme`]), read and written by the
//! settings file's own code, so a theme means the same thing in both files. This module does not
//! know the built-in pairs or the tokens: making an unknown base Studio, keeping unknown tokens
//! and aligning the halves' text, lines and density are the application's (TF4).
//!
//! # Reading (TF4, TF5)
//! Leniently override by override, as the settings file (ADR-0050 DG6): an override of the wrong
//! shape is dropped alone and counted ([`ThemeFile::dropped`]), unknown fields are ignored (and
//! counted too: they are entries the file holds and this Orchestra does not use). A missing name
//! or base is left empty, for the application to fill (the file's name; Studio). The whole file
//! fails, with a [`ExchangeFileError`], when it cannot be read, is larger than [`MAX_FILE_BYTES`], is
//! not JSON, does not start with `"orchestra_theme"`, holds no `theme` object, or was written by a
//! newer Orchestra (version above [`FORMAT_VERSION`]). An older version goes through the migration
//! chain (empty today: version 1 is the first; the engine is the one shared with the project,
//! settings and shortcut files).
//!
//! # Writing
//! Safely (ADR-0029 S13, `crate::safe_write`): a temporary file renamed over the target, so a
//! failed export never leaves a half-written file where a good one was.

use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use crate::exchange::ExchangeFileError;
use crate::migration::Migration;
use crate::safe_write::IoFailure;
use crate::settings::CustomTheme;
use crate::versioned::{Format, ReadFailure};

/// The extension of a theme file, without the dot (TF1): `Night.orchestra-theme`.
pub const EXTENSION: &str = "orchestra-theme";

/// The format's version this program writes and reads up to.
pub const FORMAT_VERSION: u32 = 1;

/// The largest file read (TF5): 1 MiB. A theme takes a few kilobytes; the limit, checked before
/// reading, keeps a wrong file chosen by mistake from being read whole.
pub const MAX_FILE_BYTES: u64 = 1 << 20;

/// The key of the version.
const KEY: &str = "orchestra_theme";

/// The format's constants, for the steps every small versioned file shares
/// (`crate::versioned::parse`).
const FORMAT: Format = Format {
    key: KEY,
    key_quoted: b"\"orchestra_theme\"",
    version: FORMAT_VERSION,
    max_bytes: MAX_FILE_BYTES,
    migrations: &MIGRATIONS,
};

/// The migration chain: `MIGRATIONS[k]` migrates version `k + 1` to `k + 2`. Empty while version
/// 1 is the only one; its length is always `FORMAT_VERSION - 1` (a unit test checks it).
const MIGRATIONS: [Migration; 0] = [];

/// A theme file as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeFile {
    /// The theme. Its `name` or `base` is empty when the file had none (TF3, TF4: the
    /// application gives the file's name, or Studio).
    pub theme: CustomTheme,
    /// How many entries were dropped or ignored: overrides of the wrong shape, unknown fields,
    /// a missing name or base (TF4: part of what the report counts as not used).
    pub dropped: usize,
}

/// Reads a theme file from its bytes (see the module documentation). O(size of the file).
///
/// # Errors
/// [`ExchangeFileError`] for a file that is not a theme file this version can read.
pub fn from_bytes(bytes: &[u8]) -> Result<ThemeFile, ExchangeFileError> {
    let tree = crate::versioned::parse(bytes, &FORMAT).map_err(ExchangeFileError::from)?;
    // Without a theme object there is nothing to import: not a theme file (TF5).
    let map = tree
        .get("theme")
        .and_then(Value::as_object)
        .ok_or(ExchangeFileError::WrongKind)?;
    let mut warnings = Vec::new();
    let (name, base, light, dark) = crate::settings::read_custom_theme(map, "theme", &mut warnings);
    Ok(ThemeFile {
        dropped: warnings.len(),
        theme: CustomTheme {
            name: name.unwrap_or_default(),
            base: base.unwrap_or_default(),
            light,
            dark,
        },
    })
}

/// Reads the theme file at `path`: opened once, its size checked from the open handle before
/// reading, the read itself capped (as the shortcut file). O(size).
///
/// # Errors
/// [`ExchangeFileError::Io`] if it cannot be read; otherwise as [`from_bytes`].
pub fn load(path: &Path) -> Result<ThemeFile, ExchangeFileError> {
    let bytes =
        crate::versioned::read_bounded(path, MAX_FILE_BYTES).map_err(|failure| match failure {
            ReadFailure::Io(e) => ExchangeFileError::Io(IoFailure::new(&e, path)),
            ReadFailure::TooLarge(bytes) => ExchangeFileError::TooLarge { bytes },
        })?;
    from_bytes(&bytes)
}

/// The file as written: the version first, then the theme.
#[derive(Serialize)]
struct File<T: Serialize> {
    /// The version.
    orchestra_theme: u32,
    /// The theme, as the settings file writes it.
    theme: T,
}

/// Encodes `theme` (see the module documentation), with a final newline. O(its size).
///
/// # Errors
/// [`ExchangeFileError::Encode`] if `serde_json` fails (not expected for these values).
pub fn to_bytes(theme: &CustomTheme) -> Result<Vec<u8>, ExchangeFileError> {
    let file = File {
        orchestra_theme: FORMAT_VERSION,
        theme: crate::settings::written_custom_theme(theme),
    };
    let mut bytes =
        serde_json::to_vec_pretty(&file).map_err(|e| ExchangeFileError::Encode(e.to_string()))?;
    bytes.push(b'\n');
    Ok(bytes)
}

/// Writes `theme` to `path` safely (see the module documentation).
///
/// # Errors
/// [`ExchangeFileError::Io`] with the failing path (the file there, if any, is intact), or
/// [`ExchangeFileError::Encode`].
pub fn save(theme: &CustomTheme, path: &Path) -> Result<(), ExchangeFileError> {
    let bytes = to_bytes(theme)?;
    crate::safe_write::write(path, &bytes).map_err(ExchangeFileError::Io)
}

#[cfg(test)]
mod tests {
    //! The migration chain's length; the file's cases are in `tests/theme_file_cases.rs`.
    use super::*;

    /// One migration per older version.
    #[test]
    fn the_chain_has_one_step_per_older_version() {
        assert_eq!(
            MIGRATIONS.len(),
            usize::try_from(FORMAT_VERSION - 1).unwrap_or(usize::MAX)
        );
    }
}
