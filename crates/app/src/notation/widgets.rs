// SPDX-License-Identifier: GPL-3.0-or-later

//! The notation view's widgets (ADR-0061 NV1): the column of pages, a page, a system.
//!
//! ```text
//! PageColumn      the pages, stacked and centred; the Document node; Primary+wheel zooms
//! └─ PageWidget   one sheet of paper: `paper` with a `border` outline; places its systems
//!    └─ SystemWidget   one placed system: one display-list segment (ADR-0056 EG7)
//! ScoreReader     beside the scroll area: the live node a screen reader hears (F2.21c2b2a)
//! ```
//!
//! Each widget holds an `Rc` of the shared [`Score`] and the index of what it shows; none holds a
//! copy of the music (EG9).
//!
//! # Clicks (F2.21c2a, ADR-0063 SL1–SL2)
//! A press of the primary button on a system asks the state what is under the pointer
//! ([`ScoreState::click`]) and sends a [`ScoreClick`] to the window, which changes its selection
//! (it has the document; the widgets do not). A press anywhere else in the column (the paper
//! around the systems, the backdrop) sends a click on nothing, which clears the selection. Sizes and positions are computed from the state at every measure and
//! arrange, so a zoom only asks the widgets to be laid out again ([`super::NotationView`]).
//!
//! # The keyboard (F2.21c2b1, ADR-0064 KS1–KS2)
//! The column is the view's **focusable** widget: Tab reaches it, a click on the music gives it
//! the focus (the interface focuses the first focusable widget above the press). It takes the
//! score's **fixed keys** (ADR-0048 AM8: the arrows and Shift+arrows are never actions) and sends
//! the window a [`WindowMessage::ScoreMove`]: ← and → move the selection by an event, Shift+← and
//! Shift+→ extend it by one, Shift+↑ and Shift+↓ extend a range to the staff above or below.
//! With notes selected, ↑ and ↓ alone move them a semitone ([`WindowMessage::ScorePitch`],
//! F2.22a2b). With something selected, Enter alone puts a system break after it
//! ([`WindowMessage::ScoreBreak`], F2.22d1). Every other key bubbles: ↑ and ↓ without notes, Page Up, Page Down, Home and End reach the scroll area, which
//! scrolls; Escape reaches the score area; the combinations with Primary or Alt reach the
//! actions of the notation view's context.

use std::rc::Rc;

use orchestra_core_model::{BarFullness, Direction, Move, PitchShift};
use orchestra_ui::{
    AccessInfo, AccessRole, ButtonState, ColorToken, Constraints, EventCx, Handled, Key, LayoutCx,
    Modifiers, NamedKey, Point, PointerButton, RecordCx, Recorder, Rect, Size, StrokeStyle,
    WheelDelta, Widget, WidgetEvent, record_items, record_items_where,
};

use super::score::{Score, ScoreState};
use super::{ScoreClick, ZoomRequest};
use crate::WindowMessage;

/// How far from an item's ink a click still hits it, logical pixels (F2.21c2a, ADR-0063 SL1):
/// about what a finger's or a trackpad's imprecision needs, the size of the focus ring, so a stem
/// or a staccato dot one pixel wide at small zooms can still be clicked.
const CLICK_TOLERANCE: f32 = 3.0;

/// The tint of a selected range reaches this far above its first staff and below its last, staff
/// spaces (F2.21c2a, ADR-0063 SL4): one space, so the outer staff lines are inside it.
const RANGE_MARGIN: f32 = 1.0;

/// Where a press of the primary button happened, if `event` is one (F2.21c2a, ADR-0063 SL2):
/// only that press is a click on the music; other buttons, releases and moves are not.
const fn press(event: &WidgetEvent<'_>) -> Option<Point> {
    match *event {
        WidgetEvent::PointerButton {
            button: PointerButton::Left,
            state: ButtonState::Pressed,
            position,
            ..
        } => Some(position),
        _ => None,
    }
}

