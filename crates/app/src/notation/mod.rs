// SPDX-License-Identifier: GPL-3.0-or-later

//! # The notation view (F2.21a1 the area, F2.21a2 the view; ADR-0061)
//!
//! The part of the main window under the menu bar where the open project's score is shown on
//! pages. The widgets (ADR-0061 NV1):
//!
//! ```text
//! ScoreArea                       the area under the menu bar (F2.21a1): `surface-sunken`; the
//! │                               notation view's context of shortcuts (F2.21c2b1)
//! ├─ ScrollArea (both)            scrolling (NV5); draws the column's focus ring (F2.21c2b1)
//! │  └─ PageColumn                the pages, stacked and centred; the Document node (NV6); takes
//! │     │                         the focus and the score's fixed keys (F2.21c2b1, ADR-0064)
//! │     ├─ PageWidget             one sheet of paper (NV2)
//! │     │  ├─ SystemWidget        one placed system: one display-list segment (ADR-0056 EG7)
//! │     │  └─ …
//! │     └─ …
//! ├─ ScoreReader                  no size; the live node the screen reader hears (F2.21c2b2a)
//! └─ NoticePanel                  only while the score has no instruments: what to do, and the
//!                                 button that does it, over the middle of the view (F2.22e2)
//! ```
//!
//! # What the screen reader hears (F2.21c2b2a, ADR-0065)
//! Each time the selection changes, [`NotationView::show_selection`] builds the sentence of
//! [`reading`] ("C♯4, quarter note, measure 3, beat 2, Violin I") and gives it to the
//! [`widgets::ScoreReader`], a polite live node: screen readers say it after what they are saying.
//! When the sentence is the one the node already has (said again on Tab), the node is first sent
//! without a name and the sentence follows in the next update ([`NotationView::reading_waiting`]).
//!
//! [`NotationView`] owns the shared state ([`score::Score`]) and the widgets' IDs, and is what the
//! main window calls: it **builds** the view from a document (a new, opened or recovered project:
//! the state is replaced and the page widgets are made again), **follows an edit** through the
//! engraver and the page view (only the systems placed again are recorded again), and **zooms**
//! (NV3, NV4) keeping a point of the paper still.
//!
//! # The zoom's anchor
//! A zoom changes the size of every page, so the scroll offset must change too, or the music under
//! the pointer would slide away. Before the zoom, the point under the anchor (the pointer for
//! Primary+wheel, the viewport's centre for the menu's commands) is turned into a page and a
//! point of its paper in millimetres; after it, that paper point is turned back into the column's
//! coordinates at the new size, and the offset is chosen so it lands under the anchor again.
//! Both directions use the same [`score::ColumnLayout`] the column lays itself out with, so the
//! anchor holds to the pixel (the scroll area then clamps the offset to the content's limits:
//! near an edge the point may move).
//!
//! # Systems placed when they come into sight (F2.21b, ADR-0056 EG6)
//! The page view is lazy (owner's choices L1–L5 of F2.21b): building the view places no system,
//! and an edit leaves the systems it touched waiting. Every system waits with an estimated
//! height, so the pages are stacked from the start. After every batch of input, layout, edit or
//! wake-up the main window calls [`NotationView::follow`], which places at once the waiting
//! systems **in sight and within a margin** around it ([`MARGIN_VIEWPORTS`] viewport heights
//! above and below, and at least one system on each side, L3), so a frame never shows a waiting
//! system; while some still wait, the window wakes itself up at once and
//! [`NotationView::work`] places a few more, the nearest to the view first, up to
//! [`IDLE_BUDGET`] cells a call (L4), until none waits. An input event always comes before the
//! next such call, so the work never holds the user up for more than one call.
//!
//! # What the user looks at stays still (L2)
//! A placed system's real height replaces its estimate, so the systems below it move, and may go
//! to another page. Before placing, the view notes the first system in sight and where it
//! stands; after, it scrolls by exactly as much as that system moved, so what is in sight stays
//! where it was (only what is below the first system in sight may move, by its own change of
//! height).
//!
//! # Cost
//! Building: the engraving of every cell and column, the breaking, an estimate of every
//! system's height, one widget per page and per system, then the systems in sight placed. An edit: the incremental engraving, then O(pages) to ask
//! the pages to be laid out again and O(systems placed again) to record them. A zoom or a scroll
//! step: every page and system arranged again, and the systems in view recorded again (those out
//! of view record an empty segment, ADR-0045 WF1); measured by the benchmark `notation_view`.

mod caret;
mod notice;
pub(crate) mod reading;
mod score;
mod widgets;

use std::ops::Range;
use std::rc::Rc;

use orchestra_core_model::{
    Caret, ChangeSet, Document, EventId, NoteValue, Selection, SlurId, StemDirection,
};
use orchestra_i18n::{FluentArgs, Localizer};
use orchestra_notation_layout::page::PageGeometry;
use orchestra_text::Faces;
use orchestra_ui::{
    ButtonState, ColorToken, Constraints, Context, DisplayList, EventCx, Handled, Key, LayoutCx,
    LayoutProps, Length, Modifiers, NamedKey, Point, RecordCx, Recorder, Rect, ScrollArea, Size,
    Ui, Widget, WidgetEvent, WidgetId,
};

use notice::Notice;
pub use score::{ACTUAL_SIZE, PIXELS_PER_MM, ScoreHit, ScoreState, ZOOM_STEPS, zoom_factor};
use score::{Score, zoom_step_by};
use widgets::{PageColumn, PageWidget, ScoreReader, SystemWidget};

use crate::WindowMessage;

