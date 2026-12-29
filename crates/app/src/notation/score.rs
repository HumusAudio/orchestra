// SPDX-License-Identifier: GPL-3.0-or-later

//! The notation view's state, shared by its widgets (ADR-0061 NV1), the zoom's steps (NV3) and the
//! geometry of the column of pages (NV5).
//!
//! # One copy of the music
//! The placed systems live in the [`PageView`] and nowhere else (ADR-0056 EG9): the widgets hold
//! an `Rc` of [`Score`] and the index of the page or system they show, and borrow the state when
//! they measure, arrange or record. The interface runs on one thread and never calls a widget
//! from inside another widget's call, so a `RefCell` is enough, and every borrow ends before the
//! function that took it returns.
//!
//! # Units
//! - The page geometry is in **millimetres** (`PageGeometry`, ADR-0056 EG12), the engraving in
//!   **staff spaces**, the interface in **logical pixels**.
//! - At 100 % one millimetre is [`PIXELS_PER_MM`] logical pixels: 96 per inch, the CSS
//!   convention for "actual size" (NV3). The system's scale factor (DPI) applies on top of it,
//!   in the renderer, as for the rest of the interface (ADR-0039 D2).
//!
//! # Lazy systems (F2.21b, ADR-0056 EG6)
//! The page view is lazy ([`PageView::new_lazy`]): opening the score engraves every cell and
//! column and breaks the lines (S1–S3), but places no system; each waits with an estimated
//! height until the view places it, because it comes into sight ([`ScoreState::place`]) or
//! because the interface is idle ([`ScoreState::place_pending`]). To know which systems are in
//! sight the view asks where each one stands in the column of pages
//! ([`ScoreState::system_span`], [`ScoreState::systems_between`]), from the same page tops and
//! inks its widgets are laid out with.
//!
//! # Cost
//! Everything here is O(1) but the building of the state ([`ScoreState::new`]: the engraving of
//! every cell and column and the breaking, ADR-0056 S1–S3, and an estimate of each system's
//! height), the following of an edit ([`ScoreState::apply`]: the engraver's and the page view's
//! incremental updates), the placing of systems, and O(log systems) to find a system's place.

use std::cell::{Ref, RefCell};

use std::num::NonZeroU64;

use orchestra_core_model::{
    BarCell, Caret, ChangeSet, Document, EventId, IdSet, NoteValue, Selected, Selection, SlurId,
    StaffId, StemDirection,
};
use orchestra_notation_layout::cell::Options;
use orchestra_notation_layout::engraver::Engraver;
use orchestra_notation_layout::hit::{hit, name_at};
use orchestra_notation_layout::item::Shape;
use orchestra_notation_layout::line::PrefixGaps;
use orchestra_notation_layout::page::{PageGeometry, PageUpdate, PageView};
use orchestra_notation_layout::text::Words;
use orchestra_text::Faces;
use orchestra_ui::{Point, Rect, Size};

use super::caret::CaretMark;

/// The zoom's steps, per cent (NV3): the steps of the common browsers, trimmed to 25–400 %.
/// Ascending; [`ACTUAL_SIZE`] is the index of 100 %.
pub const ZOOM_STEPS: [u16; 15] = [
    25, 33, 50, 67, 75, 90, 100, 110, 125, 150, 175, 200, 250, 300, 400,
];

/// The index of 100 % in [`ZOOM_STEPS`]: the page at its real size.
pub const ACTUAL_SIZE: usize = 6;

/// Logical pixels per millimetre at 100 %: 96 per inch, an inch being 25.4 mm exactly (NV3).
pub const PIXELS_PER_MM: f32 = 96.0 / 25.4;

/// The zoom's factor at step `step` of [`ZOOM_STEPS`] (1.0 at 100 %); a step past the last is
/// read as the last. O(1).
#[must_use]
pub fn zoom_factor(step: usize) -> f32 {
    let percent = ZOOM_STEPS
        .get(step)
        .or(ZOOM_STEPS.last())
        .copied()
        .unwrap_or(100);
    f32::from(percent) / 100.0
}

