// SPDX-License-Identifier: GPL-3.0-or-later

//! # S1 — the cell: one staff in one bar (ADR-0056 EG1–EG2, step F2.18a)
//!
//! A [`Cell`] is everything the engraver can decide about one (staff, bar) without knowing how
//! wide the bar will be: which glyphs and lines to draw, grouped by **rhythmic column** (all that
//! starts at one offset), with each column's extents to the left and right of its x, and the
//! shortest duration starting there (what S2's springs need). Column x positions are chosen later
//! (S2, F2.18b); every item of a column is stored relative to its column's x.
//!
//! ## The rules (ADR-0056, precision "Engraving rules v0", decisions S3–S9 of F2.18a)
//! - **Pitches shown** are the written ones (a transposing score) unless [`Options::concert_pitch`]
//!   asks for the sounding ones; the model keeps concert pitch and the instrument's transposition
//!   (ADR-0004, ADR-0023 §7).
//! - **Stems**: notes above the middle line stem down, below it up, **on it down**; in a chord the
//!   note farthest from the middle line decides, ties go down; in a beam group the farthest note of
//!   the whole group decides. Length 3.5 staff spaces (4.25, 5, 6 for 32nds, 64ths, 128ths), and
//!   never shorter than needed to reach the middle line (notes with ledger lines). Values from
//!   LilyPond's `Stem` defaults.
//! - **Beam groups**: consecutive chords of eighths or shorter in one voice, inside one beat of
//!   the bar's beat grouping (ADR-0019), broken by rests; in 4/4, four eighths filling a half bar
//!   share one beam. A group of one gets a flag. The beams themselves are drawn in S4 (F2.18c),
//!   because their slope needs the final x of the stems.
//! - **Accidentals** follow the bar's state: the key signature, then what was written earlier in
//!   the bar at the same pitch and octave, then what ties carry in from the previous bar. No
//!   courtesy accidentals in the next bar (an option for later). Microtonal accidentals are not
//!   drawn yet (their symbols are a pending decision, ADR-0023).
//! - **Chords**: the upper note of a second moves to the right of an up stem (the lower one to the
//!   left of a down stem); accidentals stack in columns, each in the first column, from the
//!   noteheads outwards, where it does not overlap one already there (SMuFL boxes).
//! - **Rests**: a whole rest hangs from the fourth line, a half rest sits on the middle line, the
//!   others are centred on it; a whole-bar rest is centred in the bar (its column is marked, S2
//!   centres it).
//! - **Dots** go in a space: a note on a line gets its dot in the space above.
//!
//! - **Marks on chords** (F2.19a1): articulations, ornaments, fermatas, tremolos and arpeggios,
//!   by the rules of the [`marks`] module.
//! - **Ottava lines** (F2.19c2b, ADR-0024 §14, ADR-0056 precision "Ottava lines"): a note whose
//!   start is under a line of its staff is drawn the line's octaves away from its written pitch
//!   (an 8va's C6 sits where a C5 would). Done once, where the shown pitch is chosen, so stems,
//!   ledger lines, beams, dots and the bar's accidental state all follow the written place
//!   (choice P7: an F♯ under an 8va and the same written F♯ outside it share the state). Grace
//!   notes too. The line itself is drawn by the row (`ottava`).
//! - **Changes inside the bar** (F2.19a1): a clef change at an offset other than 0 is drawn left
//!   of that offset's column, with SMuFL's smaller change clef; a key change there draws the new
//!   signature (naturals only when it shows no accidental, `primitive::key_change`), and from
//!   that offset on the accidentals follow the new key, with the bar's state cleared (the new
//!   signature restates every pitch). Changes at offset 0 belong to the bar's prefix (`line`).
//!
//! ## Several voices on one staff (F2.20a1, ADR-0056 precision "Voices on a staff")
//! The owner's choices V1–V7, after Gould (*Behind Bars*) and LilyPond's `NoteCollision`:
//! - **V1, when**: a cell is *voiced* when two or more voices have events other than grace notes
//!   on the staff in the bar. The choice is made per cell, so stem directions never change inside
//!   a bar, and the incremental engine needs nothing new (a cell still depends only on its own
//!   bar). A cell holding nothing but whole-bar rests is not voiced: the rests merge (V3).
//! - **V2, which voice is above**: the voices present, in the instrument's order: the first one
//!   has its stems up, the second down, the third up, the fourth down… (LilyPond's and Sibelius's
//!   voices 1–4). In a voiced cell a stem never reaches for the middle line (Gould: in two-part
//!   writing on a staff, stems keep their normal length).
//! - **V3, rests**: an up-stem voice's rests move up by [`REST_VOICE_SHIFT`], a down-stem voice's
//!   down; when they still touch another voice's noteheads in their column they move on by whole
//!   staff spaces. A whole or half rest outside the staff gets a ledger line. A cell of whole-bar
//!   rests only shows one, centred. A whole-bar rest beside another voice's notes is drawn as a
//!   whole rest at the bar's start, not centred (its column also holds the other voice's notes).
//! - **V4, noteheads in one column**: down-stem chords are placed first, then up-stem ones; each
//!   takes the leftmost place where it collides with nothing (`shifts`). Opposite stems collide
//!   when their noteheads are a second apart or cross; a unison of the same notehead with the same
//!   dots (not a whole note or longer) is shared, the two heads drawn on top of each other; two
//!   chords stemmed the same way always collide (the third and fourth voices move right).
//! - **V5, accidentals**: those of a shared column are stacked together, left of its leftmost
//!   notehead, with the bar's state (shared by every voice of the staff, as before).
//! - **V6, dots**: every voice's dots stand in one column right of all the noteheads; a down-stem
//!   voice puts the dot of a note on a line in the space **below**.
//! - **V7, the stem side**: in a voiced cell ties curve on the stem side, and marks (close marks,
//!   accents, marcato, ornaments, fermatas) go beyond the stem's end, outside the staff: above an
//!   up-stem voice, below a down-stem one (`marks`). Slurs and tuplets already follow the stems.
//!
//! ## Not here
//! Collisions between the beams of two voices; grace notes of a lower voice (their stems stay up
//! unless the user forces them down).
//!
//! ## Stem directions chosen by the user (F2.22c2b, ADR-0067 M9)
//! An engraving choice (ADR-0056 EG11) kept per chord in the document: a forced chord takes its
//! direction over its voice's and its notes'; a beam group takes its first forced member's; a
//! group of grace chords takes its first forced grace's, else stays up (`grace`). Everything that
//! reads the direction (flags, beams, ties, marks, slurs, tuplets) follows it unchanged.
//!
//! ## Cost
//! O(e log e + n) for e events and n noteheads of the cell: one sort of the events by offset, then
//! constant work per notehead (accidental state lookups are linear in the handful of altered
//! pitches of a bar). Allocates the cell's vectors only.

pub mod grace;
pub mod marks;
mod tuplets;

use std::num::NonZeroU64;
use std::ops::Range;

use orchestra_core_model::{
    Alteration, BarRepeatSpan, BaseValue, Clef, Document, EventBody, EventId, GraceAttach,
    Instrument, Interval, KeySignature, Pitch, RestValue, StaffId, StemDirection, Step, Tie,
    TupletId, TupletNumber,
};
use orchestra_core_time::{BarIndex, BarPosition, Duration, Meter, Rational};
use orchestra_invariant::ok_or_bug;

use self::marks::Marks;
use crate::item::{Item, ItemKind, Shape};
use crate::primitive::{clef_change, key_change};
use crate::repeat_sign::RepeatPart;
use crate::smufl::{Anchor, ENGRAVING_DEFAULTS, Glyph, Point};

// =================================================================================================
// Provisional distances (staff spaces), tuned with the spacing in F2.18b
// =================================================================================================

/// The gap between an accidental and the notehead (or the next accidental column) on its right.
pub const ACCIDENTAL_GAP: f32 = 0.2;

/// The gap between a notehead's right edge and its first dot.
pub const DOT_GAP: f32 = 0.25;

/// The gap between two dots.
pub const DOT_SPACING: f32 = 0.2;

/// The gap between a clef or key change inside the bar and the notes right of it, and between a
/// clef change and a key change at the same offset, staff spaces. Provisional (F2.19a1).
pub const CHANGE_GAP: f32 = 0.5;

/// Stem lengths by flag count (0 = up to a 16th, then 32nd, 64th, 128th), staff spaces, measured
/// from the notehead's centre: LilyPond's `Stem.details.lengths` (3.5 3.5 3.5 4.25 5.0 6.0).
const STEM_LENGTHS: [f32; 4] = [3.5, 4.25, 5.0, 6.0];

/// The y of the middle staff line (y downwards from the top line).
const MIDDLE_LINE: f32 = 2.0;

/// How far a voiced rest moves from its usual place, staff spaces: up for an up-stem voice, down
/// for a down-stem one (V3; LilyPond's `voiced-position`, four staff positions). A whole number of
/// spaces, so a rest still hangs from or sits on a line.
pub const REST_VOICE_SHIFT: f32 = 2.0;

/// The room a voiced rest keeps from another voice's noteheads in its column, staff spaces (V3).
/// Provisional.
pub const REST_PADDING: f32 = 0.25;

// =================================================================================================
// Public types
// =================================================================================================

/// Inputs of the layout that are not in the document (ADR-0056 EG12).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Options {
    /// Show sounding pitches instead of written ones (default: written, a transposing score).
    pub concert_pitch: bool,
}

/// What a cell read from before it (ADR-0056 EG2): when a later edit leaves it equal for the next
/// cell, the update stops walking there (the early cutoff).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Context {
    /// The clef in force at the start of the bar.
    pub clef: Clef,
    /// The key signature shown at the start of the bar (written or concert, per [`Options`]).
    pub key: KeySignature,
    /// The bar's actual length.
    pub bar_length: Duration,
    /// Accidentals carried into the bar by ties from the previous bar: (diatonic index,
    /// alteration). Usually empty.
    pub carried: Box<[(i64, Alteration)]>,
}

/// One rhythmic column of a cell: what starts at one offset.
///
/// 40 bytes (F2.18b2a, decision E1; 64 before): the durations of what starts here live in
/// [`Cell::spans`], not here, and the item range uses `u32` (a cell never holds four billion
/// items).
#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    /// The offset from the start of the bar.
    pub offset: Duration,
    /// Room needed left of the column's x, staff spaces (accidentals, a notehead moved left).
    pub left: f32,
    /// Room needed right of the column's x, staff spaces (noteheads, dots, flags).
    pub right: f32,
    /// The items of this column in [`Cell::items`], with x relative to the column's x.
    pub items: Range<u32>,
    /// A whole-bar rest: S2 centres this column in the bar instead of spacing it.
    pub centred: bool,
    /// The column's ink outside the staff, above and below (F2.20a3c, ADR-0056 R64): what the
    /// row's vertical profile reads instead of every item of the column. Set by
    /// [`Draft::finish`], once the cell's items are final.
    pub ink: ColumnInk,
}

/// One side of a column's ink outside the staff (F2.20a3c, ADR-0056 R64): one box, from `left` to
/// `right` around the column's x, reaching out to `reach` (y from the staff's top line, downwards).
/// Every value is in item units ([`crate::item::UNITS_PER_SPACE`]-ths of a staff space), like
/// the items themselves: three `i16`, 6 bytes.
///
/// # Why one box per side and per column?
/// The row's profile (module `vertical`) needs, for each quarter staff space of the row's width,
/// the highest ink above the staff and the lowest below it. Reading every item of every cell for
/// that, with `Item::bounds`, was about a fifth of placing a row (measured on 2026-12-10). The cell
/// knows its items long before the row does, and caches them: it can sum them up once. A list
/// of exact boxes, one per item, would give the same profile, but about 85 % of a cell's items
/// leave the staff (a notehead on the top line already reaches half a staff space above it), so
/// that list would cost about 170 bytes per cell, beyond the memory ceiling of the cells
/// (owner's choice A of F2.20a3c). One box per side and per column costs 12 bytes per column, and
/// is a little cautious sideways: the box covers the column's whole outside ink at the height of
/// its farthest point. A column is one or two staff spaces wide, so two staves may stand a little
/// farther apart than the exact profile would put them, never closer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overhang {
    /// The box's left edge, item units from the column's x.
    pub left: i16,
    /// The box's right edge, item units from the column's x.
    pub right: i16,
    /// How far out the ink reaches: above the staff, the highest point (negative: above the top
    /// line, 0 when nothing is there); below it, the lowest (beyond 4 staff spaces, 1 024 units,
    /// the bottom line, which it is when nothing is there).
    pub reach: i16,
}

/// A column's ink outside the staff (F2.20a3c, ADR-0056 R64): one [`Overhang`] above the top line,
/// one below the bottom line. 12 bytes, which fit [`Column`] in 48 bytes (40 before, of which 7
/// were padding).
///
/// What it holds: the boxes of the column's items as the row copies them (the beamed stems and
/// the marks on their stem side are left out, as the row draws them again once its beams are
/// known, and counts them then; so are stems and flags, which the row counts one by one: see
/// [`stands_alone`]). The boxes are rounded outwards to whole item units. The row moves them by
/// the column's x rounded to a unit, which is exactly how far `Item::moved` moves each item (an
/// item's x is a whole number of units): the moved box holds the moved items' ink.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColumnInk {
    /// The ink above the top line.
    pub above: Overhang,
    /// The ink below the bottom line.
    pub below: Overhang,
}

impl ColumnInk {
    /// No ink outside the staff: the boxes are empty (left after right) and reach the staff's
    /// own lines, so reading them changes no profile.
    pub const NONE: Self = Self {
        above: Overhang {
            left: i16::MAX,
            right: i16::MIN,
            reach: 0,
        },
        below: Overhang {
            left: i16::MAX,
            right: i16::MIN,
            reach: STAFF_BOTTOM_UNITS,
        },
    };

    /// Whether some ink stands above the top line.
    #[must_use]
    pub const fn has_above(&self) -> bool {
        self.above.reach < 0
    }

    /// Whether some ink stands below the bottom line.
    #[must_use]
    pub const fn has_below(&self) -> bool {
        self.below.reach > STAFF_BOTTOM_UNITS
    }

