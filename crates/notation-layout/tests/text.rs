// SPDX-License-Identifier: GPL-3.0-or-later

//! The score's text face against the constants the engraver uses without the font (F2.19d1,
//! ADR-0057): every glyph of the words the score prints stays inside `TEXT_ASCENT` and
//! `TEXT_DESCENT`, and those constants are not much larger than the tallest and deepest glyph (a box
//! far too large would push the words away from the staff for nothing).

use orchestra_notation_layout::text::{TEXT_ASCENT, TEXT_DESCENT, TEXT_EM, Words, width};
use orchestra_text::{FaceId, Faces, GlyphId};

/// The words the score prints today, and accented letters of the six languages' typical texts.
const SAMPLE: &str =
    "cresc. dim. più subito dolce poco a poco molto meno espress. sempre ÀÈÉÌÒÙ àèéìòù Äß gjpqyf";

#[test]
fn the_glyph_boxes_fit_the_constants() {
    let faces = Faces::bundled().expect("bundled faces");
    let mut words = Words::new(&faces);
    let (mut top, mut bottom) = (0.0_f32, 0.0_f32);
    for word in SAMPLE.split(' ') {
        let glyphs = words.shape(word);
        assert!(!glyphs.is_empty(), "{word}");
        assert!(width(glyphs) > 0.0);
        for g in glyphs {
            let b = faces
                .glyph_box(FaceId::SourceSerifItalic, GlyphId(u32::from(g.id)), TEXT_EM)
                .expect("valid size");
            if let Some(b) = b {
                top = top.min(b.top);
                bottom = bottom.max(b.bottom);
            }
        }
    }
    let (ascent, descent) = (-top / TEXT_EM, bottom / TEXT_EM);
    println!("ascent {ascent} em, descent {descent} em");
    assert!(
        ascent <= TEXT_ASCENT && TEXT_ASCENT - ascent < 0.1,
        "{ascent}"
    );
    assert!(
        descent <= TEXT_DESCENT && TEXT_DESCENT - descent < 0.1,
        "{descent}"
    );
}

#[test]
fn a_space_is_narrower_than_a_word() {
    let faces = Faces::bundled().expect("bundled faces");
    let mut words = Words::new(&faces);
    let space = words.space();
    assert!(space > 0.0 && space < width(words.shape("cresc.")));
}

/// A word is shaped once and then served from the cache (ADR-0057 ST2): the second answer is
/// identical, and the cache holds one entry per distinct word.
#[test]
fn words_are_shaped_once() {
    let faces = Faces::bundled().expect("bundled faces");
    let mut words = Words::new(&faces);
    let first = words.shape("cresc.").to_vec();
    let again = words.shape("cresc.").to_vec();
    assert_eq!(first, again);
    let _ = words.shape("dim.");
    let _ = words.shape("cresc.");
    assert!(format!("{words:?}").contains("cached: 2"), "{words:?}");
}
