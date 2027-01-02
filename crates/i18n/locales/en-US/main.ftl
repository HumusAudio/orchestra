# SPDX-License-Identifier: GPL-3.0-or-later
#
# Orchestra interface messages — en-US (SOURCE language).
# Every message here must exist in all six catalogs (tests/parity.rs) with the same variables.
# Before adding or changing a message, check crates/i18n/glossary.toml (docs/i18n-process.md).

## Application

app-name = Orchestra

## Main menu (glossary: menu_file, menu_edit, menu_view, undo, redo, score, track, mixer, new,
## open, save, save_as, quit, cut, copy, paste, select_all, preferences, full_screen, help,
## user_guide). The items that open a window end with an ellipsis (F2.11d2a, choice S2).
## Each name has a .mnemonic: the letter that chooses it with Alt (titles) or alone (in an open
## menu) on Linux and Windows, unique among its siblings (ADR-0048 AM10, F2.11d2b; tested).
## The items are also the actions' names (ADR-0048 AM10).

menu-file = File
    .mnemonic = f
menu-file-new = New
    .mnemonic = n
menu-file-open = Open…
    .mnemonic = o
menu-file-save = Save
    .mnemonic = s
menu-file-save-as = Save as…
    .mnemonic = a
menu-file-quit = Quit
    .mnemonic = q
menu-edit = Edit
    .mnemonic = e
menu-edit-undo = Undo
    .mnemonic = u
menu-edit-redo = Redo
    .mnemonic = r
menu-edit-cut = Cut
    .mnemonic = t
menu-edit-copy = Copy
    .mnemonic = c
menu-edit-paste = Paste
    .mnemonic = p
# F2C.01b (ADR-0070 CP10, AO5): the selection written again right after itself. Glossary: repeat_selection.
menu-edit-repeat-selection = Repeat selection
    .mnemonic = s
menu-edit-delete = Delete
    .mnemonic = d
# F2.22b1 (ADR-0066 AH3): the bars themselves go, on every staff. Glossary: insert_bars.
menu-edit-delete-bars = Delete selected measures
    .mnemonic = m
menu-edit-select-all = Select all
    .mnemonic = a
# F2.22f2 (ADR-0066 AB10): the next name of the same sound (C sharp, D flat). Glossary: next_spelling.
menu-edit-next-spelling = Change enharmonic spelling
    .mnemonic = h
menu-edit-respell = Respell by key signature
    .mnemonic = k
menu-edit-preferences = Preferences…
    .mnemonic = n
menu-view = View
    .mnemonic = v
menu-view-full-screen = Full screen
    .mnemonic = f
menu-view-zoom-in = Zoom in
    .mnemonic = i
menu-view-zoom-out = Zoom out
    .mnemonic = o
menu-view-actual-size = Actual size
    .mnemonic = a
# F2.22d2a (ADR-0066 V1, V2): what is written on the selection. Glossary: menu_add, tuplet,
# plain_values, ottava_actions.
menu-add = Add
    .mnemonic = a
menu-add-instruments = Instruments…
    .mnemonic = i
# F2.22b1 (ADR-0066 AH1): empty bars put in. Glossary: insert_bars.
menu-add-bars = Measures
    .mnemonic = m
menu-add-insert-bar = Insert one measure before
    .mnemonic = i
menu-add-insert-bars = Insert measures…
    .mnemonic = m
menu-add-append-bar = Add one measure at the end
    .mnemonic = a
menu-add-tuplets = Tuplets
    .mnemonic = t
menu-add-plain-values = Turn into normal notes
    .mnemonic = r
# F2.22f1 (ADR-0066 AB1, AB5): dynamics and hairpins on the selection. The signs are written as in the
# score, with the word they stand for, the same in every language. Glossary: dynamics, hairpin,
# dynamic_words, dynamic_actions.
menu-add-dynamics = Dynamics
    .mnemonic = d
menu-add-dynamic = Dynamic…
    .mnemonic = d
menu-add-dynamic-ppp = ppp (pianississimo)
    .mnemonic = s
menu-add-dynamic-pp = pp (pianissimo)
    .mnemonic = n
menu-add-dynamic-p = p (piano)
    .mnemonic = p
menu-add-dynamic-mp = mp (mezzo piano)
    .mnemonic = m
menu-add-dynamic-mf = mf (mezzo forte)
    .mnemonic = e
menu-add-dynamic-f = f (forte)
    .mnemonic = f
menu-add-dynamic-ff = ff (fortissimo)
    .mnemonic = i
menu-add-dynamic-fff = fff (fortississimo)
    .mnemonic = t
menu-add-dynamic-sfz = sfz (sforzato)
    .mnemonic = a
menu-add-dynamic-fp = fp (forte piano)
    .mnemonic = o
menu-add-hairpins = Hairpins
    .mnemonic = h
menu-add-crescendo = Crescendo hairpin
    .mnemonic = c
menu-add-diminuendo = Diminuendo hairpin
    .mnemonic = d
menu-add-crescendo-text = cresc. (text)
    .mnemonic = t
menu-add-diminuendo-text = dim. (text)
    .mnemonic = m
menu-add-ottavas = Ottava lines
    .mnemonic = o
menu-add-ottava-alta = 8va alta
    .mnemonic = a
menu-add-ottava-bassa = 8va bassa
    .mnemonic = b
menu-add-quindicesima-alta = 15ma alta
    .mnemonic = m
menu-add-quindicesima-bassa = 15ma bassa
    .mnemonic = s
# F2.22f2 (ADR-0066 AB7): a slur over the selected notes. Glossary: slur.
menu-add-slur = Slur
    .mnemonic = s
menu-add-key-signature = Key signature…
    .mnemonic = k
# F2.22b2 (ADR-0066 AH5-AH10): the meter, and how its beats are grouped. Glossary: group_beats.
menu-add-time-signature = Time signature…
    .mnemonic = g
menu-add-group-beats = Group beats…
    .mnemonic = p
# F2.22g (ADR-0066 AG1): the submenu of the three signs that repeat bars. Glossary: bar_repeat.
menu-add-bar-repeats = Measure repeats
    .mnemonic = r
menu-add-repeat-bar = Repeat previous measure
    .mnemonic = r
menu-add-repeat-two-bars = Repeat previous two measures
    .mnemonic = t
menu-add-repeat-four-bars = Repeat previous four measures
    .mnemonic = f
# F2.22d1 (ADR-0066 U9): how the music is laid out. Glossary: menu_format, layout_breaks,
# stem_actions.
menu-format = Format
    .mnemonic = o
menu-format-system-break = System break
    .mnemonic = s
menu-format-page-break = Page break
    .mnemonic = p
# F2.22b3 (ADR-0066 AH11): opens the dialog of bar-dialog-title. Glossary: bar_properties.
menu-format-bar-properties = Measure properties…
    .mnemonic = r
menu-format-flip-stem = Flip direction
    .mnemonic = f
menu-format-auto-stem = Automatic stem direction
    .mnemonic = m
