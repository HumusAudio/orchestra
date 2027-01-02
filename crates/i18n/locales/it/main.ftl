# SPDX-License-Identifier: GPL-3.0-or-later
#
# Orchestra interface messages — Italian. Terminology: crates/i18n/glossary.toml.

## Application

app-name = Orchestra

## Main menu

menu-file = File
    .mnemonic = f
menu-file-new = Nuovo
    .mnemonic = n
menu-file-open = Apri…
    .mnemonic = a
menu-file-save = Salva
    .mnemonic = s
menu-file-save-as = Salva come…
    .mnemonic = c
menu-file-quit = Esci
    .mnemonic = e
menu-edit = Modifica
    .mnemonic = m
menu-edit-undo = Annulla
    .mnemonic = a
menu-edit-redo = Ripristina
    .mnemonic = r
menu-edit-cut = Taglia
    .mnemonic = g
menu-edit-copy = Copia
    .mnemonic = c
menu-edit-paste = Incolla
    .mnemonic = i
# F2C.01b (ADR-0070 CP10, AO5): the selection written again right after itself. Glossary: repeat_selection.
menu-edit-repeat-selection = Ripeti la selezione
    .mnemonic = l
menu-edit-delete = Elimina
    .mnemonic = e
# F2.22b1 (ADR-0066 AH3): the bars themselves go, on every staff. Glossary: insert_bars.
menu-edit-delete-bars = Elimina le battute selezionate
    .mnemonic = b
menu-edit-select-all = Seleziona tutto
    .mnemonic = t
# F2.22f2 (ADR-0066 AB10): the next name of the same sound (C sharp, D flat). Glossary: next_spelling.
menu-edit-next-spelling = Cambia grafia enarmonica
    .mnemonic = f
menu-edit-respell = Riscrivi secondo l'armatura
    .mnemonic = s
menu-edit-preferences = Preferenze…
    .mnemonic = p
menu-view = Vista
    .mnemonic = v
menu-view-full-screen = Schermo intero
    .mnemonic = s
menu-view-zoom-in = Zoom avanti
    .mnemonic = a
menu-view-zoom-out = Zoom indietro
    .mnemonic = i
menu-view-actual-size = Dimensioni effettive
    .mnemonic = d
# F2.22d2a (ADR-0066 V1, V2): what is written on the selection. Glossary: menu_add, tuplet,
# plain_values, ottava_actions.
menu-add = Aggiungi
    .mnemonic = a
menu-add-instruments = Strumenti…
    .mnemonic = s
# F2.22b1 (ADR-0066 AH1): empty bars put in. Glossary: insert_bars.
menu-add-bars = Battute
    .mnemonic = b
menu-add-insert-bar = Inserisci una battuta prima
    .mnemonic = i
menu-add-insert-bars = Inserisci battute…
    .mnemonic = b
menu-add-append-bar = Aggiungi una battuta alla fine
    .mnemonic = a
menu-add-tuplets = Gruppi irregolari
    .mnemonic = g
menu-add-plain-values = Trasforma in note normali
    .mnemonic = r
# F2.22f1 (ADR-0066 AB1, AB5): dynamics and hairpins on the selection. The signs are written as in the
# score, with the word they stand for, the same in every language. Glossary: dynamics, hairpin,
# dynamic_words, dynamic_actions.
menu-add-dynamics = Dinamiche
    .mnemonic = d
menu-add-dynamic = Dinamica…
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
menu-add-hairpins = Forcelle
    .mnemonic = f
menu-add-crescendo = Forcella crescendo
    .mnemonic = c
menu-add-diminuendo = Forcella diminuendo
    .mnemonic = d
menu-add-crescendo-text = cresc. (testo)
    .mnemonic = t
menu-add-diminuendo-text = dim. (testo)
    .mnemonic = m
menu-add-ottavas = Linee di ottava
    .mnemonic = l
menu-add-ottava-alta = 8va alta
    .mnemonic = a
menu-add-ottava-bassa = 8va bassa
    .mnemonic = b
menu-add-quindicesima-alta = 15ma alta
    .mnemonic = m
menu-add-quindicesima-bassa = 15ma bassa
    .mnemonic = s
# F2.22f2 (ADR-0066 AB7): a slur over the selected notes. Glossary: slur.
menu-add-slur = Legatura di portamento
    .mnemonic = p
menu-add-key-signature = Armatura di chiave…
    .mnemonic = a
# F2.22b2 (ADR-0066 AH5-AH10): the meter, and how its beats are grouped. Glossary: group_beats.
menu-add-time-signature = Indicazione metrica…
    .mnemonic = i
menu-add-group-beats = Raggruppa i movimenti…
    .mnemonic = m
# F2.22g (ADR-0066 AG1): the submenu of the three signs that repeat bars. Glossary: bar_repeat.
menu-add-bar-repeats = Ripetizioni di battuta
    .mnemonic = r
menu-add-repeat-bar = Ripeti la battuta precedente
    .mnemonic = r
menu-add-repeat-two-bars = Ripeti le due battute precedenti
    .mnemonic = d
menu-add-repeat-four-bars = Ripeti le quattro battute precedenti
    .mnemonic = q
# F2.22d1 (ADR-0066 U9): how the music is laid out. Glossary: menu_format, layout_breaks,
# stem_actions.
menu-format = Formato
    .mnemonic = o
menu-format-system-break = Interruzione di sistema
    .mnemonic = s
menu-format-page-break = Interruzione di pagina
    .mnemonic = p
# F2.22b3 (ADR-0066 AH11): opens the dialog of bar-dialog-title. Glossary: bar_properties.
menu-format-bar-properties = Proprietà della battuta…
    .mnemonic = b
menu-format-flip-stem = Inverti direzione
    .mnemonic = v
menu-format-auto-stem = Direzione automatica dei gambi
    .mnemonic = d
# The notation view's movements of the selection (F2.21c2b1, ADR-0064 KS2): actions of the
# notation context, in no menu (no mnemonic); their names show in the shortcut editor.
action-notation-previous-bar = Vai alla battuta precedente
action-notation-next-bar = Vai alla battuta seguente
action-notation-extend-previous-bar = Aggiungi alla selezione: battuta precedente
action-notation-extend-next-bar = Aggiungi alla selezione: battuta seguente
action-notation-note-up = Seleziona la nota o il rigo superiore
action-notation-note-down = Seleziona la nota o il rigo inferiore
action-notation-first = Vai all'inizio della partitura
action-notation-last = Vai alla fine della partitura
# F2.22a2a (ADR-0066 SI4): the actions of note input. Glossary: note_input, note_input_actions,
# note_value_names, pitch_names (the letters' notes; German B is H).
action-notation-note-input = Attiva/disattiva inserimento note
action-notation-duration-64th = Imposta durata: semibiscroma
action-notation-duration-32nd = Imposta durata: biscroma
action-notation-duration-16th = Imposta durata: semicroma
action-notation-duration-eighth = Imposta durata: croma
action-notation-duration-quarter = Imposta durata: semiminima
action-notation-duration-half = Imposta durata: minima
action-notation-duration-whole = Imposta durata: semibreve
action-notation-duration-breve = Imposta durata: breve
action-notation-duration-longa = Imposta durata: lunga
action-notation-dot = Attiva/disattiva punto di valore
action-notation-enter-a = Inserisci la nota La
action-notation-enter-b = Inserisci la nota Si
action-notation-enter-c = Inserisci la nota Do
action-notation-enter-d = Inserisci la nota Re
action-notation-enter-e = Inserisci la nota Mi
action-notation-enter-f = Inserisci la nota Fa
action-notation-enter-g = Inserisci la nota Sol
action-notation-enter-rest = Inserisci pausa
# F2.22a2b (ADR-0066 SI4): chords and pitch. Glossary: chord_pitch_actions, pitch_names (German B is H).
action-notation-add-a = Aggiungi la nota La all'accordo
action-notation-add-b = Aggiungi la nota Si all'accordo
action-notation-add-c = Aggiungi la nota Do all'accordo
action-notation-add-d = Aggiungi la nota Re all'accordo
action-notation-add-e = Aggiungi la nota Mi all'accordo
action-notation-add-f = Aggiungi la nota Fa all'accordo
action-notation-add-g = Aggiungi la nota Sol all'accordo
action-notation-interval-2 = Inserisci intervallo: seconda superiore
action-notation-interval-3 = Inserisci intervallo: terza superiore
action-notation-interval-4 = Inserisci intervallo: quarta superiore
action-notation-interval-5 = Inserisci intervallo: quinta superiore
action-notation-interval-6 = Inserisci intervallo: sesta superiore
action-notation-interval-7 = Inserisci intervallo: settima superiore
action-notation-interval-8 = Inserisci intervallo: ottava superiore
action-notation-interval-9 = Inserisci intervallo: nona superiore
action-notation-octave-up = Alza di un'ottava
action-notation-octave-down = Abbassa di un'ottava
# F2.22c1 (ADR-0066 L1–L7): the double dot, the tie, and what is said when an edit is refused. Glossary: editing_actions, tie.
action-notation-double-dot = Attiva/disattiva doppio punto
action-notation-tie = Legatura di valore
# F2.22c2a (ADR-0066 M1, M6): the voices of note input. Glossary: voice, voice_actions.
action-notation-voice-1 = Usa la voce 1
action-notation-voice-2 = Usa la voce 2
action-notation-voice-3 = Usa la voce 3
action-notation-voice-4 = Usa la voce 4
# F2.22c2c2 (ADR-0066 M11, P9): the tuplets of Primary+2…9, in the Add menu since F2.22d2a.
# Glossary: tuplet, tuplet_names.
action-notation-tuplet-2 = Duina
    .mnemonic = d
