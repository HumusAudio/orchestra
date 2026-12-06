// SPDX-License-Identifier: GPL-3.0-or-later

//! # Dynamics and hairpins, drawn in the row once every bar is placed (step F2.19c1)
//!
//! A dynamic sits at a point of the score (a bar and an offset), a hairpin runs between two
//! points; both belong to an instrument and are shown on one of its staves (the model's
//! `DynamicPlacement`). Like slurs they are read from the model once per row and drawn after
//! everything else of the row (ties, slurs, tuplets), so the cells keep nothing for them and they
//! cost no memory per cell.
//!
//! ## The rules (owner's choices, ADR-0056 precision "Dynamics and hairpins")
//! - **Side.** Always below the staff the model names. Above for sung staves once lyrics exist,
//!   and between the two staves of a piano with F2.20 (several staves).
//! - **Horizontal position of a dynamic.** Its glyph's **optical centre** (Bravura's
//!   `opticalCenter` anchor, the designer's choice: the bowl of a p, not the middle of an mp's
//!   box) is centred on the noteheads (or the rest) of its staff at its point. A point between
//!   two columns is placed by time, between the columns' x (linear in whole notes), plus half a
//!   black notehead, so that it lines up with the noteheads' centres around it.
//! - **Glyphs.** Every named dynamic of the model has a precomposed SMuFL glyph. A dynamic the
//!   model holds as free text (`DynamicMark::Other`) is split into words (F2.19d1, choice T5): a
//!   word made only of dynamic letters (p m f r s z n) is composed from Bravura's single letters,
//!   advance after advance; any other word is set in the score's text face (ADR-0057, `text`),
//!   on the same baseline, a space of that face between words ("più **f**", "subito **p**",
//!   "dolce"). The first word of letters has its optical centre on the noteheads; a text without
//!   one starts at the noteheads' left edge.
//! - **Hairpins written as text** (F2.19d1, choice T4): *cresc.* or *dim.* (never translated:
//!   ADR-0057 ST4) where the wedge would start, then dashes ([`TEXT_DASH`] every
//!   [`TEXT_DASH_PERIOD`], `ItemKind::HairpinDash`) on the chain's centre line from [`WORD_GAP`]
//!   after the word to where the wedge would end; a row it comes into from an earlier one has the
//!   dashes only. *Niente* is not drawn in this style yet.
//! - **Hairpins.** Two thin straight lines (`ItemKind::HairpinLine`), opening to
//!   [`HAIRPIN_OPENING`]. A hairpin starts [`HAIRPIN_GAP`] after the dynamic at its start point,
//!   or at its first notehead's left edge; it ends [`HAIRPIN_GAP`] before the barline when it ends
//!   at a bar's start, even with a dynamic there (LilyPond's `to-barline`: it never crosses the
//!   barline to reach the next bar's first note), else [`HAIRPIN_GAP`] before the dynamic at its
//!   end point, else before the notehead there. With `niente`, Bravura's small circle
//!   stands at the closed end and the lines start (or stop) at its edge.
//! - **Rows.** A hairpin crossing the end of a row stops `ROW_GAP` before it at
//!   [`BREAK_OPENING`] of its full opening, and the next row starts it again at the same opening
//!   after its prefix. A hairpin crossing a whole row is drawn there too (common in long
//!   crescendos), from 0.35 to 0.65 of its opening (0.65 to 0.35 for a diminuendo), so that it
//!   still reads as growing or shrinking.
//! - **Vertical position: chains.** A dynamic and the hairpins that start or end at its point,
//!   and so on along the row, form a **chain** sharing one line (as LilyPond and Dorico do): the
//!   hairpins' centre line meets the dynamics at half the height of an m (Gould: a hairpin points
//!   at the middle of the letters). The chain stands as high as it can with its glyphs at least
//!   [`STAFF_GAP`] below the bottom staff line and [`PADDING`] below everything of its staff
//!   under its whole extent (noteheads, ledger lines, stems, beams, marks, ties, slurs).
//!
//! All distances are in staff spaces and provisional, to be tuned by eye on the continuous view.
//!
//! ## Items and bars
//! A dynamic is one glyph item per glyph (one for every named dynamic) in the bar holding its
//! point. A hairpin is two [`ItemKind::HairpinLine`] items **per bar it crosses**, each in its own
//! bar: an item's x is an `i16` of 1/256 staff space (±128 staff spaces from its bar) and its
//! length a `u16`, so one item for a hairpin over many bars could leave that range; split per bar,
//! every line stays short, and the line of the next bar starts exactly where the stored (rounded)
//! rise of the previous one ended. With `niente`, one more glyph: the circle.
//!
//! ## Cost
//! Per row and instrument: O(log d + k) to find the k dynamics of the row (the model keeps them
//! in score order, a binary search on the bar index), O(h) over the hairpins starting before the
//! row's end (sorted by start only: one that started long before may still reach this row, so
//! those are scanned), O(n²) to join n objects of a staff into chains (n is a few per row), and
//! O(i) over the staff's i items once per chain to find how low it must go. Nothing at all is done
//! for a row whose instruments have neither dynamics nor hairpins.

use std::num::NonZeroU64;

use orchestra_core_model::{
    BarId, Document, DynamicLevel, DynamicMark, Hairpin, HairpinKind, HairpinStyle, Instrument,
    ScorePoint, StaffId,
};
use orchestra_core_time::{BarIndex, Duration};

use crate::column::{BarColumns, whole_notes};
use crate::item::{Item, ItemKind, Shape};
use crate::line::{BarInput, PlacedBar};
use crate::smufl::{Anchor, ENGRAVING_DEFAULTS, Glyph};
use crate::text::{CRESC, DIM, TEXT_ASCENT, TEXT_DESCENT, TEXT_EM, Words};

/// The full opening of a hairpin at its open end, staff spaces (top line to bottom line, centre
/// to centre). Provisional.
pub const HAIRPIN_OPENING: f32 = 1.0;

/// The gap between a hairpin's end and the dynamic or notehead it meets, staff spaces.
/// Provisional.
pub const HAIRPIN_GAP: f32 = 0.5;

/// The least distance between the bottom staff line and the top of a chain's ink (its glyphs and
/// hairpins), staff spaces. Provisional.
pub const STAFF_GAP: f32 = 1.0;

/// The least distance between a chain's ink and anything of its staff above it, staff spaces.
/// Provisional.
pub const PADDING: f32 = 0.5;

/// The opening of a hairpin where a row breaks it, as a fraction of [`HAIRPIN_OPENING`] (owner's
/// choice: half open, at the end of one row and at the start of the next).
pub const BREAK_OPENING: f32 = 0.5;

/// How far a hairpin entering or leaving a row stops from the row's prefix or end, staff spaces
/// (as a slur's, `slur::ROW_GAP`).
const ROW_GAP: f32 = 0.3;