# The notation view's movements of the selection (F2.21c2b1, ADR-0064 KS2): actions of the
# notation context, in no menu (no mnemonic); their names show in the shortcut editor.
action-notation-previous-bar = Go to previous measure
action-notation-next-bar = Go to next measure
action-notation-extend-previous-bar = Add to selection: previous measure
action-notation-extend-next-bar = Add to selection: next measure
action-notation-note-up = Select note or staff above
action-notation-note-down = Select note or staff below
action-notation-first = Go to beginning of score
action-notation-last = Go to end of score
# F2.22a2a (ADR-0066 SI4): the actions of note input. Glossary: note_input, note_input_actions,
# note_value_names, pitch_names (the letters' notes; German B is H).
action-notation-note-input = Toggle note input
action-notation-duration-64th = Set duration: sixty-fourth note
action-notation-duration-32nd = Set duration: thirty-second note
action-notation-duration-16th = Set duration: sixteenth note
action-notation-duration-eighth = Set duration: eighth note
action-notation-duration-quarter = Set duration: quarter note
action-notation-duration-half = Set duration: half note
action-notation-duration-whole = Set duration: whole note
action-notation-duration-breve = Set duration: double whole note
action-notation-duration-longa = Set duration: longa
action-notation-dot = Toggle duration dot
action-notation-enter-a = Enter note A
action-notation-enter-b = Enter note B
action-notation-enter-c = Enter note C
action-notation-enter-d = Enter note D
action-notation-enter-e = Enter note E
action-notation-enter-f = Enter note F
action-notation-enter-g = Enter note G
action-notation-enter-rest = Enter rest
# F2.22a2b (ADR-0066 SI4): chords and pitch. Glossary: chord_pitch_actions, pitch_names (German B is H).
action-notation-add-a = Add note A to chord
action-notation-add-b = Add note B to chord
action-notation-add-c = Add note C to chord
action-notation-add-d = Add note D to chord
action-notation-add-e = Add note E to chord
action-notation-add-f = Add note F to chord
action-notation-add-g = Add note G to chord
action-notation-interval-2 = Enter interval: second above
action-notation-interval-3 = Enter interval: third above
action-notation-interval-4 = Enter interval: fourth above
action-notation-interval-5 = Enter interval: fifth above
action-notation-interval-6 = Enter interval: sixth above
action-notation-interval-7 = Enter interval: seventh above
action-notation-interval-8 = Enter interval: octave above
action-notation-interval-9 = Enter interval: ninth above
action-notation-octave-up = Move up an octave
action-notation-octave-down = Move down an octave
# F2.22c1 (ADR-0066 L1–L7): the double dot, the tie, and what is said when an edit is refused. Glossary: editing_actions, tie.
action-notation-double-dot = Toggle double duration dot
action-notation-tie = Tie
# F2.22c2a (ADR-0066 M1, M6): the voices of note input. Glossary: voice, voice_actions.
action-notation-voice-1 = Use voice 1
action-notation-voice-2 = Use voice 2
action-notation-voice-3 = Use voice 3
action-notation-voice-4 = Use voice 4
# F2.22c2c2 (ADR-0066 M11, P9): the tuplets of Primary+2…9, in the Add menu since F2.22d2a.
# Glossary: tuplet, tuplet_names.
action-notation-tuplet-2 = Duplet
    .mnemonic = d
action-notation-tuplet-3 = Triplet
    .mnemonic = t
action-notation-tuplet-4 = Quadruplet
    .mnemonic = q
action-notation-tuplet-5 = Quintuplet
    .mnemonic = i
action-notation-tuplet-6 = Sextuplet
    .mnemonic = s
action-notation-tuplet-7 = Septuplet
    .mnemonic = e
action-notation-tuplet-8 = Octuplet
    .mnemonic = o
action-notation-tuplet-9 = Nonuplet
    .mnemonic = n
score-refused = Not possible here
score-refused-tuplet = That would cut a tuplet
score-refused-tuplet-fit = It does not fit in the tuplet
# F2.22c2c2 (precision P9): refusals of Primary+2…9. Glossary: tuplet, barline, tuplet_names.
score-refused-tuplet-barline = A tuplet cannot cross the barline
score-refused-tuplet-depth = Tuplets cannot be nested any deeper
score-refused-tie = No note of the same pitch follows to tie to
# F2.22d1 (ADR-0066 U1–U4): notes moved to another voice; $voice is its number (1 to 4), $count the
# notes left where they were. Glossary: voice_actions.
score-refused-voice = Another note is in the way in that voice
score-voice-moved = Moved to voice { $voice }
score-voice-moved-some = Moved to voice { $voice }, { $count ->
        [one] { $count } note had no room
       *[other] { $count } notes had no room
    }
# F2.22d1 (U5): Delete emptied $count bars, which stay. Glossary: measure, clear_measures.
score-measures-cleared = { $count ->
        [one] Measure cleared
       *[other] Measures cleared
    }
# F2.22b1 (ADR-0066 AH2-AH4): bars put in, bars taken away on every staff, and why not.
score-measures-added = { $count ->
        [one] Measure added
       *[other] { $count } measures added
    }
score-measures-deleted = { $count ->
        [one] Measure deleted
       *[other] { $count } measures deleted
    }
# F2.22b2 (ADR-0066 AH5-AH10): a time signature read on the score ($meter is 7/8, $grouping 2+2+3),
# the beats of $count bars grouped, and why not. Glossary: group_beats.
score-reading-meter = time signature { $meter }
# F2.22b4 (ADR-0066 AI6): a time signature drawn as C or the cut C. $name is meter-common-time or
# meter-cut-time, $meter the numbers (4/4).
score-reading-meter-sign = time signature { $name }, { $meter }
score-reading-grouping = beats { $grouping }
score-measure-changed = Measure properties changed
score-beats-grouped = { $count ->
        [one] Beats grouped in one measure
       *[other] Beats grouped in { $count } measures
    }
score-refused-meter-repeat = The time signature cannot change over a measure repeat
score-refused-length-repeat = A measure cannot change its length over a measure repeat
score-refused-meter-pickup = The pickup measure is longer than this time signature
score-refused-first-meter = The first time signature cannot be deleted: double-click it to change it
score-refused-beats = The beats can be grouped only in measures with the same time signature
score-refused-insert-repeat = Measures cannot be inserted inside a measure repeat
score-refused-no-measures-left = A score needs at least one measure
score-refused-too-many-measures = A score cannot have so many measures
# F2.22d2a (ADR-0066 V3–V8): $count lines added, tuplets unmade, objects removed by Delete, and two
# refusals. Glossary: ottava_actions, plain_values, objects_deleted.
score-ottava-added = { $count ->
        [one] Ottava line added
       *[other] Ottava lines added
    }
score-tuplets-plain = { $count ->
        [one] Tuplet turned into normal notes
       *[other] Tuplets turned into normal notes
    }
score-objects-deleted = { $count ->
        [one] Object deleted
       *[other] Objects deleted
    }
score-refused-ottava = There is already an ottava line here
score-refused-ottava-tie = A tied note would reach outside the ottava line
# F2.22f1 (ADR-0066 AB2–AB6): after a dynamic or a hairpin was put on the selection ($count of them,
# one per instrument), or only changed; when the same one was there already; why a hairpin cannot
# be put. Glossary: dynamic_actions.
score-dynamic-added = { $count ->
        [one] Dynamic added
       *[other] Dynamics added
    }
score-dynamic-changed = { $count ->
        [one] Dynamic changed
       *[other] Dynamics changed
    }
score-hairpin-added = { $count ->
        [one] Hairpin added
       *[other] Hairpins added
    }
score-hairpin-changed = { $count ->
        [one] Hairpin changed
       *[other] Hairpins changed
    }
score-mark-there = It is already there
score-refused-hairpin = There is already a hairpin here
# F2.22f2 (ADR-0066 AB7–AB10): slurs put on the selection ($count of them), one opened or given up in note
# input, the side X put them on; why S or J did nothing. Glossary: slur, slur_actions, next_spelling.
score-slur-added = { $count ->
        [one] Slur added
       *[other] Slurs added
    }
score-slur-opened = Slur opened
score-slur-cancelled = Slur canceled
score-slur-above = Slur above
score-slur-below = Slur below
score-slur-flipped = Slurs flipped
score-refused-slur = There is no note to end the slur on
score-spelling-none = These notes have no other spelling
# F2.22d3 (ADR-0066 R1–R10): signs that repeat the previous bar (menu-add-repeat-bar): $count of them
# added, or removed by Delete; why something cannot be written under a sign, or a sign put. A
# selected sign is read by score-reading-bar-repeat below. Glossary: bar_repeat.
score-bar-repeats-added = { $count ->
        [one] Measure repeat added
       *[other] { $count } measure repeats added
    }
score-bar-repeats-removed = { $count ->
        [one] Measure repeat removed
       *[other] { $count } measure repeats removed
    }
score-refused-bar-repeat = There is a measure repeat here: delete it first
score-refused-repeat-first = There are not enough measures before this one to repeat
# F2.22g (AG2, AG4, AG8): the bars a two- or four-bar sign needs; a sign of another kind, or out of step
# with these bars, beside; a system or page break asked for, or found, between the bars of one sign.
score-refused-repeat-two = This sign takes two measures: select them, or the first of two when the next is empty
score-refused-repeat-four = This sign takes four measures: select them, or the first of four when the next are empty
score-refused-repeat-beside = Another measure repeat is in the way
score-refused-repeat-break = A system or page break cannot stand inside a measure repeat
score-refused-repeat-length = The repeated measure has another length
score-refused-repeat-form = A measure repeat cannot cross a repeat, an ending or a jump
score-refused-repeat-staff = Notes of another staff are drawn here
# F2C.01b (ADR-0070, AO6-AO8): $count measures, or notes and rests, copied, cut, pasted; the signs a paste
# left out; then why music cannot be copied or pasted. Glossary: copy_music.
score-copied-measures = { $count ->
        [one] { $count } measure copied
       *[other] { $count } measures copied
    }
