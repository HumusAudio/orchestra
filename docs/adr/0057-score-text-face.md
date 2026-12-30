# ADR-0057 — Score text: a bundled italic face, shaped by the engraver, one item per glyph

- **Status:** Accepted (owner, 2026-12-06; SCALETTA F2.19d1: choices T1–T7 of the analysis
  approved as recommended, then this text before any code). Precision of ST2 approved by the
  owner the same day, when the benchmark gate measured its first form (option A: a shaper kept
  between rows, with a cache of words).
- **Date:** 2026-12-06
- **Supersedes:** part of [ADR-0044](0044-text-fonts-shaping-glyph-cache.md) TX3, the list of the
  faces inside the program (a sixth face is added); everything else of ADR-0044 stays.
- **Amends:** ADR-0056 EG9 (a new kind of engraved item, a text glyph), `docs/ARCHITECTURE.md`
  (`orchestra-notation-layout` starts using `orchestra-text`, already among its allowed
  dependencies).

## Context

Until F2.19c the score drew only musical symbols, all from Bravura: dynamics included, since every
named dynamic is a precomposed SMuFL glyph (ADR-0056 R33). Three things wait for **words** printed
in the score:

1. the text style of hairpins, *cresc.* and *dim.* followed by dashes (`HairpinStyle::Text`,
   ADR-0024 §8), stored in the model since F1.09c and not drawn;
2. dynamics written as free text (`DynamicMark::Other`: "più f", "subito p", "dolce"), of which
   only the ones made of dynamic letters are drawn today (R33);
3. expressions (*dolce*, *espress.*), which the model does not hold yet (F2.19d2).

Scores print these words in an **italic serif**, beside Bravura's dynamics. The program bundles
Inter (three weights), Bravura and JetBrains Mono (ADR-0044 TX3): none is a score's italic. ADR-0044
TX3 says that adding a face is "a small change recorded in this ADR's successor, never a silent
one" (binary size, CLAUDE.md §5).

Engraved items are 16 bytes (ADR-0056 EG9): a target, x and y, an `extent` of 16 bits that holds a
SMuFL glyph's index (or a line's length), a kind and a rise. They hold no string, and the score is
measured by the engraver (collisions, chains of dynamics), so a word must be measured where it is
placed, not later in `ui`.

## Decision

### ST1 — The face: Source Serif 4 Italic (choice T1)

`assets/fonts/source-serif-4/SourceSerif4-It.otf` (Adobe, version 4.005, SIL OFL 1.1, already in
the repository for the guides, its license verified on 2026-10-28) is embedded in the program as
`FaceId::SourceSerifItalic`, the **score text face**. About 169 KB more in the binary (3.0 →
3.2 MB of font data). Only the italic: regular and bold text in the score (titles, tempo words)
come with their own steps, each recorded as here.

**Precision (F2.22e3a, 2026-12-29):** the names of the instruments (ADR-0068 AC6) are printed
upright, in the roman of the same family: `SourceSerif4-Regular.otf` (same version, license and
origin) joins the program as `FaceId::SourceSerifRegular`, 235 KB more. Its glyphs are items of
their own kind, `ItemKind::NameGlyph`, which differs from `TextGlyph` only by the face.

### ST2 — Shaped by the engraver, one item per glyph (choices T2, T3)

- A word is shaped once, by `orchestra-notation-layout`, with `orchestra-text`'s `Shaper`
  (kerning, ligatures), at a size in staff spaces (ST3): the positioned glyphs are known where the
  word is placed, so collisions and chains measure the real ink.
- Each glyph becomes one engraved item of a new kind, `ItemKind::TextGlyph`: its `extent` holds the
  **glyph ID** in the score text face (fonts have at most 65 535 glyphs, exactly the field's
  range), x and y its origin, its target the model object. Still 16 bytes; no string anywhere in
  the caches.
- `ui` draws these items as a glyph run of the score text face, as it does for Bravura's.
- Words are shaped in the **row** (where dynamics and hairpins are placed), with a shaper the
  caller creates once and lends to every row (`text::Words`, `line::place` takes `&mut Words`):
  it keeps the faces, the shaper's buffers and shape plans, and a **cache** of the words already
  shaped, so each distinct word is shaped once and a redrawn row pays one lookup per word. A row
  without words never touches it. Every caller is updated in the same commit.

  *Precision (2026-12-06):* the first form took `&Faces` and made a shaper per row; the benchmark
  gate (ADR-0017) measured a row of the full reference score at +21 % (its "dolce" and *cresc.*
  shaped again at every row, with harfrust's plans rebuilt each time). With the shaper kept and its
  cache, a redraw finds the words ready, as it does in the program.

### ST3 — The size: an em of 2.2 staff spaces (choice T6)

The text's em is 2.2 staff spaces, so that its lower-case letters stand about as high as
Bravura's dynamic letters. Provisional, tuned by eye on the continuous view.

### ST4 — The words are notation, not interface text (choice T4)

*cresc.*, *dim.* and the words of a free-text dynamic are printed as written, in every interface
language, like *pp* and "8va": they are Italian musical terms (or the user's own text), not
messages of the program, so they are not in the Fluent catalogues (CLAUDE.md §7 concerns the
interface). The words of the text style of hairpins are the abbreviations "cresc." and "dim.".

## Alternatives rejected

- **Academico** (Steinberg, the text companion of Bravura, OFL): no official public source; it is
  found only inside Dorico or in third-party packages.
- **Edwin Italic** (MuseScore's score text font, New Century Schoolbook style): made for scores,
  but its license is reported both as OFL and as AGPL with an exception, to be verified in its
  repository, and it would be a new download. Kept as the alternative should the owner prefer its
  look after seeing the screenshots.
- **Inter Italic**: a sans-serif, unusual in scores. **Bravura Text**: 3 MB, and its text glyphs are
  musical symbols, not a text face.
- **Strings in the row, shaped by `ui`**: the engraver could not measure the words, and every
  redraw would shape again.
- **A separate list of text runs per bar** beside the items: a second structure to keep in step
  with the items, for no gain over one item per glyph.

## Consequences

- `orchestra-text` gains the face (`FaceId::COUNT` 5 → 6) and its test of every face's glyphs;
  `notation-layout` gains its dependency on `orchestra-text`, and `line::place` its `&mut Words`
  argument (callers: the screenshots, the tests, the oracle, the benchmarks).
- ADR-0056 gains a precision for the words in the row (F2.19d1): *cresc.*/*dim.* with their
  dashes in the chains of dynamics, free-text dynamics as italic words and Bravura letters.
- The binary grows by about 169 KB.
