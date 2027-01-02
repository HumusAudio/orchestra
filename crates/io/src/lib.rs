// SPDX-License-Identifier: GPL-3.0-or-later

//! # orchestra-io — files in and out
//!
//! ## Purpose
//! Everything that crosses the boundary between the model and the outside world as files or
//! streams: the **project file format**, the **settings file**, MIDI, MusicXML.
//!
//! ## Responsibilities (planned)
//! - The native project file: **versioned from day one** with a chain of migrations, each tested
//!   against "golden" files of every previous version (ADR-0010, CLAUDE.md §9).
//! - Import/export of Standard MIDI Files and MusicXML, mapping their concepts onto the two-layer
//!   note model (written intent vs. performance) without losing information where possible.
//! - Robust handling of paths (`std::path`), line endings and encodings on every platform.
//!
//! ## What this crate must NOT do
//! - Change the model except through the same commands the views use (an import is a command, so
//!   it can be undone).
//!
//! ## Allowed dependencies
//! `orchestra-core-time`, `orchestra-core-model`, `orchestra-playback` (the played notes the MIDI
//! export writes, ADR-0032 E11).
//!
//! ## Unsafe code
//! `unsafe` is allowed here only for FFI or memory-mapped file access, should we ever need it;
//! every block carries a `// SAFETY:` comment. Pure-Rust parsing is strongly preferred.
//!
//! ## What exists so far
//! - `project`: the project file, version 1 (ADR-0029; SCALETTA F1.15b): [`save`],
//!   [`load`], [`to_bytes`], [`from_bytes`].
//! - [`midi`]: the export of the played notes as a Standard MIDI File 1.0 (ADR-0032; SCALETTA
//!   F1.18): [`midi::export`], [`midi::save`].
//! - [`settings`]: the settings file, version 1 (ADR-0050 DG6–DG7; SCALETTA F2.12a2): read
//!   leniently with [`settings::load`], written with [`settings::save`], in the directory of
//!   [`settings::directory`].
//! - [`recovery`]: the recovery copies after a crash (ADR-0054 AR2–AR5; SCALETTA F2.14b1): the
//!   recovery directory, this process's [`recovery::Session`] and its lock, the copy and its
//!   versioned [`recovery::Description`], the crashed sessions found by [`recovery::scan`].
//! - [`music_text`]: copied music as the text the system's clipboard carries (ADR-0070 CP11; SCALETTA
//!   F2C.01c): [`music_text::to_text`], [`music_text::from_text`], [`music_text::is_music`].
//! - `safe_write` (internal): the safe write shared by all of them (ADR-0029 S13).
//! - `migration` (internal): the migration engine and the version scanner shared by every
//!   versioned file.

// `unsafe` is allowed in this crate (FFI or memory-mapped file access), but only where it is
// written on purpose: `deny` makes every `unsafe` block an error until the item that needs it says
// `#[expect(unsafe_code, reason = "...")]`, next to its `// SAFETY:` comment. So `unsafe` cannot
// slip in unnoticed, and a search for that `allow` lists every place that uses it.
#![deny(unsafe_code)]
// No panicking index in library code (CLAUDE.md §4; owner's decision of the sixth codebase review,
// P1.3, extending SCALETTA F0.16's choice for core-time and core-model to every library crate):
// `v[i]` panics when `i` is out of range, so use `get` and handle `None`, or iterate. Tests are
// exempt through clippy.toml.
#![deny(clippy::indexing_slicing)]

// The two public modules (ADR-0034 D1): the MIDI export's `export` and `save`, and the settings
// file's `load` and `save`, would clash at the root with the project file's `save`, and
// `midi::save` and `settings::save` say which file they write. Every other module is private; the
// project file's API is re-exported below.
mod exchange;
pub mod midi;
mod migration;
pub mod music_text;
mod platform;
mod project;
pub mod recovery;
mod safe_write;
pub mod settings;
pub mod shortcuts;
pub mod theme_file;
mod versioned;

/// The shape of every I/O error of the crate (the `Io` variants of [`LoadError`], [`SaveError`]
/// and [`midi::MidiError`]).
pub use exchange::ExchangeFileError;
pub use safe_write::IoFailure;

pub use project::{
    FORMAT_VERSION, LoadError, MAX_FILE_BYTES, MigrationError, PROJECT_EXTENSION, SaveError,
    from_bytes, load, save, to_bytes,
};