/// The step `steps` away from `step` (positive: larger), kept inside [`ZOOM_STEPS`]. O(1).
#[must_use]
pub(super) fn zoom_step_by(step: usize, steps: i32) -> usize {
    let last = ZOOM_STEPS.len().saturating_sub(1);
    let magnitude = usize::try_from(steps.unsigned_abs()).unwrap_or(usize::MAX);
    if steps >= 0 {
        step.saturating_add(magnitude).min(last)
    } else {
        step.saturating_sub(magnitude).min(last)
    }
}

/// `index` as an `f32`, for the geometry of the `index`-th page. Exact up to 2²⁴ (sixteen million
/// pages, far beyond any score); beyond that the nearest `f32`, which places such a page a few
/// pixels off, never a panic.
#[expect(
    clippy::cast_precision_loss,
    reason = "a page index is far below 2^24, where every integer is an exact f32"
)]
const fn index_f32(index: usize) -> f32 {
    index as f32
}

/// Where the pages stand in the column at one zoom (NV5): all the same size, one below the other,
/// centred horizontally, `gap` logical pixels between them and around them. A plain value, so the
/// column's layout and the zoom's anchor (which must find where a point of the paper goes at the
/// next zoom, before the layout runs) compute with the same formulas.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ColumnLayout {
    /// One page's size, logical pixels.
    pub(super) page: Size,
    /// The gap between the pages and around them, logical pixels (not scaled by the zoom: it
    /// belongs to the interface, not to the paper).
    pub(super) gap: f32,
    /// How many pages the column shows (at least one: an empty score shows a blank page).
    pub(super) count: usize,
}

impl ColumnLayout {
    /// The column of `count` pages (at least one) of `geometry` at zoom step `step`, `gap` apart.
    #[must_use]
    pub(super) fn new(geometry: PageGeometry, step: usize, gap: f32, count: usize) -> Self {
        let scale = PIXELS_PER_MM * zoom_factor(step);
        Self {
            page: Size::new(geometry.width * scale, geometry.height * scale),
            gap,
            count: count.max(1),
        }
    }

    /// The column's natural size: one page wide and `count` pages high, with the gaps around and
    /// between them.
    #[must_use]
    pub(super) fn size(&self) -> Size {
        let count = index_f32(self.count);
        Size::new(
            self.page.width + 2.0 * self.gap,
            count * self.page.height + (count + 1.0) * self.gap,
        )
    }

    /// The rectangle of page `index` in a column placed at `area` (at least [`Self::size`]):
    /// centred horizontally, the top left corner on whole logical pixels so the paper's edges stay
    /// crisp. Pages past `count` follow the same formula (the caller asks only for existing ones).
    #[must_use]
    pub(super) fn page_rect(&self, index: usize, area: Rect) -> Rect {
        let x = (area.x0 + (area.width() - self.page.width) / 2.0).round();
        let y = (area.y0 + self.gap + index_f32(index) * (self.page.height + self.gap)).round();
        Rect::from_origin_size(x, y, self.page.width, self.page.height)
    }

    /// The page nearest to `point` (logical pixels in the column's own coordinates, its top left
    /// at the origin, `width` wide) and the point in millimetres of that page's paper (may be
    /// outside the paper, in its gap). The inverse of [`Self::point_of`]. O(1).
    #[must_use]
    pub(super) fn paper_of(&self, point: Point, width: f32, scale: f32) -> (usize, Point) {
        let pitch = self.page.height + self.gap;
        // `floor` of the distance below the first gap, in pages; clamped to the existing pages.
        let raw = ((point.y - self.gap) / pitch).floor();
        let last = self.count.saturating_sub(1);
        let index = if raw.is_finite() && raw > 0.0 {
            // Float to integer: saturating in Rust, and clamped to the last page anyway.
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "a non-negative, finite floor, clamped to the last page below"
            )]
            let whole = raw as usize;
            whole.min(last)
        } else {
            0
        };
        let rect = self.page_rect(index, Rect::new(0.0, 0.0, width, 0.0));
        let scale = if scale > 0.0 { scale } else { 1.0 };
        (
            index,
            Point::new((point.x - rect.x0) / scale, (point.y - rect.y0) / scale),
        )
    }

    /// Where the paper's point `mm` of page `index` stands in the column's own coordinates (its
    /// top left at the origin, `width` wide) at `scale` logical pixels per millimetre. O(1).
    #[must_use]
    pub(super) fn point_of(&self, index: usize, mm: Point, width: f32, scale: f32) -> Point {
        let rect = self.page_rect(index, Rect::new(0.0, 0.0, width, 0.0));
        Point::new(rect.x0 + mm.x * scale, rect.y0 + mm.y * scale)
    }
}

