# ADR-0056 — Engraving architecture: four cached stages, cells with early cutoff, lazy systems

- **Status:** Accepted (owner, 2026-12-03, as drafted; precision of EG12 approved by the owner
  in F2.17a, 2026-12-03; engraving rules v0 approved by the owner in F2.18a, 2026-12-03; beams approved by the owner in
  F2.18c1, 2026-12-03; the reach of a change and the beat layout per bar approved by the owner
  in F2.18b2b, 2026-12-04; chord marks and changes inside a bar approved by the owner in
  F2.19a1, 2026-12-04; tuplets approved by the owner in F2.19a2, 2026-12-04; grace notes approved by the owner in
  F2.19a3, 2026-12-04; ties approved by the owner in F2.19b1, 2026-12-04; slurs and tuplets
  across barlines approved by the owner in F2.19b2, 2026-12-04; dynamics and hairpins approved by
  the owner in F2.19c1, 2026-12-05; ottava lines approved by the owner in F2.19c2b, 2026-12-06;
  the score's words approved by the owner in F2.19d1, 2026-12-06; voices on a staff approved by
  the owner in F2.20a1, 2026-12-07; staff coordinates in a row approved by the owner in
  F2.20a2a1, 2026-12-07; the vertical spacing of a row approved by the owner in F2.20a2a2,
  2026-12-07; instrument groups drawn approved by the owner in F2.20a2b2, 2026-12-08; the ink of
  a cell's columns approved by the owner in F2.20a3c, 2026-12-10; the index of drawn objects
  approved by the owner in F2.20a4, 2026-12-10; bars held on one system approved by the owner in
  F2.22g, 2026-12-31). The owner approved its content point by
  point before it was written: answers A–C (2026-12-03), questions
  Q1–Q8 of the analysis (2026-12-03) and the three recommendations from the measurements
  (lazy systems, compact items, the re-breaking target; 2026-12-03).
- **Date:** 2026-12-03
- **Implements:** SCALETTA F2.16.
- **Builds on:** ADR-0003 (one document, views as projections, derived data as caches), ADR-0007
  (budgets: re-layout after one note ≤ 16 ms, opening 100 bars ≤ 1 s; rule 4, incremental
  layout), ADR-0022 (IDs, per-bar chunks, voices per instrument, one editing thread, snapshots),
  ADR-0024 (what a voice contains), ADR-0026 §5 (the `ChangeSet`), ADR-0039 (the segmented
  display list), ADR-0044 (Bravura read through `orchestra-text`), ADR-0014 §4 (the score page's
  colours).
- **Amends:** nothing. It fixes what F2.17–F2.23 plug into; the spacing formula (F2.18), the
  beaming rules (F2.18) and the line-breaking cost function (F2.20) stay with their steps.
- **Evidence:** `spikes/engraving/ANALYSIS.md` (alternatives, sources, results) and the prototype
  in `spikes/engraving` (oracle test, times, memory, instruction counts).

## Context

Phase 2B turns the document into notation. Everything the score shows is derived from the model
(ADR-0003), and editing one note must not re-engrave the score (ADR-0007 rule 4): MuseScore's
own notes and issue tracker show how hard it is to add incrementality afterwards (edits that
trigger a full layout, layout time growing with the score). So the structure has to be decided
before the first glyph is drawn.

The literature gives the backbone. Gourlay (1987, *Spacing a Line of Music*, Ohio State
OSU-CISRC-10/87-TR35) models a line as springs between onsets, with constants from the
durations, and rods that stop symbols from colliding; one force justifies a whole line. Hegazy
and Gourlay (1987, *Optimal line breaking in music*, OSU-CISRC-8/87-TR33) break lines with a
dynamic programme over per-bar space–force functions; Renz (2002, TU Darmstadt thesis, §4.5)
describes both and an optimal page fill; LilyPond's spacing and its `Constrained_breaking` work
the same way. The decisive consequence: **everything that does not depend on the final width of a
line can be computed per bar and cached**; only the force and what needs final x positions
(beams, slurs, ties, hairpins across a system) belong to the system.

The prototype `spikes/engraving` built the four stages below on the real model and the real
`ChangeSet`, with an oracle test (every incremental update equal, bit for bit, to a fresh
engraving; three injected bugs caught) and measurements on the reference scores of ADR-0031 on
the development machine (an Intel N150, weaker than the reference laptop):

| | Normal (100 bars × 10 staves) | Heavy (1 000 × 30) |
|---|---|---|
| one note, continuous view | 0.02–0.03 ms | 0.1 ms |
| one note, page view (optimal breaking of the tail) | 0.4–0.8 ms | 2.5–4.6 ms |
| a bar inserted at the start | 0.01–0.8 ms | 0.09–4.7 ms |
| a clef change walking 499 bars | 0.6 ms | 17–18 ms |
| full engraving | 2–4 ms | 70–107 ms |
| caches | 3.5 MB | 107 MB |

The normal score is far inside every budget. The heavy score showed three things to fix in the
design: re-engraving systems nobody is looking at (≈ 12 ms of the clef walk), re-breaking by
bisection (most of the 2.5–4.6 ms), and every glyph stored twice at 40 bytes. The decisions below
include the fixes.

## Decision

### EG1 — Four stages, each a cache keyed by model IDs

| Stage | Unit | Reads | Produces | Depends on the line width |
|---|---|---|---|---|
| **S1 — cell** | one (staff, bar) | the events of every voice of the instrument drawn on that staff in that bar; the context in force | glyphs anchored to the cell's rhythmic columns, stem directions, beam groups, the columns' extents and shortest durations, the cell's vertical extent, its context out | no |
| **S2 — column** | one bar, every staff of the layout | the bar's cells | merged columns, springs (Gourlay) and rods, the bar's space–force function, answering "width under force F" in O(log springs) | no |
| **S3 — breaking** | the layout | the columns, forced breaks, the page geometry | the bars of each system and page | it decides it |
| **S4 — system** | one system (page view) or one window (continuous view) | its bars' cells and columns, its force | the **engraved system**: final x of every column, beams, slurs, ties, tuplet brackets, hairpins, ottavas, voltas, vertical placement of the staves | yes |

Each stage reads only the model and the stages below. Every cache is derived data (ADR-0003):
never saved, rebuilt from the document when needed.

Rejected: one stage per system (an edit re-engraves a whole system, and breaking needs every
bar's width, so every bar again); per-event layout (a bar is the smallest unit in which
accidentals, beams and voice collisions can be decided).

### EG2 — Cells are (staff, bar), with a context and an early cutoff

- The S1 unit is (`StaffId`, `BarId`), not (voice, bar): voices on one staff collide, and a voice
  may draw some events on another staff of its instrument (ADR-0022 §2).
- Keys are IDs, never indices: inserting a bar shifts no cached cell (ADR-0022 §3).
- Each cell records the **context it read** (clef, key and bar length in force at its start, the
  accidentals carried in by ties, and what later steps add: beat grouping, courtesy accidentals)
  and the **context it passes on**. After a cell is recomputed, the next one is checked: if the
  context it would read is unchanged, the walk stops there. A clef change costs the bars up to the
  next clef change on that staff, and no more. In the prototype, a clef at bar 1 with another at
  bar 500 recomputed exactly 499 cells of one staff.

Rejected: one cache entry per bar with all staves (measured: the same cost for one note, but a
change that walks one staff would rebuild every staff of every walked bar, ≈ 18 ms more on the
heavy score).

### EG3 — Invalidation from the `ChangeSet`, and an index of what was drawn

The application passes every `ChangeSet` (transaction, undo, redo) to the layout, as ADR-0026 §5
foresees for layout. The mapping:

| `ChangeSet` entry | Recomputed |
|---|---|
| a (voice, bar) cell | S1 of every staff of the voice's instrument in that bar (an event may have changed staff), then that bar's S2 |
| an inserted, removed or replaced event or note | covered by its cell; spanners touching it select the systems to re-engrave |
| a clef, key or meter change; `meter_from` | the cells from that bar on, with the early cutoff of EG2 |
| bars inserted or removed | cells and columns created or dropped; S3 from the first changed bar |
| `form` | barlines, voltas, numbering: the bars involved and their systems |
| slurs, hairpins, dynamics, tempo marks, ottavas | the systems they cross; S2 too when they take horizontal room |
| `tempo_from` | nothing: the score shows tempo marks (objects), never the tempo map |
| a bar whose widths changed | S3 from the system holding it (EG5) |

The `ChangeSet` names a removed or moved object by ID alone, and the document no longer knows
where it was. The layout keeps its own **index of what it drew**, keyed by model IDs (the cell of
a clef change, the systems a slur crosses), and finds the old place there. That index is needed
anyway for spanners, so **no field is added to the `ChangeSet`**. A field is added
(`#[non_exhaustive]`, ADR-0026 §5) only if a later step finds a case the index cannot answer.

### EG4 — Threads: synchronous on the interface thread

The layout runs on the interface thread, applying each `ChangeSet` right after the command,
before the next frame: no snapshot, no stale frame after typing a note, no locks. Measured: a
full engraving of the heavy score takes ≈ 0.1 s, the normal score 2–4 ms, so the opening needs no
worker either. The caches hold no interior mutability and are `Send`, so moving the bulk work to
a worker later would need no redesign.

### EG5 — Breaking: re-solved from the edited system, earlier systems frozen

- After an edit that changes a bar's widths, S3 solves again **from the first bar of the system
  holding it**; the systems before it are kept as they are. An optimal breaking re-run from bar 0
  could move systems above the caret while the user types; a full re-optimisation is an explicit
  command (F2.20).
- A system whose bars and force are unchanged and whose bars were not recomputed is **reused**
  (moved, never copied) after re-breaking.
- Forced breaks (EG9) are fixed points of every algorithm.
- The algorithm and its cost function belong to F2.20, with this target: **re-breaking after one
  edit ≤ 1 ms on the heavy score**. Measured in the prototype: 2.1–4.4 ms with a bisection of
  each line's force. Expected means: the force of a line solved exactly (the width is piecewise
  linear in the force), and the tail stopped when its breaks meet the old ones again.
- The continuous view has no breaking (EG10).

### EG6 — Lazy systems

After an edit, S4 runs at once **only for the systems in view and a margin around them**. The
other systems touched by the edit are marked stale and engraved when they come into view, or when
the interface is idle. S1, S2 and S3 still run at once, since breaking needs every width. In the
prototype the clef walk spent ≈ 12 ms of its 17–18 ms engraving 125–156 systems out of view; with
lazy systems the estimate is ≈ 5 ms. The opening also engraves only the visible systems.

### EG7 — What the layout hands to `ui`

- An **engraved system**: positioned items (a SMuFL glyph by code point, a line, a filled shape
  or Bézier for slurs and ties, a text run) in **staff spaces**, relative to the system's
  origin. The origin (y on the page view, x on the continuous view) is kept apart, so placing a
  system again never re-engraves it.
- Every item carries the **model ID** it stands for (`EventId`, `NoteId`, `SlurId`, `BarId`…),
  for hit testing and selection (F2.21) and later accessibility.
- No colours and no pixels: `ui` chooses theme tokens (selection, playback cursor, white paper,
  ADR-0014 §4) and applies the zoom (ADR-0039 D2).
- `ui` records **one display-list segment per engraved system** (ADR-0039 D1): an edit
  re-records the segments of the re-engraved systems, and the damage is their area.

### EG8 — Numbers: `f32` with a determinism rule

