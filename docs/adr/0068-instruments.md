# ADR-0068 — Instruments: their kind, adding and removing them, file version 7

- **Status:** Accepted (owner, 2026-12-27; SCALETTA F2.22e1: choices Z1–Z11 of the analysis
  approved as recommended, with five instruments added to the list of Z7: bass clarinet, baritone
  saxophone, euphonium, mezzo-soprano, baritone; the details in IN1–IN6 written with the code).
- **Date:** 2026-12-27
- **Refines:** ADR-0022 §2 (what a track's instrument holds), ADR-0026 (two commands and one kind
  of object, see its §19), ADR-0029 (format version 7, see its precision of the same date),
  ADR-0058 GR7 (what happens to groups when tracks come and go, now implemented), ADR-0066 SI3
  (a new bar is written with rests: so is a new instrument).
- **Precisions:** F2.22e2, the window (2026-12-27); F2.22e3, the names on the score and their dialog, file version 8
  (2026-12-29).
- **Amends:** nothing.

## Context

Until now only the builder made instruments: a new project had none and the window had no way to
add one, so milestone M2B (writing a small score by hand) could not be reached. The model also knew
only an instrument's *name*, a text of the user's: nothing said that "Vl. 1" is a violin. The place
of an instrument in the score, its family and one day its sound need to know, and guessing from a
name would be wrong in every language but the one guessed (ADR-0058, rejected alternatives).

Adding and removing were also the first operations to move tracks: the derived index of the voices
stores the position of each voice's track, and playback noticed a change of instruments only by
their number.

## Decision

### IN1 — An instrument may have a kind (Z3, Z7)

`Instrument::kind()` is an `Option<InstrumentKind>`: one of 30 kinds, in score order.

| Family | Kinds |
|---|---|
| Woodwinds | piccolo, flute, oboe, English horn, clarinet in B♭, bass clarinet, alto, tenor and baritone saxophone, bassoon |
| Brass | horn in F, trumpet in B♭, trombone, euphonium, tuba |
| Keyboards and plucked strings | piano, harpsichord, organ (three staves), harp, guitar |
| Voices | soprano, mezzo-soprano, alto, tenor, baritone, bass |
| Strings | violin, viola, cello, double bass |

A kind **describes** and never rules: it says which staves, clefs and transposition a *new*
instrument starts with (`NewInstrument::of_kind`), and afterwards those are the instrument's own
data, which nothing checks against the kind. So the table is not a second copy of anything the
document holds. `None` means unknown and is as valid as any kind: it is what every instrument of an
older file has. Unpitched percussion waits for its own staves and noteheads.

Three conventions of the table: guitar and tenor use the treble clef with an 8 below, which holds
the octave, so they do not transpose; the double bass and the piccolo have plain clefs and
transpose by an octave; the bass clarinet is written in treble clef (a major ninth above its sound),
the euphonium in bass clef at concert pitch.

### IN2 — A track goes and comes back in one edit (Z1)

A new object of the edit layer, `Object::Track { at, track }`, holds the position and the whole
track: instrument, staves, voices, music, marks. `Command::AddInstrument { instrument, at }`
inserts one; `Command::RemoveInstrument(track)` removes one. The history keeps the track itself
(moved, never copied), so undo is exact, IDs included, and costs no more memory than the music it
brings back. `Track::heap_bytes` tells the history's limit how much that is.

A track may be removed until none is left: a score without instruments is what *New* makes.

### IN3 — A new instrument starts with rests (Z2)

Every staff gets one voice with a whole-bar rest in every bar, as the bars added at the end of a
score do (ADR-0066 SI3). A free bar with nothing in it yet has no length, so no rest. The position
and the staves are checked before any ID is taken: a refused instrument spends none.

### IN4 — What names a removed track goes first (Z4)

`RemoveInstrument` first applies ADR-0058 GR7: a group that starts or ends on the track shrinks to
the tracks that remain, a group of that track alone is removed. Then the track's tolerance override
and the stem directions forced on its chords are removed, then the track. Undo runs the other way,
so everything finds its track again. The edit layer refuses (`TrackInUse`) to remove a track that a
group or a tolerance override still names, by its rule that an insertion checks only what no other
edit can take away (ADR-0026 §16).

