# SPDX-License-Identifier: GPL-3.0-or-later
#
# Orchestra interface messages — German. Terminology: crates/i18n/glossary.toml.

## Application

app-name = Orchestra

## Main menu

menu-file = Datei
    .mnemonic = d
menu-file-new = Neu
    .mnemonic = n
menu-file-open = Öffnen…
    .mnemonic = ö
menu-file-save = Speichern
    .mnemonic = s
menu-file-save-as = Speichern unter…
    .mnemonic = u
menu-file-quit = Beenden
    .mnemonic = b
menu-edit = Bearbeiten
    .mnemonic = b
menu-edit-undo = Rückgängig
    .mnemonic = r
menu-edit-redo = Wiederherstellen
    .mnemonic = w
menu-edit-cut = Ausschneiden
    .mnemonic = a
menu-edit-copy = Kopieren
    .mnemonic = k
menu-edit-paste = Einfügen
    .mnemonic = i
# F2C.01b (ADR-0070 CP10, AO5): the selection written again right after itself. Glossary: repeat_selection.
menu-edit-repeat-selection = Auswahl wiederholen
    .mnemonic = u
menu-edit-delete = Löschen
    .mnemonic = s
# F2.22b1 (ADR-0066 AH3): the bars themselves go, on every staff. Glossary: insert_bars.
menu-edit-delete-bars = Ausgewählte Takte löschen
    .mnemonic = t
menu-edit-select-all = Alles auswählen
    .mnemonic = l
# F2.22f2 (ADR-0066 AB10): the next name of the same sound (C sharp, D flat). Glossary: next_spelling.
menu-edit-next-spelling = Enharmonische Schreibweise wechseln
    .mnemonic = h
menu-edit-respell = Enharmonische Schreibweise nach Tonart
    .mnemonic = n
menu-edit-preferences = Einstellungen…
    .mnemonic = e
menu-view = Ansicht
    .mnemonic = a
menu-view-full-screen = Vollbild
    .mnemonic = v
menu-view-zoom-in = Vergrößern
    .mnemonic = g
menu-view-zoom-out = Verkleinern
    .mnemonic = k
menu-view-actual-size = Tatsächliche Größe
    .mnemonic = t
# F2.22d2a (ADR-0066 V1, V2): what is written on the selection. Glossary: menu_add, tuplet,
# plain_values, ottava_actions.
menu-add = Hinzufügen
    .mnemonic = i
menu-add-instruments = Instrumente…
    .mnemonic = i
# F2.22b1 (ADR-0066 AH1): empty bars put in. Glossary: insert_bars.
menu-add-bars = Takte
    .mnemonic = k
menu-add-insert-bar = Einen Takt davor einfügen
    .mnemonic = d
menu-add-insert-bars = Takte einfügen…
    .mnemonic = t
menu-add-append-bar = Einen Takt am Ende hinzufügen
    .mnemonic = e
menu-add-tuplets = N-tolen
    .mnemonic = n
menu-add-plain-values = In normale Noten umwandeln
    .mnemonic = i
# F2.22f1 (ADR-0066 AB1, AB5): dynamics and hairpins on the selection. The signs are written as in the
# score, with the word they stand for, the same in every language. Glossary: dynamics, hairpin,
# dynamic_words, dynamic_actions.
menu-add-dynamics = Dynamik
    .mnemonic = d
menu-add-dynamic = Dynamikangabe…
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
menu-add-hairpins = Gabeln
    .mnemonic = g
menu-add-crescendo = Crescendo-Gabel
    .mnemonic = c
menu-add-diminuendo = Diminuendo-Gabel
    .mnemonic = d
menu-add-crescendo-text = cresc. (Text)
    .mnemonic = t
menu-add-diminuendo-text = dim. (Text)
    .mnemonic = m
menu-add-ottavas = Oktavlinien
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
menu-add-slur = Bindebogen
    .mnemonic = b
menu-add-key-signature = Tonart…
    .mnemonic = t
# F2.22b2 (ADR-0066 AH5-AH10): the meter, and how its beats are grouped. Glossary: group_beats.
menu-add-time-signature = Taktart…
    .mnemonic = a
menu-add-group-beats = Schläge gruppieren…
    .mnemonic = s
# F2.22g (ADR-0066 AG1): the submenu of the three signs that repeat bars. Glossary: bar_repeat.
menu-add-bar-repeats = Taktwiederholungen
    .mnemonic = w
menu-add-repeat-bar = Vorherigen Takt wiederholen
    .mnemonic = v
menu-add-repeat-two-bars = Vorherige zwei Takte wiederholen
    .mnemonic = z
menu-add-repeat-four-bars = Vorherige vier Takte wiederholen
    .mnemonic = i
# F2.22d1 (ADR-0066 U9): how the music is laid out. Glossary: menu_format, layout_breaks,
# stem_actions.
menu-format = Format
    .mnemonic = o
menu-format-system-break = Systemumbruch
    .mnemonic = s
menu-format-page-break = Seitenumbruch
    .mnemonic = t
# F2.22b3 (ADR-0066 AH11): opens the dialog of bar-dialog-title. Glossary: bar_properties.
menu-format-bar-properties = Takteigenschaften…
    .mnemonic = k
menu-format-flip-stem = Richtung umdrehen
    .mnemonic = h
menu-format-auto-stem = Automatische Halsrichtung
    .mnemonic = u
# The notation view's movements of the selection (F2.21c2b1, ADR-0064 KS2): actions of the
# notation context, in no menu (no mnemonic); their names show in the shortcut editor.
action-notation-previous-bar = Zum vorigen Takt gehen
action-notation-next-bar = Zum nächsten Takt gehen
action-notation-extend-previous-bar = Zur Auswahl hinzufügen: vorheriger Takt
action-notation-extend-next-bar = Zur Auswahl hinzufügen: nächster Takt
action-notation-note-up = Note oder Notenzeile darüber auswählen
action-notation-note-down = Note oder Notenzeile darunter auswählen
action-notation-first = Zum Anfang der Partitur gehen
action-notation-last = Zum Ende der Partitur gehen
# F2.22a2a (ADR-0066 SI4): the actions of note input. Glossary: note_input, note_input_actions,
# note_value_names, pitch_names (the letters' notes; German B is H).
action-notation-note-input = Noteneingabe umschalten
action-notation-duration-64th = Notenlänge setzen: Vierundsechzigstelnote
action-notation-duration-32nd = Notenlänge setzen: Zweiunddreißigstelnote
action-notation-duration-16th = Notenlänge setzen: Sechzehntelnote
action-notation-duration-eighth = Notenlänge setzen: Achtelnote
action-notation-duration-quarter = Notenlänge setzen: Viertelnote
action-notation-duration-half = Notenlänge setzen: halbe Note
action-notation-duration-whole = Notenlänge setzen: ganze Note
action-notation-duration-breve = Notenlänge setzen: Brevis
action-notation-duration-longa = Notenlänge setzen: Longa
action-notation-dot = Punktierung umschalten
action-notation-enter-a = Note A eingeben
action-notation-enter-b = Note H eingeben
action-notation-enter-c = Note C eingeben
action-notation-enter-d = Note D eingeben
action-notation-enter-e = Note E eingeben
action-notation-enter-f = Note F eingeben
action-notation-enter-g = Note G eingeben
action-notation-enter-rest = Pause eingeben
# F2.22a2b (ADR-0066 SI4): chords and pitch. Glossary: chord_pitch_actions, pitch_names (German B is H).
action-notation-add-a = Note A zu Akkord hinzufügen
action-notation-add-b = Note H zu Akkord hinzufügen
action-notation-add-c = Note C zu Akkord hinzufügen
action-notation-add-d = Note D zu Akkord hinzufügen
action-notation-add-e = Note E zu Akkord hinzufügen
action-notation-add-f = Note F zu Akkord hinzufügen
action-notation-add-g = Note G zu Akkord hinzufügen
action-notation-interval-2 = Intervall eingeben: Sekunde darüber
action-notation-interval-3 = Intervall eingeben: Terz darüber
action-notation-interval-4 = Intervall eingeben: Quarte darüber
action-notation-interval-5 = Intervall eingeben: Quinte darüber
action-notation-interval-6 = Intervall eingeben: Sexte darüber
action-notation-interval-7 = Intervall eingeben: Septime darüber
action-notation-interval-8 = Intervall eingeben: Oktave darüber
action-notation-interval-9 = Intervall eingeben: None darüber
action-notation-octave-up = Eine Oktave nach oben
action-notation-octave-down = Eine Oktave nach unten
# F2.22c1 (ADR-0066 L1–L7): the double dot, the tie, and what is said when an edit is refused. Glossary: editing_actions, tie.
action-notation-double-dot = Doppelte Punktierung umschalten
action-notation-tie = Haltebogen
# F2.22c2a (ADR-0066 M1, M6): the voices of note input. Glossary: voice, voice_actions.
action-notation-voice-1 = Stimme 1 verwenden
action-notation-voice-2 = Stimme 2 verwenden
action-notation-voice-3 = Stimme 3 verwenden
action-notation-voice-4 = Stimme 4 verwenden
# F2.22c2c2 (ADR-0066 M11, P9): the tuplets of Primary+2…9, in the Add menu since F2.22d2a.
# Glossary: tuplet, tuplet_names.
action-notation-tuplet-2 = Duole
    .mnemonic = d