/// The state of the notation view: the engraved and placed score, the zoom, the texts of its
/// accessibility node. See the module documentation.
pub struct ScoreState {
    /// The incremental engraver of the document (S1, S2).
    engraver: Engraver,
    /// The shaper of the score's words, kept between edits so each word is shaped once.
    words: Words,
    /// The breaking, the placed systems and the pages (S3, S4).
    view: PageView,
    /// The zoom's step, an index into [`ZOOM_STEPS`].
    zoom: usize,
    /// The accessibility node's name (*Score*), in the interface's language.
    label: String,
    /// The accessibility node's description (*3 pages*), in the interface's language.
    description: String,
    /// What is drawn as selected (F2.21c2a, ADR-0063 SL4), derived from the window's selection.
    highlight: Highlight,
    /// The note-input caret as it is drawn (F2.22a2a, ADR-0066 SI7), derived from the window's
    /// caret and duration; `None` while note input is off.
    caret: Option<CaretMark>,
}

/// What the view draws as selected (F2.21c2a, ADR-0063 SL4), derived from the window's
/// [`Selection`] by [`ScoreState::set_highlight`]: the raw IDs whose items take `ink-selected`, and
/// the cells a selected range tints with `selection-fill`.
///
/// # Why derived, and kept here
/// The selection names objects; the widgets draw items. An event's noteheads carry their notes'
/// IDs, not the event's (ADR-0056 EG7), so selecting an event must colour those notes too: the
/// set is the selection widened to what is drawn. Computed once per change of the selection or
/// of the document, so a system's recording tests each item with one hash lookup and reads no
/// document (the widgets have none).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Highlight {
    /// The raw IDs drawn in `ink-selected`.
    ids: IdSet<u64>,
    /// A selected range, if the selection is one.
    range: Option<RangeCells>,
    /// How many objects are selected (the selection's own count, not the widened set's): for the
    /// accessibility description.
    objects: usize,
    /// Whether the selection names notes (F2.22a2b, precision K1): then ↑ and ↓ move them, and
    /// the score's widget takes those keys instead of letting the scroll area scroll.
    pitched: bool,
}

/// A selected range as the view draws it: inclusive spans of the staves (indices into the
/// engraver's staves, the rows' order) and of the bars (indices into the document's bars).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct RangeCells {
    /// The first and last staff, top to bottom.
    pub(super) staves: (usize, usize),
    /// The first and last bar, in score order.
    pub(super) bars: (usize, usize),
}

impl Highlight {
    /// Whether nothing is drawn as selected. O(1).
    #[must_use]
    pub(super) fn is_empty(&self) -> bool {
        self.ids.is_empty() && self.range.is_none()
    }

    /// Whether `target` (an item's model ID) is drawn as selected. O(1) average.
    #[must_use]
    pub(super) fn contains(&self, target: Option<NonZeroU64>) -> bool {
        target.is_some_and(|id| self.ids.contains(&id.get()))
    }

    /// The selected range's cells, if any.
    #[must_use]
    pub(super) const fn range(&self) -> Option<RangeCells> {
        self.range
    }

    /// How many objects are selected.
    #[must_use]
    pub(super) const fn objects(&self) -> usize {
        self.objects
    }

    /// Whether the selection names notes (↑ and ↓ move them). O(1).
    #[must_use]
    pub(super) const fn pitched(&self) -> bool {
        self.pitched
    }
}