action-notation-tuplet-3 = Terzina
    .mnemonic = t
action-notation-tuplet-4 = Quartina
    .mnemonic = q
action-notation-tuplet-5 = Quintina
    .mnemonic = u
action-notation-tuplet-6 = Sestina
    .mnemonic = s
action-notation-tuplet-7 = Settimina
    .mnemonic = e
action-notation-tuplet-8 = Ottina
    .mnemonic = o
action-notation-tuplet-9 = Novina
    .mnemonic = n
score-refused = Non è possibile qui
score-refused-tuplet = Taglierebbe un gruppo irregolare
score-refused-tuplet-fit = Non entra nel gruppo irregolare
# F2.22c2c2 (precision P9): refusals of Primary+2…9. Glossary: tuplet, barline, tuplet_names.
score-refused-tuplet-barline = Un gruppo irregolare non può attraversare la stanghetta
score-refused-tuplet-depth = Non si possono annidare altri gruppi irregolari
score-refused-tie = Nessuna nota della stessa altezza segue da legare
# F2.22d1 (ADR-0066 U1–U4): notes moved to another voice; $voice is its number (1 to 4), $count the
# notes left where they were. Glossary: voice_actions.
score-refused-voice = In quella voce c'è già un'altra nota
score-voice-moved = Spostato nella voce { $voice }
score-voice-moved-some = Spostato nella voce { $voice }, { $count ->
        [one] { $count } nota non aveva spazio
       *[other] { $count } note non avevano spazio
    }
# F2.22d1 (U5): Delete emptied $count bars, which stay. Glossary: measure, clear_measures.
score-measures-cleared = { $count ->
        [one] Battuta svuotata
       *[other] Battute svuotate
    }
# F2.22b1 (ADR-0066 AH2-AH4): bars put in, bars taken away on every staff, and why not.
score-measures-added = { $count ->
        [one] Battuta aggiunta
       *[other] { $count } battute aggiunte
    }
score-measures-deleted = { $count ->
        [one] Battuta eliminata
       *[other] { $count } battute eliminate
    }
# F2.22b2 (ADR-0066 AH5-AH10): a time signature read on the score ($meter is 7/8, $grouping 2+2+3),
# the beats of $count bars grouped, and why not. Glossary: group_beats.
score-reading-meter = indicazione metrica { $meter }
# F2.22b4 (ADR-0066 AI6): a time signature drawn as C or the cut C. $name is meter-common-time or
# meter-cut-time, $meter the numbers (4/4).
score-reading-meter-sign = indicazione metrica { $name }, { $meter }
score-reading-grouping = movimenti { $grouping }
score-measure-changed = Proprietà della battuta cambiate
score-beats-grouped = { $count ->
        [one] Movimenti raggruppati in una battuta
       *[other] Movimenti raggruppati in { $count } battute
    }
score-refused-meter-repeat = L'indicazione metrica non può cambiare sopra una ripetizione di battuta
score-refused-length-repeat = Una battuta non può cambiare durata sopra una ripetizione di battuta
score-refused-meter-pickup = La battuta in levare è più lunga di questa indicazione metrica
score-refused-first-meter = La prima indicazione metrica non si può eliminare: fai doppio clic per cambiarla
score-refused-beats = I movimenti si possono raggruppare solo in battute con la stessa indicazione metrica
score-refused-insert-repeat = Non si possono inserire battute dentro una ripetizione di battuta
score-refused-no-measures-left = Una partitura deve avere almeno una battuta
score-refused-too-many-measures = Una partitura non può avere così tante battute
# F2.22d2a (ADR-0066 V3–V8): $count lines added, tuplets unmade, objects removed by Delete, and two
# refusals. Glossary: ottava_actions, plain_values, objects_deleted.
score-ottava-added = { $count ->
        [one] Linea di ottava aggiunta
       *[other] Linee di ottava aggiunte
    }
score-tuplets-plain = { $count ->
        [one] Gruppo irregolare trasformato in note normali
       *[other] Gruppi irregolari trasformati in note normali
    }
score-objects-deleted = { $count ->
        [one] Oggetto eliminato
       *[other] Oggetti eliminati
    }
score-refused-ottava = Qui c'è già una linea di ottava
score-refused-ottava-tie = Una nota legata uscirebbe dalla linea di ottava
# F2.22f1 (ADR-0066 AB2–AB6): after a dynamic or a hairpin was put on the selection ($count of them,
# one per instrument), or only changed; when the same one was there already; why a hairpin cannot
# be put. Glossary: dynamic_actions.
score-dynamic-added = { $count ->
        [one] Dinamica aggiunta
       *[other] Dinamiche aggiunte
    }
score-dynamic-changed = { $count ->
        [one] Dinamica cambiata
       *[other] Dinamiche cambiate
    }
score-hairpin-added = { $count ->
        [one] Forcella aggiunta
       *[other] Forcelle aggiunte
    }
score-hairpin-changed = { $count ->
        [one] Forcella cambiata
       *[other] Forcelle cambiate
    }
score-mark-there = C'è già
score-refused-hairpin = Qui c'è già una forcella
# F2.22f2 (ADR-0066 AB7–AB10): slurs put on the selection ($count of them), one opened or given up in note
# input, the side X put them on; why S or J did nothing. Glossary: slur, slur_actions, next_spelling.
score-slur-added = { $count ->
        [one] Legatura di portamento aggiunta
       *[other] Legature di portamento aggiunte
    }
score-slur-opened = Legatura di portamento aperta
score-slur-cancelled = Legatura di portamento annullata
score-slur-above = Legatura di portamento sopra
score-slur-below = Legatura di portamento sotto
score-slur-flipped = Legature di portamento invertite
score-refused-slur = Non c'è una nota su cui chiudere la legatura di portamento
score-spelling-none = Queste note non hanno un'altra grafia
# F2.22d3 (ADR-0066 R1–R10): signs that repeat the previous bar (menu-add-repeat-bar): $count of them
# added, or removed by Delete; why something cannot be written under a sign, or a sign put. A
# selected sign is read by score-reading-bar-repeat below. Glossary: bar_repeat.
score-bar-repeats-added = { $count ->
        [one] Ripetizione di battuta aggiunta
       *[other] { $count } ripetizioni di battuta aggiunte
    }
