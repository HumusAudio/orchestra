// SPDX-License-Identifier: GPL-3.0-or-later

//! # orchestra-playback — from written intent to performance
//!
//! ## Purpose
//! Compute **what is actually played** from what is written (ADR-0004). The result is the
//! *unrolled* timeline shown by the DAW view: repeats and jumps expanded, ties merged into single
//! sounding notes, grace notes and ornaments given concrete timing, dynamics turned into velocities
//! and controller curves, transposing instruments sounding at concert pitch.
//!
//! ## Responsibilities (planned)
//! - Unroll the form of the piece into a linear sequence of passes, each keeping a link back to
//!   the written position it came from (so a click in the DAW view selects the right written note).
//! - Apply articulation/dynamic interpretation rules, then the explicit performance offsets stored
//!   in the model.
//! - Implement the **tolerance threshold** logic: decide whether a drag in the DAW view is a
//!   performance offset (within tolerance) or a change of written position (beyond it), and emit
//!   the corresponding model command.
//! - Do all of this incrementally: a change to one note re-derives only the affected passes.
//!
//! ## Modules
//! - `unroll` (SCALETTA F1.12, ADR-0025 §5): the bars in the order they are played, with their
//!   pass indices, section plays, times and bar-repeat sources ([`Unrolled`]).
//! - `perform` (SCALETTA F1.13b–c, ADR-0027): the notes that sound along the path, with their
//!   exact start, end and pitch and their attack profile ([`Performance`]).
//! - `loudness` (internal, SCALETTA F1.13c, ADR-0027 §4 and §14): the dynamics and hairpins along
//!   the path of each voice, the dynamic and articulation accents, the attack profile.
//!
//! ## What this crate must NOT do
//! - Produce audio or talk to devices/plugins (that is `orchestra-audio-engine`).
//! - Store its output as a second editable copy of the music: the performance is *derived* data,
//!   a cache that can always be thrown away and recomputed from the model.
//!
//! ## Allowed dependencies
//! `orchestra-core-time`, `orchestra-core-model`.

#![forbid(unsafe_code)]
// No panicking index in library code (CLAUDE.md §4; owner's decision of the sixth codebase review,
// P1.3, extending SCALETTA F0.16's choice for core-time and core-model to every library crate):
// `v[i]` panics when `i` is out of range, so use `get` and handle `None`, or iterate. Tests are
// exempt through clippy.toml.
#![deny(clippy::indexing_slicing)]

mod loudness;
mod perform;
mod tuning;
mod unroll;

pub use loudness::INITIAL_VELOCITY;
pub use perform::{PerformError, Performance, PlayedNote};
pub use tuning::{Tuning, TuningUnit, TuningValue};
pub use unroll::{PlayedBar, StaffContent, UnrollError, Unrolled};
