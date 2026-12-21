# ADR-0061 — The notation view: pages and systems as widgets, zoom, scrolling

- **Status:** Accepted (owner, 2026-12-12; SCALETTA F2.21a2: choices V3–V5, V7, V8 of F2.21a
  approved as recommended, then this text). Precision of F2.21b (2026-12-13): the lazy systems,
  at the end. Precision of F2.21c2a (the selection): accepted with ADR-0063 (2026-12-20), at the end. Precision of F2.21c2b1 (the keyboard): accepted with ADR-0064 (owner, 2026-12-20), at the end.
- **Date:** 2026-12-12
- **Refines:** ADR-0056 EG7 (what the layout hands to `ui`: one display-list segment per engraved
  system), EG9 (placed items kept once) and EG12 (the page geometry is an input of the layout, not
  of the document); ADR-0045 WF1 (the scroll area, option A kept); ADR-0014 §4 and ADR-0037's
  precision of F2.21a1 (the `paper` and `ink` tokens); ADR-0048 (three new actions in the View
  menu).
- **Amends:** nothing.

## Context

F2.21a1 made the window the main window, with an empty **score area** under the menu bar. The
engraving already produces everything a page view needs: `PageView` (F2.20a3a) breaks the music
into systems and pages inside a `PageGeometry` in millimetres, places every system, stacks the
pages and follows every edit after the engraver; `ui::record_items` turns engraved items into
display-list commands at an origin and a staff size in logical pixels. What is missing is the view
in the window: widgets that show the pages, zoom, scrolling, and a node for assistive technologies.

Lazy engraving (EG6, only the systems in view) is step F2.21b; selection and the "always white
paper" option are F2.21c. Until F2.21b every system is engraved and placed, as `PageView` does
today.

## Decision

### NV1 — Pages and systems are widgets; the music lives once, in the page view (V3)

The view is a tree of retained widgets (ADR-0045) inside the score area:

```
ScoreArea                       the area under the menu bar (F2.21a1)
└─ ScrollArea (both, focusable) scrolling (NV5)
   └─ PageColumn                the pages, stacked and centred
      ├─ PageWidget             one sheet of paper
      │  ├─ SystemWidget        one placed system: one display-list segment (EG7)
      │  └─ …
      └─ …
```

- A **system widget** records one segment: its system's items through `ui::record_items`, at the
  origin its page gives it and the current staff size in logical pixels. An edit that places a
  system again re-records only that widget's segment, and the damage is its area (EG7).
- The placed items are **not copied into the widgets** (EG9): they stay in the `PageView`. The
  widgets share one `Rc` of the view's state (the document's engraver, page view, shaped words,
  the faces and the zoom), each system widget naming its system by index. Recording borrows that
  state; the interface runs on one thread, so a `RefCell` is enough, and its borrow is never held
  across a call back into the interface.
- A **page widget** draws the paper (NV2) and places its systems: a system's rectangle is its
  ink's extent (`PlacedSystem::ink`, both edges) across the line width, at the page's margins and
  its `Page::tops` entry. A system may draw slightly outside that rectangle (a glyph's box is not
  its ink); the page's rectangle bounds the damage of its systems.
- The view's state is rebuilt when the window's document is **replaced** (a new project, an opened
  project, a recovered copy), and follows an **edit** through `Engraver::apply` and
  `PageView::apply`: the widgets of the systems placed again are re-recorded; the page widgets are
  rebuilt only when the pages or their runs of systems changed. Nothing in the interface edits the
  document before F2.22, so this path is checked by tests.

Rejected: **one widget for the whole score**, recording every system into one segment (any edit
would re-record the whole score, against EG7); **systems as direct children of the column** (the
paper is drawn by the page, and a page is the natural unit of the column's layout and of the
damage of a page break).

### NV2 — Colours

- The **backdrop** around the pages is the score area's `surface-sunken` (F2.21a1).
- A **page** is a `paper` rectangle with a one-pixel `border` outline (no shadow: shadows are kept
  for popups and dialogs, ADR-0043).
- The **music** is drawn in `ink` (contrast ≥ 7:1 on `paper` in every theme, F2.21a1).
- The "always white paper" option is F2.21c (ADR-0014 §4); selection and the playback cursor
  bring their own tokens later.

