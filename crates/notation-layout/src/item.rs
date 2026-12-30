// SPDX-License-Identifier: GPL-3.0-or-later

//! # Engraved items: what the engraver hands to the interface
//!
//! An [`Item`] is one thing to draw: a SMuFL glyph at a point, or a straight line of a known kind
//! (a staff line, a stem, a barline…). Every stage of ADR-0056 produces lists of them, and `ui`
//! turns them into drawing commands (decisions P1–P3 of F2.17b).
//!
//! ## Why 16 bytes, and how (ADR-0056 EG9, P1)
//! A heavy score has hundreds of thousands of items; the prototype's 40-byte items made its caches
//! 107 MB. An item here is exactly 16 bytes (checked by a test):
//!
//! | field | bytes | meaning |
//! |---|---|---|
//! | `target` | 8 | the model ID the item stands for, or none (`Option<NonZeroU64>`: 0 is "none", so the option costs nothing) |
//! | `x`, `y` | 2 + 2 | position in [`UNITS_PER_SPACE`]-ths of a staff space (`i16`: ±128 staff spaces) |
//! | `extent` | 2 | the glyph's index in [`Glyph::ALL`], or the line's length in the same units (`u16`: up to 256 staff spaces) |
//! | `kind` | 1 | what the item is ([`ItemKind`]) |
//! | `rise` | 1 | a beam's rise from its start to its end, in [`RISE_PER_SPACE`]-ths of a staff space (`i8`: ±8 staff spaces); 0 for everything else |
//!
//! A line needs no thickness field: its kind decides it, from Bravura's engraving defaults
//! ([`ItemKind::thickness`]), so a staff line is always as thick as the font's designer intended.
//!
//! ## Why integers (ADR-0056 EG8)
//! Positions are computed in `f32` and stored rounded to 1/256 of a staff space (at a typical
//! 7 px staff space, 0.03 px: far below what a screen or a printer can show). Integers compare
//! and hash exactly, and are identical on every platform by construction, which the cross-platform
//! golden tests of EG8 rely on. Coordinates are **local** (to a cell, a primitive or a system):
//! ±128 staff spaces is ample for a bar or a system, never meant for a whole score.
//!
//! ## Axes (P2)
//! x grows to the right, **y grows downwards** (as on screen and in `ui`), and y = 0 is the top
//! line of the staff, so the five lines are at y = 0, 1, 2, 3 and 4 staff spaces. SMuFL's metadata
//! uses y upwards ([`crate::smufl`]): the conversion happens only where a glyph is placed.

use std::num::NonZeroU64;

use orchestra_invariant::some_or;

use crate::smufl::{ENGRAVING_DEFAULTS, Glyph};

/// How many item units make one staff space: positions and lengths are stored in 1/256 of a
/// staff space.
pub const UNITS_PER_SPACE: f32 = 256.0;

/// The scale of small items: grace notes, their accidentals, flags and slashes (F2.19a3, owner's
/// choice). 0.7 is LilyPond's grace size (font-size −3, 2^(−3/6) ≈ 0.71) and MuseScore's (70 %).
pub const SMALL_SCALE: f32 = 0.7;

/// How many rise units make one staff space: a beam's rise is stored in 1/16 of a staff space
/// (step F2.18c1, decision B1). At a usual 7 px staff space a unit is under half a pixel, and the
/// stems are computed from the **stored** rise, so they meet the beam exactly whatever the
/// rounding.
pub const RISE_PER_SPACE: f32 = 16.0;

/// Converts staff spaces to item units, rounding to the nearest unit (halves away from zero,
/// `f32::round`, the same on every platform). Values beyond the `i16` range saturate: a primitive
/// never produces them (its coordinates are a few staff spaces), and saturating keeps a mistake
/// visible on screen instead of wrapping to the other side.
#[must_use]
pub fn to_units(spaces: f32) -> i16 {
    // `as` from a float saturates at the integer type's bounds and maps NaN to 0 (Rust's defined
    // semantics), which is exactly the behaviour documented above.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "saturating float-to-int conversion is the documented intent"
    )]
    let units = (spaces * UNITS_PER_SPACE).round() as i16;
    units
}