score-copied-notes = { $count ->
        [one] { $count } note or rest copied
       *[other] { $count } notes and rests copied
    }
score-cut-measures = { $count ->
        [one] { $count } measure cut
       *[other] { $count } measures cut
    }
score-cut-notes = { $count ->
        [one] { $count } note or rest cut
       *[other] { $count } notes and rests cut
    }
score-pasted-measures = { $count ->
        [one] { $count } measure pasted
       *[other] { $count } measures pasted
    }
score-pasted-notes = { $count ->
        [one] { $count } note or rest pasted
       *[other] { $count } notes and rests pasted
    }
score-pasted-signs-left = { $count ->
        [one] { $count } sign not pasted: one already here goes on past the pasted music
       *[other] { $count } signs not pasted: others already here go on past the pasted music
    }
score-refused-copy-nothing = Grace notes are copied with the note they belong to
score-refused-copy-scattered = To copy, select notes that follow one another in one voice, or whole measures
score-refused-copy-overfull = A measure with more notes than it can hold cannot be copied
score-refused-copy-tuplet = Select the whole tuplet to copy it
score-refused-copy-repeat = Select all the measures of the measure repeat to copy it
score-refused-paste-staves = There are not enough staves from here down for the copied ones
score-refused-paste-free = Whole measures cannot be pasted over a free measure
score-refused-inside = A note or a rest is in progress here
score-refused-paste-place = Select where to paste first
# F2C.01c (ADR-0070 AP5, AP7): why there is no music to paste on the system's clipboard, or why it did
# not take the music copied. Glossary: clipboard_music.
score-refused-clipboard-empty = Nothing to paste
score-refused-clipboard-other = The clipboard holds something else, not music from Orchestra
score-refused-clipboard-version = This music was copied with another version of Orchestra
score-refused-clipboard-unreadable = The music on the clipboard cannot be read
score-refused-clipboard-failed = The clipboard is not available
score-refused-copy-large = This is too much music to copy at once
# F2.22e2 (ADR-0068 AA1–AA7): what a score without instruments shows over its page and N says there
# (it names menu-add-instruments, the button beside it), then what the screen reader says after the
# Instruments dialog: $count instruments added or removed. Glossary: instruments_dialog.
score-no-instruments = The score has no instruments yet. Add one with Instruments… to start writing.
score-instruments-added = { $count ->
        [one] { $count } instrument added
       *[other] { $count } instruments added
    }
score-instruments-removed = { $count ->
        [one] { $count } instrument removed
       *[other] { $count } instruments removed
    }
score-instruments-renamed = { $count ->
        [one] { $count } instrument renamed
       *[other] { $count } instruments renamed
    }
# The dialog of menu-add-instruments: the list of kinds under their families, the score's list, a
# button under each, and what was just added or removed ($name is the instrument's name).
instruments-dialog-title = Instruments
instruments-dialog-message = New instruments go to their usual place in the score, and get a rest in every measure.
instruments-dialog-available = Available instruments
instruments-dialog-score = In the score
instruments-dialog-add = Add
instruments-dialog-remove = Remove
instruments-dialog-added = Added: { $name }
instruments-dialog-removed = Removed: { $name }
instruments-dialog-names = Names…
instruments-dialog-renamed = Renamed: { $name }
# The dialog of instruments-dialog-names and of a double click on a name in the score. Suggest fills in
# the abbreviation of the instrument's kind; the last text shows under an empty name.
names-dialog-title = Instrument names
names-dialog-message = The name is printed before the first system, the abbreviation before the others.
names-dialog-name = Name
names-dialog-abbreviation = Abbreviation
names-dialog-suggest = Suggest
names-dialog-blank = Type a name.
# The families, headings of the list. Glossary: instrument_families.
instrument-family-woodwinds = Woodwinds
instrument-family-brass = Brass
instrument-family-keyboards-plucked = Keyboards and plucked strings
instrument-family-voices = Voices
instrument-family-strings = Strings
# The key of a transposing instrument, beside its name in the list; in words, because the
# interface font has no flat sign. Glossary: instrument_keys.
instrument-in-b-flat = in B flat
instrument-in-e-flat = in E flat
instrument-in-f = in F
# An instrument's name with its number when the score has several: "Violin 2".
instrument-numbered = { $name } { $number }
# The instruments: the name a new one gets, then the user's own text. The singing voices end in
# -voice: French writes the viola and the alto voice alike. Glossary: instrument_names.
instrument-piccolo = Piccolo
instrument-flute = Flute
instrument-oboe = Oboe
instrument-english-horn = English horn
instrument-clarinet = Clarinet
instrument-bass-clarinet = Bass clarinet
instrument-alto-saxophone = Alto saxophone
instrument-tenor-saxophone = Tenor saxophone
instrument-baritone-saxophone = Baritone saxophone
instrument-bassoon = Bassoon
instrument-horn = Horn
instrument-trumpet = Trumpet
instrument-trombone = Trombone
instrument-euphonium = Euphonium
instrument-tuba = Tuba
instrument-piano = Piano
instrument-harpsichord = Harpsichord
instrument-organ = Organ
instrument-harp = Harp
instrument-guitar = Guitar
instrument-soprano-voice = Soprano
instrument-mezzo-soprano-voice = Mezzo-soprano
instrument-alto-voice = Alto
instrument-tenor-voice = Tenor
instrument-baritone-voice = Baritone
instrument-bass-voice = Bass
instrument-violin = Violin
instrument-viola = Viola
instrument-cello = Cello
instrument-double-bass = Double bass
# Their abbreviations, printed before every system but the first: the key above and -short.
# Glossary: instrument_abbreviations.
instrument-piccolo-short = Picc.
instrument-flute-short = Fl.
instrument-oboe-short = Ob.
instrument-english-horn-short = E. Hn.
instrument-clarinet-short = Cl.
instrument-bass-clarinet-short = B. Cl.
instrument-alto-saxophone-short = A. Sax.
instrument-tenor-saxophone-short = T. Sax.
instrument-baritone-saxophone-short = Bar. Sax.
instrument-bassoon-short = Bsn.
instrument-horn-short = Hn.
instrument-trumpet-short = Tpt.
instrument-trombone-short = Tbn.
instrument-euphonium-short = Euph.
instrument-tuba-short = Tba.
instrument-piano-short = Pno.
instrument-harpsichord-short = Hpsd.
instrument-organ-short = Org.
instrument-harp-short = Hp.
instrument-guitar-short = Gtr.
instrument-soprano-voice-short = S.
instrument-mezzo-soprano-voice-short = Ms.
instrument-alto-voice-short = A.
instrument-tenor-voice-short = T.
instrument-baritone-voice-short = Bar.
instrument-bass-voice-short = B.
instrument-violin-short = Vln.
instrument-viola-short = Vla.
instrument-cello-short = Vc.
instrument-double-bass-short = D.B.
# F2.22d2b (ADR-0066 V9–V10, Q1–Q9): notes respelled by their key signature ($count of them, or none to
# change), then the dialog of menu-add-key-signature: its title, how far the key reaches, what
# happens to instruments with another key, the choice of the mode and the list of keys (named by
# score-key and score-reading-key-accidentals), with dialog-ok and dialog-cancel. Glossary:
# respell, key_dialog, key_signature.
score-respelled = { $count ->
        [one] { $count } note respelled
       *[other] { $count } notes respelled
    }
