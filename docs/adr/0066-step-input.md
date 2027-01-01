# ADR-0066 — Step input: a caret, overwriting, rests written out, keys of MuseScore

- **Status:** Accepted (owner, 2026-12-22; SCALETTA F2.22a1, PR #174; choices I1–I12 of the analysis of F2.22a approved by the
  owner on 2026-12-22, all as recommended, with the split of F2.22 into F2.22a1, F2.22a2, F2.22c,
  F2.22d and the new step F2.22e).
- **Date:** 2026-12-22
- **Refines:** ADR-0026 V2 (overwriting as a composed command), W3 (step input adds the bars it
  needs), §6 (new bars stay empty; the rests are the composed command's), §3 (the caret is view
  state, like the selection); ADR-0024 §2 (whole-bar rests); ADR-0048 AM3, AM5 (plain letters and
  digits in the `notation` context); ADR-0064 KS2 (↑ and ↓ given to the pitch), KS3 (the voice of a
  staff).
- **Amends:** nothing.
- **Precisions** AB1–AB10 (F2.22f, owner's approval of 2026-12-29), at the end: dynamics and hairpins
  (written in F2.22f1), slurs and the spelling of one note (written in F2.22f2).
- **Precisions** AG1–AG10 (F2.22g, owner's approval of 2026-12-31), at the end: the two- and four-bar
  repeat signs. **Complete R1** and extend R2–R9 to them.
- **Precisions** AH1–AH14 (F2.22b, owner's approval of 2026-12-31), at the end: bars put in and deleted
  (AH1–AH4, written in F2.22b1), meters (AH5–AH10, written in F2.22b2), irregular bars and bar numbers (AH11–AH14,
  written in F2.22b3; a precision of ADR-0018 §5: an uncounted pickup leaves number 1 to the next bar); the way back
  of a pickup (F2.22b5, owner's approval of 2027-01-01).
- **Precisions** AI1–AI8 (F2.22b4, owner's approval of 2027-01-01), at the end: common time and cut time.
- **Precisions** W1–W8 (F2.22h, owner's approval of 2026-12-26), at the end: refusals on the screen.
  **Amends L7**: the reason is shown as well as said.
- **Precisions** R1–R10 (F2.22d3, owner's approval of 2026-12-26), at the end: the one-bar repeat (%).
  **Completes** ADR-0026 X4 and **amends U6**: Delete on a range takes bar-repeat signs away too.
- **Precisions** Q1–Q10 (F2.22d2b, owner's approval of 2026-12-26), at the end: V9 and V10 in detail,
  the key dialog and respelling.
- **Precisions** V1–V10 (F2.22d2, owner's approval of 2026-12-26), at the end: the Add menu
  (**completes P10**), ottava lines, Delete on drawn objects, tuplets into plain values (written in
  F2.22d2a), key signatures and respelling (F2.22d2b).
- **Precisions** U1–U10 (F2.22d1, owner's approval of 2026-12-26), at the end: notes to another voice
  (M7), bars emptied (completes L1), breaks, the Format menu (**amends M10**: the stem actions moved
  there from Edit).
- **Precisions** M1–M12 (F2.22c2, owner's approval of 2026-12-23): voices (M1–M7, written in
  F2.22c2a), stem direction (M8–M10, F2.22c2b, with a new ADR), tuplets (M11–M12, F2.22c2c).

## Context

Since F2.21 the score can be seen, scrolled, selected and read from the keyboard, but not changed:
the editor of ADR-0026 exists, and `MainWindow::execute` runs a command and makes the view follow
it, but no key reaches it. F2.22 lets the user write music from the keyboard ("step input", the
heart of milestone M2B).

Constraints already fixed by Accepted ADRs:

- An event is entered **only into free space** (ADR-0026 V2): writing over existing music is "a
  composed command of F2.22: delete the range, then enter". An event that would reach past the last
  bar is refused, and "step input may add bars and enter the note in one transaction" (W3). An
  event across a barline becomes a tie chain (V3).
- New bars are **empty** (ADR-0026 §6), and a voice may have **gaps** (ADR-0024 §1): today an empty
  bar or a gap is drawn as nothing, so one quarter note in an empty 4/4 bar would stand alone.
- Commands are **data**, one transaction is one step of undo, the selection is view state outside
  the history (ADR-0026 §1–§3, ADR-0063).
- A context's shortcut covers a global one while the focus is in its view (ADR-0048 AM3): that is
  how plain letters reach the score. Digits match by their place on the digit row (AM5 (ii)), so
  AZERTY users get the durations without Shift. Arrows, Enter, Escape and Tab stay fixed keys
  (AM8); ADR-0064 KS2 leaves ↑ and ↓ for "the pitch of the selected notes".
- Pitches are stored at **concert pitch**, spelled (ADR-0023); the clef never changes a pitch.

### Sources checked (2026-12-22)

- **MuseScore Studio** enters note input with N; 1–9 choose the duration (5 is the quarter note),
  A–G enter a pitch, 0 a rest, the full stop adds a dot; ↑ and ↓ move the last note by a semitone,
  Ctrl+↑/↓ by an octave; Shift+letter adds a note to the chord, Alt+digit an interval above; notes
  **overwrite** what is there and the rest of a bar is always filled with **rests**
  ([handbook 4](https://musescore.org/en/handbook/4/entering-notes-and-rests),
  [handbook 3](https://handbook.musescore.org/3/basics/note-input)).
- **Dorico** starts note input with Shift+N at a **caret**; 6 is the quarter note, 5 the eighth,
  7 the half; the comma toggles rests; notes overwrite by default (Insert mode pushes the music);
  rests are **implicit**, computed by the program, and "Dorico will create the appropriate rests
  for you"
  ([durations](https://www.steinberg.help/r/dorico-pro/5.1/en/dorico/topics/write_mode/write_mode_durations/write_mode_duration_selecting_t.html),
  [inputting notes](https://www.steinberg.help/r/dorico-pro/5.1/en/dorico/topics/write_mode/write_mode_note_input/write_mode_note_input_inputting_notes_t.html),
  [rests](https://steinberg.help/dorico/v4/en/dorico/topics/write_mode/write_mode_note_input/write_mode_rests_inputting_t.html)).
- **Gould**, *Behind Bars*, rests: a rest shows the beat; in 4/4 a half rest starts on beat 1 or
  3, never on beat 2; in 3/4 beats 2 and 3 are two quarter rests; in compound time a beat's rest is
  dotted; a part of a beat is filled with the smaller values first, so the larger one falls on the
  stronger subdivision.

What the sources show: both programs overwrite and add the bars they need; they differ on how the
rest of a bar is shown. MuseScore writes the rests into the score; Dorico derives them.

## Decision

### SI1 — A note-input mode with a caret (I1)

Step input is a **mode** of the notation view, entered with **N** (an action of the `notation`
context, changeable) and left with **Escape**. In the mode a **caret** says where the next event
goes: a voice, a bar and an offset in the bar (`Caret` in `orchestra-core-model`, module
`step_input`). The caret is **view state**, like the selection (ADR-0026 §3, ADR-0063): it is not
in the document, not in the history and not saved.

- **Where it starts.** At the selection's cursor (ADR-0064 KS3): a selected event's (or note's)
  voice, bar and offset; a range's first bar on its anchor's staff, at offset 0; with nothing
  selected, the first bar in sight on the first staff, at offset 0. On a staff the voice is the
  instrument's first voice whose home staff it is (KS3).
- **Where it can stand** (its **stops**, I10): the start of a non-grace event of its voice; the
  start of a gap (the end of an event that no other event follows at once, inside its bar); offset
  0 of a bar where the voice has no event; and the **end of the score** (the last bar's end), where
  the next event adds bars. ← and → move to the previous and next stop.
- **After an entry** it moves to the end of what was entered (into the next bar when that end is
  the bar's end, except at the end of the score).
- Inside a tuplet the caret does not stand in this step: tuplets are entered in F2.22c.

### SI2 — Overwriting: `Command::Overwrite` (I2, I8)

`Command::Overwrite(NewEvent)` is the composed command of ADR-0026 V2, one transaction, one step of
undo. For a chord (not a grace chord) or a rest of a written value, outside any tuplet:

1. **Refused** when the caret stands inside an event of its voice (`DocumentError::InsideEvent`):
   the caret's stops make this impossible from the interface, the command checks it anyway.
2. **Bars added at the end** when the event reaches past the last bar (W3): as many as needed, one
   `InsertBars` each, taking the last bar's meter (ADR-0026 §6). Each new bar gets a whole-bar rest
   (SI3) in the first voice of every staff, so that no instrument shows a bar of nothing. A free bar
   still grows instead (ADR-0026 V5).
3. **What is overwritten** is every non-grace event of the voice that **starts** inside the new
   event's span, with its grace notes, slurs and ties (`delete_events`, ADR-0026 V6). An event that
   starts inside and ends past the span is removed whole; the music after the span is not moved. A
   tuplet member inside the span refuses the command (`DocumentError::OverwritesTuplet`) until
   F2.22c decides how tuplets are overwritten.
4. **The event is entered** with `EnterEvent`: across barlines a tie chain (V3).
5. **The rest of its last bar** is filled with rests (SI3): from the event's end to the next event
   of the voice in that bar, or to the bar's end.

### SI3 — Rests written out, grouped by the beats (I3)

The rests step input needs are **events of the document** (MuseScore's way, option B of I3): they
have IDs, so they can be selected, read by the screen reader, deleted and played as silence, and
the engraver draws them as it draws every rest. Nothing is derived twice: the engraver shows only
what the document holds (ADR-0003).

A gap from offset *a* to offset *b* of a bar is written as:

- one **whole-bar rest** (`RestValue::WholeBar`) when it is the whole bar and the voice has no
  other event in it;
- in a **free bar**, the written values of the gap, longest first (ADR-0026 V3's palette);
- otherwise, beat by beat (`MeterMap::beat_of`, `beat_length`: the counting of ADR-0019):
  - **a part of a beat** is filled with plain values aligned to the beat: at each point the
    longest plain value that starts on a multiple of itself (counted from the beat's start) and
    fits, so a sixteenth then an eighth after a sixteenth note (Gould);
  - **one whole beat** is one rest when one written value (with at most one dot) has its length,
    otherwise it is filled as a part of a beat;
  - **whole beats** are joined into one rest when the joined length is one written value (with at
    most one dot) and starts, counted from the bar's nominal start, on a multiple of itself: in 4/4
    beats 3–4 are a half rest, beats 2–4 a quarter and a half; in 3/4 beats 2–3 two quarters; in
    12/8 beats 3–4 a dotted half; in 6/8 one beat a dotted quarter;
  - a length no value can write (a third of a beat after a tuplet) is refused with
    `DocumentError::NotWritable`, and with it the command.

`Command::InsertBars` keeps making empty bars (ADR-0026 §6 is unchanged): the whole-bar rests are
added by the composed commands that need them (SI2 step 2 here; the interface's "insert bars" in a
later step).

### SI4 — The keys (I4, I6, I7)

Actions of the `notation` context (ADR-0048), shown and changeable in the Preferences, in no menu
until the Note input menu exists; the same defaults on the three platforms (Primary is Ctrl or ⌘):

| Keys | Action |
|---|---|
| N | Enter or leave note input |
| 1–9 | Duration: 1 = 64th, 2 = 32nd, 3 = 16th, 4 = eighth, 5 = quarter, 6 = half, 7 = whole, 8 = breve, 9 = longa |
| . (full stop) | Add or remove a dot to the duration |
| A–G | Enter that note |
| 0 | Enter a rest of the duration |
| Shift+A–G | Add that note to the chord just entered, above it |
| Alt+2 … Alt+9 | Add the interval of a second … ninth above the chord's highest note |
| ↑ / ↓ (fixed, ADR-0064 KS2) | The selected notes a semitone up / down |
| Primary+↑ / Primary+↓ | The selected notes an octave up / down |
| ← / → (fixed) | In note input, the caret to the previous / next stop |
| Escape (fixed) | Leave note input |

The entered event becomes the **selection** (its chord), so ↑ and ↓ change it at once and the screen
reader reads it (ADR-0065). Alt+digit does not touch the menus' keys (AM8 keeps Alt+letter).

### SI5 — The pitch of a letter (I5)

A letter names a **written** step, as the page shows it:

- the **alteration** is the one of the key signature the instrument's part shows at the caret
  (`Document::written_key_at`; natural without a signature);
- the **octave** puts the note nearest to the **previous note** of the voice before the caret (its
  chord's lowest note, as written), within a fourth: seven steps leave exactly one choice. With no
  previous note it is the octave nearest to the **middle line** of the clef in force at the caret;
- the written pitch is turned into concert pitch by the instrument's transposition (ADR-0023 §7)
  for the document.

Shift+letter adds the nearest note of that step **strictly above** the chord's highest note (an
octave above when it is the same step). Alt+*n* adds the diatonic interval *n* above the highest
note in the written key; an octave (Alt+8) keeps the highest note's alteration.

### SI6 — A semitone and an octave: `Command::ShiftPitch` (I6)

`Command::ShiftPitch { notes, shift }` moves notes by a semitone or an octave, up or down, in one
transaction:

- **semitone**, on the written pitch: if a note of the written key sounds the target, it is that
  note (A up in F major is B♭); otherwise up raises the note a semitone below (C up in C major is
  C♯) and down lowers the note a semitone above (D down is D♭). A microtonal alteration keeps its
  step and moves its alteration by a semitone;
- **octave**: the same spelling an octave away;
- a tie chain moves whole (ADR-0026 W2), once even when several of its notes are listed.

The same command will serve F2.22c to change the pitch of any selection.

### SI7 — Undo, reading, cost (I9, I11)

- Every entered note, rest, added chord note and pitch change is **one step of undo**.
- The caret is drawn by the view (F2.22a2): a vertical line in the accent colour across the staff,
  with the current duration's Bravura glyph above it.
- **Cost.** An overwrite touches the cells of the event's span and the gap after it: O(events of
  those cells + the rests written) plus the edits and the local check, as `EnterEvent`; the bars
  added are the cost of `InsertBars`. Measured by the benchmark `overwrite_note` (normal and heavy
  scores), against the budget of one keystroke (≤ 1 ms on the reference laptop, ADR-0026 §8).

### SI8 — Tests

- Cases: overwriting a longer and a shorter event, a whole-bar rest, a gap, an empty bar, across
  barlines with ties, at the end of the score (bars added with whole-bar rests on every staff), in
  a free bar, inside an event (refused), over a tuplet (refused); the rests of SI3 in 4/4, 3/4, 6/8,
  12/8, 5/8 (2+3), partial beats and a pickup; the letters' octaves and alterations with
  transposing instruments and every clef; the semitone spellings of SI6 in sharp and flat keys,
  tie chains, octaves.
- Property tests on random documents and random sequences of `Overwrite` and `ShiftPitch`:
  `validate` passes after each command, undo gives back the document, redo the same document again.
- The caret's stops and its moves, without an interface.

## Rejected alternatives

- **Implicit rests** (Dorico, option A of I3): no data, but rests without IDs could not be selected,
  read or deleted with the tools of ADR-0063 and ADR-0065, and the engraver would need a second
  source of what a voice holds.
- **Inserting instead of overwriting** as the default: the programs agree on overwriting; insertion
  that pushes the music on is a later mode.
- **Dorico's keys** (6 for the quarter note, comma for rests): equally good, less common among the
  free programs most users come from; every key can be changed.
- **Step input without a mode** (Sibelius: letters act on the selection): the letters would act
  whenever the score has the focus, and a stray key would write a note.
- **Rests added by `InsertBars`**: it would change ADR-0026 §6, which keeps the bar commands
  primitive; the composed commands add them where the user expects them.

## Consequences

- `orchestra-core-model` gains the module `step_input` (`Caret`, the pitch of a letter, the stops)
  and the commands `Command::Overwrite` and `Command::ShiftPitch`, with the errors
  `DocumentError::InsideEvent` and `DocumentError::OverwritesTuplet`; `Clef::bottom_line_index`
  moves from the engraver to the model, which now needs it too (one function, two readers).
- F2.22a2 writes the interface: the actions and their texts in six languages, the caret's drawing,
  Undo and Redo of the Edit menu wired to the editor, screenshots and the guides.
- Not in this step (F2.22c): ties while entering, the choice of a voice, double dots, tuplets
  while entering and overwriting a tuplet, the modified mark after an undo; the instruments of a new
  project (F2.22e).

## Precisions J1–J12 (F2.22a2, owner's approval of 2026-12-22)

The interface of step input, as the owner approved it before F2.22a2a:

- **J1 — Two steps.** F2.22a2a: the mode, the caret, the durations, the dot, the letters, the rest,
  Undo and Redo, the reading, the guides. F2.22a2b: the chords (Shift+letter, Alt+digit) and the
  pitch (↑/↓, Primary+↑/↓).
- **J2 — The keys act only in the mode.** The durations, the dot, the letters and the rest are
  disabled while note input is off: a stray key writes nothing. (A duration acting on the selection
  outside the mode is an edit: F2.22c.)
- **J3 — Escape.** In the mode, Escape leaves it and keeps the selection; a second Escape clears it.
- **J4 — ← and → in the mode** move the caret by a stop and select the event starting there, so the
  screen reader reads it; at a gap, an empty bar or the end of the score nothing is selected.
- **J5 — A click in the mode** selects as always, and the caret moves to the selection's cursor; so
  does every other move of the selection (Primary+→…). An empty selection keeps the caret.
- **J6 — Undo and Redo** of the Edit menu run the editor's history, enabled only when there is a
  step; after an undo the view and the selection follow, and a caret whose place went starts again
  at the selection.
- **J7 — The caret's look** (a precision of SI7): the line and the duration's glyphs are drawn in
  `ink-selected`, the score's selection colour, not in the interface's accent: `ink-selected` is
  checked for contrast on both papers (ADR-0062), the accent never against the paper. The line
  spans the staff with a space beyond each outer line; the duration (notehead, stem, flag, dots,
  Bravura's glyphs at the small size) stands above it. The view scrolls to keep the caret's bar in
  sight.
- **J8 — Reading.** Entering: "Note input, quarter note"; leaving: "Note input off"; a new duration:
  the duration alone. The entered event becomes the selection and is read as any selection.
- **J9 — The starting duration** is the quarter note, kept while the window is open (also across
  leaving and entering the mode), never saved. A digit drops the dot, as in MuseScore.
- **J10 — No menu** for note input yet; its nineteen actions are in the Preferences → Keyboard.
- **J11 — The check by hand** uses `cargo run -p orchestra-app --example empty-piano`, which writes
  a project with an empty piano (`orchestra-test-scores::empty_piano`) until F2.22e brings the
  instruments. (Removed with F2.22e2, ADR-0068 AA9.)
- **J12 — Cost and tests.** The benchmark `note_entry` (`notation_view`) measures one keystroke,
  key to recorded frame, on the normal and heavy scores; the window's tests drive N, the durations,
  the letters, Escape, the arrows, Undo and Redo through real key presses, headless.

## Precisions K1–K8 (F2.22a2b, owner's approval of 2026-12-22)

The analysis of F2.22a2b (chords and pitch in the window) settled what SI4 left open. Approved as
recommended; none changes a decision above.

- **K1 — Where ↑/↓ and Primary+↑/↓ work.** Everywhere, in and out of note input, whenever the
  selection names notes (a note, a chord, a range with chords), as in MuseScore. Without notes ↑
  and ↓ scroll the view as before. ↑ and ↓ stay fixed keys (ADR-0048 AM8), taken by the score's
  column only with notes selected; Primary+↑/↓ are the actions `octave_up`, `octave_down`.
- **K2 — A range of bars.** ↑/↓ move every note of every chord of the range, on all its staves and
  in all their voices.
- **K3 — The chord of Shift+letter and Alt+digit.** The selection's cursor: its last object, a
  chord or a note of one; after an entry that is the note just written. With a rest, nothing or
  another object selected, nothing happens. Only in note input, as the letters (J2).
- **K4 — After an addition** the added note alone is selected, as in MuseScore (so ↑/↓ move only
  it, and the reader says "E5, note 2 of 2"); the caret does not move.
- **K5 — Reading.** After any edit the selection is read again even when it is the same objects,
  so the new pitch after ↑ is heard.
- **K6 — Repetition.** ↑/↓, Primary+↑/↓, Shift+letter and Alt+digit repeat while the key is held.
- **K7 — Names**, modelled on MuseScore Studio's catalogues: "Add note A to chord", "Enter
  interval: third above", "Move up an octave", "Move down an octave", in six languages.
- **K8 — Cost and tests.** The benchmark `pitch_step` (`notation_view`) measures one ↑ on a
  selected chord, key to recorded frame; the window's tests drive chords, intervals, semitones with
  the key's spelling, octaves, a range, the reading and Undo through real key presses; screenshot
  `score-window-chord`.

## Precisions L1–L8 (F2.22c1, owner's approval of 2026-12-22)

The owner split F2.22c into **F2.22c1** (editing the selection: Delete, durations and dots of the
selection, double dot, ties, the selection and the modified mark after an undo, refusals said) and
**F2.22c2** (voices, tuplets, stem direction, with a new format version), and approved L1–L8 as
recommended:

- **L1 — Delete.** A new action *Delete* in the Edit menu, key Delete (Backspace and Delete on
  macOS), in the notation view's context so text fields keep the keys. A chord becomes a rest of
  its value in its place (in its tuplet, if any); a grace chord goes; a note of a chord with other
  notes leaves the chord (every note of a chord selected: the chord becomes a rest). Rests stay.
  One undo step. When nothing is left selected, the rest written last is selected and read.
  A range is not emptied here (F2.22d; done in F2.22d1, U5).
- **L2 — Durations and dots on the selection.** Out of note input, with events selected, the
  digits give them that value and the dot toggles theirs (J2 is narrowed: disabled only without
  note input and without selected events). New command `Command::ChangeDuration { event, value }`:
  it keeps the event's IDs; shorter, the freed space is written with rests (SI3); longer, what of
  its voice starts inside the new span is overwritten as by `Overwrite`, bars added at the end,
  across barlines a tie chain whose first part is the event; a grace chord and a free bar's event
  only take the value; a tuplet member is refused (F2.22c2). Several events: one transaction.
- **L3 — Double dot.** An action *Toggle double duration dot* without a default key (as in
  MuseScore Studio 4): two dots or none, on the next entry in note input, on the selection
  outside.
- **L4 — Ties.** The `+` key, matched by the character. In note input: a chord of the selected
  chord's pitches and the current duration at the caret, tied from it, in one transaction
  (`Overwrite` then the new `Command::TieForward`); refused when the selected chord does not end
  at the caret. Out of note input: `Command::TieForward` on the selected notes ties each to the
  same pitch in the event that starts where its chord ends; when none can gain a tie, those tied
  there are untied (a toggle); nothing to change is refused (`DocumentError::NothingToTie`).
- **L5 — After an undo or a redo** the events the step inserted or replaced become the selection,
  in score order, and are read. In note input an undo brings the caret back to where the undone
  change began (the first of those events), so the user writes there again; a redo leaves the
  caret where it is; a caret whose place went starts again at the selection.
- **L6 — The modified mark** follows the history (precision of ADR-0050 DG5): the editor's history
  state.
- **L7 — Refusals are said.** The screen reader hears a short reason ("Tuplets cannot be
  overwritten yet", "No note of the same pitch follows to tie to") or "Not possible here"; no
  sound, no dialog. (Since F2.22h also shown on the screen: W1.)
- **L8 — Cost and tests.** Benchmarks `delete_step` and `duration_step` (`notation_view`); model
  tests of both commands, the history state and the property test with them; window tests with
  real key presses; screenshot `score-window-tie`; both guides.

## Precisions M1–M12 (F2.22c2, owner's approval of 2026-12-23)

The owner split F2.22c2 into **F2.22c2a** (voices), **F2.22c2b** (stem direction, file version 6,
a new ADR-0067) and **F2.22c2c** (tuplets), and approved M1–M12 as recommended. M1–M7 are written
in F2.22c2a; M8–M12 are recorded here so that the later steps need no new analysis.

### Voices (F2.22c2a)

- **M1 — Keys.** Primary+Alt+1–4 (Ctrl+Alt, ⌘⌥ on macOS: MuseScore's "Use voice 1"…"4"), in note
  input only. Voice *k* of a staff is the *k*-th voice of its instrument whose home staff it is,
  in the instrument's order (`staff_voice`). The digit is matched by its key of the digit row
  (ADR-0048 AM5), so AltGr+2, which types "²" on a German Windows keyboard where Ctrl+Alt is AltGr,
  still chooses voice 2 (tested; to check by hand on Windows).
- **M2 — A voice the staff lacks is created by its first note,** in the same transaction (one undo
  takes away note and voice): the window keeps the choice as view state (`PendingVoice`) until
  then, so pressing the keys alone never changes the document. Voice 3 of a staff with one voice
  creates voices 2 and 3; an empty voice stays (it draws and plays nothing). The voice is a new
  object of the edit layer (ADR-0026 §16).
- **M3 — The caret keeps its place in the music** when the voice changes (`Caret::in_voice`); a
  place inside an event of the new voice moves back to that event's start. While the chosen voice
  does not exist yet the caret stays in the voice it was in: ← and → walk that voice's stops, and
  a letter takes its octave from that voice's music.
- **M4 — Rests before the note.** An overwrite fills the voice's gap before the caret, in its bar,
  with rests by the beats (SI3), as well as the rest of the bar after it: voice 2 entered on beat 3
  starts with a half rest. Step 5 of SI2 (`fill_before`); in voice 1 the caret's stops make it
  rare (an entry in a bar left empty by *Insert bars*, at a place other than its start).
- **M5 — Delete on a rest of voices 2–4 removes it** and leaves a gap (MuseScore's behaviour); a
  rest of voice 1 stays (L1), and so does a rest inside a tuplet (F2.22c2c).
- **M6 — The voice is shown and said:** a small Bravura digit after the caret's duration when the
  voice is not the first, in `ink-selected`; the screen reader says "Voice 2" when a voice is chosen
  and "Note input, voice 2, quarter note" when note input starts in a voice other than the first.
  No colour per voice for now (themes and accessibility).
- **M7 — Moving selected notes to another voice** (Primary+Alt+*n* out of note input) is F2.22d's
  (done in F2.22d1, U1–U4).

### Stem direction (F2.22c2b)

- **M8 — Where.** A map event → {up, down} in the `layout` section of the file (ADR-0059 BR8),
  no entry meaning automatic; `Command::SetStem { events, direction: Option<…> }`; deleting an
  event deletes its choice in the same transaction (a new rule of `validate`); file version 6, the
  migration v5 → v6 changes only the version number. Recorded in a new ADR-0067.
- **M9 — Drawing.** The choice is per chord, grace chords included; it overrides the voice's
  direction; in a beam group the first forced member decides the group.
- **M10 — Keys.** X flips the direction drawn (forcing it), as MuseScore; an action *Automatic
  stem direction*, without a default key, in the Edit menu (the Format menu since F2.22d1, U9),
  removes the choice. The window asks the
  engraver which direction is drawn.

### Tuplets (F2.22c2c)

- **M11 — Keys.** Primary+2…9 with MuseScore's ratios (2:3, 3:2, 4:3, 5:4, 6:4, 7:4, 8:6, 9:8, to
  be checked against the sources), the unit being the current duration. In note input: the tuplet
  created at the caret over what is there, filled with rests of the unit, the caret inside it. Out
  of note input, on a selected chord: the chord becomes the first member, the rest of the tuplet
  rests. A tuplet that would cross a barline is refused for now; nested tuplets are allowed (depth
  ≤ 4, ADR-0024 §3).
- **M12 — Overwriting.** An entry covering a whole tuplet removes it; one cutting part of it is
  refused, and the refusal is said; inside a tuplet the entry is written in the tuplet's time, what
  does not fit is refused, and the rests are plain values aligned to the unit (not by beats);
  `ChangeDuration` works inside a tuplet; Delete on a tuplet of rests only replaces it with a rest
  of its total.

## Precisions P1–P10 (F2.22c2c, owner's approval of 2026-12-24)

The analysis of F2.22c2c checked M11 against MuseScore Studio's source (branch main, read
2026-12-24): `Tuplet::conventionalTupletDenominator` gives exactly 2:3, 3:2, 4:3, 5:4, 6:4, 7:4,
8:6, 9:8, and the tuplet commands' default (`TupletSelectedDuration::SUBDIVISION`) takes the
selected duration as the tuplet's **unit**, as M11 says (older versions took it as the total).
MuseScore also makes one tuplet on **each** selected chord or rest, skipping those an earlier one
swallowed. The owner approved P1–P10 as recommended.

- **P1 — Split.** **F2.22c2c1** (the model: the command that makes a tuplet, writing over and
  inside tuplets, a new duration inside one, a tuplet of rests made plain, the property test) and
  **F2.22c2c2** (the window: keys, texts in six languages, readings, benchmark, screenshot,
  guides).
- **P2 — One composed command,** `Command::OverwriteTuplet { at, tuplet }`: the tuplet lasts
  `normal × unit` from `at`, what starts in that span is overwritten as an entry overwrites it
  (bars added at the end of the score), the tuplet is filled with rests of its unit; one step of
  undo; refused across a barline (`TupletCrossesBarline`) and over part of another tuplet.
- **P3 — Which tuplet an entry goes into** is found by the model, not kept by the caret: the
  deepest tuplet whose span holds the caret's position. At a tuplet's start the entry goes into
  it (as in MuseScore); to replace a whole tuplet with a long note, delete it first (P7) or write
  from before it.
- **P4 — Primary+2…9 in note input** make the tuplet at the caret, the unit being the current
  duration; the caret stays on its first rest. A caret inside a tuplet nests the new one (depth
  ≤ 4), which must fit in the space left (`DoesNotFitTuplet`).
- **P5 — Out of note input,** as MuseScore: on **each** selected chord or rest, the unit being the
  event's own value, the event becoming the first member; on a range of bars, the first event of
  each staff. *(The range's part amended by T4: every event of the range, as MuseScore.)*
- **P6 — Writing inside a tuplet:** in its time; what would end after it is refused
  (`DoesNotFitTuplet`, "It does not fit in the tuplet"); the rests after the note are plain
  values aligned to the unit (up to the unit's next multiple, then rests of the unit); a nested
  tuplet is overwritten only whole. An entry covering a whole tuplet from before it removes it; one
  covering part of it is refused (`OverwritesTuplet`, "That would cut a tuplet").
- **P7 — Delete on a tuplet:** on a selected rest of a tuplet holding only rests, the whole tuplet
  becomes plain rests of its total (`Command::ClearTuplet`: by the beats, a whole-bar rest when it
  filled the bar alone, aligned to the parent's unit when nested). The first Delete turns the
  chords into rests, the second removes the tuplet.
- **P8 — A new duration inside a tuplet** works in the tuplet's time, within P6's limits.
- **P9 — Keys and names.** Eight configurable actions, Primary+2…9, the digit matched by its key of
  the digit row (as the voices, ADR-0048 AM5, so AZERTY works); names "Duplet / Triplet / … /
  Nonuplet" researched in six languages; new refusals read aloud (across the barline, does not
  fit, would cut a tuplet, nested too deep); the old "Tuplets cannot be overwritten yet" replaced.
- **P10 — No menu items** for now (eight items would crowd the Edit menu): keys and the shortcut
  editor; a later *Add* menu (F2.22d or after) will hold them; the guides say so.

Written in F2.22c2c1 beyond the list: `DocumentError::TupletHasNotes` (a `ClearTuplet` on a tuplet
with a note) and the two refusal sentences of P6 ("That would cut a tuplet", "It does not fit in
the tuplet"), brought forward from c2c2 because the model's new behaviour made the old sentence
wrong. The file format does not change: tuplets were already saved (ADR-0029).

## Precisions T1–T8 (F2.22c2c2, owner's approval of 2026-12-25)

The analysis of F2.22c2c2 read MuseScore Studio's `src/engraving/editing/edittuplet.cpp` (branch
main, 2026-12-25): with `TupletSelectedDuration::SUBDIVISION` (the default) the tuplet's unit is
the selected chord's or rest's value (P5 confirmed), one tuplet is made on **each** selected
chord or rest in score order, those an earlier tuplet replaced are skipped, those whose tuplet does
not fit are left as they are (refused only when none fits: `NO_SPACE_FOR_TUPLET`), a measure rest
is left out (it has no value to use as the unit), and afterwards the first tuplet's first member is
selected and the input duration becomes its unit. A range selection gives `getSelectedChordRests`
every chord and rest of the range, so MuseScore makes a tuplet on each of them. The owner approved
T1–T8 as recommended.

- **T1 — The selected event is kept.** Out of note input the event becomes the first member with
  its ID, noteheads, marks, ties, stem choice (ADR-0067), grace notes and performance offsets, as
  MuseScore keeps the chord. `Command::OverwriteTuplet` gains `keep: Option<EventId>`: the event
  starting at `at` is spared by the overwrite and moved into the new tuplet in place of its first
  rest (an `Edit::Replace` that only changes its tuplet). Refused with the new
  `DocumentError::NotTupletStart` unless the event starts exactly at `at` in that voice, is not a
  grace chord and has the tuplet's unit as its value. A model change made in this "window" step: a
  deviation from P1's split, approved with T1.
- **T2 — Several targets, one transaction, the refused ones skipped.** Each tuplet is a command of
  one transaction (one undo step); a command that fails is atomic and the others go on; an event
  an earlier tuplet overwrote is gone and skipped. Only when no tuplet is made is the whole refused,
  with the first refusal's reason read aloud.
- **T3 — A whole-bar rest takes no tuplet** (it has no value): the model refuses it
  (`NotTupletStart`), and alone it is said as "Not possible here".
- **T4 — A range: every event of the range** (all voices on its staves, grace chords left out), in
  score order, skipping those swallowed; this **amends P5**, which said "the first event of each
  staff". `Selection::range_events` lists them, sharing the walk over a range's cells with
  `Selection::notes`.
- **T5 — Afterwards.** Out of note input the first tuplet's first member is selected and read, and
  the duration of note input becomes its unit; in note input the caret stands on the tuplet's
  first rest, selected (P4).
- **T6 — Delete on a rest of a tuplet of rests** clears the rest's own, innermost tuplet
  (`Command::ClearTuplet`), once per tuplet; whether it holds only rests is asked of the document
  **before** the Delete's edits (`holds_only_rests`), so the first Delete turns the chords into
  rests and the second takes the tuplet away (P7). Afterwards the event now covering the place is
  selected.
- **T7 — Texts.** The eight actions are named as MuseScore's catalogues name them (glossary
  `tuplet_names`), except it 'Ottina', 'Novina' and fr 'Nonolet', chosen by the owner after the
  check by hand of 2026-12-25 instead of MuseScore's longer phrases; two new refusals, "A tuplet cannot cross the barline" and "Tuplets cannot be
  nested any deeper"; no menu item (P10).
- **T8 — Cost and tests.** Benchmarks `tuplet_step` and `clear_tuplet_step` (`notation_view`);
  model tests of `keep`, `holds_only_rests` and the caret in a tuplet, the property test drawing
  kept events; window tests with real key presses (AZERTY included); screenshot
  `score-window-tuplet`; both guides.

Found and fixed in this step: `Caret::after` moved the caret by the written length of the entry,
so inside a tuplet it landed inside the next member and the second letter typed into a tuplet was
refused (`InsideEvent`). The caret now moves by the entry's length times its tuplet chain's ratio.

## Precisions U1–U10 (F2.22d1, owner's approval of 2026-12-26)

The owner split F2.22d into **F2.22d1** (moving notes to another voice, emptying bars, breaks from the
keyboard and the menu), **F2.22d2** (ottava leaving the notes where they are, respelling after a key
change, tuplets into plain values) and **F2.22d3** (bar repeats). The analysis read MuseScore
Studio's `editvoice.cpp`, `cmd.cpp`, `edit.cpp` and `shortcuts.xml` (2026-12-26) for its behaviour.
U1–U10 approved as recommended.

### Moving notes to another voice (M7)

- **U1 — What moves.** The selected notes, even one of a chord or all those of a range, to the voice
  of that number on their staff, at the same place. Notes tied together move together. Grace notes,
  articulations, slurs, the chosen stem and the performance offsets follow. New command
  `Command::MoveToVoice { notes, rank }`; the window sends one per *unit* (`voice_move_units`: a
  chord's notes, a tie chain, a tuplet) in one transaction, one undo step.
- **U2 — When the place is taken.** Rests and empty space are replaced. A chord with the same start
  **and the same value** takes the notes in. Otherwise the notes stay and the screen reader says so:
  `DocumentError::VoiceOccupied`. A difference from MuseScore, which merges chords of different
  durations and so changes a written duration silently. When some units move and others do not, the
  sentence says how many notes had no room; when none moves, the reason.
- **U3 — What stays behind:** a rest, as in MuseScore. A voice 2–4 left with only rests in the bar
  loses them.
- **U4 — A tuplet moves only when selected whole;** a part of it is refused (`OverwritesTuplet`).

### Emptying bars (completes L1; the first half of ADR-0026 X4)

- **U5 — Delete on a range** (`Command::ClearBars(range)`): voice 1 of each staff gets a whole-bar
  rest, voices 2–4 are left empty, the bars are not deleted. A tuplet reaching outside the range
  refuses the command. The range stays selected.
- **U6 — What goes with the music:** slurs and ties of the deleted notes, the dynamics in the range,
  the hairpins wholly inside. What stays: hairpins reaching outside, ottava lines, clefs, keys, tempo
  marks, repeats, breaks. A voice is counted by its home staff, so a cross-staff chord goes with
  the hand it belongs to.

### System and page breaks (ADR-0059)

- **U7 — Keys.** Enter a system break, Primary+Enter a page break, MuseScore's keys. The same key
  again removes the break, the other one changes its kind. **Enter alone is a fixed key** (ADR-0048
  AM8), so it is not an action's shortcut: the score's column of pages handles it, as it does ↑ and
  ↓ (K1), only with something selected; a held key does nothing more. The action *System break* does
  the same from the menu, has no default key, and can be given one. *Page break* has Primary+Enter.
- **U8 — Where:** **after** the last selected bar, as MuseScore; with a range of several bars, before
  the first and after the last (`Selection::break_bars`). The file keeps "before bar X" (ADR-0059
  BR2 unchanged). After the last bar of the score there is no place for a break: refused.
- **U9 — A Format menu** between View and Help holds the two breaks and the two stem actions, which
  leave the Edit menu (**amends M10**). The actions' identifiers do not change, so the users'
  shortcuts stay valid.
- **U10 — No sign on the score for now:** the screen reader says "System break added", "Page break
  added", "Break removed". A sign seen on screen and never printed is a later step (SCALETTA).

**Cost and tests.** Benchmarks `move_voice_step`, `clear_range_step`, `break_step` (`notation_view`);
model tests of the two commands, both drawn by the property test of step input with undo and redo;
window tests with real key presses; screenshots `score-window-moved` and `score-window-break`; both
guides.

## Precisions V1–V10 (F2.22d2, owner's approval of 2026-12-26)

The owner split F2.22d2 into **F2.22d2a** (the *Add* menu, ottava lines, Delete on objects, tuplets
into plain values) and **F2.22d2b** (key signatures, respelling), added **F2.22f** (dynamics,
hairpins and slurs from the window, which M2B needs and no step provided), and approved V1–V10 as
recommended (V4 = A, V8 = A). No change of the file format.

### Written in F2.22d2a

- **V1 — An Add menu** between View and Format, as in MuseScore, with the submenus *Tuplets* (the
  eight actions of P4–P5, until then reachable only by their keys: completes P10) and *Ottava lines*.
  *Key signature…* joins them in F2.22d2b.
- **V2 — Kinds.** 8va, 8vb, 15ma, 15mb. The 22s stay in the model and in files. No default keys; the
  user can assign them.
- **V3 — Where.** From the first to the last selected note (a selected rest counts), or the whole
  range of bars; one line on each staff touched (`Selection::ottava_spans`).
- **V4 — The notes stay where they are on the staff** and sound the line's octaves away (choice A):
  the line and `ShiftPitch` in one transaction, as ADR-0024 §14 planned (`add_ottava_commands`).
  This applies to **every** note under the line, in every voice drawn on the staff, not only to the
  selected ones, or an unselected voice would jump.
- **V5 — A line already there** on one of the staves: refused, said by the screen reader, nothing
  replaced.
- **V6 — Delete on an ottava line** is the exact reverse of V4: the notes stay in place on the staff
  and sound as written (`remove_ottava_commands`).
- **V7 — Delete on other drawn objects** removes slurs, dynamics, hairpins, clef changes, key changes
  and an instrument's own keys. The initial clef and key cannot be removed.
- **V8 — Tuplets into plain values** (choice A): the notes keep their written values, take more room,
  and overwrite what follows as a lengthened note does (L2): `Command::PlainValues`, *Turn into
  normal notes*. A tuplet that would be cut refuses it; a duplet that takes less room leaves rests.

**Details settled while writing**, for cases V4, V6 and V8 did not mention, confirmed by the owner on
2026-12-26:

- Tied notes have one pitch, so a line that covers a note but not one tied to it is **refused**
  (`TieLeavesOttava`). Deleting such a line, which only a file can hold, always works: the tied notes
  keep their sound.
- The **outermost** tuplet is the one turned into plain values, with everything nested in it.
- Tuplets that follow one another and are selected together are written as **one run**
  (`plain_value_runs`); one at a time, the first would be refused for cutting the second.

### For F2.22d2b

- **V9 — Key signature…**, a dialog with the 15 keys, major or minor, for all the instruments, from
  the start of the first selected bar; on bar 1 it changes the initial key.
- **V10 — Respell by the key**, a separate command of the Edit menu on the selection: it changes only
  the spelling, never the sound; never automatic (ADR-0026 X6); microtonal notes are left alone.

**Cost and tests.** Benchmarks `ottava_step` and `plain_values_step` (`notation_view`); model tests of
both, drawn by the property test of step input with undo and redo; window tests through the menus
with real key presses; screenshot `score-window-ottava`; both guides.

## Precisions Q1–Q10 (F2.22d2b, owner's approval of 2026-12-26)

V9 and V10 in detail; approved as recommended (Q6 = B, Q10 in F2.22f). No change of the file format, and
no new command of the model: `key_commands` and `respell_commands` plan existing ones for one
transaction.

### Key signature… (V9)

- **Q1 — The dialog.** *Major* / *Minor* and the list of the fifteen keys with their accidentals, *OK* and
  *Cancel*. Changing mode keeps the number of accidentals. It opens on the key in force there.
  `Ui::open_form` is new in `ui`: a question of ADR-0050 DG2 with controls between texts and buttons.
- **Q2 — Where.** From the start of the first selected bar to the next key change, even when fewer bars
  are selected (`Selection::key_bar`; a selected key change stands for its bar). Disabled without a
  selection.
- **Q3 — A change already at the start of that bar** is replaced; choosing the key in force just before
  removes it. *OK* without another choice does nothing, so a church mode read from a file is never
  turned into major by accident.
- **Q4 — Instruments.** One with a key of its own keeps it. The key is chosen at concert pitch; the
  transposing instruments' own is derived (ADR-0023 §7). The dialog says so.
- **Q5 — Notes** change neither sound nor spelling (ADR-0026 X6).

### Respell by key signature (V10)

- **Q6 — Only the notes foreign to the key** (choice B). In a key of `k` fifths the places
  `[k − 6, k + 10]` of the line of fifths hold its seven notes and both ordinary spellings of the five
  others: those stay as the user wrote them. The rest take the spelling of ADR-0023 §6. Rejected, A:
  one spelling per sound, which would turn every D♭ of C major into a C♯.
- **Q7 — Transposing instruments** are respelled as the player reads, in the written key, as ↑ and ↓.
- **Q8 — Tied notes** change together, by the key where the first one stands.
- **Q9 — The outcome** is said by the screen reader: how many notes, or that there were none to change
  (then no undo step). No default key.
- **Q10 — Changing one note's spelling by hand** (C♯ ↔ D♭, MuseScore's *Change enharmonic spelling*) is
  a part of F2.22f.

**Cost and tests.** Benchmarks `key_step` (the initial key of a whole score changed: every bar engraved
again) and `respell_step` (`notation_view`); model tests of both, drawn by the property test of step
input with undo and redo; a test of the form in `ui`; window tests through the dialog with real key
presses; screenshot `key-dialog`; both guides.

## Precisions R1–R10 (F2.22d3, owner's approval of 2026-12-26)

The one-bar repeat sign (%) from the window; approved as recommended (R1 = B, R7 = A, R8 = A). The
object, its file format and its playing are ADR-0025 §6's, unchanged. New command
`Command::RepeatBars(range)`.

- **R1 — Only the one-bar sign.** The two- and four-bar signs stand on barlines and must keep their
  bars on one system: a step of their own (F2.22g). The model and the files know them; the page does
  not draw them yet.
- **R2 — Repeat previous measure**, in the Add menu, no default key.
- **R3 — Where.** A sign in every selected bar on every selected staff; for picked notes, their own bars
  on their voice's staff, never the bars between them (`Selection::repeat_ranges`).
- **R4 — Music there goes**, as with `ClearBars`, without a question and in one undo step.
- **R5 — Neighbouring signs are one run**, whatever the order they come in, and all repeat the last
  written bar. Two runs side by side would play silence: a repeated bar holds no events to repeat.
- **R6 — Refused**, and said: the first bar; a bar of another length than its source; a repeat, a volta,
  a marker or a jump in between; notes of another staff's voice drawn there; beside a two- or
  four-bar sign.
- **R7 — Writing under a sign is refused** (choice A). Rejected, B: taking the sign away, as MuseScore
  does after a warning, since the signs after it would repeat the new bar.
- **R8 — Delete** takes the sign **and those after it in its run**, leaving whole-bar rests, and the
  screen reader counts them (choice A). Rejected, B: only that sign, the others then repeating a rest.
- **R9 — A sign is selected as its bar on its staff**, a range of one cell: it is all the bar shows, and
  the run's ID would name every sign. ← and → stop there (amends ADR-0064 KS3, which skipped every
  empty bar), as do Primary+arrows, Primary+End and Alt+↑/↓; Shift+arrows pass over it. Read "measure
  repeat, repeats measure 4, measure 5, Piano".
- **R10 — Drawing.** Centred in its bar as a whole-bar rest is; no count.

**Cost and tests.** Benchmark `repeat_bar_step` (`notation_view`); model tests, the command drawn by the
property test of step input; the engraving oracle puts and empties signs; a window test with real key
presses; screenshot `score-window-repeat`; both guides.

## Precisions W1–W8 (F2.22h, owner's approval of 2026-12-26)

Found by the owner's check of F2.22d3: a refused command did nothing, and only a screen reader heard why.
Approved as recommended (W1 = A, W4 = A).

- **W1 — What is shown.** Every refusal of L7, and the news of a command that changed nothing on the
  page (choice A): *Respell by key signature* with nothing to respell, a break put or removed where a
  system or a page ends anyway. News of an edit that shows on the page stay for the screen reader
  only. Rejected, B: refusals only.
- **W2 — Where.** At the bottom centre of the score, 24 px from its edge, wrapping when the window is
  narrow. Rejected: a status bar (a larger project, and it takes room for good) and a dialog (it stops
  whoever is writing).
- **W3 — Looks.** The tooltip's box, larger: `text` on `surface-overlay`, a `warning` border (a new
  contrast pair, ADR-0037 T4). No shadow, no animation.
- **W4 — How long** (choice A): five seconds, or until an edit is carried out or the selection or the
  caret moves. Rejected, B: until any key, too short for a fast writer; C: until closed.
- **W5 — One at a time.** A new message replaces the old one and the five seconds start again.
- **W6 — Never in the way.** No focus, no key taken; the pointer reaches what is under it. Menus and
  dialogs cover it.
- **W7 — The screen reader** hears the words once, through the score's live node as before; the box is
  no accessibility node.
- **W8 — No sound.**

**Drawn at once.** The window now runs a frame after the steps of note input: before, what they changed
after the edit's own frame (the selection, now the message) waited for the next event, usually the key's
release.

**Cost and tests.** Benchmark `refusal_step` (`notation_view`); tests of the box in `ui` (time, place,
clicks through it, no node, no allocation) and of the window with real keys; screenshot
`score-window-refusal`; both guides.

## Precisions AB1–AB10 (F2.22f, owner's approval of 2026-12-29)

The owner split F2.22f into **F2.22f1** (dynamics and hairpins) and **F2.22f2** (slurs, the spelling of
one note) and approved AB1–AB10 as recommended (AB1 = A, AB10 = A). The keys are MuseScore Studio's
(handbook, read 2026-12-29). No change of the file format and no new command of the model.

### Dynamics and hairpins (written in F2.22f1)

- **AB1 — Entering a dynamic** (choice A). *Add → Dynamics* holds the common signs (*ppp*…*fff*, *sfz*,
  *fp*) and *Dynamic…*, Primary+D: a small dialog where `mf`, `sfz` or free words ("più f") are typed
  (`DynamicMark::from_text`: the named signs whatever the case, anything else as free text without a
  playback level). Rejected, B: the menu alone, slow from the keyboard.
- **AB2 — Where.** At the start of the first selected note, or of the range, one per instrument; in note
  input, on the note just written, which is the selection.
- **AB3 — For whom.** The whole instrument. A selection on both staves of a piano gives one sign, on the
  upper staff, drawn between the two. A dynamic for one voice only is left for later.
- **AB4 — One already there** is replaced and keeps its identity; so does a selected sign.
- **AB5 — Hairpins.** `<` and `>`, matched by the character, from the first selected note to the end of
  the last one: a single note reaches the next. *cresc.* and *dim.* in words are in the menu,
  *Add → Hairpins*.
- **AB6 — Over another hairpin** of the instrument: refused, said and shown, as an ottava line.

**Details settled while writing**, confirmed by the owner on 2026-12-29 (as is the free text without a
playback level, AB1):

- The dialog opens on the text of the dynamic it would replace, selected; *OK* on a blank text changes
  nothing (Delete removes a sign).
- A **selected hairpin** takes the new shape in its place, as a selected dynamic does.
- A hairpin that reaches the barline ends at the start of the next bar (ADR-0024 §8), so that it stands
  on one line with a dynamic there.
- When the sign is there already, nothing changes and the reason is shown ("It is already there", W1).

**Cost and tests** of F2.22f1. Benchmarks `dynamic_step` and `hairpin_step` (`notation_view`); model tests,
drawn by the property test of step input with undo and redo; window tests with real keys; screenshots
`score-window-dynamics` and `dynamic-dialog`; both guides.

### Slurs and the spelling of one note (written in F2.22f2)

- **AB7 — S on a selection:** a slur from the first to the last selected note; from a single note, to the
  next; on a range of bars, one per voice.
- **AB8 — S in note input** opens a slur on the note just written; S again closes it on the last one. The
  slur is made when it closes, one undo step, with a sign beside the caret while it is open.
- **AB9 — X on a selected slur** puts it on the other side, as it flips stems.
- **AB10 — J** (choice A) goes through the spellings of the selected notes with at most two sharps or
  flats, the simplest first. The sound stays, tied notes change together.

**Details settled while writing**, confirmed by the owner on 2026-12-29:

- A selection on several instruments gives one slur for each: a slur never leaves its instrument
  (ADR-0024 §7). From a single note the slur passes over rests and grace notes.
- With no two notes to join (the last note of a voice, a rest, a range with one note) nothing changes
  and the reason is said and shown.
- In note input, S twice on the same note gives the slur up; so do leaving note input and losing its
  first note (an undo). On a rest the slur stays open and the reason is said.
- X flips selected slurs and chords in one undo step. The side is read from the curve on screen, so an
  automatic slur is flipped from what is seen. The command is now called *Flip direction*.
- J orders the names by the number of signs, then sharps before flats, and goes by the **written** name
  for transposing instruments (Q7). A microtonal note has no other name and says so.

**Cost and tests** of F2.22f2. Benchmarks `slur_step` and `spelling_step` (`notation_view`); model tests,
drawn by the property test of step input with undo and redo; window tests with real keys; screenshot
`score-window-slur`; both guides.

## Precisions AG1–AG10 (F2.22g, owner's approval of 2026-12-31)

The two- and four-bar repeat signs from the window; approved as recommended (AG2 = A, AG7 = A,
AG8 = A). The object and its file format are ADR-0025 §6's, unchanged. `Command::RepeatBars` takes the
number of bars too: `RepeatBars { range, span }`.

- **AG1 — The menu.** *Add → Measure repeats* holds *Repeat previous measure* (moved there from the Add
  menu), *Repeat previous two measures* and *Repeat previous four measures*. No default keys.
- **AG2 — Which bars** (choice A). A range whose length is a multiple of two or four gets one sign or
  more, on every selected staff. A single bar, or a note, stands for its group when the bars after it
  are empty or hold only rests; otherwise the reason is said. Three bars for a two-bar sign, or a group
  past the end of the score, are refused. Rejected, B: always taking the bars that follow, which would
  remove music nobody selected.
- **AG3 — Music there goes** without a question, in one undo step, as with R4.
- **AG4 — Neighbouring signs** of the same kind, in step, are one run and repeat the last written bars. A
  sign of another kind, or out of step, is refused, said and shown.
- **AG5 — Lengths.** Each bar must be as long as the one it repeats.
- **AG6 — Drawing.** The sign stands on the middle barline of its group, with 2 or 4 above the staff in
  the digits of the time signature. Where a clef, a key or a meter changes at that barline, the sign goes
  left of it.
- **AG7 — The bars of a sign stay on one system** (choice A): a system that would cut one costs so much
  that it is chosen only when nothing else fits (ADR-0056 R70).
- **AG8 — Forced breaks** (choice A). The window refuses a sign over a system or page break, and a break
  inside a sign, and says why. A file may still hold both: the sign is then drawn whole before the end of
  the system where it begins.
- **AG9 — Selecting.** A click on any of its bars selects the whole sign on its staff; ← and → stop at
  it once.
- **AG10 — Read** "two-measure repeat, repeats measures 4 and 5, measures 6 and 7, Piano", in the six
  languages.

**Known limit, not of this step.** A file may hold a two-bar sign whose source lies under a one-bar sign.
It plays silence and the validation does not say so (ROADMAP, open points). The window cannot write it.

**Cost and tests.** Benchmark `repeat_two_bars_step` (`notation_view`); model tests, the command drawn with
the three signs by the property test of step input and by the engraving oracle; `tests/systems.rs` for the
place of the sign and the breaks; a window test with real key presses; screenshot
`score-window-repeat-two`; both guides.

## Precisions AH1–AH14 (F2.22b, owner's approval of 2026-12-31)

The bars themselves from the window, in three steps with a pull request each; approved as recommended
(AH5 = A, AH13 = A).

**F2.22b1 — bars put in and deleted.**

- **AH1 — Commands and keys** are MuseScore's. *Add → Measures* holds *Insert one measure before* (Insert),
  *Insert measures…* (Primary+Insert: how many, and before or after the selection, at the start or at the
  end of the score) and *Add one measure at the end* (Primary+B). *Edit → Delete selected measures* is
  Primary+Delete and Primary+Backspace. Plain Delete still only empties bars (U5).
- **AH2 — New bars hold whole-bar rests** on every staff. It is a composed command, `Command::AddBars`;
  `Command::InsertBars` still puts in bars with nothing in them (ADR-0026 §6). The selection stays on what
  it named.
- **AH3 — Deleting takes the bars away on all staves**, even if one is selected, without asking and in one
  undo step; the screen and the screen reader say how many went. The bars are those that hold something
  selected, not those between them. The bar that comes to their place is selected. Deleting every bar is
  refused.
- **AH4 — Inside a bar repeat**, its source included, new bars are refused with their reason (ADR-0026 W6).

Details of the writing: the dialog takes 1 to 999 bars and stays open, saying why, on any other number;
without a selection it offers only the start and the end. In note input with nothing selected, the bar is
the caret's. After a deletion the caret goes on in the bar that came there.

**F2.22b2 — meters.**

- **AH5 — A dialog** (choice A), *Time signature…* in *Add*, Shift+M: the common meters, and a field where
  `7/8` or `3+2+2/8` can be typed.
- **AH6 — Mixed meters** (ADR-0019): the grouping is asked at once in the same dialog (for 7/8: 2+2+3,
  3+2+2, 2+3+2, 7 kept whole, or typed); *OK* waits for the choice, and a line reminds that it can be
  changed bar by bar.
- **AH7 — The music** is rewritten up to the next meter change (`Rewrite`); with *Keep the contents of the
  bars* on, it is `KeepBars`. The box is off by default. (Corrected in F2.22b2: this line said "off" for
  `KeepBars`, the opposite of what was approved.)
- **AH8 — A bar that holds only rests** goes back to one whole-bar rest in the rewritten region. A precision
  of ADR-0026 R6.
- **AH9 — The drawn time signature**: a double click opens the dialog again; a click and Delete remove it,
  except the first one.
- **AH10 — *Group beats…*** changes only how the selected bars are counted, 9/8 as 3+2+2+2 included.

Details of the writing: a new meter in the dialog empties the grouping. The same meter with another grouping
moves no barline. A rest with a fermata, in a tuplet or on another staff is kept as written (AH8). At the end of
the score, a last bar longer than the music left is filled with rests in the voices that reached the end. After
the change the selection stays; if its bars went, the bar of the change is selected. Several time signatures
deleted together go from the last to the first; asking for the first one says why it stays. A meter change over a
bar repeat has its own reason (`MeterInBarRepeat`). *Group beats…* is refused, with its reason, on bars of
different meters. A following time signature that now says the same stays on the page. *C* and cut time came
in a step of their own (F2.22b4, AI1–AI8).

**Cost and tests** of F2.22b2. Benchmark `meter_step` (`notation_view`): 72.55 M instructions (normal), 285.07 M
(heavy); model tests and one more step in the property test of step input; `tests/meters.rs` with real keys and
clicks; screenshots `meter-dialog` and `score-window-meter`; both guides.

**F2.22b3 — irregular bars and numbers.**

- **AH11 — *Measure properties…***: the actual length; normal, pickup, incomplete or longer, free; *don't
  count*; *restart from number…*.
- **AH12 — A pickup** chosen on the first bar turns *don't count* on by itself; it can be turned off.
- **AH13 — Bar numbers are drawn** (choice A), at the start of each system.
- **AH14 — A small + or −** above a bar fuller or shorter than its meter, on the screen only.

Details of the writing, confirmed by the owner on 2026-12-31: the dialog is in the *Format* menu, without a key, and is about
the first selected bar alone. The bar changes in place and what follows moves in time (`KeepBars`). The rests follow the
new length (`Command::ResizeBar`), notes are never removed. *Pickup* proposes one unit of the meter and must be shorter
than it; another length typed into a normal bar makes it incomplete or longer. A length change over a bar repeat has
its own reason (`LengthInBarRepeat`). The numbering restarts from 0 to 9999. The first system shows no number unless the
numbering restarts there; a system whose first bar is not counted shows none. The numbers are in the italic of the
score's words. The + stands for a bar longer than its meter or with too much music, the − for a shorter one; a free bar
has neither. They have the caret's colour, and the screen reader says them of one selected bar.

**A pickup grows at its start** (the owner's request after the hand test, 2026-12-31). A pickup made normal, or only
longer, keeps its music where it is against the next barline, and the missing rests come before it. Every voice moves by
the same amount, with its dynamics, hairpins and ottava lines; a clef, a key or a tempo on the barline stays. A bar with
too much music for it moves only as far as the barline.

**A bar made a pickup loses its beginning** (F2.22b5, owner's approval of 2027-01-01), so that there and back is the same.
The silence at the start goes first, then the rests at the end. All the parts move by the same amount, the silence
common to those with notes; a part that plays from the start keeps everything in place. Dynamics, hairpins and ottava
lines move with the notes, and what stood on the silence goes to the start of the pickup; what is on the barline stays.
The same holds for a pickup made shorter. Detail of the writing, confirmed by the owner the same day: when a mark would not find
a place (two dynamics at one point, a line without length, a clef, key or tempo falling on the opening barline) nothing
moves and the + shows, rather than a mark being lost.

**AH12, when the dialog is opened again** (same day). *Don't count* goes off with another kind also for a bar that was an
uncounted pickup already, unless the user touches the check box.

**A silent pickup has rests of its own length** (the owner's request, same day; a precision of SI3 and AH8): a quarter
rest in a pickup of a quarter, not a whole-bar rest, also after the bar is emptied or the meter changes. Any other bar
keeps its whole-bar rest, and so does a pickup whose length no values write.

**Precision of ADR-0026 §6** (same day). `AddBars` at the start of the score leaves one time signature, on the new
first bar.

**Precision of ADR-0018 §5.** The first bar is number 0 only if it is a **counted** pickup. With a pickup left out of the
numbering the next bar was 0 too, and AH12 could not give it 1.

**Cost and tests** of F2.22b3. No benchmark of its own: the numbers are in those of the page view, a new length costs as
`meter_step`. Model tests and one more step in the property test of step input; the engraving oracle compares numbers
and marks; `tests/meters.rs` with real keys; screenshots `bar-dialog` and `score-window-pickup`; both guides.

## Precisions AI1–AI8 (F2.22b4, owner's approval of 2027-01-01)

Common time (C) and cut time (the C with a stroke), all as recommended.

- **AI1 — The sign lives in the meter change**, beside the grouping (ADR-0018 §7).
- **AI2 — Only C = 4/4 and cut C = 2/2.** The model refuses any other pair. The cut C for 4/2 is left for later.
- **AI3 — Two more rows in the *Time signature…* dialog**, next to 4/4 and 2/2. In the field one types `C` or
  `C|`; `c`, `c|` and `¢` are accepted too.
- **AI4 — From 4/4 to C only the sign changes**: notes, rests and both kinds of grouping stay. From C to the
  cut C is a change of meter like 4/4 to 2/2.
- **AI5 — Nothing is converted by itself**: 4/4 stays in numbers, in new projects and in existing files.
- **AI6 — The screen reader says the name and the numbers**: "time signature common time, 4/4".
- **AI7 — Messages that cite the meter for its length** keep the numbers.
- **AI8 — File format version 9** (ADR-0029, precision "version 9").

Details of the writing: the rows say "4/4, common time" and "2/2, cut time", and choosing one writes `C` or `C|`
in the field. In the dialog the grouping stays in its field from 4/4 to C and is emptied by another meter, as
before. The sign can change also where a bar repeat starts or passes, where another meter is refused: the
repeated music is the same.

**Cost and tests** of F2.22b4. No benchmark of its own: a sign costs at most what `meter_step` measures. Tests of
the map, of the texts, of the sign alone over a bar repeat; two golden files; the oracle and a test of the page;
the MIDI file byte by byte the same; `tests/meters.rs` with real keys; screenshot `score-window-cut-time`; both
guides.