/// Converts item units back to staff spaces (exact: every `i16` is an `f32`).
#[must_use]
pub fn to_spaces(units: i16) -> f32 {
    f32::from(units) / UNITS_PER_SPACE
}

/// What an item is. One byte. A glyph, or a straight line whose kind fixes its direction and its
/// thickness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
#[non_exhaustive]
pub enum ItemKind {
    /// A SMuFL glyph; its origin (SMuFL's: baseline, left edge) is at the item's point.
    Glyph,
    /// A staff line: horizontal, from the item's point to the right.
    StaffLine,
    /// A ledger line: horizontal, from the item's point to the right.
    LedgerLine,
    /// A stem: vertical, from the item's point downwards.
    Stem,
    /// A thin barline: vertical, from the item's point downwards.
    ThinBarline,
    /// A thick barline (final and repeat barlines): vertical, from the item's point downwards.
    ThickBarline,
    /// A beam: a thick sloped line whose **centre line** runs from the item's point, `length` to
    /// the right and `rise` down (negative: up); its thickness is Bravura's beam thickness, half
    /// on each side of the centre line (step F2.18c1).
    Beam,
    /// A SMuFL glyph turned a quarter turn **anticlockwise** around its origin, which is at the
    /// item's point: what runs to the right in the font runs upwards on the page (step F2.19a1).
    ///
    /// SMuFL draws the segments of an arpeggio's wavy line horizontally, for the engraver to turn;
    /// our drawing layer has no rotation (ADR-0039: a transform is a scale and an offset), so `ui`
    /// turns the glyph's outline itself, point by point, and fills it as a path. A point (gx, gy)
    /// of the glyph (SMuFL axes, y up) lands at (x − gy, y − gx) in ours (y down).
    GlyphUpwards,
    /// A thin horizontal bracket line (a non-arpeggio bracket's hooks; later, tuplet brackets),
    /// from the item's point to the right; Bravura's tuplet bracket thickness (step F2.19a1).
    BracketHorizontal,
    /// A thin vertical bracket line (a non-arpeggio bracket), from the item's point downwards.
    BracketVertical,
    /// A small beam (grace notes, F2.19a3): like [`ItemKind::Beam`], [`SMALL_SCALE`] times as
    /// thick.
    SmallBeam,
    /// A tie curving **upwards** (F2.19b1): from the item's point, `length` to the right and
    /// `rise` down to its other end (as a beam stores them), bulging up by [`tie_height`] of its
    /// length. `ui` fills it as a crescent, Bravura's tie thickness at its ends and middle.
    TieAbove,
    /// A tie curving downwards: as [`ItemKind::TieAbove`], bulging down.
    TieBelow,
    /// A slur curving upwards (F2.19b2): its ends as a tie's (start, `length`, `rise`); its height
    /// is free, held by the [`ItemKind::SlurPeak`] item that always follows it (owner's choice:
    /// two items per slur, so a slur can bend over the notes under it).
    SlurAbove,
    /// A slur curving downwards: as [`ItemKind::SlurAbove`].
    SlurBelow,
    /// The highest (or lowest) point of the slur before it: the middle of its centre line, at the
    /// item's point. Draws nothing by itself.
    SlurPeak,
    /// One side of a hairpin (F2.19c1): a thin straight line from the item's point, `length` to
    /// the right and `rise` down (negative: up), stored and drawn like a beam (a parallelogram
    /// with vertical ends) but with Bravura's hairpin thickness. A hairpin is two of them per bar
    /// it crosses: one line per bar keeps every length and every x far inside the item's range
    /// however long the hairpin, and the lines of consecutive bars meet end to end.
    HairpinLine,
    /// One dash of an ottava line's dashed line (F2.19c2b): horizontal, from the item's point to
    /// the right, Bravura's octave line thickness. One item **per dash** (owner's choice P6): our
    /// drawing layer has no dashed stroke, and placing every dash here keeps the pattern regular
    /// across barlines and rows, while `ui` draws each one as any other line.
    OttavaDash,
    /// The hook at the end of an ottava line (F2.19c2b): vertical, from the item's point
    /// downwards, Bravura's octave line thickness. For a line below the staff the item starts at
    /// the hook's upper end, so it is still drawn downwards.
    OttavaHook,
    /// A glyph of the score's **text face** (ADR-0057: Source Serif 4 Italic), its origin (on the
    /// baseline, at its left edge) at the item's point, at [`crate::text::TEXT_EM`] staff spaces
    /// per em (F2.19d1). `extent` holds the glyph's ID in that face (a font has at most 65 535
    /// glyphs: exactly the field's range) and `rise` its advance in 1/16 staff space, so its box is
    /// known without the font ([`Item::bounds`]). Words are shaped by the row, one item per glyph.
    TextGlyph,
    /// A glyph of an **instrument's name** (F2.22e3a, ADR-0068 AC6): exactly as
    /// [`ItemKind::TextGlyph`], but its ID is in the upright face, Source Serif 4 Regular.
    NameGlyph,
    /// One dash of the dashed line after a *cresc.* or *dim.* (F2.19d1): horizontal, from the
    /// item's point to the right, Bravura's hairpin thickness.
    HairpinDash,
    /// The brace joining the staves of one instrument (F2.20a2a2, choice E1): SMuFL's `brace`
    /// glyph scaled **as a whole** so that its ink runs from the item's point downwards, `extent`
    /// long (in item units, like a line's length: up to 256 staff spaces). The item's x is the
    /// glyph's left edge. Bravura draws the brace one staff tall (about 4 staff spaces, 0.28
    /// wide); scaled to a piano's two staves and the space between, about 14 staff spaces, it is
    /// about one staff space wide, the width engravers give a piano's brace. `ui` draws the
    /// glyph's outline as a path at that scale (the drawing layer has glyph runs at one size each,
    /// and a brace is one per system).
    Brace,
    /// One piece of a bracket's thick line (F2.20a2b2, ADR-0058, choice H2): vertical, from the
    /// item's point downwards, Bravura's bracket thickness (0.5 staff space). A bracket is drawn
    /// as one piece per staff it spans, each from that staff's top line down to the next staff's
    /// (the last to its own bottom line), like the barlines joined across staves (ADR-0056 R54):
    /// so no item is ever as tall as a whole system. Its two ends are glyphs
    /// ([`Glyph::BracketTop`], [`Glyph::BracketBottom`]).
    Bracket,
    /// One piece of a sub-bracket's vertical line (F2.20a2b2): vertical, from the item's point
    /// downwards, Bravura's sub-bracket thickness (0.16 staff space); one piece per staff, as
    /// [`ItemKind::Bracket`].
    SubBracket,
    /// A sub-bracket's square end (F2.20a2b2): horizontal, from the item's point to the right,
    /// Bravura's sub-bracket thickness; it runs from the sub-bracket's line to the line at the
    /// start of the row, across the bracket (Dorico's default).
    SubBracketHook,
}

