// SPDX-License-Identifier: GPL-3.0-or-later

//! # orchestra-notation-layout — incremental engraving
//!
//! ## Purpose
//! Turn the model into **positioned notation**: systems, staves, glyphs (SMuFL code points),
//! stems, beams, slurs, ties, dynamics, all with their coordinates in score space. The UI only has
//! to draw what this crate produces.
//!
//! ## Responsibilities (planned for Phase 2)
//! - Horizontal spacing, line and page breaking, collision avoidance.
//! - **Incremental** re-layout: editing one note re-lays out the affected measure(s) and, only if
//!   their width changes, the affected system — never the whole score (target: ≤ 16 ms per edit on
//!   the reference hardware, CLAUDE.md §5).
//! - Glyph metrics from the bundled SMuFL font, so layout is identical on every platform.
//!
//! ## What this crate must NOT do
//! - Draw pixels or depend on a GUI toolkit: its output is plain geometry, testable headless.
//! - Modify the model: layout decisions (e.g. a manual break) are stored in the model through
//!   commands issued by the UI, not by this crate.
//!
//! ## What is here so far
//! - [`smufl`] (step F2.17a): the SMuFL metadata of Bravura (glyph boxes, anchors, engraving
//!   defaults) for the glyphs the engraver uses, compiled in as a generated table.
//!
//! - [`breaking`] and [`page`] (step F2.20a3a): the line breaking (S3) and the page view.
//! - [`hit`] (step F2.21c2a, ADR-0063 SL1): what a point of a placed system touches (its bar, its
//!   staff, the object under it), for the selection.
//!
//! - [`names`] (step F2.22e3a, ADR-0068): the names of the instruments left of the systems.
//!
//! The architecture everything else follows is ADR-0056 (four cached stages: cells, columns,
//! breaking, systems).
//!
//! ## Allowed dependencies
//! `orchestra-core-time`, `orchestra-core-model`, `orchestra-text` (`docs/ARCHITECTURE.md`); none
//! is declared until the code uses it. Development only: `serde_json` and `orchestra-text`, for
//! the tests that generate and check the SMuFL table.

#![forbid(unsafe_code)]
// No panicking index in library code (CLAUDE.md §4; owner's decision of the sixth codebase review,
// P1.3, for every library crate): use `get` and handle `None`, or iterate. Tests are exempt
// through clippy.toml.
#![deny(clippy::indexing_slicing)]

mod beam;
pub mod breaking;
pub mod cell;
pub mod column;
pub mod drawn;
pub mod dynamics;
pub mod engraver;
pub mod hit;
pub mod item;
pub mod line;
pub mod names;
pub mod numbers;
mod numeric;
pub mod ottava;
pub mod page;
pub mod primitive;
pub mod repeat_sign;
pub mod slur;
pub mod smufl;
pub mod text;
pub mod tie;
pub mod tuplet;
pub mod vertical;