/// How far beyond its objects a chain may reach, staff spaces, when choosing the bars whose ink is
/// read: more than the gaps inside a chain ([`HAIRPIN_GAP`] beside a barline).
const CHAIN_SLACK: f32 = 1.0;

/// The shortest hairpin drawn, staff spaces: a shorter one (two dynamics too close for one, since
/// dynamics do not widen the spacing yet) is left out rather than drawn as a dot.
const MIN_HAIRPIN: f32 = 0.5;

/// The opening of a hairpin crossing a whole row at its start and at its end, as fractions of
/// [`HAIRPIN_OPENING`], for a crescendo (a diminuendo's are the other way round).
const THROUGH_OPENING: (f32, f32) = (0.35, 0.65);

/// The bottom y of a staff's bottom line, from the staff's top line, staff spaces.
const STAFF_BOTTOM: f32 = 4.0;

/// The gap between *cresc.* (or *dim.*) and its first dash, staff spaces. Provisional (F2.19d1).
pub const WORD_GAP: f32 = 0.4;

/// The length of a dash after *cresc.* or *dim.*, staff spaces. Provisional (F2.19d1).
pub const TEXT_DASH: f32 = 0.5;

/// From the start of one dash after *cresc.* or *dim.* to the start of the next, staff spaces:
/// wider than an ottava line's, as engravers space them. Provisional (F2.19d1).
pub const TEXT_DASH_PERIOD: f32 = 1.5;

/// One thing a dynamic draws: a SMuFL symbol of Bravura, or a glyph of the score's text face
/// (F2.19d1, ADR-0057), with its advance (a text glyph's box needs it).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Piece {
    /// A Bravura symbol: a dynamic letter or a precomposed dynamic.
    Symbol(Glyph),
    /// A glyph of the text face.
    Text {
        /// Its ID in the face.
        id: u16,
        /// Its advance, staff spaces.
        advance: f32,
    },
}

impl Piece {
    /// The piece's box from its origin, staff spaces, SMuFL's axes (y up): (left, bottom, right,
    /// top). A text glyph's covers its advance and the face's ascent and descent.
    fn bbox(self) -> (f32, f32, f32, f32) {
        match self {
            Self::Symbol(glyph) => {
                let b = glyph.metrics().bbox;
                (b.sw.x, b.sw.y, b.ne.x, b.ne.y)
            }
            Self::Text { advance, .. } => {
                (0.0, -TEXT_DESCENT * TEXT_EM, advance, TEXT_ASCENT * TEXT_EM)
            }
        }
    }

    /// The pen's move after the piece, staff spaces.
    fn advance(self) -> f32 {
        match self {
            Self::Symbol(glyph) => glyph.metrics().advance,
            Self::Text { advance, .. } => advance,
        }
    }

    /// The piece's item with its origin at (`x`, `y`).
    fn item(self, x: f32, y: f32, target: Option<NonZeroU64>) -> Item {
        match self {
            Self::Symbol(glyph) => Item::glyph(glyph, x, y, target),
            Self::Text { id, advance } => Item::text_glyph(id, x, y, advance, target),
        }
    }
}

/// The pieces of `word` in the text face, each with its x from the word's start (from the
/// shaper's cache when it was shaped before, ADR-0057 ST2). O(glyphs).
fn word_pieces(words: &mut Words, word: &str) -> Vec<(Piece, f32)> {
    words
        .shape(word)
        .iter()
        .map(|g| {
            (
                Piece::Text {
                    id: g.id,
                    advance: g.advance,
                },
                g.x,
            )
        })
        .collect()
}

/// Where the row placed one bar: what `line::place` knew about it, kept for the dynamics (same
/// order and length as the row's `PlacedBar`s).
#[derive(Clone, Copy)]
pub(crate) struct Spot<'a> {
    /// The bar's cells and columns.
    pub input: &'a BarInput<'a>,
    /// Where its first column's spacing origin is, bar-local (after its prefix), staff spaces.
    pub start: f32,
}

/// A point of the score as the row sees it: the bar's index in the document and the offset.
/// Ordered like the score (index, then offset).
pub(crate) type Key = (u32, Duration);

/// A dynamic or a hairpin of one staff, laid out horizontally and waiting for its chain's line.
struct Object {
    /// What it draws, relative to its chain's centre line.
    shape: ObjectShape,
    /// The points it touches (one for a dynamic, the two ends for a hairpin): objects sharing a
    /// point join a chain. `None` for a hairpin's end outside the row.
    points: [Option<Key>; 2],
    /// Its horizontal extent in row coordinates: left, right.
    span: (f32, f32),
    /// Its ink above its chain's centre line (negative: above), staff spaces.
    top: f32,
    /// The model object, for selection.
    target: Option<NonZeroU64>,
}

/// What an [`Object`] draws.
enum ObjectShape {
    /// Pieces (Bravura symbols and text glyphs) with their origins at (`x`, centre line +
    /// `baseline`).
    Dynamic {
        /// Each piece and its origin's x in row coordinates.
        glyphs: Vec<(Piece, f32)>,
        /// Where the glyphs' baseline is below the centre line, staff spaces.
        baseline: f32,
    },
    /// A hairpin from `x0` to `x1` (row coordinates), with these openings at its ends.
    Hairpin {
        /// Start and end x.
        x: (f32, f32),
        /// Openings at the start and at the end, staff spaces.
        opening: (f32, f32),
        /// The niente circle: its glyph origin's x, if any (centred on the centre line).
        circle: Option<f32>,
    },
    /// A hairpin written as text (F2.19d1): *cresc.* or *dim.* (absent where the hairpin comes
    /// from an earlier row), then dashes on the centre line.
    TextHairpin {
        /// The word's glyphs and their origins' x in row coordinates, on the baseline.
        word: Vec<(Piece, f32)>,
        /// Where the glyphs' baseline is below the centre line, staff spaces.
        baseline: f32,
        /// Where the dashes start and end, row coordinates (`end ≤ start`: no dashes).
        dashes: (f32, f32),
    },
}