    /// The ink of a column from its items' boxes (staff spaces, from [`Item::bounds`]: left, top,
    /// right, bottom, with x from the column's x and y from the staff's top line). The rule is the
    /// row profile's (module `vertical`): an item between the two outer lines adds nothing, one
    /// leaving the staff on one side widens that side's box only.
    ///
    /// # Cost
    /// O(boxes): a few comparisons each, in `f32`; the four edges and two reaches are rounded
    /// outwards to whole units once, at the end (rounding each box's, as a first version did, was
    /// a fifth of the cost this sum added to a cell).
    pub fn from_boxes(boxes: impl IntoIterator<Item = (f32, f32, f32, f32)>) -> Self {
        // Each side's running box: left, right, reach. An empty side has left after right.
        let (mut above, mut below) = (
            (f32::INFINITY, f32::NEG_INFINITY, 0.0_f32),
            (f32::INFINITY, f32::NEG_INFINITY, STAFF_BOTTOM),
        );
        for (left, top, right, bottom) in boxes {
            if top < 0.0 {
                above = (above.0.min(left), above.1.max(right), above.2.min(top));
            }
            if bottom > STAFF_BOTTOM {
                below = (below.0.min(left), below.1.max(right), below.2.max(bottom));
            }
        }
        let mut ink = Self::NONE;
        if above.2 < 0.0 {
            ink.above = Overhang {
                left: units_floor(above.0),
                right: units_ceil(above.1),
                reach: units_floor(above.2).min(-1),
            };
        }
        if below.2 > STAFF_BOTTOM {
            ink.below = Overhang {
                left: units_floor(below.0),
                right: units_ceil(below.1),
                reach: units_ceil(below.2).max(STAFF_BOTTOM_UNITS + 1),
            };
        }
        ink
    }
}

/// The y of the staff's bottom line, staff spaces from its top line.
const STAFF_BOTTOM: f32 = 4.0;

/// The same in item units.
const STAFF_BOTTOM_UNITS: i16 = 1024;

/// Staff spaces to item units, rounded down (towards the top and the left: outwards for a top
/// or a left edge). Saturating, as [`crate::item::to_units`]: a box is a few staff spaces from
/// its column, far inside the ±128 staff spaces of an `i16`.
///
/// Without `f32::floor`, which is a call into the C library on the targets we build for (measured
/// in F2.20a3c: the two roundings were a seventh of what summing up the ink added to a cell): the
/// cast truncates towards zero, which is the floor for a non-negative value, and one step too high
/// for a negative value with a fraction, which the comparison corrects.
fn units_floor(spaces: f32) -> i16 {
    let units = spaces * crate::item::UNITS_PER_SPACE;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "saturating float-to-int conversion; the value is far inside `i32`"
    )]
    let truncated = units as i32;
    let floor = if f64::from(truncated) > f64::from(units) {
        truncated - 1
    } else {
        truncated
    };
    saturate(floor)
}

/// Staff spaces to item units, rounded up (outwards for a bottom or a right edge). See
/// [`units_floor`]: the cast is one step too low for a positive value with a fraction.
fn units_ceil(spaces: f32) -> i16 {
    let units = spaces * crate::item::UNITS_PER_SPACE;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "saturating float-to-int conversion; the value is far inside `i32`"
    )]
    let truncated = units as i32;
    let ceil = if f64::from(truncated) < f64::from(units) {
        truncated + 1
    } else {
        truncated
    };
    saturate(ceil)
}

/// An `i32` of item units clamped to the `i16` an item stores. O(1).
fn saturate(units: i32) -> i16 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "clamped to the `i16` range first"
    )]
    let clamped = units.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    clamped
}

/// A beam group found by S1 and drawn by S4 (F2.18c): the stems it joins, as indices into
/// [`Cell::items`], left to right, and their direction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BeamGroup {
    /// The stem items, left to right.
    pub stems: Box<[usize]>,
    /// Whether the stems point up.
    pub up: bool,
    /// The beam count of each stem (1 for an eighth, 2 for a 16th…), same order.
    pub beams: Box<[u8]>,
    /// The marks on the stems' side (marcato, ornaments, fermatas above up stems), as (item index
    /// in [`Cell::items`], index of their stem in `stems`): placed by S1 beyond the default stem,
    /// moved by the row beyond the beam if the beam ends higher (F2.19a1). Usually empty.
    pub marks: Box<[(usize, usize)]>,
    /// Grace notes' beams, drawn small and in the cell itself (F2.19a3): every stem of a grace
    /// group stands in one column, so its x relative to the column is already final. Such a
    /// group is never handed to the row.
    pub small: bool,
}

/// A tuplet found by S1 and drawn by S4 (F2.19a2, `crate::tuplet`): its first and last notes on
/// this staff in this bar, what its number says, whether its bracket shows, its side and depth.
///
/// 20 bytes of fields; a cell without tuplets has an empty list (no allocation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TupletGroup {
    /// The tuplet's ID, the target of its number and bracket.
    pub target: Option<NonZeroU64>,
    /// The first item of its first event (lowest notehead or rest), in [`Cell::items`].
    pub first: u32,
    /// The first item of its last event.
    pub last: u32,
    /// How many notes of the unit are played…
    pub actual: u8,
    /// …in the time of how many.
    pub normal: u8,
    /// What the number says ("3", "3:2" or nothing).
    pub number: TupletNumber,
    /// Whether the bracket is drawn (`Auto` already decided, see `cell::tuplets`).
    pub bracket: bool,
    /// Whether it goes above the notes (else below).
    pub up: bool,
    /// How many tuplets contain it (0: outermost); S4 places the deepest first, nearest the notes.
    pub depth: u8,
    /// Whether the tuplet goes on into the bars beside this one (F2.19b2: the row joins its parts
    /// into one bracket).
    pub across: Across,
}

/// Whether a tuplet goes on across this bar's barlines (F2.19b2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Across {
    /// It has notes in the bar before.
    pub before: bool,
    /// It has notes in the bar after.
    pub after: bool,
}

impl Across {
    /// Whether it crosses either barline.
    #[must_use]
    pub const fn any(self) -> bool {
        self.before || self.after
    }
}

/// A tie starting in this cell (F2.19b1), drawn by S4 (`crate::tie`), which finds its other end
/// by the target note's ID, in this bar or a later one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TieStart {
    /// The notehead it starts from, in [`Cell::items`].
    pub item: u32,
    /// The note it goes to; `None` for a laissez-vibrer tie (drawn short, tied to nothing).
    pub target: Option<NonZeroU64>,
    /// Whether it curves above the notes (else below).
    pub above: bool,
}

/// An event's time span in its bar: it starts at its column's offset and lasts `length`.
///
/// 24 bytes (F2.18b2a, decision E1; 32 before, when it repeated the offset its column already
/// holds).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    /// How long the event sounds (its metric duration).
    pub length: Duration,
    /// The index of its column in [`Cell::columns`].
    pub column: u16,
}

/// The S1 cache entry of one (staff, bar).
///
/// # Why boxed slices, not vectors (F2.19a2b)
/// A cell never grows once engraved: an edit engraves it again from scratch. A `Vec` keeps a
/// capacity next to its length (24 bytes), a `Box<[T]>` only a pointer and a length (16 bytes),
/// and a cell has seven of them (with [`Context::carried`]) plus three in each beam group: about
/// 56 bytes per cell, measured by `tests/memory.rs` (ADR-0056 EG9). Engraving works on a private
/// draft with vectors; turning them into boxed slices at the end replaces the `shrink_to_fit` of
/// F2.18c2 (one reallocation per vector at most, none when the length already equals the
/// capacity). Measured: about 0.6 % more instructions per cell (the beam groups' vectors, which
/// used to keep spare room, are now built at their exact size by `exact`), for about 8 % less
/// memory. Readers see slices either way.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// What the cell read from before it.
    pub context: Context,
    /// The accidentals this cell's ties carry into the next bar.
    pub carried_out: Box<[(i64, Alteration)]>,
    /// The rhythmic columns, by offset.
    pub columns: Box<[Column]>,
    /// Every item, column by column (see [`Column::items`]).
    pub items: Box<[Item]>,
    /// The beam groups (F2.18c draws them).
    pub beams: Box<[BeamGroup]>,
    /// The tuplets (F2.19a2; S4 draws them), outermost first.
    pub tuplets: Box<[TupletGroup]>,
    /// The ties starting here (F2.19b1; S4 draws them).
    pub ties: Box<[TieStart]>,
    /// The highest point of the cell's ink, staff spaces (negative above the top line).
    pub top: f32,
    /// The lowest point (4 is the bottom line).
    pub bottom: f32,
    /// Every event's time span in the bar, for events with a length: S2 finds from them the
    /// shortest duration **sounding** at each column on this staff, notes held from an earlier
    /// column included (Gourlay's rule, ADR-0056 R1). In offset order.
    pub spans: Box<[Span]>,
    /// Which bar of a two- or four-bar repeat sign this is (F2.22g; S4 draws the sign on the
    /// group's middle barline, `repeat_sign`). `None` for every other cell, those under a one-bar
    /// sign included.
    pub repeat: Option<RepeatPart>,
}

/// A cell being engraved: [`Cell`] with growable vectors, private to this module and its children.
/// [`Draft::finish`] turns it into the cell the cache keeps.
#[derive(Debug)]
struct Draft {
    /// See [`Cell::context`].
    context: Context,
    /// See [`Cell::carried_out`].
    carried_out: Vec<(i64, Alteration)>,
    /// See [`Cell::columns`].
    columns: Vec<Column>,
    /// See [`Cell::items`].
    items: Vec<Item>,
    /// See [`Cell::beams`].
    beams: Vec<BeamGroup>,
    /// See [`Cell::tuplets`].
    tuplets: Vec<TupletGroup>,
    /// See [`Cell::ties`].
    ties: Vec<TieStart>,
    /// See [`Cell::top`].
    top: f32,
    /// See [`Cell::bottom`].
    bottom: f32,
    /// See [`Cell::spans`].
    spans: Vec<Span>,
    /// See [`Cell::repeat`].
    repeat: Option<RepeatPart>,
}

// =================================================================================================
// Context
// =================================================================================================

/// The context of the cell (`staff`, `bar`) given the cell before it on the same staff (`None`
/// for the first bar). Three logarithmic lookups and a copy of the (usually empty) carried list.
/// `None` only if the staff or the bar does not exist, which callers never ask for.
#[must_use]
pub fn context(
    doc: &Document,
    staff: StaffId,
    bar: BarIndex,
    previous: Option<&Cell>,
    options: Options,
) -> Option<Context> {
    let bar_id = doc.bars().id_at(bar)?;
    let (instrument, _) = doc.staff(staff)?;
    let key = if options.concert_pitch {
        doc.instrument_key_at(instrument.id(), bar_id, Duration::ZERO)
    } else {
        doc.written_key_at(instrument.id(), bar_id, Duration::ZERO)
    };
    Some(Context {
        clef: ok_or_bug(doc.clef_at(staff, bar_id, Duration::ZERO))?,
        key: ok_or_bug(key)?,
        bar_length: ok_or_bug(doc.meter_map().bar_length(bar))?,
        carried: previous.map(|c| c.carried_out.clone()).unwrap_or_default(),
    })
}

// =================================================================================================
// Small helpers
// =================================================================================================

/// The glyph of an accidental, or `None` for a microtonal alteration (not drawn yet).
fn accidental_glyph(alteration: Alteration) -> Option<Glyph> {
    let semitones = alteration.semitones();
    if !semitones.is_integer() {
        return None;
    }
    match semitones.numerator() {
        -2 => Some(Glyph::AccidentalDoubleFlat),
        -1 => Some(Glyph::AccidentalFlat),
        0 => Some(Glyph::AccidentalNatural),
        1 => Some(Glyph::AccidentalSharp),
        2 => Some(Glyph::AccidentalDoubleSharp),
        _ => None,
    }
}

/// The alteration the key signature gives to a step (natural without a signature).
fn key_alteration(key: KeySignature, step: Step) -> Alteration {
    match key {
        KeySignature::Key(key) => key.alteration_of(step),
        KeySignature::NoSignature => Alteration::NATURAL,
    }
}

/// The notehead of a note value.
fn notehead(base: BaseValue) -> Glyph {
    match base {
        BaseValue::Maxima | BaseValue::Longa | BaseValue::Breve => Glyph::NoteheadDoubleWhole,
        BaseValue::Whole => Glyph::NoteheadWhole,
        BaseValue::Half => Glyph::NoteheadHalf,
        _ => Glyph::NoteheadBlack,
    }
}

/// How many flags (or beams) a note value has: 0 down to a quarter, 1 for an eighth…
fn flag_count(base: BaseValue) -> u8 {
    match base {
        BaseValue::Eighth => 1,
        BaseValue::Sixteenth => 2,
        BaseValue::ThirtySecond => 3,
        BaseValue::SixtyFourth => 4,
        BaseValue::OneHundredTwentyEighth => 5,
        // Shorter values exist in the model; their flags are not in our glyph list yet (no
        // flag is drawn), but their beam count is right.
        BaseValue::TwoHundredFiftySixth => 6,
        BaseValue::FiveHundredTwelfth => 7,
        BaseValue::OneThousandTwentyFourth => 8,
        _ => 0,
    }
}

/// The flag glyph for a flag count and a direction.
fn flag_glyph(flags: u8, up: bool) -> Option<Glyph> {
    Some(match (flags, up) {
        (1, true) => Glyph::Flag8thUp,
        (1, false) => Glyph::Flag8thDown,
        (2, true) => Glyph::Flag16thUp,
        (2, false) => Glyph::Flag16thDown,
        (3, true) => Glyph::Flag32ndUp,
        (3, false) => Glyph::Flag32ndDown,
        (4, true) => Glyph::Flag64thUp,
        (4, false) => Glyph::Flag64thDown,
        (5, true) => Glyph::Flag128thUp,
        (5, false) => Glyph::Flag128thDown,
        _ => return None,
    })
}

