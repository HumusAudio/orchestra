# ADR-0045 — Widget architecture: a retained tree, our own layout, routed events, AccessKit per widget

- **Status:** Accepted (owner, 2026-11-12; outline WA1–WA8 approved first, then the text). Closes
  decision D12 of SCALETTA (its clipboard part moves to F2.10). Precision of F2.21c2b1 (focus seen from the keyboard, scroll keys): accepted with ADR-0064 (owner, 2026-12-20), at the end.
- **Date:** 2026-11-12
- **Implements:** ADR-0012 (our own interface, no toolkit), ADR-0039 (the segmented display
  list: a widget is a segment), ADR-0040 W5 and W7 (our input events; the AccessKit adapter at
  the preparation point), ADR-0026 §5 (change sets drive the views), ADR-0037 and ADR-0044 TX11
  (widgets draw with theme tokens and text tokens), ADR-0007 (budgets).

## Context

SCALETTA step F2.08 fixes how the interface's pieces are organised before the first widgets
(F2.09) are written: whether widgets are **retained** (objects that live between frames) or
**immediate** (a function that describes the interface again at every event), how they are laid
out, how events reach them, how focus moves, and how each is exposed to assistive technologies
through AccessKit from the start. It is one of the structures that are hard to change later
(SCALETTA §1.3): every widget, panel and view will be written against it.

The decision was taken on measurements. The spike `spikes/widgets` (`RESULTS.md`, 2026-11-12)
built the same settings panel of 198 widgets (66 rows of label, checkbox and button) on our real
display list, text crate and renderer, three ways, and counted instructions (1 ≈ 1 ns on the
reference laptop):

| Case | Retained | Immediate | Immediate + text cache |
|---|---|---|---|
| click on a checkbox, drawing included | **0.17 M** | 33.2 M | 27.2 M |
| pointer onto a button | **0.25 M** | — | 27.2 M |
| click, interface work only | **0.002 M** | 7.26 M | 1.24 M |

An immediate interface re-records every segment at every event, so the display list damages
and redraws the whole panel (≈ 26 M); avoiding that requires comparing each widget's new
recording with the previous one, which is retained state by another name. Without a text cache
it also shapes every text again (≈ 45 000 instructions each). AccessKit updates carry only the
nodes that changed: one with retained widgets, the whole tree with immediate ones.

For layout, `taffy` 0.15.1 (MIT, flexbox and grid, +362 KB) lays the panel out in 1.6 M
instructions (0.31 M after one change), against 3 300 for a fixed column of our own. Facts
checked on crates.io on 2026-11-12: `accesskit` 0.25.2, `accesskit_winit` 0.34.2 and
`accesskit_unix` 0.24.1 are unchanged since ADR-0036 and still on zbus 5.19, so ADR-0038 S7's
exceptions in `deny.toml` stay; `arboard` 3.7.0 is the clipboard candidate for F2.10.

The owner approved the outline WA1–WA8 below on 2026-11-12, then accepted the text the same day.

## Decision

### WA1 — Retained widgets (D12)

The interface is a **tree of widgets that live between frames**. Each widget keeps its state
(checked, hovered, pressed, its text layout, its value), its rectangle from the last layout, and
whether it needs to be laid out or recorded again. An event changes the widgets it concerns;
only those re-record their segment (WA6) and only their AccessKit nodes are sent (WA5).

