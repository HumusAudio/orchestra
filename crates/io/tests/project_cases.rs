// SPDX-License-Identifier: GPL-3.0-or-later

//! The project file, version 1, end to end (ADR-0029 S3, S5, S8, S12, S13; owner's choices
//! ADR-0029 I1–I10 of 2026-11-06).
//!
//! - **Round trips**: the "everything" document, the normal and the heavy score: bytes → document
//!   → bytes gives the same bytes, and the document has the same content, IDs and counter.
//! - **Layout**: deterministic, LF only, one record per line, the version first.
//! - **Refusals**: one case per kind (not a project, newer, compressed, syntax, unknown field,
//!   missing field, non-canonical values, a chord that is also a rest, an invalid document).
//! - **Tolerance**: a BOM and CRLF line endings are accepted.
//! - **Files**: saving over an existing file, no temporary file left, a missing file.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "test helpers: a failed unwrap, index or panic fails the test"
)]

#[path = "common/everything.rs"]
mod everything;
// The plain preset of the reference scores (ADR-0031): `plain(size, instruments)`.
use orchestra_test_scores::{Instruments, Size, plain};

use orchestra_core_model::{BarId, Document, DocumentError, EventId, GroupId, OttavaId, Violation};
use orchestra_io::{FORMAT_VERSION, LoadError, from_bytes, load, save, to_bytes};

/// Saves and loads a document, checking that nothing changes: same bytes after a second save,
/// same content, same description (IDs and counter included). Returns the bytes.
fn round_trip(doc: &Document) -> Vec<u8> {
    let bytes = to_bytes(doc).unwrap();
    let back = match from_bytes(&bytes) {
        Ok(back) => back,
        Err(e) => panic!("the saved document did not load: {e}"),
    };
    assert!(back.same_content(doc), "the loaded document differs");
    assert_eq!(back.to_parts(), doc.to_parts(), "the description differs");
    assert_eq!(to_bytes(&back).unwrap(), bytes, "a second save differs");
    bytes
}

/// The text of the "everything" document's file.
fn everything_text() -> String {
    String::from_utf8(to_bytes(&everything::everything()).unwrap()).unwrap()
}

/// Loads a modified text and returns the error.
fn refused(text: &str) -> LoadError {
    match from_bytes(text.as_bytes()) {
        Ok(_) => panic!("a modified file loaded"),
        Err(e) => e,
    }
}

/// Replaces the first occurrence of `from` (which must exist) in `text`.
fn edit(text: &str, from: &str, to: &str) -> String {
    assert!(text.contains(from), "{from:?} not in the file");
    text.replacen(from, to, 1)
}

#[test]
fn everything_round_trips() {
    round_trip(&everything::everything());
}

#[test]
fn the_scores_round_trip() {
    round_trip(&plain(Size::Normal, Instruments::WithEditing));
    round_trip(&plain(Size::Heavy, Instruments::Plain));
}

/// The layout of ADR-0029 S3 and ADR-0029 I9: the version first, LF only, a final newline, one
/// record per line.
#[test]
fn the_layout_is_one_record_per_line() {
    let text = everything_text();
    assert!(text.starts_with(&format!("{{\n  \"orchestra_format\": {FORMAT_VERSION},\n")));
    assert!(!text.contains('\r'));
    assert!(text.ends_with("}\n"));
    // The structural lists are expanded: every cell starts its own block, every list of events
    // opens on its own line.
    assert!(text.lines().any(|l| l.trim() == "\"bar\": 3,"));
    assert!(
        text.lines()
            .filter(|l| l.contains("\"events\""))
            .all(|l| l.trim() == "\"events\": [")
    );
    // Every event is one line: an event's line starts with its ID and holds its notes.
    let event_lines: Vec<&str> = text
        .lines()
        .filter(|l| l.trim_start().starts_with("{\"id\":") && l.contains("\"at\":"))
        .collect();
    assert_ne!(event_lines.len(), 0);
    for line in &event_lines {
        let line = line.trim().trim_end_matches(',');
        assert!(line.starts_with('{') && line.ends_with('}'), "{line}");
    }
    // The values of ADR-0029 S6 and ADR-0029 I4: pitches, note values, rationals.
    for needle in [
        "\"pitch\":\"E[-1/2]5\"",
        "\"value\":\"4\"",
        "\"rest\":\"bar\"",
        "\"ornament\":\"trill[1]\"",
        "\"ornament\":\"tremolo[3]\"",
        "\"tie\":\"let_ring\"",
        "\"meter\": \"4/4\"",
        "\"tolerance\": \"1/32\"",
        "\"tolerance\":\"25ms\"",
        "\"numbering\": \"same_as_first_lettered\"",
    ] {
        assert!(text.contains(needle), "{needle} missing");
    }
}

