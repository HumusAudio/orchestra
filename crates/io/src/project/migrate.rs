// SPDX-License-Identifier: GPL-3.0-or-later

//! Migrations of older project files (ADR-0010 §2, ADR-0029 S11; SCALETTA F1.15c).
//!
//! # How a migration works
//! Only one typed schema exists, the current one (`crate::project::schema`). A file of an older
//! version is read into a generic JSON tree (`serde_json::Value`), passed through the chain of
//! migrations, one per version step (`v1 → v2`, `v2 → v3`, …), each a pure function on the tree,
//! and only then read into the current schema. Old versions live on as their migrations and their
//! golden files (`tests/golden/vN/`), never as old Rust types.
//!
//! The machinery sets `orchestra_format` to the new version after each step, so a migration only
//! changes what its version changed; it checks that the chain covers every step between the file's
//! version and the current one.
//!
//! # The chain
//! - **`v1 → v2`** (F2.19c2a, ADR-0024 §14): version 2 adds the ottava lines of each track, as a
//!   list omitted when empty. A version-1 file has no lines, and its tree is already a valid
//!   version-2 tree without them, so the step changes nothing but the version number, which the
//!   machinery sets ([`v1_to_v2`]). It still exists as a function, rather than as a rule "missing
//!   steps are identities", so that the chain's length is checked against `FORMAT_VERSION` and a
//!   forgotten step of a later version is an error, never a silent pass.
//! - **`v2 → v3`** (F2.20a2b1, ADR-0058): version 3 adds the instrument groups of the document,
//!   as a list omitted when empty. Again a version-2 tree is already a valid version-3 tree, so
//!   the step changes nothing but the version number ([`v2_to_v3`]).
//! - **`v3 → v4`** (F2.20a3b, ADR-0059): version 4 adds the `layout` section of the file, the
//!   engraving choices (today the forced breaks), omitted when empty. Once more a version-3 tree
//!   is already a valid version-4 tree ([`v3_to_v4`]).
//! - **`v4 → v5`** (F2.20b1, ADR-0060): version 5 adds the spacing to the `layout` section (the
//!   global density, contrast and padding, omitted when they are the defaults, and the bars'
//!   factors, omitted when there are none). A version-4 tree is already a valid version-5 tree
//!   with the default spacing ([`v4_to_v5`]).
//! - **`v5 → v6`** (F2.22c2b, ADR-0067): version 6 adds the stem directions forced on chords to
//!   the `layout` section, omitted when there are none. A version-5 tree is already a valid
//!   version-6 tree where every stem is automatic ([`v5_to_v6`]).
//! - **`v6 → v7`** (F2.22e1, ADR-0068): version 7 adds to a track what its instrument is, omitted
//!   when unknown. A version-6 tree is already a valid version-7 tree ([`v6_to_v7`]).
//! - **`v7 → v8`** (F2.22e3a, ADR-0068 AC1): version 8 adds to a track the short form of its
//!   instrument's name, omitted when there is none. A version-7 tree is already a valid
//!   version-8 tree ([`v7_to_v8`]).
//! - **`v8 → v9`** (F2.22b4, ADR-0018 §7): version 9 adds to a time signature the sign it is drawn
//!   with, omitted for numbers. A version-8 tree is already a valid version-9 tree ([`v8_to_v9`]).
//!
//! The golden files of versions 1 to 8 (`tests/golden/v1/` to `tests/golden/v8/`) are read
//! through the chain in the tests, those of version 9 (`tests/golden/v9/`) directly. The machinery itself is also tested with a test-only
//! chain below (ADR-0029 S11).
//!
//! # Cost
//! The tree path measured about 3× slower than reading the typed schema directly (the spike of
//! `spikes/fileformat/`), paid once per old file: the next save writes the current version.

use serde_json::Value;

use super::LoadError;

use crate::migration::Migration;
pub use crate::migration::MigrationError;

/// The chain: `MIGRATIONS[k]` migrates version `k + 1` to `k + 2`. Its length is always
/// `FORMAT_VERSION - 1` (checked by a unit test).
pub(crate) const MIGRATIONS: [Migration; 8] = [
    v1_to_v2, v2_to_v3, v3_to_v4, v4_to_v5, v5_to_v6, v6_to_v7, v7_to_v8, v8_to_v9,
];

/// `v1 → v2` (F2.19c2a): nothing to change. Version 2 only added the optional `ottavas` list of a
/// track, which a version-1 file never has; the machinery then sets `orchestra_format` to 2.
/// O(1).
///
/// A version-1 file that already has an `ottavas` list (written by hand: version 1 never had one)
/// is not touched here either: the version-2 schema reads it like any version-2 list, with the
/// same strict checks, so nothing invalid can come in this way.
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object: the only thing the machinery
/// would not catch by itself before reading the schema.
fn v1_to_v2(tree: Value) -> Result<Value, MigrationError> {
    if tree.is_object() {
        Ok(tree)
    } else {
        Err(MigrationError::NotAnObject)
    }
}