/// Draws the dynamics and hairpins of the row's staves into the row (`out`, with `spots` the same
/// bars as the row placed them, and `force` the row's spacing force).
pub(crate) fn draw_row(
    source: (&Document, &mut Words),
    staves: (&[StaffId], &[f32]),
    spots: &[Spot<'_>],
    force: f32,
    out: &mut [PlacedBar],
) {
    let (doc, words) = source;
    let (staves, staff_tops) = staves;
    // The instruments of the row's staves, each once (a piano's two staves are one instrument).
    let mut instruments: Vec<&Instrument> = Vec::new();
    for staff in staves {
        if let Some((instrument, _)) = doc.staff(*staff)
            && !instruments.iter().any(|i| i.id() == instrument.id())
        {
            instruments.push(instrument);
        }
    }
    if instruments
        .iter()
        .all(|i| i.dynamics().is_empty() && i.hairpins().is_empty())
    {
        return;
    }
    let index_of = |bar: BarId| doc.bars().index_of(bar).map(BarIndex::get);
    let Some(row) = Row::new(doc, spots, force, out) else {
        return;
    };
    let (first, last) = (row.first, row.last);
    // A point's key; one whose bar is missing sorts after everything (never in the row).
    let key = |p: ScorePoint| -> Key { (index_of(p.bar).unwrap_or(u32::MAX), p.offset) };
    // Each staff's objects, laid out horizontally.
    let mut by_staff: Vec<Vec<Object>> = Vec::with_capacity(staves.len());
    for (s, staff) in staves.iter().enumerate() {
        let mut objects: Vec<Object> = Vec::new();
        let Some((instrument, _)) = doc.staff(*staff) else {
            by_staff.push(objects);
            continue;
        };
        // The dynamics of the row: a binary search for the first one in or after the row's first
        // bar (the list is in score order), then until the first one after its last bar.
        let dynamics = instrument.dynamics();
        let from = dynamics.partition_point(|d| key(d.at()).0 < first);
        for dynamic in dynamics.iter().skip(from) {
            let at = key(dynamic.at());
            if at.0 > last {
                break;
            }
            if dynamic.placement().staff != *staff {
                continue;
            }
            let id = dynamic.id().get();
            if let Some(object) = row.dynamic(s, at, (dynamic.mark(), id), words) {
                objects.push(object);
            }
        }
        // The hairpins reaching the row: started before its end and ending in or after it.
        let hairpins = instrument.hairpins();
        let until = hairpins.partition_point(|h| key(h.start()).0 <= last);
        for hairpin in hairpins.iter().take(until) {
            if hairpin.placement().staff != *staff || key(hairpin.end()).0 < first {
                continue;
            }
            let ends = (key(hairpin.start()), key(hairpin.end()));
            if let Some(object) = row.hairpin(s, ends, hairpin, (&objects, words)) {
                objects.push(object);
            }
        }
        by_staff.push(objects);
    }
    if by_staff.iter().all(Vec::is_empty) {
        return;
    }
    // The ink of every staff, in one pass over the row's items, then each staff's chains.
    let wanted: Vec<bool> = by_staff.iter().map(|o| !o.is_empty()).collect();
    let reached = reached_bars(row.out, &by_staff);
    let ink = staff_ink(row.out, staff_tops, (&wanted, &reached));
    let mut drawn: Vec<(usize, Item)> = Vec::new();
    for (s, objects) in by_staff.iter().enumerate() {
        if objects.is_empty() {
            continue;
        }
        let staff_top = staff_tops.get(s).copied().unwrap_or(0.0);
        let obstacles = ink.get(s).map_or(&[][..], Vec::as_slice);
        place_chains(&row, (staff_top, obstacles), objects, &mut drawn);
    }
    // Into the bars, bar-local.
    for (bar, item) in drawn {
        if let Some(b) = out.get_mut(bar) {
            let moved = item.moved(-b.x, 0.0);
            b.items.push(moved);
        }
    }
}

/// The bars of the row some object reaches (with [`CHAIN_SLACK`] on each side, so the small gaps
/// inside a chain, between a hairpin and its dynamics, are covered too): only their items can
/// stand above a chain. O(bars × objects), both small.
fn reached_bars(out: &[PlacedBar], by_staff: &[Vec<Object>]) -> Vec<bool> {
    out.iter()
        .map(|bar| {
            by_staff.iter().flatten().any(|o| {
                o.span.0 - CHAIN_SLACK < bar.x + bar.width && o.span.1 + CHAIN_SLACK > bar.x
            })
        })
        .collect()
}

/// What the row's layout functions share: where every bar and column of the row stands. Shared
/// with the ottava lines (`crate::ottava`, F2.19c2b), which find noteheads the same way.
pub(crate) struct Row<'a, 'b> {
    /// The document.
    pub(crate) doc: &'a Document,
    /// The placed bars' cells, columns and spacing origins.
    pub(crate) spots: &'a [Spot<'b>],
    /// Each bar's column x under the row's force, from its spacing origin (as `spots`).
    xs: Vec<Vec<f32>>,
    /// The placed bars.
    pub(crate) out: &'a [PlacedBar],
    /// The index of the row's first bar.
    pub(crate) first: u32,
    /// The index of the row's last bar.
    pub(crate) last: u32,
    /// The row's spacing force.
    force: f32,
}