score-bar-repeats-removed = { $count ->
        [one] Ripetizione di battuta tolta
       *[other] { $count } ripetizioni di battuta tolte
    }
score-refused-bar-repeat = Qui c'è una ripetizione di battuta: toglila prima
score-refused-repeat-first = Prima di questa battuta non ce ne sono abbastanza da ripetere
# F2.22g (AG2, AG4, AG8): the bars a two- or four-bar sign needs; a sign of another kind, or out of step
# with these bars, beside; a system or page break asked for, or found, between the bars of one sign.
score-refused-repeat-two = Questo segno occupa due battute: selezionale, o seleziona la prima se la seguente è vuota
score-refused-repeat-four = Questo segno occupa quattro battute: selezionale, o seleziona la prima se le seguenti sono vuote
score-refused-repeat-beside = C'è un'altra ripetizione di battuta di mezzo
score-refused-repeat-break = Un'interruzione di sistema o di pagina non può stare dentro una ripetizione di battuta
score-refused-repeat-length = La battuta da ripetere ha un'altra durata
score-refused-repeat-form = Una ripetizione di battuta non può attraversare un ritornello, una volta o un salto
score-refused-repeat-staff = Qui sono disegnate note di un altro rigo
# F2C.01b (ADR-0070, AO6-AO8): $count measures, or notes and rests, copied, cut, pasted; the signs a paste
# left out; then why music cannot be copied or pasted. Glossary: copy_music.
score-copied-measures = { $count ->
        [one] { $count } battuta copiata
       *[other] { $count } battute copiate
    }
score-copied-notes = { $count ->
        [one] { $count } nota o pausa copiata
       *[other] { $count } note e pause copiate
    }
score-cut-measures = { $count ->
        [one] { $count } battuta tagliata
       *[other] { $count } battute tagliate
    }
score-cut-notes = { $count ->
        [one] { $count } nota o pausa tagliata
       *[other] { $count } note e pause tagliate
    }
score-pasted-measures = { $count ->
        [one] { $count } battuta incollata
       *[other] { $count } battute incollate
    }
score-pasted-notes = { $count ->
        [one] { $count } nota o pausa incollata
       *[other] { $count } note e pause incollate
    }
score-pasted-signs-left = { $count ->
        [one] { $count } segno non incollato: qui ce n'è già uno che continua oltre la musica incollata
       *[other] { $count } segni non incollati: qui ce ne sono già altri che continuano oltre la musica incollata
    }
score-refused-copy-nothing = Le note di abbellimento si copiano con la nota a cui appartengono
score-refused-copy-scattered = Per copiare, seleziona note di fila in una sola voce, oppure battute intere
score-refused-copy-overfull = Una battuta con più note di quante ne può contenere non si può copiare
score-refused-copy-tuplet = Seleziona tutto il gruppo irregolare per copiarlo
score-refused-copy-repeat = Seleziona tutte le battute della ripetizione di battuta per copiarla
score-refused-paste-staves = Da qui in giù non ci sono abbastanza righi per quelli copiati
score-refused-paste-free = Le battute intere non si possono incollare sopra una battuta libera
score-refused-inside = Qui c'è una nota o una pausa già iniziata
score-refused-paste-place = Prima seleziona dove incollare
# F2C.01c (ADR-0070 AP5, AP7): why there is no music to paste on the system's clipboard, or why it did
# not take the music copied. Glossary: clipboard_music.
score-refused-clipboard-empty = Niente da incollare
score-refused-clipboard-other = Negli appunti c'è qualcos'altro, non musica di Orchestra
score-refused-clipboard-version = Questa musica è stata copiata con un'altra versione di Orchestra
score-refused-clipboard-unreadable = La musica negli appunti non si può leggere
score-refused-clipboard-failed = Gli appunti non sono disponibili
score-refused-copy-large = È troppa musica da copiare in una volta
# F2.22e2 (ADR-0068 AA1–AA7): what a score without instruments shows over its page and N says there
# (it names menu-add-instruments, the button beside it), then what the screen reader says after the
# Instruments dialog: $count instruments added or removed. Glossary: instruments_dialog.
score-no-instruments = La partitura non ha ancora strumenti. Aggiungine uno con Strumenti… per cominciare a scrivere.
score-instruments-added = { $count ->
        [one] { $count } strumento aggiunto
       *[other] { $count } strumenti aggiunti
    }
score-instruments-removed = { $count ->
        [one] { $count } strumento rimosso
       *[other] { $count } strumenti rimossi
    }
score-instruments-renamed = { $count ->
        [one] { $count } strumento rinominato
       *[other] { $count } strumenti rinominati
    }
# The dialog of menu-add-instruments: the list of kinds under their families, the score's list, a
# button under each, and what was just added or removed ($name is the instrument's name).
instruments-dialog-title = Strumenti
instruments-dialog-message = I nuovi strumenti vanno al loro posto abituale nella partitura, con una pausa in ogni battuta.
instruments-dialog-available = Strumenti disponibili
instruments-dialog-score = Nella partitura
instruments-dialog-add = Aggiungi
instruments-dialog-remove = Rimuovi
instruments-dialog-added = Aggiunto: { $name }
instruments-dialog-removed = Rimosso: { $name }
instruments-dialog-names = Nomi…
instruments-dialog-renamed = Rinominato: { $name }
# The dialog of instruments-dialog-names and of a double click on a name in the score. Suggest fills in
# the abbreviation of the instrument's kind; the last text shows under an empty name.
names-dialog-title = Nomi dello strumento
names-dialog-message = Il nome è stampato prima del primo sistema, l'abbreviazione prima degli altri.
names-dialog-name = Nome
names-dialog-abbreviation = Abbreviazione
names-dialog-suggest = Suggerisci
names-dialog-blank = Scrivi un nome.
# The families, headings of the list. Glossary: instrument_families.
instrument-family-woodwinds = Legni
instrument-family-brass = Ottoni
instrument-family-keyboards-plucked = Tastiere e corde pizzicate
instrument-family-voices = Voci
instrument-family-strings = Archi
# The key of a transposing instrument, beside its name in the list; in words, because the
# interface font has no flat sign. Glossary: instrument_keys.
instrument-in-b-flat = in Si bemolle
instrument-in-e-flat = in Mi bemolle
instrument-in-f = in Fa
# An instrument's name with its number when the score has several: "Violin 2".
instrument-numbered = { $name } { $number }
# The instruments: the name a new one gets, then the user's own text. The singing voices end in
# -voice: French writes the viola and the alto voice alike. Glossary: instrument_names.
instrument-piccolo = Ottavino
instrument-flute = Flauto
instrument-oboe = Oboe
instrument-english-horn = Corno inglese
instrument-clarinet = Clarinetto
instrument-bass-clarinet = Clarinetto basso
instrument-alto-saxophone = Sassofono contralto
instrument-tenor-saxophone = Sassofono tenore
instrument-baritone-saxophone = Sassofono baritono
instrument-bassoon = Fagotto
instrument-horn = Corno
instrument-trumpet = Tromba
instrument-trombone = Trombone
instrument-euphonium = Eufonio
instrument-tuba = Tuba
instrument-piano = Pianoforte
instrument-harpsichord = Clavicembalo
instrument-organ = Organo
instrument-harp = Arpa
instrument-guitar = Chitarra
instrument-soprano-voice = Soprano
instrument-mezzo-soprano-voice = Mezzosoprano
instrument-alto-voice = Contralto
instrument-tenor-voice = Tenore
instrument-baritone-voice = Baritono
instrument-bass-voice = Basso
instrument-violin = Violino
instrument-viola = Viola
instrument-cello = Violoncello
instrument-double-bass = Contrabbasso
# Their abbreviations, printed before every system but the first: the key above and -short.
# Glossary: instrument_abbreviations.
instrument-piccolo-short = Ott.
instrument-flute-short = Fl.
instrument-oboe-short = Ob.
instrument-english-horn-short = C. i.
instrument-clarinet-short = Cl.
instrument-bass-clarinet-short = Cl. b.
instrument-alto-saxophone-short = Sax. c.
instrument-tenor-saxophone-short = Sax. t.
instrument-baritone-saxophone-short = Sax. bar.
instrument-bassoon-short = Fg.
instrument-horn-short = Cor.
instrument-trumpet-short = Tr.
instrument-trombone-short = Trb.
instrument-euphonium-short = Euf.
instrument-tuba-short = Tba.
instrument-piano-short = Pf.
instrument-harpsichord-short = Clav.
instrument-organ-short = Org.
instrument-harp-short = Arpa
instrument-guitar-short = Chit.
instrument-soprano-voice-short = S.
instrument-mezzo-soprano-voice-short = Ms.
instrument-alto-voice-short = C.
instrument-tenor-voice-short = T.
instrument-baritone-voice-short = Bar.
instrument-bass-voice-short = B.
instrument-violin-short = Vl.
instrument-viola-short = Vla.
instrument-cello-short = Vc.
instrument-double-bass-short = Cb.
# F2.22d2b (ADR-0066 V9–V10, Q1–Q9): notes respelled by their key signature ($count of them, or none to
# change), then the dialog of menu-add-key-signature: its title, how far the key reaches, what
# happens to instruments with another key, the choice of the mode and the list of keys (named by
# score-key and score-reading-key-accidentals), with dialog-ok and dialog-cancel. Glossary:
# respell, key_dialog, key_signature.
score-respelled = { $count ->
        [one] { $count } nota riscritta
       *[other] { $count } note riscritte
    }
