// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 5 — Projects and files (en-US). Italian counterpart: docs/guide/it/chapters/05-projects-and-files.typ

#import "/docs/guide/template.typ": screenshot, tip

= Projects and files

This chapter explains how Orchestra keeps your work: a new project, opening and saving, and how to get your
changes back after an unexpected close.

== New, open and save a project

Everything you write in Orchestra lives in one *project*: a single file ending in `.orchestra`.
The window's title shows the project's name, followed by Orchestra's (*Song — Orchestra*); a
project you have never saved is called *Untitled*. While the project has changes you have not
saved yet, the title starts with a dot: *• Song — Orchestra*.

- *File → New* (Ctrl+N, ⌘N) starts an empty project: one empty bar in 4/4, at ♩ = 120, in C
  major, without instruments (see *Instruments* in the chapter _Writing music_). A window for choosing these values will come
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

== Choosing a file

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

== If Orchestra closes unexpectedly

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
