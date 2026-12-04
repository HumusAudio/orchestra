// SPDX-License-Identifier: GPL-3.0-or-later

//! The generated SMuFL table (`src/smufl/table.rs`) and `assets/fonts/bravura/Bravura.json` must
//! agree, number for number (ADR-0056 EG12, decision M3 of F2.17).
//!
//! # How it works
//! [`generate`] reads the JSON file and writes the Rust source of the table for exactly the glyphs
//! of `Glyph::ALL` and the anchors of `Anchor::ALL`, then passes it through `rustfmt` (the same
//! formatter, configuration and edition as the rest of the workspace), so that the text is exactly
//! what the formatting check accepts.
//!
//! - `the_table_matches_bravura_json` (always run, in CI too) compares that text with the
//!   committed file. It fails when the JSON file changed (a new Bravura), when a glyph or an
//!   anchor was added to the lists without regenerating, or when someone edited the table by hand.
//! - `write_smufl_table` (ignored; run by hand with
//!   `cargo test -p orchestra-notation-layout --test smufl_table -- --ignored`) rewrites the file.
//!
//! # Why a test and not a build script
//! A `build.rs` would parse 1.26 MB of JSON at every clean build of the crate and need
//! `serde_json` as a build dependency of the program. Here the JSON parser is a
//! development dependency only, and the generated file is reviewed in the diff like any code.

#![expect(
    clippy::panic,
    clippy::expect_used,
    reason = "test helpers: a missing file, a malformed JSON value or a failed rustfmt fails the test"
)]

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use orchestra_notation_layout::smufl::{Anchor, Glyph};
use serde_json::Value;

/// The crate's root folder (cargo runs integration tests from there, but an absolute path does
/// not depend on it).
fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The metadata file, next to the font it describes.
fn json_path() -> PathBuf {
    crate_dir()
        .join("..")
        .join("..")
        .join("assets")
        .join("fonts")
        .join("bravura")
        .join("Bravura.json")
}

/// The generated file.
fn table_path() -> PathBuf {
    crate_dir().join("src").join("smufl").join("table.rs")
}

/// A number of the JSON file as the `f32` the table stores. The file's numbers have at most three
/// decimals, so the `f32` nearest to the `f64` is the one a reader expects; `{:?}` then prints the
/// shortest text that reads back as that same `f32` ("2.684", "-0.5"), a valid Rust literal.
fn number(value: &Value, what: &str) -> f32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "SMuFL metadata values are a few staff spaces: an f32 holds them exactly enough"
    )]
    let n = value
        .as_f64()
        .unwrap_or_else(|| panic!("{what} is not a number")) as f32;
    n
}

/// A JSON pair `[x, y]` as a `Point::new(x, y)` literal.
fn point(value: &Value, what: &str) -> String {
    let pair = value
        .as_array()
        .unwrap_or_else(|| panic!("{what} is not an [x, y] pair"));
    assert_eq!(pair.len(), 2, "{what} is not an [x, y] pair");
    format!(
        "Point::new({:?}, {:?})",
        number(&pair[0], what),
        number(&pair[1], what)
    )
}

/// `camelCase` → `snake_case` (the JSON's keys → the fields of `EngravingDefaults`).
fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            out.push('_');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}

/// Formats Rust source with the workspace's `rustfmt` (configuration found from the crate
/// folder upwards: the root `rustfmt.toml`).
fn rustfmt(source: &str) -> String {
    let mut child = Command::new("rustfmt")
        .args(["--edition", "2024", "--emit", "stdout"])
        .current_dir(crate_dir())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("rustfmt is installed (rust-toolchain.toml lists it)");
    child
        .stdin
        .take()
        .expect("piped")
        .write_all(source.as_bytes())
        .expect("rustfmt reads the source");
    let output = child.wait_with_output().expect("rustfmt finishes");
    assert!(
        output.status.success(),
        "rustfmt failed on the generated table"
    );
    String::from_utf8(output.stdout).expect("rustfmt writes UTF-8")
}

