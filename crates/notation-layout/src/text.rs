// SPDX-License-Identifier: GPL-3.0-or-later

//! # Words in the score, shaped by the engraver (step F2.19d1, ADR-0057)
//!
//! The score prints a few words beside its symbols: *cresc.* and *dim.* before their dashes, the
//! words of a dynamic written as free text ("più", "subito", "dolce"). They are set in the score's
//! **text face**, Source Serif 4 Italic (`FaceId::SourceSerifItalic`, ADR-0057 ST1), at an em of
//! [`TEXT_EM`] staff spaces (ST3), and shaped **here**, with `orchestra-text` (kerning,
//! ligatures), so that the row measures their real extent when it places them (ST2).
//!
//! A shaped word becomes one [`ItemKind::TextGlyph`](crate::item::ItemKind::TextGlyph) per glyph:
//! the glyph's ID, its origin and its advance fit the 16 bytes of an item, so no string is kept
//! anywhere. The items' boxes use the face's [`TEXT_ASCENT`] and [`TEXT_DESCENT`] for every glyph:
//! never smaller than any letter of the words the score prints (checked by a test against the
//! font), and they need no font to compute.
//!
//! ## Why the words are not translated
//! *cresc.*, *dim.* and a dynamic's own words are notation, like *pp* or "8va": Italian musical
//! terms, or the user's own text, printed as written in every language (ADR-0057 ST4). They are
//! not interface messages, so they are not in the Fluent catalogues (CLAUDE.md §7).
//!
//! ## Cost
//! A [`Words`] is created once by whoever places rows and lent to every row (`line::place`); it
//! shapes each distinct word once and keeps it (see its documentation). A row without words never
//! touches it.

use orchestra_text::{FaceId, Faces, GlyphId, Shaper, TextLayout, TextStyle};

/// The score text's em, staff spaces (ADR-0057 ST3, owner's choice T6): its lower-case letters
/// then stand about as high as Bravura's dynamic letters. Provisional, tuned by eye.
pub const TEXT_EM: f32 = 2.2;

/// How far above the baseline a glyph of the text face can reach, as a fraction of the em: the
/// top of its tallest letters (accented capitals included), rounded up. Checked against the font
/// by `tests/text.rs` (measured on 2026-12-06: 0.874 em, the accented capitals).
pub const TEXT_ASCENT: f32 = 0.88;

/// How far below the baseline a glyph of the text face can reach, as a fraction of the em: the
/// bottom of its descenders (the tail of a *g*, *p*, *f*), rounded up. Checked against the font
/// (measured on 2026-12-06: 0.249 em).
pub const TEXT_DESCENT: f32 = 0.25;

/// The word before the dashes of a crescendo written as text (ADR-0057 ST4).
pub const CRESC: &str = "cresc.";

/// The word before the dashes of a diminuendo written as text (ADR-0057 ST4).
pub const DIM: &str = "dim.";

/// One glyph of a shaped word: its ID in the text face, its origin's x from the word's start and
/// its advance, staff spaces.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WordGlyph {
    /// The glyph's ID in the text face.
    pub id: u16,
    /// Its origin's x from the word's start, staff spaces.
    pub x: f32,
    /// Its advance, staff spaces.
    pub advance: f32,
}

/// The shaper of the score's words, owned by whoever places rows and kept between them (F2.19d1,
/// precision of ADR-0057 ST2): the faces (a cheap clone of reference-counted handles), the shaper
/// with its buffers and its shape plans, and a **cache** of the words already shaped.
///
/// # Why a cache
/// The score repeats a handful of words ("cresc.", "dim.", "dolce", "più"…) and redraws the same
/// rows many times (scrolling, zooming, an edit nearby). Shaping one is tens of thousands of
/// instructions; the benchmark gate measured a row of the full score at +21 % when every row made
/// its own shaper and shaped its words again (2026-12-06). With the cache each distinct word is
/// shaped once per `Words`, and a row then pays one lookup per word.
///
/// # Cost
/// The cache is a short vector searched linearly: a score uses a few dozen distinct words at most,
/// and a comparison of short strings is cheaper than hashing them.
pub struct Words {
    /// The bundled faces (a clone: `Faces` holds reference-counted handles).
    faces: Faces,
    /// The shaper (its buffers and shape plans kept between words and rows).
    shaper: Shaper,
    /// The layout it fills (kept between words).
    layout: TextLayout,
    /// The words already shaped, with their glyphs.
    cache: Vec<(Box<str>, Box<[WordGlyph]>)>,
    /// The width of a space of the text face, staff spaces (computed once).
    space: f32,
}