/// The rest glyph of a rest value and its y (staff spaces from the top line).
fn rest_glyph(base: BaseValue) -> (Glyph, f32) {
    match base {
        BaseValue::Maxima => (Glyph::RestMaxima, MIDDLE_LINE),
        BaseValue::Longa => (Glyph::RestLonga, MIDDLE_LINE),
        BaseValue::Breve => (Glyph::RestDoubleWhole, MIDDLE_LINE),
        // Hangs from the fourth line from the bottom (the second from the top, y = 1).
        BaseValue::Whole => (Glyph::RestWhole, 1.0),
        // Sits on the middle line.
        BaseValue::Half => (Glyph::RestHalf, MIDDLE_LINE),
        BaseValue::Quarter => (Glyph::RestQuarter, MIDDLE_LINE),
        BaseValue::Eighth => (Glyph::Rest8th, MIDDLE_LINE),
        BaseValue::Sixteenth => (Glyph::Rest16th, MIDDLE_LINE),
        BaseValue::ThirtySecond => (Glyph::Rest32nd, MIDDLE_LINE),
        BaseValue::SixtyFourth => (Glyph::Rest64th, MIDDLE_LINE),
        _ => (Glyph::Rest128th, MIDDLE_LINE),
    }
}

/// Where a SMuFL anchor of a glyph placed with its origin at (`x`, `y`) lands, in our axes
/// (SMuFL's y grows upwards, ours downwards).
fn anchor_at(glyph: Glyph, anchor: Anchor, x: f32, y: f32) -> Option<(f32, f32)> {
    let Point { x: ax, y: ay } = glyph.metrics().anchor(anchor)?;
    Some((x + ax, y - ay))
}

/// The vertical extent of a glyph placed at y, in our axes: (top, bottom).
fn glyph_span(glyph: Glyph, y: f32) -> (f32, f32) {
    let b = glyph.metrics().bbox;
    (y - b.ne.y, y - b.sw.y)
}

/// The model ID of an object as an item target.
fn target(id: u64) -> Option<NonZeroU64> {
    NonZeroU64::new(id)
}

// =================================================================================================
// Engraving one cell
// =================================================================================================

/// One chord or rest gathered from the voices, before engraving.
struct Gathered {
    /// Offset from the bar's start.
    offset: Duration,
    /// Index of the voice in its instrument.
    voice: usize,
    /// Metric duration.
    length: Duration,
    /// The event's ID.
    event: u64,
    /// The written value's base.
    base: BaseValue,
    /// Number of dots.
    dots: u8,
    /// The noteheads: (note ID, pitch shown, tie); empty for a rest.
    notes: Vec<(u64, Pitch, Tie)>,
    /// A whole-bar rest.
    whole_bar: bool,
    /// The marks it carries (F2.19a1).
    marks: Marks,
    /// The innermost tuplet it belongs to (F2.19a2).
    tuplet: Option<TupletId>,
    /// What makes it a grace chord (F2.19a3); `None` for every other event.
    grace: Option<orchestra_core_model::Grace>,
    /// The stem direction the user forced on it (ADR-0067, F2.22c2b): `Some(true)` up,
    /// `Some(false)` down, `None` automatic (always `None` for a rest, rule 17).
    forced: Option<bool>,
}

/// One ottava line's stretch inside one bar (F2.19c2b): the notes starting at or after `from` and
/// before `to` (bar-local offsets) are written `octaves` octaves **below** where they sound (an
/// 8va's +1 moves them down one octave on the page).
#[derive(Debug, Clone, Copy)]
struct OttavaStretch {
    /// Where it starts in the bar (zero for a line that started in an earlier bar).
    from: Duration,
    /// Where it ends in the bar (excluded), or `None` for a line going on past the bar's end.
    to: Option<Duration>,
    /// The line's `OttavaKind::octaves`.
    octaves: i8,
}

/// The stretches of the ottava lines of `staff` that reach `bar` (choice P8: a lookup of the
/// engraver, not of the model). Empty, without allocating, for the usual bar.
///
/// # How
/// The instrument keeps its lines sorted by start, every staff mixed (ADR-0024 §14). A binary
/// search finds the lines starting at or before this bar; walking back from there, the lines of
/// this staff are met latest first, and since two lines of one staff never overlap, their ends
/// come in the same order: the first one of the staff that ends at or before the bar's start ends
/// the search. Lines of other staves are stepped over.
///
/// # Complexity
/// O(log n) bar lookups for the binary search over the n lines of the instrument, then O(k) for
/// the k lines walked back (those of this staff reaching the bar, plus the other staves' lines
/// interleaved with them: a handful).
fn ottava_stretches(
    doc: &Document,
    instrument: &Instrument,
    staff: StaffId,
    bar: BarIndex,
) -> Vec<OttavaStretch> {
    let lines = instrument.ottavas();
    let mut out = Vec::new();
    if lines.is_empty() {
        return out;
    }
    // A bar ID's index; a bar that is missing (never, for a valid document) sorts last.
    let index = |id| doc.bars().index_of(id).map_or(u32::MAX, BarIndex::get);
    let until = lines.partition_point(|o| index(o.start().bar) <= bar.get());
    for line in lines.iter().take(until).rev() {
        if line.staff() != staff {
            continue;
        }
        let end = (index(line.end().bar), line.end().offset);
        if end <= (bar.get(), Duration::ZERO) {
            break;
        }
        let from = if index(line.start().bar) == bar.get() {
            line.start().offset
        } else {
            Duration::ZERO
        };
        let to = (end.0 == bar.get()).then_some(end.1);
        out.push(OttavaStretch {
            from,
            to,
            octaves: line.kind().octaves(),
        });
    }
    out
}

/// The octaves the line in force at `offset` moves a note down on the page (0 outside every
/// line). O(k) for the k stretches of the bar (zero or one, rarely two).
fn ottava_at(stretches: &[OttavaStretch], offset: Duration) -> i8 {
    stretches
        .iter()
        .find(|s| s.from <= offset && s.to.is_none_or(|to| offset < to))
        .map_or(0, |s| s.octaves)
}

/// `pitch` written `octaves` octaves lower on the page (higher for a negative count): an exact
/// transposition by whole octaves, keeping the spelling. A pitch the transposition cannot hold
/// (beyond the model's octave range, never for a real score) stays where it was.
fn octaves_down(pitch: Pitch, octaves: i8) -> Pitch {
    if octaves == 0 {
        return pitch;
    }
    let steps = -7 * i32::from(octaves);
    let semitones = Rational::from_integer(-12 * i64::from(octaves));
    semitones
        .ok()
        .and_then(|s| pitch.transposed(Interval::new(steps, s)).ok())
        .unwrap_or(pitch)
}

/// Collects the events of every voice of `instrument` drawn on `staff` in `bar`, sorted by offset
/// (stable: voice order within an offset), and apart from them the grace chords (F2.19a3), in
/// the voices' own order at each offset (`After` graces before `Before` ones, as the model sorts
/// them): (events, graces). Noteheads under an ottava line of the staff are written the line's
/// octaves away (F2.19c2b). Nothing for a staff the document does not have.
fn gather(
    doc: &Document,
    staff: StaffId,
    bar: (BarIndex, Duration),
    options: Options,
) -> (Vec<Gathered>, Vec<Gathered>) {
    let (bar, bar_length) = bar;
    let Some((instrument, _)) = doc.staff(staff) else {
        return (Vec::new(), Vec::new());
    };
    // The ottava lines of the staff reaching this bar (F2.19c2b): none in the usual bar.
    let stretches = ottava_stretches(doc, instrument, staff, bar);
    // Most instruments sound as written: skip the transposition of every note for them (measured
    // in F2.20a1: `Pitch::transposed` was about 13 % of the cells' instructions on the benchmark
    // scores, almost all of it a transposition by a unison).
    let transposes = instrument.transposition() != Interval::new(0, Rational::ZERO);
    let mut out = Vec::new();
    let mut graces = Vec::new();
    for (voice_index, voice) in instrument.voices().iter().enumerate() {
        for placed in voice.events_at(bar) {
            let event = placed.event();
            if event.staff() != staff {
                continue;
            }
            let Some(length) = ok_or_bug(voice.metric_duration(event, bar_length)) else {
                continue;
            };
            // The octaves of the ottava line over this event, if any (F2.19c2b).
            let octaves = ottava_at(&stretches, placed.offset());
            let (base, dots, notes, whole_bar, marks) = match event.body() {
                EventBody::Chord(chord) => {
                    let notes = chord
                        .notes()
                        .map(|n| {
                            let shown = if options.concert_pitch || !transposes {
                                n.pitch()
                            } else {
                                // The written pitch, as the screen reader's text says it too
                                // (one function, F2.21c2b2a): a microtonal transposition that
                                // cannot be written shows the concert pitch (ADR-0023 §7).
                                instrument.written_pitch(n.pitch())
                            };
                            (n.id().get(), octaves_down(shown, octaves), n.tie())
                        })
                        .collect();
                    let marks = Marks {
                        articulations: chord.articulations(),
                        ornament: chord.ornament(),
                        fermata: chord.fermata(),
                        arpeggio: chord.arpeggio(),
                    };
                    (
                        chord.value().base(),
                        chord.value().dots(),
                        notes,
                        false,
                        marks,
                    )
                }
                EventBody::Rest(rest) => {
                    let marks = Marks {
                        fermata: rest.fermata(),
                        ..Marks::default()
                    };
                    match rest.value() {
                        RestValue::Value(v) => (v.base(), v.dots(), Vec::new(), false, marks),
                        RestValue::WholeBar => (BaseValue::Whole, 0, Vec::new(), true, marks),
                    }
                }
            };
            let gathered = Gathered {
                offset: placed.offset(),
                voice: voice_index,
                length,
                event: event.id().get(),
                base,
                dots,
                notes,
                whole_bar,
                marks,
                tuplet: event.tuplet(),
                grace: event.grace(),
                // One O(1) hash lookup per event; nothing found for the many chords without a
                // choice.
                forced: doc.stem(event.id()).map(StemDirection::is_up),
            };
            if gathered.grace.is_some() {
                graces.push(gathered);
            } else {
                out.push(gathered);
            }
        }
    }
    out.sort_by_key(|e| e.offset);
    // Graces by offset; within an offset, `After` before `Before` (stable: voice order kept).
    graces.sort_by_key(|g| (g.offset, g.grace.map(|x| x.attach == GraceAttach::Before)));
    (out, graces)
}

/// The beat (by the bar's beat grouping, ADR-0019) an offset falls in, for beaming. A free bar
/// has no beats: quarter notes then stand for beats.
fn beat_of(doc: &Document, bar: BarIndex, offset: Duration) -> i64 {
    match doc.meter_map().beat_of(BarPosition { bar, offset }) {
        Ok(Some(beat)) => i64::from(beat.beat),
        _ => offset
            .as_rational()
            .checked_mul(Rational::from_integer(4).unwrap_or(Rational::ONE))
            .map_or(0, Rational::floor),
    }
}

/// Whether the bar is in plain 4/4 (one group of four quarter beats), where four eighths filling
/// a half bar share one beam (S5).
fn is_common_time(meter: &Meter) -> bool {
    meter.groups() == [4] && meter.denominator() == 4
}

/// Finds the beam groups: indices into `events` of consecutive beamable chords of one voice in
/// one beat; rests and longer values break a group.
fn beam_groups(doc: &Document, bar: BarIndex, events: &[Gathered]) -> Vec<Vec<usize>> {
    let common = ok_or_bug(doc.meter_map().meter_at(bar)).is_some_and(|m| is_common_time(&m));
    let mut groups: Vec<Vec<usize>> = Vec::new();
    // The open group per voice: (beat key, indices).
    let mut open: Vec<Option<(i64, Vec<usize>)>> = Vec::new();
    for (i, e) in events.iter().enumerate() {
        if open.len() <= e.voice {
            open.resize(e.voice + 1, None);
        }
        let Some(slot) = open.get_mut(e.voice) else {
            continue;
        };
        let beamable = !e.notes.is_empty() && flag_count(e.base) > 0;
        if !beamable {
            if let Some((_, g)) = slot.take() {
                groups.push(g);
            }
            continue;
        }
        let beat = beat_of(doc, bar, e.offset);
        match slot {
            Some((b, g)) if *b == beat => g.push(i),
            _ => {
                if let Some((_, g)) = slot.take() {
                    groups.push(g);
                }
                *slot = Some((beat, vec![i]));
            }
        }
    }
    groups.extend(open.into_iter().flatten().map(|(_, g)| g));
    if common {
        groups = merge_half_bars(events, groups);
    }
    groups.sort_by_key(|g| g.first().copied());
    groups
}

/// In 4/4: two adjacent groups of exactly two eighths each, in beats 0–1 or 2–3 of one voice,
/// become one group of four (S5). Each group is compared with the last group **of its own voice**
/// (F2.20a1: in a voiced cell the groups of two voices interleave when sorted by first event).
/// O(g × v) for g groups and v voices: a handful.
fn merge_half_bars(events: &[Gathered], groups: Vec<Vec<usize>>) -> Vec<Vec<usize>> {
    let eighths = |g: &Vec<usize>| {
        g.len() == 2
            && g.iter().all(|&i| {
                events
                    .get(i)
                    .is_some_and(|e| e.base == BaseValue::Eighth && e.dots == 0)
            })
    };
    let quarter = Duration::from_rational(Rational::new(1, 4).unwrap_or(Rational::ONE));
    let half = Duration::from_rational(Rational::new(1, 2).unwrap_or(Rational::ONE));
    let starts_at = |g: &Vec<usize>, at: Duration| {
        g.first()
            .and_then(|&i| events.get(i))
            .is_some_and(|e| e.offset == at)
    };
    let voice_of = |g: &Vec<usize>| g.first().and_then(|&i| events.get(i)).map(|e| e.voice);
    let mut sorted = groups;
    sorted.sort_by_key(|g| g.first().copied());
    let mut out: Vec<Vec<usize>> = Vec::new();
    for g in sorted {
        let voice = voice_of(&g);
        // The last group of the same voice (the last group of all in a cell of one voice).
        let previous = out.iter_mut().rev().find(|prev| voice_of(prev) == voice);
        match previous {
            Some(prev)
                if eighths(prev)
                    && eighths(&g)
                    && ((starts_at(prev, Duration::ZERO) && starts_at(&g, quarter))
                        || (starts_at(prev, half)
                            && starts_at(&g, half.checked_add(quarter).unwrap_or(half)))) =>
            {
                prev.extend(g);
            }
            _ => out.push(g),
        }
    }
    out
}

