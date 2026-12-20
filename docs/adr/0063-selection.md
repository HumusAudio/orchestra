# ADR-0063 — The selection: objects or a range of bars, by IDs, one per window

- **Status:** Accepted (owner, 2026-12-20; SCALETTA F2.21c2a: choices Q1–Q8 of the analysis of
  F2.21c2 approved as recommended, then this text, with the deviation from Q6 of SL6).
- **Date:** 2026-12-20
- **Refines:** ADR-0003 §2 and ADR-0026 §3 (the selection is view state, not in the document nor in
  the undo history), ADR-0056 EG7 (every engraved item carries the model ID it stands for, for hit
  testing and selection), ADR-0061 (the notation view: NV1's widgets take clicks, NV6's
  description tells what is selected), ADR-0062 SP1 (the page's tokens come from the half the
  paper picks: two more of them).
- **Amends:** ADR-0037 T3 and T4 (two colour tokens and two contrast pairs, see SL4).

## Context

F2.21a and F2.21b put the score on pages in the main window; F2.21c1 chose its paper. Nothing can
be picked yet, and F2.22 (note entry and editing) needs something to act on. ADR-0056 EG7 already
gave every engraved item the ID of the model object it stands for, and ADR-0026 §3 already said
that the selection is view state: neither in the document nor in its history.