score-respelled-none = The notes are already spelled by the key signature
# The dialog of menu-add-dynamic (F2.22f1, ADR-0066 AB1), with dialog-ok and dialog-cancel: its title,
# what to type, the field's name. Glossary: dynamic_actions.
dynamic-dialog-title = Dynamic
dynamic-dialog-message = Type a sign, such as mf or sfz, or words, such as più f. It goes at the start of the selection and applies to the whole instrument.
dynamic-dialog-label = Dynamic
# The dialog of menu-add-insert-bars (F2.22b1, ADR-0066 AH1), with dialog-ok and dialog-cancel: how
# many bars, where they go, and what shows under a number it cannot use. Glossary: insert_bars.
bars-dialog-title = Insert measures
bars-dialog-message = The new measures are empty on every staff.
bars-dialog-count = Number of measures
bars-dialog-place = Where
bars-dialog-before = Before the selection
bars-dialog-after = After the selection
bars-dialog-start = At the start of the score
bars-dialog-end = At the end of the score
bars-dialog-wrong = Type a number from 1 to { $most }.
# The dialogs of menu-add-time-signature and menu-add-group-beats (F2.22b2, ADR-0066 AH5-AH10), with
# dialog-ok and dialog-cancel. $number is the whole numerator (7), $meter what was typed (7/8).
# Glossary: group_beats.
meter-dialog-title = Time signature
meter-dialog-message = It holds from the start of the first selected measure to the next time signature, and the music in between is written again in the new measures.
meter-dialog-common = Common time signatures
# F2.22b4 (ADR-0066 AI3): the rows of C and the cut C, $name being one of the two names. Glossary:
# common_time.
meter-dialog-sign = { $meter }, { $name }
meter-common-time = common time
meter-cut-time = cut time
meter-dialog-meter = Time signature
meter-dialog-beats = Beat grouping
meter-dialog-keep = Keep the contents of the measures
meter-dialog-usual = Usual beats
meter-dialog-choose = Choose a grouping
meter-dialog-whole = { $number }, not grouped
meter-dialog-wrong = Type a time signature, such as 7/8, 3+2+2/8, C or C|.
meter-dialog-missing = Choose how the beats are grouped.
meter-dialog-later = The grouping can be changed later, measure by measure, with Group beats…
meter-dialog-total = Type groups that add up to { $meter }, such as 2+2+3 for 7/8.
beats-dialog-title = Group beats
beats-dialog-message = This changes how the beats of the selected measures are counted and beamed, not the time signature.
beats-dialog-section = As in the time signature
# The dialog of menu-format-bar-properties (F2.22b3, ADR-0066 AH11-AH12), with dialog-ok and
# dialog-cancel. $meter is the bar's time signature (4/4), $most the highest number.
# Glossary: bar_properties, pickup.
bar-dialog-title = Measure properties
bar-dialog-message = These change only the first selected measure, whose time signature is { $meter }.
bar-dialog-kind = Type of measure
bar-dialog-normal = Normal
bar-dialog-pickup = Pickup measure
bar-dialog-irregular = Incomplete or longer
bar-dialog-free = Free, without a time signature
bar-dialog-length = Actual length
bar-dialog-uncounted = Exclude from the measure count
bar-dialog-restart = Restart the numbering from
bar-dialog-wrong-length = Type a length, such as 1/4 or 5/8.
bar-dialog-wrong-pickup = A pickup measure is shorter than { $meter }.
bar-dialog-wrong-restart = Type a number from 0 to { $most }, or leave the field empty.
key-dialog-title = Key signature
key-dialog-message = The key holds from the start of the first selected measure to the next key change.
key-dialog-instruments = This is the key at concert pitch: transposing instruments show their own. Instruments with a key signature of their own keep it.
key-dialog-mode = Mode
key-dialog-major = Major
key-dialog-minor = Minor
key-dialog-keys = Key
# F2.22d1 (U7, U10): $count breaks added or removed. Glossary: layout_breaks.
score-break-system = { $count ->
        [one] System break added
       *[other] System breaks added
    }
score-break-page = { $count ->
        [one] Page break added
       *[other] Page breaks added
    }
score-break-removed = { $count ->
        [one] Break removed
       *[other] Breaks removed
    }
# F2.22a2a (choice J8): what the screen reader says entering and leaving note input; $duration
# is the duration of the next entry, read as score-duration reads a note's value.
score-note-input-on = Note input, { $duration }
score-note-input-off = Note input off
# F2.22c2a (precision M6): note input entered in a voice other than the first, and a voice chosen;
# $voice is its number (2 to 4 entering note input, 1 to 4 when chosen).
score-note-input-on-voice = Note input, voice { $voice }, { $duration }
score-note-input-voice = Voice { $voice }
# F2.22c2b (ADR-0066 M10, choice N5): what the screen reader says after X or the automatic
# stem direction; $count is the number of chords. Glossary: stem, stem_actions.
score-stems-up = { $count ->
        [one] Stem up
       *[other] Stems up
    }
score-stems-down = { $count ->
        [one] Stem down
       *[other] Stems down
    }
score-stems-flipped = Stems flipped
score-stems-auto = { $count ->
        [one] Automatic stem
       *[other] Automatic stems
    }
menu-help = Help
    .mnemonic = h
menu-help-contents = User guide
    .mnemonic = u
menu-help-about = About { app-name }
    .mnemonic = a

## macOS's own menus (F2.11e2, ADR-0048 AM9; glossary: mac_settings … mac_bring_all_to_front).
## Shown only in the system's menu bar on macOS: the application menu (Settings, Services, Hide,
## Hide Others, Show All, Quit) and the Window menu (Minimize, Zoom, Bring All to Front). The
## names are Apple's own in each language, so they match every other Mac program; { app-name }
## is the program's name, placed where the language wants it. No mnemonics: macOS has none.

menu-mac-settings = Settings…
menu-mac-services = Services
menu-mac-hide = Hide { app-name }
menu-mac-hide-others = Hide Others
menu-mac-show-all = Show All
menu-mac-quit = Quit { app-name }
menu-mac-window = Window
menu-mac-minimize = Minimize
menu-mac-zoom = Zoom
menu-mac-bring-all-to-front = Bring All to Front

## Our title bar's window buttons (F2.11b2, ADR-0049 TB10; glossary: window_close …
## window_minimize). Drawn only where the system draws no frame (GNOME on Wayland), so the names
## are GTK's own; they are what assistive technologies read and the buttons' tooltips.
## "restore" is the Maximise button's name while the window is maximised.

window-close = Close
window-maximize = Maximize
window-restore = Restore
window-minimize = Minimize

## Keys' names in shortcuts, as menus write them next to an item, joined by "+" (glossary:
## key_ctrl … key_numpad; ADR-0048 AM12, F2.11d2a). $number is a function key's number (1–24),
## $digit a digit of the numeric keypad (0–9).

key-ctrl = Ctrl
key-shift = Shift
key-alt = Alt
key-super = Super
key-windows = Win
key-enter = Enter
key-escape = Esc
key-tab = Tab
key-space = Space
key-backspace = Backspace
key-delete = Del
key-insert = Ins
key-home = Home
key-end = End
key-page-up = PgUp
key-page-down = PgDn
key-left = Left
key-right = Right
key-up = Up
key-down = Down
key-menu = Menu
key-function = F{ $number }
key-numpad = Num { $digit }

## Status bar (glossary: measure). $count is the number of selected measures.

status-measures-selected =
    { $count ->
        [one] { $count } measure selected
       *[other] { $count } measures selected
    }

## Dialog buttons (glossary: restore_defaults, ok, cancel, dialog_close)

dialog-restore-defaults = Restore defaults
dialog-ok = OK
dialog-cancel = Cancel
dialog-close = Close

## The About dialog (F2.12a3b, ADR-0050 DG10; glossary: about, version, license, source_code,
## bundled_fonts, all_rights_reserved, logo). Its title is menu-help-about. $version is the
## program's version ("0.0.0"), $url the source repository's address; the fonts' and the
## licences' names are proper names and stay in English.

about-version = Version { $version }
about-license = Free software under the GNU General Public License, version 3 or later.
about-logo-notice = The logo is © 2026 Emanuele Rainoldi, all rights reserved: it is not covered by that license.
about-source = Source code: { $url }
about-fonts = Bundled fonts: Inter, Bravura and JetBrains Mono, under the SIL Open Font License 1.1.
about-logo = { app-name } logo

## The Preferences (F2.12a4a, ADR-0050 DG8–DG9; glossary: preferences, preferences_section,
## appearance, theme, theme_mode, system_mode, light, dark, blinking_cursor, theme_pairs). The
## title has no ellipsis (the menu item has one). The pairs' names are the ten built-in themes
## of ADR-0037 T1, translated where they are common words (owner's choice 8 of F2.12a4a).

