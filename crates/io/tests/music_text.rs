// SPDX-License-Identifier: GPL-3.0-or-later

//! The text of copied music (ADR-0070 CP11, SCALETTA F2C.01c): round trips of everything the model can
//! hold, the sample that pins the version, and texts that are not ours, are of another version, cut,
//! or corrupted, which must never panic nor leave an invalid document after a paste.

#![expect(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "test helpers: a failed unwrap or index fails the test"
)]

#[path = "common/everything.rs"]
mod everything;

use std::sync::{Arc, OnceLock};

use orchestra_core_model::{
    BarCell, BarRange, Command, Document, Editor, Fragment, PastePlace, Selected, Selection,
};
use orchestra_core_time::{BarIndex, Duration};
use orchestra_io::music_text::{
    MAX_MUSIC_TEXT_BYTES, MUSIC_TEXT_VERSION, MusicTextError, from_text, is_music, to_text,
};
use proptest::prelude::*;

/// The sample of version 1, written by the first program that had it.
const SAMPLE: &str = include_str!("golden/music-v1/range.json");

/// Every fragment that can be copied from the document that holds one of everything: every range of
/// bars on every run of staves, and every single event.
fn fragments(doc: &Document) -> Vec<Fragment> {
    let bars = doc.bars().ids();
    let staves: Vec<_> = doc
        .tracks()
        .iter()
        .flat_map(|track| track.instrument().staves())
        .map(orchestra_core_model::Staff::id)
        .collect();
    let mut selections = Vec::new();
    for (i, &top) in staves.iter().enumerate() {
        for &bottom in &staves[i..] {
            for (j, &first) in bars.iter().enumerate() {
                for &last in &bars[j..] {
                    selections.push(Selection::Range(BarRange {
                        anchor: BarCell {
                            staff: top,
                            bar: first,
                        },
                        focus: BarCell {
                            staff: bottom,
                            bar: last,
                        },
                    }));
                }
            }
        }
    }
    for track in doc.tracks() {
        for voice in track.instrument().voices() {
            for &bar in bars {
                for placed in doc.events(voice.id(), bar).unwrap() {
                    let event = Selected::Event(placed.event().id());
                    selections.push(Selection::Objects(vec![event]));
                }
            }
        }
    }
    selections
        .iter()
        .filter_map(|selection| Fragment::copy(doc, selection).ok())
        .collect()
}

/// The fragment with the longest text: the sample's, and the one the other tests spoil. Found once.
fn largest() -> (Fragment, String) {
    static LARGEST: OnceLock<(Fragment, String)> = OnceLock::new();
    LARGEST
        .get_or_init(|| {
            fragments(&everything::everything())
                .into_iter()
                .map(|fragment| {
                    let text = to_text(&fragment).unwrap();
                    (fragment, text)
                })
                .max_by_key(|(_, text)| text.len())
                .unwrap()
        })
        .clone()
}

#[test]
fn every_fragment_comes_back_the_same() {
    let all = fragments(&everything::everything());
    assert!(all.iter().any(|f| f.bars().is_some()));
    assert!(all.iter().any(|f| f.bars().is_none()));
    // What the document holds is really there, so the round trip says something.
    assert!(all.iter().any(|f| !f.slurs.is_empty()));
    assert!(all.iter().any(|f| !f.dynamics.is_empty()));
    assert!(all.iter().any(|f| !f.hairpins.is_empty()));
    for fragment in all {
        let text = to_text(&fragment).unwrap();
        assert!(text.starts_with("{\"orchestra_music\":1,"));
        assert!(
            !text.contains('\n'),
            "one line, whatever the system's line ends"
        );
        assert!(is_music(&text));
        assert_eq!(from_text(&text).unwrap(), fragment);
    }
}

/// The sample fails when the text changes: [`MUSIC_TEXT_VERSION`] must grow, and the sample be written
/// again in a folder of that version.
#[test]
fn the_sample_pins_the_version() {
    assert_eq!(MUSIC_TEXT_VERSION, 1);
    let (fragment, text) = largest();
    assert_eq!(text, SAMPLE.trim_end());
    assert_eq!(from_text(SAMPLE).unwrap(), fragment);
}