impl<'a, 'b> Row<'a, 'b> {
    /// The row of the placed bars `out` (with `spots` the same bars as the row placed them, and
    /// `force` the row's spacing force): every bar's column x computed once, since every object
    /// reads them. `None` for an empty row, or one whose bars the document does not have.
    /// O(columns of the row).
    pub(crate) fn new(
        doc: &'a Document,
        spots: &'a [Spot<'b>],
        force: f32,
        out: &'a [PlacedBar],
    ) -> Option<Self> {
        // The row's first and last bar indices: bars in a row are consecutive.
        let index_of = |bar: BarId| doc.bars().index_of(bar).map(BarIndex::get);
        let first = out.first().and_then(|b| index_of(b.bar))?;
        let last = out.last().and_then(|b| index_of(b.bar))?;
        let xs = spots
            .iter()
            .map(|spot| {
                let mut xs = Vec::new();
                spot.input.columns.column_x(force, &mut xs);
                xs
            })
            .collect();
        Some(Self {
            doc,
            spots,
            xs,
            out,
            first,
            last,
            force,
        })
    }

    /// The position in the row of the bar with index `bar`, if it is in the row.
    pub(crate) fn position(&self, bar: u32) -> Option<usize> {
        if bar < self.first || bar > self.last {
            return None;
        }
        usize::try_from(bar - self.first).ok()
    }

    /// Where the noteheads (or the rest) of staff `s` at point `at` stand, in row coordinates:
    /// (left, right), or the place of a notehead if nothing of the staff starts there (a point
    /// between columns, by time). `None` for a point outside the row. Grace notes are left out.
    pub(crate) fn heads(&self, staff: usize, at: Key) -> Option<(f32, f32)> {
        self.heads_with(staff, at, false)
    }

    /// As [`heads`](Self::heads), with the small noteheads of the column's grace notes too when
    /// `graces` is set: an ottava line starting at a point covers the graces there, so its sign
    /// starts at the first of them (F2.19c2b, found on the continuous view).
    pub(crate) fn heads_with(&self, staff: usize, at: Key, graces: bool) -> Option<(f32, f32)> {
        let pos = self.position(at.0)?;
        let spot = self.spots.get(pos)?;
        let bar = self.out.get(pos)?;
        let columns = spot.input.columns;
        let xs = self.xs.get(pos).map_or(&[][..], Vec::as_slice);
        let origin = bar.x + spot.start;
        // The staff's own column at this offset: the union of its noteheads' and rests' boxes.
        if let Some(cell) = spot.input.cells.get(staff)
            && let Some(column) = cell.columns.iter().find(|c| c.offset == at.1)
            && let Some(column_x) = columns.index_of(at.1).and_then(|k| xs.get(k).copied())
        {
            let mut found: Option<(f32, f32)> = None;
            for index in (column.items.start as usize)..(column.items.end as usize) {
                let Some(item) = cell.items.get(index) else {
                    continue;
                };
                if let Shape::Glyph(glyph) = item.shape()
                    && (graces || item.scale() >= 1.0)
                    && is_head_or_rest(glyph)
                {
                    let (left, _, right, _) = item.bounds();
                    found =
                        Some(found.map_or((left, right), |(fl, fr)| (fl.min(left), fr.max(right))));
                }
            }
            if let Some((left, right)) = found {
                return Some((origin + column_x + left, origin + column_x + right));
            }
        }
        let x = origin + self.by_time(at, columns, xs);
        let head = Glyph::NoteheadBlack.metrics().bbox;
        Some((x + head.sw.x, x + head.ne.x))
    }

    /// The x of a point between columns (or where its staff has no notehead), from the bar's
    /// spacing origin: by time, between the merged columns around the offset (`xs`, their x), the
    /// last one running to the barline at the bar's length. Linear in whole notes. O(log c).
    fn by_time(&self, at: Key, columns: &BarColumns, xs: &[f32]) -> f32 {
        let length = self
            .doc
            .meter_map()
            .bar_length(BarIndex::new(at.0))
            .unwrap_or(Duration::ZERO);
        let before = columns
            .offsets
            .partition_point(|o| *o <= at.1)
            .saturating_sub(1);
        let (t0, x0) = (
            columns
                .offsets
                .get(before)
                .copied()
                .unwrap_or(Duration::ZERO),
            xs.get(before).copied().unwrap_or(0.0),
        );
        let (t1, x1) = match (columns.offsets.get(before + 1), xs.get(before + 1)) {
            (Some(time), Some(next_x)) => (*time, *next_x),
            _ => (length, columns.width(self.force)),
        };
        let span = whole_notes(t1.checked_sub(t0).unwrap_or(Duration::ZERO));
        let part = whole_notes(at.1.checked_sub(t0).unwrap_or(Duration::ZERO));
        let fraction = if span > 0.0 {
            (part / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        x0 + fraction * (x1 - x0)
    }

    /// The dynamic `mark` (with its model ID) of staff `s` at `at`, laid out horizontally; `None`
    /// for an empty one or one whose point is not in the row.
    ///
    /// # Pieces (F2.19d1, owner's choice T5)
    /// A named dynamic is its one Bravura glyph. A free text is split into words: a word made only
    /// of dynamic letters (p m f r s z n) is composed from Bravura's letters, any other word is
    /// shaped in the score's text face ("più **f**", "subito **p**", "dolce"), the words a space
    /// of the text face apart. When a word of dynamic letters is there, the first one's optical
    /// centre (its glyph's `opticalCenter`, or the middle of composed letters) stands on the
    /// noteheads, as for any dynamic; a text without one starts at the noteheads' left edge.
    fn dynamic(
        &self,
        s: usize,
        at: Key,
        mark: (&DynamicMark, u64),
        words: &mut Words,
    ) -> Option<Object> {
        let (mark, id) = mark;
        let (origins, letters) = pieces_of(mark, words)?;
        let (left, right) = self.heads(s, at)?;
        let centre = f32::midpoint(left, right);
        // The box of all the pieces, relative to the first origin and the baseline (y up).
        let (mut l, mut r, mut top) = (f32::MAX, f32::MIN, f32::MIN);
        for (piece, dx) in &origins {
            let (bl, _, br, bt) = piece.bbox();
            l = l.min(dx + bl);
            r = r.max(dx + br);
            top = top.max(bt);
        }
        // The optical centre of the first word of dynamic letters (one glyph's anchor, or the
        // middle of composed letters); without one, the text starts at the noteheads' left edge.
        let x = match letters.and_then(|range| origins.get(range)) {
            Some([(Piece::Symbol(glyph), dx)]) => {
                let (bl, _, br, _) = Piece::Symbol(*glyph).bbox();
                let anchor = glyph
                    .metrics()
                    .anchor(Anchor::OpticalCenter)
                    .map_or(f32::midpoint(bl, br), |p| p.x);
                centre - (dx + anchor)
            }
            Some(word) => {
                let (wl, wr) = word.iter().fold((f32::MAX, f32::MIN), |(a, b), (p, dx)| {
                    let (bl, _, br, _) = p.bbox();
                    (a.min(dx + bl), b.max(dx + br))
                });
                centre - f32::midpoint(wl, wr)
            }
            None => left - l,
        };
        // The baseline stands half an m's height below the centre line.
        let baseline = Glyph::DynamicMezzo.metrics().bbox.ne.y / 2.0;
        Some(Object {
            shape: ObjectShape::Dynamic {
                glyphs: origins.iter().map(|(g, dx)| (*g, x + dx)).collect(),
                baseline,
            },
            points: [Some(at), None],
            span: (x + l, x + r),
            top: baseline - top,
            target: NonZeroU64::new(id),
        })
    }

    /// The hairpin of staff `s` between `ends`, laid out horizontally against the dynamics already
    /// laid out (`context.0`); `None` for one too short to draw or entirely outside the row. A
    /// hairpin written as text becomes *cresc.* or *dim.* and dashes, between the same ends
    /// (F2.19d1), its word shaped with `context.1`.
    fn hairpin(
        &self,
        s: usize,
        ends: (Key, Key),
        hairpin: &Hairpin,
        context: (&[Object], &mut Words),
    ) -> Option<Object> {
        let (dynamics, words) = context;
        let shape = hairpin.shape();
        let (start, end) = ends;
        let first_bar = self.out.first()?;
        let last_bar = self.out.last()?;
        // The span of the dynamic at a point, if there is one on this staff.
        let dynamic_at = |at: Key| {
            dynamics
                .iter()
                .find(|d| matches!(d.shape, ObjectShape::Dynamic { .. }) && d.points[0] == Some(at))
                .map(|d| d.span)
        };
        // The start: after a dynamic there, or at the first notehead's left edge; the row's start
        // after its prefix if it began in an earlier row.
        let start_in = self.position(start.0).is_some();
        let x0 = if start_in {
            match dynamic_at(start) {
                Some((_, right)) => right + HAIRPIN_GAP,
                None => self.heads(s, start)?.0,
            }
        } else {
            first_bar.x + first_bar.prefix_end + ROW_GAP
        };
        // The end: before a dynamic there; before the barline when it ends at a bar's start
        // (that bar may be the one after the row: then it ends at the row's last barline, not
        // across the break); before the notehead there; the row's end if it goes on.
        let ends_at_barline = end.1.is_zero() && end.0 > start.0;
        let end_in = self.position(end.0).is_some() || (ends_at_barline && end.0 == self.last + 1);
        let x1 = if end_in {
            if ends_at_barline {
                // The barline closing the bar before the end point, even with a dynamic at the
                // end point (LilyPond's `to-barline`: the dynamic stands on the next bar's first
                // note, the hairpin does not cross the barline to reach it). The barline starts
                // where that bar's spacing ends, whatever its kind (single, double, repeat).
                let before = self.position(end.0 - 1)?;
                let bar = self.out.get(before)?;
                let spot = self.spots.get(before)?;
                bar.x + spot.start + spot.input.columns.width(self.force) - HAIRPIN_GAP
            } else if let Some((left, _)) = dynamic_at(end) {
                left - HAIRPIN_GAP
            } else {
                self.heads(s, end)?.0 - HAIRPIN_GAP
            }
        } else {
            last_bar.x + last_bar.width - ROW_GAP
        };
        if shape.style == HairpinStyle::Text {
            let word = match shape.kind {
                HairpinKind::Crescendo => CRESC,
                HairpinKind::Diminuendo => DIM,
            };
            return text_hairpin(
                (x0, x1),
                (start_in, end_in),
                (start, end),
                word_pieces(words, word),
                NonZeroU64::new(hairpin.id().get()),
            );
        }
        // The openings at the two ends (see the module docs), for a crescendo.
        let full = HAIRPIN_OPENING;
        let (mut open0, mut open1) = match (start_in, end_in) {
            (true, true) => (0.0, full),
            (true, false) => (0.0, BREAK_OPENING * full),
            (false, true) => (BREAK_OPENING * full, full),
            (false, false) => (THROUGH_OPENING.0 * full, THROUGH_OPENING.1 * full),
        };
        // A diminuendo is the crescendo's mirror in opening, not in time: open where the
        // crescendo is closed, at the same ends.
        if shape.kind == HairpinKind::Diminuendo {
            (open0, open1) = (full - open0, full - open1);
        }
        // The niente circle at the closed end, when that end is drawn in this row.
        let circle_glyph = Glyph::DynamicNienteForHairpin.metrics().bbox;
        let circle_width = circle_glyph.ne.x - circle_glyph.sw.x;
        let (mut line0, mut line1) = (x0, x1);
        let mut circle = None;
        if shape.niente {
            match shape.kind {
                HairpinKind::Crescendo if start_in => {
                    circle = Some(x0 - circle_glyph.sw.x);
                    line0 = x0 + circle_width;
                }
                HairpinKind::Diminuendo if end_in => {
                    circle = Some(x1 - circle_glyph.ne.x);
                    line1 = x1 - circle_width;
                }
                _ => {}
            }
        }
        if line1 - line0 < MIN_HAIRPIN {
            return None;
        }
        let half = open0.max(open1) / 2.0 + ENGRAVING_DEFAULTS.hairpin_thickness / 2.0;
        let circle_half = (circle_glyph.ne.y - circle_glyph.sw.y) / 2.0;
        Some(Object {
            shape: ObjectShape::Hairpin {
                x: (line0, line1),
                opening: (open0, open1),
                circle,
            },
            points: [start_in.then_some(start), end_in.then_some(end)],
            span: (x0, x1),
            top: -half.max(if circle.is_some() { circle_half } else { 0.0 }),
            target: NonZeroU64::new(hairpin.id().get()),
        })
    }
}

/// Whether a glyph is a notehead or a rest: what a dynamic is centred on.
const fn is_head_or_rest(glyph: Glyph) -> bool {
    matches!(
        glyph,
        Glyph::NoteheadDoubleWhole
            | Glyph::NoteheadWhole
            | Glyph::NoteheadHalf
            | Glyph::NoteheadBlack
            | Glyph::RestMaxima
            | Glyph::RestLonga
            | Glyph::RestDoubleWhole
            | Glyph::RestWhole
            | Glyph::RestHalf
            | Glyph::RestQuarter
            | Glyph::Rest8th
            | Glyph::Rest16th
            | Glyph::Rest32nd
            | Glyph::Rest64th
            | Glyph::Rest128th
    )
}

/// A dynamic's pieces with their origins' x, and the range of its first word of dynamic letters.
type Pieces = (Vec<(Piece, f32)>, Option<std::ops::Range<usize>>);

/// The pieces of a dynamic with their origins' x from the first's, and the range of those of its
/// first word of dynamic letters, if it has one (see [`Row::dynamic`]). `None` for a text with no
/// word at all. O(n) in the text, plus shaping its words of text.
fn pieces_of(mark: &DynamicMark, words: &mut Words) -> Option<Pieces> {
    // Every named dynamic, and a free text made only of dynamic letters: Bravura alone.
    if let Some(glyphs) = glyphs_of(mark) {
        let mut out = Vec::with_capacity(glyphs.len());
        let mut pen = 0.0;
        for glyph in glyphs {
            out.push((Piece::Symbol(glyph), pen));
            pen += glyph.metrics().advance;
        }
        let range = (!out.is_empty()).then_some(0..out.len());
        return Some((out, range));
    }
    let DynamicMark::Other(other) = mark else {
        return None;
    };
    let space = words.space();
    let mut out: Vec<(Piece, f32)> = Vec::new();
    let mut letters = None;
    let mut pen = 0.0;
    for word in other.text().split_whitespace() {
        if !out.is_empty() {
            pen += space;
        }
        let start = out.len();
        let symbols: Option<Vec<Glyph>> = word.chars().map(letter_glyph).collect();
        if let Some(symbols) = symbols {
            for glyph in symbols {
                out.push((Piece::Symbol(glyph), pen));
                pen += glyph.metrics().advance;
            }
            if letters.is_none() {
                letters = Some(start..out.len());
            }
        } else {
            let shaped = word_pieces(words, word);
            let width = shaped.last().map_or(0.0, |(p, x)| x + p.advance());
            out.extend(shaped.into_iter().map(|(p, x)| (p, pen + x)));
            pen += width;
        }
    }
    (!out.is_empty()).then_some((out, letters))
}

/// A hairpin written as text (F2.19d1) between `x` (its start and end, row coordinates, as a
/// wedge's would be), whose ends are in the row or not (`inside`): *cresc.* or *dim.* (`word`,
/// shaped) where it starts in the row, then dashes after [`WORD_GAP`] to its end; dashes only
/// where it comes from an earlier row (owner's choice T4). `None` when nothing would be drawn.
fn text_hairpin(
    x: (f32, f32),
    inside: (bool, bool),
    points: (Key, Key),
    word: Vec<(Piece, f32)>,
    target: Option<NonZeroU64>,
) -> Option<Object> {
    let (x0, x1) = x;
    let (start_in, end_in) = inside;
    // The word's baseline: on the dynamics' baseline, half an m below the centre line.
    let baseline = Glyph::DynamicMezzo.metrics().bbox.ne.y / 2.0;
    let (word, dash_start) = if start_in {
        let placed: Vec<(Piece, f32)> = word.into_iter().map(|(p, dx)| (p, x0 + dx)).collect();
        let right = placed.last().map_or(x0, |(p, x)| x + p.advance());
        (placed, right + WORD_GAP)
    } else {
        (Vec::new(), x0)
    };
    if word.is_empty() && x1 - dash_start < MIN_HAIRPIN {
        return None;
    }
    let half_dash = ENGRAVING_DEFAULTS.hairpin_thickness / 2.0;
    let top = if word.is_empty() {
        -half_dash
    } else {
        (baseline - TEXT_ASCENT * TEXT_EM).min(-half_dash)
    };
    let right = x1.max(dash_start);
    Some(Object {
        shape: ObjectShape::TextHairpin {
            word,
            baseline,
            dashes: (dash_start, x1),
        },
        points: [start_in.then_some(points.0), end_in.then_some(points.1)],
        span: (x0, right),
        top,
        target,
    })
}

/// The glyphs of a dynamic: one precomposed glyph for every named dynamic, the single letters for
/// free text made only of dynamic letters, `None` for any other text (it needs a text face).
fn glyphs_of(mark: &DynamicMark) -> Option<Vec<Glyph>> {
    let one = match mark {
        DynamicMark::Level(level) => level_glyph(*level),
        DynamicMark::Sf => Glyph::DynamicSforzando1,
        DynamicMark::Sfz => Glyph::DynamicSforzato,
        DynamicMark::Sffz => Glyph::DynamicSforzatoFF,
        DynamicMark::Fz => Glyph::DynamicForzando,
        DynamicMark::Rf => Glyph::DynamicRinforzando1,
        DynamicMark::Rfz => Glyph::DynamicRinforzando2,
        DynamicMark::Fp => Glyph::DynamicFortePiano,
        DynamicMark::Sfp => Glyph::DynamicSforzandoPiano,
        DynamicMark::Sfpp => Glyph::DynamicSforzandoPianissimo,
        DynamicMark::Pf => Glyph::DynamicPF,
        DynamicMark::Niente => Glyph::DynamicNiente,
        DynamicMark::Other(other) => {
            // Letter by letter, or nothing at all: a text with any other character (a space, an
            // accented letter, "più") is not composed half-way.
            return other.text().chars().map(letter_glyph).collect();
        }
    };
    Some(vec![one])
}

/// The precomposed glyph of a dynamic level.
const fn level_glyph(level: DynamicLevel) -> Glyph {
    match level {
        DynamicLevel::Pppppp => Glyph::DynamicPPPPPP,
        DynamicLevel::Ppppp => Glyph::DynamicPPPPP,
        DynamicLevel::Pppp => Glyph::DynamicPPPP,
        DynamicLevel::Ppp => Glyph::DynamicPPP,
        DynamicLevel::Pp => Glyph::DynamicPP,
        DynamicLevel::P => Glyph::DynamicPiano,
        DynamicLevel::Mp => Glyph::DynamicMP,
        DynamicLevel::Mf => Glyph::DynamicMF,
        DynamicLevel::F => Glyph::DynamicForte,
        DynamicLevel::Ff => Glyph::DynamicFF,
        DynamicLevel::Fff => Glyph::DynamicFFF,
        DynamicLevel::Ffff => Glyph::DynamicFFFF,
        DynamicLevel::Fffff => Glyph::DynamicFFFFF,
        DynamicLevel::Ffffff => Glyph::DynamicFFFFFF,
    }
}

/// The SMuFL letter of a dynamic letter, `None` for any other character.
const fn letter_glyph(c: char) -> Option<Glyph> {
    match c {
        'p' => Some(Glyph::DynamicPiano),
        'm' => Some(Glyph::DynamicMezzo),
        'f' => Some(Glyph::DynamicForte),
        'r' => Some(Glyph::DynamicRinforzando),
        's' => Some(Glyph::DynamicSforzando),
        'z' => Some(Glyph::DynamicZ),
        'n' => Some(Glyph::DynamicNiente),
        _ => None,
    }
}

/// Joins `objects` (one staff's) into chains, finds each chain's line and pushes their items as
/// (row position of the bar, item in row coordinates).
fn place_chains(
    row: &Row<'_, '_>,
    staff: (f32, &[(f32, f32, f32)]),
    objects: &[Object],
    drawn: &mut Vec<(usize, Item)>,
) {
    // The staff's top line and its ink (`staff_ink`).
    let (staff_top, obstacles) = staff;
    // Union–find over the objects: two objects sharing a point share a chain. O(n²) pairs, n a
    // few per row; path halving keeps each lookup short.
    let mut parent: Vec<usize> = (0..objects.len()).collect();
    for (a, oa) in objects.iter().enumerate() {
        for (b, ob) in objects.iter().enumerate().skip(a + 1) {
            let shares = oa
                .points
                .iter()
                .flatten()
                .any(|p| ob.points.iter().flatten().any(|q| q == p));
            if shares {
                let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
                if let Some(slot) = parent.get_mut(rb) {
                    *slot = ra;
                }
            }
        }
    }
    let mut done = vec![false; objects.len()];
    for k in 0..objects.len() {
        let chain_root = root(&mut parent, k);
        if done.get(chain_root).copied().unwrap_or(true) {
            continue;
        }
        if let Some(slot) = done.get_mut(chain_root) {
            *slot = true;
        }
        let members: Vec<&Object> = (0..objects.len())
            .filter(|&m| root(&mut parent, m) == chain_root)
            .filter_map(|m| objects.get(m))
            .collect();
        let left = members.iter().map(|o| o.span.0).fold(f32::MAX, f32::min);
        let right = members.iter().map(|o| o.span.1).fold(f32::MIN, f32::max);
        let top = members.iter().map(|o| o.top).fold(0.0, f32::min);
        // How low the staff's ink reaches under the chain.
        let reach = obstacles
            .iter()
            .filter(|(l, r, _)| *r > left && *l < right)
            .map(|(_, _, bottom)| *bottom)
            .fold(f32::MIN, f32::max);
        let floor = (staff_top + STAFF_BOTTOM + STAFF_GAP).max(reach + PADDING);
        let centre = floor - top;
        for object in members {
            emit(row.out, object, centre, drawn);
        }
    }
}

/// The root of `k`'s set in a union–find forest (`parent[k] == k` at a root), halving the path on
/// the way (each node visited is pointed at its grandparent). An index outside the forest is its
/// own root.
fn root(parent: &mut [usize], mut k: usize) -> usize {
    while let Some(&up) = parent.get(k) {
        if up == k {
            break;
        }
        let grand = parent.get(up).copied().unwrap_or(up);
        if let Some(slot) = parent.get_mut(k) {
            *slot = grand;
        }
        k = grand;
    }
    k
}

/// The ink of every staff in the row, in row coordinates: (left, right, bottom) per item, one list
/// per staff of `staff_tops` (top to bottom), each item going to the staff whose middle line is
/// nearest its centre (as for slurs). Staff lines and barlines are left out (they end at the bottom
/// line, which [`STAFF_GAP`] already clears). A slur below (its ends, then its peak) counts with
/// its real curve: its lowest point over each stretch of a staff space, so a chain under only its
/// end is not pushed below its peak.
///
/// # Cost
/// One pass over the row's items, O(i log s) for i items and s staves (the nearest staff by a
/// binary search on the staves' tops). Computing it per staff instead would read every staff's
/// items once for each staff with dynamics: on a full score, O(s × i), which the `row`
/// benchmark of the full score measured at more than twice the whole row's cost. Only the staves
/// marked in `wanted` (those with dynamics or hairpins) keep their ink, and an item's box is moved
/// into row coordinates as plain numbers rather than by moving the item (which rounds). Only the
/// bars marked in `wanted.1` are read (those some dynamic or hairpin reaches).
fn staff_ink(
    out: &[PlacedBar],
    staff_tops: &[f32],
    wanted: (&[bool], &[bool]),
) -> Vec<Vec<(f32, f32, f32)>> {
    let (wanted, reached) = wanted;
    let mut ink: Vec<Vec<(f32, f32, f32)>> = vec![Vec::new(); staff_tops.len()];
    // The staff an item at height `y` belongs to, if its ink is wanted (a staff with dynamics or
    // hairpins): the items of the other staves are only sorted out, never stored. The band of
    // the last staff found is remembered: a bar's items come staff by staff, so the binary search
    // of `nearest_staff` is rarely needed.
    let mut band = Band::default();
    let mut wanted_staff = |y: f32| {
        if !band.holds(y) {
            band = Band::of(staff_tops, nearest_staff(staff_tops, y));
        }
        wanted
            .get(band.staff)
            .copied()
            .unwrap_or(false)
            .then_some(band.staff)
    };
    for (bar, _) in out.iter().zip(reached).filter(|(_, reached)| **reached) {
        // Bar-local items, their boxes moved by the bar's x afterwards: moving each item first
        // (`Item::moved`) rounds two coordinates per item, which on the full score was most of
        // this function's cost.
        let dx = bar.x;
        let mut items = bar.items.iter().copied().peekable();
        while let Some(item) = items.next() {
            // Sorted by kind, read directly from the item: decoding its shape first would decode
            // it twice (`bounds` does it again).
            match item.kind() {
                // Staff lines and barlines are cleared by STAFF_GAP; a lone peak (its slur
                // above, or already read with its curve) adds nothing.
                ItemKind::StaffLine
                | ItemKind::ThinBarline
                | ItemKind::ThickBarline
                | ItemKind::SlurPeak => {}
                ItemKind::SlurAbove => {
                    let _ = items.next_if(|p| p.kind() == ItemKind::SlurPeak);
                }
                ItemKind::SlurBelow => {
                    let Some(peak) = items.next_if(|p| p.kind() == ItemKind::SlurPeak) else {
                        continue;
                    };
                    let Shape::Slur { length, rise, .. } = item.shape() else {
                        continue;
                    };
                    if let Some(list) = wanted_staff(item.y()).and_then(|k| ink.get_mut(k)) {
                        slur_ink((item, peak, dx), (length, rise), list);
                    }
                }
                _ => {
                    let (l, t, r, b) = item.bounds();
                    if let Some(list) =
                        wanted_staff(f32::midpoint(t, b)).and_then(|k| ink.get_mut(k))
                    {
                        list.push((l + dx, r + dx, b));
                    }
                }
            }
        }
    }
    ink
}

/// The heights that belong to one staff: those nearer its middle line than any other staff's,
/// `lo < y ≤ hi` (a height exactly halfway between two staves belongs to the upper one, as in
/// [`nearest_staff`]). The default holds nothing, so the first lookup always searches.
#[derive(Clone, Copy)]
struct Band {
    /// The staff's index in the row.
    staff: usize,
    /// The band's upper edge (excluded), staff spaces.
    lo: f32,
    /// The band's lower edge (included), staff spaces.
    hi: f32,
}

impl Default for Band {
    fn default() -> Self {
        Self {
            staff: 0,
            lo: f32::MAX,
            hi: f32::MIN,
        }
    }
}

impl Band {
    /// The band of staff `k` among `staff_tops` (ascending). O(1).
    fn of(staff_tops: &[f32], k: usize) -> Self {
        let middle = |j: usize| staff_tops.get(j).map(|top| top + 2.0);
        let here = middle(k).unwrap_or(0.0);
        let lo = k
            .checked_sub(1)
            .and_then(middle)
            .map_or(f32::MIN, |above| f32::midpoint(above, here));
        let hi = middle(k + 1).map_or(f32::MAX, |below| f32::midpoint(here, below));
        Self { staff: k, lo, hi }
    }

    /// Whether height `y` belongs to this band. O(1).
    fn holds(&self, y: f32) -> bool {
        y > self.lo && y <= self.hi
    }
}

/// The index of the staff of `staff_tops` (top lines, ascending: top to bottom) whose middle line
/// (two staff spaces below its top) is nearest `y`; the upper one when `y` is exactly halfway.
/// O(log s).
pub(crate) fn nearest_staff(staff_tops: &[f32], y: f32) -> usize {
    // The first staff whose middle line is at or below y; the nearest is it or the one above.
    let below = staff_tops.partition_point(|top| top + 2.0 < y);
    let distance = |k: usize| {
        staff_tops
            .get(k)
            .map_or(f32::MAX, |top| (top + 2.0 - y).abs())
    };
    match below.checked_sub(1) {
        Some(above) if distance(above) <= distance(below) => above,
        _ => below.min(staff_tops.len().saturating_sub(1)),
    }
}

/// The lowest points of a slur below, one per stretch of about a staff space: its centre line is
/// `chord(u) + 4·h·u·(1 − u)` (`slur` module), with `h` from its peak; half its middle thickness
/// is added. `slur` is the curve item, its peak and the x of their bar in the row (both items are
/// bar-local). O(length).
fn slur_ink(slur: (Item, Item, f32), size: (f32, f32), ink: &mut Vec<(f32, f32, f32)>) {
    let (curve, peak, dx) = slur;
    let (length, rise) = size;
    if length <= 0.0 {
        return;
    }
    let (x, y) = (curve.x() + dx, curve.y());
    let height = peak.y() - (y + rise / 2.0);
    let half = ENGRAVING_DEFAULTS.slur_midpoint_thickness / 2.0;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a slur is at most a few hundred staff spaces long; clamped to 1..=512 first"
    )]
    let steps = length.ceil().clamp(1.0, 512.0) as usize;
    #[expect(
        clippy::cast_precision_loss,
        reason = "at most 512 steps, exact in f32"
    )]
    let step = length / steps as f32;
    let at = |u: f32| y + u * rise + 4.0 * height * u * (1.0 - u);
    for k in 0..steps {
        #[expect(
            clippy::cast_precision_loss,
            reason = "at most 512 steps, exact in f32"
        )]
        let (a, b) = (k as f32 * step, (k + 1) as f32 * step);
        // The centre line is a parabola in u: its lowest point over [a, b] is at an end or at the
        // vertex (u = ½ when the chord is level; the ends and the midpoint bound it closely).
        let (ua, ub) = (a / length, b / length);
        let lowest = at(ua).max(at(ub)).max(at(f32::midpoint(ua, ub)));
        ink.push((x + a, x + b, lowest + half));
    }
}