prefs-title = Preferences
prefs-sections = Sections
prefs-section-appearance = Appearance
prefs-theme = Theme
prefs-mode = Mode
prefs-mode-system = System
prefs-mode-light = Light
prefs-mode-dark = Dark
# The score's paper (ADR-0062, F2.21c1; glossary: score_paper_ink, score_paper_choice): which
# colours the page of the score takes, apart from the Mode. The values agree with "paper"
# (light paper, dark paper); the last one makes the page follow the Mode.
prefs-paper = Score paper
prefs-paper-light = Light
prefs-paper-dark = Dark
prefs-paper-theme = Follow theme
prefs-caret-blink = Blinking cursor
theme-absolute = Absolute
theme-graphite = Graphite
theme-signal = Signal
theme-parchment = Parchment
theme-slate = Slate
theme-studio = Studio
theme-forest = Forest
theme-lagoon = Lagoon
theme-nocturne = Nocturne
theme-snow = Snow

## The Preferences' Language and Keyboard sections (F2.12a4b1; glossary: language, keyboard,
## system_language, fine_adjustment, language_names). The languages' names are each written in
## its own language, the same in every catalogue (owner's choice 1 of F2.12a4b1). A new language
## applies at once (F2.13, ADR-0053); *System language* names, in brackets, the language the
## system's languages give ($language: one of the six names below, as written there).

prefs-section-language = Language
prefs-section-keyboard = Keyboard
prefs-language = Language
prefs-language-system = System language ({ $language })
prefs-fine-modifier = Fine adjustment
language-en-us = English (US)
language-en-gb = English (UK)
language-it = Italiano
language-fr = Français
language-de = Deutsch
language-es = Español

## The Preferences' Playback section (F2.12a4b2, ADR-0050 DG9, ADR-0027 §14–§15; glossary:
## playback, articulation_accents, dynamic_accents, changes_of_level, soft_accent, stress,
## accent, marcato, unstress). The dynamic marks are written as in the score, the same in every
## language. $value is a number already written with its sign ("+22", "−7") or a whole number of
## milliseconds; the space before "ms" is a no-break space.

prefs-section-playback = Playback
prefs-playback-intro = How accents and dynamic marks are played. These values are personal: they apply to every project.
prefs-playback-articulations = Articulation accents
prefs-playback-dynamic-accents = Dynamic accents
prefs-playback-changes = Changes of level
prefs-playback-louder = Louder by
prefs-playback-back = Back in
prefs-playback-held = Held for
prefs-playback-change = Change in
prefs-playback-ms = { $value } ms
prefs-playback-step = { $value }
articulation-soft-accent = Soft accent
articulation-stress = Stress
articulation-accent = Accent
articulation-marcato = Marcato
articulation-unstress = Unstress
dynamic-rf = rf, rfz
dynamic-sf = sf, sfz, fz
dynamic-sffz = sffz
dynamic-fp = fp
dynamic-sfp = sfp, sfpp
dynamic-pf = pf

## The file choosers (F2.12a5a, ADR-0050 DG4; glossary: project, untitled, open, save_as). The
## filter names the project files; the titles are the choosers' own (some systems do not show
## them). file-untitled is the name proposed for a project never saved, without the extension
## (the program adds ".orchestra"). The error comes only on Linux, when the desktop offers no
## file chooser: the packages' names are not translated.

file-untitled = Untitled
file-filter-project = { app-name } project
file-open-title = Open project
file-save-title = Save project as
file-chooser-unavailable-title = Files can't be chosen
file-chooser-unavailable-message = { app-name } uses the desktop's own window for choosing files, and no service of the desktop provides it. It needs the xdg-desktop-portal package together with the one for the desktop in use (for example xdg-desktop-portal-kde or xdg-desktop-portal-gnome).

## The open project (F2.12a5b, ADR-0050 DG5; glossary: project, untitled, save, dont_save,
## replace). $name is the project's name: its file's name without ".orchestra", or file-untitled
## for a project never saved; $file is a file's whole name ("Song.orchestra"). The window title
## puts the name before the program's; while the project has unsaved changes it starts with a
## bullet and a space, the same mark in every language. The question about unsaved changes comes
## before New, Open and closing; its three buttons are dialog-save, dialog-dont-save and
## dialog-cancel. The question about replacing comes when the program added ".orchestra" to the
## name typed and a file with that name exists. The errors' titles name the file; their messages
## are shown under them, with the file's path, and for a save with project-save-error-kept.

window-title = { $name } — { app-name }
window-title-modified = • { $name } — { app-name }
project-save-changes-title = Save the changes to “{ $name }”?
project-save-changes-message = Your changes will be lost if you don't save them.
dialog-save = Save
dialog-dont-save = Don't save
project-replace-title = “{ $file }” already exists. Do you want to replace it?
project-replace-message = Replacing it will overwrite its contents.
dialog-replace = Replace
project-new-error-title = A new project can't be created
project-new-error-message = This is a mistake in { app-name }: please report it.
project-open-error-title = “{ $file }” can't be opened
project-open-error-not-found = The file doesn't exist or can't be reached at the moment.
project-open-error-permission = { app-name } isn't allowed to read this file.
project-open-error-read = The file could not be read.
project-open-error-too-large = The file is larger than { app-name } can open.
project-open-error-not-project = The file isn't an { app-name } project.
project-open-error-newer = The project was saved with a newer version of { app-name }. Install the latest version to open it.
project-open-error-damaged = The file is damaged: part of it can't be read as an { app-name } project.
project-save-error-title = “{ $file }” can't be saved
project-save-error-permission = { app-name } isn't allowed to write this file or its folder.
project-save-error-full = There isn't enough space on the disk.
project-save-error-write = The file could not be written.
project-save-error-internal = The project could not be prepared for saving. This is a mistake in { app-name }: please report it.
project-save-error-kept = The file that was already there, if any, has been left as it was.

## Recovery after a crash (F2.14b2a, ADR-0054 AR6; glossary: recover, discard, later,
## automatic_save, untitled). The question comes at start-up when { app-name } ended without
## closing normally (a crash, or the process was killed) after saving a copy of the open project
## automatically. $name is the project's name, as in the questions above (file-untitled for a
## project never saved); $file is the user's file's whole name ("Song.orchestra"). recovery-age-*
## is the question's first detail: how long ago the copy was made, $count a whole number of
## minutes, hours or days (rounded down). recovery-original-changed is a second detail, shown when
## the user's file was saved after the copy. Its buttons are dialog-recover, dialog-discard and
## dialog-later (which leaves the copy for the next start). When the copy can't be read, the
## error's message is recovery-unreadable-damaged, recovery-unreadable-newer or one of
## project-open-error-not-found, -permission, -read, followed by recovery-unreadable-choice,
## with dialog-discard and dialog-later. When Discard can't remove the copy, the error's message
## is followed by recovery-discard-error-again, with dialog-ok.

recovery-title = Recover unsaved changes?
recovery-message = { app-name } closed unexpectedly. Do you want to recover the unsaved changes to “{ $name }”?
recovery-age-now = Saved automatically less than a minute ago.
recovery-age-minutes = { $count ->
    [one] Saved automatically { $count } minute ago.
   *[other] Saved automatically { $count } minutes ago.
}
recovery-age-hours = { $count ->
    [one] Saved automatically { $count } hour ago.
   *[other] Saved automatically { $count } hours ago.
}
recovery-age-days = { $count ->
    [one] Saved automatically { $count } day ago.
   *[other] Saved automatically { $count } days ago.
}
recovery-original-changed = “{ $file }” has been saved since then.
dialog-recover = Recover
dialog-discard = Discard
dialog-later = Later
recovery-unreadable-title = The unsaved changes can't be recovered
recovery-unreadable-damaged = The copy saved automatically is damaged.
recovery-unreadable-newer = The copy was saved by a newer version of { app-name }. Install the latest version to recover it.
recovery-unreadable-choice = Discard the copy, or choose Later to be asked again the next time { app-name } starts.
recovery-discard-error-title = The unsaved changes can't be discarded
recovery-discard-error-permission = { app-name } isn't allowed to remove the copy saved automatically.
recovery-discard-error-other = The copy saved automatically could not be removed.
recovery-discard-error-again = You'll be asked about it again the next time { app-name } starts.