action-notation-tuplet-3 = Triole
    .mnemonic = t
action-notation-tuplet-4 = Quartole
    .mnemonic = q
action-notation-tuplet-5 = Quintole
    .mnemonic = u
action-notation-tuplet-6 = Sextole
    .mnemonic = s
action-notation-tuplet-7 = Septole
    .mnemonic = e
action-notation-tuplet-8 = Oktole
    .mnemonic = o
action-notation-tuplet-9 = Nonole
    .mnemonic = n
score-refused = Hier nicht möglich
score-refused-tuplet = Das würde eine N-tole zerschneiden
score-refused-tuplet-fit = Passt nicht in die N-tole
# F2.22c2c2 (precision P9): refusals of Primary+2…9. Glossary: tuplet, barline, tuplet_names.
score-refused-tuplet-barline = Eine N-tole kann den Taktstrich nicht überschreiten
score-refused-tuplet-depth = N-tolen können nicht tiefer verschachtelt werden
score-refused-tie = Keine folgende Note gleicher Tonhöhe zum Binden
# F2.22d1 (ADR-0066 U1–U4): notes moved to another voice; $voice is its number (1 to 4), $count the
# notes left where they were. Glossary: voice_actions.
score-refused-voice = In dieser Stimme ist eine andere Note im Weg
score-voice-moved = In Stimme { $voice } verschoben
score-voice-moved-some = In Stimme { $voice } verschoben, { $count ->
        [one] { $count } Note hatte keinen Platz
       *[other] { $count } Noten hatten keinen Platz
    }
# F2.22d1 (U5): Delete emptied $count bars, which stay. Glossary: measure, clear_measures.
score-measures-cleared = { $count ->
        [one] Takt geleert
       *[other] Takte geleert
    }
# F2.22b1 (ADR-0066 AH2-AH4): bars put in, bars taken away on every staff, and why not.
score-measures-added = { $count ->
        [one] Takt hinzugefügt
       *[other] { $count } Takte hinzugefügt
    }
score-measures-deleted = { $count ->
        [one] Takt gelöscht
       *[other] { $count } Takte gelöscht
    }
# F2.22b2 (ADR-0066 AH5-AH10): a time signature read on the score ($meter is 7/8, $grouping 2+2+3),
# the beats of $count bars grouped, and why not. Glossary: group_beats.
score-reading-meter = Taktart { $meter }
# F2.22b4 (ADR-0066 AI6): a time signature drawn as C or the cut C. $name is meter-common-time or
# meter-cut-time, $meter the numbers (4/4).
score-reading-meter-sign = Taktart { $name }, { $meter }
score-reading-grouping = Schläge { $grouping }
score-measure-changed = Takteigenschaften geändert
score-beats-grouped = { $count ->
        [one] Schläge in einem Takt gruppiert
       *[other] Schläge in { $count } Takten gruppiert
    }
score-refused-meter-repeat = Die Taktart kann über einer Taktwiederholung nicht wechseln
score-refused-length-repeat = Ein Takt kann seine Länge über einer Taktwiederholung nicht ändern
score-refused-meter-pickup = Der Auftakt ist länger als diese Taktart
score-refused-first-meter = Die erste Taktart kann nicht gelöscht werden: Doppelklicken Sie darauf, um sie zu ändern
score-refused-beats = Schläge können nur in Takten mit derselben Taktart gruppiert werden
score-refused-insert-repeat = In eine Taktwiederholung können keine Takte eingefügt werden
score-refused-no-measures-left = Eine Partitur braucht mindestens einen Takt
score-refused-too-many-measures = So viele Takte kann eine Partitur nicht haben
# F2.22d2a (ADR-0066 V3–V8): $count lines added, tuplets unmade, objects removed by Delete, and two
# refusals. Glossary: ottava_actions, plain_values, objects_deleted.
score-ottava-added = { $count ->
        [one] Oktavlinie hinzugefügt
       *[other] Oktavlinien hinzugefügt
    }
score-tuplets-plain = { $count ->
        [one] N-tole in normale Noten umgewandelt
       *[other] N-tolen in normale Noten umgewandelt
    }
score-objects-deleted = { $count ->
        [one] Objekt gelöscht
       *[other] Objekte gelöscht
    }
score-refused-ottava = Hier ist schon eine Oktavlinie
score-refused-ottava-tie = Eine gebundene Note würde über die Oktavlinie hinausreichen
# F2.22f1 (ADR-0066 AB2–AB6): after a dynamic or a hairpin was put on the selection ($count of them,
# one per instrument), or only changed; when the same one was there already; why a hairpin cannot
# be put. Glossary: dynamic_actions.
score-dynamic-added = { $count ->
        [one] Dynamikangabe hinzugefügt
       *[other] Dynamikangaben hinzugefügt
    }
score-dynamic-changed = { $count ->
        [one] Dynamikangabe geändert
       *[other] Dynamikangaben geändert
    }
score-hairpin-added = { $count ->
        [one] Gabel hinzugefügt
       *[other] Gabeln hinzugefügt
    }
score-hairpin-changed = { $count ->
        [one] Gabel geändert
       *[other] Gabeln geändert
    }
score-mark-there = Ist schon vorhanden
score-refused-hairpin = Hier ist schon eine Gabel
# F2.22f2 (ADR-0066 AB7–AB10): slurs put on the selection ($count of them), one opened or given up in note
# input, the side X put them on; why S or J did nothing. Glossary: slur, slur_actions, next_spelling.
score-slur-added = { $count ->
        [one] Bindebogen hinzugefügt
       *[other] Bindebögen hinzugefügt
    }
score-slur-opened = Bindebogen begonnen
score-slur-cancelled = Bindebogen verworfen
score-slur-above = Bindebogen oben
score-slur-below = Bindebogen unten
score-slur-flipped = Bindebögen umgedreht
score-refused-slur = Hier ist keine Note, auf der der Bindebogen enden kann
score-spelling-none = Diese Noten haben keine andere Schreibweise
# F2.22d3 (ADR-0066 R1–R10): signs that repeat the previous bar (menu-add-repeat-bar): $count of them
# added, or removed by Delete; why something cannot be written under a sign, or a sign put. A
# selected sign is read by score-reading-bar-repeat below. Glossary: bar_repeat.
score-bar-repeats-added = { $count ->
        [one] Taktwiederholung hinzugefügt
       *[other] { $count } Taktwiederholungen hinzugefügt
    }
score-bar-repeats-removed = { $count ->
        [one] Taktwiederholung entfernt
       *[other] { $count } Taktwiederholungen entfernt
    }
score-refused-bar-repeat = Hier steht eine Taktwiederholung: zuerst löschen
score-refused-repeat-first = Vor diesem Takt stehen nicht genug Takte zum Wiederholen
# F2.22g (AG2, AG4, AG8): the bars a two- or four-bar sign needs; a sign of another kind, or out of step
# with these bars, beside; a system or page break asked for, or found, between the bars of one sign.
score-refused-repeat-two = Dieses Zeichen braucht zwei Takte: beide auswählen, oder den ersten, wenn der nächste leer ist
score-refused-repeat-four = Dieses Zeichen braucht vier Takte: alle auswählen, oder den ersten, wenn die nächsten leer sind
score-refused-repeat-beside = Eine andere Taktwiederholung ist im Weg
score-refused-repeat-break = Ein System- oder Seitenumbruch kann nicht in einer Taktwiederholung stehen
score-refused-repeat-length = Der zu wiederholende Takt hat eine andere Länge
score-refused-repeat-form = Eine Taktwiederholung kann nicht über eine Wiederholung, eine Volta oder einen Sprung reichen
score-refused-repeat-staff = Hier sind Noten einer anderen Notenzeile gezeichnet
# F2C.01b (ADR-0070, AO6-AO8): $count measures, or notes and rests, copied, cut, pasted; the signs a paste
# left out; then why music cannot be copied or pasted. Glossary: copy_music.
score-copied-measures = { $count ->
        [one] { $count } Takt kopiert
       *[other] { $count } Takte kopiert
    }
score-copied-notes = { $count ->
        [one] { $count } Note oder Pause kopiert
       *[other] { $count } Noten und Pausen kopiert
    }
