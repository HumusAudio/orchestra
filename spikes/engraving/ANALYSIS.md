# F2.16 — Engraving architecture: analysis of the alternatives (stage 1 of 3)

Status: stage 1 (this analysis), written on 2026-12-03, **waiting for the owner's review**. Stage 2
is the prototype with measurements (§12, same crate as this file), stage 3 the draft ADR. Same
method as F1.06 (`spikes/model/ANALYSIS.md`).

Answers the owner gave before the analysis started (2026-12-03):

- **A.** User-chosen engraving data (forced stem direction, system and page breaks, manual nudges)
  lives in the document as a layer of its own; this ADR fixes the principle, each kind is
  implemented in the step that first needs it (§8).
- **B.** Both a **page view** and a **continuous view** are foreseen by the architecture (§9).
- **C.** The prototype is part of this step (§12), even if it means splitting F2.16 into F2.16
  (ADR) and F2.16b (prototype).

## 0. Binding context

| Source | What it imposes on the engraving |
|---|---|
| ADR-0003 | Notation is a *projection* of the one document: everything the layout computes is a **derived cache** keyed by model IDs, never saved, never edited directly. Every edit is a command. |
| ADR-0007 | Re-layout after editing one note **≤ 16 ms**; scroll/zoom of 100 bars × 10 staves at ≥ 30 fps software; opening 100 bars ≤ 1 s. Rule 4: **never recompute the whole score for one note**. Rule 2: choose the structure first, annotate complexities, then measure. |
| ADR-0022 | IDs never reused; events in one chunk per (voice, bar) with bar-relative offsets; voices belong to the instrument and **every event names its staff** (cross-staff voices); one editing thread; background readers take a **snapshot** (≈ 1.4 ms on the heavy score). |
| ADR-0024 | Figure + dots stored, tuplets on the event, ties as forward links, grace notes at zero metric duration, clefs per staff, keys per document with per-instrument exceptions, performance offsets inside the note (not the engraver's business). |
| ADR-0026 §5 | Every transaction, undo and redo returns a **`ChangeSet`**: changed (voice, bar) cells, inserted/removed/replaced objects, structural bar changes, `meter_from`, `tempo_from`, `form`. It is `#[non_exhaustive]` so that layout can ask for more. |
| ADR-0039 | `ui` draws a **display list of segments**; a piece that changes re-records only its segment, damage is tracked per segment. Logical coordinates, the scale applied by the backend. |
| ADR-0044 | `notation-layout` reads Bravura's metrics and outlines **through `orchestra-text`**, never on its own; `docs/ARCHITECTURE.md` lets it depend on `core-time`, `core-model` and (from F2B) `text`. |
| ADR-0014 §4 | The score page follows the theme, with an option for white paper; print and PDF always light. Colour is a drawing concern, not a layout one. |
| CLAUDE.md §6 | Identical visual identity on every platform. Layout output that differs between Linux, Windows and macOS would break it (and the screenshots of the guides). |

Out of scope here, decided in their own steps: the SMuFL metadata and primitives (F2.17), the
spacing formula and its parameters (F2.18, ❓ decision already listed), beaming rules (F2.18),
the line-breaking cost function (F2.20), the view's scrolling, zoom and selection (F2.21).
This ADR only fixes the **pipeline, the caches, the invalidation, the threads, the output and the
hooks** those steps plug into.

## 1. What the literature and existing programs do

Checked on 2026-12-03:

- **Horizontal spacing: springs and rods.** Gourlay (1987, *Spacing a Line of Music*, Ohio State
  OSU-CISRC-10/87-TR35) models a line of music as springs between successive onsets, with
  constants derived from durations (space grows with the logarithm of the duration), and
  "blocking widths" (rods) that keep symbols from colliding; a line is justified by applying one
  **force** to all its springs. Haken and Blostein (ICMC 1995) give a faster rod pass. Renz's
  thesis (*Algorithms and Data Structures for a Music Notation System based on GUIDO Music
  Notation*, TU Darmstadt 2002, §4.5.1) describes both and states that most notation programs use
  variations of Gourlay; LilyPond's documentation describes its own engine the same way ("the
  spacing engine translates differences in durations into stretchable distances ('springs')").
- **Line breaking: dynamic programming over "system slices".** Hegazy and Gourlay (1987, *Optimal
  line breaking in music*, OSU-CISRC-8/87-TR33) adapt Knuth–Plass: each slice (normally a bar)
  has a **space–force function**; the badness of a candidate line is how far the force needed to
  fill the line is from an optimal force; a DP keeps the best predecessor of each break. Cost
  O(n · λ · merge), λ = the most slices per line (Renz §4.5.2, Algorithm 3, who also adds an
  optimal page fill). LilyPond's `Constrained_breaking` is "a dynamic programming solution to
  breaking scores into lines", also with exact system counts.
- **Incremental layout is the hard part in practice.** MuseScore's developer notes ask for a
  one-pass incremental layout that re-lays out "only the modified part of the score", while its
  issue tracker shows edits (even adding an articulation) triggering a full layout and layout time
  growing with score size; a discussion on GitHub (#22549) asks not to re-lay out the score after every key
  stroke when typing fast. That is exactly the failure ADR-0007 rule 4 forbids, so the design
  below makes incrementality structural, not an optimisation added later.

The decisive observation from the spring model: **everything that does not depend on the final
width of a line can be computed per bar and cached** (glyphs, rods, spring constants). Only the
force — one number per system — and what depends on final x positions (beam slopes, slurs,
hairpins, ties across the system) is computed per system. That split is the backbone of §2.

## 2. The pipeline (Q1)

Four stages, each one a cache keyed by model IDs, each one fed only by the stage below and by the
model:

| Stage | Unit | Input | Output | Depends on the line width? |
|---|---|---|---|---|
| **S1 — Cell** | one (staff, bar) | the events of every voice drawn on that staff in that bar, the context in force (clef, key, meter, accidentals carried by ties) | glyphs in bar-local coordinates anchored to **rhythmic columns**, stem directions, the cell's rods and springs, its "context out" | no |
| **S2 — Column** | one bar, all staves of the layout | the S1 cells of that bar | the bar's merged **space–force function**, its natural and minimum widths, the barline and the bar-level items | no |
| **S3 — Breaking** | the whole layout | the S2 summaries, forced breaks, the page/system geometry | the ranges of bars of each system (and of each page) | it decides it |
| **S4 — System** | one system | its bars' S1/S2, the force that fills the width | final x of every column; beams, slurs, ties, tuplet brackets, hairpins, ottavas, volta brackets; vertical placement of the staves (skylines); the **engraved system** handed to `ui` | yes |

Alternatives considered:

- **P-A (recommended): the four stages above.**
- **P-B: one stage per system** (lay out a system from the model in one go, MuseScore-style).
  Simpler, but every edit re-engraves at least a whole system *and* the breaking needs the width
  of every bar, which then means engraving every bar again: the cost of one note grows with the
  size of the system and, when breaks move, with the rest of the score.
- **P-C: per-event incremental layout** (each event re-laid out alone). Finer than needed: a bar
  is the smallest unit in which accidentals, beams and voice collisions can be decided, so the
  cell is the natural unit.

## 3. Cache granularity and keys (Q2)

- **S1 per (staff, bar), not per (voice, bar).** Voices on the same staff collide (stems, rests
  moved out of the way, shared or offset noteheads), and since ADR-0022 a voice may draw some
  events on another staff of its instrument. So the S1 cell is (`StaffId`, `BarId`) and reads the
  events of all the instrument's voices that land on that staff.
- **Keys are IDs, never indices.** Inserting a bar does not shift any cached cell: `BarId`s keep
  their identity (ADR-0022 §3). The bar *order* comes from the model's bar list at S3 time.
- **The context of a cell.** A cell also depends on what comes before it: the clef, key and meter
  in force, the accidentals carried into the bar by ties, the courtesy accidentals, the beat
  grouping. Each S1 cell records a small **context in** (what it read) and **context out** (what
  it passes on). After a cell is recomputed, the next cell is recomputed only if the context out
  changed — the **early cutoff** of incremental computation systems. A clef change at bar 1 then
  costs every bar up to the next clef change, which is the real dependency, and no more.

Two strategies to compare in the prototype (§12):

- **C-A (cell cache):** S1 per (staff, bar) + S2 per bar; an edit recomputes its cells and then
  merges the bar's column from the cached cells.
- **C-B (column cache):** no separate S1; one cache entry per bar holding all staves. Less
  bookkeeping, fewer allocations, but an edit on one staff re-engraves every staff of the bar
  (30 on the heavy score).

Recommendation: **C-A**, unless the prototype shows that C-B is within budget with margin and
clearly simpler.

## 4. Invalidation from the `ChangeSet` (Q3)

The `app` hands each `ChangeSet` to the layout (ADR-0026 §5: no observers in the model). Mapping:

| `ChangeSet` entry | Invalidates |
|---|---|
| a (voice, bar) cell | S1 of every staff of the voice's **instrument** in that bar (an event may have moved staff; instruments have ≤ 16 staves, ADR-0022), then S2 of the bar, then S4 of its system |
| inserted/removed/replaced event or note (by ID) | already covered by its cell; the ID also selects spanners that touch it (slur index, `ties_into`) → S4 of the systems they cross |
| a clef, key or meter change | the cells from that bar on, **with early cutoff** (§3) |
| `meter_from` | S1 of the cells from that bar on (bar lengths, beat grouping, displayed numbers), with early cutoff |
| structural (bars inserted/removed) | new cells computed, removed ones dropped; S3 from the first touched bar |
| `form` | barlines, voltas, bar numbers (numbering style): S2 of the bars involved and S4 of their systems; repeat-dependent numbering from the first changed bar |
| slurs, hairpins, dynamics, tempo marks, ottavas (objects) | S4 of the systems they cross; S2 too when the object takes horizontal room |
| `tempo_from` | nothing (the score does not show the tempo *map*, only tempo marks, which are objects) |
| any S2 width that changed | S3 from that bar (§6) |

Expected need for more detail (to confirm in stage 2): a clef or key change is visible today only
as an inserted/replaced object; the layout must find its bar and staff from the ID, which the
model already answers. If the prototype shows a gap, the ADR asks for one more `ChangeSet` field
(allowed by its `#[non_exhaustive]`).

## 5. Threads (Q4)

- **T1 — Synchronous and incremental on the interface thread.** The command is applied, the
  `ChangeSet` goes to the layout, the layout updates its caches, the frame is drawn. No copies, no
  races, no stale frames. It fails only if an edit's re-layout exceeds 16 ms.
- **T2 — A layout worker on a snapshot** (ADR-0022 §7). The interface never waits, but each edit
  costs a snapshot (≈ 1.4 ms heavy), the frame after an edit may show the old layout (a visible
  lag exactly when the user types notes), and the caches live on another thread.
- **T3 — T1 for edits, a worker only for the bulk work**: the first layout of a large score at
  opening (every S1 and S2 cell is needed by the breaking) runs on a worker over a snapshot, with
  the visible pages first; after that, edits are synchronous.

Recommendation: **T1 for edits**; whether the opening needs T3 is decided by the stage-2
measurement of a full layout of the heavy score (1 000 bars × 30 staves) against the opening
budget. The caches are designed to be built on any thread (`Send`, no interior mutability), so
choosing T3 later costs no redesign.

## 6. Line breaking and incrementality (Q5)

The algorithm and its cost function are F2.20's; the architecture must make the following
possible:

- **B-greedy:** fill each system until the next bar does not fit. O(n), local: an edit affects
  its system and, if a bar moves over, the following ones until breaks coincide again.
- **B-optimal (Hegazy–Gourlay / LilyPond DP):** better-looking, but an edit at bar k can move the
  breaks **before** k, because the global optimum changes. While the user types, systems above
  the caret would jump.
- **B-optimal with frozen prefix (recommended):** the DP is rerun from the **start of the edited
  system**; the systems before it are kept as they are. The DP's prefix state is cached per bar,
  so the cost is O((n − k) · λ · merge) on the tail only, and the stage 2 prototype measures it on
  the heavy score. A full re-optimisation runs on explicit request or when nothing has been typed
  for a while (F2.20 decides), never on every key stroke.

Forced breaks (§8) are fixed points of every variant. The **continuous view** has no breaking at
all: one system of infinite width at the natural force (§9).

## 7. Output, units and determinism (Q6)

- **What `notation-layout` hands to `ui`:** per system, an **engraved system**: positioned items
  (SMuFL glyph by code point, line, filled polygon or Bézier for slurs and ties, text run) in
  **staff spaces**, relative to the system's origin; each item carries the **model ID** it
  represents (`EventId`, `NoteId`, `SlurId`, `BarId`…) for hit testing and selection (F2.21) and
  later accessibility. No colours (tokens are chosen by `ui`: selection, playback cursor, white
  paper, ADR-0014 §4), no pixels.
- **`ui` maps one engraved system to one display-list segment** (ADR-0039 D1), so an edit
  re-records one segment and the damage is that system. The page view adds page frames.
- **Geometry numbers.** Options: **G1** `f32` in staff spaces; **G2** fixed-point integers (e.g.
  1/1024 of a staff space). Musical time stays exact (`Position`, `Duration`) up to S1; geometry
  is not musical time. Recommendation: **G1**, with a **determinism rule**: layout uses only
  IEEE-754 correctly rounded operations (`+ − × ÷ sqrt`, comparisons), never library
  transcendental functions (`log2`, `pow`, `sin`, which differ between platforms' math
  libraries) and no fused multiply-add the compiler may choose per target. The logarithm of the
  spacing formula comes from a table over note values or from our own deterministic function.
  A golden test of an engraved system's numbers runs in CI on all three platforms. G2 would
  remove the question but makes slurs, beam slopes and Bézier control points awkward.

## 8. User-chosen engraving data (owner's answer A) (Q7)

Principle for the ADR, implementation in the step that first needs each kind:

- A **third layer** in the document, separate from the written intent and from the performance:
  *engraving choices*. Never a copy of computed positions: an override is either a **choice**
  (stem up, tie below, force a system break here) or a **delta** from the automatic position
  (move this dynamic 1.5 staff spaces down), like the performance offsets of ADR-0004 are deltas.
  When the automatic layout changes, a delta still means "relative to where it would be".
- Keyed by model IDs (the event, note, slur, bar), changed only by commands (one undo history,
  ADR-0003), saved in the project file with a format version and migration when the first kind
  arrives (ADR-0029, CLAUDE.md §9).
- **Scope:** some choices are musical and hold in every layout (stem direction of a voice, tie
  direction); others belong to one layout (system and page breaks, staff spacing, nudges),
  because the full score and a part break differently. The model gains the notion of a **layout**
  (an ID, its instruments, page geometry, concert or transposed pitch) when parts arrive (after
  F2B, SCALETTA §5); until then there is one implicit layout and every override is stored with
  that layout's scope, so adding parts needs no migration of meaning. (Commercial programs make
  the same distinction between "local" and "global" properties.)
- Expected first users: forced system breaks in F2.20, forced stem direction in F2.22.

## 9. Page view and continuous view (owner's answer B) (Q8)

Both views run the same S1, S2 and S4 code and share the S1/S2 caches; only S3 differs:

- **Page view:** S3 breaks systems and pages within the page geometry.
- **Continuous view:** one system per layout, infinite width, natural force, no breaking;
  `ui` shows a horizontal window of it. An edit costs S1 + S2 + the S4 of the bars around it,
  so S4 for the continuous view works on a **window of bars**, not on the whole system: the
  "system" is cut into fixed-length segments (a few bars each) for S4 and for the display list,
  so a 1 000-bar continuous system never re-records as one block.

Suggested order (it follows the SCALETTA as it is): F2.18–F2.19 show their bars in the continuous
view (one system, no breaking needed), F2.20 brings systems, breaks and the page view.

## 10. Other hooks the ADR fixes

- **Fonts:** `notation-layout` depends on `orchestra-text` for Bravura (ADR-0044) from F2.17;
  SMuFL metadata (bounding boxes, anchors, engraving defaults) is parsed once and kept in a table,
  never at each layout.
- **Layout inputs that are not in the document**: staff size, page size and margins, view mode,
  concert/transposed pitch, spacing parameters (F2.18). A change of any of them invalidates
  everything that depends on it (a full layout, expected and allowed: it is not "one note").
- **What the layout never reads:** the playback, the tempo map, the unrolled path. The score
  shows what is written.
- **Errors:** an overfull bar (ADR-0022 §4) is laid out as written and marked, not repaired; the
  layout returns no `Result` for valid documents and uses `orchestra-invariant` for the
  impossible cases (sixth review).
- **Memory:** the S1 cache for the heavy score holds 30 000 cells; its size is measured in stage 2
  against the idle RAM budget (ADR-0007) and reported per cell.

## 11. Questions for the owner (summary)

| # | Question | Recommendation |
|---|---|---|
| Q1 | Pipeline | P-A: four stages S1 cell / S2 column / S3 breaking / S4 system |
| Q2 | Cache granularity | C-A, (staff, bar) cells with context in/out and early cutoff; C-B measured as the alternative |
| Q3 | Invalidation | the mapping of §4, `ChangeSet` extended only if the prototype finds a gap |
| Q4 | Threads | T1 for edits; T3 for the opening only if the measurement requires it |
| Q5 | Breaking and edits | optimal DP rerun from the edited system, earlier systems frozen while editing |
| Q6 | Output and numbers | engraved system per segment, staff spaces, model IDs on items; G1 `f32` with the determinism rule and a cross-platform golden test |
| Q7 | Engraving choices | third layer of choices and deltas, keyed by IDs, by commands, layout-scoped where it matters |
| Q8 | Views | same S1/S2/S4, S3 differs; continuous view in windows of bars; continuous first (F2.18–19), page view in F2.20 |

## 12. Stage 2: the prototype (plan)

A new spike crate `spikes/engraving` (separate workspace, never built by CI: the policy written at the top of
`spikes/Cargo.toml`), depending on `orchestra-core-time`, `orchestra-core-model` and
`orchestra-test-scores` (the normal and heavy plain scores: 100 × 10 and 1 000 × 30, ADR-0031).
The engraving is **fake but with real shapes of cost**: per event a notehead, a stem, an
accidental when the pitch needs one (with real per-bar accidental state), dots; rods from fixed
widths; springs from durations with Gourlay's formula; voices on a staff merged into columns;
greedy and DP breaking; S4 with a fake beam per beat group (needs final x) and slurs from the
model. Measured with Gungraun (instructions, ADR-0016) and, as a reference only, wall-clock on the
development machine:

1. full layout from scratch, normal and heavy (opening budget; decides T1 vs T3);
2. one note edited in the middle, C-A vs C-B (the 16 ms budget, Q2);
3. a clef change in bar 1 with another clef change at bar 50 (early cutoff);
4. a bar inserted at the start (structural: no cell should be recomputed but the new one);
5. breaking: greedy, full DP, DP from the edited system, on the heavy score (Q5);
6. memory of the caches per cell and in total;
7. the `ChangeSet` entries actually used, to see whether a field is missing (Q3).

Results go in §13 of this file, then the draft ADR (stage 3).
