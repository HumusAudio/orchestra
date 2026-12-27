# ADR-0058 — Instrument groups: brackets and sub-brackets over consecutive tracks, file version 3

- **Status:** Accepted (owner, 2026-12-08; SCALETTA F2.20a2b1: choices G1–G4 and G6 of the
  analysis approved as recommended, then this text, with the details GR5–GR8, after the code).
- **Date:** 2026-12-08
- **Refines:** ADR-0022 §2 (what the document holds: a list of groups next to the tracks),
  ADR-0026 §5 and §9 (three new commands, a new flag of the change set), ADR-0029 (format
  version 3, see its precision of the same date), ADR-0056 R52 ("different instruments keep
  separate barlines until instrument groups exist": the groups now exist in the model; F2.20a2b2
  draws them).
- **Amends:** nothing.

## Context

An orchestral score joins the staves of one family of instruments (woodwinds, brass, strings) with
a thick **bracket** at the left of every system, and its barlines run through the whole family;
inside a bracket, a thin **sub-bracket** joins a smaller set of the same instrument (Violin I and
II, the four horns). Gould's *Behind Bars* describes this layout in the chapter on full scores, and
every notation program (Dorico, Sibelius, MuseScore, LilyPond's `StaffGroup` and
`GrandStaff`) keeps it as data of the score. Until F2.20a2a2 the model had no such data: the
engraver joins the barlines of one instrument's staves only (ADR-0056 R52), and an instrument of
several staves gets its brace (R54).

The decisions G1–G4 and G6 were analysed on 2026-12-08 and approved by the owner as recommended;
F2.20a2b was split into **b1** (this ADR: the model, the commands, the file) and **b2** (the
drawing, with the choice G5 still to make).

## Decision

### GR1 — A group is a range of consecutive tracks (G1)