/// How far beyond the viewport the view places the waiting systems at once, in viewport heights
/// above and below it (F2.21b, L3): one, so a scroll of up to a whole screen finds its systems
/// already placed; at least one system on each side is placed too, whatever its height.
pub(crate) const MARGIN_VIEWPORTS: f32 = 1.0;

/// The work of one idle call ([`NotationView::work`], F2.21b L4), in cells (bars times staves):
/// placing a cell of the reference scores costs about 19 000 instructions (566 million for the
/// 30 000 cells of the heavy score), so 300 cells are about 6 million instructions, about 4 ms on
/// the reference laptop (ADR-0007), a quarter of a frame at 60 fps. At least one system is placed
/// per call, whatever its size.
pub(crate) const IDLE_BUDGET: usize = 300;

/// A zoom asked by the user (NV4): a number of steps (positive: larger) and the point to keep
/// still, logical pixels of the window (`None`: the viewport's centre).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZoomRequest {
    /// Steps of [`ZOOM_STEPS`]: +1 for *Zoom in*, −1 for *Zoom out*, one per notch of the wheel.
    pub steps: i32,
    /// The point to keep still: the pointer's for Primary+wheel, `None` for the menu's commands.
    pub anchor: Option<Point>,
}

/// A click on the music, or on nothing (F2.21c2a, ADR-0063 SL1–SL2): what the widgets tell the
/// window, which changes its selection with the document in hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScoreClick {
    /// What the click hit: an object and the bar on the staff under the pointer; `None` for a click
    /// away from every system (the paper's margins, the backdrop) and for Escape.
    pub hit: Option<ScoreHit>,
    /// The primary modifier was held (Ctrl, ⌘ on macOS): the object is added or removed.
    pub toggle: bool,
    /// Shift was held: a range is extended to the bar clicked.
    pub extend: bool,
}

/// The place of the screen reader's live node among the score area's children: after the scroll
/// area, before the notice an empty score shows.
const READER_CHILD: usize = 1;

/// The score area: the place of the view under the menu bar (F2.21a1). It fills the space it is
/// given with the document area's colour (`surface-sunken`, ADR-0037 T3), the backdrop around the
/// pages, and places its one child, the view's scroll area, over all of it.
///
/// # Why a widget of its own
/// The main window keeps its ID ([`crate::MainWindow::score_area`]) so the tests and the
/// screenshots can find the area, and the view inside it is built and rebuilt without touching
/// the window's frame. Not focusable and without an accessibility node of its own: the scroll
/// area and the column inside it have theirs (NV6). It takes the view's Escape, which leaves note
/// input or clears the selection (F2.21c2a, F2.22a2a), and it opens the notation view's
/// **context** of shortcuts (ADR-0048 AM3, F2.21c2b1): while the focus is in the score,
/// Primary+← and the other actions of `crate::actions` with the context `notation` are looked up
/// before the global ones.
#[derive(Debug, Default)]
pub(crate) struct ScoreArea {
    /// The notation view's context in the window's registry; `None` for a window without
    /// actions (their tables were wrong: never in a released program).
    context: Option<Context>,
}

impl ScoreArea {
    /// An area opening `context`.
    pub(crate) const fn new(context: Option<Context>) -> Self {
        Self { context }
    }
}

impl Widget<WindowMessage> for ScoreArea {
    fn context(&self) -> Option<Context> {
        self.context
    }

    fn measure(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, constraints: Constraints) -> Size {
        // The first child, the scroll area, fills the area: it gets every pixel the area gets.
        // The area itself asks for nothing (its layout props fill both directions, so the
        // window's column gives it every pixel under the bar anyway; asking for an infinite size
        // would break a parent that measures without a bound).
        // Without a bound in a direction (a parent measuring the natural size) the child is
        // measured in `arrange` only, at the area's real size. The others (the screen reader's
        // live node, F2.21c2b2a) take no space here; the notice of an empty score (F2.22e2) is
        // measured in `arrange` too, where the area's size is known.
        if constraints.max.width.is_finite() && constraints.max.height.is_finite() {
            let _ = cx.measure_child(0, Constraints::tight(constraints.max));
        }
        for index in 1..cx.child_count() {
            let _ = cx.measure_child(index, Constraints::tight(Size::ZERO));
        }
        constraints.constrain(Size::new(0.0, 0.0))
    }

