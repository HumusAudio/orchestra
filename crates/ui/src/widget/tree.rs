// SPDX-License-Identifier: GPL-3.0-or-later

//! The widget tree (ADR-0045 WA1, choices WB2, WB3, WB6): an arena of retained widgets, the
//! [`Widget`] trait, and the contexts a widget receives when it is measured, arranged, recorded
//! or given an event.
//!
//! # The arena
//! Widgets live in a vector of slots; each slot holds the widget (boxed: widgets are of many
//! types), its parent and children (slot indices), its layout props, its rectangle from the last
//! layout, the cache of its last measure, and two flags: "lay me out again" and "record me
//! again". A [`WidgetId`] comes from one counter and is never reused (as the model's IDs,
//! ADR-0022), so a stale ID can never reach another widget; slots themselves are reused, and a
//! hash map takes an ID to its slot.
//!
//! # Why the widget is taken out of its slot
//! Measuring a container means measuring its children, which live in the same arena: the
//! container's `&mut self` and the arena's `&mut` cannot both be borrowed. So the tree takes the
//! widget out of its slot (`Option::take`), calls it with a context that borrows the arena, and
//! puts it back: one move of a pointer each way, no reference counting, no interior mutability.

use std::any::Any;
use std::collections::HashMap;
use std::hash::BuildHasherDefault;
use std::num::NonZeroU64;
use std::time::Instant;

use crate::draw::geometry::{Point, Rect};
use crate::draw::glyph_cache::KeyHasher;
use crate::draw::image::{Image, ImageId};
use crate::draw::list::Recorder;
use orchestra_text::{Elision, Faces, Shaper, TextError, TextLayout};

use crate::theme::density::Spacing;
use crate::theme::text::{FamilyToken, SizeToken, Typography, Weight};
use crate::theme::token::Shape;
use crate::window::input::{
    ButtonState, ImeEvent, Key, Modifiers, PhysicalKey, PointerButton, WheelDelta,
};
use crate::window::pointer::PointerShape;

use super::access::{AccessInfo, AccessRole};
use super::layout::{Constraints, LayoutProps, Size};
use crate::platform::clipboard::ClipboardSource;

/// The stable name of a widget: from one counter, never reused (WB2). It is also the widget's
/// display-list segment (ADR-0045 WA6) and, from F2.09b, its AccessKit node (WA5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WidgetId(NonZeroU64);

impl WidgetId {
    /// The largest ID: never handed out in practice (the counter starts at 1), used for the
    /// impossible error paths.
    pub(crate) const MAX: Self = Self(NonZeroU64::MAX);

    /// The ID with this number, if it is one (not zero). For AccessKit's action requests, which
    /// name their target by the number (WC5); an ID that no widget has is answered "unknown" by
    /// the interface.
    #[must_use]
    pub const fn from_raw(raw: u64) -> Option<Self> {
        match NonZeroU64::new(raw) {
            Some(raw) => Some(Self(raw)),
            None => None,
        }
    }

    /// The number, for the display list's segment and AccessKit's node.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0.get()
    }

    /// The display-list segment of this widget's **overlay** ([`Widget::has_overlay`]): the
    /// widget's number with the high bit set (F2.10b2, a precision of ADR-0045 WA6).
    ///
    /// # Why the high bit cannot collide
    /// Widget numbers come from a counter that starts at 1 and grows by one per widget: reaching
    /// 2⁶³ would take a new widget every nanosecond for 292 years. So every number below 2⁶³ is
    /// a widget's main segment and every number above is an overlay, and the two sets never meet.
    /// The accessibility tree uses the same bit for the nodes of a widget's text runs
    /// ([`WidgetId::text_run_node`]); the display list and the accessibility tree are separate
    /// name spaces, so the two uses never meet.
    #[must_use]
    pub(crate) const fn overlay_segment(self) -> crate::draw::list::SegmentId {
        crate::draw::list::SegmentId(self.0.get() | HIGH_BIT)
    }

    /// The number of the accessibility node of this widget's text run number `run` (F2.10b3,
    /// ADR-0045 WI2): bit 63 set, the run's number in bits 62–48, the widget's number in bits
    /// 47–0. `None` when either does not fit: a run past [`MAX_TEXT_RUNS`] (the text is then cut
    /// short for assistive technologies), or a widget number of 2⁴⁸ or more (a new widget every
    /// microsecond for almost nine years).
    ///
    /// # Why several runs
    /// AccessKit keeps a run's word starts in bytes, so a run holds at most 255 characters and a
    /// long line is several runs; each needs a node number that is stable, unique, and that no
    /// widget has.
    #[must_use]
    pub(crate) const fn text_run_node(self, run: usize) -> Option<u64> {
        let widget = self.0.get();
        if run >= MAX_TEXT_RUNS || widget > RUN_WIDGET_MASK {
            return None;
        }
        // `run` is below 2¹⁵, so the conversion is exact and the shift stays below bit 63.
        Some(HIGH_BIT | ((run as u64) << RUN_SHIFT) | widget)
    }

    /// The widget and the run a text run's node number names, the inverse of
    /// [`WidgetId::text_run_node`]; `None` for a number without the high bit (a widget's own
    /// node) or with no widget in it.
    #[must_use]
    pub(crate) const fn text_run_of(node: u64) -> Option<(Self, usize)> {
        if node & HIGH_BIT == 0 {
            return None;
        }
        let run = ((node & !HIGH_BIT) >> RUN_SHIFT) as usize;
        match Self::from_raw(node & RUN_WIDGET_MASK) {
            Some(widget) => Some((widget, run)),
            None => None,
        }
    }
}

/// How many bits of a text run's node number hold the widget's number
/// ([`WidgetId::text_run_node`]).
const RUN_SHIFT: u32 = 48;

/// The bits of a text run's node number that hold the widget's number.
const RUN_WIDGET_MASK: u64 = (1 << RUN_SHIFT) - 1;

/// How many text runs a widget can name (bits 62–48 of the node number): with 255 characters
/// each, about 8.3 million characters.
pub(crate) const MAX_TEXT_RUNS: usize = 1 << (63 - RUN_SHIFT);

/// The bit that tells a widget's second name (its overlay segment) from its first: see
/// [`WidgetId::overlay_segment`].
const HIGH_BIT: u64 = 1 << 63;

/// Lets a boxed widget be looked at as its concrete type (to read or change its state from the
/// application). Implemented for every `'static` type.
pub trait AsAny: Any {
    /// `self` as `&dyn Any`.
    fn as_any(&self) -> &dyn Any;
    /// `self` as `&mut dyn Any`.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Any> AsAny for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Whether a widget handled an event (WB6): `No` lets the event bubble to the parent (WB7).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handled {
    /// The widget used the event: it goes no further.
    Yes,
    /// The widget ignored it: the parent gets it.
    No,
}

