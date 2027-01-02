# ADR-0070 — Cut, copy and paste in the score: a fragment of music, pasted over what is there

- **Status:** Accepted (owner, 2027-01-02; SCALETTA F2C.01a: choices AN1–AN14 of the analysis
  approved as recommended, then this text with the seven details marked **(new)**, settled while
  writing it). Precision of CP2 approved on the same day (F2C.01b, AO1);
  precisions of CP11 on the same day too (F2C.01c, AP1–AP10).
- **Date:** 2027-01-02
- **Refines:** ADR-0022 §1 (pasted objects get new IDs), ADR-0026 V2, V3, V5 and W3 (writing over
  music, tie chains, free bars, bars added at the end) and R5 (what a split note keeps), ADR-0063
  (what the selection names), ADR-0066 SI2, SI3, M2, P6, U5–U6 and R4–R8 (overwriting, rests,
  voices created, tuplets, emptied bars, bar repeats), ADR-0047 TF12 (the clipboard).
- **Amends:** nothing. The project file does not change.

## Context

*Cut*, *Copy* and *Paste* exist as actions (ADR-0048) but only text fields answer them: in the score
they do nothing. The selection (ADR-0063) is either objects or a range of whole bars, and
overwriting, the rests by the beats, the tie chains and the emptying of bars are already commands.
What is missing is a piece of music outside a document, and a command that writes it into one.

### Sources checked (2027-01-02)