The owner split F2.21c2 into **c2a** (the selection's model, the click, the colours, this ADR) and
**c2b** (moving through the music with the keyboard, and the screen reader reading each note in the
six languages), and approved the analysis's recommendations Q1–Q8 on 2026-12-20.

## Decision

### SL1 — What a click hits

A click on a system is turned into a point of its placed row (staff spaces from the system's start
and its first staff's top line) and `notation_layout::hit::hit` answers three things:

- **the bar**: the one whose horizontal span holds the point (a binary search; left of the row the
  first, right of it the last);
- **the staff**: the nearest, the boundary between two staves half way between the upper one's
  bottom line and the lower one's top line (a binary search), so every point of a system belongs to
  exactly one staff;
- **the object**: among the items that carry an ID, the one whose ink box is nearest to the point
  within a tolerance (3 logical pixels, turned into staff spaces at the current zoom). Among items
  at the same distance a **symbol** (a glyph: notehead, rest, accidental, dynamic, clef, a glyph of
  the score's words) wins over a **line or a curve** (stem, ledger line, beam, barline, slur, tie,
  hairpin), then the **smallest** box, then the item drawn last. Without the first rule a ledger
  line, thinner than its notehead, would win at the notehead's centre. A slur's box reaches its
  peak, so the whole arc can be clicked.

The object is whatever the item's ID names: a notehead's note; the event (chord or rest) for its
stem, flags, rest glyph, articulations and ornaments; a slur, a dynamic, a hairpin, an ottava line,
a tuplet, a clef or key change, a tempo mark, a group as objects of their own. A barline's items
carry the bar it ends (F2.20a2): a click there is a click on the bar. Items without an ID (staff
lines, the clef and key at a system's start, braces) are never picked: a click there selects the
bar.

Boxes are rectangles around the ink, not the ink: a click in the empty part of a slur's box selects
the slur when nothing smaller is there, the usual compromise of notation programs. The search scans
the clicked system's items (O(items of one system), a click is not a hot path) so that an object
drawn in an earlier bar's list (a slur, a hairpin) is found where it actually lies.

### SL2 — What a click does

| Click | on an object | on a bar's empty part (or its barline) | on nothing, or Escape |
|---|---|---|---|
| plain | the object alone | that bar on that staff (a range of one cell) | clears |
| Primary (Ctrl, ⌘) | adds the object, or removes it if selected | nothing | nothing |
| Shift | extends a range to its bar; without a range, the object alone | extends the range to that bar | nothing |

- A **range** is a rectangle of bars across staves, from an **anchor** cell (the first click) to a
  **focus** cell (Shift moves only the focus, as in a text field). Objects and ranges never mix:
  a click on an object replaces a range, a click on a bar replaces objects.
- "Nothing" is the paper around the systems and the backdrop around the pages. Escape goes to the
  view's focused scroll area and bubbles to the score area, which clears the selection (dialogs and
  menus are layers of their own and take their Escape first); an Escape with a modifier is left
  alone.
- A click on the music gives the keyboard focus to the view's scroll area, so Escape (and the
  arrows of F2.21c2b) reach it.
- Dragging a box to select (a marquee) is not part of this step.

### SL3 — The selection's model: by IDs, next to the document, one per window

`orchestra_core_model::Selection` is a value, **not** part of the `Document`: nothing in the
document refers to it, it is not saved, selecting is not an edit and never enters the undo history
(ADR-0003 §2, ADR-0026 §3). It lives in `orchestra-core-model` because every view and the commands
of F2.22 depend on that crate, and the DAW view (F3) will select the same objects.

- `Selection` is `None`, `Objects(Vec<Selected>)` (in the order of selection, each once, never
  empty) or `Range(BarRange)` (`anchor` and `focus`, each a `BarCell`: a `StaffId` and a `BarId`).
- `Selected` is `Note(NoteId)`, `Event(EventId)` or `Object(NonZeroU64)`. Notes and events are told
  apart because they are drawn differently (an event colours its noteheads, which carry the notes'
  IDs) and because the document can tell at once whether they still exist. Every other kind is held
  by its raw ID: the engraving gives the view raw IDs only, and the ID space is shared by every
  kind (ADR-0022 §1), so the raw value names the object; F2.22 tells the kind when a command needs
  it. `Document::selectable(raw)` makes a `Selected` from a raw ID with two hash lookups.
- **One selection per window**, held by `MainWindow`. After every edit, `Selection::prune` drops
  what the edit took away: a note or an event the document no longer has, another object the change
  set lists as removed, a range whose anchor or focus names a bar or a staff the document no longer
  has. An object only **replaced** (same ID) stays selected. A replaced document (new, opened,
  recovered) clears it. Objects brought back by an undo are not selected again (ADR-0026 §5 allows
  it; F2.22 decides, with the commands).

### SL4 — Colours: two page tokens from the paper's half

Two colour tokens join ADR-0037 T3, after `paper` and `ink`:

- **`ink-selected`**: everything engraved for a selected object. On `paper` it must reach
  **4.5:1** (a *text* pair of T4: the selection is a state shown by colour), and in the built-in
  themes it keeps a colour difference ΔE\*ab (CIE76) of at least **40** from `ink` (a test), so a
  selected note never passes for an unselected one, even where both are dark (a navy ink).
- **`selection-fill`**: an **opaque** tint under a selected range's bars, from one staff space
  above its first staff to one below its last. `ink` on it must reach **7:1** (a *notation* pair,
  like `ink` on `paper`): the music stays as readable as on the paper. Opaque, because a background
  of a contrast pair must be (T4), and because the system records it before its items.

Both are **page tokens**: like `paper` and `ink` (ADR-0062 SP1) they come from the half the score
paper picks, so they are checked against that paper and are readable on the light and the dark
paper whatever the interface shows. `ThemePair::drawn` copies the four page tokens
(`PAGE_TOKENS`). Values in every built-in pair: `#1a5fd0` and `#dce8fc` in the light halves,
`#6fa6ff` and `#1f3554` in the dark halves (a blue, as in the notation programs we compared; 5.6 to
8.6:1 on the papers, ΔE 50 to 81 from the ink, ink on the tint 10.3 to 17:1). Custom themes saved
before need no migration: a missing override takes the base's value (T7). The theme editor shows
them as *Score selection* and *Score selection background* (glossary `score_selection_colors`).

Within a range the music keeps its `ink`: the tint is the range's sign (as in Sibelius). Selected
objects are drawn on top of the others, in a second pass over the same lists.

### SL5 — What a screen reader is told

The view's single accessibility node (ADR-0061 NV6) keeps its name, *Score*, and its description
says what is selected after the number of pages, one Fluent message per kind so each language
builds its own sentence: *3 pages*, *3 pages, 2 items selected*, *3 pages, 4 measures selected on
2 staves* (en-GB *bars… staves*; glossary `selected_items`). Reading each note, and moving through
the music, is F2.21c2b.

### SL6 — Recording again after a change of the selection (deviation from Q6)

The analysis (Q6) proposed to record again only the systems holding the old or new selected
objects, found from the IDs through the document and, for slurs, dynamics and hairpins, through
the index of drawn objects of F2.20a4. While writing it, a simpler rule proved enough and covers
every kind of object, including those the index does not follow (clef and key changes, tuplets,
groups): **the systems in sight** (plus one on each side) are recorded again. A system out of sight
records an empty segment (ADR-0045 WF1) and is recorded again when a scroll or a zoom brings it
into sight (ADR-0061 NV5), with the selection of that moment. The cost is a scroll step's, measured
by the benchmarks `click_note` and `select_range` (SL7).

What is drawn as selected is derived once per change of the selection or of the document
(`Highlight`: the selected raw IDs, widened to the notes of selected events, and the range's cells
as staff and bar indices), so recording a system tests each item with one hash lookup and reads no
document. With nothing selected a system records exactly as before; with objects selected,
`ui::record_items_where` records the same lists twice, filtered (no list of selected items is
built, nothing is allocated).

### SL7 — Measures and tests

- Benchmarks (`notation_view`, ADR-0061 NV8): `click_note` (a click on a notehead, the hit test,
  the selection, the systems in sight recorded again, the layout) and `select_range` (a range of
  two bars on every staff), on the normal and the heavy reference scores.
- Tests without a display: the hit test on the reference score (every notehead found at its
  centre, every item with an ID covered, bars and staves covering the row), the selection's rules
  and its pruning after a real edit, the colours' contrast and difference in every built-in
  instance, and the window: a click selects a note, Primary adds and removes, a click on nothing
  and Escape clear, Shift extends a range, the screen reader's description in English and Italian,
  an edit drops a deleted event, a new document clears the selection.
- Two screenshot scenes, `score-window-selection` (chords selected) and `score-window-range` (a
  range of two bars on every staff), for the guides' section *Selecting*.

## Rejected alternatives

- **The selection inside the `Document`**: it would be saved, and selecting would be an edit,
  against ADR-0003 §2 and ADR-0026 §3.
- **A selection per view**: the DAW view would select other objects than the notation view, and the
  commands of F2.22 would have to pick one.
- **Typed IDs for every kind in `Selected`** (`SlurId`, `DynamicId`…): the engraving's items carry
  raw IDs, and telling the kind of every raw ID would need a lookup by ID that the model has only
  for notes, events and slurs. Kept for F2.22, if a command needs it.
- **Colouring the music inside a range**: two signs for one selection; the tint alone reads at a
  glance and leaves the notes readable at 7:1.
- **The interface's `selection` token for the score**: it follows the interface's half, so it would
  be unreadable on a light paper in a dark interface (ADR-0062).

## Consequences

- The window has a selection, shown on the page, told to screen readers, and kept consistent
  across edits: F2.22 can act on it.
- `orchestra-core-model` gains the module `selection`; `orchestra-notation-layout` the module `hit`;
  `orchestra-ui` two colour tokens (28), two contrast pairs (34), `PAGE_TOKENS` and
  `record_items_where`; `orchestra-app` the clicks, Escape and the drawing of the selection.
- A `ThemePair` grew past 256 bytes: the functions that took it by value take it by reference.
- Clicking the music focuses the view's scroll area, which then shows its focus ring.