/// The move of the selection a fixed key of the score asks for (F2.21c2b1, ADR-0064 KS2), if
/// `key` with `modifiers` is one: ← and → alone or with Shift, ↑ and ↓ with Shift. `selected` says
/// whether something is selected: without it Shift+↑ and Shift+↓ have nothing to extend, and
/// bubble to the scroll area, which scrolls as for the plain arrows.
fn score_move(key: NamedKey, modifiers: Modifiers, selected: bool) -> Option<Move> {
    // Only Shift, or nothing: with Primary, Secondary or Alt the key is an action's (AM8).
    if modifiers.primary || modifiers.secondary || modifiers.alt {
        return None;
    }
    let shift = modifiers.shift;
    Some(match key {
        NamedKey::ArrowLeft if shift => Move::ExtendEvent(Direction::Previous),
        NamedKey::ArrowRight if shift => Move::ExtendEvent(Direction::Next),
        NamedKey::ArrowLeft => Move::Event(Direction::Previous),
        NamedKey::ArrowRight => Move::Event(Direction::Next),
        NamedKey::ArrowUp if shift && selected => Move::ExtendStaff(Direction::Previous),
        NamedKey::ArrowDown if shift && selected => Move::ExtendStaff(Direction::Next),
        _ => return None,
    })
}