A track added inside a group's range joins it, because a group is its first and last track; at a
group's edge it stays outside. No group is made automatically.

### IN5 — The change set says so

`ChangeSet::tracks_changed()` is true when a track was inserted or removed; the track is in
`inserted()` or `removed()`, its cells are not listed. Playback recomputes everything on that flag:
comparing the number of tracks, as it did, misses a transaction that removes one and adds
another. The engraver compares the list of staves and already starts again when it differs. The form
is reported as changed when the track has bar repeats or pass rules, because the unrolled path
reads them.

### IN6 — The place in the score (Z6)

`InstrumentKind::score_position(doc)`: after the **last** track whose kind comes no later in the
list, so a second violin goes under the first; failing that, before the first track of a known
kind; failing that, at the end. Tracks of unknown kind are never moved nor compared. The command
takes any position: the order is the interface's proposal, not a rule of the document. Reordering
by hand is a later step.

### IN7 — The file: version 7 (Z3)

A track gains `kind`, an English name such as `"violin"` or `"bass_clarinet"`, omitted when
unknown. A name the format does not have is a schema error. The migration `v6 → v7` changes only
the version number. Details in ADR-0029's precision "version 7".

### IN8 — Decided here, built in the next steps

- **F2.22e2, the window:** one dialog *Instruments…* in the *Add* menu, with the list and the
  score's instruments, applied by OK as one step of undo (Z5); *New* does not ask, and the empty
  score points to the command (Z8); no confirmation before removing, since undo brings everything
  back (Z9); names written in the interface's language when added, then the user's text, a second
  violin being numbered (Z10).
- **F2.22e3, the names on the score** (Z11): the full name before the first system, the
  abbreviation before the others, the indentation they need, renaming.

### Precisions of F2.22e2, the window (owner, 2026-12-27: AA1–AA9 approved as recommended)

- **AA1 — The dialog** is a large form: on the left the thirty kinds in score order under the names of
  the five families, on the right the score's instruments, *Add* and *Remove* under them. No search,
  no reordering by hand.
- **AA2 — Keys.** A double click or Space on the left adds, Delete on the right removes. The arrows
  pass over the families' names; Enter is always *OK*.
- **AA3 — A plan until OK.** The right list shows the final order and the final names at each change;
  the document changes only on *OK*, in one transaction (removals first). A plan that ends as it began
  makes no undo step.
- **AA4 — Numbers.** Several new instruments of one kind are numbered from 1; one alone has no number.
  Beside one the score already has, which keeps its name (an unnumbered one counts as 1), they go on
  from the highest number. Only instruments of the same kind, or of unknown kind, are compared: the
  French *Alto* is both the viola and a voice.
- **AA5 — The key** of a transposing instrument ("in B flat") stands beside its name in the list, never in
  the instrument's name. In words: the interface font has no flat sign.
- **AA6 — The empty score** shows a sentence and an *Instruments…* button over the middle of the view
  for as long as there is no instrument, also after an undo; N shows the same sentence.
- **AA7 — After OK** the first bar of the first added instrument is selected if nothing else is; note
  input on a removed instrument is left; the screen reader says how many were added and removed.
- **AA8 — Key I**, as in MuseScore; no confirmation before removing.
- **AA9 — The example `empty-piano`** of ADR-0066 J11 is removed: the program does its work now.

### Precisions of F2.22e3, the names on the score (owner, 2026-12-29: AC1–AC10 approved as recommended)

The step is split in two: **F2.22e3a**, the model, the file and the engraving; **F2.22e3b**, the
abbreviations in the six languages, the dialog that changes the names, the guides.

- **AC1 — The abbreviation is the user's text** in the document, beside the name (`abbreviation`,
  empty for none). It is not derived from the kind: a derived one would change with the interface's
  language. File **version 8** (precision of ADR-0029).
- **AC2 — Older files** have none, and nothing stands before their later systems until the user writes
  one. Nothing is guessed.