/// Pushes an object's items, its chain's centre line at `centre` (row coordinates).
fn emit(out: &[PlacedBar], object: &Object, centre: f32, drawn: &mut Vec<(usize, Item)>) {
    // The bar of the row holding x (the last one for x past the row's end).
    let bar_at = |x: f32| {
        out.iter()
            .rposition(|b| b.x <= x)
            .unwrap_or(0)
            .min(out.len().saturating_sub(1))
    };
    match &object.shape {
        ObjectShape::Dynamic { glyphs, baseline } => {
            // All the pieces of a dynamic go to the bar of its first: they stay together.
            let bar = glyphs.first().map_or(0, |(_, x)| bar_at(*x));
            for (piece, x) in glyphs {
                drawn.push((bar, piece.item(*x, centre + baseline, object.target)));
            }
        }
        ObjectShape::TextHairpin {
            word,
            baseline,
            dashes,
        } => {
            let bar = word.first().map_or(0, |(_, x)| bar_at(*x));
            for (piece, x) in word {
                drawn.push((bar, piece.item(*x, centre + baseline, object.target)));
            }
            // One dash item per dash, each in the bar holding its start (as an ottava line's).
            let (start, end) = *dashes;
            let mut x = start;
            // A guard against a malformed span: at most one dash per period of the row.
            let mut left = 4096_u32;
            while x < end && left > 0 {
                let length = TEXT_DASH.min(end - x);
                drawn.push((
                    bar_at(x),
                    Item::line(ItemKind::HairpinDash, x, centre, length, object.target),
                ));
                x += TEXT_DASH_PERIOD;
                left -= 1;
            }
        }
        ObjectShape::Hairpin { x, opening, circle } => {
            if let Some(cx) = circle {
                // The circle's box centred on the centre line: SMuFL's y is upwards.
                let b = Glyph::DynamicNienteForHairpin.metrics().bbox;
                let y = centre + f32::midpoint(b.sw.y, b.ne.y);
                drawn.push((
                    bar_at(*cx),
                    Item::glyph(Glyph::DynamicNienteForHairpin, *cx, y, object.target),
                ));
            }
            hairpin_lines(out, (*x, *opening), centre, object.target, drawn);
        }
    }
}