score-cut-measures = { $count ->
        [one] { $count } Takt ausgeschnitten
       *[other] { $count } Takte ausgeschnitten
    }
score-cut-notes = { $count ->
        [one] { $count } Note oder Pause ausgeschnitten
       *[other] { $count } Noten und Pausen ausgeschnitten
    }
score-pasted-measures = { $count ->
        [one] { $count } Takt eingefügt
       *[other] { $count } Takte eingefügt
    }
score-pasted-notes = { $count ->
        [one] { $count } Note oder Pause eingefügt
       *[other] { $count } Noten und Pausen eingefügt
    }
score-pasted-signs-left = { $count ->
        [one] { $count } Zeichen nicht eingefügt: ein vorhandenes reicht über die eingefügte Musik hinaus
       *[other] { $count } Zeichen nicht eingefügt: vorhandene reichen über die eingefügte Musik hinaus
    }
score-refused-copy-nothing = Vorschlagsnoten werden mit der Note kopiert, zu der sie gehören
score-refused-copy-scattered = Zum Kopieren aufeinanderfolgende Noten einer Stimme oder ganze Takte auswählen
score-refused-copy-overfull = Ein Takt mit mehr Noten, als er fassen kann, lässt sich nicht kopieren
score-refused-copy-tuplet = Zum Kopieren die ganze N-tole auswählen
score-refused-copy-repeat = Zum Kopieren alle Takte der Taktwiederholung auswählen
score-refused-paste-staves = Ab hier abwärts gibt es nicht genug Notenzeilen für die kopierten
score-refused-paste-free = Ganze Takte können nicht über einen freien Takt eingefügt werden
score-refused-inside = Hier läuft bereits eine Note oder Pause
score-refused-paste-place = Zuerst auswählen, wo eingefügt werden soll
# F2C.01c (ADR-0070 AP5, AP7): why there is no music to paste on the system's clipboard, or why it did
# not take the music copied. Glossary: clipboard_music.
score-refused-clipboard-empty = Nichts zum Einfügen
score-refused-clipboard-other = Die Zwischenablage enthält etwas anderes, keine Musik aus Orchestra
score-refused-clipboard-version = Diese Musik wurde mit einer anderen Version von Orchestra kopiert
score-refused-clipboard-unreadable = Die Musik in der Zwischenablage ist nicht lesbar
score-refused-clipboard-failed = Die Zwischenablage ist nicht verfügbar
score-refused-copy-large = Das ist zu viel Musik, um sie auf einmal zu kopieren
# F2.22e2 (ADR-0068 AA1–AA7): what a score without instruments shows over its page and N says there
# (it names menu-add-instruments, the button beside it), then what the screen reader says after the
# Instruments dialog: $count instruments added or removed. Glossary: instruments_dialog.
score-no-instruments = Die Partitur hat noch keine Instrumente. Fügen Sie mit „Instrumente…“ eines hinzu, um mit dem Schreiben zu beginnen.
score-instruments-added = { $count ->
        [one] { $count } Instrument hinzugefügt
       *[other] { $count } Instrumente hinzugefügt
    }
score-instruments-removed = { $count ->
        [one] { $count } Instrument entfernt
       *[other] { $count } Instrumente entfernt
    }
score-instruments-renamed = { $count ->
        [one] { $count } Instrument umbenannt
       *[other] { $count } Instrumente umbenannt
    }
# The dialog of menu-add-instruments: the list of kinds under their families, the score's list, a
# button under each, and what was just added or removed ($name is the instrument's name).
instruments-dialog-title = Instrumente
instruments-dialog-message = Neue Instrumente kommen an ihren üblichen Platz in der Partitur, mit einer Pause in jedem Takt.
instruments-dialog-available = Verfügbare Instrumente
instruments-dialog-score = In der Partitur
instruments-dialog-add = Hinzufügen
instruments-dialog-remove = Entfernen
instruments-dialog-added = Hinzugefügt: { $name }
instruments-dialog-removed = Entfernt: { $name }
instruments-dialog-names = Namen…
instruments-dialog-renamed = Umbenannt: { $name }
# The dialog of instruments-dialog-names and of a double click on a name in the score. Suggest fills in
# the abbreviation of the instrument's kind; the last text shows under an empty name.
names-dialog-title = Namen des Instruments
names-dialog-message = Der Name steht vor dem ersten System, die Abkürzung vor allen weiteren.
names-dialog-name = Name
names-dialog-abbreviation = Abkürzung
names-dialog-suggest = Vorschlagen
names-dialog-blank = Geben Sie einen Namen ein.
# The families, headings of the list. Glossary: instrument_families.
instrument-family-woodwinds = Holzblasinstrumente
instrument-family-brass = Blechblasinstrumente
instrument-family-keyboards-plucked = Tasten- und Zupfinstrumente
instrument-family-voices = Singstimmen
instrument-family-strings = Streichinstrumente
# The key of a transposing instrument, beside its name in the list; in words, because the
# interface font has no flat sign. Glossary: instrument_keys.
instrument-in-b-flat = in B
instrument-in-e-flat = in Es
instrument-in-f = in F
# An instrument's name with its number when the score has several: "Violin 2".
instrument-numbered = { $name } { $number }
# The instruments: the name a new one gets, then the user's own text. The singing voices end in
# -voice: French writes the viola and the alto voice alike. Glossary: instrument_names.
instrument-piccolo = Piccoloflöte
instrument-flute = Flöte
instrument-oboe = Oboe
instrument-english-horn = Englischhorn
instrument-clarinet = Klarinette
instrument-bass-clarinet = Bassklarinette
instrument-alto-saxophone = Altsaxophon
instrument-tenor-saxophone = Tenorsaxophon
instrument-baritone-saxophone = Baritonsaxophon
instrument-bassoon = Fagott
instrument-horn = Horn
instrument-trumpet = Trompete
instrument-trombone = Posaune
instrument-euphonium = Euphonium
instrument-tuba = Tuba
instrument-piano = Klavier
instrument-harpsichord = Cembalo
instrument-organ = Orgel
instrument-harp = Harfe
instrument-guitar = Gitarre
instrument-soprano-voice = Sopran
instrument-mezzo-soprano-voice = Mezzosopran
instrument-alto-voice = Alt
instrument-tenor-voice = Tenor
instrument-baritone-voice = Bariton
instrument-bass-voice = Bass
instrument-violin = Violine
instrument-viola = Viola
instrument-cello = Violoncello
instrument-double-bass = Kontrabass
# Their abbreviations, printed before every system but the first: the key above and -short.
# Glossary: instrument_abbreviations.
instrument-piccolo-short = Picc.
instrument-flute-short = Fl.
instrument-oboe-short = Ob.
instrument-english-horn-short = Eh.
instrument-clarinet-short = Kl.
instrument-bass-clarinet-short = Bkl.
instrument-alto-saxophone-short = Asax.
instrument-tenor-saxophone-short = Tsax.
instrument-baritone-saxophone-short = Barsax.
instrument-bassoon-short = Fg.
instrument-horn-short = Hr.
instrument-trumpet-short = Trp.
instrument-trombone-short = Pos.
instrument-euphonium-short = Euph.
instrument-tuba-short = Tb.
instrument-piano-short = Klav.
instrument-harpsichord-short = Cemb.
instrument-organ-short = Org.
instrument-harp-short = Hf.
instrument-guitar-short = Git.
instrument-soprano-voice-short = S.
instrument-mezzo-soprano-voice-short = Ms.
instrument-alto-voice-short = A.
instrument-tenor-voice-short = T.
instrument-baritone-voice-short = Bar.
instrument-bass-voice-short = B.
instrument-violin-short = Vl.
instrument-viola-short = Va.
instrument-cello-short = Vc.
instrument-double-bass-short = Kb.
# F2.22d2b (ADR-0066 V9–V10, Q1–Q9): notes respelled by their key signature ($count of them, or none to
# change), then the dialog of menu-add-key-signature: its title, how far the key reaches, what
# happens to instruments with another key, the choice of the mode and the list of keys (named by
# score-key and score-reading-key-accidentals), with dialog-ok and dialog-cancel. Glossary:
# respell, key_dialog, key_signature.
score-respelled = { $count ->
        [one] { $count } Note umgeschrieben
       *[other] { $count } Noten umgeschrieben
    }