/// An event as a widget receives it: the window's input (ADR-0040 W5) after routing (WB7, WB8),
/// plus what the routing itself produces (entering, leaving, focus). Borrowed, so routing never
/// copies a key's text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WidgetEvent<'a> {
    /// The pointer came over this widget.
    PointerEntered,
    /// The pointer left this widget.
    PointerLeft,
    /// The pointer moved (over this widget, or anywhere while it captures the pointer).
    PointerMoved {
        /// Where, logical pixels of the window.
        position: Point,
    },
    /// A pointer button. A widget that handles a press captures the pointer until the release.
    PointerButton {
        /// Which button.
        button: PointerButton,
        /// Pressed or released.
        state: ButtonState,
        /// Where.
        position: Point,
        /// Which click of a series (1 single, 2 double…, ADR-0046 V4); a release carries its
        /// press's count.
        clicks: u8,
    },
    /// The wheel or the touchpad.
    Wheel {
        /// How far.
        delta: WheelDelta,
        /// Where the pointer is.
        position: Point,
    },
    /// A key, to the focused widget (bubbling up).
    Key {
        /// The key.
        key: &'a Key,
        /// Where it is on the keyboard (F2.12c1): only the keypad's digits are told apart, so the
        /// shortcut editor's capture records a keypad digit as such (ADR-0048 AM5), as the
        /// lookup of the actions does.
        physical: PhysicalKey,
        /// Pressed or released.
        state: ButtonState,
        /// An automatic repeat.
        repeat: bool,
        /// The modifiers held.
        modifiers: Modifiers,
    },
    /// Text typed (ADR-0047 TF5), to the focused widget (bubbling up): a text field inserts it.
    /// It follows the [`WidgetEvent::Key`] of the same press, which a field handles for its
    /// editing keys and swallows for plain characters.
    Text(&'a str),
    /// An input method's event (ADR-0047 TF6, F2.10c2), to the focused widget (bubbling up): a
    /// text field shows the composition at its caret and inserts the committed text. Sent only
    /// while the focused widget [accepts text](Widget::accepts_text).
    Ime(&'a ImeEvent),
    /// This widget got the keyboard focus.
    FocusGained,
    /// This widget lost the keyboard focus.
    FocusLost,
    /// An assistive technology asked to activate this widget (AccessKit's click, WC5): a button
    /// acts as if clicked.
    Activate,
    /// An assistive technology asked to increase the value by one step (F2.09c).
    Increment,
    /// An assistive technology asked to decrease the value by one step.
    Decrement,
    /// An assistive technology asked to set the value.
    SetValue(f64),
    /// An assistive technology asked to replace the whole text (AccessKit's set value with a
    /// text; F2.10b3, ADR-0045 WI3): a text field takes it as a paste over everything.
    SetText(&'a str),
    /// An assistive technology asked to replace the selected text (or to insert at the caret).
    ReplaceSelectedText(&'a str),
    /// An assistive technology asked to select from `anchor` to `focus` (equal: only the caret
    /// moves). Both count **characters** as the widget's
    /// [`TextInfo`](super::access::TextInfo) lists them, not bytes.
    SetTextSelection {
        /// Where the selection starts.
        anchor: usize,
        /// Where the caret goes.
        focus: usize,
    },
    /// The time this widget asked for came ([`EventCx::request_wakeup`], a precision of ADR-0040
    /// W2 made in F2.10b2): a text field's caret blinks with it. Sent to that widget alone,
    /// without bubbling, at the first frame at or after the time asked; the time of the frame is
    /// [`EventCx::now`]. A widget that wants another wake-up asks again while handling this one.
    WakeUp,
    /// A menu this widget owns ([`Popup::owner`](crate::Popup)) was closed by the interface
    /// itself, not by the application: a press outside the open menus, or the window losing the
    /// focus (ADR-0048 AM11, F2.11c). The ID is the menu's root, already removed. Sent to the
    /// owner alone, without bubbling, once per closed menu it owns, so a menu bar can forget
    /// which of its titles was open. A menu closed by [`Ui::close_menu`](crate::Ui::close_menu)
    /// sends nothing: the caller already knows.
    MenuClosed(WidgetId),
    /// A value of a choice was chosen in a menu this widget owns ([`MenuItem::Choice`](crate::MenuItem),
    /// F2.12a4a): its index. The menus are already closed. Sent to the owner alone, without
    /// bubbling: a drop-down takes the value and sends its message.
    Chosen(usize),
    /// A standard editing action ran while this widget had the focus and said it can carry it
    /// out ([`Widget::edit_state`], ADR-0048 AM13): a text field cuts, copies, pastes, selects,
    /// undoes or redoes on its own text and its local undo. Sent to the focused widget alone,
    /// without bubbling, only when its answer was "enabled".
    Edit(crate::action::registry::EditRole),
    /// An assistive technology asked to scroll (AccessKit's scroll actions, F2.09d): a scroll
    /// area moves its content by a line (`page == false`) or by a viewport (`page == true`).
    Scroll {
        /// Which way the *view* moves (`Down` shows what is below, as a scroll bar's arrow).
        direction: ScrollDirection,
        /// A whole viewport instead of a line.
        page: bool,
    },
}

/// Which way a view moves when it scrolls (F2.09d): `Down` shows what is further down, so the
/// content itself moves up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollDirection {
    /// Towards the top of the content.
    Up,
    /// Towards the bottom of the content.
    Down,
    /// Towards the left edge of the content.
    Left,
    /// Towards the right edge of the content.
    Right,
}

/// What a change of a widget asks the interface to redo for it: record it again (its look), lay it
/// out again (its size or place, which also records it), or rebuild its accessible node.
///
/// Named fields instead of three anonymous `bool`s (sixth codebase review, P2.1): a call such as
/// `mark(slot, false, false, true)` said nothing at the call site. O(1), `Copy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[must_use = "what the interface must redo for the widget: ignoring it leaves it stale"]
pub(crate) struct Refresh {
    /// Record the widget again: its look changed.
    pub(crate) record: bool,
    /// Lay the widget out again: its size or place may have changed (implies `record`).
    pub(crate) layout: bool,
    /// Rebuild its accessible node: what assistive technologies read changed.
    pub(crate) access: bool,
}

impl Refresh {
    /// Nothing to redo.
    pub(crate) const NOTHING: Self = Self {
        record: false,
        layout: false,
        access: false,
    };

    /// Only its look: record it again.
    pub(crate) const RECORD: Self = Self {
        record: true,
        ..Self::NOTHING
    };

    /// Only its accessible node.
    pub(crate) const ACCESS: Self = Self {
        access: true,
        ..Self::NOTHING
    };

    /// Everything: look, layout and accessible node.
    pub(crate) const EVERYTHING: Self = Self {
        record: true,
        layout: true,
        access: true,
    };
}

/// What a widget needs to record its segment: its rectangle, its focus, the theme's spacing.
#[derive(Debug, Clone, Copy)]
pub struct RecordCx {
    /// The widget's rectangle from the last layout, logical pixels of the window.
    pub rect: Rect,
    /// `true` when the widget has the keyboard focus (it draws its focus ring, ADR-0045 WA4).
    pub focused: bool,
    /// `true` when the widget **or a widget inside it** has the keyboard focus (F2.21c2b1,
    /// ADR-0064 KS6): a scroll area draws the ring of a content too large to show its own
    /// ([`crate::ScrollArea::ring_for_content`]).
    pub holds_focus: bool,
    /// `true` when the focus came from the keyboard, an assistive technology or the application,
    /// `false` when a press of the pointer gave it (F2.21c2b1): the browsers' `:focus-visible`.
    /// The same for every widget of a frame; most widgets ignore it and draw their ring on
    /// [`RecordCx::focused`].
    pub focus_visible: bool,
    /// The spacing of the theme's density.
    pub spacing: Spacing,
    /// The theme's shape tokens (corner radius, line width, focus width).
    pub shape: Shape,
    /// The widget's own pictures in the display list's image store, in the order its last
    /// [`Widget::take_images`] gave them; `None` past their number (F2.12b3a, a precision of
    /// ADR-0045 approved by the owner on 2026-11-26). At most [`MAX_WIDGET_IMAGES`].
    pub images: [Option<ImageId>; MAX_WIDGET_IMAGES],
}

/// How many pictures one widget may own (F2.12b3a): the colour picker needs four (its square,
/// its hue strip, its transparency strip, its two swatches as one picture); a fixed array keeps
/// [`RecordCx`] `Copy`-sized and free of lifetimes.
pub const MAX_WIDGET_IMAGES: usize = 4;

/// One widget of the interface (ADR-0045 WA1, WB3). `M` is the application's message type
/// (WA7). Containers are widgets too.
///
/// The default methods that ignore their parameters write `let _ = (cx, rect);` rather than
/// naming them `_cx`, `_rect`: the names are part of the trait's documentation and of what an
/// editor proposes to whoever implements it, so they stay clean (sixth codebase review, P2.2,
/// dropped by the owner for this reason).
pub trait Widget<M>: AsAny + std::fmt::Debug {
    /// The size the widget wants within `constraints` (the answer is brought inside them by the
    /// caller anyway). A container measures its children through `cx`.
    fn measure(&mut self, cx: &mut LayoutCx<'_, M>, constraints: Constraints) -> Size;

    /// Places the children inside `rect` (the widget's own rectangle, already stored). Leaves do
    /// nothing.
    fn arrange(&mut self, cx: &mut LayoutCx<'_, M>, rect: Rect) {
        let _ = (cx, rect);
    }

    /// Records the widget's segment: its own drawing, not its children's (they have their own
    /// segments, WA6). A widget that draws nothing records nothing.
    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>);

    /// New pictures for the widget, when they changed since it last gave them (F2.12b3a, a
    /// precision of ADR-0039 D4 and ADR-0045 approved by the owner on 2026-11-26). `None` (the
    /// default, and the answer whenever nothing changed) keeps the pictures it has.
    ///
    /// # How it works
    /// The theme's tokens are the only colours of the drawing (ADR-0039 D3); the only other
    /// pixels are pictures, which live in the display list's store (D4). A widget that must show
    /// colours of its own (a colour picker's gradients) makes them as pictures: it keeps their
    /// pixels and a "changed" flag, asks to be recorded again ([`EventCx::request_record`]) when
    /// they change, and answers them here. Just before recording the widget, the interface takes
    /// them, puts each in the store (in place of the widget's earlier picture of the same index,
    /// [`DisplayList::replace_image`](crate::DisplayList::replace_image), or as a new one) and
    /// hands their ids to [`Widget::record`] in [`RecordCx::images`]; the widget draws them with
    /// [`Recorder::image`](crate::Recorder::image). Pictures beyond [`MAX_WIDGET_IMAGES`] are
    /// ignored; fewer than before free the rest. They are freed when the widget is removed.
    ///
    /// # Cost
    /// Asked only of a widget being recorded, so a widget without pictures pays one call per
    /// recording, never one per frame.
    fn take_images(&mut self) -> Option<Vec<Image>> {
        None
    }

    /// Handles an event; `Handled::No` lets it bubble to the parent (WB7). The default ignores
    /// everything.
    fn event(&mut self, cx: &mut EventCx<'_, M>, event: &WidgetEvent<'_>) -> Handled {
        let _ = (cx, event);
        Handled::No
    }

    /// `true` if the widget takes the keyboard focus (Tab stops at it, a click focuses it).
    fn focusable(&self) -> bool {
        false
    }

    /// The widget's role for assistive technologies (ADR-0045 WA5, WC2); a container by default.
    fn access_role(&self) -> AccessRole {
        AccessRole::Group
    }

    /// What the widget tells assistive technologies besides its role: its name, its state, its
    /// value. Nothing by default.
    fn access_info(&self, info: &mut AccessInfo) {
        let _ = info;
    }

    /// Where a focusable container sits in the Tab order among its own children (F2.09d): `None`
    /// (the default) puts it before them, as tree order does; `Some(k)` puts it after its child
    /// `k`. A splitter answers `Some(0)`, so Tab goes from the first pane to the divider and then
    /// into the second pane, as the reader sees them.
    fn tab_after_child(&self) -> Option<usize> {
        None
    }

    /// The rectangle the widget's **children** may be seen in, logical pixels of the window, or
    /// `None` when they are not clipped (F2.09d, choice WF1). A scroll area answers its viewport:
    /// the interface then clips its descendants' drawing to it and ignores the pointer outside
    /// it. Read after every layout, so a widget answers from what its last `arrange` stored.
    fn child_clip(&self) -> Option<Rect> {
        None
    }

    /// Scrolls so that `target` (a descendant's rectangle, logical pixels of the window) comes
    /// into view, and answers how far the content moved (positive: right and down); zero when it
    /// did not move or the widget does not scroll (the default). Called by the interface when the
    /// keyboard focus moves to a hidden widget (WF5), from the innermost scroll area outwards. A
    /// widget that moves its content must lay it out again: the interface arranges it again when
    /// the answer is not zero.
    fn scroll_into_view(&mut self, target: Rect) -> Point {
        let _ = target;
        Point::default()
    }

    /// The part of the widget, laid out in `rect`, to bring into view when it gets the focus or is
    /// asked for (F2.22e2); all of it by default. A widget that may be longer than the area it
    /// scrolls in answers where the user is in it: a list, its selected row. Without this, Tab
    /// onto a long list went back to its first rows and left the selected one out of sight.
    fn focus_part(&self, rect: Rect) -> Rect {
        rect
    }

    /// The shape the pointer should take at `point` (logical pixels of the window), or `None`
    /// (the default) to let the parent decide (F2.09e, a precision of ADR-0045 WA3).
    ///
    /// # How the interface asks
    /// - While nothing captures the pointer, it asks the **hovered** widget first and then its
    ///   ancestors, up to the root (or to the open modal layer's root), until one answers
    ///   `Some`: the same bubbling as the pointer's events (WB7). Nobody answering means the
    ///   ordinary arrow. So a widget answers only for the parts of itself that want a shape: the
    ///   splitter answers over its divider's band and `None` elsewhere, and a pane's widgets
    ///   that answer nothing get the arrow, not the splitter's resize shape.
    /// - While a widget **captures** the pointer (a drag), only that widget is asked, wherever
    ///   the pointer is, even outside the widget or the window: the shape of a drag stays the
    ///   same from press to release. `None` then means the arrow.
    /// - Over the part of the window that an open modal layer blocks (WB9), nobody is asked.
    ///
    /// # Rules for implementers
    /// Answer from what the last `arrange` stored (rectangles, state), with no allocation: the
    /// question comes after every input event. A disabled widget answers `None`, whatever it
    /// would ask for when enabled, so the parent's shape (usually the arrow) shows: a shape
    /// promises an action, and a disabled widget has none to offer.
    fn pointer_shape(&self, point: Point) -> Option<PointerShape> {
        let _ = point;
        None
    }

    /// `true` if the widget draws an **overlay**: a second, small segment of its own, recorded
    /// right after its main segment and drawn on top of it, that the widget can re-record alone
    /// ([`EventCx::request_overlay`]), so that a tiny change redraws only a tiny area (F2.10b2, a
    /// precision of ADR-0045 WA6). The text field's caret is its overlay: a blink damages the
    /// caret's 2 × 20 pixels, not the whole field (ADR-0047 TF8). `false` by default; asked only
    /// when the widget is recorded, so it costs nothing to the widgets without one.
    ///
    /// # Why the overlay is recorded with the main segment
    /// Segments are drawn in the order they were **first** recorded (ADR-0039 D1). Recording the
    /// overlay (even empty) at the same moment as the main segment puts it right after it, below
    /// every widget recorded later (a dialog opened afterwards covers the caret, as it should);
    /// an overlay first recorded at a later blink would land on top of everything.
    fn has_overlay(&self) -> bool {
        false
    }

    /// Records the widget's overlay (see [`Widget::has_overlay`]), with the same context and the
    /// same clip as its main segment. Nothing by default.
    fn record_overlay(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        let _ = (cx, recorder);
    }

    /// `true` if the widget takes typed text while it has the focus (ADR-0047 TF5): a text field
    /// that is enabled. The interface reports it ([`Ui::text_input`](crate::Ui::text_input)) and
    /// the window turns the system's input method on exactly while the focused widget answers
    /// `true`, so Japanese, Chinese or Korean input (and, on macOS, dead keys) works in text
    /// fields and nowhere else: single-key shortcuts elsewhere keep their keys. `false` by
    /// default.
    ///
    /// Asked after every event, so answer from stored state, without allocating.
    fn accepts_text(&self) -> bool {
        false
    }

    /// Where the text being typed is, logical pixels of the window, for the input method's
    /// candidate window (ADR-0047 TF6): a text field answers its caret's rectangle, or the
    /// composition's while one is shown. Asked only when [`Widget::accepts_text`] answers
    /// `true`; `None` (the default) means the widget's whole rectangle. The window passes it on
    /// whenever it changes, so the candidates open beside the caret and follow it.
    ///
    /// Asked after every event, so answer from what the last `arrange` stored, without
    /// allocating.
    fn ime_area(&self) -> Option<Rect> {
        None
    }

    /// The text of the widget's tooltip, or `None` (the default) for no tooltip (F2.11c, ADR-0048
    /// AM14). The interface asks the hovered widget and then its ancestors, up to the first that
    /// answers, while the pointer rests: the tooltip appears after 500 ms with this text, and
    /// changes nothing else. Today a label, a button or a toggle answers its whole text while it
    /// is drawn shortened with an ellipsis (F2.09f), and `None` when the whole text shows; the
    /// controls tied to an action will add its name and shortcut (F2.11d).
    ///
    /// Asked at every pointer move over the widget, so answer from stored state, without
    /// allocating. The text must already be localised (CLAUDE.md §7).
    fn tooltip(&self) -> Option<&str> {
        None
    }

    /// Whether this widget draws a ring for a focus **inside** it (F2.21c2b1,
    /// [`RecordCx::holds_focus`]): a scroll area around a content too large to show its own
    /// ([`crate::ScrollArea::ring_for_content`]). The interface records such a widget again when
    /// the focus enters or leaves it, or turns visible or not; other ancestors are left alone (their
    /// segments and accessibility nodes do not change). `false` by default; answer from stored
    /// state.
    fn rings_focus_within(&self) -> bool {
        false
    }

    /// Whether this widget draws **its own** ring by the browsers' rule, reading
    /// [`RecordCx::focus_visible`] (F2.21c2b1, ADR-0064 KS6). When the focus turns visible or not
    /// on the same widget, the interface records the focused widget again only if it answers
    /// `true` here: the others draw their ring on [`RecordCx::focused`], which did not change, so
    /// recording them would repaint and resend an accessibility node for nothing (a click on an
    /// already focused text field cost +275 000 instructions in the `context_menu_open` benchmark
    /// before this hook). `false` by default; answer from stored state.
    fn reads_focus_visible(&self) -> bool {
        false
    }

    /// The context of shortcuts this widget opens (ADR-0048 AM3): a view's root answers its
    /// context (*Notation*, *DAW*), everything else `None` (the default). A key no widget handled
    /// is looked up in the contexts met from the focused widget up to the root, innermost first,
    /// and in [`Context::GLOBAL`](crate::Context::GLOBAL) last.
    ///
    /// Asked for every such key, for each ancestor of the focused widget: answer from stored
    /// state.
    fn context(&self) -> Option<crate::Context> {
        None
    }

    /// Whether this widget, while focused, carries out the standard editing action `role`
    /// itself (ADR-0048 AM13): `Some(true)` when it can now (it then gets
    /// [`WidgetEvent::Edit`]), `Some(false)` when it takes the action but cannot do it now (Copy
    /// with nothing selected, Undo with an empty local history: the action is disabled and does
    /// **not** fall through to the document), `None` when the action is not its business (the
    /// default): the application then runs it.
    ///
    /// Asked when such an action runs and when its state is read (the menus, F2.11d2): answer
    /// from stored state, without allocating.
    fn edit_state(&self, role: crate::EditRole) -> Option<bool> {
        let _ = role;
        None
    }

    /// The widget's context menu, or `None` (the default) for none (F2.11d2a, ADR-0048 AM12).
    /// The interface asks the widget under a secondary click (and then its ancestors, up to the
    /// first that answers), or the focused widget for the Menu key, Shift+F10 and an assistive
    /// technology's request, and opens the menu: under the pointer for a click, at the widget for
    /// the keyboard. The text field answers the standard editing items the application gave it.
    ///
    /// Asked only when a context menu is about to open (and, for the accessibility tree, when
    /// the widget's node is built): it may answer stored state; the interface copies the model.
    fn context_menu(&self) -> Option<&crate::MenuModel> {
        None
    }
}

/// What a widget asked about its wake-up while handling an event ([`EventCx::request_wakeup`],
/// [`EventCx::cancel_wakeup`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum WakeRequest {
    /// Nothing: a pending wake-up stays as it was.
    Keep,
    /// Wake the widget at this time (replacing a pending wake-up: a widget has at most one).
    At(Instant),
    /// Drop the pending wake-up, if any.
    Cancel,
}

/// What a widget can do while handling an event (WB6): send messages to the application and ask
/// the tree for work. Collected by the router, which applies it after the call.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "five independent requests a widget may make in any combination (lay out, record, \
              focus, arrange, overlay); a bit set would only hide them"
)]
pub struct EventCx<'a, M> {
    /// The widget receiving the event.
    pub(crate) id: WidgetId,
    /// Its rectangle from the last layout.
    pub(crate) rect: Rect,
    /// The application's message queue.
    pub(crate) messages: &'a mut Vec<M>,
    /// Lay this widget out again (its size may have changed).
    pub(crate) relayout: bool,
    /// Record this widget again (its look changed).
    pub(crate) rerecord: bool,
    /// Give this widget the focus.
    pub(crate) focus: bool,
    /// Arrange this widget's children again, without measuring anything (F2.09d: a scroll area
    /// whose offset changed, a splitter whose divider moved; their own size is the same).
    pub(crate) rearrange: bool,
    /// The modifiers held when the event arrived (ADR-0046 V3: the fine adjustment).
    pub(crate) modifiers: Modifiers,
    /// Record this widget's overlay again ([`Widget::has_overlay`]), without its main segment.
    pub(crate) overlay: bool,
    /// The time of the frame the event belongs to ([`Ui::advance`](crate::Ui::advance)).
    pub(crate) now: Instant,
    /// What the widget asked about its wake-up.
    pub(crate) wakeup: WakeRequest,
    /// The interface's clipboard (ADR-0047 TF12).
    pub(crate) clipboard: &'a mut dyn ClipboardSource,
    /// Which texts are not words ([`Ui::set_not_words`](super::ui::Ui::set_not_words)).
    pub(crate) not_words: fn(&str) -> bool,
    /// End the input method's composition ([`EventCx::reset_ime`]).
    pub(crate) ime_reset: bool,
    /// What the widget asks of the window ([`EventCx::request_window`]), if anything.
    pub(crate) window: Option<crate::WindowRequest>,
    /// The widget asked to close the dialog it is in ([`EventCx::close_dialog`]).
    pub(crate) close_dialog: bool,
    /// The widget asked to open or close its list of values ([`EventCx::open_choices`],
    /// [`EventCx::close_choices`]).
    pub(crate) choices: Option<ChoicesRequest>,
    /// Whether the caret blinks ([`Ui::set_caret_blink`](crate::Ui::set_caret_blink)).
    pub(crate) caret_blink: bool,
    /// The modifier of fine adjustment ([`Ui::set_fine_modifier`](crate::Ui::set_fine_modifier)).
    pub(crate) fine_modifier: crate::FineModifier,
    /// A part of this widget to bring into view ([`EventCx::request_reveal`]), if asked.
    pub(crate) reveal: Option<Rect>,
}

