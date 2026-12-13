// SPDX-License-Identifier: GPL-3.0-or-later

//! The notation view's widgets (ADR-0061 NV1): the column of pages, a page, a system.
//!
//! ```text
//! PageColumn      the pages, stacked and centred; the Document node; Primary+wheel zooms
//! └─ PageWidget   one sheet of paper: `paper` with a `border` outline; places its systems
//!    └─ SystemWidget   one placed system: one display-list segment (ADR-0056 EG7)
//! ```
//!
//! Each widget holds an `Rc` of the shared [`Score`] and the index of what it shows; none holds a
//! copy of the music (EG9). Sizes and positions are computed from the state at every measure and
//! arrange, so a zoom only asks the widgets to be laid out again ([`super::NotationView`]).

use std::rc::Rc;

use orchestra_ui::{
    AccessInfo, AccessRole, ColorToken, Constraints, EventCx, Handled, LayoutCx, Point, RecordCx,
    Recorder, Rect, Size, StrokeStyle, WheelDelta, Widget, WidgetEvent, record_items,
};

use super::ZoomRequest;
use super::score::{Score, ScoreState};
use crate::WindowMessage;

/// Logical pixels of a touchpad's scrolling that make one notch of the wheel for the zoom (NV4):
/// about what a notch scrolls in the scroll area (three lines of 24 to 36 pixels would be too
/// slow for a zoom of fifteen steps; one step every 50 pixels feels like a wheel).
const PIXELS_PER_NOTCH: f32 = 50.0;

/// The column of pages (NV5): its children are the [`PageWidget`]s, one per page, in order. It
/// is the view's accessibility node (NV6) and turns Primary+wheel into zoom requests (NV4).
#[derive(Debug)]
pub(super) struct PageColumn {
    /// The shared state.
    score: Rc<Score>,
    /// The gap between the pages at the last measure, logical pixels: the density's large gap.
    /// Kept so the zoom's anchor computes with the same layout ([`PageColumn::gap`]).
    gap: f32,
    /// Wheel movement not yet turned into a whole notch, in notches (a touchpad's pixels gather
    /// here until they make one).
    wheel: f32,
}

impl PageColumn {
    /// The column of `score`'s pages.
    #[must_use]
    pub(super) const fn new(score: Rc<Score>) -> Self {
        Self {
            score,
            gap: 0.0,
            wheel: 0.0,
        }
    }

    /// The gap between the pages at the last measure, logical pixels (zero before the first).
    #[must_use]
    pub(super) const fn gap(&self) -> f32 {
        self.gap
    }
}

impl Widget<WindowMessage> for PageColumn {
    fn measure(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, constraints: Constraints) -> Size {
        self.gap = cx.spacing().gap_l;
        let Some(layout) = self.score.read().map(|state| state.column(self.gap)) else {
            return constraints.constrain(Size::ZERO);
        };
        // Every page is exactly one page large: measured so the interface knows its size (each
        // page in turn measures its systems).
        for index in 0..cx.child_count() {
            let _ = cx.measure_child(index, Constraints::tight(layout.page));
        }
        // The natural size; the scroll area gives at least the viewport (the content's `Fill`
        // rule), and the pages are then centred in the larger rectangle.
        constraints.constrain(layout.size())
    }

    fn arrange(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, rect: Rect) {
        let Some(layout) = self.score.read().map(|state| state.column(self.gap)) else {
            return;
        };
        for index in 0..cx.child_count() {
            cx.place_child(index, layout.page_rect(index, rect));
        }
    }

    fn record(&self, _cx: &RecordCx, _recorder: &mut Recorder<'_>) {
        // Nothing of its own: the backdrop is the score area's, the pages draw themselves.
    }

    fn event(&mut self, cx: &mut EventCx<'_, WindowMessage>, event: &WidgetEvent<'_>) -> Handled {
        // Only Primary+wheel (NV4); the plain wheel bubbles to the scroll area, which scrolls.
        let WidgetEvent::Wheel { delta, position } = event else {
            return Handled::No;
        };
        if !cx.modifiers().primary {
            return Handled::No;
        }
        // Away from the user (positive y) zooms in, as in every browser and notation program.
        self.wheel += match *delta {
            WheelDelta::Lines { y, .. } => y,
            WheelDelta::Pixels { y, .. } => y / PIXELS_PER_NOTCH,
        };
        let whole = self.wheel.trunc();
        self.wheel -= whole;
        if whole != 0.0 {
            // At most fifteen steps matter (the zoom's range); a larger value is clamped there.
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a whole number of notches, clamped to ±64 first"
            )]
            let steps = whole.clamp(-64.0, 64.0) as i32;
            cx.emit(WindowMessage::Zoom(ZoomRequest {
                steps,
                anchor: Some(*position),
            }));
        }
        // Used either way: Primary+wheel never scrolls the score (a part of a notch is waiting).
        Handled::Yes
    }

    fn access_role(&self) -> AccessRole {
        AccessRole::Document
    }

    fn access_info(&self, info: &mut AccessInfo) {
        let (label, description) = self.score.texts();
        info.label = Some(label);
        info.description = Some(description);
    }
}

