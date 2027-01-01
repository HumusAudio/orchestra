// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 1 — Introduction (en-US). Italian counterpart: docs/guide/it/chapters/01-introduction.typ

#import "/docs/guide/template.typ": music, note, screenshot, smufl, tip

= Introduction

Orchestra is a single program for _writing_, _producing_ and _setting music to picture_. It
combines a music notation editor, a digital audio workstation (DAW) and a simple video editor —
and, unlike a collection of separate tools, it keeps *one* project: the score you write and the
tracks you produce are the same music.

== One project, several views

When you write a #music(smufl.text-quarter-note) quarter note on a staff, the very same note appears in
the DAW view, where you can play it, move it slightly to give it a human feel, or change how hard
it is played. Nothing is copied and nothing has to be synchronized: the notation view and the DAW
view are two ways of looking at the same notes.

- The *notation view* shows the music as it is written: staves, measures, articulations,
  dynamics, repeats.
- The *DAW view* shows the music as it is played: repeats are unfolded, so a passage played twice
  appears twice on the timeline — and each occurrence stays linked to the measure it comes from.
- *Video* is just another kind of track on the same timeline, so music and picture can never drift
  apart.

In this preview the notation view shows the score on its pages (see *The score* below); writing
in it and the DAW view come with the next steps of development, and this chapter will then show
the two views side by side.

== The main window

When Orchestra starts, its window has the menus along the top and, under them, the area where the
score is shown. A new project has no instruments yet, so its score is a single blank page with a
short note in the middle that says how to add one (see _Instruments_ below).

#screenshot(
  "/dist/screenshots/main-window.png",
  [The main window: the menus at the top, the score's area under them.],
  width: 85%,
)

== The score

The score is shown as it will be printed: on pages, one below the other, each with its margins,
the music laid out in systems that fill the width of the page. The pages are A4 for now; the
choice of paper size and staff size comes later.

- *Scroll* with the mouse wheel or the touchpad (hold Shift to scroll sideways), with the scroll
  bars, or with the keyboard: click the score (or reach it with Tab), then use the up and down
  arrow keys, Page Up and Page Down, Home and End. The left and right arrow keys move the
  selection (see *Selecting*).
- *Zoom* with *View → Zoom in* and *Zoom out*, or *Ctrl+=* (also Ctrl++) and *Ctrl+-* (⌘ on macOS);
  hold the keys to keep zooming. Holding Ctrl (⌘) while turning the wheel zooms around the pointer:
  the music under it stays where it is. The zoom goes from 25 % to 400 %.
- *View → Actual size* (*Ctrl+0*, ⌘0 on macOS) goes back to 100 %, where a page is as large on
  screen as on paper (as your system measures the screen).

Every project opens at 100 %, at the top of the first page.

#screenshot(
  "/dist/screenshots/score-window.png",
  [A score at 75 %: the first page, with its systems for violin, cello and piano.],
)

A screen reader announces the score as a document named *Score*, with its number of pages and
what is selected. Reading each selected note or rest aloud comes in a later version.

#note("Note")[
  Small timing changes made in the DAW view — the kind that make a performance sound human —
  do not alter the score. Only a move larger than a configurable tolerance changes where the note
  is written. You decide how strict that tolerance is.
]

== Selecting

Click a note to select it: it turns blue. What a click selects is what is under the pointer:

- a *notehead* selects that note; a *stem*, a *rest*, a *flag* or a mark such as a staccato dot
  selects the whole chord or the rest;
- a *slur*, a *dynamic*, a *hairpin*, an *octave line* or a *clef change* selects that object;
- the *empty part of a bar* (or its barline) selects that bar on that staff.

Hold *Ctrl* (⌘ on macOS) and click to add an object to what is selected, or to take it away. Hold
*Shift* and click another bar to select every bar from the first to that one, on every staff in
between: a range, shown on a pale blue background. To select nothing, click the paper away from
the music, or press *Escape*.

#screenshot(
  "/dist/screenshots/score-window-selection.png",
  [The chords of a bar selected with a click on the first and Ctrl+clicks on the others: their
    notes, stems, beams and marks turn blue.],
)

#screenshot(
  "/dist/screenshots/score-window-range.png",
  [A range: two bars on every staff, selected with a click on a bar and a Shift+click on another.],
)

The selection's colours come from the score's paper, so they read well on a light and on a dark
page alike. A screen reader says what is selected after the number of pages: for example
_3 pages, 2 items selected_, or _3 pages, 4 measures selected on 2 staves_. Selecting changes
nothing in the project: it is not saved and not undone.

=== Selecting with the keyboard

Click the score, or press Tab until it is reached: when you arrive with Tab, a ring inside the view
shows that the keys now go to the score (after a click the blue of the selection is enough, and no
ring is drawn). Then:

- *←* and *→* select the previous or the next note or rest of the same staff, across bars. With
  nothing selected, they start from the first one you can see.
- *Shift+←* and *Shift+→* add the next note or rest to what is selected; going back the other way
  takes them away again, as when you select text.
- *Shift+↑* and *Shift+↓* turn the selection into a range and stretch it to the staff above or
  below.
- *Ctrl+←* and *Ctrl+→* (⌘ on macOS) go to the first note of the previous or the next bar;
  *Ctrl+Shift+←* and *Ctrl+Shift+→* stretch a range by one bar.
- *Alt+↑* and *Alt+↓* (⌥ on macOS) go up and down through the notes of a chord, then on to the
  staff above or below.
- *Ctrl+Home* and *Ctrl+End* (⌘) go to the first or the last note of the staff.
- *Escape* selects nothing.

The view scrolls by itself so that what you selected stays in sight. ↑ and ↓ alone scroll the
score, unless notes are selected: then they move them (see _Chords and pitch_ below). The shortcuts with Ctrl or Alt are commands: you can change them in *Preferences → Keyboard*,
where they are listed with the others; the plain arrows and Shift+arrows cannot be changed.

=== Hearing the selection

With a screen reader running, Orchestra says what you have just selected each time the selection
changes, with a click or with the keys above, without moving you anywhere: it waits for the screen
reader to finish what it is saying. For a note you hear its name, its value, what applies to it,
then where it is:

- _F sharp 4, dotted eighth note, tied, voice 1, measure 1, beat 2, Piano, staff 1_
- _chord of 3 notes, C4, E4, G4, quarter note, measure 5, beat 1, Violin I_
- _quarter rest, measure 2, beat 3 and 1/2, Flute_

