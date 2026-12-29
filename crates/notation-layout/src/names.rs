// SPDX-License-Identifier: GPL-3.0-or-later

//! # The names of the instruments, left of the systems (step F2.22e3a, ADR-0068 AC1–AC7)
//!
//! A score names its instruments in the margin: the **full name** before the first system, the
//! **abbreviation** before every other (Gould, *Behind Bars*; Dorico's and MuseScore's default).
//! Both are the user's own texts, printed as written ([`Instrument::name`],
//! [`Instrument::abbreviation`]); an instrument without an abbreviation has nothing before the
//! later systems (AC2).
//!
//! ## Rules
//! - A score of **one instrument** shows no name and has no indentation (AC3).
//! - Each set of names (the first system's, the others') **indents** its systems by its widest
//!   name plus what stands between the names and the staves: [`NAME_GAP`] and the brackets and
//!   braces, which hang in the page's margin only when there are no names (AC4). A set without any
//!   text does not indent.
//! - A name wider than [`NAME_LIMIT`] of the line goes on in further lines, broken **between
//!   words**; a single word wider than that is broken between two letters, so the indentation can
//!   never eat the music (AC5).
//! - Names are aligned on the **right**, beside the brackets and braces, and centred on the height
//!   of the instrument's staves: a piano has one name, half way between its two (AC6).
//!
//! ## The face, and the accidentals in a name
//! Names are set **upright** (Source Serif 4 Regular) at the size of the score's words
//! ([`TEXT_EM`]). That face has no ♭, ♮ or ♯, which a name such as "Clarinet in B♭" needs: these
//! three are drawn with Bravura's accidentals, small, placed on the line as letters are.
//!
//! ## Cost
//! The names are shaped once when the score opens and again only when a name, a track or a group
//! changes ([`Names::new`], O(staves × groups + text)); drawing a system copies their glyphs, a few
//! dozen items.
//!
//! [`Instrument::name`]: orchestra_core_model::Instrument::name
//! [`Instrument::abbreviation`]: orchestra_core_model::Instrument::abbreviation

use orchestra_core_model::{Document, IdMap, StaffId};

use crate::item::{Item, ItemKind, SMALL_SCALE};
use crate::line::{PlacedRow, links};
use crate::smufl::Glyph;
use crate::text::{TEXT_EM, Words, width};

/// The gap between a name and what stands on its right (a brace, a bracket or the staves), staff
/// spaces. Provisional, tuned by eye.
pub const NAME_GAP: f32 = 1.0;

/// The widest a line of a name may be, as a part of the page's line (AC5).
pub const NAME_LIMIT: f32 = 0.25;

/// The distance between the baselines of two lines of one name, staff spaces. Provisional.
pub const NAME_LEADING: f32 = 1.1 * TEXT_EM;

/// The height of the upright face's capitals, staff spaces (0.67 em, the font's own `OS/2` value,
/// checked by `tests/names.rs`): a line is centred by its capitals, which every name starts with.
const CAPITALS: f32 = 0.67 * TEXT_EM;

/// The height of a staff, staff spaces.
const STAFF_HEIGHT: f32 = 4.0;

/// The space kept on each side of an accidental inside a name, staff spaces.
const ACCIDENTAL_SIDE: f32 = 0.1;

/// What one mark of a name draws.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Sign {
    /// A glyph of the upright face, by its ID.
    Letter(u16),
    /// A small accidental of Bravura, and how far above the line its origin stands, staff spaces.
    Accidental(Glyph, f32),
}

/// One mark of a line: what it draws, where, and how wide it is.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Mark {
    /// What it draws.
    sign: Sign,
    /// Its origin's x from the line's start, staff spaces.
    x: f32,
    /// Its advance, staff spaces.
    advance: f32,
}

/// One line of a name.
#[derive(Debug, Clone, Default, PartialEq)]
struct Line {
    /// Its marks, left to right.
    marks: Vec<Mark>,
    /// Its width, staff spaces.
    width: f32,
}

impl Line {
    /// Adds `other` after a gap of `gap` staff spaces. O(marks of `other`).
    fn append(&mut self, gap: f32, other: &Self) {
        let start = self.width + gap;
        self.marks.extend(other.marks.iter().map(|mark| Mark {
            x: start + mark.x,
            ..*mark
        }));
        self.width = start + other.width;
    }
}

/// The name of one instrument, laid out: the run of staves it stands beside, and its lines.
#[derive(Debug, Clone, PartialEq)]
struct Block {
    /// The instrument's first staff, an index into the row's staves.
    first: usize,
    /// Its last staff.
    last: usize,
    /// The lines, top to bottom; at least one.
    lines: Vec<Line>,
}

/// One set of names, as a system shows it: the full ones or the short ones.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RowNames {
    /// The instruments that have a text in this set, top to bottom.
    blocks: Vec<Block>,
    /// The left edge of the brackets and braces, staff spaces from the staves' start (0 or
    /// negative).
    columns: f32,
    /// How far the systems move right to make room, staff spaces.
    indent: f32,
}

