// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 4 — Writing music (en-US). Italian counterpart: docs/guide/it/chapters/04-writing-music.typ

#import "/docs/guide/template.typ": screenshot

= Writing music

This chapter explains how to write everything Orchestra can write today: the instruments, the notes, the
signs, the measures. If it is your first time, start from _Your first piece_.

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
and _Pno._ in the example score at the beginning of the chapter _Reading and selecting_. An instrument alone shows no name.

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

== Chords and pitch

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

== Editing what you wrote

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

== Copying and pasting

You can write a passage once and use it again elsewhere. Select the music and press *Ctrl+C* (⌘C on macOS),
or *Edit → Copy*; select the note, the rest or the bar where it should go, and press *Ctrl+V* (⌘V), or
*Edit → Paste*. *Ctrl+X* (⌘X), or *Edit → Cut*, copies the music and then takes it away, as *Delete* does.

#screenshot(
  "/dist/screenshots/score-window-paste.png",
  [Two notes pasted: after a click on the first note of the second bar, Shift+→ and Ctrl+C, then Ctrl+→
    to the third bar and Ctrl+V. The pasted notes are selected; the _f_ came with them.],
)

*What you can copy.* Either notes and rests that follow one another in one voice, or whole bars, on one or more
staves. Notes carry their articulations, ties, slurs and grace notes; of a chord you can copy some notes only.
Bars carry everything written in them, with all the voices. Dynamics, hairpins and ottava lines go along when
they lie wholly inside what you copied. Clefs, key signatures, time signatures and tempos do not: the pasted
music takes those of the place it goes to, and the notes keep their sound. A tuplet, and a measure repeat, must
be selected whole.

*Where it goes.* Pasting starts at the beginning of what is selected, and *writes over* what is there, for as
long as the copied music lasts: nothing is pushed on. In note input it starts at the blue line, in the voice
you are writing in, and the blue line then moves to the end of the pasted music. Copied bars always start at the
beginning of a bar, on the highest staff of the selection, and replace all the voices of the staves they cover. If
the music goes past the last bar, Orchestra adds the bars it needs; if the bars there have another length, notes
that cross a barline are divided and tied. You cannot paste inside a tuplet, nor whole bars over a free bar.

*Signs already there.* A dynamic, a hairpin or an ottava line in the way of a pasted one is replaced, unless it goes on
past the pasted music: then it stays, the pasted one is left out, and a message at the bottom of the score says
so.

*Cutting* leaves the same things as *Delete*: when you cut notes, the dynamics and the hairpins under them stay in the
score, although they are copied too. When you cut whole bars, those that lie wholly inside go with the music.

To repeat what you have just written, select it and press *R*, or *Edit → Repeat selection*: a copy is written
right after it and is selected, so pressing *R* again adds another. What you copied with *Ctrl+C* is not
touched.

What you copied is on your system's clipboard, until you copy something else: you can paste it in another project,
and in another window of Orchestra. Both windows must be of the same version of Orchestra, or a message says that
the music was copied with another one. Anything else on the clipboard, such as words copied from a web page, is
not pasted in the score, and music is not pasted in text boxes. In other programs the music appears as a line of
code. On Linux, what you copied may be lost when you close Orchestra, unless your desktop keeps the clipboard's
history. Each of these commands is a single *Ctrl+Z*. With a screen
reader you hear what was copied or pasted: "2 measures copied", "4 notes and rests pasted".

== Writing in several voices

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

== Moving notes to another voice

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

== Flipping stems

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

== System and page breaks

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

== Tuplets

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

== Dynamics and hairpins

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

== Slurs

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

== Ottava lines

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

== Key signatures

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

== Time signatures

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

== Pickups and other irregular measures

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

== Measure numbers

Every line of the score begins with the number of its first measure, except the first line. To start again from
another number, for example in a new movement, choose *Format → Measure properties…* and write it in *Restart the
numbering from*; empty the field to go on from the measure before. A measure excluded from the count has no number,
and the next one takes it.

== C sharp or D flat

The same sound has several names. To choose another one, select a note and press *J* (*Edit → Change enharmonic
spelling*): C♯ becomes D♭, and every further press gives the next name, up to two sharps or flats, then the
first again. The sound never changes, and tied notes change together. With several notes selected, each goes to
its own next name.

== Adding and deleting measures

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

== Repeating the previous measures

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

== When a command cannot be carried out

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