/// The height of a tie's curve, staff spaces, from its length (F2.19b1, owner's choice: the height
/// is not stored, it follows from the length). LilyPond's rule for ties: `h = limit · 2/π ·
/// atan(π/2 · ratio/limit · length)`, with its `height-limit` 1.0 and `ratio` 0.333: about a third
/// of a short tie's length, never more than one staff space.
#[must_use]
pub fn tie_height(length: f32) -> f32 {
    const LIMIT: f32 = 1.0;
    const RATIO: f32 = 0.333;
    let k = std::f32::consts::FRAC_PI_2 * RATIO / LIMIT;
    LIMIT * std::f32::consts::FRAC_2_PI * (k * length.max(0.0)).atan()
}

impl ItemKind {
    /// Whether a line of this kind runs horizontally (else vertically). `false` for a glyph.
    #[must_use]
    pub const fn is_horizontal(self) -> bool {
        matches!(
            self,
            Self::StaffLine
                | Self::LedgerLine
                | Self::BracketHorizontal
                | Self::OttavaDash
                | Self::HairpinDash
                | Self::SubBracketHook
        )
    }

    /// The thickness of a line of this kind, staff spaces, from Bravura's engraving defaults;
    /// 0 for a glyph. A line is centred on its item's coordinate across its direction (a staff
    /// line at y = 0 covers y = −0.065 … 0.065).
    #[must_use]
    pub const fn thickness(self) -> f32 {
        match self {
            Self::Glyph | Self::GlyphUpwards | Self::TextGlyph | Self::NameGlyph | Self::Brace => {
                0.0
            }
            Self::StaffLine => ENGRAVING_DEFAULTS.staff_line_thickness,
            Self::LedgerLine => ENGRAVING_DEFAULTS.leger_line_thickness,
            Self::Stem => ENGRAVING_DEFAULTS.stem_thickness,
            Self::ThinBarline => ENGRAVING_DEFAULTS.thin_barline_thickness,
            Self::ThickBarline => ENGRAVING_DEFAULTS.thick_barline_thickness,
            Self::Beam => ENGRAVING_DEFAULTS.beam_thickness,
            Self::BracketHorizontal | Self::BracketVertical => {
                ENGRAVING_DEFAULTS.tuplet_bracket_thickness
            }
            Self::SmallBeam => ENGRAVING_DEFAULTS.beam_thickness * SMALL_SCALE,
            Self::HairpinLine | Self::HairpinDash => ENGRAVING_DEFAULTS.hairpin_thickness,
            Self::OttavaDash | Self::OttavaHook => ENGRAVING_DEFAULTS.octave_line_thickness,
            Self::Bracket => ENGRAVING_DEFAULTS.bracket_thickness,
            Self::SubBracket | Self::SubBracketHook => ENGRAVING_DEFAULTS.sub_bracket_thickness,
            // A tie's or a slur's thickness varies along it: its middle's, the widest.
            Self::TieAbove | Self::TieBelow => ENGRAVING_DEFAULTS.tie_midpoint_thickness,
            Self::SlurAbove | Self::SlurBelow | Self::SlurPeak => {
                ENGRAVING_DEFAULTS.slur_midpoint_thickness
            }
        }
    }
}