A group is a [`Group`]: an ID (one more kind of the document's single counter, ADR-0022 §1), a
kind, and the **first and last track** it covers, in the document's top-to-bottom order. It always
covers consecutive tracks, because a bracket can only be drawn over staves that stand together;
a group may hold one track, and it joins whole tracks (a piano inside a keyboards bracket is
grouped with both its staves). The document keeps **one list of groups, sorted by ID** (creation
order): a pure function of its groups, so that removing one and inserting it back gives the same
list, as undo needs (the rule of every list of `crate::edit`).

### GR2 — Two levels: bracket and sub-bracket (G1)

`GroupKind::Bracket { barlines_joined }` and `GroupKind::SubBracket`. The rules, kept by the
commands and checked by `Document::validate` as **rule 14**:

1. the first track does not come after the last;
2. two brackets never share a track;
3. every sub-bracket lies inside one bracket (rule 2 makes it unique), and two sub-brackets never
   share a track.

### GR3 — The barlines: a choice of the bracket (G2)

A bracket says whether its barlines run through the whole group (`barlines_joined: true`, the
default of a new bracket and the layout of an orchestral score) or stop at each instrument
(`false`, the layout of a choir, whose lyrics need the space between the staves). A sub-bracket has
no choice of its own: its barlines follow its bracket, so the two can never contradict each other.
The barlines of one instrument's staves stay joined in every case (ADR-0056 R52).

### GR4 — Only explicit groups (G3)

Nothing groups the instruments by family automatically: the model does not know an instrument's
family. Automatic groups come with the library of instruments (SCALETTA, note of F2.20a2b), as a
command that **adds these same groups**, never as a second kind of group derived at drawing time.

### GR5 — Commands, with undo

- `Command::AddGroup(GroupSpec)`: one insertion with a new ID. Its tracks are checked before the
  ID is taken, so a group naming an unknown track spends no ID.
- `Command::ChangeGroup { group, to }`: the same ID with a new kind and new tracks.
- `Command::RemoveGroup(group)`: removes the group; **a bracket takes the sub-brackets inside it
  along** (a cascade, as for the form, ADR-0026 X2), which undo brings back with it.

A command whose result breaks rule 14 is **refused**, changing nothing, never repaired by changing
other groups (as for the marks, ADR-0026 X3): a bracket shrunk so that a sub-bracket sticks out of
it is refused, not followed by a shrunk sub-bracket. The local check after a command
(`Document::check_objects`) checks every group whenever a group was inserted, removed or replaced:
a handful of groups, O(t + g log g).

The primitive edit (`Object::Group`, `ObjectRef::Group`) checks only that both tracks exist:
tracks are never removed today, so by the rule of `crate::edit` an insertion may rely on them,
and undo can always put a group back. The musical rules (order, overlaps) belong to the commands
and to `validate`, so that a transaction may pass through an intermediate state.

### GR6 — The change set: a flag for the groups

`ChangeSet::groups_changed()` reports that a group was inserted, removed or replaced: engraving
places every row again (barlines and brackets change), and nothing else is touched. A group changes
**no sound, no cell, no form**: playback ignores it.

### GR7 — When tracks come and go

*(Precision of 2026-12-27, F2.22e1: the first two points are implemented by
`Command::RemoveInstrument` and `Command::AddInstrument`, ADR-0068 IN4; no command moves tracks
yet.)* Commands that add, remove or reorder tracks keep rule 14 in the same transaction:

- **removing a track** that is a group's first or last track shrinks the group to the tracks that
  remain (the next or previous one inside it); a group left without tracks is removed, a bracket
  with the sub-brackets inside it;
- **inserting a track** inside a group's range makes it part of the group; at a group's edge it is
  outside (the user extends the group explicitly);
- **moving tracks** keeps every group consecutive or refuses the move: a move that would split a
  group must say what happens to it, decided with that command.

### GR8 — In the file: version 3 (G4)

The groups are a list of the document, `groups`, omitted when empty, one record per line:
`{"id":98,"kind":"bracket","first":20,"last":24,"barlines":"separate"}`. `kind` is `"bracket"` or
`"sub_bracket"`; `barlines` (`"joined"` or `"separate"`) is a bracket's setting, so it is always
written for a bracket and never for a sub-bracket (ADR-0029 S6), and the loader refuses either
mismatch as a schema error. Tracks are named by ID. The migration `v2 → v3` changes nothing but
the version number: a version-2 file is a version-3 file without groups (the details are in
ADR-0029's precision "Version 3").

## Alternatives rejected

- **A group field on every track** (the track says "I belong to group 7"): the same fact written
  once per track, which a bug or a hand-edited file could make contradictory (a group split by a
  track of another group). A range cannot be split.
- **A tree of nested groups** of any depth: two levels are what scores use; a tree would allow
  depths nobody draws and need rules of its own to stay a tree.
- **Groups of staves** rather than of tracks: a bracket never separates the staves of one
  instrument; joining tracks makes that impossible by construction.
- **Repairing instead of refusing** (shrink the sub-brackets when their bracket shrinks): the user
  would get a change they did not ask for; refusing is what the marks do.
- **Automatic groups by family now**: the model has no families; guessing them from names would be
  wrong in every language but the one guessed.
- **The barline choice on sub-brackets too**: it could contradict the bracket (joined inside,
  separate outside), a layout no score uses.

## Consequences

- The model has a new kind of object with its commands, undo, change-set flag and rule 14; the
  property test of the commands draws random group commands among the others (`op` 24).
- The project file moves to **version 3**: golden files `tests/golden/v3/` (`groups`,
  `everything`); the version-2 files load through `v2 → v3`; the reference scores' fingerprints
  change (the full preset now has its groups, G6: 4 in the normal score, 11 in the heavy one; the
  plain preset only by the version number).
- Engraving does not draw groups yet: F2.20a2b2 draws the brackets and the barlines through a
  group, and decides where a piano's brace stands inside a bracket (G5).
- Adding and removing tracks follow GR7 (F2.22e1, ADR-0068); moving them (later) must too.