impl RowNames {
    /// How far a system with these names starts to the right of the page's margin, staff spaces: 0
    /// without names. O(1).
    #[must_use]
    pub const fn indent(&self) -> f32 {
        self.indent
    }

    /// Adds the names to a placed row and moves its bars right by [`Self::indent`]. The names are
    /// items of the row's **first bar**, in the list of each instrument's first staff, like the
    /// brackets and braces they stand beside. A brace wider than the room kept for it moves this
    /// row's names left by the difference, into the margin, rather than touching them.
    ///
    /// O(items of the first bar + glyphs of the names + bars); nothing without names.
    pub fn draw(&self, row: &mut PlacedRow) {
        if self.blocks.is_empty() {
            return;
        }
        let tops = &row.staff_tops;
        if let Some(bar) = row.bars.first_mut() {
            let right = bar
                .items()
                .filter(|item| matches!(item.kind(), ItemKind::Brace))
                .map(|item| item.bounds().0)
                .fold(self.columns, f32::min)
                - NAME_GAP;
            for block in &self.blocks {
                let (Some(top), Some(bottom)) = (tops.get(block.first), tops.get(block.last))
                else {
                    continue;
                };
                // The middle of the instrument's staves, from its first staff's top line.
                let middle = f32::midpoint(bottom - top, STAFF_HEIGHT);
                #[expect(
                    clippy::cast_precision_loss,
                    reason = "a name has a handful of lines: exact in f32"
                )]
                let above = (block.lines.len().saturating_sub(1)) as f32 / 2.0 * NAME_LEADING;
                let mut baseline = middle - above + CAPITALS / 2.0;
                let Some(items) = bar.staff_mut(block.first) else {
                    continue;
                };
                for line in &block.lines {
                    let start = right - line.width;
                    items.extend(line.marks.iter().map(|mark| match mark.sign {
                        Sign::Letter(id) => {
                            Item::name_glyph(id, start + mark.x, baseline, mark.advance)
                        }
                        Sign::Accidental(glyph, rise) => {
                            Item::small_glyph(glyph, start + mark.x, baseline - rise, None)
                        }
                    }));
                    baseline += NAME_LEADING;
                }
            }
        }
        for bar in &mut row.bars {
            bar.x += self.indent;
        }
    }
}

/// The names of a score's instruments, laid out for its systems (see the module documentation).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Names {
    /// The full names, before the first system.
    first: RowNames,
    /// The abbreviations, before the others.
    rest: RowNames,
}

impl Names {
    /// Lays out the names of the instruments of `doc` beside `staves` (the staves of every row, in
    /// score order), for a page whose line is `line_width` staff spaces wide.
    #[must_use]
    pub fn new(doc: &Document, staves: &[StaffId], words: &mut Words, line_width: f32) -> Self {
        // One instrument needs no name (AC3).
        if doc.tracks().len() < 2 {
            return Self::default();
        }
        let positions: IdMap<StaffId, usize> =
            staves.iter().enumerate().map(|(k, s)| (*s, k)).collect();
        let columns = links(doc, staves).left_edge();
        let limit = line_width * NAME_LIMIT;
        let mut shaped = Shaped::new(words);
        let mut set = |text: fn(&orchestra_core_model::Instrument) -> &str| {
            let mut out = RowNames {
                columns,
                ..RowNames::default()
            };
            let mut widest = 0.0_f32;
            for track in doc.tracks() {
                let instrument = track.instrument();
                let mut rows = instrument
                    .staves()
                    .iter()
                    .filter_map(|staff| positions.get(&staff.id()).copied());
                let Some(first) = rows.next() else {
                    continue;
                };
                let last = rows.next_back().unwrap_or(first);
                let lines = break_name(text(instrument), &mut shaped, limit);
                if lines.is_empty() {
                    continue;
                }
                widest = lines.iter().map(|line| line.width).fold(widest, f32::max);
                out.blocks.push(Block { first, last, lines });
            }
            if !out.blocks.is_empty() {
                out.indent = widest + NAME_GAP - columns;
            }
            out
        };
        Self {
            first: set(orchestra_core_model::Instrument::name),
            rest: set(orchestra_core_model::Instrument::abbreviation),
        }
    }

    /// The full names, which the first system shows. O(1).
    #[must_use]
    pub const fn first(&self) -> &RowNames {
        &self.first
    }

    /// The abbreviations, which every other system shows. O(1).
    #[must_use]
    pub const fn rest(&self) -> &RowNames {
        &self.rest
    }

    /// The set shown by the system that starts at bar `first`. O(1).
    #[must_use]
    pub const fn of_system(&self, first: usize) -> &RowNames {
        if first == 0 { &self.first } else { &self.rest }
    }
}