/// The stem direction of a set of noteheads' staff positions (half spaces above the bottom line;
/// the middle line is 4): the farthest from the middle line decides; on the middle line, or
/// tied, down (S3). An empty set says down.
fn stem_up(positions: impl Iterator<Item = i64>) -> bool {
    let (mut lowest, mut highest) = (i64::MAX, i64::MIN);
    for p in positions {
        lowest = lowest.min(p);
        highest = highest.max(p);
    }
    if lowest > highest {
        return false;
    }
    // Below the middle line by more than above it: stems go up.
    (4 - lowest) > (highest - 4)
}

/// The staff position of a pitch on a clef: half staff spaces above the bottom line.
fn position(pitch: Pitch, clef: Clef) -> i64 {
    pitch.diatonic_index() - clef.bottom_line_index()
}

/// The y (staff spaces downwards from the top line) of a staff position.
fn position_y(position: i64) -> f32 {
    // Exact in f32 for any position a staff can show (|position| < 2^24).
    #[expect(
        clippy::cast_precision_loss,
        reason = "staff positions are tiny integers, exact in f32"
    )]
    let p = position as f32;
    4.0 - p / 2.0
}

/// The voices sharing the staff in this cell, as indices into the instrument's voices, in the
/// instrument's order (V1–V2, F2.20a1): the k-th has its stems up when k is even. Empty when the
/// cell is not voiced: one voice only, or nothing but whole-bar rests (which merge, V3).
///
/// # Cost
/// O(e) for e events to find out, without allocating, that one voice is drawn (the usual cell);
/// O(e log e) and one small vector otherwise.
fn shared_voices(events: &[Gathered]) -> Vec<usize> {
    let Some(first) = events.first().map(|e| e.voice) else {
        return Vec::new();
    };
    if events.iter().all(|e| e.voice == first) || events.iter().all(|e| e.whole_bar) {
        return Vec::new();
    }
    let mut voices: Vec<usize> = events.iter().map(|e| e.voice).collect();
    voices.sort_unstable();
    voices.dedup();
    voices
}

/// The stem direction a voice takes in a voiced cell (V2): up for the first, third… of `voices`
/// (from [`shared_voices`]), down for the others. `None` when the cell is not voiced.
fn voice_up(voices: &[usize], voice: usize) -> Option<bool> {
    if voices.is_empty() {
        return None;
    }
    Some(voices.binary_search(&voice).is_ok_and(|rank| rank % 2 == 0))
}

/// The direction of each event's stem: by its voice in a voiced cell (V2, rests included, so
/// their side is known too), else by its beam group when it has one, else by its own notes (S3);
/// and the group of each event, if any.
///
/// # Directions forced by the user (ADR-0067 M9, F2.22c2b)
/// A chord with a forced direction ([`Gathered::forced`]) takes it, overriding its voice's in a
/// voiced cell as well as its own notes'. A beam group has one direction for all its members: the
/// direction of its **first** forced member (in time), when it has one, else the automatic one.
/// So flipping every member of a group (X on the whole group) flips the group, and forcing one
/// member forces the group, as in MuseScore. Rests keep their voice's side: they have no stem and
/// no choice.
fn directions(
    events: &[Gathered],
    groups: &[Vec<usize>],
    clef_at: &dyn Fn(Duration) -> Clef,
    voices: &[usize],
) -> (Vec<bool>, Vec<Option<usize>>) {
    if !voices.is_empty() {
        // A beam group is always inside one voice, so every member has the voice's direction,
        // unless the user forced one: the group then takes its first forced member's.
        let mut up: Vec<bool> = events
            .iter()
            .map(|e| {
                e.forced
                    .unwrap_or_else(|| voice_up(voices, e.voice).unwrap_or(false))
            })
            .collect();
        let mut group_of: Vec<Option<usize>> = vec![None; events.len()];
        for (g, members) in groups.iter().enumerate().filter(|(_, m)| m.len() >= 2) {
            let forced = first_forced(events, members);
            for &i in members {
                if let (Some(direction), Some(slot)) = (forced, up.get_mut(i)) {
                    *slot = direction;
                }
                if let Some(slot) = group_of.get_mut(i) {
                    *slot = Some(g);
                }
            }
        }
        return (up, group_of);
    }
    let positions_of = |e: &Gathered| {
        let clef = clef_at(e.offset);
        e.notes
            .iter()
            .map(|(_, p, _)| position(*p, clef))
            .collect::<Vec<i64>>()
    };
    // A forced chord takes its choice; the others look at their notes (S3).
    let mut up: Vec<bool> = events
        .iter()
        .map(|e| {
            e.forced
                .unwrap_or_else(|| stem_up(positions_of(e).into_iter()))
        })
        .collect();
    let mut group_of: Vec<Option<usize>> = vec![None; events.len()];
    for (g, members) in groups.iter().enumerate().filter(|(_, m)| m.len() >= 2) {
        // The first forced member decides the group (M9); without one, all its notes do.
        let direction = first_forced(events, members).unwrap_or_else(|| {
            stem_up(
                members
                    .iter()
                    .filter_map(|&i| events.get(i))
                    .flat_map(positions_of),
            )
        });
        for &i in members {
            if let Some(slot) = up.get_mut(i) {
                *slot = direction;
            }
            if let Some(slot) = group_of.get_mut(i) {
                *slot = Some(g);
            }
        }
    }
    (up, group_of)
}

/// The direction forced on the first member of a beam group that has one (ADR-0067 M9): the
/// members are in time order, so this is the earliest choice. `None` when no member is forced.
/// O(members).
fn first_forced(events: &[Gathered], members: &[usize]) -> Option<bool> {
    members
        .iter()
        .filter_map(|&i| events.get(i))
        .find_map(|e| e.forced)
}

/// The stem direction engraving draws for every chord of the cell (`staff`, `bar`), grace chords
/// included: `(event, up)` in no particular order. Rests have no stem and are left out; a chord
/// without a visible stem (a whole note) still has the direction X would flip.
///
/// # Why computed again rather than kept in the cell
/// The window asks it only when the user flips stems (ADR-0066 M10: "the window asks the engraver
/// which direction is drawn"), so keeping a direction per chord in every cached cell would cost
/// memory in every cell for a question asked rarely. Running the same three steps as [`engrave`]
/// (`gather`, the beam groups, `directions`, and the grace groups' rule of `grace::draw_group`)
/// gives exactly the drawn answer, by construction, without drawing anything.
///
/// # Complexity
/// O(e log e) for the e events of the cell (the gathering's sort, the beam groups); allocates the
/// cell's event lists, as the engraving does.
#[must_use]
pub fn drawn_stems(
    doc: &Document,
    staff: StaffId,
    bar: BarIndex,
    options: Options,
) -> Vec<(EventId, bool)> {
    let Some((_, staff_ref)) = doc.staff(staff) else {
        return Vec::new();
    };
    let Some(bar_length) = ok_or_bug(doc.meter_map().bar_length(bar)) else {
        return Vec::new();
    };
    let (events, graces) = gather(doc, staff, (bar, bar_length), options);
    // The clef in force at an offset, as in `engrave`: automatic directions depend on it.
    let clef_at = |offset: Duration| {
        staff_ref
            .clef_changes()
            .in_force_at(doc.bars(), bar, offset)
            .map_or(staff_ref.initial_clef(), |m| *m.value())
    };
    let groups = beam_groups(doc, bar, &events);
    let voices = shared_voices(&events);
    let (up, _) = directions(&events, &groups, &clef_at, &voices);
    let mut out: Vec<(EventId, bool)> = events
        .iter()
        .zip(&up)
        .filter(|(e, _)| !e.notes.is_empty())
        .filter_map(|(e, up)| EventId::from_raw(e.event).map(|id| (id, *up)))
        .collect();
    // Grace groups: the first forced grace decides the group, else up (`grace::draw_group`).
    for group in group_graces(&graces) {
        let members: Vec<&Gathered> = group
            .members
            .iter()
            .filter_map(|&i| graces.get(i))
            .collect();
        let up = members.iter().find_map(|g| g.forced).unwrap_or(true);
        out.extend(
            members
                .iter()
                .filter_map(|g| EventId::from_raw(g.event).map(|id| (id, up))),
        );
    }
    out
}

/// Engraves the cell (`staff`, `bar`) with the context `context` (from [`context`]). Never fails
/// for a valid document; impossible lookups are loud in debug builds and engrave nothing.
#[must_use]
pub fn engrave(
    doc: &Document,
    staff: StaffId,
    bar: BarIndex,
    context: Context,
    options: Options,
) -> Cell {
    let mut cell = Draft::empty(context);
    let Some((instrument, staff_ref)) = doc.staff(staff) else {
        return cell.finish();
    };
    let (events, graces) = gather(doc, staff, (bar, cell.context.bar_length), options);
    // Grace groups: consecutive graces of one voice at one offset and side (F2.19a3).
    let grace_groups = group_graces(&graces);
    // The clef in force at an offset (a clef may change inside the bar).
    let clef_at = |offset: Duration| {
        staff_ref
            .clef_changes()
            .in_force_at(doc.bars(), bar, offset)
            .map_or(staff_ref.initial_clef(), |m| *m.value())
    };
    let groups = beam_groups(doc, bar, &events);
    // The voices sharing the staff in this bar (V1–V2): empty, without allocating, in the usual
    // cell with one voice.
    let voices = shared_voices(&events);
    let (up, group_of) = directions(&events, &groups, &clef_at, &voices);
    // Each event's first item, the anchor of a tuplet's number and bracket (F2.19a2); kept only
    // when an event belongs to a tuplet, so the usual cell allocates nothing for it.
    let has_tuplets = events.iter().any(|e| e.tuplet.is_some());
    let mut walk = Walk {
        events: &events,
        up: &up,
        group_of: &group_of,
        voices: &voices,
        clef_at: &clef_at,
        stem_item: vec![None; events.len()],
        stem_marks: Vec::new(),
        // An empty vector does not allocate.
        anchors: vec![None; if has_tuplets { events.len() } else { 0 }],
    };
    if events.is_empty() {
        engrave_bar_repeat(&mut cell, repeat_part(doc, staff, bar));
    }
    // The accidental state of the bar: (diatonic index, alteration), carried-in first (S6).
    let state: Vec<(i64, Alteration)> = cell.context.carried.to_vec();
    // The clef and key changes inside the bar, in offset order (F2.19a1).
    let changes = doc
        .bars()
        .id_at(bar)
        .map(|bar_id| changes_in_bar(doc, instrument, staff_ref, bar_id, &cell.context, options))
        .unwrap_or_default();
    // Everything that is not an event: the changes and the grace groups, with the key in force
    // and the bar's accidental state they share with the events.
    let mut extras = Extras {
        changes: &changes,
        groups: &grace_groups,
        graces: &graces,
        clef_at: &clef_at,
        next_key: 0,
        next_drawn: 0,
        next_grace: 0,
        key: cell.context.key,
        state,
    };
    // The usual bar has neither changes nor graces: skip their bookkeeping at every column
    // (measured: about 6 % of a cell otherwise, F2.19a3).
    let plain = changes.is_empty() && grace_groups.is_empty();

    // Column by column: the events sharing an offset are consecutive (`gather` sorts them). One
    // event per column unless the cell is voiced (a voice never has two events at one offset).
    let mut start = 0;
    while let Some(offset) = events.get(start).map(|e| e.offset) {
        let end = start
            + events
                .get(start..)
                .unwrap_or_default()
                .iter()
                .take_while(|e| e.offset == offset)
                .count();
        // The graces of the column being engraved, drawn before its events (they come first in
        // time) and placed when the column is complete.
        let mut pending: Vec<Prepared> = Vec::new();
        if !plain {
            // Changes and graces before this offset with no event of their own: a column each.
            extras.alone_before(&mut cell, offset);
            // The key and the graces at this offset, before its events.
            pending = extras.prepare(offset);
        }
        open_column(&mut cell, offset);
        if end - start == 1 {
            walk.one(&mut cell, start, extras.key, &mut extras.state);
        } else {
            walk.shared(&mut cell, start..end, extras.key, &mut extras.state);
        }
        // The column is complete: its graces, then its changes, left of everything in it.
        if !plain {
            place_left(&mut cell, pending);
            extras.draw_changes(&mut cell, offset);
        }
        start = end;
    }
    // Changes and graces after the last event; graces that end the bar go right of its last
    // column (the owner's choice for the *Nachschlag*).
    if !plain {
        let bar_length = cell.context.bar_length;
        extras.alone_before(&mut cell, bar_length);
        let at_end = extras.prepare(bar_length);
        place_right(&mut cell, at_end);
    }
    // Tuplets, only when an event belongs to one (the usual cell skips this entirely).
    if has_tuplets {
        let engraved = tuplets::Engraved {
            events: &events,
            anchors: &walk.anchors,
            up: &up,
            group_of: &group_of,
            groups: &groups,
        };
        cell.tuplets = tuplets::groups(instrument, bar, doc.bars().len(), &engraved);
    }
    for members in groups.iter().filter(|g| g.len() >= 2) {
        cell.beams.push(beam_group(
            members,
            &events,
            &walk.stem_item,
            &walk.stem_marks,
            &up,
        ));
    }
    cell.finish()
}

/// The bar-repeat sign covering the cell and the bar's place in it (F2.22d3, F2.22g). Asked only of a
/// cell without events, so the usual cell pays nothing for it. Cost of
/// [`Document::bar_repeat_at`].
fn repeat_part(doc: &Document, staff: StaffId, bar: BarIndex) -> Option<RepeatPart> {
    let repeat = doc.bar_repeat_at(staff, bar)?;
    let first = doc.bars().index_of(repeat.first())?;
    let span = repeat.span();
    let part = bar
        .get()
        .checked_sub(first.get())?
        .checked_rem(span.bars())?;
    Some(RepeatPart {
        span,
        // Below 4.
        part: u8::try_from(part).ok()?,
    })
}

