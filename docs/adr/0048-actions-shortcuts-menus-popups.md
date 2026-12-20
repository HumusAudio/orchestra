# ADR-0048 — Actions, shortcuts, menus and popups: one registry, contexts, one menu model, a popup layer

- **Status:** Accepted (owner, 2026-11-17; outline AM1–AM15 presented first, with the owner's
  choices on AM5, AM8, AM9 and AM14, then the text). Precisions of F2.11c, F2.11d1, F2.11d2a,
  F2.11d2b, F2.11e1 and F2.11e2 below. Precision of F2.21c2b1 (the notation context): accepted with ADR-0064 (owner, 2026-12-20), at the end.
- **Date:** 2026-11-17
- **Implements:** ADR-0045 (retained widgets; WA3 leaves the table of window-level shortcuts to
  the menus; WB9 leaves the popups' outside click to them; WH1 overlays), ADR-0040 W5 (our own
  input events), ADR-0026 (commands and one undo history), ADR-0047 TF3 and TF7 (editing keys
  fixed inside a field, the field's local undo), ADR-0046 V3 (the fine modifier), ADR-0036 B5
  (`muda` only on macOS), ADR-0008 (six languages, Fluent), ADR-0006 (platform conventions),
  ADR-0007 (budgets).
- **Step:** F2.11a of SCALETTA (this ADR); F2.11c the popup layer and the tooltip, F2.11d the
  drawn menu bar and context menus, F2.11e `muda` on macOS. The settings file that stores the
  user's shortcuts comes with F2.12, the shortcut editor with F2.12c.

## Context

Every view of Orchestra will offer the same things three ways: from a menu, from a keyboard
shortcut and, often, from a button or a context menu. The owner asked on 2026-11-12 (recorded in
ADR-0046) that **every shortcut of a command be customisable**. Step input in the score (F2.22)
will use keys without modifiers (letters for pitches, digits for durations), as notation programs
do. ADR-0012 has us draw our own interface, so the menu bar, the menus, the context menus and the
tooltips are ours on Linux and Windows; on macOS the menu bar belongs to the system (ADR-0036 B5).

What exists already:
- Keys go to the focused widget and **bubble** to the root when it does not handle them (ADR-0045
  WA3); "window-level shortcuts are handled" there, "their table comes with the menus". A focused
  text field swallows plain character keys and Space and lets the primary modifier alone bubble
  (ADR-0047, precision of F2.10b2).
- `InputEvent::Key` carries the **logical** key only (`Key::Character`, `Key::Named`) and the
  abstract modifiers (`Modifiers { primary, secondary, shift, alt }`, Ctrl or ⌘ as the platform
  wants). `winit` 0.30.13's `KeyEvent` also has `physical_key`.
- Overlays (ADR-0045 WH1) let a widget own a second segment; a modal layer blocks the pointer
  outside it (WB9), and WB9 notes that a menu may close on such a click.
- Checked on 2026-11-17:
  - `muda` 0.21.2 (2026-10-08, Apache-2.0 OR MIT, MSRV 1.90) is still the latest release. It takes
    accelerators by logical key (`KeyAccelerator`) or physical key (`Accelerator`, which "cannot
    represent all shortcuts found on non-U.S. keyboard layouts"), reports activations on its own
    channel (`MenuEvent::receiver`, `set_event_handler`), and has the macOS application menu
    calls (`init_for_nsapp`, `set_as_windows_menu_for_nsapp`, `set_as_help_menu_for_nsapp`).
  - `winit` 0.30.13 has **no popup windows on Wayland** (no `xdg_popup` anywhere in its sources);
    `with_parent_window` exists for X11 and Windows only.
  - AccessKit 0.25.2 has the roles `MenuBar`, `Menu`, `MenuItem`, `MenuItemCheckBox`,
    `MenuItemRadio` and `Tooltip`, the properties `keyboard_shortcut`, `access_key` and
    `has_popup`, and the action `ShowContextMenu`.

The word **command** is taken: ADR-0026 calls *commands* the changes to the document, with the one
undo history. Many menu entries change no document (Zoom, Preferences, Quit); others produce a
command. The things a menu, a shortcut or a button invoke are therefore called **actions** here
(owner's choice, 2026-11-17).

## Decision

### AM1 — Actions, in one registry

An **action** is something the user can invoke by name. It has:
- a **stable identifier** in text (`edit.undo`, `file.save`, `view.zoom-in`): lower case, a group
  and a name separated by a dot. It is what the settings file stores (AM7), so it never changes
  once released; renaming one needs a migration of the settings file (CLAUDE.md §9);
- an internal **index** (`ActionId`, a small integer given at registration) for every lookup,
  so no string is compared or hashed while the program runs;
- a **name** (a Fluent key; AM10 for the menus' mnemonics), a **context** (AM3) and the
  **default shortcuts** of each platform (AM6), possibly none.

The **registry** is one table for the whole program. The generic machinery (`ActionId`,
`Shortcut`, `Context`, the registry, the menu model of AM9, the lookup of AM4) is in
`orchestra-ui`, which knows nothing of music; the concrete list of actions is in `orchestra-app`,
which registers them at start-up. An action that changes the document produces **one command** of
ADR-0026 (one undo step); what it does is the app's code, called with the action's index. There is
no second registry per view: a conflict between two views' shortcuts would then be invisible.

### AM2 — The state of actions

Each action has a **state**: enabled or disabled, and, for the toggles and choices, checked or
not. The app keeps the states in a table indexed by `ActionId` and updates it at the end of every
batch of events (ADR-0040 W2), marking only the actions whose state changed (Undo becomes enabled
after the first edit). The drawn menus read the table when they record; on macOS the copy kept for
`muda` changes only the items marked (AM9). A **disabled action ignores its shortcut**: the key is
consumed (nothing else happens) and no action runs, as in every desktop program.

### AM3 — Contexts

A shortcut belongs to one **context**: *Global* (always), or the context of a view: *Notation*,
*DAW*, later *Video* and others as views arrive. A view's root widget declares its context; the
**active contexts** are found by walking from the focused widget to the root, innermost first,
and *Global* is always last. A key is looked up in that order: a context's shortcut **covers** a
global one with the same keys while the focus is inside that view. This is what lets step input
take plain letters in the score without stealing them from the rest of the program.

### AM4 — The path of a key

A key press goes to the focused widget and bubbles as today (ADR-0045 WA3). Only if it reaches the
root unhandled is it looked up in the registry, in the active contexts of AM3. A widget therefore
always wins over a shortcut: arrows move inside a list, a focused text field keeps its letters,
Space and editing keys (ADR-0047 TF3), and only what it lets bubble (Ctrl+S) can reach an action.
Releases and repeats of a key that ran an action are consumed too; a repeat runs the action again
only for the actions marked *repeatable* (zoom, nudges), not for Save.

The lookup is a hash table from (context, shortcut) to `ActionId`, built when the registry or the
user's shortcuts change. A key costs one probe per active context (usually two or three): O(1)
each, no allocation.

### AM5 — What a shortcut is (owner's choices)

A **shortcut** is the abstract modifiers of `Modifiers` (*Primary*, *Secondary*, *Shift*, *Alt*)
plus **one key**. **Single combinations only** (owner's choice): no sequences such as "Ctrl+K,
then S". Sequences can be added later; the settings file has a version (AM7), so the change would
be a migration.

The key is the **logical key**, the character the keyboard layout gives (owner's choice): Ctrl+Z
is the key labelled Z wherever the layout puts it, as all three platforms do for their own
shortcuts. A letter is compared without case; Shift is a modifier of its own. Two fallbacks use
the **physical key**, which `InputEvent::Key` therefore gains (a precision of ADR-0040 W5, in the
step that writes the code):
- **(i) non-Latin layouts:** when the logical key is a letter outside the Latin script (Cyrillic,
  Greek…), the shortcut is looked up with the Latin letter of the US layout at that physical
  position, as GTK and Qt do, so Ctrl+Z still undoes with a Russian layout;
- **(ii) the row of digits:** the keys of the digit row match digits by position. On French AZERTY
  a digit needs Shift, and step input (F2.22) needs the durations on that row; a plain press of
  the key that types "&" (and "1" with Shift) counts as the digit 1 for shortcuts, as the same
  key does on QWERTY.

The numeric keypad's digits are separate keys (`Numpad1` …), so the two can be bound apart, as
notation programs do.

### AM6 — Default shortcuts, per platform

Each action lists its default shortcuts for **Linux**, **Windows** and **macOS** (a table chosen
by value, not by `cfg`, as ADR-0047 does for the editing keys, so Linux CI tests the three). An
action may have several (Redo on Windows has two). The table grows with the actions, step by step;
the conventions it starts from:

| Action | Linux | Windows | macOS |
|---|---|---|---|
| Undo | Ctrl+Z | Ctrl+Z | ⌘Z |
| Redo | Ctrl+Shift+Z | Ctrl+Y, Ctrl+Shift+Z | ⇧⌘Z |
| Cut, Copy, Paste, Select all | Ctrl+X, C, V, A | Ctrl+X, C, V, A | ⌘X, C, V, A |
| New, Open, Save | Ctrl+N, O, S | Ctrl+N, O, S | ⌘N, O, S |
| Save as | Ctrl+Shift+S | Ctrl+Shift+S | ⇧⌘S |
| Preferences | Ctrl+, | Ctrl+, | ⌘, |
| Quit | Ctrl+Q | Alt+F4 (the window's) | ⌘Q |
| Full screen | F11 | F11 | ⌃⌘F |
| Help | F1 | F1 | ⌘? |

The editing ones also reach a focused field (AM13). Alt+F4 on Windows is the system's own key for
closing a window: `winit` reports it as a close request, so the action is reached that way.

### AM7 — The user's shortcuts

The user can **add**, **remove** and **replace** the shortcuts of any action, and **restore** an
action's defaults, or all of them. The **settings file** (F2.12, with its version and migrations)
stores **only the differences** from the defaults: for each changed action its identifier (AM1)
and its full list of shortcuts, written with the abstract modifiers (`Primary+Shift+Z`), so the
same file means the same thing on every system; an empty list means "no shortcut". Until F2.12
the differences exist only in the API and in tests.

**Conflicts.** Two actions with the same shortcut in the same context are a conflict. The shortcut
editor (F2.12c) shows it at once and asks which action keeps the shortcut. A settings file that
contains one anyway (written by hand, or by an older version whose defaults changed) is loaded with
the **later entry** winning; the other action loses that shortcut and a warning is logged, never
an error that would stop the program. A context's shortcut that covers a global one (AM3) is
**not** a conflict, but the editor shows it. An unknown action identifier in the file (an action
removed) is kept in the file and ignored.

### AM8 — Keys that stay fixed

These keys cannot be given to actions; the registry refuses them, and the shortcut editor does
not offer them:
- the **navigation of the widgets**: Tab and Shift+Tab, the arrows, Enter, Escape, and Space on
  the controls (ADR-0045 WA4, ADR-0046): system conventions that assistive technologies and
  keyboard users rely on. Inside a view they may mean something of the view (arrows move the
  selection in the score), but as the widget's handling (AM4), not as actions;
- the **editing keys inside a text field** (ADR-0047 TF3);
- the keys that **open the menus** (AM12): F10 and Alt alone, Alt+letter for the mnemonics on
  Linux and Windows, the Menu key and Shift+F10.

The **fine adjustment's modifier** (ADR-0046 V3, *Primary*) is not an action: it becomes an
**option of the Preferences** (F2.12), outside the registry (owner's choice).

### AM9 — One menu model

The menus are described **once**, as a tree of items: an **action** item (its name, shortcut,
state and check come from the registry), a **submenu** (a name and children) and a
**separator**. The drawn menu bar (Linux, Windows) and the system menu bar through `muda` (macOS)
are both built from it; context menus use the same items. A submenu or a list of items can be
filled by the app when it opens (the recent files).

Some items have a **role**: *About*, *Preferences*, *Quit*, and *Window* and *Help* for
submenus. On macOS they go where the system wants them (the application menu, `muda`'s
`set_as_windows_menu_for_nsapp` and `set_as_help_menu_for_nsapp`); elsewhere they stay where the
model puts them. On Linux and Windows the Preferences are in **Edit → Preferences** (owner's
choice), as in MuseScore, GIMP and Ardour.

On macOS `muda`'s activations arrive on its channel; the window turns each into the same
"action invoked" the drawn menus produce, through the event loop's proxy (ADR-0040 W3), so the
app handles one kind of event. Its shortcuts are given to `muda` as `KeyAccelerator`s (logical
keys), the same as AM5.

### AM10 — Menu names and mnemonics

A menu item's name is the action's Fluent key; a submenu has its own. On Linux and Windows each
name has a **mnemonic**, the letter that opens or chooses it with Alt (in the bar) or alone (in an
open menu). The letter is a Fluent **attribute** of the message (`.mnemonic`), chosen by the
translator for each language, not a marker inside the text: the name stays clean for assistive
technologies, the search of actions and the tooltip. A test checks, in all six languages, that
each mnemonic is a letter of its name and that it is **unique among its siblings**. macOS has no
mnemonics; the attribute is ignored there.

The letter is **underlined only while Alt is held** (or after F10), as Windows and KDE do by
default; assistive technologies get it as the node's `access_key`.

### AM11 — The popup layer

Menus, submenus, context menus and tooltips are drawn in **one stack of layers above the main
tree**, inside the main window: each layer has its own root and segments, recorded after the
tree, and the pointer is tested against the topmost layer first. They **stay inside the window**:
a popup that would cross its edge is moved inside, and a submenu opens on the other side when
there is no room; in a window too small for it a popup can still be cut (a recorded limit, the
consequence of having no popup windows on Wayland).

A **menu layer** is modal in the sense of WB9, with its precision: a press **outside** an open
menu closes the whole menu **and is consumed** (it reaches nothing below), as GTK and Windows do.
Opening a menu **does not move the focus** away from the focused widget: the menu has a focus of
its own for its items, and when it closes (by choosing, by Escape or by a click outside) the
keyboard goes back to the same widget, so an Edit item acts on the field that had the focus
(AM13). A tooltip layer takes no input (AM14).

### AM12 — Using the menus

- **Menu bar** (Linux, Windows): F10, or Alt pressed and released alone, focuses its first menu;
  Alt+mnemonic opens one. Left and Right move between the menus, Down or Enter opens one, Escape
  closes back to the bar, a second Escape leaves it.
- **In an open menu:** Up and Down (wrapping, skipping separators and disabled items, which stay
  visible and readable), Home and End, Enter or Space chooses, Right opens a submenu and Left
  closes it, the mnemonic letters alone choose. Disabled items are not chosen.
- **With the pointer:** a press on a menu's title opens it; while a menu is open, moving over
  another title opens that one; a submenu opens after the pointer rests on its item for about
  **250 ms**, or at once on a press; choosing happens on release, so press-drag-release works.
- **Context menus** open with the secondary button, **on release on Windows and on press on Linux
  and macOS** (their conventions), with the Menu key, with Shift+F10, and with AccessKit's
  `ShowContextMenu`; from the keyboard they open at the focused widget, not at the pointer.
- **Accessibility:** the roles `MenuBar`, `Menu`, `MenuItem`, `MenuItemCheckBox` and
  `MenuItemRadio`; each item's shortcut in `keyboard_shortcut` (written in the platform's own
  style), its mnemonic in `access_key`; titles and items with a submenu say `has_popup`.

### AM13 — The Edit menu and the focused field

Cut, Copy, Paste, Select all, Undo and Redo ask the **focused widget** first. A text field
answers: the six act on its text and on its **local undo** (ADR-0047 TF7, TF12), and their state
(AM2) is the field's (Copy and Cut need a selection, Undo a local history). With the focus in a
field, Undo and Redo **never** reach the document's history, also from the menu: Undo is disabled
while the field's own history is empty, the rule TF7 already gives to Ctrl+Z. Without a focused
widget that answers, Undo and Redo act on the document (ADR-0026); Cut, Copy and Paste on the
selection of the view, when views have one.

### AM14 — Tooltips

A **tooltip** appears after the pointer has **rested 500 ms** on a control that has one; moving
then to another such control shows its tooltip at once, for 500 ms after the previous one went
away. It goes away on any key or button press, when the pointer leaves the control, or with Escape;
the pointer can move onto the tooltip without it disappearing (WCAG 2.2, 1.4.13: dismissible,
hoverable, persistent). It is placed under the pointer's hot spot, inside the window (AM11).

It shows the **full text** of a control shortened with an ellipsis (F2.09f, `is_elided()`) and,
on a control tied to an action, the action's **name and shortcut**. It appears for the pointer
only, **not** when a control gets the focus from the keyboard (owner's choice). It is not a node
for assistive technologies: they already have the full text (ADR-0045, F2.09f), and the shortcut
goes into the control's `keyboard_shortcut`. Its text never takes the focus.

### AM15 — Budgets and tests

- A key that reaches the registry: no allocation, under a microsecond for the lookup
  (instruction counts in F2.11d).
- Opening a menu: one new layer, a few segments, well within the 50 ms from input to frame of
  ADR-0007; moving between items re-records two items only.
- Showing or hiding a tooltip: one layer's segment, damaged alone.
- Headless tests for everything: the lookup in contexts, the fallbacks of AM5 with made-up
  physical keys, conflicts and the loading rule of AM7, the fixed keys of AM8, menu keyboard and
  pointer handling, the Edit items on a focused field, the tooltip's timing with made-up times
  (ADR-0045 WH2), the accessibility tree read with `accesskit_consumer`; the mnemonics' test in
  the six catalogues. On macOS `muda` is compiled and its menu built in CI (F2.11e).

## Alternatives rejected

- **Popup windows of the system** for menus and tooltips: impossible on Wayland with `winit`
  0.30 (no `xdg_popup`), and two behaviours on three platforms would break ADR-0006's single
  identity.
- **`muda` on Linux and Windows too**: it needs GTK on Linux (ADR-0036 B5), and a native menu bar
  on Windows would look unlike the rest of our interface.
- **Shortcuts by physical key** as the general rule: Ctrl+Z would move on AZERTY and QWERTZ, against
  what the platforms and their users expect; kept only for the two fallbacks of AM5.
- **Sequences of keys** now: not needed by any planned action; postponed (owner's choice).
- **One registry per view**: conflicts across views would be invisible, and the shortcut editor
  would need to merge them anyway.
- **The mnemonic as `&` inside the text**: the name would carry a marker everywhere else it is
  used (assistive technologies, search, tooltips), and translators could break it unnoticed.
- **Tooltips on keyboard focus**: postponed (owner's choice); screen readers already have the text.
- **Calling them "commands"**: the word is ADR-0026's, for changes to the document.

## Consequences

- New in `orchestra-ui` (F2.11c–d): `ActionId`, `Shortcut`, `Context`, the registry and its
  lookup, the action-state table, the menu model, the popup layer stack, the menu bar, menus and
  context menus, the tooltip. `InputEvent::Key` gains the physical key (precision of ADR-0040 W5).
- New in `orchestra-app`: the list of actions with their defaults (AM6), their Fluent names and
  mnemonics in the six catalogues, with the glossary research of CLAUDE.md §7 (F2.11d).
- `muda` 0.21.2 enters as a macOS-only dependency in F2.11e (ADR-0036 B5), with its size and
  build time measured there in CI; duplicate versions it brings go into `deny.toml` with their
  exit.
- F2.12 adds to the settings file the user's shortcuts (AM7) and the option of the fine
  modifier (AM8); F2.12c builds the shortcut editor on the registry, with the conflict rules of
  AM7.
- Recorded limits: single combinations only; popups cannot leave the window; tooltips only for
  the pointer.

## Precisions of the implementation (F2.11c, approved by the owner on 2026-11-17)

Before writing: the display list's layers (a precision of ADR-0039 D1), popups as roots of their
own in the same arena as the main interface (owner's choice 2), the tooltip's looks (choice 3)
and a key that hides the tooltip without being consumed (choice 4). While writing:
- **AM11, keys and text with a menu open.** Keys go to the **topmost menu's root** and bubble
  inside it only; an unhandled Tab moves nothing in the main interface. Typed text and the input
  method's events reach nothing, and the interface reports no text input (`Ui::text_input` is
  `None`), so the window turns the input method off while a menu is open: a menu's letter cannot
  start a composition in the field that keeps the focus.
- **AM11, the outside press.** Its **release is consumed too**, so the widget under it never gets
  a release without its press. The owners of the menus closed are told
  (`WidgetEvent::MenuClosed`, to the owner alone); `Ui::close_menu`, called by the application,
  closes a menu and the menus opened after it and tells nobody. A press on an owner does not close
  its menu (the owner decides, F2.11d). The window losing the focus closes every menu.
- **AM11, accessibility.** Popups stay out of the accessibility tree in F2.11c: the tooltip is
  not for assistive technologies (AM14) and the menus will describe themselves with their roles
  in F2.11d.
- **AM14, the timer.** It starts when the pointer comes over a control with a tooltip and is not
  restarted by moves over the same control; the next tooltip shows at once only when the previous
  one went away **by a move** (not by a press or a key). A key, a press or the wheel dismiss the
  tooltip and its control's tooltip stays away until the pointer is over something else; the
  pointer leaving the window hides it. The tooltip's widget is created once and kept hidden, so
  showing and hiding allocate nothing (tested).
- **AM14, the looks and the place.** `text` in `size-small` on `surface-overlay`, a `border` of
  `line-width`, `corner-radius`, padding of the density's small gap across and extra-small gap
  above and below, at most 320 logical pixels wide with the text wrapping. **No shadow** (owner's
  choice B, after the measures below): the menus kept the overlay shadow, until F2.11d2a dropped
  it too (below). It opens 20 logical
  pixels below the pointer's hot spot, **rounded to whole logical pixels** (the glyphs then repeat
  their sub-pixel phases and come from the glyph cache), right above the hot spot when there is
  no room below, pushed inside the window.
- **AM15, measured** in the 200-widget panel, with drawing and the accessibility update: showing
  a tooltip where none was drawn before 2.0 M instructions (its 12-pixel glyphs and its box drawn
  for the first time), showing it again 0.23 M, hiding it 0.14 M. With the overlay shadow the
  first figure was 15.4 M (1.66 M again): the shadow cache of ADR-0043 K2 is keyed by the exact
  position, and a tooltip opens at the pointer, so its shadow was computed nearly every time.
  A cache keyed by size and sub-pixel phase would help menus opened at the pointer (context
  menus); it is left to a later step if their measures ask for it.
- **Screenshots.** A scene `demo-tooltip` shows a shortened button's tooltip in the demonstration
  window, narrowed to 200 logical pixels (at the options' minimum width the button still fits).

## Precisions of the implementation (F2.11d1, approved by the owner on 2026-11-18)

F2.11d is split in F2.11d1 (the registry, shortcuts, the Edit actions on the focused field) and
F2.11d2 (the drawn menu bar and context menus, mnemonics, the menus' accessibility). Before
writing, the owner approved choices A–E:
- **A, AM5: the key of a shortcut.** A letter (a character with upper and lower case, in any
  script) is stored in lower case and Shift is a modifier of its own; an ASCII digit is the digit
  row; **any other character is the character produced, and Shift is not part of the
  shortcut** (⌘? is `Primary+?` on every layout, whether "?" needs Shift or not). A press gives at
  most two candidates, tried in each context in this order: the logical shortcut, then the
  fallback by position (the digit row for any press that is not already a digit, AM5 (ii); the
  US letter for a letter outside the Latin script, AM5 (i)). Latin is a fixed table of Unicode
  ranges (ASCII, Latin-1 Supplement, Latin Extended-A and -B, IPA Extensions, Latin Extended
  Additional, the Latin ligatures).
- **B, AM8: the fixed keys.** Tab, the arrows, Enter, Escape, Space and F10 are fixed **with no
  modifier or with Shift alone**; the Menu key whatever is held; Alt+letter (with no *Primary* and
  no *Secondary*) on Linux and Windows. The editing keys of a text field are not refused by the
  registry: inside a field the field wins (AM4), and the shortcut editor (F2.12c) will warn.
- **C, AM4: how the application learns of an action.** `Ui::set_actions(registry, message)` with
  a `fn(ActionId) -> M`: an action that runs is queued as the application's own message, in the
  same queue as the widgets' messages and in the order of the input. The registry, with the
  states, lives in `Ui` (`Ui::actions`, `Ui::actions_mut`); `Ui::action_state` gives a state as
  the user sees it (AM13).
- **D, AM3: a view's context.** `Widget::context() -> Option<Context>` (default `None`); the
  active contexts are collected from the focused widget (or the open modal layer) up to the root,
  at most eight with *Global* last, in a fixed array.
- **E: which actions now.** The fourteen of AM6's table are registered; Quit and Full screen work,
  the six editing actions work on a focused field, and New, Open, Save, Save as, Preferences and
  Help are registered but **disabled** until what they do exists (as are the editing actions
  outside a field: there is no document view yet).

While writing:
- **AM13, the focused widget's answer.** `Widget::edit_state(role) -> Option<bool>`: `None`, the
  action is the application's; `Some(true)`, the widget carries it out and receives
  `WidgetEvent::Edit(role)` (to it alone, without bubbling); `Some(false)`, the widget takes the
  action but cannot do it now, so nothing runs and nothing falls through to the document. The
  text field answers Cut and Copy with a selection, Paste and Select all always (whether the
  clipboard holds text is not asked of the system for a state), Undo and Redo with its local
  history; it carries the action out on the same path as its keys.
- **AM4, releases.** The release of a press that matched an action (also a disabled one, or a
  repeat that ran nothing) is consumed; it is recognised by its key alone, among the release's
  candidates, because the modifiers may be released first. The window losing the focus forgets
  it.
- **AM1, names.** An action's name is the Fluent key of its menu item (`menu-edit-undo`), so a
  menu, the search and a tooltip show one text. Help is `help.contents` (`menu-help-contents`).
- **AM15, measured.** A whole Ctrl+S on the panel of 200 widgets (press, bubbling, contexts,
  lookup, message, consumed release): 26 174 instructions. The lookup alone, hashed with the
  glyph cache's FxHash: 186 382 instructions for 1 024 probes, about 180 each. No allocation
  (tested).
- **AM6, Quit on Windows** has no default shortcut in the registry: Alt+F4 is the system's and
  reaches the program as the window's close request.
- **Requests to the window**: Quit and Full screen reach the window through
  `WindowApp::take_window_request` (a precision of ADR-0040 written in this step).

## Precisions of the implementation (F2.11d2a, approved by the owner on 2026-11-19)

F2.11d2 is split in F2.11d2a (the menu model, drawn menus, context menus, the shortcuts written for
people, the menus' accessibility) and F2.11d2b (the drawn menu bar, the mnemonics). Before writing,
the owner approved choices S1–S3; while writing, the rest:
- **S1, AM12: a shortcut written for people.** On Linux and Windows the keys' names come from the
  catalogues (`key-ctrl` … `key-numpad`, researched in GTK's and Qt's translations and Microsoft's
  localised Windows shortcuts) and are joined by "+", the modifiers in the order Ctrl, Alt, Shift,
  then the logo key (Super on Linux, Win on Windows), the letter in upper case: "Strg+Umschalt+S".
  Windows itself puts the logo key first ("Win+Shift+S"); no default shortcut uses it, so the
  approved order stays. On macOS Apple's symbols ⌃⌥⇧⌘ in that order, with no separator, and
  Apple's symbols for the named keys that have one; the symbols and "+" are notation, not
  language. The registry writes each action's name and the text of its **first** shortcut once,
  when the language or that action's shortcuts change (`Registry::set_texts`, `name_text`,
  `shortcut_text`); a menu copies them.
- **S2, AM10: the ellipsis.** The names of the items that open a window end with "…" (U+2026) in
  the catalogues themselves: Open…, Save as…, Preferences…. Help's item, which opens the guide, is
  named "User guide", like the guides' subtitles.
- **S3, AM2: what changed.** The registry keeps one bit per action, sized at registration, set by
  every change of state, shortcuts or texts; the interface drains it at the start of every frame
  (`Registry::drain_changed`) and brings the open menus' items up to date. With the interface
  draining it, F2.11e decides how `muda` reads the same changes.
- **AM9: the model.** `MenuModel` is a list of `MenuItem` (an action, a submenu with a name already
  translated, a separator), each with an optional `MenuRole` for macOS. Items filled when a menu
  opens (the recent files) and radio items wait for their first user; until then toggles are the
  only checked items (`MenuItemCheckBox`).
- **AM11, AM15: the widgets.** A drawn menu is a panel with one widget per item, so moving the
  highlight re-records two items. The items handle no events: the interface owns the menus'
  behaviour (`Ui::open_menu_model`), as it owns the tooltip's. **No shadow** on menus (owner's
  choice B, after the measures and screenshots of both appearances): with the overlay shadow,
  opening a context menu took 27.1 M instructions where none was drawn before and moving the
  highlight 0.82 M; without it 4.6 M and 0.17 M (0.71 M opening again at the same place). No widget
  draws the overlay shadow now; the `shadow` tokens stay in the themes.
- **AM12: the keyboard.** Up and Down wrap and skip separators and disabled items; Home, End;
  Enter or Space choose; Right opens a submenu with its first item highlighted; Left and Escape
  close a submenu back to its parent; Escape closes the first menu, telling its owner. Every other
  key is consumed (letters wait for the mnemonics, F2.11d2b). A menu opened from the keyboard
  starts with its first enabled item highlighted, one opened by the pointer with none.
- **AM12: the pointer.** The pointer highlights only items that can be chosen. Resting 250 ms on a
  submenu's item opens it, and resting 250 ms on another item of the same menu closes it, so a
  diagonal move across a neighbour keeps it; a press on a submenu's item opens it at once, a
  release on it chooses nothing. A release chooses an item only once the chain of menus is
  **armed**: a press inside it, or a pointer move since it opened. Otherwise a menu that opens
  under the pointer would choose at the release of the press that opened it.
- **AM12: context menus.** `Widget::context_menu()` (`None` by default) is asked from the widget
  under the pointer up its ancestors, or of the focused widget for the keyboard. The secondary
  button opens it only if no widget handled the press (Linux, macOS) or the release (Windows); the
  Menu key and Shift+F10 when the focused widget left them unhandled; AccessKit's
  `ShowContextMenu`. A click opens it under the pointer rounded to whole logical pixels; the
  keyboard below the caret of a widget that takes text, below the widget otherwise. A text field
  with a menu (`TextField::with_context_menu`) answers a secondary press by keeping a selection it
  lands in and otherwise moving the caret there (also right after the press focused it), and
  leaves the press unhandled.
- **AM12: accessibility.** The open menus are children of the window node, after the root (the
  window node is sent again when a menu opens or closes). While a menu is open the update's focus
  is its highlighted item, or the menu; the interface's keyboard focus stays on the widget that had
  it (AM11). A separator is a hidden node (AccessKit 0.25 has no separator role); items carry
  `position_in_set` and `size_of_set` counted without separators. AccessKit's click on an item
  chooses it.
- **AM15, measured** on the panel of 200 widgets: the figures above; no allocation while moving in
  an open menu (tested).

## Precisions of the implementation (F2.11d2b, approved by the owner on 2026-11-19)

Before writing, the owner approved: the bar's content (File, Edit, View, Help with the fourteen
actions, those that do not exist yet shown disabled), Alt alone as AM12 says, the precision on
Alt+letter below, no drawn bar on macOS until F2.11e, mnemonics in every open menu, the bar at the
top of the window. While writing, the rest:
- **AM4, AM8: Alt+letter before the focused widget.** On Linux and Windows, Alt+letter with neither
  *Primary* nor *Secondary* is looked up among the bar's titles **before** the focused widget gets
  the key; a text field would otherwise take it as typing. `AltGr` is not Alt (Ctrl+Alt on Windows,
  a key of its own on Linux) and keeps typing. A letter that is no title's goes on as before.
- **AM8, AM12: Alt alone.** The Alt key itself is a named key (`NamedKey::Alt`) and a fixed key.
  Its release reaches the bar only when its press came with no other modifier and no other key,
  pointer press or wheel came in between, so Alt+Tab and Alt+drag never open the bar; pressed
  again, it leaves the bar.
- **AM12: the active bar.** While the keyboard is on the bar (F10, Alt alone) every key is
  consumed: Left and Right move across the titles, Down, Up, Enter and Space open a menu with its
  first enabled item highlighted, a title's letter opens it, Escape, F10, Tab and Alt leave. In a
  menu of the bar Right opens the highlighted item's submenu if it has one, otherwise the next
  title's menu; Left in the first menu goes to the previous title; Escape in the first menu goes
  back to its title, a second Escape leaves; F10 leaves everything. Choosing an item or a press
  outside leaves the bar. A second press on the open title closes its menu.
- **AM10: mnemonics.** Each name's letter is the Fluent attribute `.mnemonic` (read with
  `Localizer::format_attribute`), compared in lower case; inside an open menu the letter alone (or
  with Alt, never with *Primary* or *Secondary*) chooses its item. The underline goes under the
  first occurrence of the letter at the start of a word, otherwise under its first occurrence
  ("Save **a**s…"). Underlined while Alt is held or while the bar is used from the keyboard,
  never on macOS. The letters are recorded in the glossary (`menu_mnemonics`) and tested in the six
  languages (a letter of the name, unique among siblings).
- **AM12: accessibility.** The bar is a `MenuBar`; its titles are menu items with `has_popup`,
  `expanded` and the letter as `access_key`; while the bar is active the accessibility focus is its
  title; AccessKit's click on a title opens its menu.
- **AM15, measured:** moving the pointer from File to Edit with File's menu open, 6.7 M
  instructions (one menu closed, the other opened where none was drawn before).

## Precisions of the implementation (F2.11e1, approved by the owner on 2026-11-23)

Before writing, the owner split F2.11e in F2.11e1 (the description, `muda`, the states, CI) and
F2.11e2 (the application menu's system items and the Window menu with their texts) and approved
points 1–8 of the step, with no check by hand on a Mac for now (CI only, ADR-0040 W9). While
writing, the rest:
- **AM9: two layers.** The menus as the system shows them are first a **description** in plain
  data, `SystemMenu`, built by `Ui::system_menu` from the one menu model and the registry, with
  every name, shortcut and state already resolved; it is built and tested on every platform, so
  Linux CI checks what the Mac will show. The system's menu itself is behind the trait
  `SystemMenuHost` in `platform/menu/`: `muda` on macOS (compiled there only), nothing elsewhere
  (`install` answers `None`, the drawn bar is used).
- **AM9: the items with a role.** `SystemMenu::for_macos` moves the action items with the roles
  About, Preferences and Quit, from wherever they are, into the application menu named after the
  program, in that order with separators between the groups, and tidies the menus they left: no
  separator at the start or end of a menu, never two in a row, no empty submenu. `winit`'s default
  menu is off (`with_default_menu(false)`): until F2.11e2 the application menu holds only our
  items (no Services, Hide, Show all, no Window menu).
- **AM9: choosing an item.** `muda` calls its handler on the main thread; the handler sends the
  action through the event loop's proxy (behind a mutex, because `muda` asks for a `Send + Sync`
  handler) as `ShellEvent::MenuAction`, which reaches `Ui::run_action`: the same path as a
  shortcut and the drawn menus (AM13 included); a drawn menu still open closes first. The system's
  menu is installed once, in `resumed`, when macOS's application object exists.
- **AM2, AM13: the states.** The registry's marks of changed actions keep **one** reader, the
  interface (choice 3a): once a system menu was asked for, it keeps the actions it drained at each
  frame until the window takes them with `take_menu_updates` after every batch of events, and the
  window tells `SystemMenuHost::update`. The six editing actions (Cut, Copy, Paste, Select all,
  Undo, Redo) depend on the focused field without the registry knowing, so the interface also
  compares their states with those the system's menu last got and hands on the ones that differ.
- **AM5, AM9: shortcuts.** `muda` 0.21 takes **logical** keys (`KeyAccelerator`, a character), as
  AM5 stores them: the feared limit to physical keys does not exist. The modifiers become macOS's:
  *Primary* is ⌘, *Secondary* is ⌃, Alt is ⌥. The system's menu shows only an action's **first**
  shortcut (a menu item has one key equivalent); the others keep working through the window.
- **AM15: tests.** The description has unit tests and `tests/system_menu.rs` on every platform;
  `tests/system_menu_macos.rs` (its own `main`, answering `nextest`'s listing) builds the menu for
  real with `muda` on macOS's main thread in CI.
- **ADR-0036 B5, measured** (a one-off CI workflow on macOS, removed afterwards): the `orchestra`
  release binary grows by 313 808 bytes (7 220 432 → 7 534 240, +4.3%), by 248 032 once stripped
  (6 382 800 → 6 630 832, +3.9%). `muda` brings four new crates (`muda` 0.21.2,
  `crossbeam-channel`, `crossbeam-utils`, `keyboard-types`; `objc2` was already there); Cargo's
  per-crate times add about 8 s of work to a clean release build (`muda` 5.2 s, the other three
  2.3 s, `orchestra-ui` +1.5 s), while the wall-clock difference on the shared runner was +11 s
  and +1 s in two runs. Linux and Windows pay nothing. The cost is accepted; it is measured again
  when `muda` changes minor version.

## Precisions of the implementation (F2.11e2, approved by the owner on 2026-11-23)

Before writing, the owner approved four choices: no About item until it exists as an action with
its window (F2.12), on every platform (1); macOS's names given by the application as resolved
texts (2); a Window menu built in macOS's description only (3); macOS's system shortcuts among
the fixed keys there (4). While writing, the rest:
- **AM9: the system's items.** A new kind of item, `SystemItem::System { command, name }`, for
  what macOS itself carries out (`SystemCommand`: Services, Hide, Hide Others, Show All,
  Minimize, Zoom, Bring All to Front); no action of ours runs and the registry does not know
  them. `muda` builds each with its predefined item, named with our text and carrying macOS's
  shortcut. They are not in the menu model: Linux and Windows have no such items.
- **AM9: the application menu** (choice 2). `SystemMenu::for_macos(menus, app_name, texts)` puts,
  group by group with lines between, About (when it exists), Preferences renamed
  `texts.settings` ("Settings…", macOS 13 and later), Services, Hide / Hide Others / Show All,
  Quit renamed `texts.quit` ("Quit Orchestra"). `SystemTexts` holds the ten names, resolved by
  the application from the catalogues (`orchestra_app::system_texts`): the messages `menu-mac-*`
  name the program through `{ app-name }`, placed where each language puts it, without Fluent's
  isolation marks. The names are Apple's own in each language (glossary `mac_*`: Firefox's macOS
  menus, Apple's guides of Motion and Pages), in title case in English as macOS writes them,
  although our own menus use sentence case.
- **AM9: the Window menu** (choice 3). Minimize, Zoom, a line, Bring All to Front, inserted
  before the submenu whose role is *Help*, or last without one, and given to the system with
  `set_as_windows_menu_for_nsapp` (which appends the window list). A submenu of the model with
  the role *Window* is kept instead, the system's items first and its own after a line.
- **AM8: macOS's system shortcuts** (choice 4). On macOS ⌘H, ⌥⌘H and ⌘M (with neither ⌃ nor ⇧)
  are fixed keys: `Shortcut::is_fixed` refuses them, because the system's menu carries them out
  before the window sees the key. No default used them; ⌘Q and ⌘, stay our actions' own.
- **AM15: tests.** The description's tests on every platform (the two menus, the renamed role
  items, the Window menu before Help, last, or merged into the model's own), the fixed keys, the
  ten names in the six catalogues (the program's name in Hide and Quit, no isolation mark, the
  ellipsis of Settings), and `muda` building the system's items on macOS CI.
- **Not verified by hand** (no Mac, ADR-0040 W9): AppKit may add items of its own (Start
  Dictation and Emoji & Symbols in an Edit menu, Enter Full Screen near a View menu), which could
  duplicate View → Full screen. To be looked at the first time a Mac is available.

## Precisions of the implementation (F2.12a4a, approved by the owner on 2026-11-24)

- **Values of a choice in a menu.** `MenuItem::Choice { name, checked, value }` (`MenuModel::choice`)
  is a value of a drop-down's list (ADR-0050 DG9): drawn with a check mark when it is the value in
  use, `MenuItemRadio` for assistive technologies, chosen like an action (Enter, Space, the release
  of an armed menu) but reported to the menu's owner as `WidgetEvent::Chosen(value)` instead of
  running an action. A widget opens such a list below itself with `EventCx::open_choices` (closed
  with `close_choices`), carried out at the next frame. Choices never reach the system's menus.
- **One shortcut behind a dialog.** The action a large dialog names as `closed_by` closes that dialog
  while it is on top (ADR-0050 DG8); every other non-editing action stays off behind a dialog.

## Precisions of the implementation (F2.12c1, approved by the owner on 2026-11-25)

The shortcut editor of AM7, in the Preferences' Keyboard section (ADR-0050's precisions of
F2.12c1 for its layout). The owner followed every recommendation (choices 1–8).

- **Capturing a shortcut** (choice 2): a widget of the interface, `ShortcutCapture`, takes the
  next key with the modifiers held. A modifier alone is waited past; Escape cancels (with any
  modifier); Tab is not handled, so the focus moves on, and the focus leaving cancels; a **fixed
  key** (AM8) is refused with a message (the application says why) and the capture goes on;
  anything else is the shortcut, read with the lookup's own rule (`candidates`: the logical key,
  the keypad apart; `WidgetEvent::Key` carries the physical key for this). Since the focused
  widget sees a key before the actions (AM4), the dialog's own `closed_by` shortcut is captured
  too instead of closing the Preferences.
- **Conflicts** (choice 3): a captured shortcut another action of the context has opens a question,
  *"Ctrl+N is already assigned to "New""*, with *Reassign* as the **default** button (the user
  pressed the combination on purpose) and *Cancel*. *Restore defaults* asks the same when some of
  the action's defaults belong to others now, listing each as a detail. The registry does both
  all or nothing: `Registry::reassign` (adds the shortcut after the action's own, taking it from
  its owner) and `Registry::restore_reassigning`; `owner_of` and `restore_conflicts` tell what
  would be taken.
- **Saving** (choice 5): every change applies at once and the settings file stores the
  differences from the defaults (`Registry::overrides`), as AM7 says.
- **Covered global shortcuts.** AM7's "the editor shows it" has nothing to show while every action
  is global; it comes with the views' contexts (F2.21), a recorded limit.
- **New registry methods** for the editor: `ids()` (registration order) and
  `shortcut_label(shortcut)` (any shortcut in the platform's style, not only the first).

The owner checked the editor by hand on 2026-11-25 (search, adding, a fixed key, a conflict,
removing, restoring, the shortcuts kept after a restart): it works.


## Precision of F2.21c2b1: the notation view's context (accepted with ADR-0064, 2026-12-20)

- **AM3:** the first view context, `notation`, is made by `crate::actions::registry` before the
  actions (`Registry::add_context`) and opened by the score area; `Registry::context(name)` finds
  it again. Its eight actions (`notation.previous-bar`, `next-bar`, `extend-previous-bar`,
  `extend-next-bar`, `note-up`, `note-down`, `first`, `last`) use Primary or Alt with an arrow,
  Home or End, are repeatable, and are in no menu (their messages have no `.mnemonic`).
- **AM8 applied:** the plain arrows and Shift+arrows of the score are the column of pages' own
  handling, never actions (ADR-0064 KS2). The scroll area no longer turns an arrow held with
  Primary, Secondary or Alt into a scroll: it bubbles on to the actions.
- No shortcut of the context covers a global one yet, so the shortcut editor's display of AM7's
  covering stays to be written.
