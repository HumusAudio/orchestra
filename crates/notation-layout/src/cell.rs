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
//! ## Not here
//! Grace notes and tuplet brackets (F2.19a2), ties and slurs (F2.19b); several voices on a staff
//! and their collisions (F2.20): every voice drawn on the staff is engraved as if it were alone.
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
    Alteration, BaseValue, Clef, ClefSign, Document, EventBody, GraceAttach, Instrument, Interval,
    KeySignature, Pitch, RestValue, StaffId, Step, Tie, TupletId, TupletNumber,
};
use orchestra_core_time::{BarIndex, BarPosition, Duration, Meter, Rational};
use orchestra_invariant::ok_or_bug;

use self::marks::Marks;
use crate::item::{Item, ItemKind};
use crate::primitive::{clef_change, key_change};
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

/// The diatonic index of the note on the clef's bottom line (see `primitive`); the staff
/// position of a pitch is its diatonic index minus this.
fn bottom_line_index(clef: Clef) -> i64 {
    let reference = match clef.sign() {
        ClefSign::G => 32,
        ClefSign::F => 24,
        ClefSign::C | ClefSign::Percussion => 28,
    };
    reference - 2 * (i64::from(clef.line()) - 1) + 7 * i64::from(clef.octave())
}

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
    let to_written = instrument.transposition().reversed();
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
                            let shown = if options.concert_pitch {
                                n.pitch()
                            } else {
                                // A microtonal transposition cannot be written exactly: show the
                                // concert pitch rather than nothing (ADR-0023 §7).
                                n.pitch().transposed(to_written).unwrap_or(n.pitch())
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
/// become one group of four (S5).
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
    let mut sorted = groups;
    sorted.sort_by_key(|g| g.first().copied());
    let mut out: Vec<Vec<usize>> = Vec::new();
    for g in sorted {
        let merge = out.last().is_some_and(|prev| {
            let same_voice = prev
                .first()
                .zip(g.first())
                .and_then(|(&a, &b)| Some(events.get(a)?.voice == events.get(b)?.voice))
                .unwrap_or(false);
            same_voice
                && eighths(prev)
                && eighths(&g)
                && ((starts_at(prev, Duration::ZERO) && starts_at(&g, quarter))
                    || (starts_at(prev, half)
                        && starts_at(&g, half.checked_add(quarter).unwrap_or(half))))
        });
        match out.last_mut() {
            Some(prev) if merge => prev.extend(g),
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
    pitch.diatonic_index() - bottom_line_index(clef)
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

/// The direction of each event's stem: by its beam group when it has one, else by its own notes
/// (S3); and the group of each event, if any.
fn directions(
    events: &[Gathered],
    groups: &[Vec<usize>],
    clef_at: &dyn Fn(Duration) -> Clef,
) -> (Vec<bool>, Vec<Option<usize>>) {
    let positions_of = |e: &Gathered| {
        let clef = clef_at(e.offset);
        e.notes
            .iter()
            .map(|(_, p, _)| position(*p, clef))
            .collect::<Vec<i64>>()
    };
    let mut up: Vec<bool> = events
        .iter()
        .map(|e| stem_up(positions_of(e).into_iter()))
        .collect();
    let mut group_of: Vec<Option<usize>> = vec![None; events.len()];
    for (g, members) in groups.iter().enumerate().filter(|(_, m)| m.len() >= 2) {
        let direction = stem_up(
            members
                .iter()
                .filter_map(|&i| events.get(i))
                .flat_map(positions_of),
        );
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
    let (up, group_of) = directions(&events, &groups, &clef_at);
    // The stem item of each event, for the beam groups.
    let mut stem_item: Vec<Option<usize>> = vec![None; events.len()];
    // The marks placed on the stem side of beamed stems (F2.19a1), as (event index, item index):
    // a flat list that stays empty, without allocating, in the usual cell with no such mark.
    let mut stem_marks: Vec<(usize, usize)> = Vec::new();
    // Each event's first item, the anchor of a tuplet's number and bracket (F2.19a2); kept only
    // when an event belongs to a tuplet, so the usual cell allocates nothing for it.
    let has_tuplets = events.iter().any(|e| e.tuplet.is_some());
    let mut anchors: Vec<Option<usize>> = if has_tuplets {
        vec![None; events.len()]
    } else {
        Vec::new()
    };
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
    // The graces of the column being engraved, drawn before its events (they come first in time)
    // and placed when the column is complete.
    let mut pending: Vec<Prepared> = Vec::new();
    // The usual bar has neither changes nor graces: skip their bookkeeping at every column
    // (measured: about 6 % of a cell otherwise, F2.19a3).
    let plain = changes.is_empty() && grace_groups.is_empty();

    for (i, e) in events.iter().enumerate() {
        if !plain && (i == 0 || events.get(i - 1).is_some_and(|p| p.offset != e.offset)) {
            // Changes and graces before this offset with no event of their own: a column each.
            extras.alone_before(&mut cell, e.offset);
            // The key and the graces at this offset, before its events.
            pending = extras.prepare(e.offset);
        }
        // Open a column when the offset changes.
        open_column(&mut cell, e.offset);
        let first_item = cell.items.len();
        if let Some(slot) = anchors.get_mut(i) {
            *slot = Some(first_item);
        }
        let (left, right, stem) = if e.notes.is_empty() {
            let drawn = engrave_rest(&mut cell, e);
            marks::draw_on_rest(&mut cell, e.marks, first_item, e.event);
            drawn
        } else {
            let chord = ChordSetting {
                clef: clef_at(e.offset),
                key: extras.key,
                up: up.get(i).copied().unwrap_or(false),
                beamed: group_of.get(i).copied().flatten().is_some(),
            };
            let (left, right, stem, on_stem) =
                engrave_chord(&mut cell, e, chord, &mut extras.state);
            stem_marks.extend(on_stem.into_iter().map(|item| (i, item)));
            (left, right, stem)
        };
        if let Some(slot) = stem_item.get_mut(i) {
            *slot = stem;
        }
        close_column(&mut cell, e, left, right);
        // The column is complete when the next event starts elsewhere: its graces, then its
        // changes, left of everything in it.
        if !plain && events.get(i + 1).is_none_or(|next| next.offset != e.offset) {
            place_left(&mut cell, std::mem::take(&mut pending));
            extras.draw_changes(&mut cell, e.offset);
        }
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
            anchors: &anchors,
            up: &up,
            group_of: &group_of,
            groups: &groups,
        };
        cell.tuplets = tuplets::groups(instrument, bar, doc.bars().len(), &engraved);
    }
    for members in groups.iter().filter(|g| g.len() >= 2) {
        cell.beams
            .push(beam_group(members, &events, &stem_item, &stem_marks, &up));
    }
    cell.finish()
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
            if let crate::item::Shape::Glyph(glyph) = item.shape() {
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
            context,
        }
    }

    /// The cell the cache keeps: every vector turned into a boxed slice, which drops its spare
    /// capacity (they double it while growing). A cell is kept for as long as its bar does not
    /// change, so it holds only what it uses (ADR-0056 EG9; the `shrink_to_fit` of F2.18c2, now
    /// with 8 bytes less per vector). At most one reallocation per vector, once per engraving.
    fn finish(self) -> Cell {
        Cell {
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
        }
    }
}

/// An item index as stored in a column's range. A cell holds a few dozen items; the fallback is
/// never taken and loud in debug builds.
fn item_index(index: usize) -> u32 {
    orchestra_invariant::convert_or(index, u32::MAX)
}

/// Updates the current column with the event just engraved, and records the accidentals its
/// ties carry into the next bar (S6).
fn close_column(cell: &mut Draft, e: &Gathered, left: f32, right: f32) {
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
        column.centred |= e.whole_bar;
    }
    let ends_at_barline = e
        .offset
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

/// Engraves a rest at the current column; returns (left, right, stem item = None).
fn engrave_rest(cell: &mut Draft, e: &Gathered) -> (f32, f32, Option<usize>) {
    let (glyph, y) = rest_glyph(e.base);
    cell.items.push(Item::glyph(glyph, 0.0, y, target(e.event)));
    let (top, bottom) = glyph_span(glyph, y);
    cell.top = cell.top.min(top);
    cell.bottom = cell.bottom.max(bottom);
    let mut right = glyph.metrics().bbox.ne.x;
    let mut x = right + DOT_GAP;
    for _ in 0..e.dots {
        // A rest's dot sits in the space above the middle line (y = 1.5).
        cell.items
            .push(Item::glyph(Glyph::AugmentationDot, x, 1.5, target(e.event)));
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
    let leftmost = heads.iter().map(|h| h.dx).fold(0.0f32, f32::min);
    let rightmost = heads.iter().map(|h| h.dx).fold(0.0f32, f32::max) + glyph.metrics().bbox.ne.x;
    draw_heads(cell, e, &heads, glyph, leftmost, rightmost);
    record_ties(cell, e, &heads, first_item, setting.up);
    let left = draw_accidentals(cell, &heads, setting.key, leftmost, state);
    let mut right = draw_dots(cell, e, &heads, rightmost);
    let mut stem = None;
    if e.base >= BaseValue::Half {
        let (index, flag_right) = draw_stem(cell, e, &heads, glyph, setting);
        stem = Some(index);
        right = right.max(flag_right);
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
/// single note's) on the side opposite the stem. O(n²) for n noteheads, a handful.
fn record_ties(cell: &mut Draft, e: &Gathered, heads: &[Head], first_item: usize, up: bool) {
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
        let above = match twice.cmp(&middle_twice) {
            std::cmp::Ordering::Greater => true,
            std::cmp::Ordering::Less => false,
            std::cmp::Ordering::Equal => !up,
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

/// Draws a chord's dots in spaces (S8): a note on a line (even position) puts its dot in the
/// space above. Returns the right edge of the chord with its dots.
fn draw_dots(cell: &mut Draft, e: &Gathered, heads: &[Head], rightmost: f32) -> f32 {
    if e.dots == 0 {
        return rightmost;
    }
    let mut positions: Vec<i64> = heads
        .iter()
        .map(|h| {
            if h.position % 2 == 0 {
                h.position + 1
            } else {
                h.position
            }
        })
        .collect();
    positions.sort_unstable();
    positions.dedup();
    let mut x = rightmost + DOT_GAP;
    for _ in 0..e.dots {
        for &p in &positions {
            cell.items.push(Item::glyph(
                Glyph::AugmentationDot,
                x,
                position_y(p),
                target(e.event),
            ));
        }
        x += Glyph::AugmentationDot.metrics().advance + DOT_SPACING;
    }
    x - DOT_SPACING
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
    let (anchor, root_y, end_y) = if up {
        (
            Anchor::StemUpSe,
            lowest_y,
            (highest_y - length).min(MIDDLE_LINE),
        )
    } else {
        (
            Anchor::StemDownNw,
            highest_y,
            (lowest_y + length).max(MIDDLE_LINE),
        )
    };
    let fallback = (if up { glyph.metrics().bbox.ne.x } else { 0.0 }, root_y);
    let (corner_x, corner_y) = anchor_at(glyph, anchor, 0.0, root_y).unwrap_or(fallback);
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
