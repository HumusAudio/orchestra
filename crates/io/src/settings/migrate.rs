// SPDX-License-Identifier: GPL-3.0-or-later

//! Migrations of older settings files (ADR-0050 DG6, CLAUDE.md §9), through the engine shared with
//! the project file (`crate::migration`).
//!
//! # The chain
//! - **`v1 → v2`** (F2.14b1, ADR-0054 AR4): adds `autosave` with its defaults, on every 2 minutes
//!   ([`v1_to_v2`]). Nothing of version 1 changes meaning. The golden files of version 1
//!   (`tests/golden/settings-v1/`) are read through it in the tests, those of version 2
//!   (`tests/golden/settings-v2/`) through `v2 → v3`.
//! - **`v2 → v3`** (F2.21c1, ADR-0062 SP3): adds `"paper": "light"` to the theme's object
//!   ([`v2_to_v3`]). Here the meaning does change, on the owner's choice: a version-2 file's paper
//!   followed the theme, a migrated one starts on light paper, the new default. No release was ever
//!   published with the old behaviour, so no user loses a habit. The golden files of version 3
//!   (`tests/golden/settings-v3/`) are read directly.
//!
//! The machinery itself is also tested with a test-only chain below.
//!
//! # A failed migration
//! Unlike the project file, a settings file whose migration fails does not stop anything: the
//! caller treats it as broken (moved aside, the defaults used; `super::Broken::Migration`).

use serde_json::{Value, json};

use super::AutosaveSettings;
use super::read::KEY;
use crate::migration::{Migration, MigrationError};

/// The chain: `MIGRATIONS[k]` migrates version `k + 1` to `k + 2`. Its length is always
/// `FORMAT_VERSION - 1` (checked by a unit test).
const MIGRATIONS: [Migration; 2] = [v1_to_v2, v2_to_v3];

/// `v1 → v2`: adds `"autosave": { "enabled": true, "minutes": 2 }` (ADR-0054 AR4). The defaults
/// are written explicitly, rather than left to the lenient reader, so that the migrated tree is a
/// complete version-2 file, as the next migration (if any) will expect. A version-1 file that
/// already has an `autosave` field (written by hand: version 1 never had one) keeps it, to be
/// read leniently like any field. O(1).
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v1_to_v2(mut tree: Value) -> Result<Value, MigrationError> {
    let map = tree.as_object_mut().ok_or(MigrationError::NotAnObject)?;
    let defaults = AutosaveSettings::default();
    map.entry("autosave")
        .or_insert_with(|| json!({ "enabled": defaults.enabled, "minutes": defaults.minutes }));
    Ok(tree)
}

/// `v2 → v3`: adds `"paper": "light"` to the `theme` object (ADR-0062 SP3), written explicitly for
/// the same reason as in [`v1_to_v2`]: the migrated tree is a complete version-3 file.
///
/// The cases of the lenient file:
/// - `theme` is an object without `paper`: the field is added (the usual case);
/// - `theme` already has a `paper` (written by hand: version 2 never had one): it is kept, to be
///   read leniently like any field;
/// - `theme` is missing (a file written by hand): a `theme` object holding only the paper is added,
///   and the reader gives its other fields their defaults, as it did before;
/// - `theme` is not an object: left as it is, so the reader reports the wrong type exactly as for
///   a version-2 file; the theme then takes its defaults, light paper included.
///
/// O(1).
///
/// # Errors
/// [`MigrationError::NotAnObject`] if the tree is not an object.
fn v2_to_v3(mut tree: Value) -> Result<Value, MigrationError> {
    let map = tree.as_object_mut().ok_or(MigrationError::NotAnObject)?;
    // Not an object: left alone, the reader reports it (see above).
    if let Value::Object(theme) = map
        .entry("theme")
        .or_insert_with(|| Value::Object(serde_json::Map::new()))
    {
        theme.entry("paper").or_insert_with(|| json!("light"));
    }
    Ok(tree)
}

/// Migrates the tree of a settings file of version `from` to `to` with the real chain.
/// O(steps × size of the tree).
///
/// # Errors
/// The version where the migration stopped, and why.
pub(crate) fn run(tree: Value, from: u64, to: u64) -> Result<Value, (u64, MigrationError)> {
    crate::migration::run(tree, from, to, &MIGRATIONS, KEY)
}

#[cfg(test)]
mod tests {
    //! The machinery with a test-only chain of two steps, and the real chain's length.
    use serde_json::json;