/// The click with `hit` and the modifiers held now (ADR-0063 SL2): Primary toggles, Shift
/// extends.
fn click(cx: &EventCx<'_, WindowMessage>, hit: Option<super::score::ScoreHit>) -> ScoreClick {
    let modifiers = cx.modifiers();
    ScoreClick {
        hit,
        toggle: modifiers.primary,
        extend: modifiers.shift,
    }
}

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

    fn focusable(&self) -> bool {
        // The view's one focusable widget (F2.21c2b1): the score's keys reach it first.
        true
    }

    fn event(&mut self, cx: &mut EventCx<'_, WindowMessage>, event: &WidgetEvent<'_>) -> Handled {
        // The focus arrived (F2.21c2b2a, ADR-0065 RD2): the window says the selection again when
        // it came from the keyboard (Tab), not from a click, which says its own new selection.
        if matches!(event, WidgetEvent::FocusGained) {
            cx.emit(WindowMessage::ScoreFocused);
            return Handled::No;
        }
        // The score's fixed keys (F2.21c2b1, ADR-0064 KS2), held keys repeating as the system
        // repeats them; any other key bubbles (see the module documentation).
        if let WidgetEvent::Key {
            key: Key::Named(key),
            state: ButtonState::Pressed,
            modifiers,
            repeat,
            ..
        } = *event
        {
            let selected = self
                .score
                .read()
                .is_some_and(|state| !state.highlight().is_empty());
            // ↑ and ↓ alone with notes selected move them a semitone (F2.22a2b, ADR-0066 SI4,
            // precision K1), in and out of note input; without notes they bubble and scroll.
            let pitched = self
                .score
                .read()
                .is_some_and(|state| state.highlight().pitched());
            if pitched && modifiers == Modifiers::default() {
                let shift = match *key {
                    NamedKey::ArrowUp => Some(PitchShift::SemitoneUp),
                    NamedKey::ArrowDown => Some(PitchShift::SemitoneDown),
                    _ => None,
                };
                if let Some(shift) = shift {
                    cx.emit(WindowMessage::ScorePitch(shift));
                    return Handled::Yes;
                }
            }
            // Enter alone (F2.22d1, ADR-0066 precision U7): a fixed key too, so the view's own
            // handling and not an action. A held key is taken but does nothing: it would put the
            // break and remove it over and over.
            if selected && *key == NamedKey::Enter && modifiers == Modifiers::default() {
                if !repeat {
                    cx.emit(WindowMessage::ScoreBreak);
                }
                return Handled::Yes;
            }
            return match score_move(*key, modifiers, selected) {
                Some(step) => {
                    cx.emit(WindowMessage::ScoreMove(step));
                    Handled::Yes
                }
                None => Handled::No,
            };
        }
        // A press that no system took: on the paper around the music or on the backdrop. A click
        // on nothing (F2.21c2a): the window clears its selection, unless a modifier is held.
        if press(event).is_some() {
            let click = click(cx, None);
            cx.emit(WindowMessage::ScoreClick(click));
            return Handled::Yes;
        }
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
/// current zoom; since F2.21c2a the selected ones in `ink-selected` over a selected range's
/// `selection-fill` (ADR-0063 SL4), and a press on it is a click on the music (SL1). One
/// display-list segment, re-recorded alone when the system is placed again (ADR-0056 EG7), moves,
/// or shows a different selection.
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
        let highlight = state.highlight();
        // A selected range's tint first, under the music (F2.21c2a, ADR-0063 SL4): one rectangle
        // per bar of the range in this system, from a space above its first staff to a space
        // below its last. The bars of a system are consecutive from `system.system.first`.
        if let Some(range) = highlight.range()
            && let (Some(top), Some(bottom)) = (
                row.staff_tops.get(range.staves.0),
                row.staff_tops.get(range.staves.1),
            )
        {
            let y0 = line + (top - RANGE_MARGIN) * space;
            let y1 = line + (bottom + 4.0 + RANGE_MARGIN) * space;
            for (k, bar) in row.iter().enumerate() {
                let index = system.system.first + k;
                if (range.bars.0..=range.bars.1).contains(&index) {
                    let x0 = left + bar.x * space;
                    let x1 = left + (bar.x + bar.width) * space;
                    recorder.fill_rect(Rect::new(x0, y0, x1, y1), ColorToken::SelectionFill);
                }
            }
        }
        // O(items): each bar's items, staff by staff, at that staff's top line (F2.20a2a1). With
        // objects selected, two passes over each list: the others in `ink`, then the selected in
        // `ink-selected` on top, filtered while recording (no list is built).
        let selected =
            |item: &orchestra_notation_layout::item::Item| highlight.contains(item.target());
        for bar in row {
            for (items, staff_top) in bar.staves.iter().zip(&row.staff_tops) {
                let origin = Point::new(left + bar.x * space, line + staff_top * space);
                if highlight.is_empty() || highlight.objects() == 0 {
                    record_items(
                        recorder,
                        self.score.faces(),
                        items,
                        origin,
                        space,
                        ColorToken::Ink,
                    );
                } else {
                    record_items_where(
                        recorder,
                        self.score.faces(),
                        items,
                        origin,
                        space,
                        ColorToken::Ink,
                        &|item| !selected(item),
                    );
                    record_items_where(
                        recorder,
                        self.score.faces(),
                        items,
                        origin,
                        space,
                        ColorToken::InkSelected,
                        &selected,
                    );
                }
            }
        }
        // The + and − of the bars fuller or shorter than their meter (F2.22b3, ADR-0066 AH14).
        for (k, fullness) in &system.fullness {
            if let (Some(bar), Some(staff_top)) = (row.bars.get(*k), row.staff_tops.first()) {
                let origin = Point::new(left + bar.x * space, line + staff_top * space);
                record_fullness(recorder, bar, *fullness, origin, space);
            }
        }
        // The note-input caret on top of the music (F2.22a2a, ADR-0066 SI7), when its bar is in
        // this system: a line across its staff and the duration above it, in `ink-selected`
        // (choice J7). Its x is found among the bar's items now, so it follows every re-layout.
        if let Some(mark) = state.caret()
            && let Some(k) = mark.bar.checked_sub(system.system.first)
            && let Some(bar) = row.bars.get(k)
            && let Some(staff_top) = row.staff_tops.get(mark.staff)
        {
            let origin = Point::new(left + bar.x * space, line + staff_top * space);
            let x = mark.x_in(bar);
            let (x0, y0, x1, y1) = super::caret::CaretMark::line(x);
            recorder.fill_rect(
                Rect::new(
                    origin.x + x0 * space,
                    origin.y + y0 * space,
                    origin.x + x1 * space,
                    origin.y + y1 * space,
                ),
                ColorToken::InkSelected,
            );
            record_items(
                recorder,
                self.score.faces(),
                &mark.items(x),
                origin,
                space,
                ColorToken::InkSelected,
            );
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_, WindowMessage>, event: &WidgetEvent<'_>) -> Handled {
        // Only a press of the primary button: a click on the music (F2.21c2a, ADR-0063 SL1).
        let Some(position) = press(event) else {
            return Handled::No;
        };
        // The second press of a double click, by the rule of the lists: every second of a series.
        let double = matches!(event, WidgetEvent::PointerButton { clicks, .. } if *clicks > 0 && clicks % 2 == 0);
        // What is under the pointer: an instrument's name (asked for a double click only), and the
        // object and the bar.
        let found = self.score.read().and_then(|state| {
            let system = state.view().systems().get(self.index)?;
            let space = state.pixels_per_space();
            // The system's start and its first staff's top line, as `record` places them.
            let left = cx.rect().x0 + state.view().geometry().margins.left * state.pixels_per_mm();
            let line = cx.rect().y0 - system.ink.0 * space;
            let at = Point::new((position.x - left) / space, (position.y - line) / space);
            let tolerance = CLICK_TOLERANCE / space;
            let name = if double {
                state.name_at(self.index, at, tolerance)
            } else {
                None
            };
            Some((name, state.click(self.index, at, tolerance)))
        });
        let (name, hit) = found.unwrap_or_default();
        // The first press has selected the bar beside the name; the second opens the names' dialog
        // (F2.22e3b, ADR-0068 AC8).
        if let Some(staff) = name {
            cx.emit(WindowMessage::OpenNames(staff));
            return Handled::Yes;
        }
        let click = click(cx, hit);
        cx.emit(WindowMessage::ScoreClick(click));
        // After the click, which selected the object: a time signature opens its dialog (F2.22b2,
        // ADR-0066 AH9); the window, with the document in hand, tells what the object is.
        if double
            && !click.toggle
            && !click.extend
            && let Some(object) = hit.and_then(|hit| hit.object)
        {
            cx.emit(WindowMessage::OpenObject(object));
        }
        Handled::Yes
    }
}