score-respelled-none = Die Noten sind bereits nach der Tonart geschrieben
# The dialog of menu-add-dynamic (F2.22f1, ADR-0066 AB1), with dialog-ok and dialog-cancel: its title,
# what to type, the field's name. Glossary: dynamic_actions.
dynamic-dialog-title = Dynamikangabe
dynamic-dialog-message = Geben Sie ein Zeichen ein, zum Beispiel mf oder sfz, oder Wörter, zum Beispiel più f. Die Angabe steht am Anfang der Auswahl und gilt für das ganze Instrument.
dynamic-dialog-label = Dynamikangabe
# The dialog of menu-add-insert-bars (F2.22b1, ADR-0066 AH1), with dialog-ok and dialog-cancel: how
# many bars, where they go, and what shows under a number it cannot use. Glossary: insert_bars.
bars-dialog-title = Takte einfügen
bars-dialog-message = Die neuen Takte sind in allen Notensystemen leer.
bars-dialog-count = Anzahl der Takte
bars-dialog-place = Wo
bars-dialog-before = Vor der Auswahl
bars-dialog-after = Nach der Auswahl
bars-dialog-start = Am Anfang der Partitur
bars-dialog-end = Am Ende der Partitur
bars-dialog-wrong = Geben Sie eine Zahl von 1 bis { $most } ein.
# The dialogs of menu-add-time-signature and menu-add-group-beats (F2.22b2, ADR-0066 AH5-AH10), with
# dialog-ok and dialog-cancel. $number is the whole numerator (7), $meter what was typed (7/8).
# Glossary: group_beats.
meter-dialog-title = Taktart
meter-dialog-message = Sie gilt vom Anfang des ersten ausgewählten Takts bis zur nächsten Taktart, und die Musik dazwischen wird in die neuen Takte umgeschrieben.
meter-dialog-common = Gebräuchliche Taktarten
# F2.22b4 (ADR-0066 AI3): the rows of C and the cut C, $name being one of the two names. Glossary:
# common_time.
meter-dialog-sign = { $meter }, { $name }
meter-common-time = Alla Semibrevis
meter-cut-time = Alla Breve
meter-dialog-meter = Taktart
meter-dialog-beats = Gruppierung der Schläge
meter-dialog-keep = Inhalt der Takte beibehalten
meter-dialog-usual = Übliche Schläge
meter-dialog-choose = Gruppierung wählen
meter-dialog-whole = { $number }, nicht gruppiert
meter-dialog-wrong = Geben Sie eine Taktart ein, zum Beispiel 7/8, 3+2+2/8, C oder C|.
meter-dialog-missing = Wählen Sie, wie die Schläge gruppiert sind.
meter-dialog-later = Die Gruppierung kann später Takt für Takt mit „Schläge gruppieren…“ geändert werden.
meter-dialog-total = Geben Sie Gruppen ein, die zusammen { $meter } ergeben, zum Beispiel 2+2+3 für 7/8.
beats-dialog-title = Schläge gruppieren
beats-dialog-message = Dies ändert, wie die Schläge der ausgewählten Takte gezählt und die Noten verbalkt werden, nicht die Taktart.
beats-dialog-section = Wie in der Taktart
# The dialog of menu-format-bar-properties (F2.22b3, ADR-0066 AH11-AH12), with dialog-ok and
# dialog-cancel. $meter is the bar's time signature (4/4), $most the highest number.
# Glossary: bar_properties, pickup.
bar-dialog-title = Takteigenschaften
bar-dialog-message = Geändert wird nur der erste ausgewählte Takt; seine Taktart ist { $meter }.
bar-dialog-kind = Art des Takts
bar-dialog-normal = Normal
bar-dialog-pickup = Auftakt
bar-dialog-irregular = Unvollständig oder länger
bar-dialog-free = Frei, ohne Taktmaß
bar-dialog-length = Tatsächliche Länge
bar-dialog-uncounted = Takt nicht mitzählen
bar-dialog-restart = Nummerierung neu beginnen mit
bar-dialog-wrong-length = Geben Sie eine Länge ein, zum Beispiel 1/4 oder 5/8.
bar-dialog-wrong-pickup = Ein Auftakt ist kürzer als { $meter }.
bar-dialog-wrong-restart = Geben Sie eine Zahl von 0 bis { $most } ein, oder lassen Sie das Feld leer.
key-dialog-title = Tonart
key-dialog-message = Die Tonart gilt vom Anfang des ersten ausgewählten Takts bis zum nächsten Tonartwechsel.
key-dialog-instruments = Dies ist die klingende Tonart: Transponierende Instrumente zeigen ihre eigene. Instrumente mit eigener Tonart behalten sie.
key-dialog-mode = Tongeschlecht
key-dialog-major = Dur
key-dialog-minor = Moll
key-dialog-keys = Tonart
# F2.22d1 (U7, U10): $count breaks added or removed. Glossary: layout_breaks.
score-break-system = { $count ->
        [one] Systemumbruch hinzugefügt
       *[other] Systemumbrüche hinzugefügt
    }
score-break-page = { $count ->
        [one] Seitenumbruch hinzugefügt
       *[other] Seitenumbrüche hinzugefügt
    }
score-break-removed = { $count ->
        [one] Umbruch entfernt
       *[other] Umbrüche entfernt
    }
# F2.22a2a (choice J8): what the screen reader says entering and leaving note input; $duration
# is the duration of the next entry, read as score-duration reads a note's value.
score-note-input-on = Noteneingabe, { $duration }
score-note-input-off = Noteneingabe beendet
# F2.22c2a (precision M6): note input entered in a voice other than the first, and a voice chosen;
# $voice is its number (2 to 4 entering note input, 1 to 4 when chosen).
score-note-input-on-voice = Noteneingabe, Stimme { $voice }, { $duration }
score-note-input-voice = Stimme { $voice }
# F2.22c2b (ADR-0066 M10, choice N5): what the screen reader says after X or the automatic
# stem direction; $count is the number of chords. Glossary: stem, stem_actions.
score-stems-up = { $count ->
        [one] Notenhals nach oben
       *[other] Notenhälse nach oben
    }
score-stems-down = { $count ->
        [one] Notenhals nach unten
       *[other] Notenhälse nach unten
    }
score-stems-flipped = Halsrichtung umgedreht
score-stems-auto = { $count ->
        [one] Automatische Halsrichtung
       *[other] Automatische Halsrichtung
    }
menu-help = Hilfe
    .mnemonic = h
menu-help-contents = Benutzerhandbuch
    .mnemonic = b
menu-help-about = Über { app-name }
    .mnemonic = e

## macOS's own menus (F2.11e2, ADR-0048 AM9; glossary: mac_settings … mac_bring_all_to_front).
## Shown only in the system's menu bar on macOS: the application menu (Settings, Services, Hide,
## Hide Others, Show All, Quit) and the Window menu (Minimize, Zoom, Bring All to Front). The
## names are Apple's own in each language, so they match every other Mac program; { app-name }
## is the program's name, placed where the language wants it. No mnemonics: macOS has none.

menu-mac-settings = Einstellungen…
menu-mac-services = Dienste
menu-mac-hide = { app-name } ausblenden
menu-mac-hide-others = Andere ausblenden
menu-mac-show-all = Alle einblenden
menu-mac-quit = { app-name } beenden
menu-mac-window = Fenster
menu-mac-minimize = Im Dock ablegen
menu-mac-zoom = Zoomen
menu-mac-bring-all-to-front = Alle nach vorne bringen

## Our title bar's window buttons (F2.11b2, ADR-0049 TB10; glossary: window_close …
## window_minimize). Drawn only where the system draws no frame (GNOME on Wayland), so the names
## are GTK's own; they are what assistive technologies read and the buttons' tooltips.
## "restore" is the Maximise button's name while the window is maximised.

window-close = Schließen
window-maximize = Maximieren
window-restore = Wiederherstellen
window-minimize = Minimieren

## Keys' names in shortcuts, as menus write them next to an item, joined by "+" (glossary:
## key_ctrl … key_numpad; ADR-0048 AM12, F2.11d2a). $number is a function key's number (1–24),
## $digit a digit of the numeric keypad (0–9).

key-ctrl = Strg
key-shift = Umschalt
key-alt = Alt
key-super = Super
key-windows = Win
key-enter = Eingabe
key-escape = Esc
key-tab = Tab
key-space = Leertaste
key-backspace = Rücktaste
key-delete = Entf
key-insert = Einfg
key-home = Pos1
key-end = Ende
key-page-up = Bild auf
key-page-down = Bild ab
key-left = Links
key-right = Rechts
key-up = Hoch
key-down = Runter
key-menu = Menü
key-function = F{ $number }
key-numpad = Zahlenblock { $digit }

## Status bar (glossary: measure → "Takt", plural "Takte")

status-measures-selected =
    { $count ->
        [one] { $count } Takt ausgewählt
       *[other] { $count } Takte ausgewählt
    }

## Dialog buttons (glossary: restore_defaults, ok, cancel, dialog_close)

dialog-restore-defaults = Voreinstellungen wiederherstellen
dialog-ok = OK
dialog-cancel = Abbrechen
dialog-close = Schließen

## The About dialog (F2.12a3b, ADR-0050 DG10; glossary: about, version, license, source_code,
## bundled_fonts, all_rights_reserved, logo). Its title is menu-help-about. $version is the
## program's version ("0.0.0"), $url the source repository's address; the fonts' and the
## licences' names are proper names and stay in English.