    fn arrange(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, rect: Rect) {
        // The scroll area measured for the largest size; when the area is smaller than that (the
        // window's column measures without a bound in some passes) it is measured again here at
        // the area's real size, then placed over the whole area.
        let size = Size::new(rect.width().max(0.0), rect.height().max(0.0));
        if cx.child_count() > 0 {
            let _ = cx.measure_child(0, Constraints::tight(size));
            cx.place_child(0, rect);
        }
        // The reader in an empty rectangle at the area's corner: nothing to draw, nothing to hit,
        // and no bounds in its accessibility node.
        if cx.child_count() > READER_CHILD {
            let corner = Rect::new(rect.x0, rect.y0, rect.x0, rect.y0);
            cx.place_child(READER_CHILD, corner);
        }
        // The notice of an empty score over the middle of the view, on whole logical pixels as
        // the dialogs, never larger than the area.
        for index in READER_CHILD + 1..cx.child_count() {
            let wanted = cx.measure_child(index, Constraints::loose(size));
            let x = (rect.x0 + (size.width - wanted.width).max(0.0) / 2.0).round();
            let y = (rect.y0 + (size.height - wanted.height).max(0.0) / 2.0).round();
            cx.place_child(index, Rect::new(x, y, x + wanted.width, y + wanted.height));
        }
    }

    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        // One filled rectangle: O(1), recorded again only when the window's size changes.
        recorder.fill_rect(cx.rect, ColorToken::SurfaceSunken);
    }

    fn event(&mut self, cx: &mut EventCx<'_, WindowMessage>, event: &WidgetEvent<'_>) -> Handled {
        // Escape leaves note input, or clears the selection (F2.21c2a, ADR-0063 SL2; F2.22a2a,
        // choice J3). Keys go to the focused widget and
        // bubble (ADR-0045 WB7): the column of pages is the view's focusable widget (F2.21c2b1),
        // it and the scroll area ignore Escape, and the area is their ancestor, so the view's
        // Escape arrives here. Dialogs and
        // menus are layers of their own and take their Escape before it could come here. An
        // Escape with a modifier is left alone (it may be someone's shortcut).
        if let WidgetEvent::Key {
            key: Key::Named(NamedKey::Escape),
            state: ButtonState::Pressed,
            modifiers,
            ..
        } = *event
            && modifiers == Modifiers::default()
        {
            // The window decides: out of note input, or the selection cleared (F2.22a2a, J3).
            cx.emit(WindowMessage::ScoreEscape);
            return Handled::Yes;
        }
        Handled::No
    }
}

/// The notation view of the main window (see the module documentation).
#[derive(Debug)]
pub struct NotationView {
    /// The state its widgets share.
    score: Rc<Score>,
    /// The page geometry of every project (NV9: the default, A4 portrait).
    geometry: PageGeometry,
    /// The scroll area, the score area's child.
    scroll: WidgetId,
    /// The column of pages, the scroll area's child.
    column: WidgetId,
    /// The screen reader's live node, the score area's second child (F2.21c2b2a, ADR-0065).
    reader: WidgetId,
    /// The page widgets, in order.
    pages: Vec<WidgetId>,
    /// The system widgets, in the page view's order.
    systems: Vec<WidgetId>,
    /// Each page's systems when the page widgets were made: an edit that keeps them keeps the
    /// widgets too.
    runs: Vec<Range<usize>>,
    /// The score area, where the notice of an empty score goes (F2.22e2).
    area: WidgetId,
    /// That notice, while the score has no instruments (F2.22e2).
    notice: Option<Notice>,
}

impl NotationView {
    /// Builds the view of `doc` inside `area` (the score area, empty): the scroll area, the
    /// column, the pages and their systems, none placed yet (F2.21b: the first layout places
    /// those in sight, [`Self::follow`]). `None` only if `area` is not a widget of `ui`.
    pub fn new(
        ui: &mut Ui<WindowMessage>,
        area: WidgetId,
        doc: &Document,
        faces: Faces,
    ) -> Option<Self> {
        let geometry = PageGeometry::default();
        let score = Rc::new(Score::new(doc, faces, geometry));
        let fill = LayoutProps::default()
            .width(Length::Fill(1.0))
            .height(Length::Fill(1.0));
        // Not focusable itself (F2.21c2b1): the column inside takes the focus, so the score's
        // fixed keys reach it before the area scrolls; the area draws the column's ring.
        let scroll = ui
            .add(area, ScrollArea::both().ring_for_content(), fill)
            .ok()?;
        // `Fill` in both directions: at least the viewport, so Primary+wheel over the backdrop
        // beside the pages still reaches the column, and the pages are centred in the viewport.
        let column = ui
            .add(scroll, PageColumn::new(Rc::clone(&score)), fill)
            .ok()?;
        // After the scroll area, so it is the area's second child: the area gives it no space.
        let reader = ui
            .add(
                area,
                ScoreReader::new(Rc::clone(&score)),
                LayoutProps::default(),
            )
            .ok()?;
        let mut view = Self {
            score,
            geometry,
            scroll,
            column,
            reader,
            pages: Vec::new(),
            systems: Vec::new(),
            runs: Vec::new(),
            area,
            notice: None,
        };
        view.add_pages(ui);
        Some(view)
    }

    /// The scroll area (tests, screenshots).
    #[must_use]
    pub const fn scroll_area(&self) -> WidgetId {
        self.scroll
    }

    /// The column of pages, the view's accessibility node (tests).
    #[must_use]
    pub const fn column(&self) -> WidgetId {
        self.column
    }

    /// The screen reader's live node (tests).
    #[must_use]
    pub const fn reader(&self) -> WidgetId {
        self.reader
    }

    /// What the reader says now (tests): the name of its live node, `None` when it says nothing.
    #[must_use]
    pub fn reading(&self) -> Option<String> {
        self.score.reading_now()
    }

    /// The page widgets, in order (tests).
    #[must_use]
    pub fn pages(&self) -> &[WidgetId] {
        &self.pages
    }

    /// The system widgets, in order (tests).
    #[must_use]
    pub fn systems(&self) -> &[WidgetId] {
        &self.systems
    }

    /// The zoom's step, an index into [`ZOOM_STEPS`].
    #[must_use]
    pub fn zoom(&self) -> usize {
        self.score.read().map_or(ACTUAL_SIZE, |state| state.zoom())
    }

    /// The zoom in per cent (100 at actual size).
    #[must_use]
    pub fn zoom_percent(&self) -> u16 {
        ZOOM_STEPS.get(self.zoom()).copied().unwrap_or(100)
    }

    /// How many pages the view shows (at least one).
    #[must_use]
    pub fn page_count(&self) -> usize {
        self.score.read().map_or(1, |state| state.shown_pages())
    }