### NV3 — Zoom: a scale of the drawing, 100 % = 96 logical pixels per inch (V4)

- The zoom is a factor on the size of everything in the view: at **100 %** one millimetre of paper
  is `96 / 25.4` logical pixels (≈ 3.78), the CSS convention every browser and most desktop
  programs use for "actual size". The operating system's scale factor (DPI, ADR-0039 D2) applies
  on top of it, as for the rest of the interface, so a page at 100 % is as large as the system
  thinks a real page is. The physical size of the screen is not used: the three platforms do not
  report it reliably (wrong or missing EDID data, projectors, virtual machines).
- The zoom takes **fixed steps**: 25, 33, 50, 67, 75, 90, 100, 110, 125, 150, 175, 200, 250,
  300 and 400 %, the steps of the common browsers trimmed to the 25–400 % range. Zooming in or out
  goes to the next step; a value between steps (none can arise today) goes to the nearest step in
  that direction.
- Zooming **never engraves again**: the engraving is in staff spaces, and the view only changes
  the logical pixels per staff space it hands to `record_items`, the size of the pages and the
  scroll offset. A zoom re-records the segments of the systems in view (the others are outside the
  viewport and record an empty segment, WF1). O(systems) to arrange the widgets again.

### NV4 — Zoom actions and the wheel (V4)

- Three global actions in the **View** menu (ADR-0048), after *Full Screen* and a separator:
  *Zoom In* (Primary + `=`, and Primary + `+` where the keyboard has it), *Zoom Out*
  (Primary + `-`) and *Actual Size* (Primary + `0`): the shortcuts of every browser and of
  MuseScore, Dorico and Sibelius. Like every action, they can be reassigned in the Preferences.
- **Primary + wheel** over the view zooms by one step per notch (a touchpad's pixels gathered into
  notches), keeping the point under the pointer still. The actions keep the centre of the viewport
  still.
- The actions are enabled only while the window has a project (there is always one today).

### NV5 — Scrolling and the pages' arrangement (V5)

- The pages stand **one below the other**, centred horizontally, with the density's large gap
  between them and around them (in logical pixels, not scaled by the zoom: it is part of the
  interface, not of the paper).
- The scroll area scrolls in **both** directions; a horizontal bar appears only when a page is
  wider than the viewport (WF4). The wheel, the bars and the keyboard are the scroll area's
  (ADR-0045 WF3–WF5); the area is focusable, so the arrows and Page Up/Down work on the score.
- **WF1's option A stays**: a scroll step arranges the widgets again and re-records the systems
  in view. NV8 measures it; if the cost is too high on the reference laptop, option B (moving the
  content with a transform, without re-recording) is a decision of its own.

### NV6 — One accessibility node (V7)