about-version = Version { $version }
about-license = Freie Software unter der GNU General Public License, Version 3 oder neuer.
about-logo-notice = Das Logo ist © 2026 Emanuele Rainoldi, alle Rechte vorbehalten; es fällt nicht unter diese Lizenz.
about-source = Quellcode: { $url }
about-fonts = Mitgelieferte Schriften: Inter, Bravura und JetBrains Mono, unter der SIL Open Font License 1.1.
about-logo = { app-name }-Logo

## The Preferences (F2.12a4a, ADR-0050 DG8–DG9; glossary: preferences, preferences_section,
## appearance, theme, theme_mode, system_mode, light, dark, blinking_cursor, theme_pairs). The
## title has no ellipsis (the menu item has one). The pairs' names are the ten built-in themes
## of ADR-0037 T1, translated where they are common words (owner's choice 8 of F2.12a4a).

prefs-title = Einstellungen
prefs-sections = Bereiche
prefs-section-appearance = Erscheinungsbild
prefs-theme = Darstellung
prefs-mode = Modus
prefs-mode-system = System
prefs-mode-light = Hell
prefs-mode-dark = Dunkel
# The score's paper (ADR-0062, F2.21c1; glossary: score_paper_ink, score_paper_choice): which
# colours the page of the score takes, apart from the Mode. The values agree with "paper"
# (light paper, dark paper); the last one makes the page follow the Mode.
prefs-paper = Partiturpapier
prefs-paper-light = Hell
prefs-paper-dark = Dunkel
prefs-paper-theme = Wie die Darstellung
prefs-caret-blink = Blinkender Cursor
theme-absolute = Absolut
theme-graphite = Graphit
theme-signal = Signal
theme-parchment = Pergament
theme-slate = Schiefer
theme-studio = Studio
theme-forest = Wald
theme-lagoon = Lagune
theme-nocturne = Nocturne
theme-snow = Schnee

## The Preferences' Language and Keyboard sections (F2.12a4b1; glossary: language, keyboard,
## system_language, fine_adjustment, language_names). The languages' names are each written in
## its own language, the same in every catalogue (owner's choice 1 of F2.12a4b1). A new language
## applies at once (F2.13, ADR-0053); *System language* names, in brackets, the language the
## system's languages give ($language: one of the six names below, as written there).

prefs-section-language = Sprache
prefs-section-keyboard = Tastatur
prefs-language = Sprache
prefs-language-system = Systemsprache ({ $language })
prefs-fine-modifier = Feineinstellung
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

prefs-section-playback = Wiedergabe
prefs-playback-intro = Wie Akzente und Dynamikzeichen gespielt werden. Diese Werte sind persönliche Einstellungen und gelten für alle Projekte.
prefs-playback-articulations = Artikulationsakzente
prefs-playback-dynamic-accents = Dynamische Akzente
prefs-playback-changes = Lautstärkewechsel
prefs-playback-louder = Lauter um
prefs-playback-back = Zurück in
prefs-playback-held = Gehalten
prefs-playback-change = Wechsel in
prefs-playback-ms = { $value } ms
prefs-playback-step = { $value }
articulation-soft-accent = Weicher Akzent
articulation-stress = Betont
articulation-accent = Akzent
articulation-marcato = Marcato
articulation-unstress = Unbetont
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

file-untitled = Unbenannt
file-filter-project = { app-name }-Projekt
file-open-title = Projekt öffnen
file-save-title = Projekt speichern unter
file-chooser-unavailable-title = Dateien können nicht ausgewählt werden
file-chooser-unavailable-message = { app-name } verwendet zum Auswählen von Dateien das Fenster der Arbeitsumgebung, aber kein Dienst der Arbeitsumgebung stellt es bereit. Dafür wird das Paket xdg-desktop-portal zusammen mit dem Paket der verwendeten Arbeitsumgebung benötigt (zum Beispiel xdg-desktop-portal-kde oder xdg-desktop-portal-gnome).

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
project-save-changes-title = Änderungen an „{ $name }“ speichern?
project-save-changes-message = Ihre Änderungen gehen verloren, wenn sie nicht gespeichert werden.
dialog-save = Speichern
dialog-dont-save = Nicht speichern
project-replace-title = Eine Datei namens „{ $file }“ existiert bereits. Möchten Sie sie ersetzen?
project-replace-message = Beim Ersetzen wird ihr Inhalt überschrieben.
dialog-replace = Ersetzen
project-new-error-title = Ein neues Projekt kann nicht erstellt werden
project-new-error-message = Dies ist ein Fehler in { app-name }: Bitte melden Sie ihn.
project-open-error-title = „{ $file }“ kann nicht geöffnet werden
project-open-error-not-found = Die Datei existiert nicht oder ist im Moment nicht erreichbar.
project-open-error-permission = { app-name } hat nicht die Berechtigung, diese Datei zu lesen.
project-open-error-read = Die Datei konnte nicht gelesen werden.
project-open-error-too-large = Die Datei ist größer, als { app-name } öffnen kann.
project-open-error-not-project = Die Datei ist kein { app-name }-Projekt.
project-open-error-newer = Das Projekt wurde mit einer neueren Version von { app-name } gespeichert. Installieren Sie die neueste Version, um es zu öffnen.
project-open-error-damaged = Die Datei ist beschädigt: Ein Teil davon kann nicht als { app-name }-Projekt gelesen werden.
project-save-error-title = „{ $file }“ kann nicht gespeichert werden
project-save-error-permission = { app-name } hat nicht die Berechtigung, diese Datei oder ihren Ordner zu schreiben.
project-save-error-full = Auf dem Datenträger ist nicht genügend Speicherplatz frei.
project-save-error-write = Die Datei konnte nicht geschrieben werden.
project-save-error-internal = Das Projekt konnte nicht zum Speichern vorbereitet werden. Dies ist ein Fehler in { app-name }: Bitte melden Sie ihn.
project-save-error-kept = Die Datei, die bereits dort war, ist unverändert geblieben.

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

recovery-title = Nicht gespeicherte Änderungen wiederherstellen?
recovery-message = { app-name } wurde unerwartet beendet. Möchten Sie die nicht gespeicherten Änderungen an „{ $name }“ wiederherstellen?
recovery-age-now = Vor weniger als einer Minute automatisch gespeichert.
recovery-age-minutes = { $count ->
    [one] Vor { $count } Minute automatisch gespeichert.
   *[other] Vor { $count } Minuten automatisch gespeichert.
}
recovery-age-hours = { $count ->
    [one] Vor { $count } Stunde automatisch gespeichert.
   *[other] Vor { $count } Stunden automatisch gespeichert.
}
recovery-age-days = { $count ->
    [one] Vor { $count } Tag automatisch gespeichert.
   *[other] Vor { $count } Tagen automatisch gespeichert.
}
recovery-original-changed = „{ $file }“ wurde seitdem gespeichert.
dialog-recover = Wiederherstellen
dialog-discard = Verwerfen
dialog-later = Später
recovery-unreadable-title = Die nicht gespeicherten Änderungen können nicht wiederhergestellt werden
recovery-unreadable-damaged = Die automatisch gespeicherte Kopie ist beschädigt.
recovery-unreadable-newer = Die Kopie wurde mit einer neueren Version von { app-name } gespeichert. Installieren Sie die neueste Version, um sie wiederherzustellen.
recovery-unreadable-choice = Verwerfen Sie die Kopie, oder wählen Sie Später, um beim nächsten Start von { app-name } erneut gefragt zu werden.
recovery-discard-error-title = Die nicht gespeicherten Änderungen können nicht verworfen werden
recovery-discard-error-permission = { app-name } darf die automatisch gespeicherte Kopie nicht entfernen.
recovery-discard-error-other = Die automatisch gespeicherte Kopie konnte nicht entfernt werden.
recovery-discard-error-again = Sie werden beim nächsten Start von { app-name } erneut gefragt.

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