The pitch is the one written on the page: a clarinet in B♭ is read in its own key, as you see it,
unless the score is shown at concert pitch. The octave is counted from middle C, which is C4. The
voice is said only on a staff with more than one voice; the beat counts the beats of the time
signature (two in 6/8), with the part of a beat when the note starts between two. Going through
the notes of a chord with Alt+↑ and Alt+↓ adds where the note is in the chord (_note 2 of 3_).
With several things selected you hear how many, then the last one you added; with a range, its
bars and its staves (_4 measures selected on 2 staves, from measure 3 to 6, from Violin I to
Viola_). Pressing Tab to come back to the score says the selection again. The words are those of
the language you chose for Orchestra: in British English _crotchet_ and _bar_, in German _Fis_
and _Takt_.

The other things you can click in the score are read the same way: what they are, where they are
and what they belong to.

- _alto clef, measure 2, beat 3, Piano, staff 2_
- _key signature, D major, 2 sharps, measure 17, beat 1_
- _dynamic mezzo forte, measure 4, beat 1, Flute_: dynamics are said as words, not as letters.
- _crescendo hairpin, from measure 4, beat 1, to measure 6, beat 3, Flute_; a slur or an ottava
  line likewise, from where it starts to where it ends.
- _bracket, from Violin I to Cello_ for the bracket of a group of instruments.
- _double barline, end of measure 8_ for a barline.

A key change of the whole score is read at concert pitch, as it is stored. Tempo marks, voltas,
repeat signs and jumps cannot be clicked yet; when they can, they will be read too.

== Instruments

A new score is empty: first choose who plays it. Press the *Instruments…* button in the middle of the
page, or the *I* key, or choose *Add → Instruments…*.

#screenshot(
  "/dist/screenshots/empty-score.png",
  [A new project: the page is blank until the score has an instrument.],
)

The window has two lists. On the left are the instruments you can add, by family; next to a
transposing instrument you see its key, for example _in B flat_. On the right are the instruments of your
score, in the order they will have on the page.

- To add one, select it on the left and press *Add*, or double-click it, or press the space bar. Do it
  twice for two violins: they become _Violin 1_ and _Violin 2_.
- To take one away, select it on the right and press *Remove*, or the *Delete* key.
- To change the names of one, select it on the right and press *Names…*, or double-click it, or press the
  space bar: see _Names_ below.
- *OK* (or *Enter*) changes the score; *Cancel* (or *Escape*) leaves it as it was.

#screenshot(
  "/dist/screenshots/instruments-dialog.png",
  [The Instruments window after adding a piano and two violins.],
)

Each new instrument goes to its usual place: woodwinds at the top, then brass, keyboards and plucked
strings, voices, and strings at the bottom. It gets its clefs and a rest in every bar, ready to be
written on. If nothing was selected, its first bar is selected: press *N* and write.

Taking an instrument away also takes its music away. Orchestra does not ask first, because *Edit →
Undo* brings everything back, and one *Undo* undoes all you did in the window. You cannot move an
instrument up or down by hand yet.

=== Names

With two instruments or more, their names stand left of the first system, and the music moves right to
make room. A piano has one name, half way between its two staves; a very long name goes on in further
lines. Before the other systems stands the abbreviation, if the instrument has one: see _Vln._, _Vc._
and _Pno._ in the example score at the beginning of this chapter. An instrument alone shows no name.

A new instrument gets both names from Orchestra, in the language it has at that moment: _Violin 1_ and
_Vln. 1_, for example. An instrument already in the score keeps its own: a second violin beside
_Violin_ is called _Violin 2_.

To change them, *double-click the name* in the score, or use *Names…* in the Instruments window. Write what
you like, then press *OK* or *Enter*:

- the *name* cannot be empty: if it is, the window stays open and asks for one;
- the *abbreviation* may be empty, and then nothing stands before the other systems;
- *Suggest* writes the usual abbreviation of that instrument, with the number its name ends with. It is
  handy for projects made before Orchestra had abbreviations.

#screenshot(
  "/dist/screenshots/names-dialog.png",
  [The names of the second of two violins, opened from the Instruments window.],
)

From the score, the change is one step for *Undo*. From the Instruments window it becomes real, with all
the rest, when you press *OK* there. Orchestra never puts a number on a name you wrote yourself.

== Writing notes

Orchestra writes notes from the keyboard, one after the other, as most notation programs do. Click
the note or the bar where you want to start (or nothing, to start at the first bar you can see),
then press *N*: you are now in _note input_. A blue line appears across the staff, just before the
note or rest that the next note will replace, and above it the current duration, drawn small. Then:

- *1* to *9* choose the duration: *4* an eighth note, *5* a quarter note, *6* a half note, *7* a
  whole note; *3*, *2*, *1* the shorter ones (sixteenth, thirty-second, sixty-fourth) and *8*, *9*
  the longer ones (double whole note, longa). You start with a quarter note.
- *.* (the full stop) adds a dot to the duration, or takes it away; choosing another duration takes
  it away too.
- *A* to *G* write that note. Orchestra picks the octave closest to the note before (on a new staff,
  closest to the middle of the staff), and the sharps or flats of the key signature. On a
  transposing instrument you type the notes as written on its staff.
- *0* writes a rest.
- *←* and *→* move the blue line from one note or rest to the next, without writing anything.
- *Escape*, or *N* again, ends note input. What you selected stays selected; press Escape once more
  to select nothing.

Each note replaces what was there, and the rest of the bar is filled with rests grouped by the
beats of the time signature, as an engraver would write them: in 4/4 a quarter note on beat 1 is
followed by a quarter rest and a half rest. A note longer than what is left of the bar goes on into
the next bar, tied; at the end of the score new bars are added. The note you just wrote is selected,
so a screen reader says it, and the line moves on after it.

#screenshot(
  "/dist/screenshots/score-window-note-input.png",
  [Note input: three eighth notes typed with 4, D, E, F. The last one is selected, and the blue
    line stands where the next note will go, with an eighth note above it.],
)

*Ctrl+Z* (⌘Z on macOS) undoes the last note, one at a time, and *Ctrl+Shift+Z* (and Ctrl+Y on
Windows) writes it again; *Edit → Undo* and *Edit → Redo* do the same. The letters and 0 do
nothing outside note input, so a key pressed by mistake never writes a note. With a screen reader running
you hear _Note input, quarter note_ when it starts, the duration each time you change it, each note
you write, and _Note input off_ at the end. Every key can be changed in *Preferences → Keyboard*,
where these commands are listed with the others.