/// A BOM and CRLF line endings (a Windows editor or checkout) are accepted.
#[test]
fn a_bom_and_crlf_are_accepted() {
    let text = everything_text().replace('\n', "\r\n");
    let mut bytes = b"\xEF\xBB\xBF".to_vec();
    bytes.extend_from_slice(text.as_bytes());
    let doc = from_bytes(&bytes).unwrap();
    assert!(doc.same_content(&everything::everything()));
}

/// Not a project, a newer format, a compressed container.
#[test]
fn foreign_and_newer_files_are_refused() {
    assert_eq!(refused("hello"), LoadError::NotAProject);
    assert_eq!(refused("{\"written_by\": \"x\"}"), LoadError::NotAProject);
    let text = everything_text();
    // One version past the current one, whatever the current one is.
    let newer = FORMAT_VERSION + 1;
    assert_eq!(
        refused(&edit(
            &text,
            &format!("\"orchestra_format\": {FORMAT_VERSION}"),
            &format!("\"orchestra_format\": {newer}")
        )),
        LoadError::NewerFormat {
            found: Some(u64::from(newer)),
            supported: FORMAT_VERSION
        }
    );
    assert_eq!(
        from_bytes(b"PK\x03\x04anything").err(),
        Some(LoadError::NewerFormat {
            found: None,
            supported: FORMAT_VERSION
        })
    );
}

/// Errors of the JSON and of the schema come with their line.
#[test]
fn schema_errors_name_their_place() {
    let text = everything_text();
    // Invalid JSON.
    assert!(matches!(
        refused(&edit(&text, "\"bars\": [", "\"bars\": [,")),
        LoadError::Syntax { .. }
    ));
    // An unknown field, a missing required field, a wrong type, non-canonical values.
    for (from, to) in [
        ("\"pitch\":\"C4\"", "\"pitch\":\"C4\",\"colour\":\"red\""),
        ("\"staff\":16,", "\"staff\":16,\"colour\":\"red\","),
        ("\"bar\": 3,", "\"bar\": 3, \"colour\": 1,"),
        ("\"next_id\"", "\"next_idx\""),
        ("\"closed\":true", "\"closed\":1"),
        ("\"at\":\"1/4\"", "\"at\":\"2/8\""),
        ("\"pitch\":\"C4\"", "\"pitch\":\"B#3x\""),
        ("\"value\":\"4\"", "\"value\":\"quarter\""),
        ("\"meter\": \"4/4\"", "\"meter\": \"4/04\""),
    ] {
        let error = refused(&edit(&text, from, to));
        assert!(
            matches!(error, LoadError::Schema { line: Some(_), .. }),
            "{from} → {to}: {error:?}"
        );
    }
}

/// Content errors name the object: a chord that is also a rest, a meter-map entry on no bar.
#[test]
fn content_errors_name_the_object() {
    let text = everything_text();
    let error = refused(&edit(
        &text,
        "\"value\":\"4\",",
        "\"value\":\"4\",\"rest\":\"4\",",
    ));
    let LoadError::Schema {
        line: None,
        message,
        ..
    } = error
    else {
        panic!("{error:?}");
    };
    assert!(message.starts_with("event "), "{message}");
    let error = refused(&edit(
        &text,
        "\"uncounted\": [\n      ",
        "\"uncounted\": [\n      999999, ",
    ));
    assert!(
        matches!(error, LoadError::Schema { line: None, .. }),
        "{error:?}"
    );
    // Articulations out of the model's order, or repeated; two meter changes at one bar.
    for (from, to) in [
        ("[\"accent\",\"staccato\"]", "[\"staccato\",\"accent\"]"),
        (
            "[\"accent\",\"staccato\"]",
            "[\"accent\",\"accent\",\"staccato\"]",
        ),
        (
            "{\"bar\":9,\"meter\":\"6/8\",\"grouping\":\"3+3/8\"}",
            "{\"bar\":9,\"meter\":\"6/8\",\"grouping\":\"3+3/8\"},{\"bar\":9,\"meter\":\"3/4\"}",
        ),
    ] {
        let error = refused(&edit(&text, from, to));
        assert!(
            matches!(error, LoadError::Schema { line: None, .. }),
            "{from}: {error:?}"
        );
    }
}