/// The words of the names being laid out, each shaped once: a score repeats them ("Violin 1",
/// "Violin 2"; four horns), and shaping one is thousands of instructions. It lives only as long as one
/// [`Names::new`]. A vector searched linearly: a few dozen short words at most.
struct Shaped<'a> {
    /// The shaper.
    words: &'a mut Words,
    /// The words shaped so far.
    known: Vec<(String, Line)>,
    /// The width of a space, staff spaces.
    space: f32,
}

impl<'a> Shaped<'a> {
    /// No word shaped yet.
    fn new(words: &'a mut Words) -> Self {
        Self {
            space: words.upright_space(),
            words,
            known: Vec::new(),
        }
    }

    /// `word` on one line, shaped now or before. O(words known), plus O(characters) the first time.
    fn word(&mut self, word: &str) -> Line {
        if let Some((_, line)) = self.known.iter().find(|(known, _)| known == word) {
            return line.clone();
        }
        let line = shape_word(word, self.words);
        self.known.push((word.to_owned(), line.clone()));
        line
    }
}

/// `text` in lines at most `limit` staff spaces wide (AC5): as many words on each as fit, and a word
/// wider than a whole line broken between two letters. Empty for a text without words. A no-break
/// space does not separate words: it is drawn as the space it is. O(characters).
fn break_name(text: &str, shaped: &mut Shaped<'_>, limit: f32) -> Vec<Line> {
    let space = shaped.space;
    let mut lines: Vec<Line> = Vec::new();
    for word in text
        .split(|c: char| c.is_whitespace() && c != '\u{a0}')
        .filter(|word| !word.is_empty())
    {
        for piece in split_word(shaped.word(word), limit) {
            match lines.last_mut() {
                Some(line) if line.width + space + piece.width <= limit => {
                    line.append(space, &piece);
                }
                _ => lines.push(piece),
            }
        }
    }
    lines
}

/// The pieces of `word` at most `limit` wide: the word itself when it fits. It is cut only before a
/// mark that advances, so an accent drawn over a letter stays with it. O(marks).
fn split_word(word: Line, limit: f32) -> Vec<Line> {
    if word.width <= limit {
        return vec![word];
    }
    let mut out = Vec::new();
    let mut piece = Line::default();
    // Where the piece being filled starts in the word.
    let mut start = 0.0;
    for mark in word.marks {
        let end = mark.x + mark.advance;
        if end - start > limit && mark.advance > 0.0 && !piece.marks.is_empty() {
            out.push(std::mem::take(&mut piece));
            start = mark.x;
        }
        piece.marks.push(Mark {
            x: mark.x - start,
            ..mark
        });
        piece.width = piece.width.max(end - start);
    }
    out.push(piece);
    out
}

/// One word on one line: its letters shaped in the upright face, its accidentals from Bravura.
/// O(characters).
fn shape_word(word: &str, words: &mut Words) -> Line {
    let mut line = Line::default();
    let mut rest = word;
    while !rest.is_empty() {
        // The letters up to the next accidental, then the accidental itself.
        let at = rest.find(|c| accidental(c).is_some()).unwrap_or(rest.len());
        let (letters, after) = rest.split_at(at);
        if !letters.is_empty() {
            let glyphs = words.shape_upright(letters);
            line.append(
                0.0,
                &Line {
                    marks: glyphs
                        .iter()
                        .map(|glyph| Mark {
                            sign: Sign::Letter(glyph.id),
                            x: glyph.x,
                            advance: glyph.advance,
                        })
                        .collect(),
                    width: width(&glyphs),
                },
            );
        }
        let mut chars = after.chars();
        if let Some((glyph, rise)) = chars.next().and_then(accidental) {
            let advance = glyph.metrics().bbox.ne.x * SMALL_SCALE + ACCIDENTAL_SIDE;
            line.append(
                ACCIDENTAL_SIDE,
                &Line {
                    marks: vec![Mark {
                        sign: Sign::Accidental(glyph, rise),
                        x: 0.0,
                        advance,
                    }],
                    width: advance,
                },
            );
        }
        rest = chars.as_str();
    }
    line
}

/// Bravura's glyph for an accidental character the text face lacks, and how far above the line its
/// origin stands: a flat stands on the line like the letter it resembles, a natural and a sharp are
/// centred on the capitals. `None` for any other character. O(1).
fn accidental(c: char) -> Option<(Glyph, f32)> {
    match c {
        '\u{266d}' => {
            let glyph = Glyph::AccidentalFlat;
            Some((glyph, -glyph.metrics().bbox.sw.y * SMALL_SCALE))
        }
        '\u{266e}' => Some((Glyph::AccidentalNatural, CAPITALS / 2.0)),
        '\u{266f}' => Some((Glyph::AccidentalSharp, CAPITALS / 2.0)),
        _ => None,
    }
}