=== Chords and pitch

To make a chord, write its lowest note, then add the others above it while you are still in note
input:

- *Shift+A* to *Shift+G* add that note above the chord you just wrote, the nearest one above its
  highest note: after a C, Shift+E adds the E above it.
- *Alt+2* to *Alt+9* (⌥2 to ⌥9 on macOS) add an interval above the chord's highest note: *Alt+3* a
  third, *Alt+5* a fifth, *Alt+8* an octave, up to *Alt+9*, a ninth. The interval follows the key
  signature: in C major a third above E is G.

The note you add is selected, so the next one goes above it, and the blue line stays where it was:
the next letter writes a new chord after this one.

#screenshot(
  "/dist/screenshots/score-window-chord.png",
  [A chord built with 5, C, Shift+E and Alt+3: C, E and the G above them. The G, added last, is
    selected.],
)

*↑* and *↓* move the selected notes a semitone up or down, and *Ctrl+↑* and *Ctrl+↓* (⌘↑ and ⌘↓ on
macOS) an octave. They work in and out of note input, on a note, a whole chord or the bars you
selected (every note in them). Going up Orchestra writes sharps, going down flats, unless the key
signature already has the note. With nothing selected, or only rests, *↑* and *↓* scroll the score
as before. With a screen reader you hear the new pitch each time.

=== Editing what you wrote

What you wrote can be changed afterwards, in or out of note input:

- *Delete* (the delete key; on macOS also Backspace), or *Edit → Delete*, turns the selected notes
  and chords into rests of the same length. A single note selected in a chord leaves the chord and
  the other notes stay. With a range of bars selected it empties them: the notes and rests go,
  with the dynamics and the hairpins that lie wholly inside, and a whole-bar rest stays. The bars
  themselves are not removed, and clefs, key signatures, tempos, ottava lines and repeats stay too.
  It also takes away a slur, a dynamic, a hairpin, an ottava line, or a change of clef or key
  that you have clicked; the clef and key at the start of the score stay.
- *1* to *9* and *.* also work outside note input when notes or rests are selected: they give
  them that duration, or add or remove the dot. A shorter note leaves rests after it; a longer one
  writes over what follows, across the barline with a tie if needed.
- *Toggle double duration dot* adds two dots or takes them away. It has no key at first: give it
  one in *Preferences → Keyboard* if you use it often.
- *+* ties notes. In note input it writes the chord you just wrote again, with the current
  duration, tied to it. Outside, it ties the selected notes to the same notes right after them;
  pressed again, it removes the tie.

#screenshot(
  "/dist/screenshots/score-window-tie.png",
  [A tie written in note input: G with 5 and G, then + writes a second G tied to the first.],
)

After *Ctrl+Z* or *Ctrl+Shift+Z* what came back or went again is selected, and in note input
undo brings the blue line back to where the undone notes began, so you can write them again. The
mark of unsaved changes in the title goes away when you undo back to the state you last saved.
When something cannot be done (writing over part of a tuplet, or a tie with no note of the same
pitch after it), nothing changes and a message says why (see _When a command cannot be carried out_).

Inside a tuplet, such as a triplet, you write as anywhere else: put the blue line on one of its
notes or rests and type. The note is written in the tuplet's time, so an eighth note in a triplet
of eighths takes one of its three places, and what is left is filled with rests of the tuplet. A
note that would end after the tuplet is not written ("It does not fit in the tuplet"). A long note
written from before a tuplet replaces the whole tuplet when it covers all of it; if it would cover
only part of it, nothing changes ("That would cut a tuplet").

=== Writing in several voices

A staff can hold up to four independent lines, the *voices*: a melody with stems up and an
accompaniment with stems down under it, on the same staff. In note input, *Ctrl+Alt+1* to
*Ctrl+Alt+4* (⌘⌥1 to ⌘⌥4 on macOS) choose the voice you write in; a screen reader says "Voice 2".
The blue line stays where it is in the music, so you can go back over a bar you just wrote and add
a second line to it.

If the staff does not have that voice yet, the first note you type creates it: the beats before
the note and the rest of the bar are filled with rests of the new voice, and its stems turn down
while those of the first voice turn up. A small number after the duration on the blue line tells
you which voice you are writing in; for the first voice there is none. One *Ctrl+Z* takes back the
note and the voice together. *Ctrl+Alt+1* brings you back to the first voice at the same place.

#screenshot(
  "/dist/screenshots/score-window-voices.png",
  [A second voice: after a click on the first chord, 6 (half notes), Ctrl+Alt+2, then B and G. The
    two new notes have their stems down, under the eighth notes of the first voice; the small 2 on
    the blue line says the next note goes into voice 2 too.],
)

*Delete* on a rest of voice 2, 3 or 4 removes it and leaves the space empty, so a second voice can
stop before the end of the bar. A rest of the first voice stays: it keeps the bar complete.

=== Moving notes to another voice

Notes you have already written can move. Out of note input select them and press *Ctrl+Alt+1* to
*Ctrl+Alt+4* (⌘⌥1 to ⌘⌥4 on macOS): they go to that voice, at the same place and on the same
staff, and a screen reader says "Moved to voice 2". Articulations, slurs and grace notes follow
them; a rest stays in their place. You can move a single note of a chord, or all the notes of a
range of bars. Notes joined by a tie move together.

The notes take the place of the other voice's rests, and join a chord that starts at the same place
with the same duration. If other music is there they stay where they are ("Another note is in the
way in that voice"); when some fit and others do not, the first move and the screen reader says how
many had no room. A tuplet moves only when all of it is selected. Everything is a single *Ctrl+Z*
away.

#screenshot(
  "/dist/screenshots/score-window-moved.png",
  [A chord moved to voice 2: after a click on the first chord of the second bar, Ctrl+Alt+2. The
    first voice has a rest in its place.],
)

=== Flipping stems

Orchestra chooses the direction of each stem by itself: by the position of the notes on the staff,
by the voice when a staff has two, by the whole group when notes are beamed. When you want it the
other way, select the notes or chords and press *X* (*Format → Flip direction*): every selected
chord gets the opposite of the direction it had, and keeps it. In note input *X* flips the chord
you have just written. A screen reader says "Stem up", "Stems down", or "Stems flipped" when some
went up and others down.

