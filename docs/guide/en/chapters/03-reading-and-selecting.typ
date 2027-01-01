// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 3 — Reading and selecting (en-US). Italian counterpart: docs/guide/it/chapters/03-reading-and-selecting.typ

#import "/docs/guide/template.typ": note, screenshot

= Reading and selecting

This chapter explains how to read the score on screen and how to choose what you want to change. To write
in it, see the chapter _Writing music_.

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
what is selected, and reads each note or rest you select (see *Hearing the selection*).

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

== Selecting with the keyboard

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
score, unless notes are selected: then they move them (see *Chords and pitch* in the chapter _Writing music_). The shortcuts with Ctrl or Alt are commands: you can change them in *Preferences → Keyboard*,
where they are listed with the others; the plain arrows and Shift+arrows cannot be changed.

== Hearing the selection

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

== Light and dark appearance

Orchestra has a light and a dark appearance. By default it follows the setting of your operating
system and changes with it; you can also choose light or dark yourself, pick one of ten colour
themes or make your own (see *Appearance* in the Preferences chapter).

The score has a paper of its own. By default it is light, whatever the appearance: in the dark
appearance the music sits on a light page inside the dark window, as in the pictures of this chapter. If you
prefer a dark page, with the dark or with the light appearance, or a page that changes together
with the appearance, choose it in *Score paper* (see *Appearance* in the Preferences chapter).

#screenshot(
  "/dist/screenshots/score-window-dark-paper.png",
  [The same score on the dark paper.],
)