/// What an item draws, decoded: see [`Item::shape`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A glyph, with its origin at the item's point.
    Glyph(Glyph),
    /// A glyph turned a quarter turn anticlockwise around its origin, at the item's point (see
    /// [`ItemKind::GlyphUpwards`]).
    GlyphUpwards(Glyph),
    /// A slur's ends (F2.19b2): from the item's point, `length` to the right and `rise` down;
    /// its middle is the [`Shape::SlurPeak`] of the next item.
    Slur {
        /// Whether it curves upwards.
        above: bool,
        /// Horizontal length, staff spaces.
        length: f32,
        /// Vertical change from start to end, staff spaces, downwards.
        rise: f32,
    },
    /// The middle point of the slur before it, at the item's point.
    SlurPeak,
    /// A tie from the item's point, `length` to the right and `rise` down to its other end,
    /// bulging up (`above`) or down by [`tie_height`] of its length (F2.19b1).
    Tie {
        /// Whether it curves upwards.
        above: bool,
        /// Horizontal length, staff spaces.
        length: f32,
        /// Vertical change from start to end, staff spaces, downwards.
        rise: f32,
    },
    /// A line of `kind`, `length` staff spaces long from the item's point (to the right for a
    /// horizontal kind, downwards for a vertical one).
    Line {
        /// The kind of line: direction and thickness.
        kind: ItemKind,
        /// Length, staff spaces.
        length: f32,
    },
    /// A glyph of the score's text face (F2.19d1), its origin at the item's point.
    TextGlyph {
        /// Whether it belongs to the upright face (an instrument's name, F2.22e3a) rather than the
        /// italic one (every other word).
        upright: bool,
        /// The glyph's ID in the text face.
        id: u16,
        /// Its advance, staff spaces (rounded to 1/16).
        advance: f32,
    },
    /// A brace (F2.20a2a2): SMuFL's `brace` glyph scaled by `scale` (the same across and down),
    /// its ink from the item's point down `height` staff spaces, its left edge at the item's x.
    Brace {
        /// The ink's height, staff spaces.
        height: f32,
        /// The glyph's scale: `height` over Bravura's brace height.
        scale: f32,
    },
    /// A beam: its centre line from the item's point, `length` staff spaces to the right and
    /// `rise` staff spaces down (negative: up); thickness its kind's ([`ItemKind::Beam`],
    /// [`ItemKind::SmallBeam`], or [`ItemKind::HairpinLine`] for a hairpin's side).
    Beam {
        /// Horizontal length, staff spaces.
        length: f32,
        /// Vertical change from start to end, staff spaces, downwards.
        rise: f32,
    },
}