In a group of beamed notes the first chord whose direction you chose decides for the whole group,
beam included; grace notes work the same way. A chord keeps its direction when you change its
pitch or move it, and loses it when you delete it. *Format → Automatic stem direction* gives the
selected chords back to Orchestra's choice. It has no key at first: give it one in
*Preferences → Keyboard* if you use it often. Both are a single *Ctrl+Z* away.

#screenshot(
  "/dist/screenshots/score-window-stems.png",
  [A stem flipped: after a click on the first chord of the second bar, X. The chord was the first
    of its group, so the whole group turned, beam on top; the staccato dots and the slur moved to
    the other side.],
)

=== System and page breaks

Orchestra decides by itself where the music goes to a new line. To decide it yourself, select a
note or a bar and press *Enter* (*Format → System break*): the music after that bar starts on a new
system. *Ctrl+Enter* (⌘Enter on macOS, *Format → Page break*) makes it start on a new page. With
several bars selected the break goes before the first and after the last, so they get a system or a
page of their own.

The same key pressed again removes the break; the other one changes its kind. For now no sign on
the score shows where a break is: a screen reader says when you add one and when you remove it, and
where a system ended already, so that nothing moves, a message at the bottom of the score says it.

#screenshot(
  "/dist/screenshots/score-window-break.png",
  [A system break: after a click on the first chord of the second bar, Enter. The third bar starts
    a new system.],
)

=== Tuplets

A tuplet fits a number of notes in the time of another: three in the time of two for a triplet.
Press *Ctrl* (⌘ on macOS) with a digit from 2 to 9: *Ctrl+2* a duplet (two in the time of three),
*Ctrl+3* a triplet, *Ctrl+4* a quadruplet (four in the time of three), *Ctrl+5*, *Ctrl+6* and
*Ctrl+7* five, six and seven in the time of four (quintuplet, sextuplet, septuplet), *Ctrl+8* an
octuplet (eight in the time of six), *Ctrl+9* a nonuplet (nine in the time of eight), as in
MuseScore. The digits work by their place on the keyboard, so on a
French keyboard you do not need Shift.

- *In note input* the tuplet is written where the blue line is, made of rests of the duration you
  have chosen: with the quarter note, *Ctrl+3* writes three quarter-note rests in the time of a
  half note. The blue line stays on its first rest, so the letters you type next fill it one after
  the other. Inside a tuplet the keys make a tuplet within it.
- *Out of note input* every selected note, chord or rest becomes the first note of a tuplet of its
  own value: a selected quarter note with *Ctrl+3* becomes the first of three quarter notes in the
  time of two, and keeps its articulations, its ties and its stem. With a range of bars selected,
  every note and rest in it gets one; those swallowed by the tuplet before them are skipped.
  Afterwards the first note is selected and the duration of note input becomes the tuplet's.

A tuplet cannot cross a barline ("A tuplet cannot cross the barline"), and tuplets nest four deep
at most ("Tuplets cannot be nested any deeper"); a whole-bar rest takes no tuplet. When some of
several selected notes cannot have one, the others still get theirs, all in a single *Ctrl+Z*.

To take a tuplet away, delete its notes: the first *Delete* turns them into rests, a second
*Delete* on one of its rests replaces the whole tuplet with ordinary rests. To keep the notes
instead, choose *Add → Tuplets → Turn into normal notes*: three triplet eighths become three ordinary
eighths. They take more room than before and write over what follows, as a longer note does;
tuplets that follow one another and are selected together are all kept, one after the other.

The tuplets are also in the *Add → Tuplets* menu, and you can change their keys in *Preferences →
Keyboard*.

#screenshot(
  "/dist/screenshots/score-window-tuplet.png",
  [A triplet: after a click on the first chord of the second bar, N, 5 (quarter notes), Ctrl+3,
    then C, D and E. The bracket with its 3 shows three quarter notes in the time of two; the blue
    line waits after the triplet.],
)

=== Dynamics and hairpins

To write a dynamic, select a note, or some bars, and press *Ctrl+D* (⌘D on macOS). Type the sign, such as
_mf_ or _sfz_, and press *Enter*. You can also type words, such as _più f_ or _dolce_: they are written
as they are. The most common signs are also in *Add → Dynamics*. In note input the dynamic goes on the
note you have just written, and you go on writing.

The dynamic stands under the first selected note and applies to the whole instrument: for a piano, select
notes on both staves and it goes between them. If a dynamic is already there, the new one takes its place;
so it does if you click a dynamic and choose another.

For a hairpin select the notes from the first to the last and press *<* for a crescendo or *>* for a
diminuendo. It reaches the note after the last one; with a single note selected, the next note. *Add →
Hairpins* also has _cresc._ and _dim._ written as words, with dashes. Over another hairpin nothing changes
("There is already a hairpin here"). If you click a hairpin, the same keys change it.

To take a dynamic or a hairpin away, click it and press *Delete*.

#screenshot(
  "/dist/screenshots/score-window-dynamics.png",
  [A dynamic and a hairpin: after a click on the first chord of the second bar, Shift+→ three times,
    *Add → Dynamics → p*, then <.],
)

#screenshot(
  "/dist/screenshots/dynamic-dialog.png",
  [The Dynamic dialog, opened with Ctrl+D on a note that has an _mf_: what you type replaces it.],
)

=== Slurs

To slur a phrase, select its notes, from the first to the last, and press *S* (*Add → Slur*). With a single
note selected the slur goes to the next one. If you select bars, every voice that has at least two notes there
gets its own slur, from its first to its last note. With notes of several instruments selected, each
instrument gets one.

While you write, press *S* after the first note of the phrase: a small curve beside the blue line says that a
slur is open. Write the other notes, then press *S* again after the last one. If you press it twice on the same
note, or leave note input, the slur is given up.

To move a slur to the other side of the notes, click it and press *X*. To take it away press *Delete*.

If there is no other note to reach, you read "There is no note to end the slur on".

#screenshot(
  "/dist/screenshots/score-window-slur.png",
  [A slur while it is open: after a click on the first chord of the second bar, N, 5 (quarter notes), C, S,
    D, E. The curve above the blue line waits for the second S.],
)

=== Ottava lines