/// `v2 → v3` (F2.20a2b1, ADR-0058): nothing to change. Version 3 only added the optional `groups`
/// list of the document, which a version-2 file never has; the machinery then sets
/// `orchestra_format` to 3. O(1).
///
/// As for [`v1_to_v2`], a version-2 file with a hand-written `groups` list is read by the
/// version-3 schema with its strict checks, so nothing invalid comes in this way.
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v2_to_v3(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// `v3 → v4` (F2.20a3b, ADR-0059): nothing to change. Version 4 only added the optional `layout`
/// section of the file (the engraving choices: the forced breaks), which a version-3 file never
/// has; the machinery then sets `orchestra_format` to 4. O(1).
///
/// As for [`v1_to_v2`], a version-3 file with a hand-written `layout` section is read by the
/// version-4 schema with its strict checks, so nothing invalid comes in this way.
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v3_to_v4(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// `v4 → v5` (F2.20b1, ADR-0060): nothing to change. Version 5 only added two optional entries
/// to the `layout` section (`spacing` and `bar_spacing`), which a version-4 file never has: it
/// reads as a version-5 file with the default spacing; the machinery then sets
/// `orchestra_format` to 5. O(1).
///
/// As for [`v1_to_v2`], a version-4 file with hand-written spacing entries is read by the
/// version-5 schema with its strict checks (the model refuses a value out of range), so nothing
/// invalid comes in this way.
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v4_to_v5(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// `v5 → v6` (F2.22c2b, ADR-0067, owner's choice M8): nothing to change. Version 6 only added
/// one optional entry to the `layout` section (`stems`, the stem directions forced on chords),
/// which a version-5 file never has: it reads as a version-6 file where every stem is automatic;
/// the machinery then sets `orchestra_format` to 6. O(1).
///
/// As for [`v1_to_v2`], a version-5 file with a hand-written `stems` list is read by the
/// version-6 schema with its strict checks (the model refuses a choice on a rest or on a missing
/// event, rule 17), so nothing invalid comes in this way.
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v5_to_v6(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// `v6 → v7` (F2.22e1, ADR-0068, owner's choice Z3): nothing to change. Version 7 only added one
/// optional entry to a track (`kind`, what its instrument is), which a version-6 file never has: it
/// reads as a version-7 file whose instruments are all of unknown kind; the machinery then sets
/// `orchestra_format` to 7. O(1).
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v6_to_v7(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// `v7 → v8` (F2.22e3a, ADR-0068, owner's choices AC1 and AC2): nothing to change. Version 8 only
/// added one optional entry to a track (`abbreviation`, the short form of its instrument's name),
/// which a version-7 file never has: it reads as a version-8 file without short names. None is
/// guessed from the names, whose language the program does not know. O(1).
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v7_to_v8(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// `v8 → v9` (F2.22b4, ADR-0018 §7, owner's choice AI8): nothing to change. Version 9 only added one
/// optional entry to a meter (`symbol`, the sign its time signature is drawn with), which a
/// version-8 file never has: its time signatures stay in numbers, as they were drawn (AI5: 4/4 is
/// never turned into C). O(1).
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v8_to_v9(tree: Value) -> Result<Value, MigrationError> {
    v1_to_v2(tree)
}

/// The key of the format version, which every step updates (ADR-0029 S5).
const VERSION_KEY: &str = "orchestra_format";

/// Migrates the tree of a project file of version `from` to version `to` with `chain`, through
/// the engine shared with the settings file ([`crate::migration::run`]). O(steps × size of the
/// tree).
///
/// # Errors
/// [`LoadError::Migration`] if a step is missing from the chain, if the tree is not an object, or
/// if a step fails.
pub(crate) fn migrate_with(
    tree: Value,
    from: u64,
    to: u64,
    chain: &[Migration],
) -> Result<Value, LoadError> {
    crate::migration::run(tree, from, to, chain, VERSION_KEY)
        .map_err(|(from, reason)| LoadError::Migration { from, reason })
}

#[cfg(test)]
mod tests {
    //! The machinery, with a test-only chain of two steps (ADR-0029 S11).
    use serde_json::json;

    use super::*;

    /// A test-only `v1 → v2`: renames a field, as a real format change might.
    fn rename_writer(mut tree: Value) -> Result<Value, MigrationError> {
        let map = tree.as_object_mut().ok_or(MigrationError::NotAnObject)?;
        let writer = map
            .remove("written_by")
            .ok_or(MigrationError::MissingField("written_by"))?;
        map.insert("writer".to_owned(), writer);
        Ok(tree)
    }

    /// A test-only `v2 → v3`: adds a field with a default.
    fn add_title(mut tree: Value) -> Result<Value, MigrationError> {
        let map = tree.as_object_mut().ok_or(MigrationError::NotAnObject)?;
        map.insert("title".to_owned(), json!(""));
        Ok(tree)
    }

    /// The chain of the tests.
    const CHAIN: [Migration; 2] = [rename_writer, add_title];

    /// `v1 → v2` keeps everything and raises the version; a tree that is not an object is refused
    /// with the version it stopped at.
    #[test]
    fn version_1_becomes_version_2() {
        let v1 = json!({"orchestra_format": 1, "written_by": "x", "tracks": [{"id": 3}]});
        assert_eq!(
            migrate_with(v1, 1, 2, &MIGRATIONS).ok(),
            Some(json!({"orchestra_format": 2, "written_by": "x", "tracks": [{"id": 3}]}))
        );
        assert!(matches!(
            migrate_with(json!([1]), 1, 2, &MIGRATIONS),
            Err(LoadError::Migration { from: 1, .. })
        ));
    }

    /// `v2 → v3` keeps everything and raises the version, and a version-1 tree goes through both
    /// steps; a tree that is not an object is refused at version 2.
    #[test]
    fn version_2_becomes_version_3() {
        let v2 = json!({"orchestra_format": 2, "document": {"bars": [5]}, "tracks": []});
        assert_eq!(
            migrate_with(v2, 2, 3, &MIGRATIONS).ok(),
            Some(json!({"orchestra_format": 3, "document": {"bars": [5]}, "tracks": []}))
        );
        let v1 = json!({"orchestra_format": 1, "tracks": [{"id": 3}]});
        assert_eq!(
            migrate_with(v1, 1, 3, &MIGRATIONS).ok(),
            Some(json!({"orchestra_format": 3, "tracks": [{"id": 3}]}))
        );
        assert!(matches!(
            migrate_with(json!([1]), 2, 3, &MIGRATIONS),
            Err(LoadError::Migration { from: 2, .. })
        ));
    }

    /// `v3 → v4` keeps everything and raises the version, and a version-1 tree goes through the
    /// three steps; a tree that is not an object is refused at version 3.
    #[test]
    fn version_3_becomes_version_4() {
        let v3 = json!({"orchestra_format": 3, "document": {"groups": []}, "tracks": []});
        assert_eq!(
            migrate_with(v3, 3, 4, &MIGRATIONS).ok(),
            Some(json!({"orchestra_format": 4, "document": {"groups": []}, "tracks": []}))
        );
        let v1 = json!({"orchestra_format": 1, "tracks": [{"id": 3}]});
        assert_eq!(
            migrate_with(v1, 1, 4, &MIGRATIONS).ok(),
            Some(json!({"orchestra_format": 4, "tracks": [{"id": 3}]}))
        );
        assert!(matches!(
            migrate_with(json!([1]), 3, 4, &MIGRATIONS),
            Err(LoadError::Migration { from: 3, .. })
        ));
    }

    /// The real chain covers every version step up to the current one.
    #[test]
    fn the_chain_covers_every_step() {
        assert_eq!(
            u64::try_from(MIGRATIONS.len()).ok(),
            u64::from(super::super::FORMAT_VERSION).checked_sub(1)
        );
    }

    /// Steps run in order, from the file's version only, and the version follows.
    #[test]
    fn steps_run_in_order() {
        let v1 = json!({"orchestra_format": 1, "written_by": "Orchestra 0.0.0"});
        let v3 = migrate_with(v1.clone(), 1, 3, &CHAIN).ok();
        assert_eq!(
            v3,
            Some(json!({"orchestra_format": 3, "writer": "Orchestra 0.0.0", "title": ""}))
        );
        let v2 = json!({"orchestra_format": 2, "writer": "x"});
        assert_eq!(
            migrate_with(v2, 2, 3, &CHAIN).ok(),
            Some(json!({"orchestra_format": 3, "writer": "x", "title": ""}))
        );
        // Nothing to do for a file already current.
        assert_eq!(migrate_with(v1.clone(), 1, 1, &CHAIN).ok(), Some(v1));
    }

    /// A failing step and a missing step are typed errors naming the version.
    #[test]
    fn failures_name_the_version() {
        let broken = json!({"orchestra_format": 1});
        assert!(matches!(
            migrate_with(broken, 1, 3, &CHAIN),
            Err(LoadError::Migration {
                from: 1,
                reason: MigrationError::MissingField("written_by")
            })
        ));
        let v1 = json!({"orchestra_format": 1, "written_by": "x"});
        assert!(matches!(
            migrate_with(v1, 1, 4, &CHAIN),
            Err(LoadError::Migration {
                from: 3,
                reason: MigrationError::MissingStep
            })
        ));
    }
}