score-respelled-none = Le note sono già scritte secondo l'armatura
# The dialog of menu-add-dynamic (F2.22f1, ADR-0066 AB1), with dialog-ok and dialog-cancel: its title,
# what to type, the field's name. Glossary: dynamic_actions.
dynamic-dialog-title = Dinamica
dynamic-dialog-message = Scrivi un segno, per esempio mf o sfz, oppure delle parole, per esempio più f. Va all'inizio della selezione e vale per tutto lo strumento.
dynamic-dialog-label = Dinamica
# The dialog of menu-add-insert-bars (F2.22b1, ADR-0066 AH1), with dialog-ok and dialog-cancel: how
# many bars, where they go, and what shows under a number it cannot use. Glossary: insert_bars.
bars-dialog-title = Inserisci battute
bars-dialog-message = Le nuove battute sono vuote su tutti i righi.
bars-dialog-count = Numero di battute
bars-dialog-place = Dove
bars-dialog-before = Prima della selezione
bars-dialog-after = Dopo la selezione
bars-dialog-start = All'inizio della partitura
bars-dialog-end = Alla fine della partitura
bars-dialog-wrong = Scrivi un numero da 1 a { $most }.
# The dialogs of menu-add-time-signature and menu-add-group-beats (F2.22b2, ADR-0066 AH5-AH10), with
# dialog-ok and dialog-cancel. $number is the whole numerator (7), $meter what was typed (7/8).
# Glossary: group_beats.
meter-dialog-title = Indicazione metrica
meter-dialog-message = Vale dall'inizio della prima battuta selezionata fino all'indicazione metrica successiva, e la musica compresa viene riscritta nelle nuove battute.
meter-dialog-common = Indicazioni metriche comuni
# F2.22b4 (ADR-0066 AI3): the rows of C and the cut C, $name being one of the two names. Glossary:
# common_time.
meter-dialog-sign = { $meter }, { $name }
meter-common-time = tempo ordinario
meter-cut-time = tempo tagliato
meter-dialog-meter = Indicazione metrica
meter-dialog-beats = Raggruppamento dei movimenti
meter-dialog-keep = Mantieni il contenuto delle battute
meter-dialog-usual = Movimenti consueti
meter-dialog-choose = Scegli un raggruppamento
meter-dialog-whole = { $number }, senza gruppi
meter-dialog-wrong = Scrivi un'indicazione metrica, per esempio 7/8, 3+2+2/8, C o C|.
meter-dialog-missing = Scegli come sono raggruppati i movimenti.
meter-dialog-later = Il raggruppamento si può cambiare in seguito, battuta per battuta, con Raggruppa i movimenti…
meter-dialog-total = Scrivi gruppi la cui somma sia { $meter }, per esempio 2+2+3 per 7/8.
beats-dialog-title = Raggruppa i movimenti
beats-dialog-message = Cambia il modo di contare i movimenti delle battute selezionate e le loro travature, non l'indicazione metrica.
beats-dialog-section = Come l'indicazione metrica
# The dialog of menu-format-bar-properties (F2.22b3, ADR-0066 AH11-AH12), with dialog-ok and
# dialog-cancel. $meter is the bar's time signature (4/4), $most the highest number.
# Glossary: bar_properties, pickup.
bar-dialog-title = Proprietà della battuta
bar-dialog-message = Cambiano solo la prima battuta selezionata, la cui indicazione metrica è { $meter }.
bar-dialog-kind = Tipo di battuta
bar-dialog-normal = Normale
bar-dialog-pickup = In levare
bar-dialog-irregular = Incompleta o più lunga
bar-dialog-free = Libera, senza misura
bar-dialog-length = Durata effettiva
bar-dialog-uncounted = Escludi dal conteggio delle battute
bar-dialog-restart = Ricomincia la numerazione da
bar-dialog-wrong-length = Scrivi una durata, per esempio 1/4 o 5/8.
bar-dialog-wrong-pickup = Una battuta in levare è più corta di { $meter }.
bar-dialog-wrong-restart = Scrivi un numero da 0 a { $most }, oppure lascia vuoto il campo.
key-dialog-title = Armatura di chiave
key-dialog-message = La tonalità vale dall'inizio della prima battuta selezionata fino al cambio di armatura successivo.
key-dialog-instruments = È la tonalità in suoni reali: gli strumenti traspositori mostrano la loro. Gli strumenti con un'armatura propria la tengono.
key-dialog-mode = Modo
key-dialog-major = Maggiore
key-dialog-minor = Minore
key-dialog-keys = Tonalità
# F2.22d1 (U7, U10): $count breaks added or removed. Glossary: layout_breaks.
score-break-system = { $count ->
        [one] Interruzione di sistema aggiunta
       *[other] Interruzioni di sistema aggiunte
    }
score-break-page = { $count ->
        [one] Interruzione di pagina aggiunta
       *[other] Interruzioni di pagina aggiunte
    }
score-break-removed = { $count ->
        [one] Interruzione rimossa
       *[other] Interruzioni rimosse
    }
# F2.22a2a (choice J8): what the screen reader says entering and leaving note input; $duration
# is the duration of the next entry, read as score-duration reads a note's value.
score-note-input-on = Inserimento note, { $duration }
score-note-input-off = Inserimento note disattivato
# F2.22c2a (precision M6): note input entered in a voice other than the first, and a voice chosen;
# $voice is its number (2 to 4 entering note input, 1 to 4 when chosen).
score-note-input-on-voice = Inserimento note, voce { $voice }, { $duration }
score-note-input-voice = Voce { $voice }
# F2.22c2b (ADR-0066 M10, choice N5): what the screen reader says after X or the automatic
# stem direction; $count is the number of chords. Glossary: stem, stem_actions.
score-stems-up = { $count ->
        [one] Gambo in su
       *[other] Gambi in su
    }
score-stems-down = { $count ->
        [one] Gambo in giù
       *[other] Gambi in giù
    }
score-stems-flipped = Gambi invertiti
score-stems-auto = { $count ->
        [one] Gambo automatico
       *[other] Gambi automatici
    }
menu-help = Aiuto
    .mnemonic = i
menu-help-contents = Guida per l'utente
    .mnemonic = g
menu-help-about = Informazioni su { app-name }
    .mnemonic = i

## macOS's own menus (F2.11e2, ADR-0048 AM9; glossary: mac_settings … mac_bring_all_to_front).
## Shown only in the system's menu bar on macOS: the application menu (Settings, Services, Hide,
## Hide Others, Show All, Quit) and the Window menu (Minimize, Zoom, Bring All to Front). The
## names are Apple's own in each language, so they match every other Mac program; { app-name }
## is the program's name, placed where the language wants it. No mnemonics: macOS has none.