/// What a click on a system found (F2.21c2a, ADR-0063 SL1): the object under the pointer, if any,
/// and the bar on the staff under it. Built by [`ScoreState::click`]; the window turns it into a
/// change of its selection (it has the document to tell what the object is).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreHit {
    /// The object hit, unless the click is on a bar's empty part (or its barline, which stands for
    /// the bar).
    pub object: Option<NonZeroU64>,
    /// The bar on the staff under the pointer.
    pub cell: BarCell,
}

impl std::fmt::Debug for ScoreState {
    /// The page view's systems would print the whole score: only the counts and the zoom.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScoreState")
            .field("systems", &self.view.systems().len())
            .field("pages", &self.view.pages().len())
            .field("zoom", &self.zoom)
            .finish_non_exhaustive()
    }
}

impl ScoreState {
    /// The whole of `doc` engraved and broken into systems on pages of `geometry`, no system
    /// placed yet (F2.21b, EG6: the view places those it shows), at 100 % (NV7: a project always
    /// opens at actual size). The texts are empty until [`Score::set_texts`].
    ///
    /// # Cost
    /// The engraving of every cell and column, the breaking, and an estimate of every system's
    /// height (ADR-0056 S1–S3; measured in F2.21b on the heavy reference score: 217 million
    /// instructions for the lazy page view against 566 million to place every system).
    #[must_use]
    pub(super) fn new(doc: &Document, faces: &Faces, geometry: PageGeometry) -> Self {
        let engraver = Engraver::new(doc, Options::default());
        let mut words = Words::new(faces);
        let view = PageView::new_lazy(doc, &engraver, &mut words, geometry, PrefixGaps::default());
        Self {
            engraver,
            words,
            view,
            zoom: ACTUAL_SIZE,
            label: String::new(),
            description: String::new(),
            highlight: Highlight::default(),
            caret: None,
        }
    }

    /// Follows one edit of the document (ADR-0056 EG5): the engraver first, then the page view,
    /// which leaves the systems the edit touched waiting (EG6: the notation view then places
    /// those in sight). O(what the edit touched), plus O(systems) to stack the pages.
    pub(super) fn apply(&mut self, doc: &Document, change: &ChangeSet) -> PageUpdate {
        let update = self.engraver.apply(doc, change);
        self.view
            .apply(doc, &self.engraver, &mut self.words, change, &update)
    }

    /// Places the waiting systems among `indices` ([`PageView::place`]); answers those placed.
    /// One `place_row` per system placed, O(systems) to stack the pages again.
    pub(super) fn place(&mut self, doc: &Document, indices: std::ops::Range<usize>) -> Vec<usize> {
        self.view
            .place(doc, &self.engraver, &mut self.words, indices)
    }

    /// Places waiting systems near system `near` until `budget` cells are placed
    /// ([`PageView::place_pending`]); answers those placed.
    pub(super) fn place_pending(
        &mut self,
        doc: &Document,
        near: usize,
        budget: usize,
    ) -> Vec<usize> {
        self.view
            .place_pending(doc, &self.engraver, &mut self.words, near, budget)
    }

    /// Where system `index` stands in the column of pages laid out with a gap of `gap` pixels:
    /// the y of its highest and lowest ink, logical pixels from the column's top (the column's
    /// own coordinates, those of the scroll area's content). The same arithmetic as the system
    /// widget's rectangle (`widgets::system_rect`), on the page given by the page view. `None` for
    /// an index past the last system.
    ///
    /// # Cost
    /// O(log pages): the page is found by a binary search (the pages hold consecutive runs).
    #[must_use]
    pub fn system_span(&self, index: usize, gap: f32) -> Option<(f32, f32)> {
        let pages = self.view.pages();
        let page = pages.partition_point(|p| p.systems.end <= index);
        let placed = pages.get(page)?;
        let k = index.checked_sub(placed.systems.start)?;
        let top = *placed.tops.get(k)?;
        let system = self.view.systems().get(index)?;
        let paper = self
            .column(gap)
            .page_rect(page, Rect::new(0.0, 0.0, 0.0, 0.0));
        let mm = self.pixels_per_mm();
        let space = self.pixels_per_space();
        let line = paper.y0 + self.view.geometry().margins.top * mm + top * space;
        Some((line + system.ink.0 * space, line + system.ink.1 * space))
    }