/// A hairpin's two lines from `x.0` to `x.1` (row coordinates), opening linearly from `opening.0`
/// to `opening.1`, around the centre line at `centre`: one pair of lines per bar crossed (see the
/// module docs), each line starting where the previous one's stored rise ended.
fn hairpin_lines(
    out: &[PlacedBar],
    shape: ((f32, f32), (f32, f32)),
    centre: f32,
    target: Option<NonZeroU64>,
    drawn: &mut Vec<(usize, Item)>,
) {
    let ((x0, x1), (open0, open1)) = shape;
    let length = x1 - x0;
    if length <= 0.0 {
        return;
    }
    let opening = |x: f32| open0 + (open1 - open0) * (x - x0) / length;
    // The upper and lower lines' current y, carried from bar to bar.
    let (mut upper, mut lower) = (centre - open0 / 2.0, centre + open0 / 2.0);
    for (k, bar) in out.iter().enumerate() {
        let (a, b) = (x0.max(bar.x), x1.min(bar.x + bar.width));
        if b <= a {
            continue;
        }
        // How much the opening grows over this stretch; each line takes half of it.
        let grow = (opening(b) - opening(a)) / 2.0;
        drawn.push((k, Item::hairpin_line(a, upper, b - a, -grow, target)));
        drawn.push((k, Item::hairpin_line(a, lower, b - a, grow, target)));
        upper += Item::stored_rise(-grow);
        lower += Item::stored_rise(grow);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_named_dynamic_has_one_glyph_and_letters_compose_the_rest() {
        let named = [
            DynamicMark::Level(DynamicLevel::Mf),
            DynamicMark::Sfz,
            DynamicMark::Fp,
            DynamicMark::Niente,
        ];
        for mark in &named {
            assert_eq!(glyphs_of(mark).map(|g| g.len()), Some(1), "{mark:?}");
        }
        let letters = orchestra_core_model::OtherDynamic::new("sfffz", None)
            .map(DynamicMark::Other)
            .ok();
        assert_eq!(
            letters.as_ref().and_then(glyphs_of).map(|g| g.len()),
            Some(5)
        );
        let text = orchestra_core_model::OtherDynamic::new("più f", None)
            .map(DynamicMark::Other)
            .ok();
        assert_eq!(text.as_ref().and_then(glyphs_of), None);
    }

    #[test]
    fn the_nearest_staff_is_found_by_its_middle_line() {
        let tops = [0.0, 10.0, 20.0];
        assert_eq!(nearest_staff(&tops, -5.0), 0);
        assert_eq!(nearest_staff(&tops, 6.9), 0);
        assert_eq!(nearest_staff(&tops, 7.0), 0, "halfway: the upper staff");
        assert_eq!(nearest_staff(&tops, 7.1), 1);
        assert_eq!(nearest_staff(&tops, 40.0), 2);
        assert_eq!(nearest_staff(&[], 3.0), 0);
    }

    #[test]
    fn a_staffs_band_agrees_with_the_nearest_staff() {
        let tops = [0.0, 10.0, 25.0];
        for step in -40..=160 {
            #[expect(clippy::cast_precision_loss, reason = "small integers")]
            let y = step as f32 * 0.25;
            let k = nearest_staff(&tops, y);
            assert!(Band::of(&tops, k).holds(y), "y {y} staff {k}");
            for other in (0..tops.len()).filter(|j| *j != k) {
                assert!(!Band::of(&tops, other).holds(y), "y {y} also in {other}");
            }
        }
    }

    #[test]
    fn every_dynamic_glyph_has_an_optical_centre_inside_its_box() {
        for level in [DynamicLevel::Pppppp, DynamicLevel::P, DynamicLevel::Ffffff] {
            let m = level_glyph(level).metrics();
            let c = m.anchor(Anchor::OpticalCenter).map(|p| p.x);
            assert!(
                c.is_some_and(|x| x > m.bbox.sw.x && x < m.bbox.ne.x),
                "{level:?}"
            );
        }
    }
}