menu-mac-settings = Impostazioni…
menu-mac-services = Servizi
menu-mac-hide = Nascondi { app-name }
menu-mac-hide-others = Nascondi altre
menu-mac-show-all = Mostra tutte
menu-mac-quit = Esci da { app-name }
menu-mac-window = Finestra
menu-mac-minimize = Contrai
menu-mac-zoom = Ridimensiona
menu-mac-bring-all-to-front = Porta tutto in primo piano

## Our title bar's window buttons (F2.11b2, ADR-0049 TB10; glossary: window_close …
## window_minimize). Drawn only where the system draws no frame (GNOME on Wayland), so the names
## are GTK's own; they are what assistive technologies read and the buttons' tooltips.
## "restore" is the Maximise button's name while the window is maximised.

window-close = Chiudi
window-maximize = Massimizza
window-restore = Ripristina
window-minimize = Minimizza

## Keys' names in shortcuts, as menus write them next to an item, joined by "+" (glossary:
## key_ctrl … key_numpad; ADR-0048 AM12, F2.11d2a). $number is a function key's number (1–24),
## $digit a digit of the numeric keypad (0–9).

key-ctrl = Ctrl
key-shift = Maiusc
key-alt = Alt
key-super = Super
key-windows = Win
key-enter = Invio
key-escape = Esc
key-tab = Tab
key-space = Spazio
key-backspace = Backspace
key-delete = Canc
key-insert = Ins
key-home = Home
key-end = Fine
key-page-up = PgSu
key-page-down = PgGiù
key-left = Sinistra
key-right = Destra
key-up = Su
key-down = Giù
key-menu = Menu
key-function = F{ $number }
key-numpad = Num { $digit }

## Status bar (glossary: measure → "battuta", feminine: the participle agrees)

status-measures-selected =
    { $count ->
        [one] { $count } battuta selezionata
       *[other] { $count } battute selezionate
    }

## Dialog buttons (glossary: restore_defaults, ok, cancel, dialog_close)

dialog-restore-defaults = Ripristina predefiniti
dialog-ok = OK
dialog-cancel = Annulla
dialog-close = Chiudi

## The About dialog (F2.12a3b, ADR-0050 DG10; glossary: about, version, license, source_code,
## bundled_fonts, all_rights_reserved, logo). Its title is menu-help-about. $version is the
## program's version ("0.0.0"), $url the source repository's address; the fonts' and the
## licences' names are proper names and stay in English.

about-version = Versione { $version }
about-license = Software libero con Licenza GNU General Public versione 3 o successive.
about-logo-notice = Il logo è © 2026 Emanuele Rainoldi, tutti i diritti riservati: non è coperto da questa licenza.
about-source = Codice sorgente: { $url }
about-fonts = Tipi di carattere inclusi: Inter, Bravura e JetBrains Mono, con licenza SIL Open Font License 1.1.
about-logo = Logo di { app-name }

## The Preferences (F2.12a4a, ADR-0050 DG8–DG9; glossary: preferences, preferences_section,
## appearance, theme, theme_mode, system_mode, light, dark, blinking_cursor, theme_pairs). The
## title has no ellipsis (the menu item has one). The pairs' names are the ten built-in themes
## of ADR-0037 T1, translated where they are common words (owner's choice 8 of F2.12a4a).

prefs-title = Preferenze
prefs-sections = Sezioni
prefs-section-appearance = Aspetto
prefs-theme = Tema
prefs-mode = Modalità
prefs-mode-system = Sistema
prefs-mode-light = Chiaro
prefs-mode-dark = Scuro
# The score's paper (ADR-0062, F2.21c1; glossary: score_paper_ink, score_paper_choice): which
# colours the page of the score takes, apart from the Mode. The values agree with "paper"
# (light paper, dark paper); the last one makes the page follow the Mode.
prefs-paper = Carta della partitura
prefs-paper-light = Chiara
prefs-paper-dark = Scura
prefs-paper-theme = Come il tema
prefs-caret-blink = Cursore lampeggiante
theme-absolute = Assoluto
theme-graphite = Grafite
theme-signal = Segnale
theme-parchment = Pergamena
theme-slate = Ardesia
theme-studio = Studio
theme-forest = Foresta
theme-lagoon = Laguna
theme-nocturne = Notturno
theme-snow = Neve

## The Preferences' Language and Keyboard sections (F2.12a4b1; glossary: language, keyboard,
## system_language, fine_adjustment, language_names). The languages' names are each written in
## its own language, the same in every catalogue (owner's choice 1 of F2.12a4b1). A new language
## applies at once (F2.13, ADR-0053); *System language* names, in brackets, the language the
## system's languages give ($language: one of the six names below, as written there).

prefs-section-language = Lingua
prefs-section-keyboard = Tastiera
prefs-language = Lingua
prefs-language-system = Lingua del sistema ({ $language })
prefs-fine-modifier = Regolazione fine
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

prefs-section-playback = Riproduzione
prefs-playback-intro = Come vengono suonati gli accenti e i segni dinamici. Questi valori sono personali: valgono per tutti i progetti.
prefs-playback-articulations = Accenti di articolazione
prefs-playback-dynamic-accents = Accenti dinamici
prefs-playback-changes = Cambi di livello
prefs-playback-louder = Più forte di
prefs-playback-back = Torna in
prefs-playback-held = Tenuto per
prefs-playback-change = Cambia in
prefs-playback-ms = { $value } ms
prefs-playback-step = { $value }
articulation-soft-accent = Accento leggero
articulation-stress = Accentuato
articulation-accent = Accento
articulation-marcato = Marcato
articulation-unstress = Non accentato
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

file-untitled = Senza titolo
file-filter-project = Progetto { app-name }
file-open-title = Apri progetto
file-save-title = Salva progetto come
file-chooser-unavailable-title = Impossibile scegliere i file
file-chooser-unavailable-message = { app-name } usa la finestra del desktop per scegliere i file, ma nessun servizio del desktop la fornisce. Serve il pacchetto xdg-desktop-portal insieme a quello del desktop in uso (per esempio xdg-desktop-portal-kde o xdg-desktop-portal-gnome).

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
project-save-changes-title = Salvare le modifiche a «{ $name }»?
project-save-changes-message = Le modifiche andranno perse se non le salvi.
dialog-save = Salva
dialog-dont-save = Non salvare
project-replace-title = Esiste già un file con nome «{ $file }». Sostituirlo?
project-replace-message = Sostituendolo, il suo contenuto verrà sovrascritto.
dialog-replace = Sostituisci
project-new-error-title = Impossibile creare un nuovo progetto
project-new-error-message = È un errore di { app-name }: per favore segnalalo.
project-open-error-title = Impossibile aprire «{ $file }»
project-open-error-not-found = Il file non esiste o non è accessibile al momento.
project-open-error-permission = { app-name } non ha il permesso di leggere questo file.
project-open-error-read = Non è stato possibile leggere il file.
project-open-error-too-large = Il file è più grande di quanto { app-name } possa aprire.
project-open-error-not-project = Il file non è un progetto di { app-name }.
project-open-error-newer = Il progetto è stato salvato con una versione più recente di { app-name }. Installa l'ultima versione per aprirlo.
project-open-error-damaged = Il file è danneggiato: una sua parte non si può leggere come progetto di { app-name }.
project-save-error-title = Impossibile salvare «{ $file }»
project-save-error-permission = { app-name } non ha il permesso di scrivere questo file o la sua cartella.
project-save-error-full = Non c'è abbastanza spazio sul disco.
project-save-error-write = Non è stato possibile scrivere il file.
project-save-error-internal = Non è stato possibile preparare il progetto per il salvataggio. È un errore di { app-name }: per favore segnalalo.
project-save-error-kept = Il file che c'era già, se c'era, è rimasto com'era.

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