- **AC3 — One instrument** shows no name and no indentation.
- **AC4 — The indentation** is the widest name's width plus the brackets, the braces and a gap: the
  full names' for the first system, the abbreviations' for the others. Without any text a set does
  not indent, and the brackets hang in the margin as before.
- **AC5 — Long names** go on in further lines, between words, beyond a quarter of the line; one word
  wider than that is broken between two letters.
- **AC6 — The place:** aligned on the right beside the brackets and braces, centred on the height of
  the instrument's staves; a piano has one name.
- **AC7 — The key** ("in B flat") is never added: whoever wants it writes it in the name.
- **AC8 — Changing a name** (F2.22e3b): a double click on it in the score, or *Names…* in the
  Instruments dialog; one small dialog with the two texts, one step of undo
  (`Command::RenameInstrument`).
- **AC9 — The name is required**, for the lists and the screen reader; the abbreviation may be empty.
- **AC10 — Numbers** go in the abbreviation too: "Vl. 1", "Vl. 2" (F2.22e3b).

**Details settled while writing F2.22e3a**, confirmed by the owner on 2026-12-29:

1. The names are **upright**, in Source Serif 4 Regular, at the size of the score's words (2.2 staff
   spaces, about 11 points at the default staff size). The face was in the repository for the
   guides; the program now carries it too (235 KB, precision of ADR-0057).
2. That face has no ♭ ♮ ♯: in a name they are drawn with Bravura's accidentals, small.
3. The rule of the last system ("stretched only when more than half full") measures the **indented**
   line.
4. An old file with a blank name still opens and shows nothing there; only renaming refuses it.

**How it is built.** `notation-layout`'s module `names` shapes the two sets once and again only when a
name, a track or a group changes. The page view gives the breaking two widths, the first system's and
the others'; only bar 0's optimum depends on the first. A placed row draws its names in its first bar
and moves its bars right by the indentation, so everything that reads a row through its bars' `x`
(drawing, clicks, the caret) needs no change.

### Precisions of F2.22e3b, the short names (owner, 2026-12-29: AD1–AD5 approved as recommended)

There is no single standard: publishers differ. The base is MuseScore Studio's six catalogues of
instruments (`shortName`, read 2026-12-29), changed where another list or the full name we use says
better; the glossary will mark them for review by native speakers.

| Instrument | en-US | it | fr | de | es |
|---|---|---|---|---|---|
| Piccolo | Picc. | Ott. | Picc. | Picc. | Fln. |
| Flute | Fl. | Fl. | Fl. | Fl. | Fl. |
| Oboe | Ob. | Ob. | Htb. | Ob. | Ob. |
| English horn | E. Hn. | C. i. | C. A. | Eh. | C. ing. |
| Clarinet | Cl. | Cl. | Cl. | Kl. | Cl. |
| Bass clarinet | B. Cl. | Cl. b. | Cl. b. | Bkl. | Cl. b. |
| Alto saxophone | A. Sax. | Sax. c. | Sax. a. | Asax. | Sax. a. |
| Tenor saxophone | T. Sax. | Sax. t. | Sax. t. | Tsax. | Sax. t. |
| Baritone saxophone | Bar. Sax. | Sax. bar. | Sax. bar. | Barsax. | Sax. bar. |
| Bassoon | Bsn. | Fg. | Bsn. | Fg. | Fg. |
| Horn | Hn. | Cor. | Cor | Hr. | Tpa. |
| Trumpet | Tpt. | Tr. | Trp. | Trp. | Tpta. |
| Trombone | Tbn. | Trb. | Tbn. | Pos. | Tbn. |
| Euphonium | Euph. | Euf. | Euph. | Euph. | Bomb. |
| Tuba | Tba. | Tba. | Tba. | Tb. | Tba. |
| Piano | Pno. | Pf. | Pno. | Klav. | Pno. |
| Harpsichord | Hpsd. | Clav. | Clav. | Cemb. | Clav. |
| Organ | Org. | Org. | Org. | Org. | Órg. |
| Harp | Hp. | Arpa | Hpe. | Hf. | Arpa |
| Guitar | Gtr. | Chit. | Guit. | Git. | Guit. |
| Soprano | S. | S. | S. | S. | S. |
| Mezzo-soprano | Ms. | Ms. | Ms. | Ms. | Ms. |
| Alto | A. | C. | A. | A. | C. |
| Tenor | T. | T. | T. | T. | T. |
| Baritone | Bar. | Bar. | Bar. | Bar. | Bar. |
| Bass | B. | B. | B. | B. | B. |
| Violin | Vln. | Vl. | Vln. | Vl. | Vln. |
| Viola | Vla. | Vla. | Alt. | Va. | Vla. |
| Cello | Vc. | Vc. | Vlc. | Vc. | Vc. |
| Double bass | D.B. | Cb. | Cb. | Kb. | Cb. |