/// The Rust source of the table, generated from the JSON file.
fn generate() -> String {
    let text =
        std::fs::read_to_string(json_path()).expect("Bravura.json is in assets/fonts/bravura");
    let json: Value = serde_json::from_str(&text).expect("Bravura.json is valid JSON");
    assert_eq!(json["fontName"], "Bravura", "the metadata is Bravura's");
    let version = json["fontVersion"]
        .as_f64()
        .expect("fontVersion is a number");

    let mut out = String::new();
    out.push_str("// SPDX-License-Identifier: GPL-3.0-or-later\n\n");
    out.push_str(
        "//! GENERATED from `assets/fonts/bravura/Bravura.json` by `tests/smufl_table.rs`\n\
         //! (`write_smufl_table`): never edit it by hand. What the numbers mean, their units and\n\
         //! axes: the documentation of the parent module, `smufl`.\n\n",
    );
    out.push_str(
        "use super::{Anchor, BBox, EngravingDefaults, Glyph, GlyphMetrics, Point, anchors};\n\n",
    );
    let _ = writeln!(
        out,
        "/// The version of `Bravura.json` this table was generated from (its `fontVersion`).\n\
         pub const BRAVURA_VERSION: &str = \"{version}\";\n"
    );

    // One entry per glyph, in the order of `Glyph::ALL`. A `static`, not a `const`: a constant
    // array is copied wherever it is used, and at a hundred glyphs (F2.19a1) the table is large
    // enough for clippy's `large_const_arrays`; a static is one copy in the binary.
    out.push_str(
        "/// One entry per [`Glyph`], in the order of `Glyph::ALL` (the index is the variant's\n\
         /// discriminant). A `static`: one copy in the binary.\n\
         pub(super) static METRICS: [GlyphMetrics; Glyph::COUNT] = [\n",
    );
    for glyph in Glyph::ALL {
        let name = glyph.name();
        let bbox = &json["glyphBBoxes"][name];
        assert!(bbox.is_object(), "Bravura.json has no box for {name}");
        let advance = &json["glyphAdvanceWidths"][name];
        assert!(
            advance.is_number(),
            "Bravura.json has no advance width for {name}"
        );
        let mut anchor_list = Vec::new();
        if let Some(map) = json["glyphsWithAnchors"][name].as_object() {
            for (anchor_name, value) in map {
                let anchor = Anchor::ALL
                    .iter()
                    .find(|a| a.name() == anchor_name)
                    .unwrap_or_else(|| {
                        panic!("{name} has the anchor {anchor_name}, missing from `Anchor`")
                    });
                anchor_list.push((*anchor, point(value, anchor_name)));
            }
        }
        // The JSON object's key order is not ours to rely on: sort by our own order.
        anchor_list.sort_by_key(|(a, _)| Anchor::ALL.iter().position(|b| b == a));
        let anchors = anchor_list
            .iter()
            .map(|(a, p)| format!("(Anchor::{a:?}, {p})"))
            .collect::<Vec<_>>()
            .join(", ");
        let _ = writeln!(
            out,
            "    // {name}\n    GlyphMetrics::new({:?}, BBox {{ sw: {}, ne: {} }}, anchors(&[{anchors}])),",
            number(advance, name),
            point(&bbox["bBoxSW"], name),
            point(&bbox["bBoxNE"], name),
        );
    }
    out.push_str("];\n\n");

    // The engraving defaults: every numeric field, in the JSON's (alphabetical) order.
    out.push_str(
        "/// The engraving defaults of Bravura, in staff spaces (SMuFL `engravingDefaults`).\n\
         pub const ENGRAVING_DEFAULTS: EngravingDefaults = EngravingDefaults {\n",
    );
    let defaults = json["engravingDefaults"]
        .as_object()
        .expect("engravingDefaults is an object");
    let mut keys: Vec<&String> = defaults.keys().collect();
    keys.sort();
    for key in keys {
        let value = &defaults[key];
        if value.is_number() {
            let _ = writeln!(out, "    {}: {:?},", snake(key), number(value, key));
        }
    }
    out.push_str("};\n");
    rustfmt(&out)
}

#[test]
fn the_table_matches_bravura_json() {
    let committed = std::fs::read_to_string(table_path()).expect("src/smufl/table.rs exists");
    let expected = generate();
    assert!(
        committed == expected,
        "src/smufl/table.rs is not what Bravura.json and the glyph lists give: regenerate it with \
         `cargo test -p orchestra-notation-layout --test smufl_table -- --ignored`"
    );
}

#[test]
#[ignore = "rewrites src/smufl/table.rs: run by hand after changing Bravura.json or the lists"]
fn write_smufl_table() {
    std::fs::write(table_path(), generate()).expect("src/smufl/table.rs is writable");
}