/// An invalid document (two events of a voice overlapping) is refused by the model.
#[test]
fn an_invalid_document_is_refused() {
    let text = everything_text();
    // The flute's second note of bar 1 moved onto the first.
    let error = refused(&edit(
        &text,
        "\"at\":\"1/4\",\"staff\"",
        "\"at\":\"1/8\",\"staff\"",
    ));
    assert!(matches!(error, LoadError::Document(_)), "{error:?}");
    // The document's error is the source of the load error: the chain is not cut.
    assert!(std::error::Error::source(&error).is_some());
}

/// Ottava lines (version 2, F2.19c2a): an unknown sign or a missing field is a schema error with
/// its line; a line ending before it starts and two overlapping lines of one staff are refused by
/// the model; the same overlap moved to another staff loads. In the "everything" file the piano's
/// upper staff (16) has an 8va from bar 7 to the middle of bar 8, its lower staff (17) a 15mb.
#[test]
fn ottava_lines_are_read_strictly() {
    let text = everything_text();
    let line = "{\"id\":94,\"bar\":7,\"at\":\"0\",\"end_bar\":8,\"end_at\":\"1/2\",\"staff\":16,\"kind\":\"8va\"}";
    assert!(text.contains(line), "the file changed: update the test");
    for (from, to) in [
        ("\"kind\":\"8va\"", "\"kind\":\"9va\""),
        ("\"kind\":\"8va\"", "\"kind\":\"8VA\""),
        (",\"staff\":16,\"kind\":\"8va\"", ",\"kind\":\"8va\""),
    ] {
        let error = refused(&edit(&text, from, to));
        assert!(
            matches!(error, LoadError::Schema { line: Some(_), .. }),
            "{to}: {error:?}"
        );
    }
    // Backwards: from the middle of bar 8 to the start of bar 7.
    let backwards = line.replace(
        "\"bar\":7,\"at\":\"0\",\"end_bar\":8,\"end_at\":\"1/2\"",
        "\"bar\":8,\"at\":\"1/2\",\"end_bar\":7,\"end_at\":\"0\"",
    );
    // A second line on staff 16 inside the first (a fresh ID past the counter is refused, so it
    // takes the counter's next value, raised by one).
    let overlapping = format!(
        "{line},\n        {}",
        line.replace("\"id\":94", "\"id\":102")
            .replace("\"at\":\"0\"", "\"at\":\"1/4\"")
    );
    let modified = edit(&text, line, &backwards);
    assert_eq!(
        refused(&modified),
        LoadError::Document(DocumentError::OttavaNotForward)
    );
    let modified = edit(&text, line, &overlapping).replace("\"next_id\": 102", "\"next_id\": 103");
    assert_eq!(
        refused(&modified),
        LoadError::Document(DocumentError::Invalid(Violation::OttavaOverlap(
            OttavaId::from_raw(102).unwrap()
        )))
    );
    // A line listed under the piano but drawn on the flute's staff (22): the model keeps lines in
    // their staff's instrument, so the description is not the one it would write.
    let foreign = format!(
        "{line},\n        {}",
        line.replace("\"id\":94", "\"id\":102")
            .replace("\"staff\":16", "\"staff\":22")
    );
    let modified = edit(&text, line, &foreign).replace("\"next_id\": 102", "\"next_id\": 103");
    assert_eq!(
        refused(&modified),
        LoadError::Document(DocumentError::NotCanonical)
    );
    // A second line on staff 16 that only touches the first (it starts where the first ends,
    // the end being exclusive): it loads. It goes after the lower staff's 15mb, which starts
    // earlier: the list is sorted by start (and ID), as the model writes it.
    let lower = "{\"id\":95,\"bar\":7,\"at\":\"1/4\",\"end_bar\":9,\"end_at\":\"0\",\"staff\":17,\"kind\":\"15mb\"}";
    let touching = format!(
        "{lower},\n        {}",
        line.replace("\"id\":94", "\"id\":102").replace(
            "\"bar\":7,\"at\":\"0\",\"end_bar\":8,\"end_at\":\"1/2\"",
            "\"bar\":8,\"at\":\"1/2\",\"end_bar\":9,\"end_at\":\"0\""
        )
    );
    let modified = edit(&text, lower, &touching).replace("\"next_id\": 102", "\"next_id\": 103");
    let doc = from_bytes(modified.as_bytes()).unwrap();
    assert_eq!(doc.tracks()[0].instrument().ottavas().len(), 3);
}