- Musical time stays exact (`Position`, `Duration`) up to S1. Geometry is `f32` in staff spaces.
- The layout uses only correctly rounded IEEE-754 operations (`+ − × ÷`, `sqrt`, comparisons)
  and never the platform's transcendental functions (`log2`, `pow`, `sin`…), which come from
  different math libraries on Linux, Windows and macOS. Where a formula needs one (the logarithm
  of the spacing), the layout uses its own implementation from basic operations (the prototype's
  `log2_det` stays within 2·10⁻⁶ of the platform's). Rust never contracts `a * b + c` into a fused
  multiply-add on its own, and the layout must not ask for one.
- A **golden test** of the numbers of a few engraved systems runs in CI on the three platforms,
  so that a difference between platforms fails at once (CLAUDE.md §6).

Rejected: fixed-point coordinates. They remove the question, but beam slopes, slurs and Bézier
control points become awkward everywhere, for a guarantee the rule already gives.

### EG9 — Memory: compact items, one copy

- A cell's items and an engraved system's items are **compact**: a raw 64-bit model ID, a
  one-byte kind, coordinates in two `f32` or two fixed-point `i16`; about 16 bytes, against the
  prototype's 40.
- Placed items are **not kept twice**: an engraved system lives as long as its display-list
  segment needs it, and lazy systems (EG6) keep only those near the view engraved.
- Expected for the heavy score: 20–30 MB instead of 107 MB. **F2.18 measures again**, with real
  glyphs, and records the cost per cell. (ADR-0007's 250 MB is for an empty project; the heavy
  score is the stress case.)

### EG10 — Page view and continuous view

Both views run the same S1, S2 and S4 and can share S1 and S2; only S3 differs.

- **Page view:** S3 breaks systems and pages inside the page geometry.
- **Continuous view:** one endless system at the natural force, no breaking, cut into
  **windows** of a few bars for S4 and the display list. Windows are kept **by bar IDs**: a new
  bar joins the window of the bar before it, a removed bar leaves its window, and a window
  outside half to twice its target length is split or merged. Measured: inserting a bar at the
  start re-engraves one window and moves the origins of the others (O(windows)).
- Order of work, following the SCALETTA: F2.18–F2.19 show their bars in the continuous view (no
  breaking needed), F2.20 brings systems, breaks and the page view.

### EG11 — The user's engraving choices: a layer of their own

Decided now, implemented in the step that first needs each kind (owner's answer A):

- A **third layer** of the document, separate from the written intent and from the performance
  (ADR-0004): **choices** (stem up, tie below, a system break here) and **deltas** from the
  automatic position (this dynamic 1.5 staff spaces lower). Never a copy of computed positions:
  when the automatic layout changes, a delta still means "relative to where it would be", like
  the performance offsets of ADR-0004.
- Keyed by model IDs, changed only by commands (one undo history, ADR-0003), saved in the
  project file with a new format version and a migration when the first kind arrives (ADR-0029,
  CLAUDE.md §9).
- **Scope.** Some choices hold in every layout (a voice's stem direction, a tie's direction);
  others belong to one layout (system and page breaks, staff spacing, nudges), because a full
  score and a part break differently. The model gains the notion of a **layout** (an ID, its
  instruments, page geometry, concert or written pitch) when parts arrive (after F2B, SCALETTA
  §5). Until then there is one implicit layout, and every layout-scoped choice is saved with that
  scope, so parts need no change of meaning.
- First users: forced system breaks (F2.20), forced stem direction (F2.22).
- **Precision (F2.22c2b, owner, 2026-12-24).** The third kind is the stem direction of a chord
  (ADR-0067): a map event → up/down in `layout`, scope every layout, drawn as ST4 says (the
  choice overrides V2; the first forced member decides a beam group or a grace group).

### EG12 — Boundaries of the crate

- **Dependencies:** `orchestra-notation-layout` depends on `core-time`, `core-model` and, from
  F2.17, `orchestra-text` for Bravura (ADR-0044 TX2). `docs/ARCHITECTURE.md` already allows it.
  SMuFL metadata (bounding boxes, anchors, engraving defaults) is read once into a table, never
  during a layout.
- **Inputs that are not in the document:** staff size, page size and margins, view, concert or
  written pitch, spacing parameters. Changing one of them invalidates everything that depends on
  it: a full layout, expected and allowed, since it is not "one note".
- **Never read:** playback, the tempo map, the unrolled path. The score shows what is written.
- **Errors:** an overfull bar (ADR-0022 §4) is engraved as written and marked, never repaired.
  The layout of a valid document returns no `Result`; impossible cases use
  `orchestra-invariant` (sixth codebase review).

### EG13 — Tests and benchmarks

- **Oracle test, property-based** (from F2.18): for any sequence of commands, undos and redos,
  the incrementally updated caches equal a fresh layout of the document with the same breaks,
  bit for bit. The prototype's fixed sequence caught three injected bugs; the real one runs on
  random commands (`proptest`, ADR-0016).
- **Golden test** of engraved numbers on three platforms (EG8).
- **Benchmarks** (Gungraun, ADR-0016/0017), batched: one note, a bar inserted, a clef change
  walking a staff, re-breaking, full layout; normal and heavy scores. F2.23 checks the budgets on
  the reference laptop.

## Alternatives rejected

- **One stage per system** and **per-event layout:** EG1.
- **One cache entry per bar:** EG2, measured.
- **A layout worker on snapshots for every edit:** a snapshot per edit (≈ 1.4 ms on the heavy
  score, ADR-0022 §7) and a frame that may show the old layout right after typing, when the
  measured synchronous cost is already inside the budget (EG4).
- **Optimal breaking re-run from bar 0 at every edit:** about the same cost on the heavy score,
  but systems above the edit may move while typing (EG5).
- **Engraving every touched system at once:** most of the worst case's cost goes to systems out of
  view (EG6).
- **New `ChangeSet` fields for removed objects:** the layout's own index answers it, and the
  index is needed for spanners anyway (EG3).
- **Fixed-point geometry:** EG8.
- **Storing computed positions as user data:** they would go stale at the first change of the
  automatic layout; deltas do not (EG11).

## Consequences

- F2.17 adds the `orchestra-text` dependency and the SMuFL tables; F2.18 builds S1 and S2 for one
  staff and one voice, with compact items (EG9), the property-based oracle (EG13) and the memory
  measure; F2.19 the spanners in S4 and the index of drawn objects (EG3); F2.20 S3, the page view,
  forced breaks (EG11) and the re-breaking target (EG5); F2.21 lazy systems in the view (EG6),
  one segment per system (EG7) and hit testing by ID; F2.23 the budgets on the reference laptop.
- The project file gains its first engraving choices in F2.20, with a format version and a
  migration (ADR-0029).
- The prototype stays in `spikes/engraving` as evidence, never built by CI; the product code is
  written anew in `crates/notation-layout` with the project's rules (comments, errors, lints).

## Precision of the implementation (F2.17a, approved by the owner on 2026-12-03)

- **EG12, the dependency on `orchestra-text`.** The SMuFL metrics the engraver needs (boxes,
  anchors, advances, engraving defaults) are compiled into `notation-layout` as a table generated
  from `Bravura.json` (`src/smufl/table.rs`), and the glyphs are drawn by `ui`. So the library
  does **not** depend on `orchestra-text` from F2.17 on, as EG12 said: it gains the dependency in
  the step whose code first needs it (for example the text of markings), following the rule of
  `docs/ARCHITECTURE.md` (a crate declares only what its code uses). `orchestra-text` is a
  development dependency of the tests, which check every code point against the font's outline.

## Engraving rules v0 (F2.18a, approved by the owner on 2026-12-03)

Decisions S1–S10 of F2.18a, the rules S1 and S2 apply. Like ADR-0027 for playback, they are
**tunable rules**, not architecture: a later precision may change a value without a new ADR.
Sources checked on 2026-12-03: LilyPond 2.24's documentation (horizontal spacing overview,
`SpacingSpanner`, `Stem`, `stem-interface`) and Renz (2002, §4.5).

- **R1 — Spacing formula (S1, closes D14).** Gourlay's springs and rods (EG1). The space of a
  duration d is `s₀ · (1 + a · log₂(d / d₀))` with **a = 0.6** and **s₀ = 2.4 staff spaces**:
  LilyPond's defaults (`spacing-increment` 1.2, `shortest-duration-space` 2.0: "doubling a
  duration adds `spacing-increment` of space"), which are Gourlay's formula with a = 0.6. A
  spring's constant follows Gourlay: the shortest duration sounding at its start, on every staff.
  Rods come from the columns' extents (EG2). The logarithm is computed with basic operations only
  (EG8).
- **R2 — Reference duration (S2).** d₀ is **the eighth note, fixed for the whole score**, not
  chosen bar by bar as LilyPond does: similar bars get similar spacing (Renz shows the uneven
  result of a per-bar choice), and one edit never changes the spacing of other bars (EG2).
  Shorter notes get less than s₀, never less than their rods. It becomes a score setting later.
- **R3 — Stem direction (S3).** Above the middle line down, below up, **on the middle line down**
  (LilyPond's `neutral-direction` −1). In a chord the note farthest from the middle line decides,
  equal distances go down; in a beam group the farthest note of the whole group decides.
- **R4 — Stem length (S4).** 3.5 staff spaces from the notehead's centre; 4.25, 5 and 6 for 32nds,
  64ths and 128ths (LilyPond's `Stem.details.lengths`); always at least to the middle line for
  notes with ledger lines (LilyPond's default, `no-stem-extend` off). Beams shorten or lengthen
  stems in F2.18c.
- **R5 — Beam groups (S5).** Consecutive chords of eighths or shorter in one voice, inside one
  beat of the bar's beat grouping (ADR-0019: 7/8 counted 2+2+3 beams 2+2+3), broken by rests and
  longer values; in 4/4 four eighths filling a half bar share one beam. A group of one gets a
  flag. The user's own beaming is an engraving choice (EG11), later.
- **R6 — Accidentals (S6).** Per bar: the key signature, then what was written earlier in the bar
  at the same pitch and octave, then what ties carry in from the previous bar. No automatic
  courtesy accidentals in the next bar (an option for later). Microtonal accidentals wait for
  their symbols (ADR-0023).
- **R7 — Chords (S7).** The upper note of a second goes right of an up stem, the lower note left
  of a down stem, alternating along a cluster. Accidentals stack in columns: top to bottom, each
  in the first column, from the noteheads outwards, where its SMuFL box overlaps nothing already
  there. Gould's finer zigzag order is for later.
- **R8 — Rests and dots (S8).** A whole rest hangs from the fourth line, a half rest sits on the
  middle line, the others are centred on it; a whole-bar rest is centred in its bar (S2). Dots sit
  in spaces: a note on a line puts its dot in the space above.
- **R9 — Pitches shown (S9).** Written pitches (a transposing score) by default, sounding ones as a
  layout option (EG12); the model keeps concert pitch and the instrument's transposition
  (ADR-0004, ADR-0023 §7). A microtonal transposition that cannot be written shows the concert
  pitch.
- **Provisional distances.** The gaps between an accidental and its notehead (0.2), a notehead
  and its dot (0.25) and two dots (0.2), like the key signature's (F2.17b), are set with the
  spacing in F2.18b.

## Beams (F2.18c1, approved by the owner on 2026-12-03)

Decisions B1–B6 of F2.18c1, added to the engraving rules v0. Sources checked on 2026-12-03:
Bravura's engraving defaults (`beamThickness` 0.5, `beamSpacing` 0.25) and LilyPond 2.24's
`Beam` and `Stem` documentation (`beamed-lengths`, `beamlet-default-length`,
`beamlet-max-length-proportion`); LilyPond's own slope search ("quanting") is not documented in
rules, so the slope rule below is ours.

- **B1 — Format.** A beam is an item of kind `Beam` (EG9, still 16 bytes): its centre line from
  the item's point, a horizontal length, and a **rise** in 1/16 staff space stored in the item's
  last free byte (±8 staff spaces); its thickness is Bravura's. Stems are computed from the stored
  rise, so they meet the drawn beam exactly.
- **R10 — Slope (B2).** The beam follows the direction from the first to the last stem's default
  end, with a total rise of half their vertical distance, at most one staff space; horizontal when
  the ends are level or when the group is concave (an inner stem's end lies farther out than both
  outer ones).
- **R11 — Height (B3).** The beam keeps its slope and moves until every stem, from its notehead
  to the outer beam, is at least LilyPond's `beamed-lengths` long for its number of beams (3.26,
  3.5, 3.6 staff spaces); every stem then ends on the primary beam's centre line, inside the
  beam (ending on the outer edge left a stem corner visible past a sloped beam once rounded to
  pixels; seen by the owner).
- **R12 — Secondary beams (B4).** Level k lies (k − 1) × 0.75 staff spaces (thickness 0.5 + gap
  0.25) from the first, towards the noteheads, and joins every run of neighbouring stems that both
  carry it.
- **R13 — Beamlets (B5).** A stem alone at a level gets a stub the smaller of 1.1 staff spaces and
  75 % of the distance to its neighbour, pointing right on the group's first stem and left
  otherwise.
- **B6 — Where.** Beams are computed where the stems' x are final, in the placement of a row of
  bars (the seed of S4, EG1); the cell keeps providing the groups and default stems.
- **R1 tuned (F2.18c1, the owner's eye on the continuous view).** `a = 0.7` and `s₀ = 2.0` staff
  spaces instead of LilyPond's 0.6 and 2.4: an eighth 2.0, a quarter 3.4, a half 4.8, a whole
  note 6.2; the rods' padding is 0.45 instead of 0.3. The owner asked for closer quarters and for
  eighths and sixteenths a little wider. Gourlay's formula adds the same space at every doubling,
  so the step from eighth to quarter and from quarter to half are equal: a wish for both a smaller
  first step and a larger second one needs another formula.

## The early cutoff's reach and the beat layout per bar (F2.18b2b, approved by the owner on 2026-12-04)

The property-based oracle of EG13 found that EG2's early cutoff, as first implemented, was not
exact. Two precisions of EG2, chosen by the owner:

- **C1 — A change's reach.** A context left unchanged by an edit does not prove that the next
  ones are unchanged: a change can be **hidden** in some bars and in force again later (an
  instrument's own key hides a new score key until the instrument follows the score again; a key
  change in the middle of a bar leaves that bar's context, read at its start, unchanged and
  changes the next one). Every clef or key change therefore has a **reach**, the bars where it can
  be in force: up to the next change of the same kind on the same staff (clefs), instrument
  (overrides) or score (keys), plus that bar, since a next change in the middle of its bar leaves
  the bar's start under the first one. Inside the reach every context is compared; after it the
  early cutoff applies as before. The cost is one comparison per hidden bar. Rejected: jumping
  from an unchanged context to the next point that could reveal the change (less work, but more
  code and more special cases to keep right).
- **C2 — The beat layout, once per bar.** Beaming reads where the beats fall (the written meter,
  the beat counting, the shift of an end-aligned pickup), which EG2 listed as context ("beat
  grouping"). It is kept **once per bar** by the engine, not in every cell's context: it is the
  same for every staff (72 bytes a bar instead of 56 more per cell, against EG9's target of about
  1 KB per cell). After a meter edit the engine compares every bar from the edited one with
  `MeterMap::beat_counting` (a new opaque, comparable reading of `core-time`), with no early stop
  (a bar's own grouping can hide a section's change in that bar only), and engraves again the
  cells of the bars that differ, on every staff.

## Chord marks and changes inside a bar (F2.19a1, approved by the owner on 2026-12-04)

Rules of the same kind as R1–R13: tunable, not architecture. Gould (*Behind Bars*) is the
reference, as the owner chose; the distances are provisional, tuned by eye.

- **R14 — Sides.** The notehead side is the side opposite the stem. Marcato, ornaments and the
  fermata are always above the staff in one voice (the fermata outermost), and so are a rest's
  fermata.
- **R15 — Close marks.** Staccato, staccatissimo, spiccato, tenuto and portato go on the notehead
  side, nearest the notehead in that order, each in the first staff space the notehead leaves free
  (the next space beyond a note in a space; the second beyond a note on a line, whose adjacent space
  is half covered); outside the staff they stack beyond the staff and the noteheads, 0.25 staff
  spaces apart.
- **R16 — Accents.** Accent, soft accent, stress and unstress go on the notehead side, outside the
  staff, after the close marks.
- **R17 — Stem side and beams.** A stem-side mark of a beamed chord with its stem up is placed by
  S1 beyond the default stem and recorded in its beam group; S4 moves it out, with the other marks
  of that stem, when the beam ends farther out (owner's choice over a fixed margin in S1).
- **R18 — Tremolos and arpeggios.** Tremolo strokes cross the stem between the noteheads and its
  end. An arpeggio is SMuFL's wavy segments turned a quarter turn (a new item kind; `ui` turns the
  glyph's outline, ADR-0039 keeps no rotation — owner's choice over a wavy line of our own), left of
  the chord and its accidentals; the non-arpeggio sign is a thin square bracket.
- **R19 — Changes inside a bar.** A clef change at an offset other than 0 is drawn with SMuFL's
  smaller change clef left of that offset's notes; a key change there draws the new signature and
  resets the bar's accidental state. A key change, inside a bar or at its start, shows naturals
  for the old signature **only when the new one shows no accidental** (owner's choice: modern
  practice). Inside a key change's reach (C1), the bars holding a key change in their middle are
  engraved again outright.

## Tuplets (F2.19a2, approved by the owner on 2026-12-04)

- **R20 — Where.** S1 finds each tuplet's notes on its staff in its bar and decides its side, its
  bracket and its depth; S4 draws the number and the bracket after the beams, where the columns'
  x are final, clear of everything already placed on the staff.
- **R21 — Side and bracket.** The side most stems point to, above on a tie (Gould, LilyPond).
  `Auto` hides the bracket when one beam joins exactly the tuplet's notes. The number is
  Bravura's digits ("3") or the ratio ("3:2"), centred on the group and on the bracket's line;
  the bracket's hooks point to the notes. Nested tuplets: the deepest nearest the notes.
- **R22 — Across a barline** (ADR-0024 X2). The number alone in each bar until the spanners of
  F2.19b draw one bracket across the barline (owner's choice over per-bar bracket pieces).

## Grace notes (F2.19a3, approved by the owner on 2026-12-04)

- **R23 — Size.** Grace notes are drawn at 70 % (LilyPond, MuseScore): small glyphs are glyph
  items flagged in their free byte (items stay 16 bytes, EG9); small beams are a kind of their own.
- **R24 — Stems, beams, slash.** Stems always up in one voice (Gould). Two or more graces with
  flags share one small beam; a lone one gets a small flag. An acciaccatura's slash is Bravura's
  glyph at an eighth flag's `graceNoteSlash` anchors on the (first) stem. Every grace of a group
  stands in one column, so S1 draws the whole group, beam included.
- **R25 — Place.** `Before` graces left of their event's column; `After` graces (the
  *Nachschlag*) left of the next column, or right of the last one when they end the bar (owner's
  choice). Outwards from the notes: `Before`, `After`, key change, clef change.
- **R26 — Accidentals.** Graces read and update the bar's accidental state, in time order (they
  are engraved before their column's events). Marks on graces are not drawn yet (owner's choice).
- **R22 completed.** A cell's tuplets depend on the bars beside it: the engine engraves them again
  when the edited bar holds tuplets, before or after the edit.

## Ties (F2.19b1, approved by the owner on 2026-12-04)

- **R27 — Where.** S1 records each tie's start (notehead, target note, side); S4 draws it once
  the row's bars are placed, finding the target by its note ID. A tie is one 16-byte item (start,
  length, rise, like a beam); its height is not stored but follows from its length by LilyPond's
  rule (limit 1.0, ratio 0.333), and `ui` fills it as a crescent with Bravura's tie thicknesses
  (owner's choice over two items per curve).
- **R28 — Side.** Opposite the stem for a single note; in a chord above for the notes above its
  middle, below for those below, the middle one opposite the stem. A laissez-vibrer tie is 2 staff
  spaces long.
- **R29 — Rows.** A tie whose target is in a later row runs to the row's end, and the next row
  starts with a half tie after its prefix (Gould; owner's choice to do it now). The index of drawn
  objects (EG3) moves to F2.20, when S3/S4 are cached (owner's choice).

## Slurs and tuplets across barlines (F2.19b2, approved by the owner on 2026-12-04)

- **R30 — Slur items.** A slur is two items (owner's choice): its ends, stored like a tie's, and
  its peak, the middle of its centre line; `ui` reads the height from the peak. Slurs are read
  from the instruments once per row; the cells keep nothing for them.
- **R31 — Side and ends** (Gould). `Auto`: the noteheads' side when every stem under the slur
  points one way, above when they are mixed. An end attaches at the notehead's centre on its
  notehead side and at the stem's tip on its stem side, outside its own note's marks.
- **R32 — Height.** At least LilyPond's default curve for its length (limit 2.0, ratio 0.25), and
  as high as needed for its centre line to clear its staff's items between its ends; beyond 2.5
  staff spaces the ends move out. A slur reaching beyond a row is drawn in two halves.
- **R22 completed.** A tuplet crossing barlines is one bracket with one number in a row; at a
  row's end it is open (no hook), and only the piece holding its start shows the number.

## Dynamics and hairpins (F2.19c1, approved by the owner on 2026-12-05)

- **R33 — Where and what.** Dynamics and hairpins are read from the instruments once per row
  (dynamics found by a binary search, the list being in score order) and drawn after the slurs;
  the cells keep nothing for them. Every named dynamic is its precomposed SMuFL glyph; a free-text
  dynamic made only of dynamic letters (p m f r s z n) is composed from the letters; any other
  text, and the text style of hairpins (*cresc.*, *dim.*), wait for an italic text face (a later
  step and a successor of ADR-0044).
- **R34 — Horizontal.** A dynamic's **optical centre** (Bravura's `opticalCenter` anchor; the
  middle of the box for composed letters) is centred on its staff's noteheads or rest at its point
  (owner's choice over the middle of the box); a point between columns is placed by time. A
  hairpin starts 0.5 staff spaces after the dynamic at its start point, or at its first notehead;
  it ends 0.5 before the barline when its end is a bar's start, even with a dynamic there
  (LilyPond's `to-barline`), else 0.5 before the dynamic or the notehead at its end point. With
  *niente*, Bravura's circle stands at the closed end.
- **R35 — Vertical: chains.** Always below the staff the model names (above for sung staves with
  lyrics, between a piano's staves with F2.20). A dynamic and the hairpins touching its point form
  a chain on one line: the hairpins' centre at half an *m*'s height above the letters' baseline,
  the chain's ink at least 1.0 staff space below the bottom line and 0.5 below its staff's items
  under its whole extent (a slur below counted by its curve). Opening 1.0. All provisional.
- **R36 — Rows and items.** A hairpin crossing a row's end is half open at the break, at the end
  of one row and after the next one's prefix; one crossing a whole row goes from 0.35 to 0.65 of
  its opening (reversed for a diminuendo). A hairpin is two `HairpinLine` items (drawn like beams,
  Bravura's hairpin thickness) **per bar it crosses**, so no item leaves its range however long the
  hairpin; each bar's line starts where the previous one's stored rise ended.

## Ottava lines (F2.19c2b, approved by the owner on 2026-12-06)

The owner's choices P1–P9, all as recommended; the lines themselves are model objects of
ADR-0024 §14 (display only: they move where notes are drawn, never what they play).

- **R37 — The notes under a line.** A note whose start is under a line of its staff (start
  included, end excluded) is written the line's octaves away, in the cell, at the one place where
  the shown pitch is chosen (after the instrument's transposition, at written or concert pitch
  alike): stems, ledger lines, beams, dots and grace notes follow. The bar's accidental state
  follows the **written** pitches (P7). The lines reaching a bar are found by the engraver, not the
  model (P8): a binary search in the instrument's list sorted by start, then a walk back stopped at
  the first line of the staff ending before the bar.
- **R38 — Signs and sides.** 8va, 15ma, 22ma above the staff; 8vb, 15mb, 22mb below (P1, P2:
  Bravura's `ottavaAlta`, `ottavaBassaVb`, `quindicesimaBassaMb`…, MuseScore's defaults). Where a
  row breaks a line, the next row starts it again after its prefix with the number between
  parentheses, "(8)", and the first row's part stops 0.3 before the row's end without a hook (P5).
- **R39 — Ends and height.** The sign starts at the left edge of the first notehead under the
  line, grace notes included (found on the continuous view); dashes 0.5 long every 1.0 (P6) run
  from 0.25 after the sign to the right edge of the last notehead under the line, where a hook of
  1.0 turns towards the staff (P4). The dashed line runs at half the number's height. Line and sign
  share one height per row, outside everything of the staff under their extent, the dynamics below
  the staff included (P3: the lines are drawn last in the row), at least 1.0 from the staff and 0.5
  from that ink. All provisional.
- **R40 — Items and the engine.** One `OttavaDash` item per dash (our drawing layer has no dashed
  stroke; the pattern stays regular across barlines) and one `OttavaHook`, both Bravura's octave
  line thickness and drawn by `ui` as plain lines; the sign's glyphs as glyph items. The engine
  engraves again the cells of a staff from the bar of each passage `ChangeSet::ottavas_changed`
  reports to the bar of its end (before and after a move); the property-based oracle draws
  ottava commands (op 26). The lines do not widen the spacing nor the distance between staves
  (F2.20), and a tie from a note outside a line to one inside it joins two different written
  heights (a known limit: rare, and avoided by engravers).

## The score's words (F2.19d1, approved by the owner on 2026-12-06)

The owner's choices T1–T7, all as recommended; the face and the way words become items are
ADR-0057's.

- **R41 — Words as items.** A word is shaped by the row with `orchestra-text` in the score's text
  face (Source Serif 4 Italic) at an em of 2.2 staff spaces, and each glyph is one `TextGlyph`
  item: its glyph ID in `extent`, its advance in `rise` (1/16 of a staff space). Its box is its
  advance across and the face's ascent and descent (0.88 and 0.25 em, checked against the font),
  so collisions need no font. `line::place` takes the faces; a row without words creates no
  shaper.
- **R42 — Free-text dynamics.** Split into words: a word of dynamic letters is Bravura's letters,
  any other word the text face, on one baseline, a space of the face apart. The first word of
  letters has its optical centre on the noteheads; a text without one starts at the noteheads'
  left edge.
- **R43 — Hairpins as words.** The `Text` style keeps the wedge's ends and chain, and draws
  *cresc.* or *dim.* (never translated) where the wedge would start, then `HairpinDash` items (0.5
  every 1.5, Bravura's hairpin thickness) on the chain's centre line, 0.4 after the word, to where
  the wedge would end; the dashes only in a row the hairpin comes into. *Niente* is not drawn in
  this style yet. Words do not widen the spacing (as the dynamics, F2.20).

## Voices on a staff (F2.20a1, approved by the owner on 2026-12-07)

The owner's choices V1–V7, all as recommended (Gould, *Behind Bars*; LilyPond's `NoteCollision`
and `\voiceOne`–`\voiceFour`). Everything stays inside the cell (S1): a cell still depends only
on its own bar, so the engine and its early cutoff are unchanged, and the file format too.

- **R44 — When and which way.** A cell is *voiced* when two or more voices have events other than
  grace notes on its staff in its bar (V1, per bar: stems never change direction inside a bar). The
  voices present, in the instrument's order, stem up, down, up, down (V2); a beam group follows its
  voice. In a voiced cell a stem keeps its normal length and does not reach for the middle line
  (Gould). A cell of whole-bar rests only is not voiced.
- **R45 — Rests.** A voiced rest moves 2 staff spaces towards its voice's side (LilyPond's voiced
  position), then whole spaces further while it comes within 0.25 of another voice's notehead in
  its column. A whole or half rest outside the staff gets a ledger line. Whole-bar rests in every
  voice merge into one, centred; a whole-bar rest beside another voice's notes is a whole rest at
  the bar's start, not centred (V3).
- **R46 — Noteheads in one column.** Down-stem chords are placed first, then up-stem ones, each at
  the leftmost place (0, or just right of a placed chord) where it overlaps no chord it collides
  with. Opposite stems collide when the up-stem chord's lowest notehead is less than a third above
  the down-stem chord's highest (a second, or crossed voices), except a unison of the same
  notehead with the same dots and a stem (not a whole note or longer), whose two heads are drawn
  on top of each other, one target each; two chords stemmed the same way always collide (V4).
- **R47 — Accidentals and dots.** The accidentals of a shared column are stacked together left of
  its leftmost notehead, with the bar's state shared by every voice of the staff (one sharp for a
  unison of two sharps; V5). Every voice's dots stand in one column right of all its noteheads; a
  down-stem voice puts the dot of a note on a line in the space below (V6).
- **R48 — The stem side.** In a voiced cell ties curve on the stem side, and every mark of a chord
  (close marks, accents, marcato, ornament, fermata, outwards in that order) goes beyond the
  stem's end and outside the staff, above or below (SMuFL's fermata-below glyphs added); a beamed
  chord's marks are moved by the row beyond its beam in both directions; a down-stem voice's rest
  carries its fermata below (V7). Slurs and tuplets already follow the stems. In 4/4 the
  half-bar beams of four eighths are now merged per voice (found by this step's tests: the groups
  of two voices interleave). **Not done:** collisions between the beams of two voices, grace notes
  of a lower voice (stems still up), stem directions chosen by the user (EG11, with editing).

## Staff coordinates in a row (F2.20a2a1, approved by the owner on 2026-12-07)

A precision of **EG9**, chosen by the owner (option A) before the vertical spacing of F2.20a2a2.

- **R49 — One list per staff.** A placed bar keeps its items in one list per staff of the row,
  each in that staff's own coordinates (x from the bar's left edge, y from the staff's top line);
  the row (later the system, S4) keeps where each staff's top line goes as an `f32`, and whoever
  draws adds it. **Why:** with y measured from the first staff, the `i16` coordinates of EG9 (±128
  staff spaces) hold about a dozen staves spaced by their ink, not the thirty of the heavy score
  or of an orchestral system; and spacing the staves by their ink needs each item's staff, which
  one mixed list loses (it was guessed from the item's height). Moving a staff is one number,
  never a pass over its items. **Rejected:** one list, staves laid out far apart and items sorted
  to the nearest staff, then moved (option B): a guess for items far from their staff, and the
  ±128 limit stays.
- **R50 — Barlines per staff until groups exist.** Each staff draws its own barline from its top
  line to its bottom line; the lines through a multi-staff instrument come with F2.20a2a2, through
  a group of instruments with F2.20a2b (choice D4 of F2.20a2).

## Vertical spacing of a row (F2.20a2a2, approved by the owner on 2026-12-07)

The owner's choices D1–D4 (for F2.20a2) and E1–E4 (for this step). Every number is provisional,
tuned by eye on the continuous screenshot, and changes without a new ADR.

- **R51 — The distance between two staves, from a profile by columns (D1–D3).** The row is cut
  into columns 0.25 staff spaces wide; each staff keeps per column the highest and lowest point
  of its ink (staff lines and barlines aside, a slur with its peak's height over its length). Two
  neighbouring staves stand, from the bottom line of the upper to the top line of the lower, the
  largest over the columns of (the upper's ink below its bottom line + the lower's ink above its
  top line + 1.5), never less than 6 staff spaces between instruments and 5 between the staves of
  one instrument; one distance for the whole row (later per system). **Why:** a single box per
  staff pushes two staves apart as soon as one note anywhere leaves its staff; the profile lets a
  high passage of the lower staff stand under a quiet one of the upper. **Rejected:** exact
  piecewise skylines (LilyPond): more code for at most a quarter of a staff space sideways; a
  distance per bar: the staves would waver along the row.
- **R52 — What joins the staves (D4, E2).** The barlines of an instrument's staves run through the
  space between them; different instruments keep separate barlines until instrument groups exist
  (F2.20a2b). At the start of a row of several staves one thin line joins them all. A line
  crossing the space between two staves is an item of the upper staff, from its top line to the
  next staff's top line, so no item ever needs the length of a whole system.
- **R53 — Dynamics between a piano's staves (E3).** The dynamics and hairpins written on a staff
  whose instrument has another staff right below it stand between the two: each chain is centred
  in the free band between the upper staff's lowest ink and the lower staff's highest over the
  chain's columns (0.5 from notes, 1 from the lines), and the distance between the staves grows
  when the chain does not fit. **Rejected:** keeping them below the upper staff as for one-staff
  instruments: the engraving books (Gould) put them in the middle, where they govern both hands.
- **R54 — The brace and stacked rows (E1, E4).** An instrument with several staves gets Bravura's
  `brace` glyph, scaled to the height from its first staff's top line to its last staff's bottom
  line, left of the start line: a new item kind whose length field holds that height. A view that
  stacks rows (the continuous view's strips) starts each row 4 staff spaces below the previous
  row's lowest ink, which the placed row reports. **Rejected:** a brace drawn as two curves of our
  own: the font's glyph is designed to scale and matches the rest of Bravura.

## Instrument groups drawn (F2.20a2b2, approved by the owner on 2026-12-08)

The drawing of ADR-0058's groups: the owner's choices G5 (option A) and H1–H4, after the sources
(Dorico's manual on secondary brackets and braces, LilyPond's grouping contexts). Every number is
provisional, tuned by eye on the continuous screenshot, and changes without a new ADR. R50 and
R52 ("until groups exist") are completed here.

- **R55 — The columns left of the staves (H1, H2, G5).** Right to left from the start line: each
  bracket, a thick line of Bravura's `bracketThickness` (0.5) 0.25 left of the start line, with
  Bravura's `bracketTop` and `bracketBottom` glyphs on its ends (their baseline lies across the
  line's ends, the hooks curl over the start of the staves); each sub-bracket 0.25 further left, a
  thin line of `subBracketThickness` (0.16) whose square hooks run right to the start line,
  across the bracket (Dorico's default). The brace of an instrument inside a bracket stands 0.25
  left of the outermost column the row uses (sub-brackets if it has any, else brackets); an
  instrument outside every bracket keeps its brace 0.25 left of the start line. **Why:** brackets
  stay against the staves and every bracket of a system at one x; Dorico treats a brace and a
  bracket as both wanting that place and keeps the bracket there, drawing a brace used as a
  secondary group outside the bracket. **Rejected:** the brace against the staves and the bracket
  moved out around it (option B: the brackets of a system no longer line up); a piano splitting
  its bracket, as Dorico does (option C: our model lets the piano belong to its group).
- **R56 — Barlines through a group (H3).** A bracket whose barlines are joined runs every barline
  through all its staves, from its first staff's top line to its last staff's bottom line; with
  separate barlines (a choir) only each instrument's own staves are joined (R52); a sub-bracket
  follows its bracket (ADR-0058 GR3); staves in no group keep their own barlines. LilyPond's
  `StaffGroup` and `ChoirStaff` behave the same way.
- **R57 — Drawn in pieces, after the distances (H4).** A bracket's or sub-bracket's line is one
  item per staff, stored in that staff's list from its top line down to the next staff's (the last
  to its own bottom line, a sub-bracket's half its thickness beyond both hooks for square corners),
  as the joined barlines (R52): no item is ever as tall as a system. Three new line kinds
  (`Bracket`, `SubBracket`, `SubBracketHook`) take their thickness from Bravura; `ui` draws them as
  any line. They are added once the distances are known, so they never move a staff. Their target
  is the group's ID, for selection. A change of the groups changes nothing in S1 and S2: the row
  reads the groups when it is placed.

## Systems and pages (F2.20a3a, approved by the owner on 2026-12-09)

Decisions P1–P9 of F2.20a3a, approved as recommended. Sources checked on 2026-12-09: LilyPond's
optimal breaker (total fit, as Knuth and Plass's paragraphs), Dorico's manual (final systems
justified only when more than 50 % full; default rastral size 7 mm), MuseScore's handbook
(margins 15 mm on every page size), Gould, *Behind Bars* (courtesy signs before a line break; the
time signature not repeated at a system's start; 3.7 mm as the smallest staff of a full score, as
quoted in the MuseScore forums). Every number is provisional and changes without a new ADR. They
complete EG5 and EG10.

- **R58 — The force of a system, solved exactly (EG5).** A system's width is its bars' spacing
  widths under its force plus parts measured once per bar (the full prefix of its first bar, the
  other bars' own prefixes, the barlines, the end of a break), by the same drawing functions as the
  placed row. The width is convex and piecewise linear in the force: the solve starts above every
  threshold (a straight line) and goes down by Newton's method from the right with the left
  derivative, which never passes the root and ends on its piece in a few steps. **Rejected:** the
  prototype's bisection (2.1–4.4 ms per re-breaking, inexact).
- **R59 — The cost of a system (P2, P3).** `(F − 1)²` for a force F ≥ 1, `2 · (1 − F)²` below
  (crowded notes read worse than loose ones), plus 0.1 per system. A run that does not fit at its
  minimum widths is forbidden unless it is one bar, engraved at force 0 with a cost of 10 000; a
  run that cannot stretch costs 100. The last system keeps force 1 (cost 0.1) unless its natural
  width fills more than half the line (Dorico's default), then it is justified like the others.
  **Known limit:** where rods dominate the springs (dense staves of the heavy score) the force of
  a justified system is high (about 3) even though it adds little space: the cost measures force,
  not added space.
- **R60 — Optimal breaks, kept from the end (P1, EG5).** The breaks minimise the sum of the costs
  over the whole score: a dynamic programme from the last bar, each bar keeping the least cost to
  the end and the number of bars of its first system (a count, so inserted bars move it without
  recomputing it). After an edit only the entries from the highest bar whose measures or widths
  changed down to the first bar of the system holding the lowest one are solved again; the
  systems before are kept; the path then follows the kept entries, which meet the old breaks by
  themselves. Entries before the edited system become stale and are solved again only when needed
  or by the explicit re-optimisation from bar 0 (EG5's command). Measured: one note on the heavy
  score re-broken in 0.15 million instructions (≈ 0.15 ms, EG5's target 1 ms). **Rejected:**
  greedy filling (option B: uneven systems).
- **R61 — The ends and starts of systems (P4).** Before a line break the last bar shows the
  barline of a break (a start repeat moves to the next system, after its prefix; a double repeat
  keeps its end) and the courtesy signs of the next bar: a change clef (SMuFL's smaller form)
  before the barline, the key with its cancelling naturals and the time signature after it, the
  staff lines 0.5 beyond them. Every system starts with clef and key; the time signature only at
  the first bar and where the meter changes (a precision of the row's prefix of F2.18b1, which
  showed it at every row's start).
- **R62 — The page (P5).** Page size, margins and staff size are inputs of the layout in
  millimetres (EG12): A4 portrait, 15 mm margins, 7 mm staves by default; the engraving converts
  them into staff spaces. US Letter for en-US comes with the preferences.
- **R63 — Pages (P6).** Systems fill each page in order, the first one's highest ink at the top
  margin, each next one 4 staff spaces of ink below the previous one (the gap of the continuous
  view's strips). A system that does not fit starts a page; one taller than the page stands alone
  and is marked as overflowing, never split. A page that is not the last and whose systems fill at
  least 60 % of its height shares the room left evenly between them; the last page keeps its
  natural gaps. Heights are the placed systems' real ink, so every system is placed; the lazy
  systems of EG6 (F2.21) will need an estimate for the systems out of view. Placed systems are
  reused after an edit when their bars, force and ending are equal and the edit did not touch them
  (their bars or the neighbouring ones, every system after an object drawn by S4 or after a meter
  change), cautiously until the index of drawn objects (EG3, F2.20a4).

## The ink of a cell's columns (F2.20a3c, approved by the owner on 2026-12-10)

Option A of F2.20a3c, chosen by the owner on 2026-12-10 (option B of F2.20a2a2, point P7 of
F2.20a3a). It completes R51: what the row's profile reads, not how it measures.

- **R64 — Each column of a cell sums up its ink outside the staff.** S1 keeps, in each rhythmic
  column, one box above the top line and one below the bottom line (`ColumnInk`: left, right and
  reach, `i16` item units relative to the column's x, rounded outwards; 12 bytes, a column grows
  from 40 to 48 bytes). The box holds every item the row copies from the column as it is: beamed
  stems and the marks on their stem side are left out (the row draws them again with the beams),
  and so are **stems and flags**, whose thin, far ends would stand as deep as the whole column is
  wide; the row counts those one by one while it copies them, by kind, without any lookup kept in
  the cell. The row moves each box by the column's x rounded to an item unit, exactly as
  `Item::moved` moves the items, and its profile reads the boxes instead of the copied items;
  everything else in a staff's lists (prefixes, beams, redrawn stems, tuplets, ties, slurs,
  dynamics, ottava lines, words) is read item by item as before. The result is never closer than
  the exact profile, and a little more cautious sideways inside a column (a ledger line sticks out
  about 0.4 staff spaces beyond its notehead, and the box carries the notehead's depth that far):
  on the reference scores, rows of six bars, 4 of 153 distances grew by 0.4–1.0 staff spaces on
  the plain score, 1 by 0.2 on the full one, the others by less than 0.02. **Rejected:** one
  exact box per item (about 85 % of a cell's items leave the staff, so about 170 bytes more per
  cell, beyond the ceiling of 1 250); one box per column with the stems inside (measured: distances
  up to 3 staff spaces larger on the plain score); a faster `Item::bounds` alone (a smaller gain,
  and nothing a lazy system's height estimate could use later, F2.21). **Cost, accepted by the
  owner:** S1 looks at each item once more (about 16 instructions per item, after summing in
  `f32` and rounding once per column): cells +8–11 %, the full engraving +6–7.5 %, a key or meter
  change +6.5–7 %; placing a row −12.7 % (normal score) and −1.9 % (full), the pages −8.1 %, one
  note's update +1.2 %. **Rejected:** summing the ink while S1 draws the items (S1 keeps only a
  rough vertical extent there, so every item would still need its full box).

## The index of drawn objects (F2.20a4, approved by the owner on 2026-12-10)

The index foreseen by EG3 for the objects S4 draws, and point D10 of F2.19c1 (the slurs of a row
found by position). Approved as recommended by the owner on 2026-12-10.

- **R65 — The engraver keeps an index of what S4 draws, and the page view places again only the
  systems it names.** The `Engraver` owns a `DrawnIndex` (module `drawn`): for every slur, its
  instrument and the bars of its two events, plus, for every bar, the slurs that start or end in
  it (by ID); for every dynamic and tempo mark its bar; for every hairpin and ottava line the bars
  of its two ends. Bars are kept as `BarId`s. `Engraver::apply` follows the `ChangeSet`: a slur
  named by it is looked up in the model by ID and updated alone; an event inserted or replaced
  may have moved to another bar keeping its ID (`EventChange::Move`), so the slurs on it
  (`Document::slurs_at`) are updated too; the other kinds have no lookup by ID in the model, so a
  kind with a change is read again whole (a few instructions per object, nothing for a kind
  without changes). `Update::drawn_spans` reports, as positions in the bar order after the
  change, the first and last bars of every changed object where it was (the index) and where it
  is (the document); a bar removed by the change is taken at the first moved position. The page
  view places again every system that overlaps one of these spans, **the whole span** (a slur or
  a hairpin crossing a whole system belongs to it too), and no longer every system. Still
  "everything touched": the form, the instrument groups, a staff's first clef, and a rebuilt
  engraver (rare edits that change the whole score's look). A row placed for the page view
  reads the slurs of its own bars from the index (`RowSetting::drawn`); a row placed alone
  (`drawn: None`) reads every slur as before, with the same result. No file-format change, no
  field added to the `ChangeSet`. The property-based oracle gained slurs (added, removed, an
  event under one moved) and tempo marks, compares the kept index with a fresh one and every
  placed system with a fresh placement that reads every slur. **Measured before:** one dynamic
  placed again all 29 systems of the normal score (about 6.9 ms) and all 343 of the heavy one
  (about 253 ms on the development machine); a row's scan of every slur was 4.9 % of a
  full-score row. **Measured after:** the same edit places one system, 0.68 million instructions
  on the normal score and 2.0 million on the heavy one (`layout/repaging`); no other benchmark
  moved by more than 0.7 %.

## Lazy systems (F2.21b, approved by the owner on 2026-12-13)

EG6 written out, with the owner's choices L1–L7 of F2.21b (all as recommended). EG6 holds as
written: S1, S2 and S3 still run at once on opening and after every edit; only S4 is lazy.

- **R66 — A lazy page view places a system only when asked; the others wait with an estimated
  height.** `PageView::new_lazy` breaks the document and stacks its pages with no system placed:
  each `PlacedSystem` has `row: None` and an estimated `ink`. After an edit, every system the edit
  touched waits again instead of being placed (`PageUpdate::waiting`). `PageView::place` places
  given systems; `PageView::place_pending` places the waiting systems nearest to a given one,
  outwards, until a budget of cells (bars × staves) is spent, at least one. Each call stacks the
  pages again once. `PageView::new` keeps the eager view of F2.20a3a (tests, benchmarks,
  specimen). Once nothing waits, the lazy view equals the eager one, system for system and page
  for page: the property-based oracle follows a lazy view through the same random edits,
  placing one system after each step, and compares a fully placed copy with the eager view.
- **R67 — The height of a waiting system is estimated from its cells (L1).** `line::estimate_row`
  gathers what the real row's vertical profile reads from the cells, and nothing else: the column
  boxes of R64 at their x under the system's force (the bars laid end to end at their spacing
  widths, prefixes left out, so the staves of a bar still face each other column by column), and
  the stems and flags one by one (beamed stems at their cell's length). `vertical::estimate`
  spaces the staves by the very rule of R51–R53 and returns the extent of their ink. What the row
  draws itself (beams, slurs, ties, dynamics, hairpins, ottava lines, words, tuplet brackets, a
  piano's dynamics between its staves) is left out, so the estimate is usually a little short.
  **Measured** on the reference scores: mean error 2–3 % on the plain scores and 4–7 % on the
  full ones, 15 % at worst, short in almost every system; 144 million instructions for the 343
  systems of the heavy plain score, against 493 million to place them. **Rejected:** a fixed
  average height (no cost, far worse errors); computing only the vertical part of the real row
  exactly (it needs the row's own items, nearly the cost of placing it); profile columns four
  times wider for the estimate (measured: 3 % fewer instructions, no gain worth a second rule).
- **R68 — A touched system keeps its height while it waits (L2).** When an edit leaves waiting
  a system of the same bars, it keeps the ink it had (placed or estimated); only a system of new
  bars gets a new estimate. So an edit out of sight moves nothing on the pages until the system
  is placed again.
- **R69 — The view places what is in sight, keeps it still, and catches up when idle (L2–L4).**
  The notation view (ADR-0061) places at once, before a frame is shown, every waiting system whose
  ink meets the viewport widened by one viewport height above and below, plus one system on each
  side (L3); it does so after every layout, input, assistive action, menu action, edit and
  wake-up. While systems wait, the window asks to be woken at once (ADR-0040 W2's wake-up), and
  each wake-up places up to 300 cells (about 6 million instructions, about 4 ms on the reference
  laptop), the nearest to the first system in sight first (L4); the input events of a batch come
  after it, so the user waits for one call at most. Placing a system replaces its estimate with
  its real height and moves what is below it, possibly to another page: the view notes the first
  system in sight and its place before placing, and scrolls by as much as it moved after (L2).
  **Rejected:** a worker thread (the engraver is not shared between threads, and the worker of
  ADR-0054 is for files); waiting for the whole idle work before stacking the pages again (pages
  and scroll bar would show the estimates for longer, with no gain for what is in sight).
- **Measured** (`notation_view`, instructions, 1280 × 800): opening the heavy plain score
  1 946 → 1 603 million (−17.6 %, about 1.07 s on the reference laptop), the normal one
  63.9 → 54.3 million (−14.9 %); one idle call 5.3 million (normal) and 6.5 million (heavy); a
  scroll or zoom step +0.3–0.6 % (the search for the systems in sight). The rest of the opening is
  S1 and S2 of every cell and column (about 250 ms on the development machine for the heavy
  score), which EG6 keeps at once: making them lazy too would need a new decision (noted for
  F2.23).

## Bars held on one system (F2.22g, approved by the owner on 2026-12-31)

A two- or four-bar repeat sign (ADR-0066 AG1–AG10) belongs to several cells and stands on a barline.

- **R70 — A system that cuts a sign costs 5 000 more** (AG7, choice A; `breaking::SPLIT_COST`). The bars
  of a sign after its first are **held** to the bar before them; ending a system between two held bars adds
  the cost. It is finite and below the cost of a bar wider than the line, so a line too narrow for the
  whole sign still gets its breaks. A forced break stays a fixed point (R60) and pays nothing. A sign put or
  removed counts as a change of width of the bars that became, or are no longer, held, and of the bar
  before each: the kept entries of EG5 stay right. **Rejected:** an infinite cost, which has no answer on a
  narrow page; holding the bars as one wide bar, which would break the measures kept per bar.
- **R71 — S4 draws the sign** (AG6). The cell of S1 has no item and says which bar of which sign it is
  (`Cell::repeat`); the row, which knows the barlines, draws the sign and its number without a target. A
  cell therefore never depends on its neighbours, and the early cutoff keeps its reach.

## Precision of the implementation (F2.22b4, owner's approval of 2027-01-01)

- **R72 — C and the cut C** (ADR-0018 §7). One glyph of the music font (`timeSigCommon`, `timeSigCutCommon`)
  centred on the middle line, in place of the numbers, at the start of the bar and in the announcement at the
  end of the system before. A change of the sign alone moves no beat and engraves no cell again: the
  time signature belongs to the row (S4), and the systems that show it are placed again because the meter
  may have changed from that bar on. The oracle and a test of their own check it, also between C and the cut C,
  which are equally wide.