An ottava line saves ledger lines: the notes under an 8va are written an octave lower than they
sound. Select the notes, from the first to the last, or some bars, and choose *8va alta*, *8va
bassa*, *15ma alta* or *15ma bassa* in *Add → Ottava lines*. The notes stay where they are on the
staff, and sound one octave higher or lower (two for the 15ma). The line covers every voice of the
staff; if the selection spans several staves, each gets its own.

There is room for one line at a time: over another one nothing changes ("There is already an ottava
line here"). A note tied to one outside the line stops it too ("A tied note would reach outside the
ottava line"): select the whole tied note.

To take a line away, click it and press *Delete*. The notes stay where they are on the staff again,
so they sound as they are written.

These commands have no key at first: you can give them one in *Preferences → Keyboard*.

#screenshot(
  "/dist/screenshots/score-window-ottava.png",
  [An ottava line: after a click on the first chord of the second bar, Shift+→ five times, then
    *Add → Ottava lines → 8va alta*. The selected notes have not moved, and sound an octave higher.],
)

=== Key signatures

To change key, select a note or a bar and choose *Add → Key signature…*. Choose *Major* or *Minor*,
then one of the fifteen keys: each row says how many sharps or flats it has. Press *Enter*, or *OK*.
The key holds from the start of the first selected bar to the next key change, for all the
instruments; on the first bar it is the key of the score. If you choose the key that was there just
before, the change goes, because it would say nothing.

Transposing instruments, such as a clarinet, show their own key signature: in the list choose the
key as it sounds. An instrument that has a key signature of its own keeps it. To take a key change
away you can also click it and press *Delete*.

#screenshot(
  "/dist/screenshots/key-dialog.png",
  [The Key signature dialog: after a click on a note of the second bar, *Add → Key signature…*, then
    ↓ to go from G major to D major.],
)

The notes keep their sound and their name, and get the accidentals they need. If some now look odd,
select them and choose *Edit → Respell by key signature*: the notes foreign to the key are written
with its names. In C major an E♯ becomes an F and an F double sharp a G; coming from D♭ major to D
major, G♭ becomes F♯. The usual accidentals stay as you wrote them: in C major both C♯ and D♭ are
fine. The sound never changes, and tied notes change together. With a screen reader you hear how many
notes were respelled.

These two commands have no key at first either.

=== Time signatures

To change the time signature, select a note or a measure and press *Shift+M*, or choose *Add → Time
signature…*. Choose one of the common ones on the left, or type any other: `7/8`, `15/16`, or a sum such as
`3+2+2/8`. Press *Enter*, or *OK*. It holds from the start of the first selected measure to the next time
signature.

The music in between keeps its order and its lengths, and the barlines move: from 4/4 to 3/4 the fourth beat of
each measure goes into the next one. Notes that cross a new barline are split and tied. Measures with nothing but
rests stay empty, with one whole-measure rest each. To change the time signature and leave every note in its
measure, turn on *Keep the contents of the measures*: some may then hold too much or too little, and you decide
what to do with them.

#screenshot(
  "/dist/screenshots/score-window-meter.png",
  [From 4/4 to 3/4 at the second measure: the notes go on into the new measures.],
)

*C and cut C* are in the list too, next to 4/4 and 2/2; in the field, type `C` or `C|`. C means 4/4 and the
cut C means 2/2. Going from 4/4 to C changes only the sign: the music stays as it is. Orchestra never turns
4/4 into C by itself.

#screenshot(
  "/dist/screenshots/score-window-cut-time.png",
  [Cut time from the second measure.],
)

*5/8, 7/8, 11/8 and the like* can be counted in more than one way, so Orchestra asks: 7/8 may be 2+2+3, 3+2+2
or 2+3+2, or seven without groups. Choose a row or type the groups; until then *OK* stays off and a line says
what is missing.

#screenshot(
  "/dist/screenshots/meter-dialog.png",
  [The Time signature dialog with 7/8: the beats are still to be grouped.],
)

You can change the grouping of some measures only: select them and choose *Add → Group beats…*. It works in
every time signature, for example 9/8 counted 3+2+2+2. The beams follow the new beats; the time signature on the
score does not change. The first row goes back to the beats of the time signature.

A *double click* on a time signature opens the dialog again. To take one away, click it and press *Delete*: the
time signature before it goes on. The first one of the score cannot be deleted, only changed. And the time
signature cannot change over a measure repeat: take the sign away first.

=== Pickups and other irregular measures

A measure can be shorter or longer than its time signature. Select it, or something in it, and choose *Format →
Measure properties…*:

- *Pickup measure*: the few beats before the first full measure. Orchestra proposes one beat; type another length
  if you need it, such as `3/8`. On the first measure of the score it also turns on *Exclude from the measure
  count*, so that the first full measure is number 1; you can turn it off. If you then choose another
  kind, it turns off by itself.
- *Incomplete or longer*: for example the short measure before a repeat sign. To make one, you can also just type
  another length.
- *Free, without a time signature*: a cadenza.

#screenshot(
  "/dist/screenshots/bar-dialog.png",
  [*Format → Measure properties…* on the first measure, with *Pickup measure* chosen.],
)

Rests follow the new length: they are added to a longer measure, and those that no longer fit go away. Your notes
always stay. A pickup made longer, or normal again, gets its rests at the start: the notes keep their place before the
next measure. The other way round, a measure made a pickup first loses the rests that all the parts begin with, then
those at the end: the notes again stay next to the following measure. A pickup without notes has rests of its own
length: a quarter rest for a quarter. If the notes are too many for the measure, a small *+* appears above it; a small
*−* marks a measure shorter than its time signature. The two signs are only on the screen.

#screenshot(
  "/dist/screenshots/score-window-pickup.png",
  [A pickup, with its −. The numbers at the start of the lines do not count it.],
)

=== Measure numbers

Every line of the score begins with the number of its first measure, except the first line. To start again from
another number, for example in a new movement, choose *Format → Measure properties…* and write it in *Restart the
numbering from*; empty the field to go on from the measure before. A measure excluded from the count has no number,
and the next one takes it.

=== C sharp or D flat

The same sound has several names. To choose another one, select a note and press *J* (*Edit → Change enharmonic
spelling*): C♯ becomes D♭, and every further press gives the next name, up to two sharps or flats, then the
first again. The sound never changes, and tied notes change together. With several notes selected, each goes to
its own next name.

=== Adding and deleting measures

New measures come empty, with a whole-measure rest on every staff. The commands are in *Add → Measures*:

- *Insert*, or *Insert one measure before*, puts a measure before the selected one. Press it again to add
  another.
- *Ctrl+B* (⌘B on macOS), or *Add one measure at the end*, makes the score one measure longer, whatever is
  selected.
- *Ctrl+Insert* (⌘Insert on macOS), or *Insert measures…*, asks how many measures you want, up to 999 at a time,
  and where: before or after the selection, at the start or at the end of the score.

#screenshot(
  "/dist/screenshots/bars-dialog.png",
  [*Add → Measures → Insert measures…*: how many measures, and where.],
)

#screenshot(
  "/dist/screenshots/score-window-bars.png",
  [A measure inserted before the second one: it is empty on every staff, and a message confirms it.],
)

To take measures away, select them and press *Ctrl+Delete* or *Ctrl+Backspace* (⌘ on macOS), or choose *Edit →
Delete selected measures*. They go *on every staff*, even if you selected only one, with everything in them. A
message says how many, and *Edit → Undo* brings them back. *Delete* on its own empties the measures instead and
leaves them where they are.

A score always has at least one measure, so you cannot delete them all. And you cannot insert measures inside a
measure repeat, that is, between the measures it repeats and the end of the sign.

=== Repeating the previous measures

When a measure is the same as the one before it, you can write the repeat sign instead of the notes.
Select a note or some measures and choose *Add → Measure repeats → Repeat previous
measure*. Every selected measure gets
the sign, on each selected staff, and the music that was there goes; *Edit → Undo* brings it back.
Signs one after the other all repeat the last written measure, and if you change that one, what they
play changes with it.

#screenshot(
  "/dist/screenshots/score-window-repeat.png",
  [A measure repeat in the violin: after a click on the first chord of the second measure, *Add →
    Measure repeats → Repeat previous measure*.],
)

For two or four measures that come back, the same menu has *Repeat previous two measures* and *Repeat
previous four measures*. One sign takes two or four measures and stands on the barline in the middle, with
its number above the staff. Select the measures it will take: four measures give two two-measure signs. If
the measures after it are empty, selecting the first one is enough. The measures of a sign always stay on
the same system.

#screenshot(
  "/dist/screenshots/score-window-repeat-two.png",
  [A two-measure repeat in the violin: the third and fourth measures selected, then *Add → Measure repeats
    → Repeat previous two measures*.],
)

A click on any of its measures selects a sign, and ← and → stop at it. *Delete* takes it away and leaves a rest; the signs
right after it go too, because they would repeat the rest. You cannot write notes in a measure with
a sign: delete the sign first.

A measure cannot be repeated if it has another length, and a sign needs enough measures before it. Signs
cannot stand across a repeat, an ending or a jump, and a system or page break cannot fall inside one. Nor
can a sign repeat measures that are under a sign of another kind. A message says why.

These commands have no keys at first either.

=== When a command cannot be carried out

Sometimes a command cannot do what you ask: a note under a measure repeat, a tuplet across a barline, a
voice where another note is in the way. Then nothing changes, and a short message at the bottom of the
score says why.

#screenshot(
  "/dist/screenshots/score-window-refusal.png",
  [N and C in a measure with a repeat sign: the note is not written, and the message says why.],
)

The message goes away by itself after five seconds, or as soon as you select something else or a
command succeeds. You do not have to close it: you can go on writing, and a click on it reaches the
score underneath. If you missed it, give the command again. With a screen reader you hear the same words.

A command that finds nothing to change says so in the same way: for example *Respell by key signature*
when every note already follows the key.

== Light and dark appearance

Orchestra has a light and a dark appearance. By default it follows the setting of your operating
system and changes with it; you can also choose light or dark yourself, pick one of ten colour
themes or make your own (see *Appearance* in the Preferences chapter).

The score has a paper of its own. By default it is light, whatever the appearance: in the dark
appearance the music sits on a light page inside the dark window, as in the picture above. If you
prefer a dark page, with the dark or with the light appearance, or a page that changes together
with the appearance, choose it in *Score paper* (see *Appearance* in the Preferences chapter).

#screenshot(
  "/dist/screenshots/score-window-dark-paper.png",
  [The same score on the dark paper.],
)

== Adjusting values

Every slider and knob in Orchestra works the same way, wherever it is:

- *Drag* it, or click where you want the value.
- *Turn the mouse wheel* with the pointer over it: no need to click it first. Each notch moves
  the value by a small amount; on a touchpad, swipe up or down.
- *Hold Ctrl* (⌘ on macOS) while dragging, turning the wheel or pressing the arrow keys for a
  finer adjustment: a drag moves ten times more slowly, a notch or an arrow by the smallest step.
- *Double-click* it to go back to its default value.
- With the keyboard, once it is selected: the arrow keys, Page Up and Page Down, Home and End.

#tip("Tip")[
  Hold Shift while turning the wheel to scroll the panel instead of changing the control under
  the pointer.
]

== Keyboard shortcuts

Orchestra's commands have keyboard shortcuts that follow the conventions of your system: on
Linux and Windows they use Ctrl, on macOS ⌘. These already work:

- *F11* (⌃⌘F on macOS) switches full screen on and off.
- *Ctrl+Q* (⌘Q on macOS) quits Orchestra; on Windows close the window with Alt+F4, as usual.
- *Ctrl+=* or *Ctrl++* zooms the score in, *Ctrl+-* zooms it out, *Ctrl+0* shows it at actual
  size (⌘ on macOS).
- In a text box, *Ctrl+Z* undoes your typing, *Ctrl+Shift+Z* (and Ctrl+Y on Windows) redoes it,
  and *Ctrl+X*, *Ctrl+C*, *Ctrl+V* and *Ctrl+A* cut, copy, paste and select all. While you are
  typing in a box, Undo only undoes what you typed there, never a change to your project.
- In the score, *Ctrl+Z* and *Ctrl+Shift+Z* undo and redo your changes to the project, such as
  the notes you write (see _Writing notes_).

The shortcuts follow the letters printed on your keys, whatever your keyboard layout. With a
layout that does not write Latin letters, such as Russian or Greek, they use the key in the place
of the US letter, so Ctrl+Z is still the key where Z is on a US keyboard. The number keys work by
position on every layout, so on a French keyboard you do not need Shift to use them.

#note("Note")[
  You can change every shortcut in the Preferences (see *Keyboard*). A few keys stay as they are
  on every system: Tab, the arrow keys, Enter, Escape and Space move around the window, and F10
  opens the menus.
]