/// Engraves a cell under a bar-repeat `sign` (nothing without one): one column that lasts the whole bar and is marked as
/// centred, so the columns give the bar the room of a whole-bar rest (R8).
///
/// The one-bar sign (%, F2.22d3, ADR-0066 R10) is drawn in it, centred like a whole-bar rest and on
/// the staff's middle line, where SMuFL puts its origin. A two- or four-bar sign (F2.22g) stands on
/// a barline: its cells hold no ink, only their part of the group ([`Cell::repeat`]), and each
/// asks for the room of half of the sign.
///
/// The signs have **no target**: a click on one finds its bar on its staff, which is how a sign is
/// selected (ADR-0066 R9, AG9); the ID of the repeat would name the whole run of signs. O(1).
fn engrave_bar_repeat(cell: &mut Draft, sign: Option<RepeatPart>) {
    /// The middle line of the staff, staff spaces from its top line.
    const MIDDLE_LINE: f32 = 2.0;
    let Some(sign) = sign else {
        return;
    };
    open_column(cell, Duration::ZERO);
    let right = if sign.span == BarRepeatSpan::One {
        let glyph = Glyph::Repeat1Bar;
        cell.items.push(Item::glyph(glyph, 0.0, MIDDLE_LINE, None));
        let (top, bottom) = glyph_span(glyph, MIDDLE_LINE);
        cell.top = cell.top.min(top);
        cell.bottom = cell.bottom.max(bottom);
        glyph.metrics().bbox.ne.x
    } else {
        cell.repeat = Some(sign);
        crate::repeat_sign::half_width(sign.span)
    };
    cell.spans.push(Span {
        length: cell.context.bar_length,
        column: 0,
    });
    let end = item_index(cell.items.len());
    if let Some(column) = cell.columns.last_mut() {
        column.right = right;
        column.items.end = end;
        column.centred = true;
    }
}

/// What engraving the events of a cell carries from one column to the next: the events with their
/// directions and beam groups, the voices sharing the staff, and what the beams and tuplets need
/// afterwards (each event's stem, stem-side marks and first item).
struct Walk<'a> {
    /// The cell's events, by offset.
    events: &'a [Gathered],
    /// Each event's stem direction (its voice's in a voiced cell).
    up: &'a [bool],
    /// Each event's beam group, if any.
    group_of: &'a [Option<usize>],
    /// The voices sharing the staff (empty when the cell is not voiced, V1).
    voices: &'a [usize],
    /// The clef in force at an offset.
    clef_at: &'a dyn Fn(Duration) -> Clef,
    /// The stem item of each event, for the beam groups.
    stem_item: Vec<Option<usize>>,
    /// The marks placed on the stem side of beamed stems (F2.19a1), as (event index, item index):
    /// a flat list that stays empty, without allocating, in the usual cell with no such mark.
    stem_marks: Vec<(usize, usize)>,
    /// Each event's first item, only when the cell has tuplets (empty otherwise).
    anchors: Vec<Option<usize>>,
}

impl Walk<'_> {
    /// Whether the cell is voiced (V1).
    fn voiced(&self) -> bool {
        !self.voices.is_empty()
    }

    /// How the chord `i` is engraved: its clef, the key, its direction and beam, not shifted.
    fn setting(&self, i: usize, key: KeySignature) -> ChordSetting {
        let offset = self.events.get(i).map_or(Duration::ZERO, |e| e.offset);
        ChordSetting {
            clef: (self.clef_at)(offset),
            key,
            up: self.up.get(i).copied().unwrap_or(false),
            beamed: self.group_of.get(i).copied().flatten().is_some(),
            voiced: self.voiced(),
            dx: 0.0,
        }
    }

    /// How far a rest of event `i` moves alone in its column: by [`REST_VOICE_SHIFT`] towards its
    /// voice's side in a voiced cell (V3), not at all otherwise.
    fn rest_shift(&self, i: usize) -> f32 {
        if !self.voiced() {
            return 0.0;
        }
        if self.up.get(i).copied().unwrap_or(false) {
            -REST_VOICE_SHIFT
        } else {
            REST_VOICE_SHIFT
        }
    }

    /// Records the first item of event `i` for its tuplet, if the cell keeps them.
    fn anchor(&mut self, i: usize, item: usize) {
        if let Some(slot) = self.anchors.get_mut(i) {
            *slot = Some(item);
        }
    }

    /// Engraves event `i`, alone in the column just opened, and closes the column with it.
    fn one(
        &mut self,
        cell: &mut Draft,
        i: usize,
        key: KeySignature,
        state: &mut Vec<(i64, Alteration)>,
    ) {
        let Some(e) = self.events.get(i) else {
            return;
        };
        let first_item = cell.items.len();
        self.anchor(i, first_item);
        let (left, right, stem) = if e.notes.is_empty() {
            let shift = self.rest_shift(i);
            let drawn = engrave_rest(cell, e, shift);
            marks::draw_on_rest(cell, e.marks, first_item, e.event, shift > 0.0);
            drawn
        } else {
            let (left, right, stem, on_stem) = engrave_chord(cell, e, self.setting(i, key), state);
            self.stem_marks
                .extend(on_stem.into_iter().map(|item| (i, item)));
            (left, right, stem)
        };
        if let Some(slot) = self.stem_item.get_mut(i) {
            *slot = stem;
        }
        close_column(cell, e, (left, right), !self.voiced());
    }

    /// Engraves the events `range`, sharing one column (several voices at one offset), and closes
    /// the column with them.
    ///
    /// Outside a voiced cell only whole-bar rests share a column: the first is drawn, the others
    /// merge into it (V3). In a voiced cell (V3–V7): the chords' noteheads placed together
    /// ([`shifts`]), drawn chord by chord with their ledger lines and ties; the accidentals of
    /// every chord stacked together; the dots in one column; then each chord's stem and marks;
    /// finally the rests, clear of every notehead.
    ///
    /// # Cost
    /// O(n log n + c²) for the column's n noteheads and c chords (a handful): one sort of the
    /// noteheads for the accidentals, and every chord tried against every chord placed before it.
    fn shared(
        &mut self,
        cell: &mut Draft,
        range: Range<usize>,
        key: KeySignature,
        state: &mut Vec<(i64, Alteration)>,
    ) {
        if !self.voiced() {
            for i in range.clone() {
                let merged = i != range.start && self.events.get(i).is_some_and(|e| e.whole_bar);
                match self.events.get(i) {
                    Some(e) if merged => close_column(cell, e, (0.0, 0.0), true),
                    _ => self.one(cell, i, key, state),
                }
            }
            return;
        }
        let mut chords: Vec<Member<'_>> = Vec::with_capacity(range.len());
        chords.extend(range.clone().filter_map(|i| {
            let e = self.events.get(i).filter(|e| !e.notes.is_empty())?;
            let setting = self.setting(i, key);
            let glyph = notehead(e.base);
            Some(Member {
                index: i,
                e,
                setting,
                glyph,
                heads: place_heads(e, setting, glyph),
                first_item: 0,
            })
        }));
        // V4: where each chord stands, then every notehead moved with its chord.
        place_chords(&mut chords);
        // The noteheads, ledger lines and ties, chord by chord (a chord's heads stay consecutive
        // from its first item: ties and tuplets point at them).
        for m in &mut chords {
            m.first_item = cell.items.len();
            let (leftmost, rightmost) = m.extent();
            draw_heads(cell, m.e, &m.heads, m.glyph, leftmost, rightmost);
            record_ties(cell, m.e, &m.heads, m.first_item, m.setting);
        }
        for m in &chords {
            self.anchor(m.index, m.first_item);
        }
        let (mut left, mut right) = (0.0f32, 0.0f32);
        if !chords.is_empty() {
            // V5: every accidental of the column in one stack, top to bottom.
            let mut heads: Vec<Head> = chords
                .iter()
                .flat_map(|m| m.heads.iter().copied())
                .collect();
            heads.sort_by_key(|h| h.position);
            let leftmost = chords.iter().map(|m| m.extent().0).fold(f32::MAX, f32::min);
            let rightmost = chords.iter().map(|m| m.extent().1).fold(f32::MIN, f32::max);
            left = draw_accidentals(cell, &heads, key, leftmost, state);
            // V6: every voice's dots in one column.
            right = draw_shared_dots(cell, &chords, rightmost);
        }
        // Stems, flags and marks, chord by chord; then the rests, clear of every notehead.
        let (left, right) = self.stems_and_marks(cell, &chords, (left, right));
        let right = self.shared_rests(cell, range.clone(), &chords, right);
        for i in range {
            if let Some(e) = self.events.get(i) {
                close_column(cell, e, (left, right), false);
            }
        }
    }

    /// The stems, flags and marks of a shared column's chords (after their noteheads, accidentals
    /// and dots), chord by chord; `room` is the column's (left, right) so far. Returns it updated:
    /// a flag widens the right, an arpeggio the left.
    fn stems_and_marks(
        &mut self,
        cell: &mut Draft,
        chords: &[Member<'_>],
        room: (f32, f32),
    ) -> (f32, f32) {
        let (mut left, mut right) = room;
        for m in chords {
            let mut stem = None;
            if m.e.base >= BaseValue::Half {
                let (index, flag_right) = draw_stem(cell, m.e, &m.heads, m.glyph, m.setting);
                stem = Some(index);
                right = right.max(flag_right);
            }
            if let Some(slot) = self.stem_item.get_mut(m.index) {
                *slot = stem;
            }
            // A chord without marks: nothing more to draw.
            if m.e.marks.is_empty() {
                continue;
            }
            let b = m.glyph.metrics().bbox;
            let chord = marks::Chord {
                event: m.e.event,
                first_item: m.first_item,
                centre: f32::midpoint(b.sw.x, b.ne.x) + m.setting.dx,
                lowest: m.heads.first().map_or(4, |h| h.position),
                highest: m.heads.last().map_or(4, |h| h.position),
                up: m.setting.up,
                stem,
                beamed: m.setting.beamed,
                left,
                voiced: true,
            };
            let (now_left, on_stem) = marks::draw_on_chord(cell, m.e.marks, &chord);
            left = now_left;
            self.stem_marks
                .extend(on_stem.into_iter().map(|item| (m.index, item)));
        }
        (left, right)
    }

    /// The rests of a shared column (V3), each moved clear of every notehead of `chords` and of
    /// the rests drawn before it, with their fermatas; returns the column's right edge, `right`
    /// widened by them.
    fn shared_rests(
        &mut self,
        cell: &mut Draft,
        range: Range<usize>,
        chords: &[Member<'_>],
        right: f32,
    ) -> f32 {
        let mut right = right;
        // Most shared columns hold only chords: no obstacles to gather, nothing allocated.
        let has_rest = range
            .clone()
            .any(|i| self.events.get(i).is_some_and(|e| e.notes.is_empty()));
        if !has_rest {
            return right;
        }
        let mut obstacles: Vec<(f32, f32)> = chords
            .iter()
            .flat_map(|m| m.heads.iter())
            .map(|h| {
                let y = position_y(h.position);
                (y - 0.5, y + 0.5)
            })
            .collect();
        for i in range {
            let Some(e) = self.events.get(i).filter(|e| e.notes.is_empty()) else {
                continue;
            };
            let up = self.up.get(i).copied().unwrap_or(false);
            let shift = rest_shift(e.base, up, &obstacles);
            let first_item = cell.items.len();
            self.anchor(i, first_item);
            let (_, rest_right, _) = engrave_rest(cell, e, shift);
            right = right.max(rest_right);
            let (glyph, y) = rest_glyph(e.base);
            obstacles.push(glyph_span(glyph, y + shift));
            marks::draw_on_rest(cell, e.marks, first_item, e.event, !up);
        }
        right
    }
}

/// A chord of a column shared by several voices (F2.20a1), being engraved.
struct Member<'a> {
    /// Its index among the cell's events.
    index: usize,
    /// The event.
    e: &'a Gathered,
    /// How it is engraved (its `dx` set by [`shifts`]).
    setting: ChordSetting,
    /// Its notehead glyph.
    glyph: Glyph,
    /// Its noteheads, bottom to top, moved with the chord once placed.
    heads: Vec<Head>,
    /// Its first item, once its noteheads are drawn.
    first_item: usize,
}

impl Member<'_> {
    /// The noteheads' left and right edges, relative to the column's x (with the chord's shift
    /// once placed): the moved note of a second included.
    fn extent(&self) -> (f32, f32) {
        heads_extent(&self.heads, self.glyph, self.setting.dx)
    }
}

/// The left and right edges of a chord's noteheads, relative to the column's x: `base` is the
/// chord's own x (0, or its shift in a shared column), and every head's `dx` already includes it.
fn heads_extent(heads: &[Head], glyph: Glyph, base: f32) -> (f32, f32) {
    let leftmost = heads.iter().map(|h| h.dx).fold(base, f32::min);
    let rightmost = heads.iter().map(|h| h.dx).fold(base, f32::max) + glyph.metrics().bbox.ne.x;
    (leftmost, rightmost)
}

/// Shifts closer than this are the same place, staff spaces (sums of glyph widths in `f32`).
const SAME_PLACE: f32 = 0.001;

/// Places the chords of a shared column (V4): sets each one's `dx` and moves its noteheads with
/// it.
///
/// # The usual case without allocating
/// Two voices with opposite stems are by far the most common shared column. For them the rule of
/// [`shifts`] comes down to one test: the down-stem chord stays at 0, and the up-stem chord moves
/// just right of it when the two [`collides`]. Measured on the benchmark scores (where every bar
/// of a voiced staff is a column of two chords): the general path's four small vectors per column
/// cost several percent of a cell. Any other column (three or four chords, or two stemmed the
/// same way) takes the general path.
fn place_chords(chords: &mut [Member<'_>]) {
    let fast = match chords {
        [a, b] if a.setting.up != b.setting.up => {
            let (up, down) = if a.setting.up { (&*a, &*b) } else { (&*b, &*a) };
            let dx = if collides(up, down) {
                let (left, _) = heads_extent(&up.heads, up.glyph, 0.0);
                let (_, right) = heads_extent(&down.heads, down.glyph, 0.0);
                (right - left).max(0.0)
            } else {
                0.0
            };
            Some(if a.setting.up { [dx, 0.0] } else { [0.0, dx] })
        }
        _ => None,
    };
    let shifted = |m: &mut Member<'_>, dx: f32| {
        m.setting.dx = dx;
        for head in &mut m.heads {
            head.dx += dx;
        }
    };
    if let Some(dx) = fast {
        for (m, dx) in chords.iter_mut().zip(dx) {
            shifted(m, dx);
        }
        return;
    }
    let dx = shifts(chords);
    for (m, dx) in chords.iter_mut().zip(dx) {
        shifted(m, dx);
    }
}