recovery-title = Recuperare le modifiche non salvate?
recovery-message = { app-name } si è chiuso inaspettatamente. Vuoi recuperare le modifiche non salvate a «{ $name }»?
recovery-age-now = Salvate automaticamente meno di un minuto fa.
recovery-age-minutes = { $count ->
    [one] Salvate automaticamente { $count } minuto fa.
   *[other] Salvate automaticamente { $count } minuti fa.
}
recovery-age-hours = { $count ->
    [one] Salvate automaticamente { $count } ora fa.
   *[other] Salvate automaticamente { $count } ore fa.
}
recovery-age-days = { $count ->
    [one] Salvate automaticamente { $count } giorno fa.
   *[other] Salvate automaticamente { $count } giorni fa.
}
recovery-original-changed = «{ $file }» è stato salvato dopo di allora.
dialog-recover = Recupera
dialog-discard = Scarta
dialog-later = Più tardi
recovery-unreadable-title = Non è possibile recuperare le modifiche non salvate
recovery-unreadable-damaged = La copia salvata automaticamente è danneggiata.
recovery-unreadable-newer = La copia è stata salvata da una versione più recente di { app-name }. Installa l'ultima versione per recuperarla.
recovery-unreadable-choice = Scarta la copia, oppure scegli Più tardi per ricevere di nuovo la domanda al prossimo avvio di { app-name }.
recovery-discard-error-title = Non è possibile scartare le modifiche non salvate
recovery-discard-error-permission = { app-name } non ha il permesso di eliminare la copia salvata automaticamente.
recovery-discard-error-other = Non è stato possibile eliminare la copia salvata automaticamente.
recovery-discard-error-again = La domanda verrà ripetuta al prossimo avvio di { app-name }.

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

prefs-section-saving = Salvataggio
prefs-saving-intro = Finché un progetto ha modifiche non salvate, { app-name } ne tiene una copia, così puoi recuperare il lavoro se il programma si chiude inaspettatamente. La copia non sostituisce mai il tuo file.
prefs-autosave = Salva automaticamente
prefs-autosave-every = { $count ->
    [one] Salva una copia ogni minuto
   *[other] Salva una copia ogni { $count } minuti
}
prefs-autosave-interval = Intervallo tra le copie
prefs-saving-folder = Le copie sono tenute in questa cartella:
autosave-unavailable-title = Il salvataggio automatico non è disponibile
autosave-unavailable-none = Questo sistema non indica una cartella in cui { app-name } possa tenere le copie di recupero.
autosave-unavailable-folder = { app-name } non è riuscito a usare la cartella delle copie di recupero.
autosave-permission = { app-name } non ha il permesso di scrivere nella cartella delle copie di recupero.
autosave-unavailable-effect = Se { app-name } si chiude inaspettatamente, le modifiche non salvate non si possono recuperare. Salva funziona come sempre.
autosave-error-title = Impossibile salvare automaticamente il tuo lavoro
autosave-error-write = Non è stato possibile scrivere la copia di recupero.
autosave-error-kept = Il tuo lavoro non è perso: puoi ancora salvarlo con Salva. Questo messaggio non comparirà più finché il salvataggio automatico non tornerà a funzionare.

## The shortcut editor in the Preferences' Keyboard section (F2.12c1, ADR-0048 AM7; glossary:
## shortcut, command, reassign, add, remove, search, restore_defaults, key_escape). $command and
## $owner are commands' names as the menus write them ("Save as…" keeps its ellipsis); $shortcut is a
## shortcut written as the menus write it ("Ctrl+Shift+S", "⇧⌘S"); $search is what the user typed in
## the search field. prefs-shortcut-capture is shown inside the box that waits for the keys;
## prefs-shortcut-fixed under it when a key that cannot be assigned is pressed. The two questions
## come when the shortcut, or a default being restored, belongs to another command; their button
## is dialog-reassign, with dialog-cancel.

prefs-shortcuts = Scorciatoie
prefs-shortcuts-search = Cerca comandi
prefs-shortcuts-commands = Comandi
prefs-shortcuts-no-match = Nessun comando corrisponde a «{ $search }».
prefs-shortcuts-of = Scorciatoie di «{ $command }»
prefs-shortcuts-none = Nessuna scorciatoia
prefs-shortcut-add = Aggiungi…
prefs-shortcut-remove = Rimuovi
prefs-shortcuts-restore-all = Ripristina tutte le scorciatoie
prefs-shortcut-capture = Premi la scorciatoia, oppure Esc per annullare
prefs-shortcut-capture-name = Nuova scorciatoia per «{ $command }»
prefs-shortcut-fixed = { $shortcut } non si può assegnare: serve per spostarsi nel programma, per i menu o al sistema.
prefs-shortcut-conflict-title = { $shortcut } è già assegnata a «{ $owner }»
prefs-shortcut-conflict-message = Assegnarla invece a «{ $command }»? «{ $owner }» non l'avrà più.
prefs-shortcut-restore-conflict-title = Alcune scorciatoie predefinite di «{ $command }» sono assegnate ad altri comandi
prefs-shortcut-restore-conflict-message = Restituirle a «{ $command }»? Gli altri comandi non le avranno più.
dialog-reassign = Riassegna

## Importing and exporting the shortcuts (F2.12c2, ADR-0051; glossary: import, export, shortcut,
## replace). $file is a file's whole name ("Mine.orchestra-shortcuts"); $count a number of entries.
## file-shortcuts-name is the name proposed when exporting, without the extension (the program adds
## ".orchestra-shortcuts"). The question comes before an import replaces shortcuts the user had
## changed (buttons: dialog-replace, dialog-cancel). The report comes after an import when some
## entries of the file could not be used. The errors' other messages are those of the project's
## (project-open-error-*, project-save-error-*).

prefs-shortcuts-import = Importa…
prefs-shortcuts-export = Esporta…
file-filter-shortcuts = Scorciatoie di { app-name }
file-import-shortcuts-title = Importa scorciatoie
file-export-shortcuts-title = Esporta scorciatoie
file-shortcuts-name = Scorciatoie
prefs-shortcuts-import-question-title = Sostituire le tue scorciatoie con quelle di «{ $file }»?
prefs-shortcuts-import-question-message = Le scorciatoie che hai cambiato andranno perse.
prefs-shortcuts-imported-title = Scorciatoie importate
prefs-shortcuts-imported-unused = Voci di «{ $file }» non usate: { $count }
prefs-shortcuts-import-error-title = Impossibile importare «{ $file }»
prefs-shortcuts-import-error-not-shortcuts = Il file non è un file di scorciatoie di { app-name }.
prefs-shortcuts-import-error-newer = Il file è stato salvato con una versione più recente di { app-name }. Installa l'ultima versione per importarlo.
prefs-shortcuts-import-error-damaged = Il file è danneggiato: non si può leggere come scorciatoie di { app-name }.
prefs-shortcuts-export-error-title = Impossibile esportare «{ $file }»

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

prefs-theme-duplicate = Duplica
prefs-theme-delete = Elimina
prefs-theme-name = Nome
prefs-theme-copy-name = { $name } (copia)
prefs-theme-colors = Colori
prefs-theme-builtin = I temi integrati non si possono cambiare: duplicane uno per farne uno tuo.
prefs-theme-editing-light = Questi sono i colori della metà chiara. Per cambiare la metà scura, scegli Scuro in Modalità.
prefs-theme-editing-dark = Questi sono i colori della metà scura. Per cambiare la metà chiara, scegli Chiaro in Modalità.
prefs-theme-restore = Ripristina
prefs-theme-value-name = Valore di «{ $color }»
prefs-theme-readability = Leggibilità
prefs-theme-readability-ok = Tutti i testi e i controlli si leggono bene.
prefs-theme-readability-problem =
    { $kind ->
        [graphic]
            { $severity ->
                [invisible] Il colore «{ $color }» è quasi invisibile su «{ $background }».
               *[hard] Il colore «{ $color }» si distingue a fatica su «{ $background }».
            }
       *[text]
            { $severity ->
                [invisible] Il colore «{ $color }» è quasi invisibile su «{ $background }».
                [hard] Il colore «{ $color }» si legge a fatica su «{ $background }».
               *[weak] Il colore «{ $color }» si legge su «{ $background }», ma non abbastanza bene per chi vede poco.
            }
    }