## The automatic save (ADR-0054 AR2, AR4, AR7; F2.14b2b). The Preferences' Saving section:
## prefs-section-saving names it in the list of sections; prefs-saving-intro is a muted sentence
## at its top; prefs-autosave is the switch; prefs-autosave-every is written above the slider and
## follows it ($count, from 1 to 60: a plural); prefs-autosave-interval is the slider's name for
## screen readers; prefs-saving-folder is written above the folder's path. When automatic saving is
## not available, autosave-unavailable-title is written instead, with one reason under it
## (autosave-unavailable-none, autosave-permission, autosave-unavailable-folder, or the save error
## project-save-error-full), and the controls are disabled.
## The same title and reason open an information dialog at start-up, followed by
## autosave-unavailable-effect and the folder's path, with dialog-ok.
## When a copy fails, the error dialog autosave-error-title says why (autosave-permission,
## autosave-error-write, or project-save-error-full / project-save-error-internal), followed by
## autosave-error-kept and the folder's path, with dialog-ok. "Save" is the File menu's command.

prefs-section-saving = Saving
prefs-saving-intro = While a project has unsaved changes, { app-name } keeps a copy of it, so you can recover your work if the program closes unexpectedly. The copy never replaces your file.
prefs-autosave = Save automatically
prefs-autosave-every = { $count ->
    [one] Save a copy every minute
   *[other] Save a copy every { $count } minutes
}
prefs-autosave-interval = Interval between copies
prefs-saving-folder = The copies are kept in this folder:
autosave-unavailable-title = Automatic saving isn't available
autosave-unavailable-none = This system doesn't name a folder where { app-name } can keep its recovery copies.
autosave-unavailable-folder = { app-name } couldn't use the folder for its recovery copies.
autosave-permission = { app-name } isn't allowed to write in the folder for its recovery copies.
autosave-unavailable-effect = If { app-name } closes unexpectedly, unsaved changes can't be recovered. Save works as usual.
autosave-error-title = Your work couldn't be saved automatically
autosave-error-write = The recovery copy couldn't be written.
autosave-error-kept = Your work isn't lost: you can still save it with Save. This message won't appear again until saving automatically works again.

## The shortcut editor in the Preferences' Keyboard section (F2.12c1, ADR-0048 AM7; glossary:
## shortcut, command, reassign, add, remove, search, restore_defaults, key_escape). $command and
## $owner are commands' names as the menus write them ("Save as…" keeps its ellipsis); $shortcut is a
## shortcut written as the menus write it ("Ctrl+Shift+S", "⇧⌘S"); $search is what the user typed in
## the search field. prefs-shortcut-capture is shown inside the box that waits for the keys;
## prefs-shortcut-fixed under it when a key that cannot be assigned is pressed. The two questions
## come when the shortcut, or a default being restored, belongs to another command; their button
## is dialog-reassign, with dialog-cancel.

prefs-shortcuts = Shortcuts
prefs-shortcuts-search = Search commands
prefs-shortcuts-commands = Commands
prefs-shortcuts-no-match = No command matches “{ $search }”.
prefs-shortcuts-of = Shortcuts of “{ $command }”
prefs-shortcuts-none = No shortcut
prefs-shortcut-add = Add…
prefs-shortcut-remove = Remove
prefs-shortcuts-restore-all = Restore all shortcuts
prefs-shortcut-capture = Press the shortcut, or Esc to cancel
prefs-shortcut-capture-name = New shortcut for “{ $command }”
prefs-shortcut-fixed = { $shortcut } can't be assigned: moving around the program, the menus or the system use it.
prefs-shortcut-conflict-title = { $shortcut } is already assigned to “{ $owner }”
prefs-shortcut-conflict-message = Assign it to “{ $command }” instead? “{ $owner }” will no longer have it.
prefs-shortcut-restore-conflict-title = Some default shortcuts of “{ $command }” are assigned to other commands
prefs-shortcut-restore-conflict-message = Give them back to “{ $command }”? The other commands will no longer have them.
dialog-reassign = Reassign

## Importing and exporting the shortcuts (F2.12c2, ADR-0051; glossary: import, export, shortcut,
## replace). $file is a file's whole name ("Mine.orchestra-shortcuts"); $count a number of entries.
## file-shortcuts-name is the name proposed when exporting, without the extension (the program adds
## ".orchestra-shortcuts"). The question comes before an import replaces shortcuts the user had
## changed (buttons: dialog-replace, dialog-cancel). The report comes after an import when some
## entries of the file could not be used. The errors' other messages are those of the project's
## (project-open-error-*, project-save-error-*).

prefs-shortcuts-import = Import…
prefs-shortcuts-export = Export…
file-filter-shortcuts = { app-name } shortcuts
file-import-shortcuts-title = Import shortcuts
file-export-shortcuts-title = Export shortcuts
file-shortcuts-name = Shortcuts
prefs-shortcuts-import-question-title = Replace your shortcuts with those of “{ $file }”?
prefs-shortcuts-import-question-message = The shortcuts you changed will be lost.
prefs-shortcuts-imported-title = Shortcuts imported
prefs-shortcuts-imported-unused = Entries of “{ $file }” not used: { $count }
prefs-shortcuts-import-error-title = “{ $file }” can't be imported
prefs-shortcuts-import-error-not-shortcuts = The file isn't an { app-name } shortcut file.
prefs-shortcuts-import-error-newer = The file was saved with a newer version of { app-name }. Install the latest version to import it.
prefs-shortcuts-import-error-damaged = The file is damaged: it can't be read as { app-name } shortcuts.
prefs-shortcuts-export-error-title = “{ $file }” can't be exported

## The theme editor in the Preferences' Appearance section (F2.12b1, ADR-0037 T7–T8; glossary:
## theme_color_names, accent_color, duplicate, delete, color, readability). The colour names
## are those of the theme's tokens, as the editor lists them; the user picks a value for each.
## $name is a theme's name; $color and $background are colour names (theme-color-*). The editing
## notes name the Mode control and its values (prefs-mode, prefs-mode-light, prefs-mode-dark):
## keep them identical.
## The readability warnings (owner's choices of 2026-11-26): plain words, no numbers. A warning
## is up to three sentences, each its own message, shown one after the other with a space:
## prefs-theme-readability-problem says how hard $color is to see on $background (both names of
## rows of the editor, so the user finds them). $kind is "text" (letters) or "graphic" (a line or
## a shape: borders, the focus ring, a switch that is on); $severity is "invisible" (almost
## invisible), "hard" (hard to read, or to make out for graphics) or "weak" (readable, but not
## well enough for people who do not see well; text only).
## prefs-theme-readability-same says that $culprit (the colour to fix) has the same problem with
## $count other colours (1 or more).
## prefs-theme-readability-advice says what to do with $culprit: $advice is "change" (make it
## lighter or darker, $direction "lighter" or "darker"), "either" (the same, or make $partner, the
## other colour, lighter or darker: $partner-direction) or "restore" (no lighter or darker colour
## is enough: press the row's Restore button, prefs-theme-restore). Say "the colour" before each
## name, so that adjectives agree with "colour" and not with the name (which may be plural).
## Address the user as the rest of the catalogue does.

prefs-theme-duplicate = Duplicate
prefs-theme-delete = Delete
prefs-theme-name = Name
prefs-theme-copy-name = { $name } (copy)
prefs-theme-colors = Colors
prefs-theme-builtin = Built-in themes can't be changed: duplicate one to make a theme of your own.
prefs-theme-editing-light = These are the colors of the light half. To change the dark half, choose Dark in Mode.
prefs-theme-editing-dark = These are the colors of the dark half. To change the light half, choose Light in Mode.
prefs-theme-restore = Restore
prefs-theme-value-name = Value of “{ $color }”
prefs-theme-readability = Readability
prefs-theme-readability-ok = Every text and control is easy to read.
prefs-theme-readability-problem =
    { $kind ->
        [graphic]
            { $severity ->
                [invisible] The color “{ $color }” is almost invisible on “{ $background }”.
               *[hard] The color “{ $color }” is hard to make out on “{ $background }”.
            }
       *[text]
            { $severity ->
                [invisible] The color “{ $color }” is almost invisible on “{ $background }”.
                [hard] The color “{ $color }” is hard to read on “{ $background }”.
               *[weak] The color “{ $color }” can be read on “{ $background }”, but not well enough for people who don't see well.
            }
    }