/// Where each chord of a shared column stands (V4): its shift right of the column's x, staff
/// spaces, in `chords` order.
///
/// # How
/// Down-stem chords are placed first, then up-stem ones, each group in its voices' order. Each
/// chord takes the smallest shift, among 0 and "just right of a chord already placed", at which
/// it overlaps horizontally no placed chord it [`collides`] with. The largest candidate is right
/// of everything placed, so a place is always found. With two voices this is Gould's rule: the
/// up-stem chord moves right when the voices are a second apart or cross, and stays when they are
/// a third or more apart or share a unison.
///
/// # Cost
/// O(c³) for c chords in the column: c candidates tried against c placed chords, for each chord.
/// A column holds two to four chords.
fn shifts(chords: &[Member<'_>]) -> Vec<f32> {
    let mut dx = vec![0.0f32; chords.len()];
    let mut order: Vec<usize> = (0..chords.len()).collect();
    // Stable: down (false) first, voices' order kept inside each direction.
    order.sort_by_key(|&k| chords.get(k).is_some_and(|m| m.setting.up));
    let mut placed: Vec<usize> = Vec::with_capacity(chords.len());
    for k in order {
        let Some(me) = chords.get(k) else {
            continue;
        };
        let (left, right) = heads_extent(&me.heads, me.glyph, 0.0);
        // The placed chords' edges, shifted.
        let edges = |q: usize| {
            let shift = dx.get(q).copied().unwrap_or(0.0);
            chords.get(q).map(|c| {
                let (l, r) = heads_extent(&c.heads, c.glyph, 0.0);
                (l + shift, r + shift)
            })
        };
        let mut candidates: Vec<f32> = vec![0.0];
        candidates.extend(
            placed
                .iter()
                .filter_map(|&q| edges(q))
                .map(|(_, r)| r - left)
                .filter(|c| *c >= 0.0),
        );
        candidates.sort_by(f32::total_cmp);
        let fits = |c: f32| {
            placed.iter().all(|&q| {
                let Some((ql, qr)) = edges(q) else {
                    return true;
                };
                let apart = c + right <= ql + SAME_PLACE || c + left >= qr - SAME_PLACE;
                apart || chords.get(q).is_none_or(|other| !collides(me, other))
            })
        };
        let chosen = candidates
            .iter()
            .copied()
            .find(|&c| fits(c))
            .or_else(|| candidates.last().copied())
            .unwrap_or(0.0);
        if let Some(slot) = dx.get_mut(k) {
            *slot = chosen;
        }
        placed.push(k);
    }
    dx
}

/// Whether two chords of a shared column would collide standing at the same x (V4): two chords
/// stemmed the same way always do (their stems would meet); opposite stems do when the up-stem
/// chord's lowest notehead is less than a third above the down-stem chord's highest (a second, or
/// voices crossing), except for a shared unison ([`shares_unison`]).
fn collides(a: &Member<'_>, b: &Member<'_>) -> bool {
    if a.setting.up == b.setting.up {
        return true;
    }
    let (upper, lower) = if a.setting.up { (a, b) } else { (b, a) };
    let (Some(low), Some(high)) = (upper.heads.first(), lower.heads.last()) else {
        return false;
    };
    if low.position >= high.position + 2 {
        return false;
    }
    !(low.position == high.position && shares_unison(upper, lower))
}

/// Whether two voices' chords meeting at a unison may share its notehead (Gould; LilyPond's
/// default merging): the same notehead with the same number of dots, and a stem to tell the
/// voices apart (a whole note or longer has none, so two of them stand side by side).
fn shares_unison(a: &Member<'_>, b: &Member<'_>) -> bool {
    a.glyph == b.glyph
        && a.e.dots == b.e.dots
        && !matches!(a.glyph, Glyph::NoteheadWhole | Glyph::NoteheadDoubleWhole)
}

/// How far a voiced rest moves in a shared column (V3): [`REST_VOICE_SHIFT`] towards its voice's
/// side, then whole staff spaces further while its glyph comes within [`REST_PADDING`] of one of
/// the `obstacles` (vertical spans, staff spaces downwards). At most 16 more spaces, far beyond
/// any real chord.
fn rest_shift(base: BaseValue, up: bool, obstacles: &[(f32, f32)]) -> f32 {
    let (glyph, y) = rest_glyph(base);
    let step = if up { -1.0 } else { 1.0 };
    let mut shift = step * REST_VOICE_SHIFT;
    for _ in 0..16 {
        let (top, bottom) = glyph_span(glyph, y + shift);
        let touches = obstacles
            .iter()
            .any(|&(t, b)| top < b + REST_PADDING && bottom > t - REST_PADDING);
        if !touches {
            break;
        }
        shift += step;
    }
    shift
}

/// A group of consecutive grace chords of one voice at one offset and side (F2.19a3).
#[derive(Debug, Clone)]
struct GraceGroup {
    /// Where the group stands.
    offset: Duration,
    /// Whether it follows the event before (`After`, the *Nachschlag*) rather than ornaments the
    /// one at its offset.
    after: bool,
    /// Its graces, indices into the cell's graces, left to right.
    members: Vec<usize>,
}

/// The grace groups of a cell: consecutive graces of one voice at one offset and side, in the
/// graces' order (by offset, `After` first). O(g) for g graces.
fn group_graces(graces: &[Gathered]) -> Vec<GraceGroup> {
    let mut groups: Vec<GraceGroup> = Vec::new();
    let mut voice_of: Vec<usize> = Vec::new();
    for (i, g) in graces.iter().enumerate() {
        let after = g.grace.is_some_and(|x| x.attach == GraceAttach::After);
        match groups.last_mut() {
            Some(last)
                if last.offset == g.offset
                    && last.after == after
                    && voice_of.last() == Some(&g.voice) =>
            {
                last.members.push(i);
            }
            _ => {
                groups.push(GraceGroup {
                    offset: g.offset,
                    after,
                    members: vec![i],
                });
                voice_of.push(g.voice);
            }
        }
    }
    groups
}

/// A grace group drawn at x = 0, waiting for its column to be complete.
struct Prepared {
    /// Whether it follows the event before (placed farther from the column's notes).
    after: bool,
    /// Its items, x from 0.
    items: Vec<Item>,
    /// Its width.
    width: f32,
}

/// What a cell draws besides its events, in time order with them: the clef and key changes inside
/// the bar (F2.19a1) and the grace groups (F2.19a3), with the key in force and the bar's
/// accidental state that they read and change.
struct Extras<'a> {
    /// The changes, by offset.
    changes: &'a [Change],
    /// The grace groups, by offset (`After` first at one offset).
    groups: &'a [GraceGroup],
    /// The graces the groups point into.
    graces: &'a [Gathered],
    /// The clef in force at an offset.
    clef_at: &'a dyn Fn(Duration) -> Clef,
    /// The next change whose key is not applied yet.
    next_key: usize,
    /// The next change not drawn yet.
    next_drawn: usize,
    /// The next grace group not drawn yet.
    next_grace: usize,
    /// The key in force.
    key: KeySignature,
    /// The bar's accidental state: (diatonic index, alteration).
    state: Vec<(i64, Alteration)>,
}

impl Extras<'_> {
    /// The offset of the next change or grace group not drawn yet.
    fn next_offset(&self) -> Option<Duration> {
        let change = self.changes.get(self.next_drawn).map(|c| c.offset);
        let grace = self.groups.get(self.next_grace).map(|g| g.offset);
        match (change, grace) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// Applies every key change up to `offset` (included): each clears the bar's accidental state,
    /// the new signature restating every pitch.
    fn apply_keys(&mut self, offset: Duration) {
        while let Some(change) = self.changes.get(self.next_key)
            && change.offset <= offset
        {
            if let Some(k) = change.key {
                self.key = k.new;
                self.state.clear();
            }
            self.next_key += 1;
        }
    }

    /// The key at `offset`, then the grace groups standing there drawn at x = 0, in time order
    /// (`After` then `Before`), each reading and updating the accidental state.
    fn prepare(&mut self, offset: Duration) -> Vec<Prepared> {
        self.apply_keys(offset);
        let mut out = Vec::new();
        while let Some(group) = self.groups.get(self.next_grace)
            && group.offset <= offset
        {
            let members: Vec<&Gathered> = group
                .members
                .iter()
                .filter_map(|&i| self.graces.get(i))
                .collect();
            let mut setting = grace::Setting {
                clef: (self.clef_at)(group.offset),
                key: self.key,
                state: &mut self.state,
            };
            let mut items = Vec::new();
            let width = grace::draw_group(&members, &mut setting, &mut items);
            out.push(Prepared {
                after: group.after,
                items,
                width,
            });
            self.next_grace += 1;
        }
        out
    }

    /// Draws the changes at `offset` into the last column, left of everything in it.
    fn draw_changes(&mut self, cell: &mut Draft, offset: Duration) {
        while let Some(change) = self.changes.get(self.next_drawn)
            && change.offset == offset
        {
            draw_change(cell, change, self.clef_at);
            self.next_drawn += 1;
        }
    }

    /// Every change and grace group before `limit` (and inside the bar) gets a column of its own,
    /// with its graces then its changes in it.
    fn alone_before(&mut self, cell: &mut Draft, limit: Duration) {
        while let Some(offset) = self.next_offset()
            && offset < limit
            && offset < cell.context.bar_length
        {
            let prepared = self.prepare(offset);
            open_column(cell, offset);
            place_left(cell, prepared);
            self.draw_changes(cell, offset);
        }
    }
}

/// Places prepared grace groups left of the last column's notes: `Before` groups nearest, `After`
/// ones (the previous event's *Nachschlag*) beyond them, each [`grace::GRACE_GAP`] from the last.
fn place_left(cell: &mut Draft, prepared: Vec<Prepared>) {
    if prepared.is_empty() {
        return;
    }
    let (before, after): (Vec<Prepared>, Vec<Prepared>) =
        prepared.into_iter().partition(|p| !p.after);
    // Nearest the notes first: the last `Before` group, then the earlier ones, then the `After`.
    for group in before.into_iter().rev().chain(after.into_iter().rev()) {
        let Some(left) = cell.columns.last().map(|c| c.left) else {
            return;
        };
        let dx = -(left + grace::GRACE_GAP) - group.width;
        place(cell, group.items, dx);
        if let Some(column) = cell.columns.last_mut() {
            column.left = left + grace::GRACE_GAP + group.width;
        }
    }
}

/// Places prepared grace groups right of the last column (graces ending the bar).
fn place_right(cell: &mut Draft, prepared: Vec<Prepared>) {
    for group in prepared {
        let Some(right) = cell.columns.last().map(|c| c.right) else {
            return;
        };
        let dx = right + grace::GRACE_GAP;
        place(cell, group.items, dx);
        if let Some(column) = cell.columns.last_mut() {
            column.right = right + grace::GRACE_GAP + group.width;
        }
    }
}

/// Moves `items` by `dx` into the last column, widening the cell's vertical extent.
fn place(cell: &mut Draft, items: Vec<Item>, dx: f32) {
    let (top, bottom) = grace::extent(&items);
    cell.top = cell.top.min(top);
    cell.bottom = cell.bottom.max(bottom);
    cell.items
        .extend(items.into_iter().map(|i| i.moved(dx, 0.0)));
    let end = item_index(cell.items.len());
    if let Some(column) = cell.columns.last_mut() {
        column.items.end = end;
    }
}

/// Opens a column at `offset` unless the last column is already there.
fn open_column(cell: &mut Draft, offset: Duration) {
    if cell.columns.last().is_none_or(|c| c.offset != offset) {
        let start = item_index(cell.items.len());
        cell.columns.push(Column {
            offset,
            left: 0.0,
            right: 0.0,
            items: start..start,
            centred: false,
            // Summed up by `Draft::finish`, once every item of the cell is final.
            ink: ColumnInk::NONE,
        });
    }
}

/// A key change inside the bar, as the staff shows it.
#[derive(Debug, Clone, Copy)]
struct KeyChange {
    /// The signature in force before (cancelled by naturals if `new` shows no accidental).
    old: KeySignature,
    /// The signature from the change on.
    new: KeySignature,
    /// The model mark it stands for, as the items' target.
    id: u64,
}

/// What changes at one offset inside the bar (F2.19a1): a clef, a key, or both.
#[derive(Debug, Clone, Copy)]
struct Change {
    /// The offset from the bar's start; never 0 (the bar's prefix draws those).
    offset: Duration,
    /// The new clef and its mark's ID.
    clef: Option<(Clef, u64)>,
    /// The key change.
    key: Option<KeyChange>,
}