prefs-theme-readability-same =
    { $count ->
        [one] Il colore «{ $culprit }» ha lo stesso problema con un altro colore.
       *[other] Il colore «{ $culprit }» ha lo stesso problema con altri { $count } colori.
    }
prefs-theme-readability-advice =
    { $advice ->
        [either]
            { $direction ->
                [lighter]
                    { $partner-direction ->
                        [lighter] Rendi più chiaro il colore «{ $culprit }», oppure rendi più chiaro il colore «{ $partner }».
                       *[darker] Rendi più chiaro il colore «{ $culprit }», oppure rendi più scuro il colore «{ $partner }».
                    }
               *[darker]
                    { $partner-direction ->
                        [lighter] Rendi più scuro il colore «{ $culprit }», oppure rendi più chiaro il colore «{ $partner }».
                       *[darker] Rendi più scuro il colore «{ $culprit }», oppure rendi più scuro il colore «{ $partner }».
                    }
            }
        [restore] Nessun colore più chiaro o più scuro al posto di «{ $culprit }» basta: premi «{ prefs-theme-restore }» sulla sua riga.
       *[change]
            { $direction ->
                [lighter] Rendi più chiaro il colore «{ $culprit }».
               *[darker] Rendi più scuro il colore «{ $culprit }».
            }
    }
## The text, lines and density rows (F2.12b2a; glossary: text_size, font_roles, equal_width_digits,
## theme_lines, density). Plain words, not designers' terms: "Rounded corners" rather than
## "corner radius". prefs-theme-pixels writes a value in pixels and prefs-theme-percent a
## percentage, $value a whole number; follow the language's habit for the space before "%" (a
## no-break space where there is one). The family names other than Inter and JetBrains Mono (the
## fonts' own names, never translated) describe Inter with digits of the same width, for numbers
## that change in place.

prefs-theme-text = Testo
prefs-theme-text-size = Dimensione del testo
prefs-theme-family-ui = Carattere dell'interfaccia
prefs-theme-family-numeric = Carattere dei numeri
prefs-theme-family-code = Carattere dei percorsi e dei dettagli
prefs-theme-family-inter = Inter
prefs-theme-family-inter-tabular = Inter, cifre della stessa larghezza
prefs-theme-family-mono = JetBrains Mono
prefs-theme-lines = Linee, angoli e ombre
prefs-theme-shape-corners = Angoli arrotondati
prefs-theme-shape-lines = Spessore delle linee
prefs-theme-shape-focus = Spessore della decorazione del focus
prefs-theme-shape-shadow-blur = Sfocatura dell'ombra
prefs-theme-shape-shadow-distance = Distanza dell'ombra
prefs-theme-shape-dialog-frame = Spessore della cornice dei dialoghi
prefs-theme-density = Densità
prefs-theme-density-comfortable = Comoda
prefs-theme-density-compact = Compatta
prefs-theme-pixels = { $value } px
prefs-theme-percent = { $value }%
## Theme files (F2.12b2b, ADR-0052; glossary: import, export, theme). As the shortcut files' texts
## above: file-filter-themes names the file type in the system's chooser; the error texts follow
## the project's and the shortcuts' wording. $file is a file's whole name, $count a number of
## entries.

prefs-theme-import = Importa…
prefs-theme-export = Esporta…
file-filter-themes = Temi di { app-name }
file-import-theme-title = Importa un tema
file-export-theme-title = Esporta il tema
prefs-theme-imported-title = Tema importato
prefs-theme-imported-unused = Voci di «{ $file }» non usate: { $count }
prefs-theme-import-error-title = Impossibile importare «{ $file }»
prefs-theme-import-error-not-theme = Il file non è un file di tema di { app-name }.
prefs-theme-import-error-newer = Il file è stato salvato con una versione più recente di { app-name }. Installa l'ultima versione per importarlo.
prefs-theme-import-error-damaged = Il file è danneggiato: non si può leggere come tema di { app-name }.
prefs-theme-export-error-title = Impossibile esportare «{ $file }»
## The colour picker in the theme editor (F2.12b3b; glossary: color_picker_parts). prefs-theme-choose
## names the swatch button that opens the picker, $color the colour's name (a row of the editor).
## The three parts are named for screen readers, in plain words: the square (intensity, i.e.
## saturation, and brightness), the strip of hues, the strip of transparency.

prefs-theme-choose = Scegli il colore «{ $color }»
prefs-theme-picker-square = Intensità e luminosità
prefs-theme-picker-hue = Tinta
prefs-theme-picker-alpha = Trasparenza
prefs-theme-delete-title = Eliminare il tema «{ $name }»?
prefs-theme-delete-message = I suoi colori andranno persi.
dialog-delete = Elimina
theme-color-surface = Sfondo delle finestre
theme-color-surface-raised = Sfondo dei pannelli
theme-color-surface-sunken = Sfondo dei campi
theme-color-surface-overlay = Sfondo di menu e finestre di dialogo
theme-color-border = Bordi e separatori
theme-color-control-border = Bordi dei controlli
theme-color-text = Testo normale
theme-color-text-muted = Testo secondario
theme-color-text-disabled = Testo disabilitato
theme-color-accent = Colore in evidenza
theme-color-accent-hover = Colore in evidenza sotto il puntatore
theme-color-accent-pressed = Colore in evidenza premuto
theme-color-on-accent = Testo sul colore in evidenza
theme-color-accent-text = Testo nel colore in evidenza
theme-color-control = Sfondo dei pulsanti
theme-color-control-hover = Sfondo dei pulsanti sotto il puntatore
theme-color-control-pressed = Sfondo dei pulsanti premuti
theme-color-selection = Sfondo delle selezioni
theme-color-on-selection = Testo selezionato
theme-color-focus = Decorazione del focus
theme-color-error = Errori
theme-color-warning = Avvisi
theme-color-success = Esito positivo
theme-color-shadow = Ombra
theme-color-paper = Carta della partitura
theme-color-ink = Inchiostro della partitura
theme-color-ink-selected = Selezione nella partitura
theme-color-selection-fill = Sfondo delle selezioni nella partitura

## The notation view (F2.21a2, ADR-0061 NV6): the name assistive technologies give the score, and
## the description read after it, the number of pages ($count, a whole number from 1).
score-view = Partitura
score-view-pages =
    { $count ->
        [one] { $count } pagina
       *[other] { $count } pagine
    }
# Since F2.21c2a (ADR-0063 SL5), with what is selected: $selected objects (a whole number from
# 1; glossary: selected_items), or a range of $bars bars on $staves staves (glossary: measure,
# staff). One message each, so every language builds its own sentence.
score-view-pages-objects =
    { $count ->
        [one] { $count } pagina
       *[other] { $count } pagine
    }, { $selected ->
        [one] { $selected } elemento selezionato
       *[other] { $selected } elementi selezionati
    }
score-view-pages-range =
    { $count ->
        [one] { $count } pagina
       *[other] { $count } pagine
    }, { $bars ->
        [one] { $bars } battuta selezionata
       *[other] { $bars } battute selezionate
    } su { $staves ->
        [one] { $staves } rigo
       *[other] { $staves } righi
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
        [one] { $count } elemento selezionato
       *[other] { $count } elementi selezionati
    }
score-pitch =
    { $step ->
        [c] Do
        [d] Re
        [e] Mi
        [f] Fa
        [g] Sol
        [a] La
       *[b] Si
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}diesis{" "}
        [flat] {" "}bemolle{" "}
        [double-sharp] {" "}doppio diesis{" "}
        [double-flat] {" "}doppio bemolle{" "}
        [triple-sharp] {" "}triplo diesis{" "}
        [triple-flat] {" "}triplo bemolle{" "}
    }{ $octave }