    /// The systems whose ink meets the band `top..bottom` of the column (logical pixels, the
    /// column's coordinates, see [`Self::system_span`]), as a range of indices; empty (at the
    /// place the band would be) when none does.
    ///
    /// # Cost
    /// O(log systems × log pages): two binary searches, the systems standing in order down the
    /// column (each page below the one before, each system below the one before on its page).
    #[must_use]
    pub fn systems_between(&self, top: f32, bottom: f32, gap: f32) -> std::ops::Range<usize> {
        let count = self.view.systems().len();
        // The first system whose lowest ink reaches the band, and the first one wholly below it.
        let first = partition(count, |k| {
            self.system_span(k, gap).is_some_and(|(_, low)| low < top)
        });
        let end = partition(count, |k| {
            self.system_span(k, gap)
                .is_some_and(|(high, _)| high <= bottom)
        });
        first..end.max(first)
    }

    /// The page view: the placed systems and the pages.
    #[must_use]
    pub const fn view(&self) -> &PageView {
        &self.view
    }

    /// What is drawn as selected (F2.21c2a).
    #[must_use]
    pub(super) const fn highlight(&self) -> &Highlight {
        &self.highlight
    }

    /// Whether the items carrying `id` are drawn in `ink-selected` (F2.21c2a): for the tests and
    /// the screenshots, which cannot read colours from the display list by object. O(1) average.
    #[must_use]
    pub fn is_highlighted(&self, id: NonZeroU64) -> bool {
        self.highlight.contains(Some(id))
    }

    /// Derives what is drawn as selected from `selection` (see [`Highlight`]); answers whether it
    /// changed. A note or an event the document no longer has adds nothing (the window prunes its
    /// selection after every edit anyway); a range on a staff the engraver does not show (never,
    /// both follow the same document) is not drawn.
    ///
    /// # Cost
    /// O(selected objects × notes per chord) hash insertions, plus O(staves) to find a range's
    /// two staves; nothing for an empty selection.
    pub(super) fn set_highlight(&mut self, doc: &Document, selection: &Selection) -> bool {
        let mut fresh = Highlight {
            objects: selection.objects().len(),
            // Stops at the first note: O(1) for a note or a chord, a range's scan otherwise.
            pitched: selection.has_notes(doc),
            ..Highlight::default()
        };
        for object in selection.objects() {
            let _ = fresh.ids.insert(object.raw().get());
            // An event is drawn through its own items (stem, flag, rest, marks) and its
            // noteheads, which carry their notes' IDs: the notes are drawn as selected too.
            if let Selected::Event(id) = *object
                && let Some(chord) = doc.event(id).and_then(|e| e.event().chord())
            {
                fresh.ids.extend(chord.notes().map(|note| note.id().get()));
            }
        }
        if let Some(range) = selection.range() {
            let staves = self.engraver.staves();
            let staff = |cell: BarCell| staves.iter().position(|s| *s == cell.staff);
            let bar = |cell: BarCell| {
                doc.bars()
                    .index_of(cell.bar)
                    .and_then(|index| usize::try_from(index.get()).ok())
            };
            if let (Some(s0), Some(s1), Some(b0), Some(b1)) = (
                staff(range.anchor),
                staff(range.focus),
                bar(range.anchor),
                bar(range.focus),
            ) {
                fresh.range = Some(RangeCells {
                    staves: (s0.min(s1), s0.max(s1)),
                    bars: (b0.min(b1), b0.max(b1)),
                });
            }
        }
        let changed = fresh != self.highlight;
        self.highlight = fresh;
        changed
    }

    /// The bar (its index in the bar order) the note-input caret is drawn in, `None` while note
    /// input is off (F2.22a2a): for the tests and the screenshots. O(1).
    #[must_use]
    pub fn caret_bar(&self) -> Option<usize> {
        self.caret.as_ref().map(|mark| mark.bar)
    }

    /// The note-input caret as it is drawn, if note input is on (F2.22a2a). O(1).
    #[must_use]
    pub(super) const fn caret(&self) -> Option<&CaretMark> {
        self.caret.as_ref()
    }

