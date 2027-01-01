// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 2 — Your first piece (en-US). Italian counterpart: docs/guide/it/chapters/02-first-piece.typ
//
// The keys of this chapter are typed by the scenes in crates/app/src/screenshots/first_piece.rs, whose
// tests check the music they write: change the two together.

#import "/docs/guide/template.typ": note, screenshot, tip

= Your first piece

In this chapter you write four measures for piano, from beginning to end: a melody with a triplet, a second
voice, the left hand, a slur and the dynamics. Then you save them and open them again. A few minutes are enough,
and at the end you will have used the commands you need most often. The other chapters explain them in full.

On macOS use *⌘* where you read Ctrl and *⌥* where you read Alt.

#screenshot(
  "/dist/screenshots/first-piece-finished.png",
  [The finished piece.],
)

== The piano

+ Start Orchestra, or choose *File → New*: the page is blank.
+ Press *I*. In the list on the left find *Piano* and double-click it, then press *OK*.

The two staves of the piano appear, with an empty measure already selected. Other instruments are added the same
way: see *Instruments* in the chapter _Writing music_.

== The melody

Notes are written with their letters. The digits choose the duration. You do not have to add measures: they come
by themselves as you write.

+ Press *N* to start writing. A blue line shows where the next note will go; the duration is already the quarter
  note.
+ First measure: *G C D E*.
+ Second measure: *Ctrl+3* opens a triplet; write *F E D*. Then *6*, for the half note, and *C*.
+ Third measure: *5*, to go back to the quarter note, and *A B C D*.
+ Fourth measure: *7*, for the whole note, and *C*.
+ Press *Escape* to stop writing.

#screenshot(
  "/dist/screenshots/first-piece-melody.png",
  [The melody. The last note is blue because it is still selected.],
)

#tip("Tip")[
  A wrong note? *Ctrl+Z* takes it away, and you can write it again at once. To correct it later, click it and press
  *↑* or *↓*.
]

== The second voice

Under the melody of the last two measures you put another line, with its stems down.

+ Click the first note of the third measure, the A, and press *N*.
+ Press *Ctrl+Alt+2*: now you write in voice 2. A small 2 next to the blue line reminds you.
+ Press *6*, for the half note, and *F*. The note goes to the octave nearest to the note before it, and here that
  is too high: *Ctrl+↓* lowers it by an octave.
+ Write *G*, then *7* and *E* for the fourth measure.
+ Press *Escape*.

Each staff can have four voices: see *Writing in several voices*.

== The left hand

+ Click the first measure of the lower staff and press *N*.
+ Press *7* and *C*: a C that lasts the whole measure. Then *+*: it writes it again in the second measure, tied to
  the first.
+ Third measure: *6*, then *F G*.
+ Fourth measure: *7* and *C*. This note comes out too high as well: *Ctrl+↓*.
+ Press *Escape*.

#screenshot(
  "/dist/screenshots/first-piece-two-hands.png",
  [The two hands: the second voice is under the melody, and the two Cs of the left hand are tied.],
)

== Slur and dynamics

+ *The slur.* Click the first note of the melody and press *Ctrl+Shift+→*: the first two measures are selected.
  Press *S*.
+ *The mezzo forte.* Click the first note again and press *Ctrl+D*. Type _mf_ and press *Enter*.
+ *The crescendo.* Click the first note of the third measure, press *Shift+→* three times to select the other three
  as well, then press *<*.
+ *The forte.* Click the last note of the melody, press *Ctrl+D*, type _f_ and press *Enter*.

The piece is finished, as in the picture at the beginning of the chapter. The other signs are in the chapter
_Writing music_.

== Undoing and redoing

Press *Ctrl+Z* many times: the piece comes undone one step at a time, back to the blank page. *Ctrl+Shift+Z* makes
it again in the same order. So you can try anything without worry.

== Saving and opening again

+ Press *Ctrl+S*. The first time, Orchestra asks where to save and under which name: type _First piece_, for
  example. The dot before the window's title goes away.
+ Choose *File → New*: the page is blank again.
+ Choose *File → Open…* and pick your file. The piece is as you left it.

#note("Note")[
  While you work, Orchestra also saves a safety copy by itself: see the chapter _Projects and files_.
]