/// What a widget asked about its list of values (F2.12a4a): a drop-down opens it below itself
/// or closes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ChoicesRequest {
    /// Open this menu of choices below the widget, owned by it; with the first value highlighted
    /// when it was opened from the keyboard.
    Open {
        /// The values ([`MenuItem::Choice`](crate::MenuItem) items).
        model: crate::MenuModel,
        /// Opened from the keyboard.
        from_keyboard: bool,
    },
    /// Close every open menu (the drop-down was pressed again while its list was open).
    Close,
}

impl<M> EventCx<'_, M> {
    /// The clipboard (ADR-0047 TF12, F2.10c1): the system's when the window handed one to the
    /// application, otherwise one in the program's memory. A text field copies to it and pastes
    /// from it; reading can block for a moment, so it is asked only on a user's paste.
    pub fn clipboard(&mut self) -> &mut dyn ClipboardSource {
        self.clipboard
    }

    /// The words on the clipboard, for a field to paste (F2C.01c): `None` when it is empty, cannot be
    /// read, or holds a text that is not words but the application's own data
    /// ([`Ui::set_not_words`](super::ui::Ui::set_not_words)). O(text), plus the clipboard's answer.
    pub fn clipboard_words(&mut self) -> Option<String> {
        let text = self.clipboard.read_text().ok().flatten()?;
        (!(self.not_words)(&text)).then_some(text)
    }

    /// The widget receiving the event.
    #[must_use]
    pub const fn id(&self) -> WidgetId {
        self.id
    }

    /// The widget's rectangle from the last layout (to know whether a release happened over it).
    #[must_use]
    pub const fn rect(&self) -> Rect {
        self.rect
    }

    /// The modifiers held when the event arrived: a value control adjusts finely while the
    /// primary modifier is held (ADR-0046 V3), also for pointer events, which carry no modifiers.
    #[must_use]
    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// Closes the dialog this widget is in (ADR-0050 DG2), after the event: a dialog's button
    /// sends its message and closes the dialog with it. The interface closes the innermost dialog
    /// that contains the widget at the end of the input; nothing happens outside a dialog.
    pub const fn close_dialog(&mut self) {
        self.close_dialog = true;
    }

    /// Opens `model`, a list of values ([`MenuModel::choice`](crate::MenuModel::choice)), below
    /// this widget and owned by it (F2.12a4a): the interface's menus then take the keys and the
    /// pointer, and the chosen value comes back as [`WidgetEvent::Chosen`]; a list closed without
    /// a choice comes back as [`WidgetEvent::MenuClosed`]. With `from_keyboard` the value marked
    /// as in use, or the first, is highlighted at once.
    pub fn open_choices(&mut self, model: crate::MenuModel, from_keyboard: bool) {
        self.choices = Some(ChoicesRequest::Open {
            model,
            from_keyboard,
        });
    }

    /// Closes the open menus (a drop-down pressed again while its list is open, F2.12a4a). Its
    /// owner is not told: it asked.
    pub fn close_choices(&mut self) {
        self.choices = Some(ChoicesRequest::Close);
    }

    /// The modifier of fine adjustment the user chose (ADR-0046 V3, F2.12a4b1).
    #[must_use]
    pub const fn fine_modifier(&self) -> crate::FineModifier {
        self.fine_modifier
    }

    /// `true` while the modifier of fine adjustment is held (ADR-0046 V3): a value control then
    /// moves one step and drags a tenth as fast.
    #[must_use]
    pub const fn fine(&self) -> bool {
        self.modifiers.holds(self.fine_modifier)
    }

    /// Whether a text caret blinks (ADR-0047 TF8): the user's choice in the Preferences
    /// ([`Ui::set_caret_blink`](crate::Ui::set_caret_blink), F2.12a4a). `true` by default.
    #[must_use]
    pub const fn caret_blink(&self) -> bool {
        self.caret_blink
    }

    /// Sends `message` to the application (WA7), after the event.
    pub fn emit(&mut self, message: M) {
        self.messages.push(message);
    }

    /// Asks the tree to lay this widget out again (and record it).
    pub const fn request_layout(&mut self) {
        self.relayout = true;
        self.rerecord = true;
    }

    /// Asks the tree to record this widget again (its look changed, not its size).
    pub const fn request_record(&mut self) {
        self.rerecord = true;
    }

    /// Asks the tree to **arrange** this widget again in the rectangle it already has (and to
    /// record it): its children move, but its own size did not change, so nothing above it is
    /// measured again (F2.09d). Cheaper than [`EventCx::request_layout`], which measures the
    /// widget and its ancestors again: a scroll area that scrolls, a splitter whose divider moves.
    pub const fn request_arrange(&mut self) {
        self.rearrange = true;
        self.rerecord = true;
    }

    /// Asks for the keyboard focus.
    pub const fn request_focus(&mut self) {
        self.focus = true;
    }

    /// Asks the scroll areas around this widget to bring `rect` (logical pixels of the window,
    /// usually a part of [`EventCx::rect`]) into view, as Tab does for a whole widget (WF5;
    /// F2.12c1): a list whose selection moved from the keyboard reveals the selected row. The
    /// last request of an event wins.
    pub const fn request_reveal(&mut self, rect: Rect) {
        self.reveal = Some(rect);
    }

    /// Asks the tree to record this widget's **overlay** again, and only it
    /// ([`Widget::has_overlay`]): the caret blinked. A widget without an overlay asking this
    /// changes nothing.
    pub const fn request_overlay(&mut self) {
        self.overlay = true;
    }

    /// The time of the frame this event belongs to: the last time the window gave the interface
    /// with [`Ui::advance`](crate::Ui::advance) (F2.10b2, a precision of ADR-0040 W2).
    ///
    /// # Why widgets never read the clock themselves
    /// So that every behaviour in time (a caret's blink, its stop after 10 s) is tested with
    /// made-up times, without waiting and without a window: the tests advance the interface's
    /// time as they like, the window advances it with the real clock. One time per frame also
    /// means two widgets reacting to the same frame agree on what "now" is.
    #[must_use]
    pub const fn now(&self) -> Instant {
        self.now
    }

    /// Asks to receive [`WidgetEvent::WakeUp`] at `at` (or at the first frame after it),
    /// replacing this widget's pending wake-up if it had one: a widget has at most one. The
    /// window sleeps until the earliest wake-up of all its widgets
    /// ([`Ui::next_wakeup`](crate::Ui::next_wakeup)) and is never woken for nothing: without
    /// wake-ups it waits for the next input event (frames on demand, ADR-0040 W2).
    pub const fn request_wakeup(&mut self, at: Instant) {
        self.wakeup = WakeRequest::At(at);
    }

    /// Drops this widget's pending wake-up, if any (a field that lost the focus stops blinking).
    pub const fn cancel_wakeup(&mut self) {
        self.wakeup = WakeRequest::Cancel;
    }

    /// Asks the window to end the input method's composition in progress (ADR-0047 TF6, choice
    /// D3 of F2.10c2): a click inside a text field while a composition is shown moves the caret,
    /// and the composition, which belongs to the old place, must end. The window turns the input
    /// method off and on again; what happens to the composition is the platform's choice (most
    /// input methods commit it, some drop it), which is what other programs do too. The widget
    /// drops its own copy of the composition at once: a `Commit` that follows is inserted at the
    /// new caret.
    pub const fn reset_ime(&mut self) {
        self.ime_reset = true;
    }

    /// Asks the window for `request` after the event (ADR-0049 TB6, F2.11b2): our title bar
    /// moves, maximises, minimises or closes the window this way. The interface queues it and the
    /// application hands it to the window ([`Ui::take_window_request`](crate::Ui)), which carries
    /// it out right after the event, while the press it belongs to is still the latest (dragging
    /// needs that). A second request in the same event replaces the first.
    pub const fn request_window(&mut self, request: crate::WindowRequest) {
        self.window = Some(request);
    }
}