/// One engraved thing to draw, in 16 bytes (see the module docs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Item {
    /// The model object it stands for (an event, a note, a bar…), for hit testing and selection.
    target: Option<NonZeroU64>,
    /// x, item units (1/256 staff space), local coordinates.
    x: i16,
    /// y, item units, downwards, local coordinates.
    y: i16,
    /// The glyph's index in `Glyph::ALL`, or the line's length in item units.
    extent: u16,
    /// What the item is.
    kind: ItemKind,
    /// A beam's, tie's, slur's or hairpin line's rise in 1/16 staff space; for a glyph, 1 when it
    /// is drawn at [`SMALL_SCALE`] (F2.19a3) and 0 otherwise; a text glyph's advance in 1/16 staff
    /// space (F2.19d1); 0 for every other kind (it uses the last free byte).
    rise: i8,
}

impl Item {
    /// A glyph with its SMuFL origin at (`x`, `y`) staff spaces.
    #[must_use]
    pub fn glyph(glyph: Glyph, x: f32, y: f32, target: Option<NonZeroU64>) -> Self {
        // The discriminant is the glyph's index in `Glyph::ALL` (see `smufl`): at most a few
        // hundred, so it always fits a `u16`.
        let index = glyph as u16;
        Self {
            target,
            x: to_units(x),
            y: to_units(y),
            extent: index,
            kind: ItemKind::Glyph,
            rise: 0,
        }
    }

    /// A glyph drawn at [`SMALL_SCALE`] (a grace note's notehead, accidental, flag or slash),
    /// with its SMuFL origin at (`x`, `y`) staff spaces; its metrics scale with it (F2.19a3).
    #[must_use]
    pub fn small_glyph(glyph: Glyph, x: f32, y: f32, target: Option<NonZeroU64>) -> Self {
        Self {
            rise: 1,
            ..Self::glyph(glyph, x, y, target)
        }
    }

    /// The scale a glyph is drawn at: [`SMALL_SCALE`] for a small glyph, 1 otherwise (lines and
    /// beams always 1: their kind holds their thickness).
    #[must_use]
    pub fn scale(&self) -> f32 {
        if matches!(self.kind, ItemKind::Glyph) && self.rise == 1 {
            SMALL_SCALE
        } else {
            1.0
        }
    }