prefs-section-saving = Speichern
prefs-saving-intro = Solange ein Projekt nicht gespeicherte Änderungen hat, behält { app-name } eine Kopie davon, damit Sie Ihre Arbeit wiederherstellen können, falls das Programm unerwartet beendet wird. Die Kopie ersetzt nie Ihre Datei.
prefs-autosave = Automatisch speichern
prefs-autosave-every = { $count ->
    [one] Jede Minute eine Kopie speichern
   *[other] Alle { $count } Minuten eine Kopie speichern
}
prefs-autosave-interval = Abstand zwischen den Kopien
prefs-saving-folder = Die Kopien werden in diesem Ordner aufbewahrt:
autosave-unavailable-title = Automatisches Speichern ist nicht verfügbar
autosave-unavailable-none = Dieses System nennt keinen Ordner, in dem { app-name } seine Wiederherstellungskopien aufbewahren kann.
autosave-unavailable-folder = { app-name } konnte den Ordner für seine Wiederherstellungskopien nicht verwenden.
autosave-permission = { app-name } darf nicht in den Ordner für seine Wiederherstellungskopien schreiben.
autosave-unavailable-effect = Wird { app-name } unerwartet beendet, können nicht gespeicherte Änderungen nicht wiederhergestellt werden. Speichern funktioniert wie gewohnt.
autosave-error-title = Ihre Arbeit konnte nicht automatisch gespeichert werden
autosave-error-write = Die Wiederherstellungskopie konnte nicht geschrieben werden.
autosave-error-kept = Ihre Arbeit ist nicht verloren: Sie können sie weiterhin mit Speichern sichern. Diese Meldung erscheint erst wieder, wenn das automatische Speichern wieder funktioniert hat.

## The shortcut editor in the Preferences' Keyboard section (F2.12c1, ADR-0048 AM7; glossary:
## shortcut, command, reassign, add, remove, search, restore_defaults, key_escape). $command and
## $owner are commands' names as the menus write them ("Save as…" keeps its ellipsis); $shortcut is a
## shortcut written as the menus write it ("Ctrl+Shift+S", "⇧⌘S"); $search is what the user typed in
## the search field. prefs-shortcut-capture is shown inside the box that waits for the keys;
## prefs-shortcut-fixed under it when a key that cannot be assigned is pressed. The two questions
## come when the shortcut, or a default being restored, belongs to another command; their button
## is dialog-reassign, with dialog-cancel.

prefs-shortcuts = Tastaturkürzel
prefs-shortcuts-search = Befehle suchen
prefs-shortcuts-commands = Befehle
prefs-shortcuts-no-match = Kein Befehl passt zu „{ $search }“.
prefs-shortcuts-of = Tastaturkürzel von „{ $command }“
prefs-shortcuts-none = Kein Tastaturkürzel
prefs-shortcut-add = Hinzufügen…
prefs-shortcut-remove = Entfernen
prefs-shortcuts-restore-all = Alle Tastaturkürzel zurücksetzen
prefs-shortcut-capture = Drücken Sie das Tastaturkürzel oder Esc zum Abbrechen
prefs-shortcut-capture-name = Neues Tastaturkürzel für „{ $command }“
prefs-shortcut-fixed = { $shortcut } kann nicht zugewiesen werden: Es dient der Navigation im Programm, den Menüs oder dem System.
prefs-shortcut-conflict-title = { $shortcut } ist bereits „{ $owner }“ zugewiesen
prefs-shortcut-conflict-message = Stattdessen „{ $command }“ zuweisen? „{ $owner }“ verliert es.
prefs-shortcut-restore-conflict-title = Einige Standard-Tastaturkürzel von „{ $command }“ sind anderen Befehlen zugewiesen
prefs-shortcut-restore-conflict-message = An „{ $command }“ zurückgeben? Die anderen Befehle verlieren sie.
dialog-reassign = Neu zuweisen

## Importing and exporting the shortcuts (F2.12c2, ADR-0051; glossary: import, export, shortcut,
## replace). $file is a file's whole name ("Mine.orchestra-shortcuts"); $count a number of entries.
## file-shortcuts-name is the name proposed when exporting, without the extension (the program adds
## ".orchestra-shortcuts"). The question comes before an import replaces shortcuts the user had
## changed (buttons: dialog-replace, dialog-cancel). The report comes after an import when some
## entries of the file could not be used. The errors' other messages are those of the project's
## (project-open-error-*, project-save-error-*).

prefs-shortcuts-import = Importieren…
prefs-shortcuts-export = Exportieren…
file-filter-shortcuts = { app-name }-Tastaturkürzel
file-import-shortcuts-title = Tastaturkürzel importieren
file-export-shortcuts-title = Tastaturkürzel exportieren
file-shortcuts-name = Tastaturkürzel
prefs-shortcuts-import-question-title = Ihre Tastaturkürzel durch die aus „{ $file }“ ersetzen?
prefs-shortcuts-import-question-message = Die Tastaturkürzel, die Sie geändert haben, gehen verloren.
prefs-shortcuts-imported-title = Tastaturkürzel importiert
prefs-shortcuts-imported-unused = Nicht verwendete Einträge aus „{ $file }“: { $count }
prefs-shortcuts-import-error-title = „{ $file }“ kann nicht importiert werden
prefs-shortcuts-import-error-not-shortcuts = Die Datei ist keine { app-name }-Tastaturkürzeldatei.
prefs-shortcuts-import-error-newer = Die Datei wurde mit einer neueren Version von { app-name } gespeichert. Installieren Sie die neueste Version, um sie zu importieren.
prefs-shortcuts-import-error-damaged = Die Datei ist beschädigt: Sie kann nicht als { app-name }-Tastaturkürzel gelesen werden.
prefs-shortcuts-export-error-title = „{ $file }“ kann nicht exportiert werden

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

prefs-theme-duplicate = Duplizieren
prefs-theme-delete = Löschen
prefs-theme-name = Name
prefs-theme-copy-name = { $name } (Kopie)
prefs-theme-colors = Farben
prefs-theme-builtin = Mitgelieferte Darstellungen können nicht geändert werden: Duplizieren Sie eine, um eine eigene zu erstellen.
prefs-theme-editing-light = Dies sind die Farben der hellen Hälfte. Um die dunkle Hälfte zu ändern, wählen Sie Dunkel unter Modus.
prefs-theme-editing-dark = Dies sind die Farben der dunklen Hälfte. Um die helle Hälfte zu ändern, wählen Sie Hell unter Modus.
prefs-theme-restore = Wiederherstellen
prefs-theme-value-name = Wert von „{ $color }“
prefs-theme-readability = Lesbarkeit
prefs-theme-readability-ok = Alle Texte und Bedienelemente sind gut lesbar.
prefs-theme-readability-problem =
    { $kind ->
        [graphic]
            { $severity ->
                [invisible] Die Farbe „{ $color }“ ist auf „{ $background }“ fast unsichtbar.
               *[hard] Die Farbe „{ $color }“ ist auf „{ $background }“ schwer zu erkennen.
            }
       *[text]
            { $severity ->
                [invisible] Die Farbe „{ $color }“ ist auf „{ $background }“ fast unsichtbar.
                [hard] Die Farbe „{ $color }“ ist auf „{ $background }“ schwer zu lesen.
               *[weak] Die Farbe „{ $color }“ ist auf „{ $background }“ lesbar, aber nicht gut genug für Menschen, die schlecht sehen.
            }
    }
prefs-theme-readability-same =
    { $count ->
        [one] Die Farbe „{ $culprit }“ hat dasselbe Problem mit einer weiteren Farbe.
       *[other] Die Farbe „{ $culprit }“ hat dasselbe Problem mit { $count } weiteren Farben.
    }