/// Instrument groups (version 3, F2.20a2b1, ADR-0058): an unknown level or barline name, a
/// missing field, a bracket without its barlines and a sub-bracket with barlines of its own are
/// schema errors; a group naming no track, or breaking a rule of the groups, is refused by the
/// model with its typed error. In the "everything" file the flute is track 20 and the horn
/// track 24, under one bracket (98) with separate barlines and a sub-bracket of the flute (99).
#[test]
fn groups_are_read_strictly() {
    let text = everything_text();
    let bracket =
        "{\"id\":98,\"kind\":\"bracket\",\"first\":20,\"last\":24,\"barlines\":\"separate\"}";
    let sub = "{\"id\":99,\"kind\":\"sub_bracket\",\"first\":20,\"last\":20}";
    assert!(
        text.contains(bracket) && text.contains(sub),
        "the file changed: update the test"
    );
    for (from, to) in [
        (bracket, bracket.replace("\"bracket\"", "\"brace\"")),
        (bracket, bracket.replace("\"separate\"", "\"split\"")),
        (bracket, bracket.replace(",\"last\":24", "")),
        (bracket, bracket.replace(",\"barlines\":\"separate\"", "")),
        (sub, sub.replace('}', ",\"barlines\":\"joined\"}")),
    ] {
        let error = refused(&edit(&text, from, &to));
        assert!(matches!(error, LoadError::Schema { .. }), "{to}: {error:?}");
    }
    // The bracket's last track is no track of the document.
    let modified = edit(
        &text,
        bracket,
        &bracket.replace("\"last\":24", "\"last\":23"),
    );
    assert!(
        matches!(
            refused(&modified),
            LoadError::Document(DocumentError::UnknownTrack(_))
        ),
        "an unknown track loaded"
    );
    // The sub-bracket moved onto the horn and the piano (track 14), across two brackets.
    let modified = edit(&text, sub, &sub.replace("\"first\":20", "\"first\":14"));
    assert_eq!(
        refused(&modified),
        LoadError::Document(DocumentError::Invalid(Violation::SubBracketOutside(
            GroupId::from_raw(99).unwrap()
        )))
    );
    // The bracket stretched up over the piano's own bracket.
    let modified = edit(
        &text,
        bracket,
        &bracket.replace("\"first\":20", "\"first\":14"),
    );
    assert_eq!(
        refused(&modified),
        LoadError::Document(DocumentError::Invalid(Violation::GroupOverlap(
            GroupId::from_raw(98).unwrap()
        )))
    );
}

/// Forced breaks (version 4, F2.20a3b, ADR-0059): an unknown kind, a missing field, an unknown
/// field of a break or of the `layout` section are schema errors; a break on the first bar, two on
/// one bar, or one naming no bar are refused by the model with their typed errors. In the
/// "everything" file the first bar is 2, the page break (100) stands on bar 10 and the system
/// break (101) on bar 6.
#[test]
fn breaks_are_read_strictly() {
    let text = everything_text();
    let page = "{\"id\":100,\"bar\":10,\"kind\":\"page\"}";
    let system = "{\"id\":101,\"bar\":6,\"kind\":\"system\"}";
    assert!(
        text.contains(page) && text.contains(system) && text.contains("\"bars\": [\n      2,"),
        "the file changed: update the test"
    );
    for (from, to) in [
        (page, page.replace("\"page\"", "\"column\"")),
        (page, page.replace(",\"bar\":10", "")),
        (page, page.replace('}', ",\"bar_number\":4}")),
        (
            "\"layout\": {",
            "\"layout\": {\n    \"columns\": [],".to_owned(),
        ),
    ] {
        let error = refused(&edit(&text, from, &to));
        assert!(matches!(error, LoadError::Schema { .. }), "{to}: {error:?}");
    }
    let bar = |raw: u64| BarId::from_raw(raw).unwrap();
    for (to, expected) in [
        (
            page.replace("\"bar\":10", "\"bar\":2"),
            DocumentError::Invalid(Violation::BreakOnFirstBar(bar(2))),
        ),
        (
            page.replace("\"bar\":10", "\"bar\":6"),
            DocumentError::Invalid(Violation::TwoBreaksOnBar(bar(6))),
        ),
        (
            page.replace("\"bar\":10", "\"bar\":99"),
            DocumentError::UnknownBar(bar(99)),
        ),
    ] {
        assert_eq!(
            refused(&edit(&text, page, &to)),
            LoadError::Document(expected),
            "{to}"
        );
    }
}