    /// Derives the drawn caret from the window's `caret`, the duration `value` of the next entry
    /// and the number of the `voice` it goes into (`None`: note input is off), and answers
    /// whether it changed, and the bars it was and is in (to record their systems again).
    ///
    /// # Cost
    /// [`CaretMark::new`]: O(log m + events of the caret's bar + notes of its event).
    pub(super) fn set_caret(
        &mut self,
        doc: &Document,
        caret: Option<&Caret>,
        value: NoteValue,
        voice: u8,
        slur: bool,
    ) -> Option<[Option<usize>; 2]> {
        let fresh =
            caret.and_then(|c| CaretMark::new(doc, self.engraver.staves(), c, value, voice, slur));
        if fresh == self.caret {
            return None;
        }
        let bars = [
            self.caret.as_ref().map(|m| m.bar),
            fresh.as_ref().map(|m| m.bar),
        ];
        self.caret = fresh;
        Some(bars)
    }

    /// Whether the view shows the score at concert pitch (the engraver's option): the screen
    /// reader then reads the pitches untransposed, as they are drawn (F2.21c2b2a, ADR-0065 RD6).
    /// O(1).
    #[must_use]
    pub(super) const fn concert_pitch(&self) -> bool {
        self.engraver.options().concert_pitch
    }

    /// The stem direction drawn for each chord of `events` (F2.22c2b, ADR-0066 M10): the
    /// engraver's answer ([`Engraver::drawn_stems`](orchestra_notation_layout::engraver::Engraver::drawn_stems)),
    /// with the view's options, so it is the direction on screen. Rests and unknown events are
    /// left out. O(events + the cells they stand in).
    #[must_use]
    pub(super) fn drawn_stems(
        &self,
        doc: &Document,
        events: &[EventId],
    ) -> Vec<(EventId, StemDirection)> {
        self.engraver.drawn_stems(doc, events)
    }

    /// The side `slur` is drawn on, `true` above the notes (F2.22f2, ADR-0066 precision AB9): read from
    /// its curve in the first placed system that shows it, so an automatic slur answers what is on
    /// screen, whatever rule placed it. `None` when no placed system shows it. A slur over a system
    /// break may be drawn on both sides, one a system; its beginning counts.
    ///
    /// O(items of the placed systems up to it): asked only when the user flips a slur.
    #[must_use]
    pub(super) fn slur_above(&self, slur: SlurId) -> Option<bool> {
        let rows = self.view.systems().iter().filter_map(|s| s.row.as_ref());
        rows.flat_map(|row| &row.bars)
            .flat_map(|bar| bar.staves.iter().flatten())
            .filter(|item| item.target().is_some_and(|id| id.get() == slur.get()))
            .find_map(|item| match item.shape() {
                Shape::Slur { above, .. } => Some(above),
                _ => None,
            })
    }

    /// What the point `at` of system `index` touches (F2.21c2a, ADR-0063 SL1): `at` in staff
    /// spaces from the system's start (the left margin) and its first staff's top line,
    /// `tolerance` in staff spaces. `None` for a waiting system (never clicked: it is out of
    /// sight), a system without bars or staves, or a staff or bar the engraver cannot name.
    ///
    /// A barline's items carry the ID of the bar they end (`line::bar_target`): a click on one is
    /// a click on that bar, not on an object.
    ///
    /// # Cost
    /// [`hit`]'s: O(items of the system).
    #[must_use]
    pub fn click(&self, index: usize, at: Point, tolerance: f32) -> Option<ScoreHit> {
        let system = self.view.systems().get(index)?;
        let row = system.row.as_ref()?;
        let found = hit(row, at.x, at.y, tolerance)?;
        let cell = BarCell {
            staff: *self.engraver.staves().get(found.staff)?,
            bar: row.bars.get(found.bar)?.bar,
        };
        // Any bar of the system: a barline at the end of a bar may be hit from the next one.
        let object = found
            .target
            .filter(|id| !row.bars.iter().any(|b| b.bar.get() == id.get()));
        Some(ScoreHit { object, cell })
    }