/// The clef changes of `staff` and the key changes its instrument shows inside the bar `bar_id`,
/// at offsets other than 0, in offset order; key changes that show nothing new are left out.
///
/// O(c + k) for the c clef changes of the staff and the k key changes of the score and the
/// instrument (each list scanned for the bar), plus a key lookup per changing offset.
fn changes_in_bar(
    doc: &Document,
    instrument: &Instrument,
    staff: &orchestra_core_model::Staff,
    bar_id: orchestra_core_model::BarId,
    context: &Context,
    options: Options,
) -> Vec<Change> {
    let inside =
        |b: orchestra_core_model::BarId, offset: Duration| b == bar_id && !offset.is_zero();
    // The usual bar has no change inside it: find out with three scans that stop early, before
    // building anything (measured: building the lists for every cell cost about 1.5 % of a cell).
    let any_clef = staff
        .clef_changes()
        .as_slice()
        .iter()
        .any(|m| inside(m.bar(), m.offset()));
    let any_key = doc
        .key_changes()
        .as_slice()
        .iter()
        .any(|m| inside(m.bar(), m.offset()))
        || instrument
            .key_overrides()
            .as_slice()
            .iter()
            .any(|m| inside(m.bar(), m.offset()));
    if !any_clef && !any_key {
        return Vec::new();
    }
    let mut out: Vec<Change> = staff
        .clef_changes()
        .as_slice()
        .iter()
        .filter(|m| inside(m.bar(), m.offset()))
        .map(|m| Change {
            offset: m.offset(),
            clef: Some((*m.value(), m.id().get())),
            key: None,
        })
        .collect();
    // Every offset where the score's key or the instrument's own key changes, with a mark's ID.
    let mut key_points: Vec<(Duration, u64)> = doc
        .key_changes()
        .as_slice()
        .iter()
        .filter(|m| inside(m.bar(), m.offset()))
        .map(|m| (m.offset(), m.id().get()))
        .chain(
            instrument
                .key_overrides()
                .as_slice()
                .iter()
                .filter(|m| inside(m.bar(), m.offset()))
                .map(|m| (m.offset(), m.id().get())),
        )
        .collect();
    key_points.sort_by_key(|(offset, _)| *offset);
    key_points.dedup_by_key(|(offset, _)| *offset);
    let mut old = context.key;
    for (offset, id) in key_points {
        let new = if options.concert_pitch {
            doc.instrument_key_at(instrument.id(), bar_id, offset)
        } else {
            doc.written_key_at(instrument.id(), bar_id, offset)
        };
        let Some(new) = ok_or_bug(new) else {
            continue;
        };
        if new == old {
            continue;
        }
        let key = KeyChange { old, new, id };
        old = new;
        match out.iter_mut().find(|c| c.offset == offset) {
            Some(change) => change.key = Some(key),
            None => out.push(Change {
                offset,
                clef: None,
                key: Some(key),
            }),
        }
    }
    out.sort_by_key(|c| c.offset);
    out
}

/// Draws a change inside the bar into the last column, left of everything already in it: the key
/// signature nearest the notes, the clef left of it (Gould: clef, then key), each `CHANGE_GAP`
/// apart. The key change is drawn for the clef in force at its offset (after a clef change there).
fn draw_change(cell: &mut Draft, change: &Change, clef_at: &dyn Fn(Duration) -> Clef) {
    let Some(left) = cell.columns.last().map(|c| c.left) else {
        return;
    };
    let mut edge = left + CHANGE_GAP;
    if let Some(key) = change.key {
        // Drawn at 0 into a scratch list to learn its width, then moved into place.
        let mut drawn = Vec::new();
        let width = key_change(
            &mut drawn,
            0.0,
            key.old,
            key.new,
            clef_at(change.offset),
            target(key.id),
        );
        if width > 0.0 {
            let x = -edge - width;
            cell.items
                .extend(drawn.into_iter().map(|item| item.moved(x, 0.0)));
            edge += width + CHANGE_GAP;
        }
    }
    if let Some((clef, id)) = change.clef {
        let mut drawn = Vec::new();
        let width = clef_change(&mut drawn, 0.0, clef, target(id));
        let x = -edge - width;
        for item in drawn {
            let item = item.moved(x, 0.0);
            if let Shape::Glyph(glyph) = item.shape() {
                let (top, bottom) = glyph_span(glyph, item.y());
                cell.top = cell.top.min(top);
                cell.bottom = cell.bottom.max(bottom);
            }
            cell.items.push(item);
        }
        edge += width + CHANGE_GAP;
    }
    let end = item_index(cell.items.len());
    if let Some(column) = cell.columns.last_mut() {
        // The room left of the column's x now ends at the last change drawn (without its gap).
        column.left = column.left.max(edge - CHANGE_GAP);
        column.items.end = end;
    }
}

impl Draft {
    /// A cell with nothing engraved yet: no column, no item, the staff's own extent (y = 0 to 4).
    fn empty(context: Context) -> Self {
        Self {
            carried_out: Vec::new(),
            columns: Vec::new(),
            items: Vec::new(),
            beams: Vec::new(),
            tuplets: Vec::new(),
            ties: Vec::new(),
            top: 0.0,
            bottom: 4.0,
            spans: Vec::new(),
            repeat: None,
            context,
        }
    }

    /// The cell the cache keeps: every vector turned into a boxed slice, which drops its spare
    /// capacity (they double it while growing). A cell is kept for as long as its bar does not
    /// change, so it holds only what it uses (ADR-0056 EG9; the `shrink_to_fit` of F2.18c2, now
    /// with 8 bytes less per vector). At most one reallocation per vector, once per engraving.
    fn finish(self) -> Cell {
        let mut cell = Cell {
            context: self.context,
            carried_out: self.carried_out.into_boxed_slice(),
            columns: self.columns.into_boxed_slice(),
            items: self.items.into_boxed_slice(),
            beams: self.beams.into_boxed_slice(),
            tuplets: self.tuplets.into_boxed_slice(),
            ties: self.ties.into_boxed_slice(),
            top: self.top,
            bottom: self.bottom,
            spans: self.spans.into_boxed_slice(),
            repeat: self.repeat,
        };
        sum_up_ink(&mut cell);
        cell
    }
}

/// Sums up each column's ink outside the staff into [`Column::ink`] (F2.20a3c, ADR-0056 R64), from
/// the items the row copies as they are. Left out: stems and flags ([`stands_alone`], which the
/// row counts one by one; the beamed stems, which the row draws again with their beams, are among
/// them), and the marks on the stem side of beamed stems, which the row also draws again
/// (`line::place_row` holds back the list built by the same function, `beam::stem_mark_items`,
/// so the two can never disagree). A cell holds no slurs (S4 draws them), so the profile's rule
/// for a slur and its peak never applies here.
///
/// # Cost
/// O(items) calls of `Item::bounds`, once per engraved cell, which the cache then keeps: the
/// row, placed again after every change and for every system tried by the line breaking, reads
/// about five columns per cell instead of about twenty items. The list of stem-side marks is
/// allocated only for a cell that has some.
fn sum_up_ink(cell: &mut Cell) {
    // The beamed stems are stems, which `stands_alone` already leaves out: only the marks on
    // their stem side need a list, empty (without allocating) for most cells.
    let stem_marks = crate::beam::stem_mark_items(cell);
    let Cell { columns, items, .. } = cell;
    for column in columns.iter_mut() {
        let range = (column.items.start as usize)..(column.items.end as usize);
        let first = range.start;
        let column_items = items.get(range).unwrap_or_default();
        column.ink = ColumnInk::from_boxes(
            column_items
                .iter()
                .enumerate()
                .filter(|&(k, item)| {
                    !stands_alone(item)
                        && (stem_marks.is_empty()
                            || stem_marks.binary_search(&(first + k)).is_err())
                })
                .map(|(_, item)| item.bounds()),
        );
    }
}

/// Whether `item` is left out of its column's boxes and counted on its own by the row
/// (F2.20a3c, ADR-0056 R64): a stem, or a flag at a stem's end. Their far ends are thin (a stem is
/// about an eighth of a staff space wide, a flag one) and reach farthest from the staff: inside
/// one box, they would stand as deep as the box is wide, over the noteheads, ledger lines and
/// accidentals of their column (measured on the plain test score: staves up to 3 staff spaces
/// farther apart than their ink needs). The row recognises them by kind while it copies them,
/// without any lookup kept in the cell. O(1).
pub(crate) fn stands_alone(item: &Item) -> bool {
    match item.kind() {
        ItemKind::Stem => true,
        ItemKind::Glyph => matches!(item.shape(), Shape::Glyph(glyph) if glyph.is_flag()),
        _ => false,
    }
}

/// An item index as stored in a column's range. A cell holds a few dozen items; the fallback is
/// never taken and loud in debug builds.
fn item_index(index: usize) -> u32 {
    orchestra_invariant::convert_or(index, u32::MAX)
}

/// Updates the current column with the event just engraved (`room` is the room it takes left and
/// right of the column's x), and records the accidentals its ties carry into the next bar (S6).
/// A whole-bar rest centres its column only when `may_centre`: not in a voiced cell, where its
/// column also holds another voice's notes (V3).
fn close_column(cell: &mut Draft, e: &Gathered, room: (f32, f32), may_centre: bool) {
    let (left, right) = room;
    let end = item_index(cell.items.len());
    if !e.length.is_zero() {
        // The event belongs to the last column, the one just opened or extended.
        let column = u16::try_from(cell.columns.len().saturating_sub(1)).unwrap_or(u16::MAX);
        cell.spans.push(Span {
            length: e.length,
            column,
        });
    }
    if let Some(column) = cell.columns.last_mut() {
        column.left = column.left.max(left);
        column.right = column.right.max(right);
        column.items.end = end;
        column.centred |= e.whole_bar && may_centre;
    }
    // Only a note tied onward can carry an accidental into the next bar: look for one before
    // adding the event's end in exact arithmetic (measured in F2.20a1: that addition, done for
    // every event, was about 4 % of the cells' instructions).
    let tied = e.notes.iter().any(|(_, _, tie)| matches!(tie, Tie::To(_)));
    let ends_at_barline = tied
        && e.offset
            .checked_add(e.length)
            .is_ok_and(|end| end >= cell.context.bar_length);
    if ends_at_barline {
        for (_, pitch, tie) in &e.notes {
            if matches!(tie, Tie::To(_)) {
                cell.carried_out
                    .push((pitch.diatonic_index(), pitch.alteration()));
            }
        }
    }
}

/// A beam group's stems, beam counts and direction (F2.18c draws it).
fn beam_group(
    members: &[usize],
    events: &[Gathered],
    stem_item: &[Option<usize>],
    stem_marks: &[(usize, usize)],
    up: &[bool],
) -> BeamGroup {
    BeamGroup {
        // Each member's stem-side marks with the member's place among the stems. O(members ×
        // marks), both a handful; nothing to do (and no allocation) without marks.
        marks: stem_marks
            .iter()
            .filter_map(|&(event, item)| {
                members.iter().position(|&m| m == event).map(|k| (item, k))
            })
            .collect(),
        stems: exact(
            members.len(),
            members
                .iter()
                .filter_map(|&i| stem_item.get(i).copied().flatten()),
        ),
        up: members
            .first()
            .and_then(|&i| up.get(i).copied())
            .unwrap_or(false),
        small: false,
        beams: exact(
            members.len(),
            members
                .iter()
                .filter_map(|&i| events.get(i).map(|e| flag_count(e.base))),
        ),
    }
}

/// A boxed slice of what `items` yields, allocated once at `capacity` (F2.19a2b). Collecting a
/// `filter_map` grows a vector by doubling (its size hint's lower bound is 0) and turning it into
/// a boxed slice then reallocates to drop the spare room; with the exact capacity known (one
/// entry per member of a beam group, none filtered out in practice) the conversion keeps the
/// allocation as it is. Measured: about 1 % of a cell's instructions otherwise.
fn exact<T>(capacity: usize, items: impl Iterator<Item = T>) -> Box<[T]> {
    let mut out = Vec::with_capacity(capacity);
    out.extend(items);
    out.into_boxed_slice()
}

/// Engraves a rest at the current column, `shift` staff spaces below its usual place (negative:
/// above; V3 in a voiced cell, 0 otherwise); returns (left, right, stem item = None). A whole or
/// half rest moved outside the staff gets a ledger line on the line it hangs from or sits on
/// (Gould).
fn engrave_rest(cell: &mut Draft, e: &Gathered, shift: f32) -> (f32, f32, Option<usize>) {
    let (glyph, usual) = rest_glyph(e.base);
    let y = usual + shift;
    cell.items.push(Item::glyph(glyph, 0.0, y, target(e.event)));
    let (top, bottom) = glyph_span(glyph, y);
    cell.top = cell.top.min(top);
    cell.bottom = cell.bottom.max(bottom);
    let outside = !(0.0..=4.0).contains(&y);
    if outside && matches!(glyph, Glyph::RestWhole | Glyph::RestHalf) {
        let extension = ENGRAVING_DEFAULTS.leger_line_extension;
        let b = glyph.metrics().bbox;
        cell.items.push(Item::line(
            ItemKind::LedgerLine,
            b.sw.x - extension,
            y,
            b.ne.x - b.sw.x + 2.0 * extension,
            target(e.event),
        ));
    }
    let mut right = glyph.metrics().bbox.ne.x;
    let mut x = right + DOT_GAP;
    for _ in 0..e.dots {
        // A rest's dot sits in the space above the middle line (y = 1.5), moved with the rest.
        cell.items.push(Item::glyph(
            Glyph::AugmentationDot,
            x,
            1.5 + shift,
            target(e.event),
        ));
        x += Glyph::AugmentationDot.metrics().advance + DOT_SPACING;
        right = x - DOT_SPACING;
    }
    (0.0, right, None)
}

/// What a chord's engraving depends on besides the event itself.
#[derive(Clone, Copy)]
struct ChordSetting {
    /// The clef in force at the chord.
    clef: Clef,
    /// The key signature of the bar.
    key: KeySignature,
    /// Whether the stem points up.
    up: bool,
    /// Whether the chord is in a beam group (no flag).
    beamed: bool,
    /// Whether the cell is voiced (V1): ties and marks on the stem side, a down-stem voice's dots
    /// below, stems not reaching for the middle line.
    voiced: bool,
    /// How far the whole chord stands right of its column's x, staff spaces (V4; 0 unless it
    /// shares its column with another voice).
    dx: f32,
}

/// One notehead of a chord being engraved.
#[derive(Clone, Copy)]
struct Head {
    /// The note's ID.
    id: u64,
    /// The pitch shown.
    pitch: Pitch,
    /// Its staff position (half spaces above the bottom line).
    position: i64,
    /// Its horizontal shift: non-zero for the moved note of a second.
    dx: f32,
}