prefs-theme-readability-advice =
    { $advice ->
        [either]
            { $direction ->
                [lighter]
                    { $partner-direction ->
                        [lighter] Machen Sie die Farbe „{ $culprit }“ heller oder die Farbe „{ $partner }“ heller.
                       *[darker] Machen Sie die Farbe „{ $culprit }“ heller oder die Farbe „{ $partner }“ dunkler.
                    }
               *[darker]
                    { $partner-direction ->
                        [lighter] Machen Sie die Farbe „{ $culprit }“ dunkler oder die Farbe „{ $partner }“ heller.
                       *[darker] Machen Sie die Farbe „{ $culprit }“ dunkler oder die Farbe „{ $partner }“ dunkler.
                    }
            }
        [restore] Keine hellere oder dunklere Farbe anstelle von „{ $culprit }“ reicht aus: Klicken Sie in ihrer Zeile auf „{ prefs-theme-restore }“.
       *[change]
            { $direction ->
                [lighter] Machen Sie die Farbe „{ $culprit }“ heller.
               *[darker] Machen Sie die Farbe „{ $culprit }“ dunkler.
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
prefs-theme-text-size = Textgröße
prefs-theme-family-ui = Schrift der Oberfläche
prefs-theme-family-numeric = Schrift für Zahlen
prefs-theme-family-code = Schrift für Pfade und Details
prefs-theme-family-inter = Inter
prefs-theme-family-inter-tabular = Inter, gleich breite Ziffern
prefs-theme-family-mono = JetBrains Mono
prefs-theme-lines = Linien, Ecken und Schatten
prefs-theme-shape-corners = Abgerundete Ecken
prefs-theme-shape-lines = Linienstärke
prefs-theme-shape-focus = Stärke der Fokus-Dekoration
prefs-theme-shape-shadow-blur = Unschärfe des Schattens
prefs-theme-shape-shadow-distance = Abstand des Schattens
prefs-theme-shape-dialog-frame = Stärke des Dialograhmens
prefs-theme-density = Dichte
prefs-theme-density-comfortable = Komfortabel
prefs-theme-density-compact = Kompakt
prefs-theme-pixels = { $value } px
prefs-theme-percent = { $value } %
## Theme files (F2.12b2b, ADR-0052; glossary: import, export, theme). As the shortcut files' texts
## above: file-filter-themes names the file type in the system's chooser; the error texts follow
## the project's and the shortcuts' wording. $file is a file's whole name, $count a number of
## entries.

prefs-theme-import = Importieren…
prefs-theme-export = Exportieren…
file-filter-themes = { app-name }-Darstellungen
file-import-theme-title = Darstellung importieren
file-export-theme-title = Darstellung exportieren
prefs-theme-imported-title = Darstellung importiert
prefs-theme-imported-unused = Nicht verwendete Einträge aus „{ $file }“: { $count }
prefs-theme-import-error-title = „{ $file }“ kann nicht importiert werden
prefs-theme-import-error-not-theme = Die Datei ist keine { app-name }-Darstellungsdatei.
prefs-theme-import-error-newer = Die Datei wurde mit einer neueren Version von { app-name } gespeichert. Installieren Sie die neueste Version, um sie zu importieren.
prefs-theme-import-error-damaged = Die Datei ist beschädigt: Sie kann nicht als { app-name }-Darstellung gelesen werden.
prefs-theme-export-error-title = „{ $file }“ kann nicht exportiert werden
## The colour picker in the theme editor (F2.12b3b; glossary: color_picker_parts). prefs-theme-choose
## names the swatch button that opens the picker, $color the colour's name (a row of the editor).
## The three parts are named for screen readers, in plain words: the square (intensity, i.e.
## saturation, and brightness), the strip of hues, the strip of transparency.

prefs-theme-choose = Farbe „{ $color }“ auswählen
prefs-theme-picker-square = Intensität und Helligkeit
prefs-theme-picker-hue = Farbton
prefs-theme-picker-alpha = Transparenz
prefs-theme-delete-title = Die Darstellung „{ $name }“ löschen?
prefs-theme-delete-message = Ihre Farben gehen verloren.
dialog-delete = Löschen
theme-color-surface = Fenster-Hintergrund
theme-color-surface-raised = Bereichs-Hintergrund
theme-color-surface-sunken = Eingabefeld-Hintergrund
theme-color-surface-overlay = Menü- und Dialog-Hintergrund
theme-color-border = Rahmen und Trennlinien
theme-color-control-border = Rahmen der Bedienelemente
theme-color-text = Normaler Text
theme-color-text-muted = Sekundärer Text
theme-color-text-disabled = Deaktivierter Text
theme-color-accent = Akzentfarbe
theme-color-accent-hover = Akzentfarbe unter dem Zeiger
theme-color-accent-pressed = Akzentfarbe (gedrückt)
theme-color-on-accent = Text auf der Akzentfarbe
theme-color-accent-text = Text in der Akzentfarbe
theme-color-control = Knopf-Hintergrund
theme-color-control-hover = Knopf-Hintergrund unter dem Zeiger
theme-color-control-pressed = Knopf-Hintergrund (gedrückt)
theme-color-selection = Auswahl-Hintergrund
theme-color-on-selection = Ausgewählter Text
theme-color-focus = Fokus-Dekoration
theme-color-error = Fehler
theme-color-warning = Warnungen
theme-color-success = Erfolg
theme-color-shadow = Schatten
theme-color-paper = Partiturpapier
theme-color-ink = Partiturtinte
theme-color-ink-selected = Partiturauswahl
theme-color-selection-fill = Partiturauswahl-Hintergrund

## The notation view (F2.21a2, ADR-0061 NV6): the name assistive technologies give the score, and
## the description read after it, the number of pages ($count, a whole number from 1).
score-view = Partitur
score-view-pages =
    { $count ->
        [one] { $count } Seite
       *[other] { $count } Seiten
    }
# Since F2.21c2a (ADR-0063 SL5), with what is selected: $selected objects (a whole number from
# 1; glossary: selected_items), or a range of $bars bars on $staves staves (glossary: measure,
# staff). One message each, so every language builds its own sentence.
score-view-pages-objects =
    { $count ->
        [one] { $count } Seite
       *[other] { $count } Seiten
    }, { $selected ->
        [one] { $selected } Element ausgewählt
       *[other] { $selected } Elemente ausgewählt
    }
score-view-pages-range =
    { $count ->
        [one] { $count } Seite
       *[other] { $count } Seiten
    }, { $bars ->
        [one] { $bars } Takt
       *[other] { $bars } Takte
    } auf { $staves ->
        [one] { $staves } Notenzeile
       *[other] { $staves } Notenzeilen
    } ausgewählt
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
        [one] { $count } Element ausgewählt
       *[other] { $count } Elemente ausgewählt
    }
score-pitch =
    { $step ->
        [c] { $alter ->
           *[natural] C
            [sharp] Cis
            [flat] Ces
            [double-sharp] Cisis
            [double-flat] Ceses
            [triple-sharp] Cisisis
            [triple-flat] Ceseses
        }
        [d] { $alter ->
           *[natural] D
            [sharp] Dis
            [flat] Des
            [double-sharp] Disis
            [double-flat] Deses
            [triple-sharp] Disisis
            [triple-flat] Deseses
        }
        [e] { $alter ->
           *[natural] E
            [sharp] Eis
            [flat] Es
            [double-sharp] Eisis
            [double-flat] Eses
            [triple-sharp] Eisisis
            [triple-flat] Eseses
        }
        [f] { $alter ->
           *[natural] F
            [sharp] Fis
            [flat] Fes
            [double-sharp] Fisis
            [double-flat] Feses
            [triple-sharp] Fisisis
            [triple-flat] Feseses
        }
        [g] { $alter ->
           *[natural] G
            [sharp] Gis
            [flat] Ges
            [double-sharp] Gisis
            [double-flat] Geses
            [triple-sharp] Gisisis
            [triple-flat] Geseses
        }
        [a] { $alter ->
           *[natural] A
            [sharp] Ais
            [flat] As
            [double-sharp] Aisis
            [double-flat] Ases
            [triple-sharp] Aisisis
            [triple-flat] Aseses
        }
       *[b] { $alter ->
           *[natural] H
            [sharp] His
            [flat] B
            [double-sharp] Hisis
            [double-flat] Heses
            [triple-sharp] Hisisis
            [triple-flat] Heseses
        }
    }{ $octave }
score-pitch-microtonal =
    { $step ->
        [c] C
        [d] D
        [e] E
        [f] F
        [g] G
        [a] A
       *[b] H
    }{ $octave } { $direction ->
        [down] minus
       *[up] plus
    } { $num }/{ $den } Ton
score-duration =
    { $dots ->
        [1] punktierte{" "}
        [2] doppelt punktierte{" "}
        [3] dreifach punktierte{" "}
        [4] vierfach punktierte{" "}
       *[0] {""}
    }{ $value ->
        [maxima] Maxima
        [longa] Longa
        [breve] Brevis
        [whole] ganze Note
        [half] halbe Note
       *[quarter] Viertelnote
        [eighth] Achtelnote
        [sixteenth] Sechzehntelnote
        [thirty-second] Zweiunddreißigstelnote
        [sixty-fourth] Vierundsechzigstelnote
        [hundred-twenty-eighth] Hundertachtundzwanzigstelnote
        [two-hundred-fifty-sixth] Zweihundertsechsundfünfzigstelnote
        [five-hundred-twelfth] Fünfhundertzwölftelnote
        [thousand-twenty-fourth] Tausendvierundzwanzigstelnote
    }
score-rest =
    { $dots ->
        [1] punktierte{" "}
        [2] doppelt punktierte{" "}
        [3] dreifach punktierte{" "}
        [4] vierfach punktierte{" "}
       *[0] {""}
    }{ $value ->
        [maxima] Maximapause
        [longa] Longapause
        [breve] Brevispause
        [whole] ganze Pause
        [half] halbe Pause
       *[quarter] Viertelpause
        [eighth] Achtelpause
        [sixteenth] Sechzehntelpause
        [thirty-second] Zweiunddreißigstelpause
        [sixty-fourth] Vierundsechzigstelpause
        [hundred-twenty-eighth] Hundertachtundzwanzigstelpause
        [two-hundred-fifty-sixth] Zweihundertsechsundfünfzigstelpause
        [five-hundred-twelfth] Fünfhundertzwölftelpause
        [thousand-twenty-fourth] Tausendvierundzwanzigstelpause
    }
score-rest-whole-bar =
    Ganztaktpause
score-reading-chord =
    Akkord aus { $count } Noten
score-reading-note-of =
    Note { $index } von { $count }
score-reading-tied =
    übergebunden
score-reading-let-ring =
    klingen lassen
score-reading-grace =
    { $kind ->
        [acciaccatura] Acciaccatura
       *[appoggiatura] Appoggiatura
    }
score-reading-voice =
    Stimme { $number }
score-reading-tuplet =
    { $kind ->
        [triplet] Triole
       *[other] N-tole { $actual }:{ $normal }
    }
score-reading-bar =
    Takt { $number }
score-reading-bar-unnumbered =
    Takt ohne Nummer
score-reading-unnumbered =
    ohne Nummer
score-reading-beat =
    Schlag { $beat }
score-reading-beat-between =
    Schlag { $beat } und { $num }/{ $den }
score-reading-staff =
    { $instrument }
score-reading-staff-of =
    { $instrument }, Notenzeile { $staff }
score-reading-range =
    { $bars ->
        [one] { $bars } Takt
       *[other] { $bars } Takte
    } auf { $staves ->
        [one] { $staves } Notenzeile
       *[other] { $staves } Notenzeilen
    } ausgewählt, { $bars ->
        [one] Takt { $from }
       *[other] von Takt { $from } bis Takt { $to }
    }, { $staves ->
        [one] { $first }
       *[other] von { $first } bis { $last }
    }
# F2.21c2b2b (ADR-0065 RD9): what the screen reader says about the other objects. Same shape as
# a note's: what it is, then where ($place is an already read "measure 4, beat 1" or "beat 1";
# $what says which it starts with, bar or beat, for the languages whose preposition agrees with
# it), then whose. $clef, $kind, $mode, $mark select a name; $text is a dynamic's own text;
# $first and $last are instruments' names. Glossary: clef_names, key_names, barline_kinds,
# dynamic_words, hairpin, ottava_lines, group_brackets, slur.
score-reading-barline =
    { $kind ->
       *[single] Taktstrich
        [double] doppelter Taktstrich
        [final] Schlussstrich
        [repeat-start] Wiederholungszeichen Anfang
        [repeat-end] Wiederholungszeichen Ende
        [repeat-both] Wiederholungszeichen Ende und Anfang
    }
# F2.22b3 (ADR-0066 AH14): after the name of one selected bar, what its + or - shows.
score-reading-bar-more = voller als seine Taktart
score-reading-bar-less = kürzer als seine Taktart
score-reading-bar-end = Ende von { $bar }
# F2.22d3: a bar-repeat sign, then the bar it repeats ($bar is score-reading-bar). Glossary: bar_repeat.
# $bars is 1, 2 or 4, the bars the sign repeats (F2.22g); $bar is then score-reading-bars.
score-reading-bar-repeat =
    { $bars ->
       *[1] Taktwiederholung
        [2] Zweitaktwiederholung
        [4] Viertaktwiederholung
    }
score-reading-bar-repeat-source =
    { $bars ->
       *[other] wiederholt { $bar }
    }
score-reading-bars =
    { $bars ->
        [2] Takte { $from } und { $to }
       *[other] Takte { $from } bis { $to }
    }
score-reading-clef =
    { $clef ->
       *[treble] Violinschlüssel
        [treble-8vb] Violinschlüssel ottava bassa
        [treble-8va] Violinschlüssel ottava alta
        [treble-15mb] Violinschlüssel quindicesima bassa
        [treble-15ma] Violinschlüssel quindicesima alta
        [french-violin] französischer Violinschlüssel
        [bass] Bassschlüssel
        [bass-8vb] Bassschlüssel ottava bassa
        [bass-8va] Bassschlüssel ottava alta
        [baritone-f] Baritonschlüssel (F-Schlüssel)
        [sub-bass] Subbassschlüssel
        [soprano] Sopranschlüssel
        [mezzo-soprano] Mezzosopranschlüssel
        [alto] Altschlüssel
        [tenor] Tenorschlüssel
        [baritone-c] Baritonschlüssel (C-Schlüssel)
        [percussion] Schlagzeugschlüssel
    }
score-reading-clef-other = { $sign ->
        [g] G
        [f] F
       *[c] C
    }-Schlüssel, Linie { $line }
score-reading-key-signature = Tonart
score-key =
    { $mode ->
        [minor] { $step ->
           *[c] { $alter ->
               *[natural] c
                [sharp] cis
                [flat] ces
                [double-sharp] cisis
                [double-flat] ceses
                [triple-sharp] cisisis
                [triple-flat] ceseses
            }
            [d] { $alter ->
               *[natural] d
                [sharp] dis
                [flat] des
                [double-sharp] disis
                [double-flat] deses
                [triple-sharp] disisis
                [triple-flat] deseses
            }
            [e] { $alter ->
               *[natural] e
                [sharp] eis
                [flat] es
                [double-sharp] eisis
                [double-flat] eses
                [triple-sharp] eisisis
                [triple-flat] eseses
            }
            [f] { $alter ->
               *[natural] f
                [sharp] fis
                [flat] fes
                [double-sharp] fisis
                [double-flat] feses
                [triple-sharp] fisisis
                [triple-flat] feseses
            }
            [g] { $alter ->
               *[natural] g
                [sharp] gis
                [flat] ges
                [double-sharp] gisis
                [double-flat] geses
                [triple-sharp] gisisis
                [triple-flat] geseses
            }
            [a] { $alter ->
               *[natural] a
                [sharp] ais
                [flat] as
                [double-sharp] aisis
                [double-flat] ases
                [triple-sharp] aisisis
                [triple-flat] aseses
            }
            [b] { $alter ->
               *[natural] h
                [sharp] his
                [flat] b
                [double-sharp] hisis
                [double-flat] heses
                [triple-sharp] hisisis
                [triple-flat] heseses
            }
        }-Moll
        [dorian] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }-Dorisch
        [phrygian] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }-Phrygisch
        [lydian] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }-Lydisch
        [mixolydian] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }-Mixolydisch
        [locrian] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }-Lokrisch
        [none] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }
       *[major] { $step ->
           *[c] { $alter ->
               *[natural] C
                [sharp] Cis
                [flat] Ces
                [double-sharp] Cisis
                [double-flat] Ceses
                [triple-sharp] Cisisis
                [triple-flat] Ceseses
            }
            [d] { $alter ->
               *[natural] D
                [sharp] Dis
                [flat] Des
                [double-sharp] Disis
                [double-flat] Deses
                [triple-sharp] Disisis
                [triple-flat] Deseses
            }
            [e] { $alter ->
               *[natural] E
                [sharp] Eis
                [flat] Es
                [double-sharp] Eisis
                [double-flat] Eses
                [triple-sharp] Eisisis
                [triple-flat] Eseses
            }
            [f] { $alter ->
               *[natural] F
                [sharp] Fis
                [flat] Fes
                [double-sharp] Fisis
                [double-flat] Feses
                [triple-sharp] Fisisis
                [triple-flat] Feseses
            }
            [g] { $alter ->
               *[natural] G
                [sharp] Gis
                [flat] Ges
                [double-sharp] Gisis
                [double-flat] Geses
                [triple-sharp] Gisisis
                [triple-flat] Geseses
            }
            [a] { $alter ->
               *[natural] A
                [sharp] Ais
                [flat] As
                [double-sharp] Aisis
                [double-flat] Ases
                [triple-sharp] Aisisis
                [triple-flat] Aseses
            }
            [b] { $alter ->
               *[natural] H
                [sharp] His
                [flat] B
                [double-sharp] Hisis
                [double-flat] Heses
                [triple-sharp] Hisisis
                [triple-flat] Heseses
            }
        }-Dur
    }
score-reading-key-accidentals =
    { $kind ->
        [sharps] { $count ->
            [one] { $count } Kreuz
           *[other] { $count } Kreuze
        }
        [flats] { $count } Be
       *[none] keine Vorzeichen
    }
score-reading-key-none = ohne Vorzeichen
score-reading-key-follow = Tonart der Partitur
score-reading-dynamic =
    Dynamik { $mark ->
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
            [diminuendo] Diminuendo (Text)
           *[crescendo] Crescendo (Text)
        }
       *[wedge] { $kind ->
            [diminuendo] Diminuendo-Gabel
           *[crescendo] Crescendo-Gabel
        }
    }{ $niente ->
        [yes] { $kind ->
            [diminuendo] {" "}al niente
           *[crescendo] {" "}dal niente
        }
       *[no] {""}
    }
score-reading-slur = Bindebogen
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
       *[bracket] Klammer
        [sub-bracket] Unterklammer
    }
score-reading-group-span =
    { $same ->
        [yes] { $first }
       *[no] von { $first } bis { $last }
    }
score-reading-from =
    { $what ->
        [beat] von { $place }
       *[bar] von { $place }
    }
score-reading-to =
    { $what ->
        [beat] bis { $place }
       *[bar] bis { $place }
    }