    use super::*;

    /// A test-only `v1 → v2`: renames `caret_blink`, as a real change might.
    fn rename_blink(mut tree: Value) -> Result<Value, MigrationError> {
        let map = tree.as_object_mut().ok_or(MigrationError::NotAnObject)?;
        let blink = map
            .remove("caret_blink")
            .ok_or(MigrationError::MissingField("caret_blink"))?;
        map.insert("blink".to_owned(), blink);
        Ok(tree)
    }

    /// A test-only `v2 → v3`: adds a field with its default.
    fn add_scale(mut tree: Value) -> Result<Value, MigrationError> {
        let map = tree.as_object_mut().ok_or(MigrationError::NotAnObject)?;
        map.insert("scale".to_owned(), json!(100));
        Ok(tree)
    }

    /// The chain of the tests.
    const CHAIN: [Migration; 2] = [rename_blink, add_scale];

    /// `v1 → v2` adds the defaults, and keeps an `autosave` written by hand.
    #[test]
    fn version_1_gains_the_automatic_save() {
        let v1 = json!({"orchestra_settings": 1, "caret_blink": false});
        assert_eq!(
            run(v1, 1, 2).ok(),
            Some(json!({
                "orchestra_settings": 2,
                "caret_blink": false,
                "autosave": {"enabled": true, "minutes": 2}
            }))
        );
        let by_hand = json!({"orchestra_settings": 1, "autosave": {"minutes": 9}});
        assert_eq!(
            run(by_hand, 1, 2).ok(),
            Some(json!({"orchestra_settings": 2, "autosave": {"minutes": 9}}))
        );
        assert_eq!(
            run(json!([1]), 1, 2).err(),
            Some((1, MigrationError::NotAnObject))
        );
    }

    /// `v2 → v3` adds the light paper to the theme, keeps a paper written by hand, creates the
    /// theme when it is missing and leaves a theme of the wrong type to the reader.
    #[test]
    fn version_2_gains_the_light_paper() {
        let v2 = json!({"orchestra_settings": 2, "theme": {"use": "forest", "mode": "dark"}});
        assert_eq!(
            run(v2, 2, 3).ok(),
            Some(json!({
                "orchestra_settings": 3,
                "theme": {"use": "forest", "mode": "dark", "paper": "light"}
            }))
        );
        let by_hand = json!({"orchestra_settings": 2, "theme": {"paper": "theme"}});
        assert_eq!(
            run(by_hand, 2, 3).ok(),
            Some(json!({"orchestra_settings": 3, "theme": {"paper": "theme"}}))
        );
        let missing = json!({"orchestra_settings": 2});
        assert_eq!(
            run(missing, 2, 3).ok(),
            Some(json!({"orchestra_settings": 3, "theme": {"paper": "light"}}))
        );
        let wrong = json!({"orchestra_settings": 2, "theme": 7});
        assert_eq!(
            run(wrong, 2, 3).ok(),
            Some(json!({"orchestra_settings": 3, "theme": 7}))
        );
        assert_eq!(
            run(json!([1]), 2, 3).err(),
            Some((2, MigrationError::NotAnObject))
        );
    }

    /// The real chain covers every version step up to the current one.
    #[test]
    fn the_chain_covers_every_step() {
        assert_eq!(
            u64::try_from(MIGRATIONS.len()).ok(),
            u64::from(super::super::FORMAT_VERSION).checked_sub(1)
        );
    }

    /// Steps run in order, the settings' own version key follows, and a missing field stops the
    /// chain at its version.
    #[test]
    fn steps_run_in_order() {
        let v1 = json!({"orchestra_settings": 1, "caret_blink": false});
        assert_eq!(
            crate::migration::run(v1, 1, 3, &CHAIN, KEY).ok(),
            Some(json!({"orchestra_settings": 3, "blink": false, "scale": 100}))
        );
        let broken = json!({"orchestra_settings": 1});
        assert_eq!(
            crate::migration::run(broken, 1, 3, &CHAIN, KEY).err(),
            Some((1, MigrationError::MissingField("caret_blink")))
        );
        let v1 = json!({"orchestra_settings": 1, "caret_blink": true});
        assert_eq!(
            crate::migration::run(v1, 1, 4, &CHAIN, KEY).err(),
            Some((3, MigrationError::MissingStep))
        );
    }
}