- **The tree** is an arena owned by the window's application (`WindowApp`, ADR-0040): widgets in
  a vector, each with its parent and its children, found by a `WidgetId` (a non-zero `u64` from
  one counter, never reused, as the model's IDs are, ADR-0022). Removing a widget removes its
  subtree. No reference counting, no interior mutability: the tree is mutated through itself.
- **A widget** implements one trait with five duties: measure (WA2), arrange (WA2), record its
  segment (WA6), handle an event (WA3) and describe its AccessKit node (WA5). Containers (WA2)
  are widgets too.
- **What happens on a frame**: events are handled; widgets that changed size are laid out again
  (WA2); widgets that changed appearance re-record their segment; changed AccessKit nodes are
  sent; the renderer draws the damage (ADR-0039 D5). An idle interface does nothing (ADR-0040 W2).

Rejected:
- **Immediate widgets** (egui's model): 27–33 M instructions per event on the spike's panel
  against 0.17 M, the whole AccessKit tree at every event, and texts that must be cached anyway.
- **A declarative layer with reconciliation** (Elm, iced, Xilem: the application describes the
  interface at every state change and a reconciler updates the retained tree): convenient for
  application code, but a second engine to write and keep correct before the first widget. It can
  be added later **on top of** this retained tree if writing views proves verbose; this ADR does
  not prevent it.

### WA2 — Our own layout: stack, row, column, grid

Layout is ours, in two passes over the tree, both linear:

1. **Measure** (bottom up): each widget answers, for given **constraints** (a minimum and a
   maximum width and height, logical pixels), the size it wants. A text widget measures its
   `TextLayout` (wrapping at the maximum width when it may wrap); a container combines its
   children's answers.
2. **Arrange** (top down): each container gives each child its rectangle.

The containers are **stack** (children on top of each other), **row**, **column** (with spacing,
padding and cross-axis alignment) and **grid** (rows and columns of tracks). Each child or track
has a size rule: **fixed** (pixels), **content** (what the child measures) or **fill** (a share
of the remaining space, by weight). The spacing values come from the density tokens of F2.09.

**Incremental**: a widget whose size may have changed (its text changed, a child was added) marks
itself and its ancestors as needing layout; the next frame measures and arranges only those
paths, and a container whose measured size did not change stops the propagation upwards. Each
widget caches its last constraints and answer. Complexity: O(widgets on the changed paths); a full
layout is O(widgets).

Rejected: **`taffy`** (CSS flexbox and grid): 500 times the cost of a column on the spike's panel
(1.6 M against 3 300), +362 KB, and a generality (CSS's full sizing algorithm) that panels,
inspectors and dialogs do not need. The score and the timeline lay themselves out with their own
engraving and time maps (F2B, F3), not with a widget layout.

### WA3 — Events: hit testing, capture, focus, bubbling

The window's input events (ADR-0040 W5) are routed as follows:

- **Pointer**: the event goes to the **topmost widget under the pointer**, found by walking the
  tree from the root with the rectangles of the last layout, last child first (the one drawn on
  top). Hovering is tracked: when the widget under the pointer changes, the old one gets
  "pointer left" and the new one "pointer entered", so each can re-record its hover state.
- **Capture**: a widget that handles a button press **captures** the pointer until the button is
  released: during a drag (a slider, a scroll bar, a note in the score) it receives every move and
  the release, even outside its rectangle.
- **Keyboard and text input**: they go to the **focused** widget (WA4); a widget that does not
  handle a key lets it **bubble** to its parent, up to the root, where window-level shortcuts are
  handled (their table comes with the menus, F2.11). Text input and IME go to the focused widget
  only (F2.10).
- **Wheel**: to the widget under the pointer, bubbling up to the nearest one that scrolls.

Each handler says whether it handled the event; routing and hit testing allocate nothing.

### WA4 — Focus

One widget at most has the keyboard focus. **Tab** moves it to the next focusable widget in tree
order (depth first, as the reader sees the layout), **Shift+Tab** to the previous one; a click on
a focusable widget focuses it. The focused widget draws a ring with the `focus` colour and the
`focus-width` shape token (ADR-0037). A **modal** subtree (a dialog, F2.12) **traps** the focus:
Tab cycles inside it until it closes, and the focus returns to where it was before it opened.
Focus changes are sent to AccessKit (WA5).

### WA5 — AccessKit: one node per widget, incremental updates

- Every widget is an AccessKit node whose `NodeId` is its `WidgetId` (stable for its life). It
  describes its role, label, value, state (checked, disabled, focused) and bounds; containers list
  their children.
- The first frame sends the whole tree; later frames send **only the nodes that changed** (a
  widget marks its node dirty when its description changes) plus the focus. On the spike's panel
  that is one node per click.
- AccessKit's **actions** (click, focus, set value, scroll) are delivered to the target widget as
  ordinary events, so a screen reader and a mouse go through the same code.
- The `accesskit_winit` adapter is attached at the preparation point of ADR-0040 W7 (window
  created invisible, adapter attached, then shown). It enters the workspace with the first widget
  (F2.09), with `accesskit` 0.25 and `accesskit_winit` 0.34 as ADR-0036 B1 fixed them; ADR-0038
  S7's zbus 5 exceptions stay until AccessKit moves to zbus 6.

### WA6 — One segment per widget

A widget's display-list segment is its `SegmentId`, equal to its `WidgetId`: re-recording one
widget damages only its old and new area (ADR-0039 D1). A container that draws something (a
panel's background, a scroll area's frame) records its own segment, drawn below its children's;
one that only arranges draws nothing. Recording order is tree order, so children are on top of
their parent.

### WA7 — Talking to the application: typed messages, commands, change sets

Widgets do not call application code. A widget that wants something (a button pressed, a value
dragged) **emits a typed message** of the application's own message type; after the event the
application receives the messages in order and acts: changing other widgets, or, for anything
that changes the document, executing a **command** on the model (ADR-0003, ADR-0026). The model's
**change set** of each transaction (ADR-0026 §5) tells the views which widgets to update; views
never compare the model with a copy (CLAUDE.md §1: no duplicated data between views).

Rejected: **callbacks stored in widgets** (closures capturing application state): they need
shared mutable state (`Rc<RefCell<…>>`) across the tree, which makes ownership and testing hard,
and they hide the order in which things happen.

### WA8 — The clipboard is decided in F2.10

The clipboard crate (`arboard` 3.7.0 is the candidate, MIT OR Apache-2.0) is chosen with the text
field in F2.10, where its native dependencies and its behaviour on Wayland can be measured. D12's
clipboard part moves there.

### Theme, text and scale

- A **colour** change of the theme redraws everything without re-recording (ADR-0039 D3); a
  change of the **text tokens** lays every text out again and re-lays out (ADR-0044 TX9); a
  **density** change (F2.09) re-lays out.
- Widgets work in logical pixels; the window's scale is applied by the renderer (ADR-0039 D2).

### Tests and benchmarks (for F2.09)

- **Unit tests** of layout (each container and size rule, constraints, incremental invalidation
  stopping where sizes do not change), hit testing (topmost, overlapping, capture), focus order
  (Tab, Shift+Tab, modal trap), bubbling, and AccessKit updates (whole tree first, then only
  changed nodes).
- **Headless interaction tests**: a panel driven by synthetic input events, checked through its
  display list and pixels, as the screenshots do (ADR-0041).
- **No allocation** while routing an event and re-recording a widget of the same size.
- **Benchmarks** (instruction counts) on a 200-widget panel like the spike's: first frame, click,
  hover, a text change that re-lays out one row; targets from the spike: an event under 0.5 M
  instructions drawing included, far below the 50 ms from input to frame (CLAUDE.md §5).

## Alternatives rejected

See WA1 (immediate; declarative with reconciliation), WA2 (`taffy`), WA7 (callbacks).

## Consequences

- SCALETTA F2.09 builds the widget tree, the layout containers, routing and focus, the AccessKit
  adapter, and the first widgets (label, button, checkbox, switch, slider, scroll area, splitter)
  on this ADR. AccessKit (`accesskit`, `accesskit_winit`) enters the workspace there.
- The demonstration window of ADR-0040 W8 is replaced by real widgets as soon as they exist.
- A declarative layer remains possible later, on top of the retained tree.
- Decision D12 closes on acceptance; the clipboard part moves to F2.10.

## Precisions of the implementation (F2.09a, approved by the owner on 2026-11-12)

Choices WB1–WB11 before coding the core (`orchestra-ui`, `src/widget/`), with two precisions of
this ADR:
- **WB7, pointer events bubble too** (WA3 named keys and the wheel): an unhandled press, release
  or move goes to the parent, up to the root. The widget that handles a press captures the
  pointer, even when it is an ancestor of the widget hit.
- **WB9, a modal layer blocks the pointer outside it** (WA4 named the focus): a click outside an
  open dialog reaches no widget. F2.12 may let some popups (menus) close on such a click.
- **WB10, density** (ADR-0037): one `Density` per theme, comfortable (default) or compact, giving
  the spacing values (control padding 10 / 6; gaps 4, 8, 12, 16 / 2, 4, 8, 12; control height
  28 / 22); `Override::Density` in custom themes; a change re-lays out.
- The arena takes a widget out of its slot to call it (no reference counting); a `WidgetId` is
  never reused and is the widget's `SegmentId`; `Ui<M>` holds the tree, the routing state and the
  message queue (`take_messages`). In a row, a later sibling is measured again when the space left
  for it changes, so incremental layout re-measures the changed widget, its later siblings and
  its ancestors.
- Measured: a click on a 200-widget panel 63 000 instructions with drawing (target 0.5 M); a leaf
  that grows 116 000; a full re-layout 0.86 M.

The owner noted that these values and behaviours can be adjusted later as real panels show.

**F2.09b, WC1–WC10 (approved by the owner on 2026-11-12).** AccessKit 0.25.2 and
`accesskit_winit` 0.34.2 entered the workspace. Widgets describe themselves with our own
`AccessRole` and `AccessInfo`, translated in one file; the tree has a window node (ID 0, named after
the window's title) above the root widget; updates are the whole tree first, then the nodes of
re-recorded or moved widgets and of parents whose children changed; AccessKit's click reaches the
widget as `WidgetEvent::Activate`, its focus request moves the focus. `WindowApp` gained
`access_update` and `access_action` with defaults; the window creates the adapter in the
preparation hook (W7) and sends changes only while an assistive technology listens. `Ui::new` takes
the faces; widgets lay text out through `LayoutCx::lay_out_text`, and a text generation counter
tells them when the theme's text tokens changed. `Label` and `Button` (plain or primary; activation
by a click released over it, Enter, Space or AccessKit; disabled state) are the first widgets.
**Measured:** a click on a real button costs 2.7 M instructions with its three redraws (≈ 0.9 M
each, mostly `tiny-skia` filling and stroking the anti-aliased rounded rectangle), above this ADR's
0.5 M target per event. **The owner chose (F2.09b2) to cache the coverage of rounded rectangles
in the renderer** (ADR-0043, precision of F2.09b2): the click fell to 1.12 M for three redraws,
≈ 0.37 M per event, within the target.

**F2.09c, WD1–WD8 (approved by the owner on 2026-11-12).** `Toggle` (check box and switch, label
inside the control, `fn(bool) -> M`), `Slider` (minimum, maximum, step; drag with capture; arrows,
Page Up/Down, Home/End; `labelled` for its accessible name; `fn(f64) -> M`), a shared focus ring;
AccessKit's increase, decrease and set value (`WidgetEvent::Increment`, `Decrement`, `SetValue`,
`AccessInfo::range`). The demonstration window became a Playback preview of real widgets with six
new catalogue messages (researched, approved, count-in marked for review). A drag move of a slider
costs 0.22 M instructions with drawing, once its coloured track became a fixed cap plus a plain
rectangle and its thumb sits on quarter pixels (0.55 M before: every move was a new shape for the
cache). The commits stay `User-visible: no` (WD7): the demonstration is not in the guides.


**F2.09d, WF1–WF8 (approved by the owner on 2026-11-13).** The scroll area and the splitter.
- **WF1, scrolling without changing coordinates**: rectangles stay in window pixels (WB5). A scroll
  area moves its content by **arranging it again** at the new offset, without measuring
  (`EventCx::request_arrange`; the interface arranges the widget in its current rectangle at the
  next frame). The recording walk gives each widget a **clip**, the intersection of its ancestors'
  `child_clip` (a scroll area's viewport): a widget entirely inside is recorded without a clip,
  one crossing the edge inside one, one entirely outside as an empty segment; a widget whose clip
  changed is recorded again; hit testing ignores a widget outside its clip. Rejected for now (B):
  content in coordinates of its own with a group offset in the display list; the owner's rule is
  "A today, B only if measured". The recorder drops a clip in which nothing was drawn.
- **WF2, budgets**: an event touching a few widgets stays under 0.5 M instructions; a scroll step,
  which redraws the viewport, has a frame's budget, 33 M. Measured on 200 real widgets: a wheel notch
  17.7 M, a divider drag move 19.1 M (after the clip mask precision of ADR-0043).
- **WF3, the wheel**: a notch is three lines of the density's control height; a touchpad's pixels
  as they come; Shift horizontal only where the area scrolls horizontally (precision of ADR-0046
  V5); an area that cannot move lets the wheel bubble to the one around it.
- **WF4, bars**: classic, shown when the content is larger, as thick as the medium gap (at least 8
  px), taking room from the viewport; thumb drag with capture, a press on the track moves a page.
  The content is measured by its own size rules (`Fixed`, `Fill` at least the viewport, `Content`).
  A content's controls at its edges need a padding at least the focus ring's reach, or the viewport
  cuts the ring.
- **WF5, keyboard and focus**: arrows, Page Up/Down, Home/End scroll the area when it is focused
  (`focusable()`) or when they bubble unhandled from inside; a widget reached by Tab, by
  `Ui::set_focus` or by an assistive technology is brought into view by the areas around it
  (`Widget::scroll_into_view`, innermost first), from its top when taller than the viewport.
- **WF6, the splitter**: two panes and a divider; the value is the first pane's share (0–1), each
  pane with a minimum; drag, fine drag, double click, keyboard when focused, AccessKit value actions;
  no wheel (precision of ADR-0046). It sits between its panes in Tab order through a new hook,
  `Widget::tab_after_child`.
- **WF7, accessibility**: `ScrollView` nodes that clip their children, with offsets and limits, and
  the scroll actions where there is somewhere to go; every node accepts "scroll into view";
  `Splitter` nodes with the share in percent and the divider's orientation.
- **WF8**: the Playback preview has a splitter with two scroll areas; the commits stay
  `User-visible: no`.

Open: the pointer's shape (a resize cursor over the divider) does not exist yet in the toolkit.
*Closed by F2.09e, below.*

**F2.09e, the pointer's shape (approved by the owner on 2026-11-13).** A precision of WA3.
- **WG1, the widget answers for a point**: `Widget::pointer_shape(point) -> Option<PointerShape>`,
  `None` by default ("the parent decides"). A point, not a constant per widget, because a widget
  may want a shape over part of itself only (the splitter's divider is a band inside it).
- **WG2, who is asked**: during a capture, the capturing widget alone, wherever the pointer is
  (its `None` is the arrow); otherwise the hovered widget and then its ancestors until one answers
  (the bubbling of WB7), stopping at the innermost modal layer's root (WB9); nothing hovered (out
  of the window, or over what a modal layer blocks) is the arrow. A disabled widget answers `None`.
- **WG3, asked, not stored**: `Ui::pointer_shape` asks at the moment with the current rectangles,
  O(depth), no allocation (measured: 621 instructions for the longest walk of the benchmark
  window).
- **WG4, our own type, few shapes**: `PointerShape` (`Default`, `ResizeColumn`, `ResizeRow`),
  translated to `winit` in the window module only (ADR-0040, precision of F2.09e). New shapes come
  with the widgets that use them (the text beam in F2.10, the window's edges in F2.11b); buttons
  keep the arrow, the pointing hand being the convention of links.
- **WG5, a quieter divider** (owner's choice after trying the step): with the resize shape telling
  the hover, the splitter's line stays one pixel under the pointer and turns `control-border`;
  two pixels of `accent` only while dragged (it was three pixels of `accent` for both).

**F2.10b2, the text field's widget (approved by the owner on 2026-11-14).** Precisions
of WA3, WA5 and WA6.
- **WH1, overlays (WA6)**: a widget may own a second segment, its *overlay*
  (`Widget::has_overlay`, `Widget::record_overlay`), recorded right after its main segment (so
  drawn just above it and below every widget recorded later) and re-recorded alone on request
  (`EventCx::request_overlay`). Its `SegmentId` is the widget's number with the high bit set
  (`WidgetId::overlay_segment`): widget numbers come from a counter and stay below 2⁶³. The text
  field's caret is its overlay, so a blink damages the caret only. The same bit is reserved for
  the accessibility node of a field's text run (F2.10b3).
- **WH2, time and wake-ups**: the interface has a time (`Ui::advance`, `Ui::now`, `EventCx::now`)
  and pending wake-ups, one per widget at most (`EventCx::request_wakeup`, `cancel_wakeup`),
  delivered as `WidgetEvent::WakeUp` to that widget alone; `Ui::next_wakeup` is what the window
  sleeps until (ADR-0040, precision of F2.10b2). A removed widget's wake-up and overlay go with it.
- **WH3, the text beam (WG4)**: `PointerShape::Text`, mapped to `winit`'s `CursorIcon::Text`.
- **WH4, a role for the field (WA5)**: `AccessRole::TextInput` (AccessKit's `TextInput`) with
  the field's name and state; its value, caret and selection as text runs come with F2.10b3.

**F2.10b2 follow-up, clipping by what is drawn (approved by the owner on 2026-11-14).** Precision
of WF1. "A widget entirely inside its clip" means **what it draws**, not its rectangle: a widget
may draw outside its rectangle (a label narrowed below its text's width by a splitter). A widget
whose rectangle (with the focus ring's margin) is inside is recorded without the clip and, when
the bounds of the commands it recorded leave the clip, recorded again inside it
(`DisplayList::record_inside`); only the old and the final areas are damaged. The cases decided by
the rectangle stay as they were: crossing the edge, clipped; entirely outside, an empty segment.
Found by the owner on screen: the demonstration's labels crossed the divider into the staff's
pane.

**F2.10b3, the text field's accessibility (approved by the owner on 2026-11-15).** Precisions of
WA5 and WH1.
- **WI1, nodes that are not widgets (WA5)**: a widget may describe the text it holds
  (`AccessInfo::text`, a `TextInfo`: the value, the characters' byte lengths, positions and
  widths, the word starts, the selection, the line's rectangle), and the one file that knows
  AccessKit turns it into `TextRun` nodes, children of the widget's node. They are sent with
  their widget's node, every time it is sent. Widgets still never see AccessKit.
- **WI2, the runs' names (WH1)**: AccessKit keeps a run's word starts in bytes and reads a
  character's index as one, so a run holds **at most 255 characters** and a longer line is
  several runs, linked as one line. WH1 reserved the high bit for "the node of a field's text
  run"; it becomes: bit 63 set, bits 62–48 the run's number, bits 47–0 the widget's number
  (`WidgetId::text_run_node`). That is 32 768 runs (about 8.3 million characters; a longer text
  is cut short for assistive technologies only) and widget numbers below 2⁴⁸ (a new widget every
  microsecond for almost nine years; a widget beyond that would get no runs). The overlay's
  segment is unchanged (the display list and the accessibility tree are separate name spaces).
- **WI3, text actions (WA5)**: AccessKit's set value with a text, replace selected text and set
  text selection reach the widget as `WidgetEvent::SetText`, `ReplaceSelectedText` and
  `SetTextSelection` (positions in characters of the `TextInfo`, already checked to belong to the
  target's runs). An action aimed at a run node itself is ignored. `AccessAction` and
  `AccessActionKind` own their text and are no longer `Copy`.
- **WI4, the placeholder**: `AccessInfo::placeholder`, announced on an empty field.

**F2.09f, texts shortened with an ellipsis (approved by the owner on 2026-11-15).** Precisions of
WA2 and WC7. Before this step a control that got a rectangle narrower than its text drew the
whole text anyway: clipped at the edge inside a scroll area (the follow-up above), over its
neighbours anywhere else.
- **WJ1, which controls**: one-line `Label`, `Toggle` (check box and switch) and `Button`,
  through one shared piece (`widget/elide.rs`, `ElidedText`). The text given to assistive
  technologies stays whole. Each control answers `is_elided()`, what a future tooltip with the
  whole text would ask (SCALETTA, note in F2.11).
- **WJ2, where the rule lives**: in `orchestra-text` (`Shaper::elide`, precision of ADR-0044):
  the shortened text, "start + ellipsis", is shaped again as one run, so ligatures and kerning
  are right at the cut. Rejected: cutting the glyphs of the full layout and appending the
  ellipsis glyph (cheaper, wrong on ligatures and kerning).
- **WJ3, the sign**: the single character U+2026, a typographic constant, the same in the six
  languages, not a Fluent key (three full stops only in a face without it).
- **WJ4, where it is cut**: at the end, on a grapheme boundary, dropping the white space before
  the ellipsis; the longest start that fits. Rejected: whole words only (shows less). Deferred
  until something needs it: cutting in the middle (file paths).
- **WJ5, tiny widths**: the ellipsis alone when no grapheme fits before it, nothing when the
  ellipsis does not fit either. A control's text therefore never draws outside the room the
  control gives it (a button's width without its padding, a toggle's without its indicator and
  gap; the indicator itself is never shrunk).
- **WJ6, when**: always, with no option. `measure` still answers the natural size; the
  shortening is decided in `arrange`, from the rectangle really received, and costs nothing when
  the text fits.
- **WJ7, wrapping labels**: unchanged, they wrap and have no limit of lines.
- **Recorded limits**: left to right only (ADR-0044 TX5); a one-line text holding a mandatory
  line break is left as it was; a text field's placeholder is not shortened (the field clips
  it).

**F2.10c2, input methods (approved by the owner on 2026-11-17, after the hand tests).** Precisions of WA3 and WB6 for ADR-0047 TF5–TF6:
- **`WidgetEvent::Ime(&ImeEvent)`**, routed as `Text`: to the focused widget (or the open modal
  layer), bubbling.
- **`Widget::accepts_text()`** (default `false`) and **`Widget::ime_area()`** (default `None`,
  meaning the widget's rectangle): asked from stored state after every event. `Ui::text_input()`
  answers `Some(TextInput { area, reset })` while the focused widget accepts text. It replaces the
  `Ui::wants_text_input` named in ADR-0047 TF5.
- **`EventCx::reset_ime()`**: a widget asks the window to end the composition in progress (a
  click inside a composing field); the interface counts the requests and `TextInput::reset`
  carries the count, so the window acts on a change.

## Precisions of the implementation (F2.12c1, approved by the owner on 2026-11-25)

- **A list with details** (choice 6): `ListBox` may show a second, muted column at the right of
  each row (`details`); its items may be replaced (`set_items`, `set_selected`, without a
  message); it may be empty (nothing selected, the arrows do nothing); its accessible value is
  "item, detail".
- **Revealing a part of a widget**: `EventCx::request_reveal(rect)` asks the scroll areas around
  the widget to bring that rectangle into view, as Tab does for a whole widget (WF5). A list whose
  selection moves from the keyboard reveals the selected row.
- **An empty label takes no room**: a `Label` with an empty text measures zero, so a line shown only
  sometimes leaves no empty line (its parent's spacing stays).
- **The physical key reaches the widgets**: `WidgetEvent::Key` carries `physical` (ADR-0040 W5's
  `PhysicalKey`), so a widget can read a key as the actions' lookup does (the shortcut capture,
  ADR-0048's precisions of F2.12c1).

## Precision of the implementation (F2.12b3a, approved by the owner on 2026-11-26)

- **`Widget::take_images`** (default `None`): a widget gives its pictures when they changed, as
  pixel data; it asks to be recorded again when they change. The interface takes them just before
  recording the widget (so a widget without pictures pays one call per recording, never one per
  frame), stores each in place of the widget's earlier picture of the same index or as a new one,
  frees the extra ones, and frees all of them when the widget is removed.
- **`RecordCx::images`**: the ids of the widget's pictures, in the order it gave them, at most
  `MAX_WIDGET_IMAGES` (4): a fixed array keeps the record context free of lifetimes.
- **The colour picker** (`ColorPicker`) is the first widget to use them: one focusable widget with
  parts (the square, the hue strip, the transparency strip when asked); Tab and Shift+Tab move
  between its parts before leaving it, and assistive technologies hear the part with the focus as
  a slider (name, value, range) with the colour's code as its description.


## Precision of F2.21c2b1: the focus seen from the keyboard (accepted with ADR-0064, 2026-12-20)

- **WA4:** the interface remembers whether the focus came from a press of the pointer (not
  visible) or from anything else, Tab, an assistive technology, the application (visible):
  `Ui::focus_visible`, `RecordCx::focus_visible`. Widgets keep drawing their ring on
  `RecordCx::focused`; one that wants the browsers' `:focus-visible` rule reads the new flag and
  answers `Widget::reads_focus_visible`, the only focused widget recorded again when the focus
  turns visible or not without moving. The cue is set once with the focus, never shown and then
  hidden by the same press.
- **RecordCx::holds_focus** says that the focus is on the widget or inside it. A widget that draws
  a ring for a focus inside it answers `Widget::rings_focus_within`, and is recorded again when
  the focus enters or leaves it or turns visible or not; other ancestors are not.
- **WF5:** a scroll area made with `ring_for_content` draws the ring of its focused content inside
  its viewport when the focus is visible (the score's column of pages). A key held with Primary,
  Secondary or Alt no longer scrolls; it bubbles. Bringing a target into view leaves it where it
  is when it is longer than the viewport and already covers it.

## Precision of F2.21c2b2a: a status announced when it changes (proposed with ADR-0065, 2026-12-21)

- **WA5:** a new role, `AccessRole::Status` (AccessKit's `Status`), always a **polite live region**:
  the adapters announce its name when it changes, without moving the focus. To be heard again, the
  same text must change: the widget that owns it sends an update without a name first (ADR-0065
  RD1). No separate `live` field: every live region of the program is a status for now.