#[test]
fn other_texts_are_told_apart() {
    for text in ["", "Violin", "{}", "[1,2]", "{\"orchestra_format\":9}"] {
        assert!(!is_music(text));
        assert_eq!(from_text(text), Err(MusicTextError::NotMusic), "{text}");
    }
    let newer = "{\"orchestra_music\":2,\"verses\":[]}";
    assert!(is_music(newer));
    assert_eq!(
        from_text(newer),
        Err(MusicTextError::OtherVersion { found: 2 })
    );
    let huge = " ".repeat(MAX_MUSIC_TEXT_BYTES + 1);
    assert!(matches!(
        from_text(&huge),
        Err(MusicTextError::TooLarge { .. })
    ));
}

#[test]
fn broken_records_are_refused() {
    let head = "{\"orchestra_music\":1,";
    for rest in [
        // Neither a passage nor a range, both, an unknown field, a missing one.
        "\"staves\":[]}",
        "\"length\":\"1\",\"bars\":[\"1\"],\"staves\":[]}",
        "\"length\":\"1\",\"staves\":[],\"title\":\"x\"}",
        "\"length\":\"1\"}",
        // A duration not in its one spelling; a whole-bar rest without its length; an event that is
        // nothing; a rest with a grace; articulations out of order; a tuplet of nothing.
        "\"length\":\"2/2\",\"staves\":[]}",
        "\"length\":\"1\",\"staves\":[[{\"events\":[{\"at\":\"0\",\"rest\":\"bar\"}]}]]}",
        "\"length\":\"1\",\"staves\":[[{\"events\":[{\"at\":\"0\"}]}]]}",
        "\"length\":\"1/4\",\"staves\":[[{\"events\":[{\"at\":\"0\",\"rest\":\"4\",\"articulations\":[\"staccato\"]}]}]]}",
        "\"length\":\"1/4\",\"staves\":[[{\"events\":[{\"at\":\"0\",\"value\":\"4\",\"notes\":[],\"articulations\":[\"staccato\",\"staccato\"]}]}]]}",
        "\"length\":\"1/4\",\"staves\":[[{\"tuplets\":[{\"actual\":0,\"normal\":0,\"unit\":\"8\",\"bracket\":\"auto\",\"number\":\"actual\"}],\"events\":[]}]]}",
    ] {
        let text = format!("{head}{rest}");
        assert!(
            matches!(from_text(&text), Err(MusicTextError::Unreadable { .. })),
            "{text}"
        );
    }
}

#[test]
fn every_cut_text_is_refused() {
    let (_, text) = largest();
    for (end, _) in text.char_indices() {
        assert!(from_text(text.get(..end).unwrap()).is_err(), "cut at {end}");
    }
}

/// Pastes `fragment` in the first bar of a copy of the document it came from: the paste is carried out
/// and the document valid, or it is refused and nothing changed.
fn paste(fragment: Fragment) {
    let doc = everything::everything();
    let at = PastePlace {
        staff: doc.tracks()[0].instrument().staves()[0].id(),
        rank: 0,
        bar: doc.bars().id_at(BarIndex::new(0)).unwrap(),
        offset: Duration::ZERO,
    };
    let mut editor = Editor::new(doc.clone());
    let fragment = Arc::new(fragment);
    match editor.execute(&Command::Paste { at, fragment }) {
        Ok(_) => assert_eq!(editor.document().validate(), Ok(())),
        Err(_) => assert!(editor.document().same_content(&doc)),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Bytes changed anywhere: refused, or music that the model pastes or refuses.
    #[test]
    fn corruption_never_panics(
        changes in proptest::collection::vec((any::<prop::sample::Index>(), 0x20_u8..0x7F), 1..4),
    ) {
        let (_, text) = largest();
        let mut bytes = text.into_bytes();
        for (at, byte) in changes {
            let i = at.index(bytes.len());
            bytes[i] = byte;
        }
        if let Ok(text) = String::from_utf8(bytes)
            && let Ok(fragment) = from_text(&text)
        {
            paste(fragment);
        }
    }

    /// One number of the text replaced with another: places that do not exist, other times and values.
    #[test]
    fn wrong_numbers_never_panic(at in any::<prop::sample::Index>(), number in "[0-9]{1,20}") {
        let (_, text) = largest();
        let digits: Vec<usize> = text
            .char_indices()
            .filter(|(_, c)| c.is_ascii_digit())
            .map(|(i, _)| i)
            .collect();
        let i = digits[at.index(digits.len())];
        let text = format!(
            "{}{number}{}",
            text.get(..i).unwrap(),
            text.get(i + 1..).unwrap()
        );
        if let Ok(fragment) = from_text(&text) {
            paste(fragment);
        }
    }
}