    /// The view's state, to read (tests, benchmarks).
    #[must_use]
    pub fn state(&self) -> Option<std::cell::Ref<'_, ScoreState>> {
        self.score.read()
    }

    /// A new document took the place of the old one (a new, opened or recovered project, NV1):
    /// the state is built again from it, at 100 % and at the top (NV7), and the page widgets
    /// are made again; the accessibility texts follow with `localizer`.
    pub fn replace(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        localizer: Option<&Localizer>,
    ) {
        self.score.replace(doc, self.geometry);
        self.remove_pages(ui, list);
        self.add_pages(ui);
        if let Some(area) = ui.widget_mut::<ScrollArea>(self.scroll) {
            area.set_offset(Point::new(0.0, 0.0));
        }
        ui.request_layout(self.scroll);
        self.follow_instruments(ui, list, doc, localizer);
        self.set_texts(ui, localizer);
    }

    /// Shows the notice of a score without instruments (F2.22e2, ADR-0068 AA6) if `doc` is one
    /// and the notice is not there yet. Nothing without a localizer. O(1).
    pub(crate) fn offer_instruments(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        doc: &Document,
        localizer: Option<&Localizer>,
    ) {
        if doc.tracks().is_empty() && self.notice.is_none() {
            self.notice = localizer.and_then(|localizer| Notice::show(ui, self.area, localizer));
        }
    }

    /// The notice shown while `doc` has no instruments, taken away once it has one. O(1).
    fn follow_instruments(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        localizer: Option<&Localizer>,
    ) {
        if doc.tracks().is_empty() {
            self.offer_instruments(ui, doc, localizer);
        } else if let Some(notice) = self.notice.take() {
            notice.hide(ui, list);
        }
    }

    /// The button of the notice an empty score shows, `None` once it has instruments (tests).
    #[must_use]
    pub fn notice_button(&self) -> Option<WidgetId> {
        self.notice.map(Notice::button)
    }

    /// Follows one edit of the window's document (NV1, ADR-0056 EG5): the engraver and the page
    /// view update what the edit touched, leaving the touched systems waiting (EG6), and then the
    /// waiting systems in sight are placed at once ([`Self::follow`]). When every page still
    /// holds the same systems the widgets stay, the pages are laid out again (a system may have
    /// moved on its page) and only the systems placed again are recorded again (EG7); otherwise
    /// the page widgets are made again. Answers how many systems were placed again: those in
    /// sight; the others wait ([`Self::waiting`]).
    pub fn apply(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        change: &ChangeSet,
        localizer: Option<&Localizer>,
    ) -> usize {
        let Some(update) = self.score.change(|state| state.apply(doc, change)) else {
            return 0;
        };
        self.follow_instruments(ui, list, doc, localizer);
        // A lazy view places nothing in `apply` (`placed_systems` is empty), but a waiting system
        // records nothing: the touched systems' segments are recorded again, empty until placed.
        let waiting: Vec<usize> = self.score.read().map_or_else(Vec::new, |state| {
            state
                .view()
                .systems()
                .iter()
                .enumerate()
                .filter(|(_, s)| !s.is_placed())
                .map(|(k, _)| k)
                .collect()
        });
        let mut changed = update.placed_systems;
        changed.extend(update.renumbered);
        changed.extend(waiting);
        self.refresh(ui, list, &changed, localizer);
        update.placed + self.follow(ui, list, doc, localizer)
    }

    /// How many systems wait to be placed (F2.21b): the window keeps waking itself up while some
    /// do, to place them with [`Self::work`].
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.score.read().map_or(0, |state| state.view().waiting())
    }

    /// Places at once the waiting systems in sight and within the margin around it (F2.21b L3,
    /// see the module documentation), keeping the first system in sight still (L2); a few
    /// rounds at most, since placing systems moves the others and may bring a waiting one into
    /// sight. Answers how many systems it placed; when it placed any, the interface is laid out
    /// and recorded again at once, so the next frame shows them.
    ///
    /// Nothing before the first layout (the viewport is not known yet: the first layout calls it).
    ///
    /// # Cost
    /// O(log systems) to find the band's systems; then, only when some wait there, one
    /// `place_row` per system placed, O(systems) to stack the pages, the widgets refreshed.
    pub fn follow(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        localizer: Option<&Localizer>,
    ) -> usize {
        // Four rounds: the first places what is in sight; a second is needed only when heights
        // changed enough to bring other waiting systems into the band. Bounded so that a pathological
        // case can never loop.
        let mut total = 0;
        for _ in 0..4 {
            let Some((viewport, offset)) = self.viewport(ui) else {
                break;
            };
            let gap = self.gap(ui);
            let height = viewport.height();
            let wanted = self.score.read().map_or(0..0, |state| {
                let band = state.systems_between(
                    offset.y - MARGIN_VIEWPORTS * height,
                    offset.y + (1.0 + MARGIN_VIEWPORTS) * height,
                    gap,
                );
                // At least one system on each side of the band (L3).
                let count = state.view().systems().len();
                band.start.saturating_sub(1)..(band.end + 1).min(count)
            });
            let anchor = self.anchor(ui);
            let placed = self
                .score
                .change(|state| state.place(doc, wanted))
                .unwrap_or_default();
            if placed.is_empty() {
                break;
            }
            total += placed.len();
            self.settle(ui, list, &placed, anchor, localizer);
        }
        if total > 0 {
            ui.frame(list);
        }
        total
    }

    /// The idle work (F2.21b L4): places waiting systems, the nearest to the first system in
    /// sight first, up to [`IDLE_BUDGET`] cells (at least one system), keeping the first system in
    /// sight still (L2). Answers how many it placed (0 when none waits); the interface is laid out
    /// and recorded again when it placed any.
    pub fn work(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        localizer: Option<&Localizer>,
    ) -> usize {
        self.place_near(ui, list, doc, IDLE_BUDGET, localizer)
    }

    /// Places every waiting system now (F2.21b L6): for the screenshots' scenes and the tests,
    /// which compare with an eager view. Keeps the first system in sight still, as the idle work
    /// does. Answers how many it placed.
    pub fn finish(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        localizer: Option<&Localizer>,
    ) -> usize {
        self.place_near(ui, list, doc, usize::MAX, localizer)
    }

    /// [`Self::work`] with a budget of `budget` cells.
    fn place_near(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        doc: &Document,
        budget: usize,
        localizer: Option<&Localizer>,
    ) -> usize {
        if self.waiting() == 0 {
            return 0;
        }
        let anchor = self.anchor(ui);
        let near = anchor.map_or(0, |(index, _)| index);
        let placed = self
            .score
            .change(|state| state.place_pending(doc, near, budget))
            .unwrap_or_default();
        if !placed.is_empty() {
            self.settle(ui, list, &placed, anchor, localizer);
            ui.frame(list);
        }
        placed.len()
    }

    /// The scroll area's viewport and offset at the last layout; `None` before the first layout
    /// (an empty viewport) or without the area.
    fn viewport(&self, ui: &Ui<WindowMessage>) -> Option<(Rect, Point)> {
        let area = ui.widget::<ScrollArea>(self.scroll)?;
        let viewport = area.viewport();
        (viewport.height() > 0.0).then(|| (viewport, area.offset()))
    }

    /// The gap between the pages, as the column laid them out.
    fn gap(&self, ui: &Ui<WindowMessage>) -> f32 {
        ui.widget::<PageColumn>(self.column)
            .map_or(0.0, PageColumn::gap)
    }

    /// The first system in sight and the y of its highest ink in the column (L2's anchor);
    /// without one in sight (a blank page, or before the first layout), `None`. O(log systems).
    fn anchor(&self, ui: &Ui<WindowMessage>) -> Option<(usize, f32)> {
        let (viewport, offset) = self.viewport(ui)?;
        let gap = self.gap(ui);
        let state = self.score.read()?;
        let band = state.systems_between(offset.y, offset.y + viewport.height(), gap);
        // The band is empty between two systems (only paper in sight): the next system below.
        let index = if band.is_empty() {
            band.start.min(state.view().systems().len().checked_sub(1)?)
        } else {
            band.start
        };
        state.system_span(index, gap).map(|(top, _)| (index, top))
    }

    /// After systems were placed: the widgets follow ([`Self::refresh`]), then the scroll offset
    /// moves by as much as the anchor moved, so what was in sight stays (L2).
    fn settle(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        placed: &[usize],
        anchor: Option<(usize, f32)>,
        localizer: Option<&Localizer>,
    ) {
        self.refresh(ui, list, placed, localizer);
        let Some((index, before)) = anchor else {
            return;
        };
        let gap = self.gap(ui);
        let Some(after) = self
            .score
            .read()
            .and_then(|state| state.system_span(index, gap))
            .map(|(top, _)| top)
        else {
            return;
        };
        let moved = after - before;
        if moved != 0.0
            && let Some(area) = ui.widget_mut::<ScrollArea>(self.scroll)
        {
            let offset = area.offset();
            area.set_offset(Point::new(offset.x, (offset.y + moved).max(0.0)));
            ui.request_layout(self.scroll);
        }
    }

    /// The widgets follow the page view after the systems `changed` were placed, or left waiting,
    /// again: when every page still holds the same systems the widgets stay, the pages are laid
    /// out again and the changed systems recorded again (EG7); otherwise the page widgets are
    /// made again, and the accessibility texts (the number of pages) follow. O(pages + changed
    /// systems), or O(widgets) when they are made again.
    fn refresh(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        list: &mut DisplayList,
        changed: &[usize],
        localizer: Option<&Localizer>,
    ) {
        let same = self.score.read().is_some_and(|state| {
            let pages = state.view().pages();
            pages.len() == self.runs.len()
                && pages
                    .iter()
                    .zip(&self.runs)
                    .all(|(page, run)| page.systems == *run)
        });
        if same {
            for page in &self.pages {
                ui.request_layout(*page);
            }
            for index in changed {
                if let Some(system) = self.systems.get(*index) {
                    ui.request_record(*system);
                }
            }
        } else {
            self.remove_pages(ui, list);
            self.add_pages(ui);
            ui.request_layout(self.column);
            self.set_texts(ui, localizer);
        }
    }

    /// Zooms by `request` (NV3, NV4), keeping its anchor still (see the module documentation);
    /// `false` when the zoom is already at that end of its range.
    pub fn zoom_by(&mut self, ui: &mut Ui<WindowMessage>, request: ZoomRequest) -> bool {
        let old = self.zoom();
        self.zoom_to(ui, zoom_step_by(old, request.steps), request.anchor)
    }

    /// Zooms to step `step` of [`ZOOM_STEPS`] (*Actual size* is [`ACTUAL_SIZE`]), keeping
    /// `anchor` still (`None`: the viewport's centre); `false` if the zoom was already there.
    pub fn zoom_to(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        step: usize,
        anchor: Option<Point>,
    ) -> bool {
        let step = step.min(ZOOM_STEPS.len().saturating_sub(1));
        let old = self.zoom();
        if step == old {
            return false;
        }
        let gap = ui
            .widget::<PageColumn>(self.column)
            .map_or(0.0, PageColumn::gap);
        let (viewport, offset) = ui
            .widget::<ScrollArea>(self.scroll)
            .map_or((Rect::EMPTY, Point::new(0.0, 0.0)), |area| {
                (area.viewport(), area.offset())
            });
        let (Some(before), Some(old_scale)) = (
            self.score.read().map(|state| state.column(gap)),
            self.score.read().map(|state| state.pixels_per_mm()),
        ) else {
            return false;
        };
        self.score.set_zoom(step);
        let (Some(after), Some(new_scale)) = (
            self.score.read().map(|state| state.column(gap)),
            self.score.read().map(|state| state.pixels_per_mm()),
        ) else {
            return false;
        };
        // The anchor in the viewport, then in the column's coordinates (the column's top left at
        // the origin): the offset plus the anchor's place in the viewport.
        let anchor = anchor.unwrap_or_else(|| {
            Point::new(
                f32::midpoint(viewport.x0, viewport.x1),
                f32::midpoint(viewport.y0, viewport.y1),
            )
        });
        let local = Point::new(anchor.x - viewport.x0, anchor.y - viewport.y0);
        let width_before = before.size().width.max(viewport.width());
        let width_after = after.size().width.max(viewport.width());
        let (page, paper) = before.paper_of(
            Point::new(offset.x + local.x, offset.y + local.y),
            width_before,
            old_scale,
        );
        let target = after.point_of(page, paper, width_after, new_scale);
        if let Some(area) = ui.widget_mut::<ScrollArea>(self.scroll) {
            area.set_offset(Point::new(
                (target.x - local.x).max(0.0),
                (target.y - local.y).max(0.0),
            ));
        }
        // Every page and system changes size: each is measured again (a widget's size is cached
        // by its constraints, which for a system do not tell the zoom).
        ui.request_layout(self.scroll);
        ui.request_layout(self.column);
        for id in self.pages.iter().chain(&self.systems) {
            ui.request_layout(*id);
        }
        true
    }

    /// Shows `selection` (F2.21c2a, ADR-0063 SL4): what is drawn as selected is derived again
    /// from it and the document, and when that changed the systems in sight are recorded again
    /// and the accessibility description follows (SL5). Answers whether anything changed.
    ///
    /// # Why only the systems in sight
    /// A system out of sight records an empty segment (ADR-0045 WF1) and is recorded again when a
    /// scroll or a zoom brings it into sight (ADR-0061 NV5), with the selection of that moment. So
    /// recording the systems in sight is enough for every kind of object, including those no
    /// index can place in a bar (a clef or key change), and costs what a scroll step costs.
    ///
    /// # Cost
    /// [`ScoreState::set_highlight`], then O(log systems) to find those in sight and their
    /// recording.
    pub fn show_selection(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        doc: &Document,
        selection: &Selection,
        localizer: Option<&Localizer>,
    ) -> bool {
        let changed = self
            .score
            .change(|state| state.set_highlight(doc, selection))
            .unwrap_or(false);
        if changed {
            for index in self.in_sight(ui) {
                if let Some(system) = self.systems.get(index) {
                    ui.request_record(*system);
                }
            }
            self.set_texts(ui, localizer);
            // What the screen reader hears (F2.21c2b2a, ADR-0065 RD2): the new selection.
            let concert = self.score.read().is_some_and(|state| state.concert_pitch());
            let text = localizer.and_then(|l| reading::describe(doc, selection, concert, l));
            self.announce(ui, text);
        }
        changed
    }

    /// The stem direction drawn for each chord of `events` (F2.22c2b, ADR-0066 M10: "the window
    /// asks the engraver which direction is drawn"), what X flips. Empty without a score.
    /// O(events + the cells they stand in).
    #[must_use]
    pub fn drawn_stems(&self, doc: &Document, events: &[EventId]) -> Vec<(EventId, StemDirection)> {
        self.score
            .read()
            .map(|state| state.drawn_stems(doc, events))
            .unwrap_or_default()
    }

    /// The side `slur` is drawn on, `true` above (F2.22f2, ADR-0066 precision AB9), what X flips;
    /// `None` when it is not drawn yet. O(items of the systems up to it).
    #[must_use]
    pub fn slur_above(&self, slur: SlurId) -> Option<bool> {
        self.score.read()?.slur_above(slur)
    }

    /// Gives the screen reader the reading of `selection` as it is now, even when what is selected
    /// did not change (F2.22a2b, precision K5): after an edit that kept the selection but changed
    /// its objects (↑ moved a note), so the new pitch is heard. Nothing for an empty selection.
    /// O(the reading).
    pub fn read_selection(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        doc: &Document,
        selection: &Selection,
        localizer: Option<&Localizer>,
    ) {
        if selection.is_empty() {
            return;
        }
        let concert = self.score.read().is_some_and(|state| state.concert_pitch());
        let text = localizer.and_then(|l| reading::describe(doc, selection, concert, l));
        self.announce(ui, text);
    }

    /// Shows the note-input caret (F2.22a2a, ADR-0066 SI7): `caret` with `value`, the duration of
    /// the next entry, and `voice`, the number of the voice it goes into (drawn when not 1,
    /// F2.22c2a, precision M6), `slur` for the sign of an open slur (F2.22f2), or no caret (`None`: note input is off). The systems of the bars the caret
    /// leaves and enters are recorded again; when it moved, the view scrolls, as little as
    /// possible, so the caret's bar is in sight (choice J7, as for the selection, ADR-0064 KS4).
    /// Answers whether the drawn caret changed.
    ///
    /// # Cost
    /// `ScoreState::set_caret`, then O(log systems) per bar to find its system, plus the
    /// recording of at most two systems and, when the view scrolls, a scroll step at the next
    /// layout.
    pub fn show_caret(
        &mut self,
        ui: &mut Ui<WindowMessage>,
        doc: &Document,
        caret: Option<&Caret>,
        value: NoteValue,
        voice: u8,
        slur: bool,
    ) -> bool {
        let Some(bars) = self
            .score
            .change(|state| state.set_caret(doc, caret, value, voice, slur))
            .flatten()
        else {
            return false;
        };
        for bar in bars.into_iter().flatten() {
            if let Some(system) = self.system_of_bar(bar).and_then(|i| self.systems.get(i)) {
                ui.request_record(*system);
            }
        }
        if let Some(bar) = bars[1] {
            let _ = self.reveal_bar(ui, bar);
        }
        true
    }

    /// Which bars each system holds and which systems each page holds: equal before and after an
    /// edit when no system or page break moved (F2.22h: a break put where a system ended already).
    /// O(systems + pages).
    #[must_use]
    pub fn arrangement(&self) -> (Vec<Range<usize>>, Vec<Range<usize>>) {
        self.score.read().map_or_else(Default::default, |state| {
            let view = state.view();
            let systems = view.systems().iter().map(|s| {
                let first = s.system.first;
                first..first + s.system.bars
            });
            let pages = view.pages().iter().map(|page| page.systems.clone());
            (systems.collect(), pages.collect())
        })
    }

    /// The index of the system holding bar `bar` (its index in the bar order), if any.
    /// O(log systems): the systems are in bar order.
    fn system_of_bar(&self, bar: usize) -> Option<usize> {
        let state = self.score.read()?;
        let systems = state.view().systems();
        let index = systems.partition_point(|s| s.system.first + s.system.bars <= bar);
        (index < systems.len()).then_some(index)
    }

    /// Gives the reader `text` to say (F2.21c2b2a, ADR-0065 RD1): its node is recorded again, so
    /// the next update carries the new name and the screen reader says it. `None` says nothing
    /// (an empty selection): the node loses its name. The same text as now is said again through
    /// an update without a name first ([`Self::reading_waiting`]). O(length of the text).
    pub fn announce(&mut self, ui: &mut Ui<WindowMessage>, text: Option<String>) {
        let Some(mut reading) = self.score.reading() else {
            return;
        };
        if text.is_some() && text == reading.now {
            reading.now = None;
            reading.next = text;
        } else {
            reading.now = text;
            reading.next = None;
        }
        drop(reading);
        ui.request_record(self.reader);
    }

    /// Says the reader's text again, if it has one (F2.21c2b2a, ADR-0065 RD2): the window calls it
    /// when the keyboard brings the focus back to the score.
    pub fn announce_again(&mut self, ui: &mut Ui<WindowMessage>) {
        let text = self
            .score
            .reading()
            .and_then(|reading| reading.now.clone().or_else(|| reading.next.clone()));
        if text.is_some() {
            self.announce(ui, text);
        }
    }

    /// Whether a text waits to be said after an update without a name (F2.21c2b2a): the window
    /// then wakes itself up at once to send it ([`Self::say_waiting`]).
    #[must_use]
    pub fn reading_waiting(&self) -> bool {
        self.score
            .reading()
            .is_some_and(|reading| reading.next.is_some())
    }

    /// Sends the text that waited (F2.21c2b2a): the reader takes it as its name and is recorded
    /// again, and a frame sends its node. Nothing when none waits.
    pub fn say_waiting(&mut self, ui: &mut Ui<WindowMessage>, list: &mut DisplayList) {
        let Some(mut reading) = self.score.reading() else {
            return;
        };
        let Some(text) = reading.next.take() else {
            return;
        };
        reading.now = Some(text);
        drop(reading);
        ui.request_record(self.reader);
        ui.frame(list);
    }

    /// The first bar of the first system in sight (F2.21c2b1, ADR-0064 KS3): where ← and → start
    /// when nothing is selected. `None` before the first layout or for an empty score.
    /// O(log systems).
    #[must_use]
    pub fn first_bar_in_sight(&self, ui: &Ui<WindowMessage>) -> Option<usize> {
        let (index, _) = self.anchor(ui)?;
        let state = self.score.read()?;
        state.view().systems().get(index).map(|s| s.system.first)
    }

    /// Scrolls the view, as little as possible, so bar `bar` (its index in the bar order) is in
    /// sight (F2.21c2b1, ADR-0064 KS4): the selection moved there from the keyboard. Vertically
    /// the bar's whole system (all its staves: a range or a vertical move may be on any of them);
    /// horizontally the bar itself when its system is placed, the system otherwise. Answers whether
    /// the view scrolled; the next layout arranges and records what came into sight (NV5), and the
    /// window's `follow` places the systems that were waiting.
    ///
    /// # Cost
    /// O(log systems) to find the system, then the scroll area's `scroll_into_view`.
    pub fn reveal_bar(&mut self, ui: &mut Ui<WindowMessage>, bar: usize) -> bool {
        let target = {
            let Some(state) = self.score.read() else {
                return false;
            };
            let systems = state.view().systems();
            // The systems are in bar order: the first whose last bar is at or after `bar`.
            let index = systems.partition_point(|s| s.system.first + s.system.bars <= bar);
            let Some(system) = systems.get(index) else {
                return false;
            };
            let Some(rect) = self.systems.get(index).and_then(|id| ui.rect(*id)) else {
                return false;
            };
            // The bar's span along the row, as the system widget places the row (its left margin,
            // then staff spaces): the whole system's width while it waits.
            let space = state.pixels_per_space();
            let left = rect.x0 + state.view().geometry().margins.left * state.pixels_per_mm();
            let span = system.row.as_ref().and_then(|row| {
                let placed = row.bars.get(bar.checked_sub(system.system.first)?)?;
                Some((
                    left + placed.x * space,
                    left + (placed.x + placed.width) * space,
                ))
            });
            let (x0, x1) = span.unwrap_or((rect.x0, rect.x1));
            Rect::new(x0, rect.y0, x1, rect.y1)
        };
        let Some(area) = ui.widget_mut::<ScrollArea>(self.scroll) else {
            return false;
        };
        // The trait's method, with the window's message type (the area serves every `M`).
        let moved = Widget::<WindowMessage>::scroll_into_view(area, target);
        if moved == Point::default() {
            return false;
        }
        ui.request_layout(self.scroll);
        true
    }

    /// The systems in sight, plus one on each side (a system's ink can reach a little beyond its
    /// rectangle); every system before the first layout (no viewport yet). O(log systems).
    fn in_sight(&self, ui: &Ui<WindowMessage>) -> Range<usize> {
        let count = self.systems.len();
        let Some((viewport, offset)) = self.viewport(ui) else {
            return 0..count;
        };
        let gap = self.gap(ui);
        self.score.read().map_or(0..count, |state| {
            let band = state.systems_between(offset.y, offset.y + viewport.height(), gap);
            band.start.saturating_sub(1)..(band.end + 1).min(count)
        })
    }

    /// Sets the texts of the view's accessibility node in `localizer`'s language (NV6): *Score*,
    /// and the number of pages, with what is selected since F2.21c2a (ADR-0063 SL5: *3 pages, 2
    /// items selected*, *3 pages, 4 bars selected on 2 staves*). Nothing without a localizer (the
    /// program always has one; a catalogue that fails to load leaves the texts as they were).
    pub fn set_texts(&self, ui: &mut Ui<WindowMessage>, localizer: Option<&Localizer>) {
        let Some(localizer) = localizer else {
            return;
        };
        // The notice of an empty score follows the language (F2.22e2).
        if let Some(notice) = self.notice {
            notice.set_texts(ui, localizer);
        }
        let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
        let mut args = FluentArgs::new();
        args.set("count", count(self.page_count()));
        // One message per kind of selection, each with every number it needs, so each language
        // builds its own sentence (CLAUDE.md §7: never concatenated).
        let (objects, range) = self.score.read().map_or((0, None), |state| {
            (state.highlight().objects(), state.highlight().range())
        });
        let key = if let Some(range) = range {
            args.set("bars", count(range.bars.1 - range.bars.0 + 1));
            args.set("staves", count(range.staves.1 - range.staves.0 + 1));
            "score-view-pages-range"
        } else if objects > 0 {
            args.set("selected", count(objects));
            "score-view-pages-objects"
        } else {
            "score-view-pages"
        };
        let (Ok(label), Ok(description)) = (
            localizer.format("score-view", None),
            localizer.format(key, Some(&args)),
        ) else {
            return;
        };
        // Fluent's isolation marks around the number reach the screen reader otherwise (as for
        // the keys' names, `crate::actions`).
        let description = description.replace(['\u{2068}', '\u{2069}'], "");
        self.score.set_texts(label, description);
        // Recorded again (it records nothing: O(1)), which sends its accessibility node again
        // (ADR-0045 WC3). Not laid out again: the texts change no size, and a layout request
        // would lay out every ancestor up to the window's root, the whole interface (the
        // benchmark `language` tripled when it did).
        ui.request_record(self.column);
    }

    /// Adds one page widget per shown page and, in each, one system widget per system on it.
    fn add_pages(&mut self, ui: &mut Ui<WindowMessage>) {
        let runs: Vec<Range<usize>> = self.score.read().map_or_else(Vec::new, |state| {
            let pages = state.view().pages();
            if pages.is_empty() {
                // An empty score: one blank page (NV1's consequences), holding no system.
                std::iter::once(0..0).collect()
            } else {
                pages.iter().map(|page| page.systems.clone()).collect()
            }
        });
        for (index, run) in runs.iter().enumerate() {
            let page = PageWidget::new(Rc::clone(&self.score), index);
            let Ok(page) = ui.add(self.column, page, LayoutProps::default()) else {
                continue;
            };
            self.pages.push(page);
            for system in run.clone() {
                let widget = SystemWidget::new(Rc::clone(&self.score), system);
                if let Ok(id) = ui.add(page, widget, LayoutProps::default()) {
                    self.systems.push(id);
                }
            }
        }
        // The runs as the page view has them (empty for the blank page of an empty score, so an
        // edit that adds the first page makes the widgets again).
        self.runs = self.score.read().map_or_else(Vec::new, |state| {
            state
                .view()
                .pages()
                .iter()
                .map(|page| page.systems.clone())
                .collect()
        });
    }

    /// Removes every page widget (and their systems with them), the last page first: the display
    /// list holds the pages in order, and removing a segment moves all the later ones down, so
    /// from the first page on the cost was quadratic in the systems (85 % of a system break on the
    /// heavy reference score, F2.22d1).
    fn remove_pages(&mut self, ui: &mut Ui<WindowMessage>, list: &mut DisplayList) {
        for page in self.pages.drain(..).rev() {
            // Fails only for a widget that is not there: nothing to remove then.
            let _ = ui.remove(page, list);
        }
        self.systems.clear();
        self.runs.clear();
    }
}