/// One slot of the arena.
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "four independent marks of what a slot must redo (layout, record, overlay, \
              accessibility), each cleared by a different pass; a bit set would only hide them"
)]
pub(crate) struct Slot<M> {
    /// The widget's ID.
    pub(crate) id: WidgetId,
    /// The widget; `None` only while it is being called (see the module documentation).
    pub(crate) widget: Option<Box<dyn Widget<M>>>,
    /// The parent's slot; `None` for the root.
    pub(crate) parent: Option<usize>,
    /// The children's slots, in order (later ones are drawn on top and hit first).
    pub(crate) children: Vec<usize>,
    /// How the parent lays this widget out.
    pub(crate) props: LayoutProps,
    /// The rectangle from the last layout.
    pub(crate) rect: Rect,
    /// Where the widget can be seen: the intersection of its ancestors' [`Widget::child_clip`],
    /// logical pixels of the window, `None` when no ancestor clips (F2.09d). Brought up to date
    /// by every frame's recording walk; its drawing is clipped to it and the pointer outside it
    /// does not reach the widget.
    pub(crate) clip: Option<Rect>,
    /// The last measure: its constraints and the answer.
    pub(crate) measured: Option<(Constraints, Size)>,
    /// Must be measured and arranged again.
    pub(crate) needs_layout: bool,
    /// Must be recorded again.
    pub(crate) needs_record: bool,
    /// Its overlay alone must be recorded again ([`Widget::has_overlay`]); implied by
    /// `needs_record`, which records both.
    pub(crate) needs_overlay: bool,
    /// Its accessibility node must be sent again (WC3).
    pub(crate) needs_access: bool,
    /// The display-list layer its segments go into (F2.11c, a precision of ADR-0039 D1): 0 for
    /// the main interface, the popup's layer for a popup's widgets. Inherited from the parent at
    /// insertion; a popup's root is given its layer when the popup opens.
    pub(crate) layer: u32,
}