The view has **one node**, role `Document` (a new role of `orchestra-ui`, AccessKit's `Document`),
named *Score* in the interface's language, with a description giving the number of pages
(*1 page*, *3 pages*: a Fluent plural). The scroll area keeps its `ScrollView` node around it. The
music itself gets nodes with selection and entry (F2.21c, F2.22): reading every note now, without
a way to move through them, would only flood a screen reader.

### NV7 — The view's state is not saved (V8)

The zoom and the scroll offset belong to the window, not to the document (EG12): they are not in
the project file, and for now not in the settings either. A new, opened or recovered project starts
at 100 %, at the top of the first page. Remembering the zoom per project or as a preference can
come later, as a decision of its own.

### NV8 — Measures

- A **benchmark** (Gungraun, ADR-0016, batches per ADR-0017 §4) of the view's hot paths on the
  heavy reference score: building the view, one scroll step (arrange and record of the systems in
  view) and one zoom step.
- Tests without a display (CLAUDE.md §3): the tree of pages and systems against the page view,
  zoom steps and anchors, the scroll area's limits, the accessibility node, the incremental path
  after an edit (only the systems placed again are re-recorded).
- The screenshot scene **`score-window`** shows the main window with the demonstration score of
  the engraving scenes opened as a project, for the guides' new section *The score*.

### NV9 — The page geometry

The view uses `PageGeometry::default()` (A4 portrait, 15 mm margins, 7 mm staves: F2.20a3a, P5)
for every project. The geometry is an input of the layout (EG12); a preference or a layout
setting for it (US Letter in en-US, the staff size) comes with the layouts of ADR-0056 EG11.

## Consequences

- The window shows the open project's music on pages; an empty new project shows one blank page.
- `orchestra-ui` gains the `Document` access role; `orchestra-app` gains the view's widgets and
  three actions with their texts in the six languages.
- Every system is still engraved and placed at opening and after an edit, and every system widget
  exists; F2.21b makes the systems out of view lazy (EG6) and will need an estimate of their
  height.
- The incremental path is ready for the first edits from the interface (F2.22).

## Precision of F2.21b: lazy systems (approved by the owner on 2026-12-13)

ADR-0056 EG6 as written out in its R66–R69 (owner's choices L1–L7 of F2.21b), in the view:

- **NV10 — The view's page view is lazy.** `ScoreState` builds `PageView::new_lazy`: opening a
  score places no system; every system widget exists (NV1 unchanged) and a waiting system's
  widget records nothing. `NotationView::follow` places the waiting systems in sight and within
  one viewport height around it, plus one system on each side, then lays out and records the
  interface at once, so no frame shows a waiting system in sight; the main window calls it after
  every layout, input event, assistive action, system-menu action, edit and wake-up.
  `ScoreState::system_span` and `ScoreState::systems_between` find the systems in a band of the
  column by binary search, from the same page tops and inks the widgets are laid out with.
- **NV11 — What is in sight stays still.** Before placing, the view notes the first system in
  sight and the y of its highest ink in the column; after placing (and stacking the pages again),
  it moves the scroll offset by as much as that system moved. The widgets follow as after an
  edit: the same runs of systems per page keep the widgets (pages laid out again, the placed
  systems recorded again), other runs make the page widgets again with the accessibility texts.
- **NV12 — The idle work.** While systems wait, `MainWindow::next_wakeup` asks to be woken at
  once, and each `advance` runs one `NotationView::work`: up to `IDLE_BUDGET` (300) cells placed,
  the nearest to the first system in sight first, the view kept still as in NV11. The window stops
  waking itself once nothing waits. `NotationView::finish` (`MainWindow::finish_view`) places
  everything at once, for the screenshots' scenes (the `score-window` scene shows the score with
  the idle work over, so its picture never depends on how far that work had gone) and the tests.
- **NV8's benchmark** gains `idle_work` (one wake-up right after the opening); `scroll_step` and
  `zoom_step` measure a view with every system placed. Measured: see ADR-0056 R69.
- An edit now answers how many systems it placed **in sight**; the systems it touched out of sight
  wait (ADR-0056 R68: with the height they had).

## Precision of F2.21c2a: the selection in the view (accepted with ADR-0063 (2026-12-20))

- **NV1:** a system widget takes a press of the primary button as a click on the music (ADR-0063
  SL1); the column takes a press that no system took (the paper around the systems, the backdrop)
  as a click on nothing; the score area takes the view's Escape (SL2). The window changes its
  selection and gives the keyboard focus to the scroll area.
- **NV2:** the selected objects are drawn in `ink-selected` on top of the others, a selected range
  on `selection-fill` (SL4); both come from the paper's half.
- **NV6:** the description of the view's node says what is selected after the number of pages
  (SL5).
- After a change of the selection the systems in sight are recorded again (SL6).


## Precision of F2.21c2b1: the keyboard in the view (accepted with ADR-0064, 2026-12-20)

- **NV1:** the scroll area is no longer focusable; the column of pages is (ADR-0064 KS1). The score
  area opens the shortcuts' context `notation`. The area draws the column's focus ring when the
  focus came from the keyboard (KS6).
- **NV5:** ↑, ↓, Page Up, Page Down, Home and End still scroll; ← and → move the selection
  (KS2), and the view scrolls to keep the selection's moved end in sight (KS4).


## Precision of F2.21c2b2a: the screen reader hears the selection (accepted with ADR-0065, 2026-12-21)

- **NV6:** the view has a **second node**, a live region (role `Status`, polite) beside the
  `Document` node, child of the score area: its name is the sentence of the selection (ADR-0065
  RD1–RD7), announced at each change and when Tab brings the focus back to the score. The
  `Document` node keeps its name and its description (SL5).