== Using Orchestra with the keyboard and a screen reader

Everything Orchestra can do today can be done without a mouse:

- *Tab* and *Shift+Tab* move from one control to the next; the control with the keyboard focus
  has a coloured ring around it.
- *Space* or *Enter* presses a button or ticks a box; the arrow keys change a slider, move in a
  list or choose an option in a group.
- *F10* (or Alt alone on Linux and Windows) takes the keyboard to the menu bar; the underlined
  letters open a menu or choose a command.
- In a dialog, *Enter* chooses the highlighted button and *Escape* cancels.

Orchestra tells screen readers what is on screen: every control has a name, a role and a state
(on or off, its value, disabled), and a dialog is announced when it opens. On Linux this has been
checked with Orca. On Windows (Narrator, NVDA) and on macOS (VoiceOver) the same information is
offered through the system's accessibility interface, but has not been checked by hand yet. What
is said about the selection (_Hearing the selection_, above) has not been checked by hand with any
screen reader yet.

== The menu bar

On Linux and Windows the menus are at the top of the window: File, Edit, View, Add, Format and Help.
On macOS
they are in the menu bar at the top of the screen, as in every Mac program. There the first menu
is named Orchestra and has what every Mac program has: *About Orchestra*, *Settings…* (⌘,, the Preferences), the
system's *Services*, *Hide Orchestra* (⌘H), *Hide Others* (⌥⌘H), *Show All* and *Quit Orchestra*
(⌘Q). A *Window* menu, before Help, has *Minimize* (⌘M), *Zoom* and *Bring All to Front*, and
macOS adds the list of Orchestra's windows to it. Because ⌘H, ⌥⌘H and ⌘M belong to these system
commands, Orchestra never gives them to one of its own commands on a Mac.

On GNOME the system draws no title bar around a program's window, so Orchestra draws its own,
with the menus in it to leave more room for the score. Drag its empty part to move the window,
double-click it to maximise or restore the window, and right-click it for the system's window
menu. The buttons on the right close, maximise and minimise the window: which of them appear,
and on which side, follows the choice you made in GNOME's settings (only Close, by default). Drag
the window's edges or corners to resize it. On every other desktop the window keeps the title bar
of the system, with the menus under it.

#screenshot(
  "/dist/screenshots/title-bar.png",
  [The title bar Orchestra draws on GNOME: the menus, the program's name, the window buttons.],
)

- *With the mouse*, click a menu's name to open it, and click a command. You can also keep the
  button pressed, move onto a command and release it there. While a menu is open, moving the
  pointer over another menu's name opens that one; clicking the open menu's name again closes it.
- *With the keyboard*, press *F10*, or press and release *Alt* on its own: the first menu's name is
  highlighted. Move with the left and right arrow keys, open the menu with the down arrow or Enter,
  and choose a command with the up and down arrows and Enter. In an open menu the left and right
  arrows go to the next menu. Escape goes back one step; press it again to leave the menus.
- *Faster*: hold *Alt* and the underlined letter of a menu's name to open it (Alt+F opens File),
  then press a command's underlined letter to run it. The letters are underlined while you hold
  Alt or use the menus from the keyboard. They are chosen for each language, so in Italian
  Alt+M opens _Modifica_.

#tip("Tip")[
  Commands that are not available yet, or cannot do anything right now, are shown greyed out.
  Their shortcuts are still written next to them, so the menus are also a list of the shortcuts.
]

#screenshot(
  "/dist/screenshots/menu-bar.png",
  [The File menu opened from the keyboard, with the underlined letters.],
  width: 85%,
)

== Context menus

Click with the right mouse button on a text box (for example the search box of the Preferences'
*Keyboard* section, or a colour's value in the theme editor) to open its *context menu*: Undo and
Redo, Cut, Copy and Paste, Select all. You can also open it from the keyboard, with the Menu key or with
Shift+F10: it then opens at the text cursor, with its first available command already highlighted.

- Each command shows its keyboard shortcut on the right, written as your system writes it
  (Ctrl+C on Linux and Windows, ⌘C on macOS), so the menu also teaches you the shortcuts.
- Commands that cannot do anything right now are shown greyed out: Copy, for example, while no text
  is selected.
- Move with the arrow keys, Home and End; press Enter or Space to run the highlighted command;
  press Escape to close the menu.
- With the mouse you can press the right button, move onto a command and release the button there:
  the command runs at once.
- A command with an arrow on its right opens a submenu: rest the pointer on it for a moment, click
  it, or press the right arrow key; the left arrow key closes the submenu again.

#note("Note")[
  The menu's commands act on the text box you were working in: the text box keeps the keyboard
  while the menu is open, so Copy copies exactly the text you had selected.
]

#screenshot(
  "/dist/screenshots/context-menu.png",
  [The context menu of the shortcuts' search box, with the shortcut of each command on the right.],
  width: 85%,
)

== Dialogs

When Orchestra needs to ask you something, or to tell you that something went wrong, it opens a
*dialog* in the middle of the window, with a thick frame in the accent colour. While it is open,
the rest of the window waits: the menus and the shortcuts do not respond, and a click outside the
dialog does nothing. When it closes, the keyboard goes back where it was.

- The buttons are at the bottom right, in your system's order: on Windows and KDE Plasma the
  button that confirms comes first (*Save, Don't save, Cancel*), on macOS, GNOME and the other
  Linux desktops last (*Don't save, Cancel, Save*).
- The button highlighted in the accent colour is the one that answers *Enter*. *Escape* presses
  the button that cancels or closes. A command that throws something away, such as *Don't save*,
  is never the one for Enter.
- *Tab* and *Shift+Tab* move between the buttons without leaving the dialog; *Space* presses the
  one that has the focus.

The first dialog you can open is *Help → About Orchestra* (on macOS the first item of the
Orchestra menu). It shows the logo, the program's version, the licence (Orchestra is free
software, under the GNU GPL version 3 or later; the logo is not part of it), the address where
the source code is, and the fonts bundled with the program with their licence. Press *Close*,
Enter or Escape to go back to work.

#screenshot(
  "/dist/screenshots/about-dialog.png",
  [The About Orchestra dialog: the logo, the version, the licences, the source code.],
  width: 70%,
)

=== Choosing a file