en-GB is en-US, but for the *cor anglais*: "C.A.".

- **AD1** — The Italian violin is "Vl.", not "Vln.".
- **AD2** — The Italian and Spanish *contralto* voice is "C.", after its name, not "A.".
- **AD3** — The French cello is "Vlc.", not "Vlle", which looks like a viola.
- **AD4** — The English double bass is "D.B.", not "Cb.".
- **AD5** — Always a full stop, but for whole words ("Arpa", "Cor").

### Precisions of F2.22e3b, the names' dialog (owner, 2026-12-29: AE1–AE8 approved as recommended)

- **AE1 — *Names…* in the Instruments dialog** changes that dialog's plan, for new instruments too; the
  document changes with its *OK*, in one undo step with the additions and removals.
- **AE2** — A double click or Space on an instrument of the score's list opens the names as well.
- **AE3 — An empty name** leaves the dialog open, says "Type a name." (a live line) and gives the focus
  back to the name. *OK* is never disabled: it could not say why.
- **AE4 — *Suggest*** writes the usual abbreviation in the interface's language, with the number the name
  ends with. Only for an instrument whose kind is known. Nothing is filled in by itself.
- **AE5** — Names written by the user are never numbered, not even on an instrument just added.
- **AE6** — Spaces at both ends are taken away; two instruments may have the same name.
- **AE7** — A single click on a name does nothing new; selecting a whole instrument is another step.
- **AE8** — One instrument alone shows no name: only *Names…* changes it.

**Details settled while writing F2.22e3b**, confirmed by the owner on 2026-12-29:

1. After a new instrument gets a name by hand, the other **new** ones of its kind are numbered again around
   it, as after a removal: of two new violins, renaming the first "Leader" makes the second "Violin".
2. The Instruments dialog counts the instruments renamed for the screen reader ("1 instrument renamed"),
   and says "Renamed: …" in its status line.
3. *Suggest* reads a number in digits only: "Violin II" gives "Vln.".

## Alternatives rejected

- **One edit per object** when an instrument is removed (every event, mark and voice): the edits
  exist already, but the history would hold one per note, and voices and staves would need removals
  of their own.
- **Guessing the kind of old instruments** from their names in the migration: wrong for every
  language not foreseen, and the user could not tell a guess from a fact.
- **Kind instead of clefs and transposition**, derived when read: a user who changes a clef, or a
  part for clarinet in A, would have no place for it.
- **A free text or a number for the kind in the file**: a text cannot be checked; a number would
  tie the file to the order of the list.
- **A new instrument without rests**: note input and the bars added at the end write rests out, and
  an empty bar would look broken beside them.
- **Asking which groups to change** on removal: GR7 already answers.

## Consequences

- File version 8 since F2.22e3a (`tests/golden/v8/`: `short_names` and `everything`).
- File version 7; golden files `tests/golden/v7/` (`instrument_kinds`, with every kind, and
  `everything`); versions 1–6 load through the chain. The reference scores' fingerprints change by
  the version number alone.
- Adding or removing an instrument engraves the whole score again: to be measured in F2.23.
- A wider abbreviation breaks the whole score into lines again: 4.4 M / 123 M instructions on the
  normal / heavy plain score (benchmark `renaming`), once per renaming.
- Automatic groups by family (ADR-0058) and the sounds of phase 3 have what they need to know.
- Benchmarks `add_instrument` (0.47 M / 1.66 M instructions on the normal / heavy plain score) and
  `remove_instrument` (0.34 M / 3.57 M).
