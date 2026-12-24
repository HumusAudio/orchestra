# ADR-0067 — Engraving choices in the document: stem directions, file version 6

- **Status:** Accepted (owner, 2026-12-24; SCALETTA F2.22c2b: ADR-0066 precisions M8–M10 of
  2026-12-23, then choices N1–N7 of the analysis approved as recommended; the details ST1–ST9
  written with the code).
- **Date:** 2026-12-24
- **Refines:** ADR-0056 EG11 (the engraving choices kept in the document: the third kind, after
  breaks and spacing) and V2 (the voice's stem direction, which a choice overrides), ADR-0066
  M8–M10 (where, drawing, keys), ADR-0026 (a new command and object, see its §17), ADR-0029
  (format version 6, see its precision of the same date), ADR-0059 BR8 (the `layout` section of
  the file, which gains an entry).
- **Amends:** nothing.

## Context

The engraver chooses a stem's direction by itself: up for the first voice of a staff with several
voices and down for the others (ADR-0056 V2), by the notes' distance from the middle line for a
staff with one voice, by the group's notes for a beam group, always up for grace notes. Every
notation program lets the user force the direction of a chord: MuseScore's X ("Flip direction")
and its Properties panel (Auto, Up, Down), Dorico's "Stem > Force Stem Up / Down / Remove Forced
Stem Direction", Sibelius's X ("Flip"), LilyPond's `\stemUp`, `\stemDown`, `\stemNeutral`. ADR-0056
EG11 lists it as the second user of the engraving choices layer; ADR-0066 M8–M10 fixed its outline.

## Decision

### ST1 — A map event → direction, no entry meaning automatic (M8, N1)

The document holds `stems: IdMap<EventId, StemDirection>`, `StemDirection` being `Up` or `Down`.
A chord without an entry is automatic. Only **chords** carry a choice, grace chords included (N1):
a rest has no stem, and a rest's direction would be meaningless. The choice belongs to the event,
not to its notes, so adding or removing a notehead, changing a pitch or moving the chord keeps it.
The map has no IDs of its own (keyed by the event, as the per-bar spacing of ADR-0060 SP7).
`Document::stem(event)` reads one; `Document::stems()` lists them sorted by event ID.

### ST2 — One command (M8, N2)

`Command::SetStem { events, direction: Option<StemDirection> }` gives every listed event that
direction, `None` making them automatic. Every event is checked first (unknown → `UnknownEvent`,
a rest → `Invalid(StemOnRest)`), so a refused command changes nothing; duplicates are ignored;
an event already in the asked state records no edit, and a command that changes nothing records no
undo step. X on chords drawn both ways is two commands in one transaction (N2), one undo step.

### ST3 — The choice goes with its chord, centrally (M8, N1)

A choice must never name a missing event or a rest (rule 17 of `validate`). Rather than every
deleting command (Delete, overwrite, `DeleteBars`, a meter rewrite, removing a chord's last
notehead, a grace chord removed with its main chord, …) removing the choices itself, the editor
clears them **after each command**, in the same transaction: every event removed or replaced by
the command's edits that had a choice and is now gone, or is now a rest, loses its choice
(`Editor::clear_stems_of_gone_events`). It follows the clearing of pass offsets (ADR-0028 T5): one
place, so a future deleting command cannot forget it. Its cost is nothing without choices, and
O(edits) lookups otherwise. Undo restores the choice with the event: the edit layer accepts a
stem whose event is missing when the edit is applied (undo replays the inverse edits in reverse
order, so the choice may come back before its event), and the transaction's local check, then
`validate`, refuse a document left that way.

### ST4 — Drawing (M9)

- A chord's choice overrides the voice's direction and the notes' position.
- In a **beam group** the first member with a choice decides the whole group (the beam on that
  side); the others' choices then count for nothing while they are beamed together.
- A **grace group** (the grace chords before one main chord, beamed together) takes the direction
  of its first grace chord with a choice, else up as before; a grace stem down uses the SMuFL
  anchors `stemDownNW` and `stemDownSW`, `flag8thDown` and the slash `graceNoteSlashStemDown`
  (a new glyph of the table).
- What a choice changes is drawn by the cells it touches: the edit marks the chord's cell
  `(voice, bar)` in the change set, so the engraver re-engraves that one cell (N6). The page's
  placement treats it like the other per-cell edits (no re-placement of every system).

### ST5 — What is drawn, asked from the engraver (M10)

X flips the direction **drawn**, which only the engraver knows (voices, beam groups, the notes'
position). `Engraver::drawn_stems(doc, events)` answers for chords: the direction each one is
drawn with now. It recomputes the directions of the cells the events are in, one per
`(staff, bar)` asked, on demand, instead of keeping them in every cell: X is a rare action, the
cells' memory is not (O(events of the cells asked)). Rests and unknown events are left out.

### ST6 — Keys, menu and selection (M10, N3, N4)

- **X** (action `notation.flip-stem`, Edit menu *Flip stem direction*): every selected chord gets
  the direction opposite to the drawn one, forced. A selected note counts as its chord, a range as
  all its chords, a rest as nothing (N3). In note input the selection is the chord just entered,
  so X flips it, as in MuseScore.
- ***Automatic stem direction*** (action `notation.auto-stem`, Edit menu, **no default key**):
  the selected chords' choices removed.
- Both are disabled when no chord is selected. MuseScore's "Flip direction" also flips ties,
  slurs and more; ours names the stems, since only stems flip for now.

### ST7 — What the screen reader hears (N5)

After X: "Stem up" / "Stems down" (by count), or "Stems flipped" when chords went both ways;
after the automatic direction: "Automatic stem(s)". The sentence replaces the reading of the
selection, which has not changed. The note's reading does not say its stem direction.

### ST8 — The file: version 6 (N7)

The `layout` section gains `stems`, one record per line `{"event", "stem"}`, `stem` being `"up"`
or `"down"`, sorted by event ID, omitted when empty. Loading is strict: an unknown value or field
is a schema error, a missing event, a rest or a list out of ID order a model error. The migration
`v5 → v6` changes only the version number. Details in ADR-0029's precision "version 6".

### ST9 — No playback

A stem's direction has no effect on what is played; playback ignores the choices (the change set's
cells re-engrave, the performance is not rebuilt for them).

## Alternatives rejected

- **A direction per voice** (MuseScore's voice-wide setting, LilyPond's `\voiceOne`): the voices
  already have a default (ADR-0056 V2); a per-voice choice can come later as another entry.
- **Removing the choice in each deleting command**: many places to keep in step, and the next
  deleting command could forget; the central step costs nothing without choices (ST3).
- **Keeping the drawn directions in every cell** for X: memory in every cell of every score, for a
  rare action (ST5).
- **Flipping a mixed selection to one direction** (all up or all down): MuseScore flips each, and
  so do we (N2).

## Consequences

- The engraving choices layer has its third kind; ties' and slurs' directions can follow the same
  pattern (a map by ID in `layout`, a command, a central clearing step if their objects can go).
- File version 6; golden files `tests/golden/v6/` (`stems`, `everything`); v1–v5 load through the
  chain.
- A benchmark `stem_flip` (`notation_view`): one press of X on a selected chord, about 2.2 M
  instructions on the normal reference score and 6.1 M on the heavy one (budget: 24 M per frame).
