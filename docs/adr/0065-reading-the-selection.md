# ADR-0065 — What the screen reader says about the selection: a live node, one sentence per change

- **Status:** Accepted (owner, 2026-12-21; SCALETTA F2.21c2b2a; choices E1–E10 of the analysis of
  F2.21c2b2 approved first, with the step split into b2a, the mechanism, notes, chords, rests and
  ranges, and b2b, the other objects; the text accepted with its three deviations: a `Status` role
  instead of a `live` field, the last object picked read instead of the first, an ottava line not
  changing the pitch read; precisions of ADR-0061 and ADR-0045 accepted with it). Precision RD9
  (F2.21c2b2b, the other objects; choices G1–G9) accepted by the owner on 2026-12-21 with its
  deviations.
- **Date:** 2026-12-21
- **Refines:** ADR-0061 NV6 (the view's accessibility), ADR-0063 SL5 (the description of the
  selection), ADR-0064 KS3 (the cursor), ADR-0045 WA5 (AccessKit nodes).

## Context

Since F2.21c2a the description of the view's `Document` node says *what kind* of thing is selected
("3 pages, 2 items selected", ADR-0063 SL5), and since F2.21c2b1 the selection moves from the
keyboard (ADR-0064). A blind musician still cannot tell **which** note the arrow reached: a screen
reader reads a node's description when the focus arrives, not each time it changes, and "1 item
selected" names nothing. F2.21c2b2 makes the screen reader say, in the interface's language, what
the selection is: the note, its value, where it is.

AccessKit 0.25 has **live regions**: a node with `Live::Polite` whose name changes is announced by
the adapters of the three platforms (AT-SPI's `announcement` on Linux, UIA's live region changed
event on Windows, `NSAccessibility` announcements on macOS), after what the screen reader is
saying, without moving the focus. Checked in the adapters' sources before this decision.

## Decision

### RD1 — A live node beside the view

The notation view gets a **reader**: a widget of zero size, child of the score area next to the
scroll area, with the new role `AccessRole::Status` of `orchestra-ui` (AccessKit's `Status`, always
`Live::Polite`). Its name is the sentence of RD3–RD7; it draws nothing and takes no input. The
sentence lives in the view's `Score` (`now`, the name sent, and `next`, a sentence waiting), never
in the document: it is derived from the selection, like the highlight.

A screen reader says a live node's text **when it changes**. To say the same sentence again (Tab
back into the score on the same note), the node first loses its name for one update, and the
window wakes itself up at once (`next_wakeup`, as for the lazy systems of ADR-0056 EG6) to send the
sentence in the next one. One frame apart: not audible.

### RD2 — When it speaks

- After **each change of the selection**, from the mouse or the keyboard (ADR-0063 SL1, ADR-0064
  KS2): the new sentence, or no name for an empty selection.
- When **Tab** brings the focus to the score (the column of pages, ADR-0064 KS1) with something
  selected: the same sentence again (RD1). A click gives the focus too, but says its own new
  selection instead; so does a move that arrives in the same batch as the focus.
- The `Document` node's description stays as SL5 made it (pages, then what is selected): it is
  what a screen reader reads when the focus arrives, and the reader adds the details.

### RD3 — The sentence: what, value, facts, where

A list of **segments**, each a whole Fluent message (the words of a segment agree with each other
and their order differs between languages, CLAUDE.md §7), joined by the catalogue's separator (a
comma in the six languages). What changes from one note to the next comes first:

| Selection | Sentence (en-US) |
|---|---|
| a note | *F sharp 4, dotted eighth note, tied, voice 1, measure 1, beat 2, Piano, staff 1* |
| a chord | *chord of 3 notes, C4, E4, G4, quarter note, measure 1, beat 1, Violin I* |
| a notehead of a chord | *E4, note 2 of 3, quarter note, …* (counted from the lowest) |
| a rest | *quarter rest, …*; the whole-bar rest by its own name (*full-measure rest*) |

Always the full sentence: a shorter one after the first ("only what changed") would make the
listener remember the context, and the screen reader's own settings already let them skip.

### RD4 — The facts said only when they hold

In this order, after the value: the tie (*tied*, *let ring*), the grace kind (*acciaccatura*,
*appoggiatura*), the **voice** only when the staff has several voices (a piano's two hands, each on
its own staff, say nothing), the tuplet (*triplet* for 3:2, otherwise *tuplet 5:4*).

### RD5 — Several objects and a range

- **Several objects:** how many (*2 items selected*, the words of SL5), then the reading of the
  **last one picked**, the cursor of ADR-0064 KS3: after Shift+→ the listener hears what was just
  added, which is what moved. (The analysis said "the first"; the cursor is what the keyboard
  moves, so it is read.)
- **A range:** how many bars on how many staves, from which bar to which, from which staff to
  which: *2 measures selected on 3 staves, from measure 1 to 2, from Piano, staff 1 to Clarinet*.
- **Another object** (a slur, a dynamic, a clef…): only *1 item selected* until F2.21c2b2b names
  each kind.

### RD6 — The pitch as the page shows it

The **written** pitch: an instrument's transposition is applied unless the view shows the score at
concert pitch, by one function shared with the engraver (`Instrument::written_pitch` in
`core-model`), so what is heard is what is drawn. An ottava line does not change it: the 8va is an
object of its own, as on the page. The name is the language's (German says *Fis*, *Es*, *B*, *H* in
one word), with the scientific octave after it (*C4* = middle C). A microtonal alteration is the
natural step plus how much of a tone it moves (*C4 plus 1/4 tone*).