/// The kinds of instrument (version 7, F2.22e1, ADR-0068): a name the format does not have is a
/// schema error, never read as "unknown"; without the field the kind is unknown and all the rest
/// is the same.
#[test]
fn instrument_kinds_are_read_strictly() {
    let text = everything_text();
    let error = refused(&edit(&text, "\"kind\": \"flute\"", "\"kind\": \"kazoo\""));
    assert!(matches!(error, LoadError::Schema { .. }), "{error:?}");
    let without = edit(&text, "\"kind\": \"flute\",", "");
    let doc = from_bytes(without.as_bytes()).unwrap();
    let mut parts = everything::everything().to_parts();
    parts.tracks[1].kind = None;
    assert_eq!(doc.to_parts(), parts);
}

/// Forced stem directions (version 6, F2.22c2b, ADR-0067): an unknown direction, a missing field
/// or an unknown field of a choice are schema errors; a choice on a rest, on an event the document
/// does not have, or out of event-ID order is refused by the model with its typed error. In the
/// "everything" file the chord 47 is forced up, the grace chord 51 and the chord 64 down; the
/// event 66 is a whole-bar rest.
#[test]
fn stems_are_read_strictly() {
    let text = everything_text();
    let first = "{\"event\":47,\"stem\":\"up\"}";
    let last = "{\"event\":64,\"stem\":\"down\"}";
    assert!(
        text.contains(first) && text.contains(last) && text.contains("{\"id\":66,"),
        "the file changed: update the test"
    );
    for to in [
        first.replace("\"up\"", "\"auto\""),
        first.replace(",\"stem\":\"up\"", ""),
        first.replace('}', ",\"voice\":1}"),
    ] {
        let error = refused(&edit(&text, first, &to));
        assert!(matches!(error, LoadError::Schema { .. }), "{to}: {error:?}");
    }
    let event = |raw: u64| EventId::from_raw(raw).unwrap();
    for (from, to, expected) in [
        (
            last,
            last.replace("64", "66"),
            DocumentError::Invalid(Violation::StemOnRest(event(66))),
        ),
        (
            last,
            last.replace("64", "9999"),
            DocumentError::UnknownEvent(event(9999)),
        ),
        (
            first,
            first.replace("47", "70"),
            DocumentError::NotCanonical,
        ),
    ] {
        assert_eq!(
            refused(&edit(&text, from, &to)),
            LoadError::Document(expected),
            "{to}"
        );
    }
}

/// Saving over an existing file replaces it, leaves no temporary file, and loads back.
#[test]
fn saving_replaces_the_file_safely() {
    let dir = orchestra_test_support::TempDir::new("io-test").unwrap();
    let path = dir.join("Song with spaces è.orchestra");
    std::fs::write(&path, b"old content").unwrap();
    let doc = everything::everything();
    save(&doc, &path).unwrap();
    assert!(load(&path).unwrap().same_content(&doc));
    let names: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(names.len(), 1, "a temporary file was left: {names:?}");
    let missing = dir.join("missing.orchestra");
    let error = load(&missing).unwrap_err();
    // The operating system's own code is kept, so the message is the system's, not just a kind.
    assert!(
        matches!(
            &error,
            LoadError::Io(failure)
                if failure.kind() == std::io::ErrorKind::NotFound
                    && failure.os_code().is_some()
                    && failure.path() == missing
        ),
        "{error:?}"
    );
    // The I/O failure is the source of the load error.
    assert!(std::error::Error::source(&error).is_some());
    assert!(error.to_string().contains("missing.orchestra"), "{error}");
}