/// The arena (WB2).
#[derive(Debug)]
pub(crate) struct WidgetTree<M> {
    /// The slots; `None` for a free one.
    pub(crate) slots: Vec<Option<Slot<M>>>,
    /// Free slots to reuse.
    free: Vec<usize>,
    /// From an ID to its slot.
    index: HashMap<WidgetId, usize, BuildHasherDefault<KeyHasher>>,
    /// The next ID's number.
    next: u64,
    /// The spacing of the theme's density, for layout.
    pub(crate) spacing: Spacing,
    /// The theme's shape tokens: read when recording (WC8), and at layout by the few widgets
    /// whose size depends on them (the splitter's band holds its focus ring inside, so its
    /// thickness follows the focus width). Kept here only, so layout and recording never see two
    /// different copies.
    pub(crate) shape: Shape,
    /// The bundled faces, for the widgets that lay text out (WC7).
    pub(crate) faces: Faces,
    /// The shaper those widgets share (its working memory is reused, ADR-0044 TX9).
    pub(crate) shaper: Shaper,
    /// The theme's text tokens.
    pub(crate) typography: Typography,
    /// Grows each time the text tokens change, so widgets know their laid-out texts are stale.
    pub(crate) text_generation: u64,
}

impl<M: 'static> WidgetTree<M> {
    /// A tree whose root is `root` (slot 0).
    pub(crate) fn new(
        root: Box<dyn Widget<M>>,
        spacing: Spacing,
        shape: Shape,
        faces: Faces,
        typography: Typography,
    ) -> Self {
        let mut tree = Self {
            slots: Vec::new(),
            free: Vec::new(),
            index: HashMap::default(),
            next: 1,
            spacing,
            shape,
            faces,
            shaper: Shaper::new(),
            typography,
            text_generation: 0,
        };
        tree.insert(None, root, LayoutProps::default());
        tree
    }

    /// The slot of `id`.
    pub(crate) fn slot_of(&self, id: WidgetId) -> Option<usize> {
        self.index.get(&id).copied()
    }

    /// The slot at `index`.
    pub(crate) fn slot(&self, index: usize) -> Option<&Slot<M>> {
        self.slots.get(index).and_then(Option::as_ref)
    }

    /// The slot at `index`, mutably.
    pub(crate) fn slot_mut(&mut self, index: usize) -> Option<&mut Slot<M>> {
        self.slots.get_mut(index).and_then(Option::as_mut)
    }

    /// Inserts a widget as the last child of `parent` (or as the root); returns its slot.
    pub(crate) fn insert(
        &mut self,
        parent: Option<usize>,
        widget: Box<dyn Widget<M>>,
        props: LayoutProps,
    ) -> usize {
        // IDs never repeat: the counter only grows. u64 cannot run out in practice (a new widget
        // every nanosecond for 584 years); saturating keeps the code panic-free regardless.
        let id = WidgetId(NonZeroU64::new(self.next).unwrap_or(NonZeroU64::MIN));
        self.next = self.next.saturating_add(1);
        let slot = Slot {
            id,
            widget: Some(widget),
            parent,
            children: Vec::new(),
            props,
            rect: Rect::EMPTY,
            clip: None,
            measured: None,
            needs_layout: true,
            needs_record: true,
            needs_overlay: false,
            needs_access: true,
            // A child draws in its parent's layer; a root (the main one, or a popup's before the
            // interface gives it its layer) in the main one.
            layer: parent
                .and_then(|parent| self.slot(parent))
                .map_or(0, |parent| parent.layer),
        };
        let index = if let Some(index) = self.free.pop() {
            if let Some(place) = self.slots.get_mut(index) {
                *place = Some(slot);
            }
            index
        } else {
            self.slots.push(Some(slot));
            self.slots.len() - 1
        };
        self.index.insert(id, index);
        if let Some(parent) = parent
            && let Some(parent) = self.slot_mut(parent)
        {
            parent.children.push(index);
            // Its list of children changed: its accessibility node too (WC3).
            parent.needs_access = true;
        }
        self.invalidate_layout(index);
        index
    }

    /// Removes the subtree at `index`; returns the IDs removed (their segments must go too).
    pub(crate) fn remove(&mut self, index: usize, removed: &mut Vec<WidgetId>) {
        let parent = self.slot(index).and_then(|slot| slot.parent);
        if let Some(parent) = parent {
            if let Some(slot) = self.slot_mut(parent) {
                slot.children.retain(|&child| child != index);
                slot.needs_access = true;
            }
            self.invalidate_layout(parent);
        }
        // Depth first over the subtree, with an explicit stack (no recursion depth limit).
        let mut stack = vec![index];
        while let Some(current) = stack.pop() {
            if let Some(slot) = self.slots.get_mut(current).and_then(Option::take) {
                stack.extend(slot.children.iter().copied());
                self.index.remove(&slot.id);
                removed.push(slot.id);
                self.free.push(current);
            }
        }
    }

    /// Marks `index` and its ancestors as needing layout (WA2's upward invalidation).
    pub(crate) fn invalidate_layout(&mut self, index: usize) {
        let mut current = Some(index);
        while let Some(at) = current {
            let Some(slot) = self.slot_mut(at) else {
                break;
            };
            if slot.needs_layout && at != index {
                // Already marked from here up by an earlier invalidation.
                break;
            }
            slot.needs_layout = true;
            current = slot.parent;
        }
    }

    /// Measures the widget at `index` (WA2's first pass), from the cache when it is clean and the
    /// constraints did not change.
    pub(crate) fn measure(&mut self, index: usize, constraints: Constraints) -> Size {
        let Some(slot) = self.slot_mut(index) else {
            return Size::ZERO;
        };
        if !slot.needs_layout
            && let Some((last, size)) = slot.measured
            && last == constraints
        {
            return size;
        }
        let Some(mut widget) = slot.widget.take() else {
            return Size::ZERO;
        };
        let answer = {
            let mut cx = LayoutCx { tree: self, index };
            widget.measure(&mut cx, constraints)
        };
        let size = constraints.constrain(answer);
        if let Some(slot) = self.slot_mut(index) {
            slot.widget = Some(widget);
            if slot.measured.map(|(_, old)| old) != Some(size) {
                slot.needs_record = true;
            }
            slot.measured = Some((constraints, size));
            // Measured again: the next arrange must run even if the rectangle is the same.
            slot.needs_layout = true;
        }
        size
    }

    /// Arranges the widget at `index` in `rect` (WA2's second pass): skipped when it is clean and
    /// its rectangle did not change.
    pub(crate) fn arrange(&mut self, index: usize, rect: Rect) {
        let Some(slot) = self.slot_mut(index) else {
            return;
        };
        if !slot.needs_layout && slot.rect == rect {
            return;
        }
        if slot.rect != rect {
            slot.rect = rect;
            slot.needs_record = true;
        }
        let Some(mut widget) = slot.widget.take() else {
            return;
        };
        {
            let mut cx = LayoutCx { tree: self, index };
            widget.arrange(&mut cx, rect);
        }
        if let Some(slot) = self.slot_mut(index) {
            slot.widget = Some(widget);
            slot.needs_layout = false;
        }
    }

    /// Arranges the widget at `index` again in the rectangle it already has (F2.09d,
    /// [`EventCx::request_arrange`]): its `arrange` runs even though the rectangle did not
    /// change, so it can move its children (a new scroll offset, a moved divider).
    ///
    /// # Why the flag is set on this slot alone
    /// The slot is marked as needing layout only for the duration of the call (`arrange` clears
    /// it at the end), and its ancestors are not marked: its own size did not change, so they
    /// have nothing to redo. The invariant `invalidate_layout` relies on ("a marked slot has its
    /// ancestors marked") therefore holds again as soon as this returns.
    ///
    /// # Complexity
    /// O(descendants whose rectangle changes): each one is arranged and marked for recording.
    pub(crate) fn rearrange(&mut self, index: usize) {
        let Some(slot) = self.slot_mut(index) else {
            return;
        };
        let rect = slot.rect;
        slot.needs_layout = true;
        slot.needs_record = true;
        self.arrange(index, rect);
    }

    /// The child slot `child` of `index` (its position among the children).
    fn child(&self, index: usize, child: usize) -> Option<usize> {
        self.slot(index)
            .and_then(|slot| slot.children.get(child))
            .copied()
    }
}