### RD7 — Where: bar, beat, staff

The **bar number printed** above the bar (`Document::bar_label`: *8a* in a lettered volta;
*unnumbered measure* for an uncounted bar). The **beat** is the meter's (ADR-0019: 6/8 has two),
from 1, with the fraction of the beat when the event does not start on one (*beat 2 and 1/2*; a
triplet's second eighth on beat 4 is *beat 4 and 1/3*); a bar of free length (a cadenza) says no
beat. `MeterMap::beat_length` (new in `core-time`) gives the beat's length. The **staff** by its
instrument's name, with its number for an instrument of several staves (*Piano, staff 2*).

### RD8 — Languages, tests, cost

The terms are in the glossary (`pitch_names`, `note_value_names`, `dotted_note`, `rest_names`,
`whole_bar_rest`, `beat`, `chord`, `triplet`, `score_reading`), several marked for a native
musician's review. Tests: the sentences in en-US, en-GB, it, fr, de, es on a document of known
content (`crates/app/src/notation/reading.rs`); the live node announced, cleared and sent again in
the window (`crates/app/tests/notation.rs`); the role in `orchestra-ui`
(`crates/ui/tests/controls.rs`). The cost (a handful of Fluent formattings per change of the
selection) is inside the benchmark `arrow_step`.

## Rejected alternatives

- **The description of the `Document` node** changed with each move: screen readers read it on
  focus, not on change; NVDA and Orca would stay silent while the arrows move.
- **Moving the accessibility focus onto one node per note:** a node for every note of the score
  (thousands) or one recreated per move; the focus would leave the column of pages that takes the
  keys (ADR-0064 KS1).
- **A `live` field in `AccessInfo`** beside the role: every live region of the program is a
  status, and AccessKit's `Status` role already means "polite live region"; one role is enough
  (a field can come with the first assertive region, if one is ever needed).
- **Saying only what changed** after the first sentence: see RD3.

## Consequences

- Orca, NVDA and VoiceOver say the selection as it moves; the hand test with a real screen reader
  is the owner's (the CI has none).
- F2.21c2b2b adds the other objects' readings to the same mechanism.
- The program speaks when the selection changes even without a screen reader running: the cost of
  one sentence per change (RD8), nothing on the audio thread.

## Precision of F2.21c2b2b: the other objects (RD9; G1–G9 approved by the owner on 2026-12-21, accepted by the owner on 2026-12-21 with its deviations)

### RD9 — The other objects say what, where and whose

A selected object that is not a note, a chord or a rest is read with the same shape as a note
(RD3): what it is and its value, where it is, then the staff or the instrument it belongs to.

| Object | Sentence (en-US) |
|---|---|
| a clef change | *alto clef, measure 2, beat 3, Piano, staff 2* |
| a key change of the score | *key signature, D major, 2 sharps, measure 3, beat 1* |
| an instrument's own key | *no key signature, measure 2, beat 1, Clarinet* (or the key; or *key signature of the score* when it follows the score again) |
| a dynamic | *dynamic mezzo forte, measure 1, beat 1, Piano* |
| a hairpin | *crescendo hairpin dal niente, measure 1, from beat 1, to beat 4, Piano* |
| a slur | *slur, from measure 1, beat 1, to measure 2, beat 1, Piano, staff 1* |
| an ottava line | *ottava alta, from measure 1, beat 1, to measure 2, Piano, staff 1* |
| a group's bracket | *bracket, from Piano to Clarinet* |
| a barline | *double barline, end of measure 2* |

- **Which objects (G1):** those the engraver draws with an ID today, so a click can select them.
  Tempo marks, voltas, repeat signs, segno and coda, jumps and bar repeats are not drawn as
  targets yet: they still say *1 item selected*, and get their reading when they are drawn.
- **Finding the object (G2):** `Document::object(raw) -> Option<ObjectRef>` in `core-model` says
  which kind holds a raw ID (one counter, so at most one kind). It checks each kind with the
  model's existing scans; the lists are sorted by score position, **not by ID**, so it is
  O(objects of the document) rather than the O(instruments × log n) the analysis expected (a
  deviation: about 15 600 instructions per click on a score with 4 000 dynamics and hairpins,
  benchmark `object_lookup`). No index is added: it would duplicate the lists.
- **Barlines:** a click on a barline selects its bar; its kind comes from the engraver's own rule,
  `orchestra_notation_layout::line::barline_after`, made public, never a second copy of it.
- **Dynamics (G4):** spoken as the Italian words the letters stand for (*mezzo forte*,
  *sforzando*), the same in every language; levels beyond *ppp* and *fff* are spelled; a dynamic
  of the user's own text is read as written.
- **Spans (G5):** from the start to the end; in the same bar the bar is said once. An end exactly
  at a bar's end is in no beat, so only its bar is said.
- **Keys:** a key change of the whole score is read at **concert pitch**, as stored: it has no
  staff, and the click does not say which staff's drawing it came from.
- **Words:** the prepositions agree with what follows in Italian, French and Spanish (*dalla
  battuta*, *dal movimento*), so the messages receive whether the place starts with a bar or a
  beat. The terms are in the glossary (`clef_names`, `key_names`, `barline_kinds`,
  `dynamic_words`, `ottava_lines`, `group_brackets`), all marked for review.