/// One page (NV1, NV2): a sheet of `paper` with a one-pixel `border` outline; its children are
/// the [`SystemWidget`]s of the systems on it, in order.
#[derive(Debug)]
pub(super) struct PageWidget {
    /// The shared state.
    score: Rc<Score>,
    /// Which page, an index into the page view's pages (a page past them is blank).
    index: usize,
}

impl PageWidget {
    /// Page `index` of `score`.
    #[must_use]
    pub(super) const fn new(score: Rc<Score>, index: usize) -> Self {
        Self { score, index }
    }
}

/// The rectangle of system `k` of page `page` (its `k`-th system) on a page drawn at `paper`: as
/// wide as the page (a brace or a bracket stands left of the staves, inside the left margin), from
/// its highest to its lowest ink (`PlacedSystem::ink`), at its place on the page
/// (`Page::tops`, from the top margin). `None` for a system the page does not have. O(1).
fn system_rect(state: &ScoreState, page: usize, k: usize, paper: Rect) -> Option<Rect> {
    let view = state.view();
    let placed = view.pages().get(page)?;
    let system = view.systems().get(placed.systems.start.checked_add(k)?)?;
    let top = *placed.tops.get(k)?;
    let geometry = view.geometry();
    let mm = state.pixels_per_mm();
    let space = state.pixels_per_space();
    // The first staff's top line, then the ink above and below it.
    let line = paper.y0 + geometry.margins.top * mm + top * space;
    Some(Rect::new(
        paper.x0,
        line + system.ink.0 * space,
        paper.x1,
        line + system.ink.1 * space,
    ))
}

impl Widget<WindowMessage> for PageWidget {
    fn measure(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, constraints: Constraints) -> Size {
        // The page's size is the column's to give (tight constraints); each system is measured at
        // the size it will be placed at, from a page at the origin.
        let size = constraints.constrain(Size::ZERO);
        let paper = Rect::from_origin_size(0.0, 0.0, size.width, size.height);
        if let Some(state) = self.score.read() {
            for k in 0..cx.child_count() {
                let rect = system_rect(&state, self.index, k, paper).unwrap_or(Rect::EMPTY);
                let _ = cx.measure_child(
                    k,
                    Constraints::tight(Size::new(rect.width(), rect.height())),
                );
            }
        }
        size
    }

    fn arrange(&mut self, cx: &mut LayoutCx<'_, WindowMessage>, rect: Rect) {
        let Some(state) = self.score.read() else {
            return;
        };
        for k in 0..cx.child_count() {
            let system = system_rect(&state, self.index, k, rect).unwrap_or(Rect::EMPTY);
            cx.place_child(k, system);
        }
    }

    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        // The paper, then its outline: two commands, O(1).
        recorder.fill_rect(cx.rect, ColorToken::Paper);
        recorder.stroke_rect(cx.rect, StrokeStyle::new(1.0), ColorToken::Border);
    }
}

/// One placed system (NV1): records its items through `ui::record_items`, in `ink`, at the
/// current zoom. One display-list segment, re-recorded alone when the system is placed again
/// (ADR-0056 EG7) or moves.
#[derive(Debug)]
pub(super) struct SystemWidget {
    /// The shared state.
    score: Rc<Score>,
    /// Which system, an index into the page view's systems.
    index: usize,
}

impl SystemWidget {
    /// System `index` of `score`.
    #[must_use]
    pub(super) const fn new(score: Rc<Score>, index: usize) -> Self {
        Self { score, index }
    }
}

impl Widget<WindowMessage> for SystemWidget {
    fn measure(&mut self, _cx: &mut LayoutCx<'_, WindowMessage>, constraints: Constraints) -> Size {
        // The page gives the exact size (tight constraints).
        constraints.constrain(Size::ZERO)
    }

    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        let Some(state) = self.score.read() else {
            return;
        };
        let Some(system) = state.view().systems().get(self.index) else {
            return;
        };
        // A system still waiting to be placed (F2.21b, EG6) records nothing: it is out of sight,
        // since the view places every system in sight before a frame is shown (L3), and its
        // segment is recorded again once it is placed.
        let Some(row) = system.row.as_ref() else {
            return;
        };
        let space = state.pixels_per_space();
        let geometry = state.view().geometry();
        // The staves start at the left margin; the first staff's top line stands the system's
        // highest ink below the widget's top (the widget spans exactly the ink, `system_rect`).
        let left = cx.rect.x0 + geometry.margins.left * state.pixels_per_mm();
        let line = cx.rect.y0 - system.ink.0 * space;
        // O(items): each bar's items, staff by staff, at that staff's top line (F2.20a2a1).
        for bar in row {
            for (items, staff_top) in bar.staves.iter().zip(&row.staff_tops) {
                let origin = Point::new(left + bar.x * space, line + staff_top * space);
                record_items(
                    recorder,
                    self.score.faces(),
                    items,
                    origin,
                    space,
                    ColorToken::Ink,
                );
            }
        }
    }
}