prefs-theme-readability-same =
    { $count ->
        [one] The color “{ $culprit }” has the same problem with one other color.
       *[other] The color “{ $culprit }” has the same problem with { $count } other colors.
    }
prefs-theme-readability-advice =
    { $advice ->
        [either]
            { $direction ->
                [lighter]
                    { $partner-direction ->
                        [lighter] Make the color “{ $culprit }” lighter, or make the color “{ $partner }” lighter.
                       *[darker] Make the color “{ $culprit }” lighter, or make the color “{ $partner }” darker.
                    }
               *[darker]
                    { $partner-direction ->
                        [lighter] Make the color “{ $culprit }” darker, or make the color “{ $partner }” lighter.
                       *[darker] Make the color “{ $culprit }” darker, or make the color “{ $partner }” darker.
                    }
            }
        [restore] No lighter or darker color in place of “{ $culprit }” is enough: press “{ prefs-theme-restore }” on its row.
       *[change]
            { $direction ->
                [lighter] Make the color “{ $culprit }” lighter.
               *[darker] Make the color “{ $culprit }” darker.
            }
    }
## The text, lines and density rows (F2.12b2a; glossary: text_size, font_roles, equal_width_digits,
## theme_lines, density). Plain words, not designers' terms: "Rounded corners" rather than
## "corner radius". prefs-theme-pixels writes a value in pixels and prefs-theme-percent a
## percentage, $value a whole number; follow the language's habit for the space before "%" (a
## no-break space where there is one). The family names other than Inter and JetBrains Mono (the
## fonts' own names, never translated) describe Inter with digits of the same width, for numbers
## that change in place.

prefs-theme-text = Text
prefs-theme-text-size = Text size
prefs-theme-family-ui = Interface font
prefs-theme-family-numeric = Font for numbers
prefs-theme-family-code = Font for file paths and details
prefs-theme-family-inter = Inter
prefs-theme-family-inter-tabular = Inter, equal-width digits
prefs-theme-family-mono = JetBrains Mono
prefs-theme-lines = Lines, corners and shadows
prefs-theme-shape-corners = Rounded corners
prefs-theme-shape-lines = Line thickness
prefs-theme-shape-focus = Focus decoration thickness
prefs-theme-shape-shadow-blur = Shadow blur
prefs-theme-shape-shadow-distance = Shadow distance
prefs-theme-shape-dialog-frame = Dialog frame thickness
prefs-theme-density = Density
prefs-theme-density-comfortable = Comfortable
prefs-theme-density-compact = Compact
prefs-theme-pixels = { $value } px
prefs-theme-percent = { $value }%
## Theme files (F2.12b2b, ADR-0052; glossary: import, export, theme). As the shortcut files' texts
## above: file-filter-themes names the file type in the system's chooser; the error texts follow
## the project's and the shortcuts' wording. $file is a file's whole name, $count a number of
## entries.

prefs-theme-import = Import…
prefs-theme-export = Export…
file-filter-themes = { app-name } themes
file-import-theme-title = Import a theme
file-export-theme-title = Export the theme
prefs-theme-imported-title = Theme imported
prefs-theme-imported-unused = Entries of “{ $file }” not used: { $count }
prefs-theme-import-error-title = “{ $file }” can't be imported
prefs-theme-import-error-not-theme = The file isn't an { app-name } theme file.
prefs-theme-import-error-newer = The file was saved with a newer version of { app-name }. Install the latest version to import it.
prefs-theme-import-error-damaged = The file is damaged: it can't be read as an { app-name } theme.
prefs-theme-export-error-title = “{ $file }” can't be exported
## The colour picker in the theme editor (F2.12b3b; glossary: color_picker_parts). prefs-theme-choose
## names the swatch button that opens the picker, $color the colour's name (a row of the editor).
## The three parts are named for screen readers, in plain words: the square (intensity, i.e.
## saturation, and brightness), the strip of hues, the strip of transparency.

prefs-theme-choose = Choose the color “{ $color }”
prefs-theme-picker-square = Intensity and brightness
prefs-theme-picker-hue = Hue
prefs-theme-picker-alpha = Transparency
prefs-theme-delete-title = Delete the theme “{ $name }”?
prefs-theme-delete-message = Its colors will be lost.
dialog-delete = Delete
theme-color-surface = Window background
theme-color-surface-raised = Panel background
theme-color-surface-sunken = Field background
theme-color-surface-overlay = Menu and dialog background
theme-color-border = Borders and separators
theme-color-control-border = Control borders
theme-color-text = Normal text
theme-color-text-muted = Secondary text
theme-color-text-disabled = Disabled text
theme-color-accent = Accent color
theme-color-accent-hover = Accent color under the pointer
theme-color-accent-pressed = Accent color when pressed
theme-color-on-accent = Text on the accent color
theme-color-accent-text = Text in the accent color
theme-color-control = Button background
theme-color-control-hover = Button background under the pointer
theme-color-control-pressed = Button background when pressed
theme-color-selection = Selection background
theme-color-on-selection = Selected text
theme-color-focus = Focus decoration
theme-color-error = Errors
theme-color-warning = Warnings
theme-color-success = Success
theme-color-shadow = Shadow
theme-color-paper = Score paper
theme-color-ink = Score ink
theme-color-ink-selected = Score selection
theme-color-selection-fill = Score selection background

## The notation view (F2.21a2, ADR-0061 NV6): the name assistive technologies give the score, and
## the description read after it, the number of pages ($count, a whole number from 1).
score-view = Score
score-view-pages =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }
# Since F2.21c2a (ADR-0063 SL5), with what is selected: $selected objects (a whole number from
# 1; glossary: selected_items), or a range of $bars bars on $staves staves (glossary: measure,
# staff). One message each, so every language builds its own sentence.
score-view-pages-objects =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }, { $selected ->
        [one] { $selected } item selected
       *[other] { $selected } items selected
    }
score-view-pages-range =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }, { $bars ->
        [one] { $bars } measure
       *[other] { $bars } measures
    } selected on { $staves ->
        [one] { $staves } staff
       *[other] { $staves } staves
    }
# F2.21c2b2a (ADR-0065): what the screen reader says about the selection. Each message is one
# segment of the sentence; the program joins the segments with score-reading-separator. What
# changes comes first: the pitch ($step c–b; $alter natural, sharp, flat, double-…, triple-…;
# $octave scientific, 4 = middle C) or the rest, and the value ($value maxima, longa, breve,
# whole, half, quarter, eighth, sixteenth, thirty-second, sixty-fourth, hundred-twenty-eighth,
# two-hundred-fifty-sixth, five-hundred-twelfth, thousand-twenty-fourth; $dots 0–4); then the
# facts that hold; then the bar ($number as printed, "8a" in a lettered volta), the beat ($beat
# from 1; $num/$den the fraction of the beat when the event does not start on one) and the staff
# ($instrument is the user's name for it). Glossary: pitch_names, note_value_names, rest_names,
# dotted_note, beat, chord, triplet, whole_bar_rest, score_reading.
score-reading-separator = {", "}
score-reading-objects =
    { $count ->
        [one] { $count } item selected
       *[other] { $count } items selected
    }
score-pitch =
    { $step ->
        [c] C
        [d] D
        [e] E
        [f] F
        [g] G
        [a] A
       *[b] B
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}sharp{" "}
        [flat] {" "}flat{" "}
        [double-sharp] {" "}double sharp{" "}
        [double-flat] {" "}double flat{" "}
        [triple-sharp] {" "}triple sharp{" "}
        [triple-flat] {" "}triple flat{" "}
    }{ $octave }
score-pitch-microtonal =
    { $step ->
        [c] C
        [d] D
        [e] E
        [f] F
        [g] G
        [a] A
       *[b] B
    }{ $octave } { $direction ->
        [down] minus
       *[up] plus
    } { $num }/{ $den } tone