- **MuseScore Studio's handbook**
  ([copy and paste](https://handbook.musescore.org/basics/copy-and-paste)): what is pasted replaces
  the destination's content, from its first selected note or rest; a range copies everything in it
  except system-wide elements (tempo text, key and time signature changes, repeats); a list
  selection of several notes cannot be copied.
- **MuseScore Studio's source**, branch main (`Selection::canCopy` in
  [select.cpp](https://raw.githubusercontent.com/musescore/MuseScore/main/src/engraving/dom/select.cpp)):
  copying is refused when the range holds part of a tuplet or part of a group of repeated bars.

Dorico was not read beyond search results, so nothing here rests on it.

## Decision

### CP1 — What is copied: a passage or a range (AN1)

The **fragment** is a value made from the document and the selection, of one of two kinds:

- a **passage**: a run of events of **one voice**, each starting where the one before it ends, from
  selected notes, chords and rests. Selecting only some notes of a chord copies only those. A
  single note is a passage of one event;
- a **range**: the bars × staves of a selected range, with every voice whose home staff is among
  them.

Refused, and said: events of several voices, or with a selected gap between them; only grace
notes (a grace note goes with the note it ornaments); only other objects (a slur, a dynamic); and,
**(new)**, an overfull bar (ADR-0022 §4), whose music overlaps the next bar's in time.

Other objects selected together with a passage do not count: CP3 alone says which signs follow it.

### CP2 — Where it is pasted (AN2, AN10)

- A **passage** starts at the note-input caret or, out of note input, at the selection's cursor (the
  start of a range), in that voice. Inside a tuplet, or inside another event, it is refused.
- A **range** starts at the **start of the bar** holding that place, its first staff on the cursor's
  staff and the others on the staves below, in score order. Starting at the bar's start means that
  no other voice can have a note already sounding there. With fewer staves below than the fragment
  has, it is refused: no staff is dropped silently.
- A range's voices go by rank to the voices of the target staff (ADR-0066 M1); missing ones are
  created (M2).
- With nothing selected and no caret there is no place: refused.
- The destination takes the fragment's length once, however long the selection there is.

**Precision (F2C.01b, AO1): which end of the selection.** "The selection's cursor" above is read as the
**start** of the selection. The cursor is the last object picked and a range's moving end, so the same notes
selected from right to left would have been pasted over somewhere else. Out of note input a paste starts:

- with notes, chords or rests selected, at the **earliest** of them, in its voice; of several at the same time,
  at the one on the highest staff, then in the first voice;
- with a range, at its **first bar**, on its **highest staff**, whichever way it was drawn;
- with only other signs selected, or nothing, nowhere: refused with a message that asks for a place.

In note input nothing changes: the caret is the place. A voice chosen but not there yet (ADR-0066 M2) is created
by the paste.

### CP3 — What goes with the music (AN4, AN5)

- **With each chord:** pitches, written value, articulations, ornament, fermata, arpeggio, its grace
  notes, the forced stem (ADR-0067), performance offsets. Cross-staff placement is kept as a
  distance in staves, and falls back to the voice's home staff where that staff is not one of the
  target instrument **(new)**.
- **Ties, slurs and tuplets** wholly inside. A tie or a slur with one end outside is dropped.
- **Dynamics** inside, **hairpins and ottava lines** that start and end inside. From a passage, those
  drawn on its staff that apply to the whole instrument or to its voice.
- **Left out:** clefs, keys, meters, tempo marks, repeats, voltas, jumps, pass rules, breaks, spacing,
  bar numbering and grouping; offsets of single passes (ADR-0028 §5), which mean something only in
  the form they were made in **(new)**.

### CP4 — What is overwritten (AN3)

- A **passage** overwrites its own voice only, exactly as note input would (ADR-0066 SI2): what
  starts inside the span goes, the music after it does not move, gaps become rests.
- A **range** overwrites **every voice** of its target staves over the fragment's length, with the
  signs U6 takes away: a copied bar pasted on a bar of the same length gives the same bar. Voices
  the fragment does not have are left empty there. A gap of a voice 2–4 stays a gap.
- **Signs at the destination (new).** A sign lying wholly inside the destination gives way to a
  pasted one it conflicts with (a dynamic at the same point and scope, an overlapping hairpin or
  ottava line). One reaching **outside** stays, and the pasted sign is left out: a paste never
  changes the music around it. The interface says how many signs were left out.
- Bars are added at the end when needed (W3).

### CP5 — Another meter (AN6)

The music keeps its lengths and flows over the barlines of the destination:

- a note crossing a barline becomes a tie chain (V3): the first part keeps the markings and the
  offsets, the others are plain; the note's own tie goes on from the last part, and a slur that
  ended on it ends there (R5);
- copied tie chains are not joined again, even where no barline cuts them any more (R5);
- a whole-bar rest stays one where it fills a bar exactly; otherwise it becomes rests by the beats
  of the new bar (SI3);
- what is left of the last bar keeps its music, and any gap is filled with rests in the voices
  written;
- a passage pasted in a **free bar** lengthens it (V5). A **range** whose destination meets a free bar
  is refused **(new)**: the bar would grow and swallow all the bars of the fragment.

### CP6 — Tuplets (AN7)

Refused: copying part of a tuplet; a paste that would put a tuplet across a barline
(`TupletCrossesBarline`); one that would overwrite part of a tuplet (`OverwritesTuplet`).

### CP7 — Bar repeats (AN8)

- A range copies the signs as signs (ADR-0025 F6: a repeated bar holds no events). Copying part of a
  two- or four-bar group is refused.
- They are pasted only if every destination bar is as long as the one it comes from; otherwise, and
  where R6 and AG5 would refuse the sign, the paste is refused. A sign at the start of the fragment
  repeats whatever stands before its new place.
- Signs already in the destination go as with Delete (R8): those after them in their run become
  whole-bar rests. A passage pasted under a sign is refused (R7).

### CP8 — Pitch (AN9)

Pitches are copied at **concert pitch**, as spelled. Between transposing instruments the **sound**
stays and the written note changes, which is what the model does without any conversion.

### CP9 — Cut (AN11)

Cut is Copy, then what Delete does to the same selection (ADR-0066 L1, U5): rests are left and bars
stay. A copy that is refused, or that cannot reach the clipboard, deletes nothing (as TF12). Cut of a
passage never deletes other objects selected with it, which were not copied **(new)**.

### CP10 — Paste is one command, and one undo step (AN12)

- `Fragment` lives in `orchestra-core-model`. It names **no ID** of the document it came from:
  events, tuplets and staves are named by their place inside the fragment, so it stays valid
  whatever happens to that document, and every pasted object takes a new ID.
- `Command::Paste { at, fragment }` runs in one transaction; refused, it changes nothing. It accepts
  any `Fragment`, also one that does not come from a copy, and checks it as data from outside.
- Afterwards the pasted music is selected: the passage's events, or the range of bars it covers. In
  note input the caret moves to its end.
- **R** (F2C.01b, AN14) repeats the selection right after itself: the same fragment pasted at its
  end, without touching the clipboard.

### CP11 — The clipboard (AN13)

- The system's clipboard carries the fragment as **JSON text**, through the text-only
  `ClipboardSource` of TF12, so copying works between windows and projects. The text begins with a
  format name and its own **version number**, independent of the project file's.
- `orchestra-io` writes and reads it, strictly as the project file (ADR-0029): unknown fields, a
  malformed value or too large a text are refused before anything is built.
- **No migrations (new):** a clipboard lives for minutes, not years. A text of another version is
  refused with a message saying so.
- It holds the music only: no title, no instrument or file name.
- Text that is not a fragment pastes nothing, and the reason is said.

**Precisions (F2C.01c, AP1–AP10):**

- **AP1, one place.** The music is on the clipboard **only**: the window keeps no copy of its own, which
  could disagree. Without a system clipboard the interface's in-memory one (TF12) takes its place.
- **AP2, when Paste is enabled.** Whenever the score has a staff. Knowing whether there is music would mean
  reading the clipboard again and again, and a read can wait for another program; it is read only when the user
  pastes, and a message says why nothing is pasted.
- **AP3, the text.** One line, `{"orchestra_music":1,…`, written by `orchestra_io::music_text`: records of its
  own, where a part is named by its place (`[staff, rank, event, note]`, from 0), and the project file's spelling
  of the simple values.
- **AP4, the version.** Any other version is refused, older or newer. A sample text in the repository fails the
  tests if the format changes and its number does not.
- **AP5, the size.** At most 64 MiB, both ways.
- **AP6, text fields.** A field pastes nothing when the clipboard holds music: the application gives the
  interface the test (`Ui::set_not_words`), so `orchestra-ui` knows nothing of music.
- **AP7, the reasons**, each with its sentence: nothing there; something else; another version; unreadable or too
  large; the clipboard does not answer. And one for a copy over the limit.
- **AP8.** A Cut that the clipboard does not take deletes nothing (CP9), and says so.
- **AP9.** *Repeat selection* does not touch the clipboard (CP10).
- **AP10, cost.** Benchmarks `music_to_text` and `music_from_text` (`orchestra-io`).
- **Recorded limit.** On Linux what was copied is lost when Orchestra closes, unless a clipboard manager keeps it
  (TF12).

### CP12 — Cost and tests

- Copying is O(events and signs of the selection); pasting is O(events of the cells touched + the
  fragment) plus its edits and the bars added. Benchmarks for a passage and for a range, on the
  normal and the heavy score, against the 16 ms of ADR-0007 for a passage.
- Model tests for every rule above. Property tests: random fragments pasted at random places keep
  `validate` true, undo and redo give back the same documents, and a range pasted over itself
  leaves the same music.

## Rejected alternatives

- **The fragment as a small `Document`:** it would need bars, a meter map and instruments of its own,
  which the destination ignores, and IDs that could be mistaken for the destination's.
- **Inserting, pushing the music on,** as the default: MuseScore overwrites, and so does our note
  input. A command of its own can come later.
- **A range pasted from the cursor's beat:** the other voices may have a note sounding there, which
  would have to be cut or refused.
- **Merging the fragment with the other voices of the destination** (a range): a copied bar would not
  give the same bar.
- **Memory only, no system clipboard:** nothing could be copied between two windows.
- **A clipboard format of its own type (MIME):** `ClipboardSource` carries text only, by TF12's choice;
  the price is that a text editor shows the JSON.

## Consequences

- F2C.01 is three steps: **a** (this text, the fragment and the command in the model), **b** (menu,
  keys, R, messages in six languages, screen reader, benchmarks, guides), **c** (the system's
  clipboard).
- Later, if wanted: copying a sign alone, pasting at half or double duration, a selection filter.