/// What a widget can reach while it is measured or arranged: its children (by position), their
/// props and sizes, and the theme's spacing.
#[derive(Debug)]
pub struct LayoutCx<'a, M> {
    /// The arena.
    tree: &'a mut WidgetTree<M>,
    /// The widget's slot.
    index: usize,
}

impl<M: 'static> LayoutCx<'_, M> {
    /// How many children the widget has.
    #[must_use]
    pub fn child_count(&self) -> usize {
        self.tree
            .slot(self.index)
            .map_or(0, |slot| slot.children.len())
    }

    /// The layout props of child `child` (defaults if there is no such child).
    #[must_use]
    pub fn child_props(&self, child: usize) -> LayoutProps {
        self.tree
            .child(self.index, child)
            .and_then(|slot| self.tree.slot(slot))
            .map_or_else(LayoutProps::default, |slot| slot.props)
    }

    /// Measures child `child` within `constraints`.
    pub fn measure_child(&mut self, child: usize, constraints: Constraints) -> Size {
        match self.tree.child(self.index, child) {
            Some(slot) => self.tree.measure(slot, constraints),
            None => Size::ZERO,
        }
    }

    /// The size child `child` answered at its last measure.
    #[must_use]
    pub fn child_size(&self, child: usize) -> Size {
        self.tree
            .child(self.index, child)
            .and_then(|slot| self.tree.slot(slot))
            .and_then(|slot| slot.measured)
            .map_or(Size::ZERO, |(_, size)| size)
    }