/// Engraves a chord at the current column with its marks; returns (left, right, the stem item's
/// index, the marks on the stem side of a beamed stem).
fn engrave_chord(
    cell: &mut Draft,
    e: &Gathered,
    setting: ChordSetting,
    state: &mut Vec<(i64, Alteration)>,
) -> (f32, f32, Option<usize>, Vec<usize>) {
    let first_item = cell.items.len();
    let glyph = notehead(e.base);
    let heads = place_heads(e, setting, glyph);
    let (leftmost, rightmost) = heads_extent(&heads, glyph, 0.0);
    draw_heads(cell, e, &heads, glyph, leftmost, rightmost);
    record_ties(cell, e, &heads, first_item, setting);
    let left = draw_accidentals(cell, &heads, setting.key, leftmost, state);
    // Most chords have no dot: no positions to collect, nothing allocated.
    let mut right = if e.dots == 0 {
        rightmost
    } else {
        let positions = dot_positions(&heads, setting.voiced && !setting.up);
        draw_dots(cell, e.event, &[(positions, e.dots)], rightmost)
    };
    let mut stem = None;
    if e.base >= BaseValue::Half {
        let (index, flag_right) = draw_stem(cell, e, &heads, glyph, setting);
        stem = Some(index);
        right = right.max(flag_right);
    }
    // Most chords carry no mark: nothing to place, and the room on the left stays as it is.
    if e.marks.is_empty() {
        return (left, right, stem, Vec::new());
    }
    let b = glyph.metrics().bbox;
    let chord = marks::Chord {
        event: e.event,
        first_item,
        centre: f32::midpoint(b.sw.x, b.ne.x),
        lowest: heads.first().map_or(4, |h| h.position),
        highest: heads.last().map_or(4, |h| h.position),
        up: setting.up,
        stem,
        beamed: setting.beamed,
        left,
        voiced: setting.voiced,
    };
    let (left, on_stem) = marks::draw_on_chord(cell, e.marks, &chord);
    (left, right, stem, on_stem)
}

/// The noteheads of a chord, bottom to top, with seconds moved to the other side of the stem
/// (S7): walking from the stem's root, a note one step from the previous one moves when the
/// previous one did not.
fn place_heads(e: &Gathered, setting: ChordSetting, glyph: Glyph) -> Vec<Head> {
    let mut heads: Vec<Head> = e
        .notes
        .iter()
        .map(|(id, pitch, _)| Head {
            id: *id,
            pitch: *pitch,
            position: position(*pitch, setting.clef),
            dx: 0.0,
        })
        .collect();
    heads.sort_by_key(|h| h.position);
    let shift = glyph.metrics().bbox.ne.x - ItemKind::Stem.thickness();
    let mut previous: Option<(i64, bool)> = None;
    let mut visit = |head: &mut Head| {
        let moved =
            previous.is_some_and(|(p, was_moved)| (p - head.position).abs() == 1 && !was_moved);
        if moved {
            head.dx = if setting.up { shift } else { -shift };
        }
        previous = Some((head.position, moved));
    };
    if setting.up {
        heads.iter_mut().for_each(&mut visit);
    } else {
        heads.iter_mut().rev().for_each(&mut visit);
    }
    heads
}

/// Records the ties starting from a chord's noteheads (F2.19b1), drawn first by [`draw_heads`] in
/// `heads` order from `first_item` on. The side (owner's choice, after Gould and LilyPond): a
/// notehead above the chord's middle ties above, one below ties below, one at the middle (a
/// single note's) on the side opposite the stem. In a voiced cell every tie of a chord curves on
/// its stem side, away from the other voice (V7). O(n²) for n noteheads, a handful.
fn record_ties(
    cell: &mut Draft,
    e: &Gathered,
    heads: &[Head],
    first_item: usize,
    setting: ChordSetting,
) {
    let up = setting.up;
    let (Some(lowest), Some(highest)) = (heads.first(), heads.last()) else {
        return;
    };
    // Twice the middle position, so the comparison stays in integers.
    let middle_twice = lowest.position + highest.position;
    for (k, head) in heads.iter().enumerate() {
        let tie = e
            .notes
            .iter()
            .find(|(id, _, _)| *id == head.id)
            .map_or(Tie::None, |(_, _, t)| *t);
        let target = match tie {
            Tie::None => continue,
            Tie::To(note) => NonZeroU64::new(note.get()),
            Tie::LetRing => None,
        };
        let twice = 2 * head.position;
        let above = if setting.voiced {
            up
        } else {
            match twice.cmp(&middle_twice) {
                std::cmp::Ordering::Greater => true,
                std::cmp::Ordering::Less => false,
                std::cmp::Ordering::Equal => !up,
            }
        };
        cell.ties.push(TieStart {
            item: item_index(first_item + k),
            target,
            above,
        });
    }
}

/// Draws the noteheads and the ledger lines of a chord.
fn draw_heads(
    cell: &mut Draft,
    e: &Gathered,
    heads: &[Head],
    glyph: Glyph,
    leftmost: f32,
    rightmost: f32,
) {
    for head in heads {
        let y = position_y(head.position);
        cell.items
            .push(Item::glyph(glyph, head.dx, y, target(head.id)));
        cell.top = cell.top.min(y - 0.5);
        cell.bottom = cell.bottom.max(y + 0.5);
    }
    // Ledger lines: every line position (even) beyond the staff up to the outermost note.
    let extension = ENGRAVING_DEFAULTS.leger_line_extension;
    let width = rightmost - leftmost + 2.0 * extension;
    let lowest = heads.first().map_or(0, |h| h.position);
    let highest = heads.last().map_or(8, |h| h.position);
    let below = (lowest..0).filter(|p| p % 2 == 0);
    let above = (9..=highest).filter(|p| p % 2 == 0);
    for p in below.chain(above) {
        cell.items.push(Item::line(
            ItemKind::LedgerLine,
            leftmost - extension,
            position_y(p),
            width,
            target(e.event),
        ));
    }
}

/// Draws the accidentals a chord needs by the bar's state (S6), stacked in columns (S7): top to
/// bottom, each in the first column, from the noteheads outwards, where it overlaps nothing
/// already there. Returns the room taken left of the column's x.
fn draw_accidentals(
    cell: &mut Draft,
    heads: &[Head],
    key: KeySignature,
    leftmost: f32,
    state: &mut Vec<(i64, Alteration)>,
) -> f32 {
    let mut columns: Vec<(f32, Vec<(f32, f32)>)> = Vec::new(); // (width, occupied y spans)
    let mut placed: Vec<(u64, Glyph, f32, usize)> = Vec::new(); // (note, glyph, y, column)
    for head in heads.iter().rev() {
        let pitch = head.pitch;
        let diatonic = pitch.diatonic_index();
        // What is in force for this pitch and octave: the last alteration written (or carried
        // in) in this bar, else the key signature's.
        let in_force = state
            .iter()
            .rev()
            .find(|(d, _)| *d == diatonic)
            .map_or_else(|| key_alteration(key, pitch.step()), |(_, a)| *a);
        if in_force == pitch.alteration() {
            continue;
        }
        // From here on in this bar, this pitch carries its own alteration.
        state.push((diatonic, pitch.alteration()));
        let Some(glyph) = accidental_glyph(pitch.alteration()) else {
            continue; // microtonal: its symbol is not chosen yet (ADR-0023)
        };
        let y = position_y(head.position);
        let span = glyph_span(glyph, y);
        let width = glyph.metrics().bbox.ne.x;
        let column = columns
            .iter()
            .position(|(_, spans)| {
                spans
                    .iter()
                    .all(|&(top, bottom)| span.1 <= top || span.0 >= bottom)
            })
            .unwrap_or(columns.len());
        if column == columns.len() {
            columns.push((width, Vec::new()));
        }
        if let Some((w, spans)) = columns.get_mut(column) {
            *w = w.max(width);
            spans.push(span);
        }
        placed.push((head.id, glyph, y, column));
        cell.top = cell.top.min(span.0);
        cell.bottom = cell.bottom.max(span.1);
    }
    // Column k's right edge: left of the noteheads (and of a notehead moved left), then left of
    // the columns before it.
    let mut edges = Vec::with_capacity(columns.len());
    let mut edge = leftmost - ACCIDENTAL_GAP;
    for (width, _) in &columns {
        edges.push(edge);
        edge -= width + ACCIDENTAL_GAP;
    }
    for (id, glyph, y, column) in placed {
        let right_edge = edges.get(column).copied().unwrap_or(0.0);
        cell.items.push(Item::glyph(
            glyph,
            right_edge - glyph.metrics().bbox.ne.x,
            y,
            target(id),
        ));
    }
    if columns.is_empty() {
        -leftmost
    } else {
        -(edge + ACCIDENTAL_GAP)
    }
}

/// The staff positions of a chord's dots (S8), bottom to top, each once: a note in a space has
/// its dot beside it; a note on a line (even position) puts it in the space above, or **below**
/// for a down-stem voice of a voiced cell (`down`, V6, Gould).
fn dot_positions(heads: &[Head], down: bool) -> Vec<i64> {
    let mut positions: Vec<i64> = heads
        .iter()
        .map(|h| match (h.position % 2 == 0, down) {
            (false, _) => h.position,
            (true, false) => h.position + 1,
            (true, true) => h.position - 1,
        })
        .collect();
    positions.sort_unstable();
    positions.dedup();
    positions
}

/// Draws dots right of `rightmost` (S8, V6): for each (positions, count) of `chords`, `count`
/// dots at each of its positions, the k-th dot of every chord in one column. A position two
/// chords share gets its dots once (the larger count). `event` is the target of every dot.
/// Returns the right edge with the dots (`rightmost` without any).
fn draw_dots(cell: &mut Draft, event: u64, chords: &[(Vec<i64>, u8)], rightmost: f32) -> f32 {
    // (position, count), each position once; usually one chord's handful of positions.
    let mut spots: Vec<(i64, u8)> = Vec::new();
    for (positions, count) in chords.iter().filter(|(_, count)| *count > 0) {
        for &p in positions {
            match spots.iter_mut().find(|(q, _)| *q == p) {
                Some(spot) => spot.1 = spot.1.max(*count),
                None => spots.push((p, *count)),
            }
        }
    }
    let most = spots.iter().map(|(_, count)| *count).max().unwrap_or(0);
    if most == 0 {
        return rightmost;
    }
    let step = Glyph::AugmentationDot.metrics().advance + DOT_SPACING;
    let mut x = rightmost + DOT_GAP;
    // Dot column by dot column, as before F2.20a1 (the items' order is part of the golden text).
    for k in 0..most {
        for &(p, count) in &spots {
            if k < count {
                cell.items.push(Item::glyph(
                    Glyph::AugmentationDot,
                    x,
                    position_y(p),
                    target(event),
                ));
            }
        }
        x += step;
    }
    x - DOT_SPACING
}

/// The dots of a shared column (V6): every chord's, in one column right of all the noteheads
/// (`rightmost`). Each dot targets its own chord's event, drawn chord by chord; a position an
/// earlier chord already dotted is skipped. Returns the right edge with the dots.
fn draw_shared_dots(cell: &mut Draft, chords: &[Member<'_>], rightmost: f32) -> f32 {
    let mut right = rightmost;
    let mut taken: Vec<i64> = Vec::new();
    for m in chords.iter().filter(|m| m.e.dots > 0) {
        let mut positions = dot_positions(&m.heads, !m.setting.up);
        positions.retain(|p| !taken.contains(p));
        taken.extend(positions.iter().copied());
        right = right.max(draw_dots(
            cell,
            m.e.event,
            &[(positions, m.e.dots)],
            rightmost,
        ));
    }
    right
}

/// Draws a chord's stem (S3, S4) and, when it is not beamed, its flag (S5). The stem runs from
/// the notehead at its root, past the farthest one by the stem length, and at least to the middle
/// line. Returns the stem item's index and the right edge of a flag on an up stem (0 otherwise).
fn draw_stem(
    cell: &mut Draft,
    e: &Gathered,
    heads: &[Head],
    glyph: Glyph,
    setting: ChordSetting,
) -> (usize, f32) {
    let up = setting.up;
    let thickness = ItemKind::Stem.thickness();
    let flags = flag_count(e.base);
    let length = STEM_LENGTHS
        .get(usize::from(flags.saturating_sub(2)))
        .copied()
        .unwrap_or(3.5);
    let lowest_y = position_y(heads.first().map_or(4, |h| h.position));
    let highest_y = position_y(heads.last().map_or(4, |h| h.position));
    // The root (where the stem meets the noteheads) and the free end.
    // In a voiced cell a stem keeps its normal length (V2): reaching for the middle line would
    // drive it through the other voice.
    let (reach_up, reach_down) = if setting.voiced {
        (f32::MAX, f32::MIN)
    } else {
        (MIDDLE_LINE, MIDDLE_LINE)
    };
    let (anchor, root_y, end_y) = if up {
        (
            Anchor::StemUpSe,
            lowest_y,
            (highest_y - length).min(reach_up),
        )
    } else {
        (
            Anchor::StemDownNw,
            highest_y,
            (lowest_y + length).max(reach_down),
        )
    };
    // The root notehead's own x: the chord's shift (V4); the moved note of a second is never at
    // the root.
    let base = setting.dx;
    let fallback = (
        base + if up { glyph.metrics().bbox.ne.x } else { 0.0 },
        root_y,
    );
    let (corner_x, corner_y) = anchor_at(glyph, anchor, base, root_y).unwrap_or(fallback);
    // The anchor is the stem's outer corner (SE for an up stem: its right edge).
    let x = if up {
        corner_x - thickness / 2.0
    } else {
        corner_x + thickness / 2.0
    };
    let (top, bottom) = if up {
        (end_y, corner_y)
    } else {
        (corner_y, end_y)
    };
    let index = cell.items.len();
    cell.items.push(Item::line(
        ItemKind::Stem,
        x,
        top,
        bottom - top,
        target(e.event),
    ));
    cell.top = cell.top.min(top);
    cell.bottom = cell.bottom.max(bottom);
    let mut right = 0.0;
    if !setting.beamed
        && let Some(flag) = flag_glyph(flags, up)
    {
        // The flag's anchor goes on the stem's free corner (NW of an up stem's top, SW of a
        // down stem's bottom).
        let stem_left = x - thickness / 2.0;
        let (flag_anchor, corner) = if up {
            (Anchor::StemUpNw, top)
        } else {
            (Anchor::StemDownSw, bottom)
        };
        let Point { x: fx, y: fy } = flag
            .metrics()
            .anchor(flag_anchor)
            .unwrap_or(Point::new(0.0, 0.0));
        let (ox, oy) = (stem_left - fx, corner + fy);
        cell.items.push(Item::glyph(flag, ox, oy, target(e.event)));
        let (ftop, fbottom) = glyph_span(flag, oy);
        cell.top = cell.top.min(ftop);
        cell.bottom = cell.bottom.max(fbottom);
        if up {
            right = ox + flag.metrics().bbox.ne.x;
        }
    }
    (index, right)
}