    /// A glyph of the score's text face (F2.19d1): the glyph `id` of that face with its origin at
    /// (`x`, `y`) staff spaces and an advance of `advance` staff spaces (rounded to 1/16 and
    /// clamped to the byte's range, ±8 staff spaces: a glyph at [`crate::text::TEXT_EM`] is at
    /// most about 2.5 wide).
    #[must_use]
    pub fn text_glyph(id: u16, x: f32, y: f32, advance: f32, target: Option<NonZeroU64>) -> Self {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to the i8 range first; the cast then only drops the fraction `round` \
                      already removed"
        )]
        let rise = (advance * RISE_PER_SPACE)
            .round()
            .clamp(f32::from(i8::MIN), f32::from(i8::MAX)) as i8;
        Self {
            target,
            x: to_units(x),
            y: to_units(y),
            extent: id,
            kind: ItemKind::TextGlyph,
            rise,
        }
    }

    /// A glyph of an instrument's name (F2.22e3a): as [`Self::text_glyph`], in the upright face.
    /// It has no target: a click on a name selects nothing yet.
    #[must_use]
    pub fn name_glyph(id: u16, x: f32, y: f32, advance: f32) -> Self {
        Self {
            kind: ItemKind::NameGlyph,
            ..Self::text_glyph(id, x, y, advance, None)
        }
    }

    /// A glyph turned a quarter turn anticlockwise around its SMuFL origin, which goes at (`x`,
    /// `y`) staff spaces: the glyph's advance then runs upwards from that point (see
    /// [`ItemKind::GlyphUpwards`]).
    #[must_use]
    pub fn glyph_upwards(glyph: Glyph, x: f32, y: f32, target: Option<NonZeroU64>) -> Self {
        Self {
            kind: ItemKind::GlyphUpwards,
            ..Self::glyph(glyph, x, y, target)
        }
    }

    /// A line of `kind` starting at (`x`, `y`) staff spaces, `length` staff spaces long, to the
    /// right or downwards as the kind says. A negative length is stored as zero. `kind` must not
    /// be [`ItemKind::Glyph`]; if it is, the item draws nothing visible (a glyph of index 0 is a
    /// clef, so the call is refused in debug builds instead).
    #[must_use]
    pub fn line(kind: ItemKind, x: f32, y: f32, length: f32, target: Option<NonZeroU64>) -> Self {
        debug_assert!(
            !matches!(kind, ItemKind::Glyph | ItemKind::GlyphUpwards),
            "Item::line needs a line kind"
        );
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to the u16 range first; the conversion then only drops the fraction \
                      `round` already removed"
        )]
        let extent = (length * UNITS_PER_SPACE)
            .round()
            .clamp(0.0, f32::from(u16::MAX)) as u16;
        Self {
            target,
            x: to_units(x),
            y: to_units(y),
            extent,
            kind,
            rise: 0,
        }
    }

    /// A brace (F2.20a2a2) whose ink starts at (`x`, `y`) staff spaces (its top-left corner) and
    /// runs `height` staff spaces down: see [`ItemKind::Brace`].
    #[must_use]
    pub fn brace(x: f32, y: f32, height: f32, target: Option<NonZeroU64>) -> Self {
        Self {
            kind: ItemKind::Brace,
            ..Self::line(ItemKind::Stem, x, y, height, target)
        }
    }

    /// The scale of a brace `height` staff spaces tall: its height over Bravura's brace height
    /// (about 4 staff spaces). O(1).
    #[must_use]
    pub fn brace_scale(height: f32) -> f32 {
        let b = Glyph::Brace.metrics().bbox;
        let natural = b.ne.y - b.sw.y;
        if natural > 0.0 { height / natural } else { 1.0 }
    }

    /// A tie from (`x`, `y`) to (`x + length`, `y + rise`) staff spaces, curving up (`above`) or
    /// down; the rise is stored like a beam's (1/16 staff space, ±8 staff spaces).
    #[must_use]
    pub fn tie(
        above: bool,
        x: f32,
        y: f32,
        length: f32,
        rise: f32,
        target: Option<NonZeroU64>,
    ) -> Self {
        Self {
            kind: if above {
                ItemKind::TieAbove
            } else {
                ItemKind::TieBelow
            },
            ..Self::beam(x, y, length, rise, target)
        }
    }

    /// A slur (F2.19b2) from (`x`, `y`) to (`x + length`, `y + rise`) staff spaces, curving up
    /// (`above`) or down, whose centre line passes through `peak` (the middle of the curve): two
    /// items, the curve then its peak, always pushed together.
    #[must_use]
    pub fn slur(
        above: bool,
        start: (f32, f32),
        size: (f32, f32),
        peak: (f32, f32),
        target: Option<NonZeroU64>,
    ) -> [Self; 2] {
        let (x, y) = start;
        let (length, rise) = size;
        let curve = Self {
            kind: if above {
                ItemKind::SlurAbove
            } else {
                ItemKind::SlurBelow
            },
            ..Self::beam(x, y, length, rise, target)
        };
        let peak = Self {
            target,
            x: to_units(peak.0),
            y: to_units(peak.1),
            extent: 0,
            kind: ItemKind::SlurPeak,
            rise: 0,
        };
        [curve, peak]
    }

    /// One side of a hairpin (F2.19c1), as [`Item::beam`] with the [`ItemKind::HairpinLine`]
    /// thickness: from (`x`, `y`) to (`x + length`, `y + rise`) staff spaces, the rise rounded to
    /// 1/16 of a staff space like a beam's (so the next bar's line starts from
    /// [`Item::stored_rise`], and the two meet exactly).
    #[must_use]
    pub fn hairpin_line(
        x: f32,
        y: f32,
        length: f32,
        rise: f32,
        target: Option<NonZeroU64>,
    ) -> Self {
        Self {
            kind: ItemKind::HairpinLine,
            ..Self::beam(x, y, length, rise, target)
        }
    }

    /// A small beam (grace notes), as [`Item::beam`] with the [`ItemKind::SmallBeam`] thickness.
    #[must_use]
    pub fn small_beam(x: f32, y: f32, length: f32, rise: f32, target: Option<NonZeroU64>) -> Self {
        Self {
            kind: ItemKind::SmallBeam,
            ..Self::beam(x, y, length, rise, target)
        }
    }

    /// A beam whose centre line starts at (`x`, `y`) staff spaces and runs `length` to the right,
    /// rising by `rise` (downwards; negative goes up), rounded to 1/16 of a staff space and clamped
    /// to ±8 staff spaces. Compute what must meet the beam (the stems) from [`Item::stored_rise`],
    /// so they agree with what is drawn.
    #[must_use]
    pub fn beam(x: f32, y: f32, length: f32, rise: f32, target: Option<NonZeroU64>) -> Self {
        let mut item = Self::line(ItemKind::Beam, x, y, length, target);
        #[expect(
            clippy::cast_possible_truncation,
            reason = "clamped to the i8 range first; only the fraction `round` removed is dropped"
        )]
        let units = (rise * RISE_PER_SPACE)
            .round()
            .clamp(f32::from(i8::MIN), f32::from(i8::MAX)) as i8;
        item.rise = units;
        item
    }

    /// The rise a beam of `rise` staff spaces stores (rounded and clamped like [`Item::beam`]).
    #[must_use]
    pub fn stored_rise(rise: f32) -> f32 {
        (rise * RISE_PER_SPACE)
            .round()
            .clamp(f32::from(i8::MIN), f32::from(i8::MAX))
            / RISE_PER_SPACE
    }

    /// The model object the item stands for, if any.
    #[must_use]
    pub const fn target(&self) -> Option<NonZeroU64> {
        self.target
    }

    /// The item's kind.
    #[must_use]
    pub const fn kind(&self) -> ItemKind {
        self.kind
    }

    /// x, staff spaces.
    #[must_use]
    pub fn x(&self) -> f32 {
        to_spaces(self.x)
    }

    /// y, staff spaces, downwards from the top staff line.
    #[must_use]
    pub fn y(&self) -> f32 {
        to_spaces(self.y)
    }

    /// The same item moved by (`dx`, `dy`) staff spaces: how a primitive is placed inside a bar
    /// or a system without recomputing it.
    #[must_use]
    pub fn moved(self, dx: f32, dy: f32) -> Self {
        Self {
            x: to_units(self.x() + dx),
            y: to_units(self.y() + dy),
            ..self
        }
    }

    /// The glyph whose index is the item's extent (a glyph item's).
    ///
    /// Indexes the list the index was taken from; `Glyph::ALL` has every variant, so a glyph item
    /// built by `Item::glyph` or `Item::glyph_upwards` always finds its glyph. The fields are
    /// private, so no other path builds one: a miss is a bug, loud in debug builds (`some_or`).
    fn glyph_of_extent(&self) -> Glyph {
        some_or(
            Glyph::ALL.get(usize::from(self.extent)).copied(),
            Glyph::GClef,
        )
    }

    /// The box of the item's ink, staff spaces: (left, top, right, bottom), y downwards. A glyph's
    /// is its SMuFL box (turned for [`ItemKind::GlyphUpwards`]); a line's runs along its length and
    /// is its kind's thickness across; a beam's covers both ends, half its thickness around its
    /// centre line. Used to keep what S4 adds (tuplet numbers and brackets, F2.19a2) clear of what
    /// is already there. O(1).
    #[must_use]
    pub fn bounds(&self) -> (f32, f32, f32, f32) {
        let (x, y) = (self.x(), self.y());
        match self.shape() {
            // SMuFL's y grows upwards: the glyph covers y − ne.y (top) … y − sw.y (bottom).
            Shape::Glyph(glyph) => {
                let b = glyph.metrics().bbox;
                let k = self.scale();
                (
                    x + k * b.sw.x,
                    y - k * b.ne.y,
                    x + k * b.ne.x,
                    y - k * b.sw.y,
                )
            }
            // Turned a quarter turn anticlockwise: (gx, gy) lands at (x − gy, y − gx).
            Shape::GlyphUpwards(glyph) => {
                let b = glyph.metrics().bbox;
                (x - b.ne.y, y - b.ne.x, x - b.sw.y, y - b.sw.x)
            }
            Shape::Line { kind, length } => {
                let half = kind.thickness() / 2.0;
                if kind.is_horizontal() {
                    (x, y - half, x + length, y + half)
                } else {
                    (x - half, y, x + half, y + length)
                }
            }
            Shape::Tie {
                above,
                length,
                rise,
            } => {
                // The ends, and the bulge beyond the higher (above) or lower end, with half the
                // middle's thickness.
                let bulge = tie_height(length) + ENGRAVING_DEFAULTS.tie_midpoint_thickness / 2.0;
                let (low, high) = (y.min(y + rise), y.max(y + rise));
                if above {
                    (x, low - bulge, x + length, high)
                } else {
                    (x, low, x + length, high + bulge)
                }
            }
            // A slur's ends only: its bulge is its peak item's box.
            Shape::Slur { length, rise, .. } => {
                let half = ENGRAVING_DEFAULTS.slur_endpoint_thickness / 2.0;
                (
                    x,
                    y.min(y + rise) - half,
                    x + length,
                    y.max(y + rise) + half,
                )
            }
            Shape::SlurPeak => {
                let half = ENGRAVING_DEFAULTS.slur_midpoint_thickness / 2.0;
                (x, y - half, x, y + half)
            }
            Shape::Beam { length, rise } => {
                let half = self.kind.thickness() / 2.0;
                (
                    x,
                    y.min(y + rise) - half,
                    x + length,
                    y.max(y + rise) + half,
                )
            }
            // A brace: the glyph's box at its scale, its top at the item's point.
            Shape::Brace { height, scale } => {
                let b = Glyph::Brace.metrics().bbox;
                (x + scale * b.sw.x, y, x + scale * b.ne.x, y + height)
            }
            // A text glyph: its advance across, the text face's ascent and descent up and down
            // (the same for every glyph: a box that is never too small, `crate::text`).
            Shape::TextGlyph { advance, .. } => (
                x,
                y - crate::text::TEXT_ASCENT * crate::text::TEXT_EM,
                x + advance,
                y + crate::text::TEXT_DESCENT * crate::text::TEXT_EM,
            ),
        }
    }

    /// What the item draws. O(1).
    #[must_use]
    pub fn shape(&self) -> Shape {
        match self.kind {
            ItemKind::Glyph => Shape::Glyph(self.glyph_of_extent()),
            ItemKind::GlyphUpwards => Shape::GlyphUpwards(self.glyph_of_extent()),
            ItemKind::SlurAbove | ItemKind::SlurBelow => Shape::Slur {
                above: matches!(self.kind, ItemKind::SlurAbove),
                length: f32::from(self.extent) / UNITS_PER_SPACE,
                rise: f32::from(self.rise) / RISE_PER_SPACE,
            },
            ItemKind::SlurPeak => Shape::SlurPeak,
            ItemKind::TextGlyph | ItemKind::NameGlyph => Shape::TextGlyph {
                upright: matches!(self.kind, ItemKind::NameGlyph),
                id: self.extent,
                advance: f32::from(self.rise) / RISE_PER_SPACE,
            },
            ItemKind::TieAbove | ItemKind::TieBelow => Shape::Tie {
                above: matches!(self.kind, ItemKind::TieAbove),
                length: f32::from(self.extent) / UNITS_PER_SPACE,
                rise: f32::from(self.rise) / RISE_PER_SPACE,
            },
            // A hairpin's line is drawn like a beam: a parallelogram around its centre line, the
            // kind giving its thickness (`ui` reads `kind().thickness()` for each one).
            ItemKind::Beam | ItemKind::SmallBeam | ItemKind::HairpinLine => Shape::Beam {
                length: f32::from(self.extent) / UNITS_PER_SPACE,
                rise: f32::from(self.rise) / RISE_PER_SPACE,
            },
            ItemKind::Brace => {
                let height = f32::from(self.extent) / UNITS_PER_SPACE;
                Shape::Brace {
                    height,
                    scale: Self::brace_scale(height),
                }
            }
            kind => Shape::Line {
                kind,
                length: f32::from(self.extent) / UNITS_PER_SPACE,
            },
        }
    }
}
