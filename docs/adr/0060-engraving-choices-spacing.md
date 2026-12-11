# ADR-0060 — Engraving choices in the document: the spacing, file version 5

- **Status:** Accepted (owner, 2026-12-10; SCALETTA F2.20b1: choices S1–S9 of the analysis
  approved as recommended, then option 1 for the bars' factors, then this text, with the details
  SP1–SP8, after the code). Precision of SP8 (F2.20b2, choices Z1–Z4, owner, 2026-12-11): see
  the end.
- **Date:** 2026-12-10
- **Refines:** ADR-0056 EG11 (the engraving choices kept in the document: the second of them) and
  R1 (the spacing formula, whose constants become the document's defaults), ADR-0022 §2 (what the
  document holds), ADR-0026 §5, §6 and §9 (two new commands, what inserting and deleting bars do
  to a bar's factor), ADR-0029 (format version 5, see its precision of the same date), ADR-0059
  BR8 (the `layout` section of the file, which gains two entries).
- **Amends:** nothing.

## Context

The spacing tuned by eye in F2.18c1 (ADR-0056 R1: s₀ 2.0 staff spaces, a = 0.7, a padding of 0.45
between the ink of neighbouring notes) is only a default. The owner required on 2026-12-03 that
the user can make the music tighter or looser, with a wide margin, **globally**, **per bar** and
**per passage**, as engraving choices kept in the document (ADR-0056 EG11). Every notation
program offers the same: Dorico's note spacing options (globally, and per frame with "make into
system"), MuseScore's "spacing" style value and per-measure "stretch", Sibelius's note spacing
rule and its "make layout tighter/looser" on a selection, LilyPond's `spacing-increment` and
`shortest-duration-space` with `\newSpacingSection`.

F2.20b was split by the owner into **F2.20b1** (the model and the file, this ADR) and **F2.20b2**
(the engraving: the factors in the springs, the engine's invalidation, the benchmarks).

## Decision

### SP1 — Three global values, not four (S1, S2)

The global spacing is a `Spacing` of three values: the **density** (a factor on every ideal space),
the **contrast** (Gourlay's `a`: how much more room a longer note takes) and the **padding** (the
minimum gap between the ink of neighbouring columns). The ideal space is
`s₀ · (1 + a · log₂(d / d₀))`, so a factor on every ideal space is the same as a new s₀: keeping
both would give the user two controls for one effect. The density replaces s₀ as a setting (100
keeps s₀ = 2.0).

### SP2 — Whole numbers of hundredths, within ranges (S1)

Every value is a `u16` in hundredths: the density and a bar's factor 50–200 (default 100), the
contrast 30–100 (default 70), the padding 20–100 hundredths of a staff space (default 45). Two
documents with the same choices are exactly equal (the history and the file's canonical check
compare documents), the file never holds a decimal, and a hundredth is far below what the eye sees
on paper. A value outside its range cannot be built (`SpacingFactor::new`, `Spacing::new`:
`Violation::SpacingOutOfRange`), so neither a command nor a file can bring one in.

### SP3 — A bar's factor is a property of the bar (S3, option 1)

A bar's factor multiplies its ideal spaces, on top of the density. The document keeps the
factors in a hash map from the bar's `BarId` to its `SpacingFactor`, with **no ID of their own**:
at most one per bar by construction, found in O(1) by the engraver, no ID of the single counter
spent on them, a passage removed in O(bars). The forced breaks (ADR-0059 BR3) are objects with IDs
because they are a handful per score; the factors can be hundreds (one passage of 300 bars sets
300). The change set and the history name a factor by its bar, `ObjectRef::BarSpacing(BarId)`, as
they already name a staff's first clef by its staff (`ObjectRef::InitialClef(StaffId)`).

Rule 16 of `validate`: every bar with a factor is a bar of the document. The primitive edit
`RemoveBars` refuses bars that still carry a factor, so no transaction can leave one dangling.

### SP4 — Two commands (S2, S4)

- `Command::SetSpacing(Spacing)` sets the global spacing: one `Edit::SetInitial`
  (`Initial::Spacing`), reported as `ObjectRef::Spacing` among the replaced objects. Setting the
  spacing already there records no step.
- `Command::SetBarSpacing { bars, factor: Option<SpacingFactor> }` gives every bar named the
  factor, or takes the factors away (`None`): one bar, or a passage, **one undo step**. Per bar one
  edit at most (insert, replace or remove); a bar that already has what is asked gets none; a bar
  named twice counts once; one unknown bar refuses the whole command before any edit.

### SP5 — Bars inserted inside a passage join it (S5)

Bars inserted between two bars with the **same** factor take that factor too, in the same
transaction, so a passage stays whole. Bars inserted at the end of a passage, between two
different factors, at the start or at the end of the score take none: adding bars after a passage
does not make it grow. (The owner's first answer said "from the bar before"; this is its
refinement, approved with S5.)

### SP6 — A factor goes with its bar (S6)

Deleting bars deletes their factors, before the bars go; a meter rewrite that needs fewer bars
(`MeterMode::Rewrite`) deletes the factors of the bars it drops. Undo puts them back with the bars.
As for the breaks (ADR-0059 BR5), the factor belonged to that music.

### SP7 — In the file: version 5 (S8)

The `layout` section (ADR-0059 BR8) gains two entries, each omitted when it holds nothing:
`"spacing": {"density": 90, "contrast": 60, "padding": 50}`, only when it is not the default (all
three values required), and `"bar_spacing"`, one record per line in score order,
`{"bar": 10, "factor": 80}`. The migration `v4 → v5` changes nothing but the version number: a
version-4 file reads as a version-5 file with the default spacing (details in ADR-0029's
precision "Version 5"). A list out of score order, or naming a bar twice, is refused as not
canonical.

### SP8 — What reads the spacing (S7, S9)

No sound: playback and the DAW view read nothing of it. The engraver reads it from F2.20b2: the
density and the bar's factor multiply the springs' length per unit of force (`inv`), never their
minimum lengths, so a tighter bar never lets notes collide, and the line breaking still justifies
every system (ADR-0056 R58): globally the spacing changes how many bars fit on a line, locally a
tighter bar stays tighter than its neighbours inside a justified system. The contrast and the
padding replace the constants `SPACING_A` and `PADDING` of `column.rs`. Until F2.20b2 an edit of
the spacing makes the page view place every system again (the cautious "everything touched").
There is no interface yet: the commands get their controls with the notation view (F2.21) and
the editing (F2.22), so this step is `User-visible: no`.

## Alternatives rejected

- **A density factor and s₀ both as settings**: one effect behind two controls (SP1).
- **Floating-point values**: equality of documents and the file's bytes would depend on rounding.
- **A bar's factor as an object with an ID, like a break**: an ID per bar of a passage, a linear
  search per bar for the engraver, a quadratic removal of a passage; option 2 of the analysis (an
  extra index kept in step) had the same memory and ID cost plus an index to keep consistent.
- **A passage as one object over a range of bars** (first bar, last bar, factor): bars inserted
  inside would join it implicitly, but overlapping passages, a passage cut by deleting its end
  bar and a bar asked to leave a passage would each need rules of their own; per-bar factors and a
  command over many bars give the same editing with none of them.
- **Bars inserted after the last bar of a passage joining it**: appending bars to a tight passage
  would silently make it longer.
- **A ragged system before a forced break** (promised by ADR-0059 as an option "with the spacing
  of F2.20b"): left out of this step by the owner's choice of 2026-12-10, noted in SCALETTA.

## Consequences

- The model has a global `Spacing` and per-bar `SpacingFactor`s, two commands, rule 16 and the
  edits of inserted and deleted bars; the property test of the commands draws random spacing
  commands among the others (`op` 26).
- The project file moves to **version 5**: golden files `tests/golden/v5/` (`spacing`,
  `everything`); the files of versions 1 to 4 load through the chain.
- F2.20b2 makes the engraver read the spacing: the columns of every bar after a global change, of
  the bars named after a change of their factors, then the line breaking from the first of them.

## Precision of SP8 — the spacing in the engraving (F2.20b2, 2026-12-11)

Choices Z1–Z4 of the analysis of F2.20b2, approved as recommended by the owner.

- **SP8a — The scale is a force (Z1, option B).** The density and a bar's factor multiply every
  `inv` of the bar by the same number `k` (their product, `column::scale_of`, 0.25–4.0). Scaling
  every `inv` leaves every minimum unchanged (a one-spring rod does not read `inv`; a chain rod
  is met by the force `rod / Σ k·inv`, which gives each spring the same `inv · rod / Σ inv`), so
  the bar's width under force F is exactly its unscaled width under k·F. `BarColumns` keeps its
  springs unscaled and a `scale` that `width`, `column_x`, `stretch_below`, `stretch_total` and
  `last_threshold` apply to the force: a change of the density or of a passage's factors costs
  O(1) per bar, reads no cell, and piles up no rounding when a factor goes back to 1.00. This
  is SP8's "multiply `inv`" computed exactly; option A (scaling the springs when the columns are
  built) gave the same widths at the cost of building every column of the passage again.
- **SP8b — Contrast and padding rebuild (Z2).** They change the springs' shape (the contrast in
  `space(d)`, the padding in every rod): `column::SpacingRule { contrast, padding }`, built from
  the document's `Spacing`, is given to `BarColumns::build`, and a change of either builds the
  columns of every bar again from the cached cells (no cell engraved). The constants
  `SPACING_A` and `PADDING` of `column.rs` are gone: the defaults live once, in
  `Spacing::DEFAULT`. The hundredths become `f32` by one correctly rounded division, so the
  defaults give exactly the bits of 0.7, 0.45 and 1.0 used before, on every platform (the golden
  numbers of F2.18c2 do not move).
- **SP8c — What is recomputed (Z3).** `Engraver::apply` compares the document's spacing with the
  one it kept (O(1)) and reads the `ObjectRef::BarSpacing(bar)` of the change set: the bars
  rescaled are reported like changed bars (`changed_bars`, `changed_at`, `widths_changed`,
  `Update::rescaled`), so the breaking solves again from the first of them and the page view
  places again only their systems and those the breaking moved; `ObjectRef::Spacing` and
  `ObjectRef::BarSpacing` no longer make it place every system.
- **SP8d — Force 1 is the natural spacing at the chosen density (Z4).** The breaking's cost and
  the last system's natural spacing (ADR-0056 R58, P3) read the scaled widths, so they follow
  the density with no change of their own.