    /// The instrument whose name the point `at` of system `index` touches (F2.22e3b, ADR-0068 AC8),
    /// as its first staff; `None` away from every name. The coordinates are [`Self::click`]'s.
    /// O(items of the system's first bar).
    #[must_use]
    pub fn name_at(&self, index: usize, at: Point, tolerance: f32) -> Option<StaffId> {
        let row = self.view.systems().get(index)?.row.as_ref()?;
        let staff = name_at(row, at.x, at.y, tolerance)?;
        self.engraver.staves().get(staff).copied()
    }

    /// The zoom's step, an index into [`ZOOM_STEPS`].
    #[must_use]
    pub const fn zoom(&self) -> usize {
        self.zoom
    }

    /// Logical pixels per millimetre of paper at the current zoom.
    #[must_use]
    pub fn pixels_per_mm(&self) -> f32 {
        PIXELS_PER_MM * zoom_factor(self.zoom)
    }

    /// Logical pixels per staff space at the current zoom: the size `ui::record_items` draws at.
    #[must_use]
    pub fn pixels_per_space(&self) -> f32 {
        self.view.geometry().space() * self.pixels_per_mm()
    }

    /// How many pages the column shows: the page view's, at least one (an empty score shows a
    /// blank page, NV1's consequences).
    #[must_use]
    pub fn shown_pages(&self) -> usize {
        self.view.pages().len().max(1)
    }

    /// The column's layout at the current zoom with `gap`.
    #[must_use]
    pub(super) fn column(&self, gap: f32) -> ColumnLayout {
        ColumnLayout::new(self.view.geometry(), self.zoom, gap, self.shown_pages())
    }
}

