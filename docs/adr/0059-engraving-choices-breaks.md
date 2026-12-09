# ADR-0059 — Engraving choices in the document: forced system and page breaks, file version 4

- **Status:** Proposed (owner, 2026-12-09; SCALETTA F2.20a3b: choices B1–B10 of the analysis
  approved as recommended, then this text, with the details BR1–BR8, after the code).
- **Date:** 2026-12-09
- **Refines:** ADR-0056 EG11 (the engraving choices kept in the document: the first of them),
  ADR-0022 §2 (what the document holds: a list of breaks next to the groups), ADR-0026 §5, §6 and
  §9 (one new command, a new list of the change set, what deleting bars does to a break; see its
  precision §15), ADR-0029 (format version 4, see its precision of the same date), ADR-0056 R58–R63
  (the line breaking of F2.20a3a, which now has fixed points).
- **Amends:** nothing.

## Context

ADR-0056 EG11 says that what the user decides about the look of the score on paper (where a line
ends, which way a stem points, how tight the spacing is) is a third layer of the document, apart
from the written intent and the performance, saved and undone like everything else. F2.20a3a
broke the bars into systems optimally (S3); the first choice a user needs on top of it is the
**forced break**: "a new system here", "a new page here". Every notation program has both
(Dorico's system and frame breaks, Sibelius's and MuseScore's system and page breaks, LilyPond's
`\break` and `\pageBreak`), and Gould's *Behind Bars* (the chapter on layout) treats them as the
editor's ordinary tool for phrasing the page.

The decisions B1–B10 were analysed on 2026-12-09 and approved by the owner as recommended.

## Decision

### BR1 — Two kinds: system and page (B1)

`BreakKind::System` starts a new system at the bar; `BreakKind::Page` starts a new system at the
top of a new page, and so implies the system break. "Keep these bars together" (forbidding a break
inside a run) is not part of this step: a note in SCALETTA's "Oltre".

### BR2 — Before a bar, by ID (B2)

A break stands **before the bar that opens the new system** (Dorico's convention: "from here a new
system"), named by the bar's ID. Inserting or deleting bars before it does not move it: it stays
with the music it was put before.

### BR3 — The first engraving choice of the document (B3)

A break is a [`SystemBreak`]: an ID (one more kind of the single counter, ADR-0022 §1), the bar
and the kind. The document keeps **one list of breaks, sorted by ID** (creation order), a pure
function of its breaks, as undo needs. The breaks belong to the score's one implicit layout: when
parts with layouts of their own arrive, these stay the full score's, with the same meaning.

Rule 15 of `validate`: a break never stands on the **first bar** (a system starts there anyway),
and a bar has **at most one** break.

### BR4 — One command (B4)

`Command::SetBreak { bar, kind: Option<BreakKind> }` puts a break of `kind` before `bar`, changes
the kind of the one already there (same ID), or removes it (`None`): one edit at most, one undo
step. Asking for what is already there changes nothing and records no step. A break on the first
bar is refused (`Violation::BreakOnFirstBar`) before an ID is taken.

### BR5 — A break goes with its bar (B5)

Deleting bars deletes the breaks on them, like the dynamics inside the run (ADR-0026 §6).
Deleting the first bars also deletes the break on the bar that becomes the first one (rule 15).
A meter rewrite that needs fewer bars (`MeterMode::Rewrite`) deletes the breaks of the bars it
drops: the music they stood before has moved into the bars kept. The primitive edit
`RemoveBars` refuses bars that still carry a break, and a bar that would become the first while
carrying one, so no transaction can leave a break dangling.

### BR6 — The change set: the bars of the breaks

`ChangeSet::breaks_changed()` lists the bars whose break was set, changed or removed, read from
the break itself while the edit applies it (a removed break no longer says where it was). The
engraver's cells and columns ignore it; the breaking (S3) re-breaks from the system before the
first such bar (BR7); playback reads nothing there (B9): a break changes **no sound, no cell, no
form**.

### BR7 — Fixed points of the line breaking (B7)

A forced break before bar `f` is a fixed point of S3: no system holds both bar `f − 1` and bar
`f`. The optimal programme of ADR-0056 R58 is unchanged: the runs tried from a bar stop before the
first forced break after it, and the segments between forced breaks are scored as before. The
system before a forced break is **justified** like any other (Dorico's and MuseScore's
behaviour); only the score's last system keeps its natural spacing (R60). A system after a page
break starts a new page of the page view (`System::starts_page`).

After an edit, a break set, changed or removed before bar `f` counts as a change of the widths of
bars `f − 1` and `f`: the update runs from the system holding bar `f − 1`, and the systems before
it stay (EG5). Measured on the heavy score: 32 000 instructions (≈ 0.03 ms) for a break set before
bar 500.

### BR8 — In the file: version 4, a `layout` section (B6)

The engraving choices get a section of their own in the file, `layout`, between the tracks and the
settings, omitted when empty: today `"layout": {"breaks": [...]}`, one record per line,
`{"id":100,"bar":10,"kind":"page"}` with `kind` `"system"` or `"page"`. The stem directions of
F2.22 and the spacing of F2.20b will join this section. The migration `v3 → v4` changes nothing but
the version number: a version-3 file is a version-4 file without breaks (details in ADR-0029's
precision "Version 4").

## Alternatives rejected

- **A flag on every bar**: a bar carries its meter data and nothing else (ADR-0022), and the
  engraving choices would be spread over the musical data instead of standing apart as a layer.
- **Breaks by bar index**: inserting a bar would move every later break onto other music.
- **No ID, the bar as the key**: every object of the document has an ID, which the change set, the
  history and the file use; a break is no exception.
- **Separate commands to add, change and remove**: the user thinks "a break here, of this kind, or
  none"; one command covers the three cases and keeps the ID an internal detail.
- **The breaks inside the `document` section of the file**: they would mix with the written intent;
  a section of their own makes the third layer of EG11 visible in the file too, and gives the
  later engraving choices a place.
- **A ragged system before a forced break** (natural spacing, like the last system): no notation
  program does it by default; a short system before a break is justified, and a user who wants it
  ragged will get that as an option with the spacing of F2.20b.
- **Moving a break to the next bar when its bar is deleted**: the break was put before specific
  music; carrying it elsewhere would make a layout the user never chose.

## Consequences

- The model has a new kind of object with its command, undo, change-set list and rule 15; the
  property test of the commands draws random break commands among the others (`op` 25), the
  engraving oracle too (`op` 27).
- The project file moves to **version 4**: golden files `tests/golden/v4/` (`breaks`,
  `everything`); the files of versions 1 to 3 load through the chain; the reference scores'
  fingerprints change (the full preset now has its breaks, B10: 2 in the normal score, 29 in the
  heavy one; the plain preset only by the version number).
- The line breaking has fixed points and the page view starts pages at page breaks.
- No interface yet: setting a break from the keyboard or a menu comes with the editing of
  F2.22.