*File → Open…* (Ctrl+O, ⌘O on a Mac) and *File → Save as…* (Ctrl+Shift+S, ⇧⌘S) open your
system's own window for choosing a file, the one every other program on your computer uses: the
standard one on Windows and macOS, your desktop's on Linux (KDE's, GNOME's…). It shows only
Orchestra projects (files ending in `.orchestra`); when you save a project for the first time it
proposes the name *Untitled*.

While that window is open, Orchestra waits for it: nothing in Orchestra's own window reacts, and
it cannot be closed until you choose a file or cancel.

On Linux the window for choosing files comes from a service of the desktop, the *XDG desktop
portal*. If your system has none, Orchestra tells you so instead of doing nothing: install the
package `xdg-desktop-portal` together with the one for your desktop (for example
`xdg-desktop-portal-kde` on KDE Plasma or `xdg-desktop-portal-gnome` on GNOME), then try again.

=== New, open and save a project

Everything you write in Orchestra lives in one *project*: a single file ending in `.orchestra`.
The window's title shows the project's name, followed by Orchestra's (*Song — Orchestra*); a
project you have never saved is called *Untitled*. While the project has changes you have not
saved yet, the title starts with a dot: *• Song — Orchestra*.

- *File → New* (Ctrl+N, ⌘N) starts an empty project: one empty bar in 4/4, at ♩ = 120, in C
  major, without instruments (see _Instruments_ above). A window for choosing these values will come
  later.
- *File → Open…* (Ctrl+O, ⌘O) opens a project you choose. It takes the place of the one you had
  open.
- *File → Save* (Ctrl+S, ⌘S) writes the project over its own file. The first time, it asks where
  to save, as *Save as* does.
- *File → Save as…* (Ctrl+Shift+S, ⇧⌘S) saves the project in a new file, which from then on is
  the project's file.

If you type a name without `.orchestra`, Orchestra adds it. If a file with that name is already
there, Orchestra asks before replacing it. Enter and Escape both answer *Cancel*, which keeps the
file: to replace it you have to choose *Replace* yourself, so it never happens by mistake.

Saving never damages the file you had: Orchestra writes the new version next to it and puts it in
place only when it is complete, so if anything goes wrong (a full disk, a removed USB stick) the
old file is still there as it was.

Opening and saving happen in the background, so the window keeps answering even with a very large
project. While a project is being opened or saved, the pointer shows that Orchestra is busy and the
window takes no clicks or keys for that moment; it is usually too short to notice. If you close the
window while a project is being saved, Orchestra finishes the save first and then closes.

Before New, before Open and before closing the window, Orchestra checks for unsaved changes. If
there are any, it asks whether to save them first:

#screenshot(
  "/dist/screenshots/save-changes-dialog.png",
  [Before closing a project with unsaved changes Orchestra asks whether to save them.],
  width: 70%,
)

- *Save* saves the project (asking where, if it was never saved), then goes on.
- *Don't save* throws the changes away and goes on.
- *Cancel* (or Escape) goes back to the project, and nothing happens.

If a project cannot be opened or saved, Orchestra tells you why: the file does not exist any
more, you are not allowed to read or write it, the disk is full, the file is not an Orchestra
project, it was saved by a newer version of Orchestra, or it is damaged. Under the message you
find the file's full path.

#tip("Note")[
  In this preview there is no view of the score yet, so nothing changes the project and the title
  never shows the dot. New, Open and Save already work with real project files.
]

=== If Orchestra closes unexpectedly

While you work, Orchestra saves a copy of your project automatically every two minutes (you can
change how often, or turn it off, in the Preferences' *Saving* section), in a folder of its own:
never over your file, which changes only when you save. If Orchestra closes
unexpectedly (a crash, a power cut, the program killed), the next time it starts it finds that copy
and asks what to do with it:

#screenshot(
  "/dist/screenshots/recovery-question.png",
  [After an unexpected close, Orchestra offers the changes it had saved automatically.],
  width: 70%,
)

The question names the project and says how long ago the copy was made. If you saved your file
after that moment, it says so too.

- *Recover* (or Enter) opens the copy. The project belongs to your file as before, and its title
  shows the dot: the changes are not in your file yet. Save it when you are happy with it; until
  then Orchestra keeps the copy, so even a second crash loses nothing.
- *Discard* throws the copy away, with the changes in it. Orchestra does not ask a second time.
- *Later* (or Escape) leaves the copy where it is: Orchestra will ask again the next time it
  starts.

A project you had never saved comes back as *Untitled*. If there are copies from several
sessions, Orchestra asks about the most recent one; the others wait for the following starts.

If the copy cannot be read (it is damaged, or was made by a newer version of Orchestra), Orchestra
says so and lets you choose between *Discard* and *Later*.

#tip("Try it")[
  Developers can check this without a real crash: `cargo run -p orchestra-app --example crash`
  makes a change, lets Orchestra save the copy and stops on the spot. Start Orchestra afterwards
  and the question appears.
]

If an automatic copy cannot be written (the disk is full, the folder is no longer there, Orchestra
has no permission), Orchestra tells you once, with the reason:

#screenshot(
  "/dist/screenshots/autosave-error.png",
  [When a copy cannot be saved automatically, Orchestra says why, once.],
  width: 70%,
)

Your work is not lost: it is still open, and *Save* works as usual. Orchestra keeps trying at every
interval without asking again; the message comes back only if saving automatically works again and
then fails once more. It never appears in the middle of something else: if another window is open,
a menu is open or you are dragging, it waits until you are done.

If the system gives Orchestra no folder for its copies, or Orchestra cannot use it, it tells you
when it starts, and works without automatic saving:

#screenshot(
  "/dist/screenshots/autosave-unavailable.png",
  [Orchestra says at start-up when it cannot save copies automatically.],
  width: 70%,
)

== Status of this guide

This preview edition covers the foundations of Orchestra that exist today: the window, the menus,
the dialogs, projects that are opened, saved and recovered after a crash, the Preferences and
their themes, languages and shortcuts, the score on its pages, selecting in it, and writing notes,
chords and several voices from the keyboard. The DAW view and the video arrive with the next phases, and each chapter will
grow with them. Every picture in this guide is made by Orchestra itself, so it always shows the
program as it is.

#tip("Tip")[
  This guide exists in two languages, English (GUIDE.pdf) and Italian (GUIDA.pdf), with exactly
  the same chapters and illustrations. The interface itself is available in American and British
  English, Italian, French, German and Spanish.
]
