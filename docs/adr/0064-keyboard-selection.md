# ADR-0064 — The selection from the keyboard: fixed keys in the score, actions with modifiers, a focus seen only from the keyboard

- **Status:** Accepted (owner, 2026-12-20; SCALETTA F2.21c2b1; choices R1–R11 of the analysis of
  F2.21c2b approved first, R5 revised the same day to respect ADR-0048 AM8; the text accepted with
  its two choices: Shift+↑/↓ scrolls with nothing selected, ← or → on a range collapses it on the
  anchor's staff; precisions of ADR-0045, ADR-0048, ADR-0061 accepted with it).
- **Date:** 2026-12-20
- **Refines:** ADR-0063 (the selection: now moved from the keyboard), ADR-0061 NV1 and NV5 (the
  view's widgets and keys), ADR-0048 AM3 and AM8 (the notation view's context; the arrows as the
  widget's handling), ADR-0045 WA4 and WF5 (focus and scrolling).

## Context

F2.21c2a (ADR-0063) selects with the mouse. The owner split F2.21c2b into **c2b1** (the keyboard)
and **c2b2** (the screen reader reading each element in the six languages) and approved R1–R11 of
the analysis. Before writing the code a conflict appeared: R5 wanted every key of the selection as
an action of the registry, but ADR-0048 AM8 (Accepted) keeps the plain arrows and Shift+arrows
**fixed**: the registry refuses them, and "inside a view they may mean something of the view (arrows
move the selection in the score), but as the widget's handling". The owner approved R5 revised
accordingly on 2026-12-20.

Until now the view's scroll area took the focus and every arrow, with or without modifiers, so no
key could reach the score.

## Decision

### KS1 — The column of pages takes the focus

The column of pages (`PageColumn`, already the view's `Document` accessibility node) becomes the
view's **one focusable widget**; the scroll area around it no longer is. Tab reaches it; a click on
the music gives it the focus (the interface focuses the first focusable widget above a press).
Keys go to the focused widget first and bubble (ADR-0045 WB7), so the column sees every key
before the scroll area: it takes the score's fixed keys (KS2) and lets the others go on.

### KS2 — Which key does what

| Key | Move | Handled by |
|---|---|---|
| ← / → | the previous / next event of the cursor's voice; with nothing selected, the first event in sight | the column (fixed key) |
| Shift+← / Shift+→ | the event beside joins the selection (or the cursor leaves it, turning back) | the column (fixed key) |
| Shift+↑ / Shift+↓ | a range whose focus moves to the staff above / below; with nothing selected the key scrolls | the column (fixed key) |
| Primary+← / Primary+→ | the start of the bar, or the previous bar's / the next bar's first event | action `notation.previous-bar` / `notation.next-bar` |
| Primary+Shift+← / → | a range whose focus moves by one bar | actions `notation.extend-previous-bar` / `-next-bar` |
| Alt+↑ / Alt+↓ | the next note up / down in the chord, then the staff above / below | actions `notation.note-up` / `-down` |
| Primary+Home / Primary+End | the first / last event of the cursor's staff | actions `notation.first` / `notation.last` |
| ↑, ↓, Page Up, Page Down, Home, End | scroll, as before (NV5) | the scroll area |
| Escape | clears the selection (ADR-0063) | the score area |

- The eight actions belong to a new context, **`notation`** (ADR-0048 AM3), which the score area
  opens: they work while the focus is in the score, the user can change their shortcuts in the
  Preferences, and they repeat while their key is held. They are in no menu (no mnemonic). Their
  names follow MuseScore Studio's shipped catalogues (glossary `score_navigation_actions`).
- The **scroll area** no longer scrolls for a key held with Primary, Secondary or Alt: such a key
  is a shortcut, and bubbles on to the actions. Shift+arrow still scrolls where nothing inside
  takes it.
- ↑ and ↓ alone keep scrolling: F2.22 will give them the pitch of the selected notes, as the
  notation programs do.

### KS3 — The cursor and the order

A move starts from the **cursor**: the last object of an object selection (the one picked last),
a note's chord for a note, a range's cell for a range. Another kind of object (a slur, a dynamic)
has no cursor: a horizontal move from it starts again as from nothing; a vertical one does
nothing. With nothing selected, ← and → select the first event of the first bar **in sight** (the
first bar of the first system the user sees) on the first staff.

Staves are in score order (the engraver's). On a staff a move uses the instrument's **first voice
whose home staff it is**; events go by bar, then in the bar's order (grace chords before their
main event); empty bars are skipped (but not one under a bar-repeat sign, ADR-0066 R9). Moving past the first or the last event leaves the selection
as it is. Vertically, from the whole chord Alt+↑ takes its highest note and Alt+↓ its lowest; past
the chord, the staff above or below with an event in this bar, the event sounding at the cursor's
offset (the last starting at or before it), entering a chord by its nearest note (from below its
lowest, from above its highest).

The rules are `Selection::navigate` in `orchestra-core-model` (module `navigate`): they read only
the document, so the DAW view (F3) can share them and they are tested without an interface.

### KS4 — The view follows the selection

After a move the view scrolls **as little as possible** so the bar of the selection's moved end
(the cursor's bar, a range's focus) is in sight: vertically the bar's whole system, horizontally
the bar itself (the system while it waits to be placed). The systems that come into sight are
placed and recorded as for any scroll (ADR-0061 NV5, F2.21b).

The scroll area's rule for bringing something into view gains one case: a target **longer than the
viewport that already covers it** stays where it is. Without it, Tab onto the column of pages
(many screens high) jumped to the first page.

### KS5 — Extending

- Shift+← and Shift+→ make an **object** selection grow by events, in a run: the event beside the
  cursor is added and becomes the cursor; if it is already selected (the user turns back) the
  cursor leaves instead, as a text selection shrinks. A note as cursor gives its place to its
  chord. A range does not grow by events.
- Shift+↑, Shift+↓ and Primary+Shift+← / → make a **range** (ADR-0063 SL2: bars × staves); from an
  object they start one at the cursor's cell. Ranges finer than a bar are not part of this step
  (R4): if F2.22 needs them, a new ADR.
- ← or → from a range collapses it to its first or last event on the anchor's staff; Primary+←/→
  moves it as a single cell.

### KS6 — The focus is seen when it comes from the keyboard

The interface remembers whether the focus came from the **keyboard, an assistive technology or the
application** (visible) or from a **press of the pointer** (not visible): the rule of the browsers'
`:focus-visible`. Every widget keeps drawing its ring on `RecordCx::focused` as before; a widget
that wants the new rule reads `RecordCx::focus_visible` **and says so** with
`Widget::reads_focus_visible`: when the focus only turns visible or not on the same widget, the
focused widget is recorded again only if it answers `true` (the others draw nothing different). The
cue is set once with the focus (a press of the pointer hides it in the same step), so a click on a
widget that already has a hidden focus records nothing (the fix of the `context_menu_open`
benchmarks, +6 % and +39 % before it).

The column of pages is many screens high, so it cannot show its own ring: the scroll area around it
draws the ring inside its viewport (`ScrollArea::ring_for_content`, with `RecordCx::holds_focus`
for "the focus is inside me"), **only when the focus is visible**. After a click the selection's
blue is the cursor and no ring is drawn; after Tab the ring says where the keyboard is. Only the
widgets that draw a ring for a focus inside them (`Widget::rings_focus_within`) are recorded again
when the focus enters or leaves them, so no other accessibility node is sent again.

### KS7 — Measures and tests

- Benchmark `arrow_step` (`notation_view`, normal and heavy scores): one press of →, the move, the
  systems in sight recorded again, the view following, the layout.
- Tests without a display: the moves on the editor tests' document (events across bars and grace
  notes, bars and empty bars, chords and staves, extensions, ranges, objects without a cursor);
  the scroll area (keys with modifiers bubble, the content's ring only after Tab, a covering target
  stays); the window (Tab focuses the column with a visible focus, → walks the first staff, ↓ still
  scrolls, Primary+End goes to the last bar and the view follows, Primary+Home comes back, Shift
  extends and the screen reader's description follows).

## Rejected alternatives

- **Every key an action** (R5 as first approved): against ADR-0048 AM8, which keeps the arrows
  fixed for the keyboard users and assistive technologies that rely on them.
- **The scroll area keeping the focus and passing keys to its content**: no widget can call its
  child in this interface (events bubble up, never down), and the scroll area would have to know
  the score's keys.
- **A ring around the selection instead of the area's ring**: a keyboard user who Tabs into the
  score with nothing selected would see no sign of the focus.
- **↑ and ↓ moving the selection**: F2.22 needs them for the pitch, and they keep scrolling the
  score meanwhile.

## Consequences

- The score can be used from the keyboard alone: Tab, the arrows, Shift, Primary, Alt, Escape.
- `orchestra-core-model` gains `navigate` (`Move`, `Direction`, `Selection::navigate`);
  `orchestra-ui` gains `ScrollArea::ring_for_content`, `RecordCx::holds_focus` and
  `focus_visible`, `Ui::focus_visible`, `Widget::rings_focus_within`, `Widget::reads_focus_visible`, `Registry::context`, the
  scroll area's rule for keys with modifiers and for a covering target; `orchestra-app` the
  `notation` context and its eight actions, the column's keys, `MainWindow::score_move`,
  `NotationView::reveal_bar` and `first_bar_in_sight`. `MainWindow::score_click` no longer takes
  the display list (it no longer moves the focus: the press does).
- F2.21c2b2 reads each element to the screen reader; the octave names other than the scientific
  one become a user's choice later (R10, owner's note of 2026-12-20).