score-pitch-microtonal =
    { $step ->
        [c] Do
        [d] Re
        [e] Mi
        [f] Fa
        [g] Sol
        [a] La
       *[b] Si
    }{ $octave } { $direction ->
        [down] meno
       *[up] più
    } { $num }/{ $den } di tono
score-duration =
    { $value ->
        [maxima] massima
        [longa] lunga
        [breve] breve
        [whole] semibreve
        [half] minima
       *[quarter] semiminima
        [eighth] croma
        [sixteenth] semicroma
        [thirty-second] biscroma
        [sixty-fourth] semibiscroma
        [hundred-twenty-eighth] fusa
        [two-hundred-fifty-sixth] semifusa
        [five-hundred-twelfth] nota da 1/512
        [thousand-twenty-fourth] nota da 1/1024
    }{ $dots ->
        [1] {" "}col punto
        [2] {" "}col doppio punto
        [3] {" "}col triplo punto
        [4] {" "}col quadruplo punto
       *[0] {""}
    }
score-rest =
    { $value ->
        [maxima] pausa di massima
        [longa] pausa di lunga
        [breve] pausa di breve
        [whole] pausa di semibreve
        [half] pausa di minima
       *[quarter] pausa di semiminima
        [eighth] pausa di croma
        [sixteenth] pausa di semicroma
        [thirty-second] pausa di biscroma
        [sixty-fourth] pausa di semibiscroma
        [hundred-twenty-eighth] pausa di fusa
        [two-hundred-fifty-sixth] pausa di semifusa
        [five-hundred-twelfth] pausa da 1/512
        [thousand-twenty-fourth] pausa da 1/1024
    }{ $dots ->
        [1] {" "}col punto
        [2] {" "}col doppio punto
        [3] {" "}col triplo punto
        [4] {" "}col quadruplo punto
       *[0] {""}
    }
score-rest-whole-bar =
    pausa di una battuta intera
score-reading-chord =
    { $count ->
        [one] accordo di { $count } nota
       *[other] accordo di { $count } note
    }
score-reading-note-of =
    nota { $index } di { $count }
score-reading-tied =
    legata
score-reading-let-ring =
    lasciar vibrare
score-reading-grace =
    { $kind ->
        [acciaccatura] acciaccatura
       *[appoggiatura] appoggiatura
    }
score-reading-voice =
    voce { $number }
score-reading-tuplet =
    { $kind ->
        [triplet] terzina
       *[other] gruppo irregolare { $actual }:{ $normal }
    }
score-reading-bar =
    battuta { $number }
score-reading-bar-unnumbered =
    battuta senza numero
score-reading-unnumbered =
    senza numero
score-reading-beat =
    movimento { $beat }
score-reading-beat-between =
    movimento { $beat } e { $num }/{ $den }
score-reading-staff =
    { $instrument }
score-reading-staff-of =
    { $instrument }, rigo { $staff }
score-reading-range =
    { $bars ->
        [one] { $bars } battuta selezionata
       *[other] { $bars } battute selezionate
    } su { $staves ->
        [one] { $staves } rigo
       *[other] { $staves } righi
    }, { $bars ->
        [one] battuta { $from }
       *[other] dalla battuta { $from } alla battuta { $to }
    }, { $staves ->
        [one] { $first }
       *[other] da { $first } a { $last }
    }
# F2.21c2b2b (ADR-0065 RD9): what the screen reader says about the other objects. Same shape as
# a note's: what it is, then where ($place is an already read "measure 4, beat 1" or "beat 1";
# $what says which it starts with, bar or beat, for the languages whose preposition agrees with
# it), then whose. $clef, $kind, $mode, $mark select a name; $text is a dynamic's own text;
# $first and $last are instruments' names. Glossary: clef_names, key_names, barline_kinds,
# dynamic_words, hairpin, ottava_lines, group_brackets, slur.
score-reading-barline =
    { $kind ->
       *[single] stanghetta
        [double] doppia stanghetta
        [final] stanghetta finale
        [repeat-start] stanghetta di inizio ritornello
        [repeat-end] stanghetta di fine ritornello
        [repeat-both] stanghetta di fine e inizio ritornello
    }
# F2.22b3 (ADR-0066 AH14): after the name of one selected bar, what its + or - shows.
score-reading-bar-more = più piena della sua indicazione metrica
score-reading-bar-less = più corta della sua indicazione metrica
score-reading-bar-end = fine della { $bar }
# F2.22d3: a bar-repeat sign, then the bar it repeats ($bar is score-reading-bar). Glossary: bar_repeat.
# $bars is 1, 2 or 4, the bars the sign repeats (F2.22g); $bar is then score-reading-bars.
score-reading-bar-repeat =
    { $bars ->
       *[1] ripetizione di battuta
        [2] ripetizione di due battute
        [4] ripetizione di quattro battute
    }
score-reading-bar-repeat-source =
    { $bars ->
        [1] ripete la { $bar }
       *[other] ripete le { $bar }
    }
score-reading-bars =
    { $bars ->
        [2] battute { $from } e { $to }
       *[other] battute da { $from } a { $to }
    }
score-reading-clef =
    { $clef ->
       *[treble] chiave di violino
        [treble-8vb] chiave di violino ottava bassa
        [treble-8va] chiave di violino ottava alta
        [treble-15mb] chiave di violino quindicesima bassa
        [treble-15ma] chiave di violino quindicesima alta
        [french-violin] chiave di violino francese
        [bass] chiave di basso
        [bass-8vb] chiave di basso ottava bassa
        [bass-8va] chiave di basso ottava alta
        [baritone-f] chiave di baritono (chiave di Fa)
        [sub-bass] chiave di basso profondo
        [soprano] chiave di soprano
        [mezzo-soprano] chiave di mezzosoprano
        [alto] chiave di contralto
        [tenor] chiave di tenore
        [baritone-c] chiave di baritono (chiave di Do)
        [percussion] chiave di percussioni
    }
score-reading-clef-other = chiave di { $sign ->
        [g] Sol
        [f] Fa
       *[c] Do
    }, linea { $line }
score-reading-key-signature = armatura di chiave
score-key =
    { $step ->
       *[c] Do
        [d] Re
        [e] Mi
        [f] Fa
        [g] Sol
        [a] La
        [b] Si
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}diesis
        [flat] {" "}bemolle
        [double-sharp] {" "}doppio diesis
        [double-flat] {" "}doppio bemolle
        [triple-sharp] {" "}triplo diesis
        [triple-flat] {" "}triplo bemolle
    } { $mode ->
       *[major] maggiore
        [minor] minore
        [dorian] dorico
        [phrygian] frigio
        [lydian] lidio
        [mixolydian] misolidio
        [locrian] locrio
        [none] {""}
    }
score-reading-key-accidentals =
    { $kind ->
        [sharps] { $count } diesis
        [flats] { $count ->
            [one] { $count } bemolle
           *[other] { $count } bemolli
        }
       *[none] nessuna alterazione
    }
score-reading-key-none = nessuna armatura di chiave
score-reading-key-follow = armatura di chiave della partitura
score-reading-dynamic =
    dinamica { $mark ->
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
            [diminuendo] diminuendo (testo)
           *[crescendo] crescendo (testo)
        }
       *[wedge] { $kind ->
            [diminuendo] forcella diminuendo
           *[crescendo] forcella crescendo
        }
    }{ $niente ->
        [yes] { $kind ->
            [diminuendo] {" "}al niente
           *[crescendo] {" "}dal niente
        }
       *[no] {""}
    }
score-reading-slur = legatura di portamento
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
       *[bracket] parentesi quadra
        [sub-bracket] parentesi secondaria
    }
score-reading-group-span =
    { $same ->
        [yes] { $first }
       *[no] da { $first } a { $last }
    }
score-reading-from =
    { $what ->
        [beat] dal { $place }
       *[bar] dalla { $place }
    }
score-reading-to =
    { $what ->
        [beat] al { $place }
       *[bar] alla { $place }
    }