/// The first index in `0..count` for which `before` is false, `before` being true for a prefix of
/// the indices and false after it (the slice method `partition_point`, over indices). O(log
/// count) calls of `before`.
fn partition(count: usize, before: impl Fn(usize) -> bool) -> usize {
    let (mut low, mut high) = (0, count);
    while low < high {
        let middle = low + (high - low) / 2;
        if before(middle) {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low
}

/// What the notation view's widgets share: the faces they draw with and the state (see the module
/// documentation).
#[derive(Debug)]
pub(super) struct Score {
    /// The bundled faces: Bravura and the score's text face, for `ui::record_items`.
    faces: Faces,
    /// The state, replaced whole when the window's document is replaced.
    state: RefCell<ScoreState>,
    /// What the screen reader is told about the selection (F2.21c2b2a, ADR-0065): the name of
    /// the [`super::widgets::ScoreReader`]'s live node, `None` when it says nothing.
    reading: RefCell<Reading>,
}

/// The reader's text and the one waiting for the next update (F2.21c2b2a, ADR-0065 RD1).
///
/// # Why a text can wait
/// Screen readers announce a live node when its name **changes**. To say the same sentence again
/// (Tab back into the score, a selection that comes back to the same note) the node is first sent
/// with no name, and the sentence follows in the next update: the window wakes itself up at once
/// to send it ([`super::NotationView::reading_waiting`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Reading {
    /// The node's name now.
    pub(super) now: Option<String>,
    /// The name it takes at the next update, after an update without one.
    pub(super) next: Option<String>,
}

impl Score {
    /// The shared state of `doc`'s view (see [`ScoreState::new`]).
    #[must_use]
    pub(super) fn new(doc: &Document, faces: Faces, geometry: PageGeometry) -> Self {
        let state = ScoreState::new(doc, &faces, geometry);
        Self {
            faces,
            state: RefCell::new(state),
            reading: RefCell::new(Reading::default()),
        }
    }

    /// The reader's text and the one waiting, borrowed to read or change (F2.21c2b2a); `None`
    /// only while it is borrowed, which the single-threaded interface never does twice.
    pub(super) fn reading(&self) -> Option<std::cell::RefMut<'_, Reading>> {
        self.reading.try_borrow_mut().ok()
    }

    /// The reader's text now, cloned for its accessibility node (F2.21c2b2a).
    #[must_use]
    pub(super) fn reading_now(&self) -> Option<String> {
        self.reading
            .try_borrow()
            .ok()
            .and_then(|reading| reading.now.clone())
    }

    /// The faces the music is drawn with.
    #[must_use]
    pub(super) const fn faces(&self) -> &Faces {
        &self.faces
    }

    /// The state, borrowed to read. `None` only if it is being changed at this moment, which the
    /// single-threaded interface never does while a widget reads (see the module documentation);
    /// a widget then draws nothing rather than panic.
    #[must_use]
    pub(super) fn read(&self) -> Option<Ref<'_, ScoreState>> {
        self.state.try_borrow().ok()
    }

    /// Runs `change` on the state, borrowed to change it; `None` (nothing done) only if it is
    /// borrowed at this moment, which never happens (see [`Score::read`]).
    pub(super) fn change<T>(&self, change: impl FnOnce(&mut ScoreState) -> T) -> Option<T> {
        self.state
            .try_borrow_mut()
            .ok()
            .map(|mut state| change(&mut state))
    }

    /// Replaces the whole state by `doc`'s (a new, opened or recovered project, NV1), keeping the
    /// texts (the language did not change), at 100 % (NV7).
    pub(super) fn replace(&self, doc: &Document, geometry: PageGeometry) {
        let fresh = ScoreState::new(doc, &self.faces, geometry);
        self.change(|state| {
            let label = std::mem::take(&mut state.label);
            let description = std::mem::take(&mut state.description);
            *state = ScoreState {
                label,
                description,
                ..fresh
            };
        });
    }

    /// Sets the zoom's step (clamped to [`ZOOM_STEPS`]).
    pub(super) fn set_zoom(&self, step: usize) {
        self.change(|state| state.zoom = step.min(ZOOM_STEPS.len().saturating_sub(1)));
    }

    /// Sets the accessibility node's name and description (NV6).
    pub(super) fn set_texts(&self, label: String, description: String) {
        self.change(|state| {
            state.label = label;
            state.description = description;
        });
    }

    /// The accessibility node's name and description, cloned.
    #[must_use]
    pub(super) fn texts(&self) -> (String, String) {
        self.read()
            .map(|state| (state.label.clone(), state.description.clone()))
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::{ACTUAL_SIZE, ColumnLayout, PIXELS_PER_MM, ZOOM_STEPS, zoom_factor, zoom_step_by};
    use orchestra_notation_layout::page::PageGeometry;
    use orchestra_ui::Point;

    #[test]
    fn zoom_steps_stay_inside_the_range() {
        assert_eq!(zoom_step_by(ACTUAL_SIZE, 1), ACTUAL_SIZE + 1);
        assert_eq!(zoom_step_by(ACTUAL_SIZE, -1), ACTUAL_SIZE - 1);
        assert_eq!(zoom_step_by(0, -5), 0);
        assert_eq!(zoom_step_by(ZOOM_STEPS.len() - 1, 5), ZOOM_STEPS.len() - 1);
        assert_eq!(zoom_step_by(0, i32::MAX), ZOOM_STEPS.len() - 1);
        assert_eq!(zoom_step_by(ZOOM_STEPS.len() - 1, i32::MIN), 0);
        assert!((zoom_factor(ACTUAL_SIZE) - 1.0).abs() < f32::EPSILON);
        assert!((zoom_factor(usize::MAX) - 4.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_paper_point_goes_back_to_where_it_was() {
        let layout = ColumnLayout::new(PageGeometry::default(), 9, 16.0, 5);
        let scale = PIXELS_PER_MM * zoom_factor(9);
        let width = layout.size().width + 300.0;
        for (page, mm) in [
            (0, Point::new(10.0, 20.0)),
            (3, Point::new(105.0, 148.5)),
            (4, Point::new(200.0, 290.0)),
        ] {
            let point = layout.point_of(page, mm, width, scale);
            let (back, paper) = layout.paper_of(point, width, scale);
            assert_eq!(back, page);
            assert!((paper.x - mm.x).abs() < 1e-3 && (paper.y - mm.y).abs() < 1e-3);
        }
        // Above the first page and below the last: clamped to them.
        assert_eq!(layout.paper_of(Point::new(0.0, -50.0), width, scale).0, 0);
        assert_eq!(layout.paper_of(Point::new(0.0, 1e9), width, scale).0, 4);
    }
}