/// Half the length of the strokes of a + or a −, staff spaces: about a notehead wide in all.
const MARK_HALF: f32 = 0.6;
/// Half their thickness, staff spaces: thicker than a staff line, or a − would pass for a ledger line.
const MARK_THICK: f32 = 0.14;
/// How far the middle of the mark stands from the bar's end, and its edge from what is under it, staff
/// spaces.
const MARK_GAP: f32 = 0.5;

/// Draws a small + (`More`) or − (`Less`) above the end of `bar` on the first staff, whose top line at
/// the bar's left edge is `origin`: over whatever stands there. In `ink-selected`, as the caret: it is
/// on the screen only, never on paper, and must not be taken for music. O(items of the bar on that
/// staff), for the marked bars alone.
fn record_fullness(
    recorder: &mut Recorder<'_>,
    bar: &orchestra_notation_layout::line::PlacedBar,
    fullness: BarFullness,
    origin: Point,
    space: f32,
) {
    let x = bar.width - MARK_GAP - MARK_HALF;
    let under = bar
        .staff(0)
        .iter()
        .map(orchestra_notation_layout::item::Item::bounds)
        .filter(|(left, _, right, _)| *left < x + MARK_HALF && *right > x - MARK_HALF)
        .map(|(_, top, ..)| top)
        .fold(0.0, f32::min);
    let y = under - MARK_GAP - MARK_HALF;
    let mut stroke = |half_x: f32, half_y: f32| {
        recorder.fill_rect(
            Rect::new(
                origin.x + (x - half_x) * space,
                origin.y + (y - half_y) * space,
                origin.x + (x + half_x) * space,
                origin.y + (y + half_y) * space,
            ),
            ColorToken::InkSelected,
        );
    };
    stroke(MARK_HALF, MARK_THICK);
    if fullness == BarFullness::More {
        stroke(MARK_THICK, MARK_HALF);
    }
}

/// The view's **reader** (F2.21c2b2a, ADR-0065 RD1): a `Status` node, a polite live region,
/// whose name is what the screen reader is told about the selection. It draws nothing, takes no
/// input and no space: the score area places it in an empty rectangle beside the scroll area.
///
/// # Why a node of its own
/// The column's description says the selection's summary, but a screen reader reads a description
/// only when the focus arrives, not each time it changes; a live node's new name is announced on
/// Linux, Windows and macOS alike (AccessKit's adapters). The column stays the one node the user
/// moves to (ADR-0061 NV6); this one is only heard.
#[derive(Debug)]
pub(super) struct ScoreReader {
    /// The shared state: the text is in [`Score::reading_now`].
    score: Rc<Score>,
}

impl ScoreReader {
    /// The reader of `score`.
    #[must_use]
    pub(super) const fn new(score: Rc<Score>) -> Self {
        Self { score }
    }
}

impl Widget<WindowMessage> for ScoreReader {
    fn measure(&mut self, _cx: &mut LayoutCx<'_, WindowMessage>, constraints: Constraints) -> Size {
        // No space: it is only heard.
        constraints.constrain(Size::ZERO)
    }

    fn record(&self, _cx: &RecordCx, _recorder: &mut Recorder<'_>) {
        // Nothing to draw; recorded again only to send its node with a new name (ADR-0045 WC3).
    }

    fn access_role(&self) -> AccessRole {
        AccessRole::Status
    }

    fn access_info(&self, info: &mut AccessInfo) {
        info.label = self.score.reading_now();
    }
}