impl std::fmt::Debug for Words {
    /// The shaper has no `Debug` of its own, and its buffers say nothing to a reader of a test
    /// failure: the type and the number of words cached are printed.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Words")
            .field("cached", &self.cache.len())
            .finish_non_exhaustive()
    }
}

impl Words {
    /// A shaper of words with the faces `faces`, its cache empty. Allocates the shaper's buffers:
    /// meant to be created once by whoever places rows, not per row.
    #[must_use]
    pub fn new(faces: &Faces) -> Self {
        let space = faces
            .glyph_for_char(FaceId::SourceSerifItalic, ' ')
            .and_then(|id| faces.advance(FaceId::SourceSerifItalic, id, TEXT_EM).ok())
            .unwrap_or(TEXT_EM / 4.0);
        Self {
            faces: faces.clone(),
            shaper: Shaper::new(),
            layout: TextLayout::new(),
            cache: Vec::new(),
            space,
        }
    }

    /// The glyphs of `word`, shaped on one line in the text face at [`TEXT_EM`], from the cache
    /// when the word was shaped before; empty if the shaper refuses it (never for a word of the
    /// score: the size is valid and the text short). A glyph whose ID does not fit 16 bits
    /// (impossible in the bundled face) is left out.
    ///
    /// # Complexity
    /// O(w) string comparisons for the w words cached; the first time a word is met, O(n) in its
    /// characters to shape it, plus one advance lookup per glyph.
    pub fn shape(&mut self, word: &str) -> &[WordGlyph] {
        let index = if let Some(index) = self.cache.iter().position(|(w, _)| &**w == word) {
            index
        } else {
            let glyphs = self.shape_in(FaceId::SourceSerifItalic, word);
            self.cache.push((word.into(), glyphs.into_boxed_slice()));
            self.cache.len() - 1
        };
        self.cache.get(index).map_or(&[], |(_, glyphs)| &**glyphs)
    }

    /// Shapes `word` in `face` (see [`shape`](Self::shape)), without the cache.
    fn shape_in(&mut self, face: FaceId, word: &str) -> Vec<WordGlyph> {
        let style = TextStyle::new(face, TEXT_EM);
        if self
            .shaper
            .layout(&self.faces, word, style, None, &mut self.layout)
            .is_err()
        {
            return Vec::new();
        }
        let origin = self.layout.glyphs().first().map_or(0.0, |g| g.x);
        self.layout
            .glyphs()
            .iter()
            .filter_map(|g| {
                let id = u16::try_from(g.glyph.0).ok()?;
                let advance = self.advance(face, g.glyph);
                Some(WordGlyph {
                    id,
                    x: g.x - origin,
                    advance,
                })
            })
            .collect()
    }

    /// The glyphs of `text`, a run of an instrument's name without spaces, in the **upright** face
    /// at [`TEXT_EM`] (F2.22e3a). Not cached: names are shaped once when the score opens or one
    /// of them changes, and kept by whoever draws them (`crate::names`); a cache would only
    /// gather every text the user ever typed. O(n) in its characters.
    pub(crate) fn shape_upright(&mut self, text: &str) -> Vec<WordGlyph> {
        self.shape_in(FaceId::SourceSerifRegular, text)
    }

    /// The width of a space of the upright face, staff spaces. O(log n) in the face's characters.
    pub(crate) fn upright_space(&self) -> f32 {
        let face = FaceId::SourceSerifRegular;
        self.faces
            .glyph_for_char(face, ' ')
            .and_then(|id| self.faces.advance(face, id, TEXT_EM).ok())
            .unwrap_or(TEXT_EM / 4.0)
    }

    /// The width of a space between two words, staff spaces. O(1).
    #[must_use]
    pub const fn space(&self) -> f32 {
        self.space
    }

    /// The advance of a glyph of `face` at [`TEXT_EM`], staff spaces (0 if the size were
    /// refused, which it never is).
    fn advance(&self, face: FaceId, glyph: GlyphId) -> f32 {
        self.faces.advance(face, glyph, TEXT_EM).unwrap_or(0.0)
    }
}

/// The width of a shaped word: the last glyph's origin plus its advance. 0 for an empty word.
#[must_use]
pub fn width(glyphs: &[WordGlyph]) -> f32 {
    glyphs.last().map_or(0.0, |g| g.x + g.advance)
}