    /// Places child `child` in `rect` and arranges it.
    pub fn place_child(&mut self, child: usize, rect: Rect) {
        if let Some(slot) = self.tree.child(self.index, child) {
            self.tree.arrange(slot, rect);
        }
    }

    /// The spacing of the theme's density (WB10).
    #[must_use]
    pub const fn spacing(&self) -> Spacing {
        self.tree.spacing
    }

    /// The theme's shape tokens (corner radius, line width, focus width), for a widget whose
    /// size depends on them: the splitter's band is made wide enough to hold its focus ring
    /// inside. A change of the focus width lays everything out again ([`Ui::set_theme`]); other
    /// shape changes only record again, so a widget must not size itself on the other tokens
    /// without widening that rule first.
    ///
    /// [`Ui::set_theme`]: super::ui::Ui::set_theme
    #[must_use]
    pub const fn shape(&self) -> Shape {
        self.tree.shape
    }

    /// A number that changes whenever the theme's text tokens change: a widget keeps the number
    /// its text was laid out with, and lays it out again when it differs (ADR-0044 TX9).
    #[must_use]
    pub const fn text_generation(&self) -> u64 {
        self.tree.text_generation
    }

    /// Lays `text` out into `layout` in the theme's style for `family`, `size` and `weight`,
    /// wrapping at `max_width` if given (WC7). The faces and the shaper are the interface's own,
    /// shared by every widget, so laying out allocates nothing once the layout has its capacity.
    ///
    /// # Errors
    /// As [`Shaper::layout`].
    pub fn lay_out_text(
        &mut self,
        text: &str,
        style: (FamilyToken, SizeToken, Weight),
        max_width: Option<f32>,
        layout: &mut TextLayout,
    ) -> Result<(), TextError> {
        let (family, size, weight) = style;
        let style = self.tree.typography.text_style(family, size, weight);
        let tree = &mut *self.tree;
        tree.shaper
            .layout(&tree.faces, text, style, max_width, layout)
    }

    /// Shortens the one-line `text` to `max_width` logical pixels with an ellipsis, into `out`
    /// (step F2.09f, ADR-0045 WJ2). `full` is the layout of the same text in the same style from
    /// [`LayoutCx::lay_out_text`] without a width; `out` is touched only when the text is cut.
    /// Controls go through [`ElidedText`](super::elide::ElidedText), which keeps both layouts.
    ///
    /// # Errors
    /// As [`Shaper::elide`].
    pub(crate) fn elide_text(
        &mut self,
        text: &str,
        style: (FamilyToken, SizeToken, Weight),
        max_width: f32,
        full: &TextLayout,
        out: &mut TextLayout,
    ) -> Result<Elision, TextError> {
        let (family, size, weight) = style;
        let style = self.tree.typography.text_style(family, size, weight);
        let tree = &mut *self.tree;
        tree.shaper
            .elide(&tree.faces, text, style, max_width, full, out)
    }
}