score-duration =
    { $dots ->
        [1] dotted{" "}
        [2] double-dotted{" "}
        [3] triple-dotted{" "}
        [4] quadruple-dotted{" "}
       *[0] {""}
    }{ $value ->
        [maxima] maxima
        [longa] longa
        [breve] double whole note
        [whole] whole note
        [half] half note
       *[quarter] quarter note
        [eighth] eighth note
        [sixteenth] sixteenth note
        [thirty-second] thirty-second note
        [sixty-fourth] sixty-fourth note
        [hundred-twenty-eighth] hundred twenty-eighth note
        [two-hundred-fifty-sixth] two hundred fifty-sixth note
        [five-hundred-twelfth] five hundred twelfth note
        [thousand-twenty-fourth] thousand twenty-fourth note
    }
score-rest =
    { $dots ->
        [1] dotted{" "}
        [2] double-dotted{" "}
        [3] triple-dotted{" "}
        [4] quadruple-dotted{" "}
       *[0] {""}
    }{ $value ->
        [maxima] maxima rest
        [longa] longa rest
        [breve] double whole rest
        [whole] whole rest
        [half] half rest
       *[quarter] quarter rest
        [eighth] eighth rest
        [sixteenth] sixteenth rest
        [thirty-second] thirty-second rest
        [sixty-fourth] sixty-fourth rest
        [hundred-twenty-eighth] hundred twenty-eighth rest
        [two-hundred-fifty-sixth] two hundred fifty-sixth rest
        [five-hundred-twelfth] five hundred twelfth rest
        [thousand-twenty-fourth] thousand twenty-fourth rest
    }
score-rest-whole-bar =
    full-measure rest
score-reading-chord =
    { $count ->
        [one] chord of { $count } note
       *[other] chord of { $count } notes
    }
score-reading-note-of =
    note { $index } of { $count }
score-reading-tied =
    tied
score-reading-let-ring =
    let ring
score-reading-grace =
    { $kind ->
        [acciaccatura] acciaccatura
       *[appoggiatura] appoggiatura
    }
score-reading-voice =
    voice { $number }
score-reading-tuplet =
    { $kind ->
        [triplet] triplet
       *[other] tuplet { $actual }:{ $normal }
    }
score-reading-bar =
    measure { $number }
score-reading-bar-unnumbered =
    unnumbered measure
score-reading-unnumbered =
    unnumbered
score-reading-beat =
    beat { $beat }
score-reading-beat-between =
    beat { $beat } and { $num }/{ $den }
score-reading-staff =
    { $instrument }
score-reading-staff-of =
    { $instrument }, staff { $staff }
score-reading-range =
    { $bars ->
        [one] { $bars } measure
       *[other] { $bars } measures
    } selected on { $staves ->
        [one] { $staves } staff
       *[other] { $staves } staves
    }, { $bars ->
        [one] measure { $from }
       *[other] from measure { $from } to { $to }
    }, { $staves ->
        [one] { $first }
       *[other] from { $first } to { $last }
    }
# F2.21c2b2b (ADR-0065 RD9): what the screen reader says about the other objects. Same shape as
# a note's: what it is, then where ($place is an already read "measure 4, beat 1" or "beat 1";
# $what says which it starts with, bar or beat, for the languages whose preposition agrees with
# it), then whose. $clef, $kind, $mode, $mark select a name; $text is a dynamic's own text;
# $first and $last are instruments' names. Glossary: clef_names, key_names, barline_kinds,
# dynamic_words, hairpin, ottava_lines, group_brackets, slur.
score-reading-barline =
    { $kind ->
       *[single] barline
        [double] double barline
        [final] final barline
        [repeat-start] start repeat barline
        [repeat-end] end repeat barline
        [repeat-both] end and start repeat barline
    }
# F2.22b3 (ADR-0066 AH14): after the name of one selected bar, what its + or - shows.
score-reading-bar-more = fuller than its time signature
score-reading-bar-less = shorter than its time signature
score-reading-bar-end = end of { $bar }
# F2.22d3: a bar-repeat sign, then the bar it repeats ($bar is score-reading-bar). Glossary: bar_repeat.
# $bars is 1, 2 or 4, the bars the sign repeats (F2.22g); $bar is then score-reading-bars.
score-reading-bar-repeat =
    { $bars ->
       *[1] measure repeat
        [2] two-measure repeat
        [4] four-measure repeat
    }
score-reading-bar-repeat-source =
    { $bars ->
       *[other] repeats { $bar }
    }
score-reading-bars =
    { $bars ->
        [2] measures { $from } and { $to }
       *[other] measures { $from } to { $to }
    }
score-reading-clef =
    { $clef ->
       *[treble] treble clef
        [treble-8vb] treble clef ottava bassa
        [treble-8va] treble clef ottava alta
        [treble-15mb] treble clef quindicesima bassa
        [treble-15ma] treble clef quindicesima alta
        [french-violin] French violin clef
        [bass] bass clef
        [bass-8vb] bass clef ottava bassa
        [bass-8va] bass clef ottava alta
        [baritone-f] baritone clef (F clef)
        [sub-bass] subbass clef
        [soprano] soprano clef
        [mezzo-soprano] mezzo-soprano clef
        [alto] alto clef
        [tenor] tenor clef
        [baritone-c] baritone clef (C clef)
        [percussion] percussion clef
    }
score-reading-clef-other = { $sign ->
        [g] G
        [f] F
       *[c] C
    } clef, line { $line }
score-reading-key-signature = key signature
score-key =
    { $step ->
       *[c] C
        [d] D
        [e] E
        [f] F
        [g] G
        [a] A
        [b] B
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}sharp
        [flat] {" "}flat
        [double-sharp] {" "}double sharp
        [double-flat] {" "}double flat
        [triple-sharp] {" "}triple sharp
        [triple-flat] {" "}triple flat
    } { $mode ->
       *[major] major
        [minor] minor
        [dorian] Dorian
        [phrygian] Phrygian
        [lydian] Lydian
        [mixolydian] Mixolydian
        [locrian] Locrian
        [none] {""}
    }
score-reading-key-accidentals =
    { $kind ->
        [sharps] { $count ->
            [one] { $count } sharp
           *[other] { $count } sharps
        }
        [flats] { $count ->
            [one] { $count } flat
           *[other] { $count } flats
        }
       *[none] no sharps or flats
    }
score-reading-key-none = no key signature
score-reading-key-follow = key signature of the score
score-reading-dynamic =
    dynamic { $mark ->
        [pppppp] p p p p p p
        [ppppp] p p p p p
        [pppp] p p p p
        [ppp] pianississimo
        [pp] pianissimo
        [p] piano
        [mp] mezzo piano
        [mf] mezzo forte
        [f] forte
        [ff] fortissimo
        [fff] fortississimo
        [ffff] f f f f
        [fffff] f f f f f
        [ffffff] f f f f f f
        [sf] sforzando
        [sfz] sforzato
        [sffz] sforzatissimo
        [fz] forzando
        [rf] rinforzando
        [rfz] rinforzato
        [fp] forte piano
        [sfp] sforzando piano
        [sfpp] sforzando pianissimo
        [pf] poco forte
        [niente] niente
       *[other] { $text }
    }
score-reading-hairpin =
    { $style ->
        [text] { $kind ->
            [diminuendo] diminuendo (text)
           *[crescendo] crescendo (text)
        }
       *[wedge] { $kind ->
            [diminuendo] diminuendo hairpin
           *[crescendo] crescendo hairpin
        }
    }{ $niente ->
        [yes] { $kind ->
            [diminuendo] {" "}al niente
           *[crescendo] {" "}dal niente
        }
       *[no] {""}
    }
score-reading-slur = slur
score-reading-ottava =
    { $kind ->
       *[ottava-alta] ottava alta
        [ottava-bassa] ottava bassa
        [quindicesima-alta] quindicesima alta
        [quindicesima-bassa] quindicesima bassa
        [ventiduesima-alta] ventiduesima alta
        [ventiduesima-bassa] ventiduesima bassa
    }
score-reading-group =
    { $kind ->
       *[bracket] bracket
        [sub-bracket] sub-bracket
    }
score-reading-group-span =
    { $same ->
        [yes] { $first }
       *[no] from { $first } to { $last }
    }
score-reading-from =
    { $what ->
        [beat] from { $place }
       *[bar] from { $place }
    }
score-reading-to =
    { $what ->
        [beat] to { $place }
       *[bar] to { $place }
    }
