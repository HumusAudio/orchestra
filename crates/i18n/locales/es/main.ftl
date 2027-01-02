# SPDX-License-Identifier: GPL-3.0-or-later
#
# Orchestra interface messages — Spanish. Terminology: crates/i18n/glossary.toml.

## Application

app-name = Orchestra

## Main menu

menu-file = Archivo
    .mnemonic = a
menu-file-new = Nuevo
    .mnemonic = n
menu-file-open = Abrir…
    .mnemonic = a
menu-file-save = Guardar
    .mnemonic = g
menu-file-save-as = Guardar como…
    .mnemonic = c
menu-file-quit = Salir
    .mnemonic = s
menu-edit = Editar
    .mnemonic = e
menu-edit-undo = Deshacer
    .mnemonic = d
menu-edit-redo = Rehacer
    .mnemonic = r
menu-edit-cut = Cortar
    .mnemonic = t
menu-edit-copy = Copiar
    .mnemonic = c
menu-edit-paste = Pegar
    .mnemonic = p
# F2C.01b (ADR-0070 CP10, AO5): the selection written again right after itself. Glossary: repeat_selection.
menu-edit-repeat-selection = Repetir la selección
    .mnemonic = i
menu-edit-delete = Eliminar
    .mnemonic = l
# F2.22b1 (ADR-0066 AH3): the bars themselves go, on every staff. Glossary: insert_bars.
menu-edit-delete-bars = Eliminar los compases seleccionados
    .mnemonic = m
menu-edit-select-all = Seleccionar todo
    .mnemonic = s
# F2.22f2 (ADR-0066 AB10): the next name of the same sound (C sharp, D flat). Glossary: next_spelling.
menu-edit-next-spelling = Cambiar la grafía enarmónica
    .mnemonic = g
menu-edit-respell = Enarmonizar según la armadura
    .mnemonic = n
menu-edit-preferences = Preferencias…
    .mnemonic = e
menu-view = Vista
    .mnemonic = v
menu-view-full-screen = Pantalla completa
    .mnemonic = c
menu-view-zoom-in = Aumentar zoom
    .mnemonic = a
menu-view-zoom-out = Reducir zoom
    .mnemonic = r
menu-view-actual-size = Tamaño real
    .mnemonic = t
# F2.22d2a (ADR-0066 V1, V2): what is written on the selection. Glossary: menu_add, tuplet,
# plain_values, ottava_actions.
menu-add = Añadir
    .mnemonic = d
menu-add-instruments = Instrumentos…
    .mnemonic = i
# F2.22b1 (ADR-0066 AH1): empty bars put in. Glossary: insert_bars.
menu-add-bars = Compases
    .mnemonic = c
menu-add-insert-bar = Insertar un compás antes
    .mnemonic = i
menu-add-insert-bars = Insertar compases…
    .mnemonic = c
menu-add-append-bar = Añadir un compás al final
    .mnemonic = a
menu-add-tuplets = Grupillos
    .mnemonic = g
menu-add-plain-values = Convertir en notas normales
    .mnemonic = v
# F2.22f1 (ADR-0066 AB1, AB5): dynamics and hairpins on the selection. The signs are written as in the
# score, with the word they stand for, the same in every language. Glossary: dynamics, hairpin,
# dynamic_words, dynamic_actions.
menu-add-dynamics = Dinámicas
    .mnemonic = d
menu-add-dynamic = Dinámica…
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
menu-add-hairpins = Reguladores
    .mnemonic = u
menu-add-crescendo = Regulador crescendo
    .mnemonic = c
menu-add-diminuendo = Regulador diminuendo
    .mnemonic = d
menu-add-crescendo-text = cresc. (texto)
    .mnemonic = t
menu-add-diminuendo-text = dim. (texto)
    .mnemonic = m
menu-add-ottavas = Líneas de octava
    .mnemonic = l
menu-add-ottava-alta = 8va alta
    .mnemonic = a
menu-add-ottava-bassa = 8va baja
    .mnemonic = b
menu-add-quindicesima-alta = 15ma alta
    .mnemonic = m
menu-add-quindicesima-bassa = 15ma baja
    .mnemonic = j
# F2.22f2 (ADR-0066 AB7): a slur over the selected notes. Glossary: slur.
menu-add-slur = Ligadura de expresión
    .mnemonic = e
menu-add-key-signature = Armadura…
    .mnemonic = a
# F2.22b2 (ADR-0066 AH5-AH10): the meter, and how its beats are grouped. Glossary: group_beats.
menu-add-time-signature = Indicación de compás…
    .mnemonic = n
menu-add-group-beats = Agrupar los tiempos…
    .mnemonic = t
# F2.22g (ADR-0066 AG1): the submenu of the three signs that repeat bars. Glossary: bar_repeat.
menu-add-bar-repeats = Repeticiones de compás
    .mnemonic = r
menu-add-repeat-bar = Repetir el compás anterior
    .mnemonic = r
menu-add-repeat-two-bars = Repetir los dos compases anteriores
    .mnemonic = d
menu-add-repeat-four-bars = Repetir los cuatro compases anteriores
    .mnemonic = c
# F2.22d1 (ADR-0066 U9): how the music is laid out. Glossary: menu_format, layout_breaks,
# stem_actions.
menu-format = Formato
    .mnemonic = o
menu-format-system-break = Salto de sistema
    .mnemonic = s
menu-format-page-break = Salto de página
    .mnemonic = p
# F2.22b3 (ADR-0066 AH11): opens the dialog of bar-dialog-title. Glossary: bar_properties.
menu-format-bar-properties = Propiedades del compás…
    .mnemonic = c
menu-format-flip-stem = Invertir dirección
    .mnemonic = i
menu-format-auto-stem = Dirección automática de las plicas
    .mnemonic = a
# The notation view's movements of the selection (F2.21c2b1, ADR-0064 KS2): actions of the
# notation context, in no menu (no mnemonic); their names show in the shortcut editor.
action-notation-previous-bar = Ir al compás anterior
action-notation-next-bar = Ir al siguiente compás
action-notation-extend-previous-bar = Añadir a la selección: compás anterior
action-notation-extend-next-bar = Añadir a la selección: siguiente compás
action-notation-note-up = Seleccionar la nota o el pentagrama superior
action-notation-note-down = Seleccionar la nota o el pentagrama inferior
action-notation-first = Ir al comienzo de la partitura
action-notation-last = Ir al final de la partitura
# F2.22a2a (ADR-0066 SI4): the actions of note input. Glossary: note_input, note_input_actions,
# note_value_names, pitch_names (the letters' notes; German B is H).
action-notation-note-input = Activar/desactivar la introducción de notas
action-notation-duration-64th = Establecer duración: semifusa
action-notation-duration-32nd = Establecer duración: fusa
action-notation-duration-16th = Establecer duración: semicorchea
action-notation-duration-eighth = Establecer duración: corchea
action-notation-duration-quarter = Establecer duración: negra
action-notation-duration-half = Establecer duración: blanca
action-notation-duration-whole = Establecer duración: redonda
action-notation-duration-breve = Establecer duración: cuadrada
action-notation-duration-longa = Establecer duración: longa
action-notation-dot = Alternar puntillo
action-notation-enter-a = Introducir nota la
action-notation-enter-b = Introducir nota si
action-notation-enter-c = Introducir nota do
action-notation-enter-d = Introducir nota re
action-notation-enter-e = Introducir nota mi
action-notation-enter-f = Introducir nota fa
action-notation-enter-g = Introducir nota sol
action-notation-enter-rest = Introducir silencio
# F2.22a2b (ADR-0066 SI4): chords and pitch. Glossary: chord_pitch_actions, pitch_names (German B is H).
action-notation-add-a = Añadir nota la al acorde
action-notation-add-b = Añadir nota si al acorde
action-notation-add-c = Añadir nota do al acorde
action-notation-add-d = Añadir nota re al acorde
action-notation-add-e = Añadir nota mi al acorde
action-notation-add-f = Añadir nota fa al acorde
action-notation-add-g = Añadir nota sol al acorde
action-notation-interval-2 = Introducir intervalo: segunda ascendente
action-notation-interval-3 = Introducir intervalo: tercera ascendente
action-notation-interval-4 = Introducir intervalo: cuarta ascendente
action-notation-interval-5 = Introducir intervalo: quinta ascendente
action-notation-interval-6 = Introducir intervalo: sexta ascendente
action-notation-interval-7 = Introducir intervalo: séptima ascendente
action-notation-interval-8 = Introducir intervalo: octava ascendente
action-notation-interval-9 = Introducir intervalo: novena ascendente
action-notation-octave-up = Subir una octava
action-notation-octave-down = Bajar una octava
# F2.22c1 (ADR-0066 L1–L7): the double dot, the tie, and what is said when an edit is refused. Glossary: editing_actions, tie.
action-notation-double-dot = Alternar doble puntillo
action-notation-tie = Ligadura de prolongación
# F2.22c2a (ADR-0066 M1, M6): the voices of note input. Glossary: voice, voice_actions.
action-notation-voice-1 = Usar la voz 1
action-notation-voice-2 = Usar la voz 2
action-notation-voice-3 = Usar la voz 3
action-notation-voice-4 = Usar la voz 4
# F2.22c2c2 (ADR-0066 M11, P9): the tuplets of Primary+2…9, in the Add menu since F2.22d2a.
# Glossary: tuplet, tuplet_names.
action-notation-tuplet-2 = Dosillo
    .mnemonic = d
action-notation-tuplet-3 = Tresillo
    .mnemonic = t
action-notation-tuplet-4 = Cuatrillo
    .mnemonic = c
action-notation-tuplet-5 = Quintillo
    .mnemonic = q
action-notation-tuplet-6 = Seisillo
    .mnemonic = s
action-notation-tuplet-7 = Septillo
    .mnemonic = e
action-notation-tuplet-8 = Octillo
    .mnemonic = o
action-notation-tuplet-9 = Novenillo
    .mnemonic = n
score-refused = No es posible aquí
score-refused-tuplet = Cortaría un grupillo
score-refused-tuplet-fit = No cabe en el grupillo
# F2.22c2c2 (precision P9): refusals of Primary+2…9. Glossary: tuplet, barline, tuplet_names.
score-refused-tuplet-barline = Un grupillo no puede cruzar la barra de compás
score-refused-tuplet-depth = No se pueden anidar más grupillos
score-refused-tie = No sigue ninguna nota de la misma altura para ligar
# F2.22d1 (ADR-0066 U1–U4): notes moved to another voice; $voice is its number (1 to 4), $count the
# notes left where they were. Glossary: voice_actions.
score-refused-voice = Otra nota ocupa ya esa voz
score-voice-moved = Movido a la voz { $voice }
score-voice-moved-some = Movido a la voz { $voice }, { $count ->
        [one] { $count } nota no tenía espacio
       *[other] { $count } notas no tenían espacio
    }
# F2.22d1 (U5): Delete emptied $count bars, which stay. Glossary: measure, clear_measures.
score-measures-cleared = { $count ->
        [one] Compás vaciado
       *[other] Compases vaciados
    }
# F2.22b1 (ADR-0066 AH2-AH4): bars put in, bars taken away on every staff, and why not.
score-measures-added = { $count ->
        [one] Compás añadido
       *[other] { $count } compases añadidos
    }
score-measures-deleted = { $count ->
        [one] Compás eliminado
       *[other] { $count } compases eliminados
    }
# F2.22b2 (ADR-0066 AH5-AH10): a time signature read on the score ($meter is 7/8, $grouping 2+2+3),
# the beats of $count bars grouped, and why not. Glossary: group_beats.
score-reading-meter = indicación de compás { $meter }
# F2.22b4 (ADR-0066 AI6): a time signature drawn as C or the cut C. $name is meter-common-time or
# meter-cut-time, $meter the numbers (4/4).
score-reading-meter-sign = indicación de compás { $name }, { $meter }
score-reading-grouping = tiempos { $grouping }
score-measure-changed = Propiedades del compás cambiadas
score-beats-grouped = { $count ->
        [one] Tiempos agrupados en un compás
       *[other] Tiempos agrupados en { $count } compases
    }
score-refused-meter-repeat = La indicación de compás no puede cambiar sobre una repetición de compás
score-refused-length-repeat = Un compás no puede cambiar de duración sobre una repetición de compás
score-refused-meter-pickup = La anacrusa es más larga que esta indicación de compás
score-refused-first-meter = La primera indicación de compás no se puede eliminar: haga doble clic en ella para cambiarla
score-refused-beats = Los tiempos solo se pueden agrupar en compases con la misma indicación de compás
score-refused-insert-repeat = No se pueden insertar compases dentro de una repetición de compás
score-refused-no-measures-left = Una partitura necesita al menos un compás
score-refused-too-many-measures = Una partitura no puede tener tantos compases
# F2.22d2a (ADR-0066 V3–V8): $count lines added, tuplets unmade, objects removed by Delete, and two
# refusals. Glossary: ottava_actions, plain_values, objects_deleted.
score-ottava-added = { $count ->
        [one] Línea de octava añadida
       *[other] Líneas de octava añadidas
    }
score-tuplets-plain = { $count ->
        [one] Grupillo convertido en notas normales
       *[other] Grupillos convertidos en notas normales
    }
score-objects-deleted = { $count ->
        [one] Objeto eliminado
       *[other] Objetos eliminados
    }
score-refused-ottava = Ya hay una línea de octava aquí
score-refused-ottava-tie = Una nota ligada quedaría fuera de la línea de octava
# F2.22f1 (ADR-0066 AB2–AB6): after a dynamic or a hairpin was put on the selection ($count of them,
# one per instrument), or only changed; when the same one was there already; why a hairpin cannot
# be put. Glossary: dynamic_actions.
score-dynamic-added = { $count ->
        [one] Dinámica añadida
       *[other] Dinámicas añadidas
    }
score-dynamic-changed = { $count ->
        [one] Dinámica cambiada
       *[other] Dinámicas cambiadas
    }
score-hairpin-added = { $count ->
        [one] Regulador añadido
       *[other] Reguladores añadidos
    }
score-hairpin-changed = { $count ->
        [one] Regulador cambiado
       *[other] Reguladores cambiados
    }
score-mark-there = Ya está ahí
score-refused-hairpin = Ya hay un regulador aquí
# F2.22f2 (ADR-0066 AB7–AB10): slurs put on the selection ($count of them), one opened or given up in note
# input, the side X put them on; why S or J did nothing. Glossary: slur, slur_actions, next_spelling.
score-slur-added = { $count ->
        [one] Ligadura de expresión añadida
       *[other] Ligaduras de expresión añadidas
    }
score-slur-opened = Ligadura de expresión abierta
score-slur-cancelled = Ligadura de expresión cancelada
score-slur-above = Ligadura de expresión arriba
score-slur-below = Ligadura de expresión abajo
score-slur-flipped = Ligaduras de expresión invertidas
score-refused-slur = No hay ninguna nota donde terminar la ligadura de expresión
score-spelling-none = Estas notas no tienen otra grafía
# F2.22d3 (ADR-0066 R1–R10): signs that repeat the previous bar (menu-add-repeat-bar): $count of them
# added, or removed by Delete; why something cannot be written under a sign, or a sign put. A
# selected sign is read by score-reading-bar-repeat below. Glossary: bar_repeat.
score-bar-repeats-added = { $count ->
        [one] Repetición de compás añadida
       *[other] { $count } repeticiones de compás añadidas
    }
score-bar-repeats-removed = { $count ->
        [one] Repetición de compás eliminada
       *[other] { $count } repeticiones de compás eliminadas
    }
score-refused-bar-repeat = Aquí hay una repetición de compás: elimínela primero
score-refused-repeat-first = No hay suficientes compases antes de este para repetir
# F2.22g (AG2, AG4, AG8): the bars a two- or four-bar sign needs; a sign of another kind, or out of step
# with these bars, beside; a system or page break asked for, or found, between the bars of one sign.
score-refused-repeat-two = Este signo ocupa dos compases: selecciónelos, o seleccione el primero si el siguiente está vacío
score-refused-repeat-four = Este signo ocupa cuatro compases: selecciónelos, o seleccione el primero si los siguientes están vacíos
score-refused-repeat-beside = Otra repetición de compás lo impide
score-refused-repeat-break = Un salto de sistema o de página no puede estar dentro de una repetición de compás
score-refused-repeat-length = El compás que se repite tiene otra duración
score-refused-repeat-form = Una repetición de compás no puede cruzar una repetición, una casilla o un salto
score-refused-repeat-staff = Aquí hay notas dibujadas de otro pentagrama
# F2C.01b (ADR-0070, AO6-AO8): $count measures, or notes and rests, copied, cut, pasted; the signs a paste
# left out; then why music cannot be copied or pasted. Glossary: copy_music.
score-copied-measures = { $count ->
        [one] { $count } compás copiado
       *[other] { $count } compases copiados
    }
score-copied-notes = { $count ->
        [one] { $count } nota o silencio copiado
       *[other] { $count } notas y silencios copiados
    }
score-cut-measures = { $count ->
        [one] { $count } compás cortado
       *[other] { $count } compases cortados
    }
score-cut-notes = { $count ->
        [one] { $count } nota o silencio cortado
       *[other] { $count } notas y silencios cortados
    }
score-pasted-measures = { $count ->
        [one] { $count } compás pegado
       *[other] { $count } compases pegados
    }
score-pasted-notes = { $count ->
        [one] { $count } nota o silencio pegado
       *[other] { $count } notas y silencios pegados
    }
score-pasted-signs-left = { $count ->
        [one] { $count } signo no pegado: ya hay otro aquí que continúa más allá de la música pegada
       *[other] { $count } signos no pegados: ya hay otros aquí que continúan más allá de la música pegada
    }
score-refused-copy-nothing = Las notas de adorno se copian con la nota a la que pertenecen
score-refused-copy-scattered = Para copiar, seleccione notas seguidas de una sola voz, o compases enteros
score-refused-copy-overfull = Un compás con más notas de las que puede contener no se puede copiar
score-refused-copy-tuplet = Seleccione todo el grupillo para copiarlo
score-refused-copy-repeat = Seleccione todos los compases de la repetición de compás para copiarla
score-refused-paste-staves = Desde aquí hacia abajo no hay suficientes pentagramas para los copiados
score-refused-paste-free = No se pueden pegar compases enteros sobre un compás libre
score-refused-inside = Aquí hay una nota o un silencio ya en curso
score-refused-paste-place = Seleccione primero dónde pegar
# F2C.01c (ADR-0070 AP5, AP7): why there is no music to paste on the system's clipboard, or why it did
# not take the music copied. Glossary: clipboard_music.
score-refused-clipboard-empty = Nada para pegar
score-refused-clipboard-other = El portapapeles contiene otra cosa, no música de Orchestra
score-refused-clipboard-version = Esta música se copió con otra versión de Orchestra
score-refused-clipboard-unreadable = La música del portapapeles no se puede leer
score-refused-clipboard-failed = El portapapeles no está disponible
score-refused-copy-large = Es demasiada música para copiarla de una vez
# F2.22e2 (ADR-0068 AA1–AA7): what a score without instruments shows over its page and N says there
# (it names menu-add-instruments, the button beside it), then what the screen reader says after the
# Instruments dialog: $count instruments added or removed. Glossary: instruments_dialog.
score-no-instruments = La partitura aún no tiene instrumentos. Añada uno con Instrumentos… para empezar a escribir.
score-instruments-added = { $count ->
        [one] { $count } instrumento añadido
       *[other] { $count } instrumentos añadidos
    }
score-instruments-removed = { $count ->
        [one] { $count } instrumento eliminado
       *[other] { $count } instrumentos eliminados
    }
score-instruments-renamed = { $count ->
        [one] { $count } instrumento renombrado
       *[other] { $count } instrumentos renombrados
    }
# The dialog of menu-add-instruments: the list of kinds under their families, the score's list, a
# button under each, and what was just added or removed ($name is the instrument's name).
instruments-dialog-title = Instrumentos
instruments-dialog-message = Los instrumentos nuevos van a su lugar habitual en la partitura, con un silencio en cada compás.
instruments-dialog-available = Instrumentos disponibles
instruments-dialog-score = En la partitura
instruments-dialog-add = Añadir
instruments-dialog-remove = Eliminar
instruments-dialog-added = Añadido: { $name }
instruments-dialog-removed = Eliminado: { $name }
instruments-dialog-names = Nombres…
instruments-dialog-renamed = Renombrado: { $name }
# The dialog of instruments-dialog-names and of a double click on a name in the score. Suggest fills in
# the abbreviation of the instrument's kind; the last text shows under an empty name.
names-dialog-title = Nombres del instrumento
names-dialog-message = El nombre se imprime delante del primer sistema; la abreviatura, delante de los demás.
names-dialog-name = Nombre
names-dialog-abbreviation = Abreviatura
names-dialog-suggest = Sugerir
names-dialog-blank = Escriba un nombre.
# The families, headings of the list. Glossary: instrument_families.
instrument-family-woodwinds = Viento madera
instrument-family-brass = Viento metal
instrument-family-keyboards-plucked = Teclados y cuerda pulsada
instrument-family-voices = Voces
instrument-family-strings = Cuerda frotada
# The key of a transposing instrument, beside its name in the list; in words, because the
# interface font has no flat sign. Glossary: instrument_keys.
instrument-in-b-flat = en si bemol
instrument-in-e-flat = en mi bemol
instrument-in-f = en fa
# An instrument's name with its number when the score has several: "Violin 2".
instrument-numbered = { $name } { $number }
# The instruments: the name a new one gets, then the user's own text. The singing voices end in
# -voice: French writes the viola and the alto voice alike. Glossary: instrument_names.
instrument-piccolo = Flautín
instrument-flute = Flauta
instrument-oboe = Oboe
instrument-english-horn = Corno inglés
instrument-clarinet = Clarinete
instrument-bass-clarinet = Clarinete bajo
instrument-alto-saxophone = Saxofón alto
instrument-tenor-saxophone = Saxofón tenor
instrument-baritone-saxophone = Saxofón barítono
instrument-bassoon = Fagot
instrument-horn = Trompa
instrument-trumpet = Trompeta
instrument-trombone = Trombón
instrument-euphonium = Bombardino
instrument-tuba = Tuba
instrument-piano = Piano
instrument-harpsichord = Clavicémbalo
instrument-organ = Órgano
instrument-harp = Arpa
instrument-guitar = Guitarra
instrument-soprano-voice = Soprano
instrument-mezzo-soprano-voice = Mezzosoprano
instrument-alto-voice = Contralto
instrument-tenor-voice = Tenor
instrument-baritone-voice = Barítono
instrument-bass-voice = Bajo
instrument-violin = Violín
instrument-viola = Viola
instrument-cello = Violonchelo
instrument-double-bass = Contrabajo
# Their abbreviations, printed before every system but the first: the key above and -short.
# Glossary: instrument_abbreviations.
instrument-piccolo-short = Fln.
instrument-flute-short = Fl.
instrument-oboe-short = Ob.
instrument-english-horn-short = C. ing.
instrument-clarinet-short = Cl.
instrument-bass-clarinet-short = Cl. b.
instrument-alto-saxophone-short = Sax. a.
instrument-tenor-saxophone-short = Sax. t.
instrument-baritone-saxophone-short = Sax. bar.
instrument-bassoon-short = Fg.
instrument-horn-short = Tpa.
instrument-trumpet-short = Tpta.
instrument-trombone-short = Tbn.
instrument-euphonium-short = Bomb.
instrument-tuba-short = Tba.
instrument-piano-short = Pno.
instrument-harpsichord-short = Clav.
instrument-organ-short = Órg.
instrument-harp-short = Arpa
instrument-guitar-short = Guit.
instrument-soprano-voice-short = S.
instrument-mezzo-soprano-voice-short = Ms.
instrument-alto-voice-short = C.
instrument-tenor-voice-short = T.
instrument-baritone-voice-short = Bar.
instrument-bass-voice-short = B.
instrument-violin-short = Vln.
instrument-viola-short = Vla.
instrument-cello-short = Vc.
instrument-double-bass-short = Cb.
# F2.22d2b (ADR-0066 V9–V10, Q1–Q9): notes respelled by their key signature ($count of them, or none to
# change), then the dialog of menu-add-key-signature: its title, how far the key reaches, what
# happens to instruments with another key, the choice of the mode and the list of keys (named by
# score-key and score-reading-key-accidentals), with dialog-ok and dialog-cancel. Glossary:
# respell, key_dialog, key_signature.
score-respelled = { $count ->
        [one] { $count } nota enarmonizada
       *[other] { $count } notas enarmonizadas
    }
score-respelled-none = Las notas ya están escritas según la armadura
# The dialog of menu-add-dynamic (F2.22f1, ADR-0066 AB1), with dialog-ok and dialog-cancel: its title,
# what to type, the field's name. Glossary: dynamic_actions.
dynamic-dialog-title = Dinámica
dynamic-dialog-message = Escriba un signo, por ejemplo mf o sfz, o palabras, por ejemplo più f. Va al principio de la selección y vale para todo el instrumento.
dynamic-dialog-label = Dinámica
# The dialog of menu-add-insert-bars (F2.22b1, ADR-0066 AH1), with dialog-ok and dialog-cancel: how
# many bars, where they go, and what shows under a number it cannot use. Glossary: insert_bars.
bars-dialog-title = Insertar compases
bars-dialog-message = Los compases nuevos están vacíos en todos los pentagramas.
bars-dialog-count = Número de compases
bars-dialog-place = Dónde
bars-dialog-before = Antes de la selección
bars-dialog-after = Después de la selección
bars-dialog-start = Al principio de la partitura
bars-dialog-end = Al final de la partitura
bars-dialog-wrong = Escriba un número del 1 al { $most }.
# The dialogs of menu-add-time-signature and menu-add-group-beats (F2.22b2, ADR-0066 AH5-AH10), with
# dialog-ok and dialog-cancel. $number is the whole numerator (7), $meter what was typed (7/8).
# Glossary: group_beats.
meter-dialog-title = Indicación de compás
meter-dialog-message = Vale desde el comienzo del primer compás seleccionado hasta la siguiente indicación de compás, y la música que hay entre ambas se reescribe en los compases nuevos.
meter-dialog-common = Indicaciones de compás habituales
# F2.22b4 (ADR-0066 AI3): the rows of C and the cut C, $name being one of the two names. Glossary:
# common_time.
meter-dialog-sign = { $meter }, { $name }
meter-common-time = compasillo
meter-cut-time = compasillo binario
meter-dialog-meter = Indicación de compás
meter-dialog-beats = Agrupación de los tiempos
meter-dialog-keep = Mantener el contenido de los compases
meter-dialog-usual = Tiempos habituales
meter-dialog-choose = Elija una agrupación
meter-dialog-whole = { $number }, sin grupos
meter-dialog-wrong = Escriba una indicación de compás, por ejemplo 7/8, 3+2+2/8, C o C|.
meter-dialog-missing = Elija cómo se agrupan los tiempos.
meter-dialog-later = La agrupación se puede cambiar más tarde, compás por compás, con Agrupar los tiempos…
meter-dialog-total = Escriba grupos que sumen { $meter }, por ejemplo 2+2+3 para 7/8.
beats-dialog-title = Agrupar los tiempos
beats-dialog-message = Cambia cómo se cuentan los tiempos de los compases seleccionados y sus barrados, no la indicación de compás.
beats-dialog-section = Como la indicación de compás
# The dialog of menu-format-bar-properties (F2.22b3, ADR-0066 AH11-AH12), with dialog-ok and
# dialog-cancel. $meter is the bar's time signature (4/4), $most the highest number.
# Glossary: bar_properties, pickup.
bar-dialog-title = Propiedades del compás
bar-dialog-message = Solo cambia el primer compás seleccionado, cuya indicación de compás es { $meter }.
bar-dialog-kind = Tipo de compás
bar-dialog-normal = Normal
bar-dialog-pickup = Anacrusa
bar-dialog-irregular = Incompleto o más largo
bar-dialog-free = Libre, sin medida
bar-dialog-length = Duración real
bar-dialog-uncounted = Excluir de la numeración de compases
bar-dialog-restart = Reiniciar la numeración desde
bar-dialog-wrong-length = Escriba una duración, por ejemplo 1/4 o 5/8.
bar-dialog-wrong-pickup = Una anacrusa es más corta que { $meter }.
bar-dialog-wrong-restart = Escriba un número del 0 al { $most }, o deje el campo vacío.
key-dialog-title = Armadura
key-dialog-message = La tonalidad vale desde el principio del primer compás seleccionado hasta el siguiente cambio de armadura.
key-dialog-instruments = Es la tonalidad real: los instrumentos transpositores muestran la suya. Los instrumentos con armadura propia la conservan.
key-dialog-mode = Modo
key-dialog-major = Mayor
key-dialog-minor = Menor
key-dialog-keys = Tonalidad
# F2.22d1 (U7, U10): $count breaks added or removed. Glossary: layout_breaks.
score-break-system = { $count ->
        [one] Salto de sistema añadido
       *[other] Saltos de sistema añadidos
    }
score-break-page = { $count ->
        [one] Salto de página añadido
       *[other] Saltos de página añadidos
    }
score-break-removed = { $count ->
        [one] Salto eliminado
       *[other] Saltos eliminados
    }
# F2.22a2a (choice J8): what the screen reader says entering and leaving note input; $duration
# is the duration of the next entry, read as score-duration reads a note's value.
score-note-input-on = Introducción de notas, { $duration }
score-note-input-off = Introducción de notas desactivada
# F2.22c2a (precision M6): note input entered in a voice other than the first, and a voice chosen;
# $voice is its number (2 to 4 entering note input, 1 to 4 when chosen).
score-note-input-on-voice = Introducción de notas, voz { $voice }, { $duration }
score-note-input-voice = Voz { $voice }
# F2.22c2b (ADR-0066 M10, choice N5): what the screen reader says after X or the automatic
# stem direction; $count is the number of chords. Glossary: stem, stem_actions.
score-stems-up = { $count ->
        [one] Plica arriba
       *[other] Plicas arriba
    }
score-stems-down = { $count ->
        [one] Plica abajo
       *[other] Plicas abajo
    }
score-stems-flipped = Plicas invertidas
score-stems-auto = { $count ->
        [one] Plica automática
       *[other] Plicas automáticas
    }
menu-help = Ayuda
    .mnemonic = u
menu-help-contents = Guía del usuario
    .mnemonic = g
menu-help-about = Acerca de { app-name }
    .mnemonic = a

## macOS's own menus (F2.11e2, ADR-0048 AM9; glossary: mac_settings … mac_bring_all_to_front).
## Shown only in the system's menu bar on macOS: the application menu (Settings, Services, Hide,
## Hide Others, Show All, Quit) and the Window menu (Minimize, Zoom, Bring All to Front). The
## names are Apple's own in each language, so they match every other Mac program; { app-name }
## is the program's name, placed where the language wants it. No mnemonics: macOS has none.

menu-mac-settings = Ajustes…
menu-mac-services = Servicios
menu-mac-hide = Ocultar { app-name }
menu-mac-hide-others = Ocultar otros
menu-mac-show-all = Mostrar todo
menu-mac-quit = Salir de { app-name }
menu-mac-window = Ventana
menu-mac-minimize = Minimizar
menu-mac-zoom = Zoom
menu-mac-bring-all-to-front = Traer todo al frente

## Our title bar's window buttons (F2.11b2, ADR-0049 TB10; glossary: window_close …
## window_minimize). Drawn only where the system draws no frame (GNOME on Wayland), so the names
## are GTK's own; they are what assistive technologies read and the buttons' tooltips.
## "restore" is the Maximise button's name while the window is maximised.

window-close = Cerrar
window-maximize = Maximizar
window-restore = Restaurar
window-minimize = Minimizar

## Keys' names in shortcuts, as menus write them next to an item, joined by "+" (glossary:
## key_ctrl … key_numpad; ADR-0048 AM12, F2.11d2a). $number is a function key's number (1–24),
## $digit a digit of the numeric keypad (0–9).

key-ctrl = Ctrl
key-shift = Mayús
key-alt = Alt
key-super = Super
key-windows = Win
key-enter = Intro
key-escape = Esc
key-tab = Tab
key-space = Espacio
key-backspace = Retroceso
key-delete = Supr
key-insert = Insert
key-home = Inicio
key-end = Fin
key-page-up = Re Pág
key-page-down = Av Pág
key-left = Izquierda
key-right = Derecha
key-up = Arriba
key-down = Abajo
key-menu = Menú
key-function = F{ $number }
key-numpad = Núm { $digit }

## Status bar (glossary: measure → "compás", masculine, plural "compases")

status-measures-selected =
    { $count ->
        [one] { $count } compás seleccionado
       *[other] { $count } compases seleccionados
    }

## Dialog buttons (glossary: restore_defaults, ok, cancel, dialog_close)

dialog-restore-defaults = Restaurar valores predeterminados
dialog-ok = Aceptar
dialog-cancel = Cancelar
dialog-close = Cerrar

## The About dialog (F2.12a3b, ADR-0050 DG10; glossary: about, version, license, source_code,
## bundled_fonts, all_rights_reserved, logo). Its title is menu-help-about. $version is the
## program's version ("0.0.0"), $url the source repository's address; the fonts' and the
## licences' names are proper names and stay in English.

about-version = Versión { $version }
about-license = Software libre bajo la Licencia Pública General de GNU, versión 3 o posterior.
about-logo-notice = El logotipo es © 2026 Emanuele Rainoldi, todos los derechos reservados: no está cubierto por esta licencia.
about-source = Código fuente: { $url }
about-fonts = Fuentes incluidas: Inter, Bravura y JetBrains Mono, bajo la licencia SIL Open Font License 1.1.
about-logo = Logotipo de { app-name }

## The Preferences (F2.12a4a, ADR-0050 DG8–DG9; glossary: preferences, preferences_section,
## appearance, theme, theme_mode, system_mode, light, dark, blinking_cursor, theme_pairs). The
## title has no ellipsis (the menu item has one). The pairs' names are the ten built-in themes
## of ADR-0037 T1, translated where they are common words (owner's choice 8 of F2.12a4a).

prefs-title = Preferencias
prefs-sections = Secciones
prefs-section-appearance = Apariencia
prefs-theme = Tema
prefs-mode = Modo
prefs-mode-system = Sistema
prefs-mode-light = Claro
prefs-mode-dark = Oscuro
# The score's paper (ADR-0062, F2.21c1; glossary: score_paper_ink, score_paper_choice): which
# colours the page of the score takes, apart from the Mode. The values agree with "paper"
# (light paper, dark paper); the last one makes the page follow the Mode.
prefs-paper = Papel de la partitura
prefs-paper-light = Claro
prefs-paper-dark = Oscuro
prefs-paper-theme = Según el tema
prefs-caret-blink = Cursor parpadeante
theme-absolute = Absoluto
theme-graphite = Grafito
theme-signal = Señal
theme-parchment = Pergamino
theme-slate = Pizarra
theme-studio = Estudio
theme-forest = Bosque
theme-lagoon = Laguna
theme-nocturne = Nocturno
theme-snow = Nieve

## The Preferences' Language and Keyboard sections (F2.12a4b1; glossary: language, keyboard,
## system_language, fine_adjustment, language_names). The languages' names are each written in
## its own language, the same in every catalogue (owner's choice 1 of F2.12a4b1). A new language
## applies at once (F2.13, ADR-0053); *System language* names, in brackets, the language the
## system's languages give ($language: one of the six names below, as written there).

prefs-section-language = Idioma
prefs-section-keyboard = Teclado
prefs-language = Idioma
prefs-language-system = Idioma del sistema ({ $language })
prefs-fine-modifier = Ajuste fino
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

prefs-section-playback = Reproducción
prefs-playback-intro = Cómo se tocan los acentos y los matices dinámicos. Estos valores son personales: se aplican a todos los proyectos.
prefs-playback-articulations = Acentos de articulación
prefs-playback-dynamic-accents = Acentos dinámicos
prefs-playback-changes = Cambios de nivel
prefs-playback-louder = Más fuerte en
prefs-playback-back = Vuelve en
prefs-playback-held = Sostenido
prefs-playback-change = Cambia en
prefs-playback-ms = { $value } ms
prefs-playback-step = { $value }
articulation-soft-accent = Acento suave
articulation-stress = Tiempo fuerte
articulation-accent = Acento
articulation-marcato = Marcato
articulation-unstress = Tiempo débil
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

file-untitled = Sin título
file-filter-project = Proyecto de { app-name }
file-open-title = Abrir proyecto
file-save-title = Guardar proyecto como
file-chooser-unavailable-title = No se pueden elegir archivos
file-chooser-unavailable-message = { app-name } usa la ventana del escritorio para elegir archivos, pero ningún servicio del escritorio la ofrece. Hace falta el paquete xdg-desktop-portal junto con el del escritorio en uso (por ejemplo, xdg-desktop-portal-kde o xdg-desktop-portal-gnome).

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
project-save-changes-title = ¿Guardar los cambios en «{ $name }»?
project-save-changes-message = Los cambios se perderán si no se guardan.
dialog-save = Guardar
dialog-dont-save = No guardar
project-replace-title = Ya existe un archivo llamado «{ $file }». ¿Quiere reemplazarlo?
project-replace-message = Si lo reemplaza, se sobrescribirá su contenido.
dialog-replace = Reemplazar
project-new-error-title = No se puede crear un proyecto nuevo
project-new-error-message = Es un error de { app-name }: por favor, notifíquelo.
project-open-error-title = No se puede abrir «{ $file }»
project-open-error-not-found = Este archivo no existe o no está accesible en este momento.
project-open-error-permission = { app-name } no tiene permiso para leer este archivo.
project-open-error-read = No se ha podido leer el archivo.
project-open-error-too-large = El archivo es más grande de lo que { app-name } puede abrir.
project-open-error-not-project = El archivo no es un proyecto de { app-name }.
project-open-error-newer = El proyecto se guardó con una versión más nueva de { app-name }. Instale la última versión para abrirlo.
project-open-error-damaged = El archivo está dañado: una parte no se puede leer como proyecto de { app-name }.
project-save-error-title = No se puede guardar «{ $file }»
project-save-error-permission = { app-name } no tiene permiso para escribir este archivo o su carpeta.
project-save-error-full = No hay suficiente espacio en el disco.
project-save-error-write = No se ha podido escribir el archivo.
project-save-error-internal = No se ha podido preparar el proyecto para guardarlo. Es un error de { app-name }: por favor, notifíquelo.
project-save-error-kept = El archivo que ya estaba allí, si lo había, se ha dejado como estaba.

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

recovery-title = ¿Recuperar los cambios sin guardar?
recovery-message = { app-name } se cerró de manera inesperada. ¿Quiere recuperar los cambios sin guardar de «{ $name }»?
recovery-age-now = Guardados automáticamente hace menos de un minuto.
recovery-age-minutes = { $count ->
    [one] Guardados automáticamente hace { $count } minuto.
   *[other] Guardados automáticamente hace { $count } minutos.
}
recovery-age-hours = { $count ->
    [one] Guardados automáticamente hace { $count } hora.
   *[other] Guardados automáticamente hace { $count } horas.
}
recovery-age-days = { $count ->
    [one] Guardados automáticamente hace { $count } día.
   *[other] Guardados automáticamente hace { $count } días.
}
recovery-original-changed = «{ $file }» se ha guardado desde entonces.
dialog-recover = Recuperar
dialog-discard = Descartar
dialog-later = Más tarde
recovery-unreadable-title = No se pueden recuperar los cambios sin guardar
recovery-unreadable-damaged = La copia guardada automáticamente está dañada.
recovery-unreadable-newer = La copia se guardó con una versión más reciente de { app-name }. Instale la última versión para recuperarla.
recovery-unreadable-choice = Descarte la copia, o elija Más tarde para que se le pregunte de nuevo la próxima vez que se inicie { app-name }.
recovery-discard-error-title = No se pueden descartar los cambios sin guardar
recovery-discard-error-permission = { app-name } no tiene permiso para eliminar la copia guardada automáticamente.
recovery-discard-error-other = No se pudo eliminar la copia guardada automáticamente.
recovery-discard-error-again = Se le preguntará de nuevo la próxima vez que se inicie { app-name }.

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

prefs-section-saving = Guardado
prefs-saving-intro = Mientras un proyecto tiene cambios sin guardar, { app-name } conserva una copia, para que pueda recuperar su trabajo si el programa se cierra inesperadamente. La copia nunca sustituye su archivo.
prefs-autosave = Guardar automáticamente
prefs-autosave-every = { $count ->
    [one] Guardar una copia cada minuto
   *[other] Guardar una copia cada { $count } minutos
}
prefs-autosave-interval = Intervalo entre copias
prefs-saving-folder = Las copias se conservan en esta carpeta:
autosave-unavailable-title = El guardado automático no está disponible
autosave-unavailable-none = Este sistema no indica ninguna carpeta donde { app-name } pueda conservar sus copias de recuperación.
autosave-unavailable-folder = { app-name } no pudo usar la carpeta de sus copias de recuperación.
autosave-permission = { app-name } no tiene permiso para escribir en la carpeta de sus copias de recuperación.
autosave-unavailable-effect = Si { app-name } se cierra inesperadamente, los cambios sin guardar no se podrán recuperar. Guardar funciona como siempre.
autosave-error-title = No se pudo guardar su trabajo automáticamente
autosave-error-write = No se pudo escribir la copia de recuperación.
autosave-error-kept = Su trabajo no se ha perdido: todavía puede guardarlo con Guardar. Este mensaje no volverá a aparecer hasta que el guardado automático vuelva a funcionar.

## The shortcut editor in the Preferences' Keyboard section (F2.12c1, ADR-0048 AM7; glossary:
## shortcut, command, reassign, add, remove, search, restore_defaults, key_escape). $command and
## $owner are commands' names as the menus write them ("Save as…" keeps its ellipsis); $shortcut is a
## shortcut written as the menus write it ("Ctrl+Shift+S", "⇧⌘S"); $search is what the user typed in
## the search field. prefs-shortcut-capture is shown inside the box that waits for the keys;
## prefs-shortcut-fixed under it when a key that cannot be assigned is pressed. The two questions
## come when the shortcut, or a default being restored, belongs to another command; their button
## is dialog-reassign, with dialog-cancel.

prefs-shortcuts = Atajos de teclado
prefs-shortcuts-search = Buscar comandos
prefs-shortcuts-commands = Comandos
prefs-shortcuts-no-match = Ningún comando coincide con «{ $search }».
prefs-shortcuts-of = Atajos de «{ $command }»
prefs-shortcuts-none = Ningún atajo
prefs-shortcut-add = Añadir…
prefs-shortcut-remove = Quitar
prefs-shortcuts-restore-all = Restablecer todos los atajos
prefs-shortcut-capture = Pulse el atajo, o Esc para cancelar
prefs-shortcut-capture-name = Nuevo atajo para «{ $command }»
prefs-shortcut-fixed = { $shortcut } no se puede asignar: sirve para moverse por el programa, para los menús o para el sistema.
prefs-shortcut-conflict-title = { $shortcut } ya está asignado a «{ $owner }»
prefs-shortcut-conflict-message = ¿Asignarlo a «{ $command }» en su lugar? «{ $owner }» dejará de tenerlo.
prefs-shortcut-restore-conflict-title = Algunos atajos predeterminados de «{ $command }» están asignados a otros comandos
prefs-shortcut-restore-conflict-message = ¿Devolverlos a «{ $command }»? Los otros comandos dejarán de tenerlos.
dialog-reassign = Reasignar

## Importing and exporting the shortcuts (F2.12c2, ADR-0051; glossary: import, export, shortcut,
## replace). $file is a file's whole name ("Mine.orchestra-shortcuts"); $count a number of entries.
## file-shortcuts-name is the name proposed when exporting, without the extension (the program adds
## ".orchestra-shortcuts"). The question comes before an import replaces shortcuts the user had
## changed (buttons: dialog-replace, dialog-cancel). The report comes after an import when some
## entries of the file could not be used. The errors' other messages are those of the project's
## (project-open-error-*, project-save-error-*).

prefs-shortcuts-import = Importar…
prefs-shortcuts-export = Exportar…
file-filter-shortcuts = Atajos de { app-name }
file-import-shortcuts-title = Importar atajos de teclado
file-export-shortcuts-title = Exportar atajos de teclado
file-shortcuts-name = Atajos de teclado
prefs-shortcuts-import-question-title = ¿Sustituir sus atajos por los de «{ $file }»?
prefs-shortcuts-import-question-message = Se perderán los atajos que ha cambiado.
prefs-shortcuts-imported-title = Atajos importados
prefs-shortcuts-imported-unused = Entradas de «{ $file }» no usadas: { $count }
prefs-shortcuts-import-error-title = No se puede importar «{ $file }»
prefs-shortcuts-import-error-not-shortcuts = El archivo no es un archivo de atajos de { app-name }.
prefs-shortcuts-import-error-newer = El archivo se guardó con una versión más nueva de { app-name }. Instale la última versión para importarlo.
prefs-shortcuts-import-error-damaged = El archivo está dañado: no se puede leer como atajos de { app-name }.
prefs-shortcuts-export-error-title = No se puede exportar «{ $file }»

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

prefs-theme-duplicate = Duplicar
prefs-theme-delete = Eliminar
prefs-theme-name = Nombre
prefs-theme-copy-name = { $name } (copia)
prefs-theme-colors = Colores
prefs-theme-builtin = Los temas integrados no se pueden cambiar: duplique uno para crear uno propio.
prefs-theme-editing-light = Estos son los colores de la mitad clara. Para cambiar la mitad oscura, elija Oscuro en Modo.
prefs-theme-editing-dark = Estos son los colores de la mitad oscura. Para cambiar la mitad clara, elija Claro en Modo.
prefs-theme-restore = Restaurar
prefs-theme-value-name = Valor de «{ $color }»
prefs-theme-readability = Legibilidad
prefs-theme-readability-ok = Todos los textos y controles se leen bien.
prefs-theme-readability-problem =
    { $kind ->
        [graphic]
            { $severity ->
                [invisible] El color «{ $color }» es casi invisible sobre «{ $background }».
               *[hard] El color «{ $color }» se distingue con dificultad sobre «{ $background }».
            }
       *[text]
            { $severity ->
                [invisible] El color «{ $color }» es casi invisible sobre «{ $background }».
                [hard] El color «{ $color }» se lee con dificultad sobre «{ $background }».
               *[weak] El color «{ $color }» se lee sobre «{ $background }», pero no lo bastante bien para quien ve poco.
            }
    }
prefs-theme-readability-same =
    { $count ->
        [one] El color «{ $culprit }» tiene el mismo problema con otro color.
       *[other] El color «{ $culprit }» tiene el mismo problema con otros { $count } colores.
    }
prefs-theme-readability-advice =
    { $advice ->
        [either]
            { $direction ->
                [lighter]
                    { $partner-direction ->
                        [lighter] Aclare el color «{ $culprit }», o aclare el color «{ $partner }».
                       *[darker] Aclare el color «{ $culprit }», o oscurezca el color «{ $partner }».
                    }
               *[darker]
                    { $partner-direction ->
                        [lighter] Oscurezca el color «{ $culprit }», o aclare el color «{ $partner }».
                       *[darker] Oscurezca el color «{ $culprit }», o oscurezca el color «{ $partner }».
                    }
            }
        [restore] Ningún color más claro o más oscuro en lugar de «{ $culprit }» es suficiente: pulse «{ prefs-theme-restore }» en su fila.
       *[change]
            { $direction ->
                [lighter] Aclare el color «{ $culprit }».
               *[darker] Oscurezca el color «{ $culprit }».
            }
    }
## The text, lines and density rows (F2.12b2a; glossary: text_size, font_roles, equal_width_digits,
## theme_lines, density). Plain words, not designers' terms: "Rounded corners" rather than
## "corner radius". prefs-theme-pixels writes a value in pixels and prefs-theme-percent a
## percentage, $value a whole number; follow the language's habit for the space before "%" (a
## no-break space where there is one). The family names other than Inter and JetBrains Mono (the
## fonts' own names, never translated) describe Inter with digits of the same width, for numbers
## that change in place.

prefs-theme-text = Texto
prefs-theme-text-size = Tamaño del texto
prefs-theme-family-ui = Fuente de la interfaz
prefs-theme-family-numeric = Fuente de los números
prefs-theme-family-code = Fuente de las rutas y los detalles
prefs-theme-family-inter = Inter
prefs-theme-family-inter-tabular = Inter, cifras de igual anchura
prefs-theme-family-mono = JetBrains Mono
prefs-theme-lines = Líneas, esquinas y sombras
prefs-theme-shape-corners = Esquinas redondeadas
prefs-theme-shape-lines = Grosor de las líneas
prefs-theme-shape-focus = Grosor de la decoración del foco
prefs-theme-shape-shadow-blur = Desenfoque de la sombra
prefs-theme-shape-shadow-distance = Distancia de la sombra
prefs-theme-shape-dialog-frame = Grosor del marco de los diálogos
prefs-theme-density = Densidad
prefs-theme-density-comfortable = Cómoda
prefs-theme-density-compact = Compacta
prefs-theme-pixels = { $value } px
prefs-theme-percent = { $value } %
## Theme files (F2.12b2b, ADR-0052; glossary: import, export, theme). As the shortcut files' texts
## above: file-filter-themes names the file type in the system's chooser; the error texts follow
## the project's and the shortcuts' wording. $file is a file's whole name, $count a number of
## entries.

prefs-theme-import = Importar…
prefs-theme-export = Exportar…
file-filter-themes = Temas de { app-name }
file-import-theme-title = Importar un tema
file-export-theme-title = Exportar el tema
prefs-theme-imported-title = Tema importado
prefs-theme-imported-unused = Entradas de «{ $file }» no usadas: { $count }
prefs-theme-import-error-title = No se puede importar «{ $file }»
prefs-theme-import-error-not-theme = El archivo no es un archivo de tema de { app-name }.
prefs-theme-import-error-newer = El archivo se guardó con una versión más nueva de { app-name }. Instale la última versión para importarlo.
prefs-theme-import-error-damaged = El archivo está dañado: no se puede leer como un tema de { app-name }.
prefs-theme-export-error-title = No se puede exportar «{ $file }»
## The colour picker in the theme editor (F2.12b3b; glossary: color_picker_parts). prefs-theme-choose
## names the swatch button that opens the picker, $color the colour's name (a row of the editor).
## The three parts are named for screen readers, in plain words: the square (intensity, i.e.
## saturation, and brightness), the strip of hues, the strip of transparency.

prefs-theme-choose = Elegir el color «{ $color }»
prefs-theme-picker-square = Intensidad y brillo
prefs-theme-picker-hue = Tono
prefs-theme-picker-alpha = Transparencia
prefs-theme-delete-title = ¿Eliminar el tema «{ $name }»?
prefs-theme-delete-message = Se perderán sus colores.
dialog-delete = Eliminar
theme-color-surface = Fondo de las ventanas
theme-color-surface-raised = Fondo de los paneles
theme-color-surface-sunken = Fondo de los campos
theme-color-surface-overlay = Fondo de menús y diálogos
theme-color-border = Bordes y separadores
theme-color-control-border = Bordes de los controles
theme-color-text = Texto normal
theme-color-text-muted = Texto secundario
theme-color-text-disabled = Texto desactivado
theme-color-accent = Color de énfasis
theme-color-accent-hover = Color de énfasis bajo el puntero
theme-color-accent-pressed = Color de énfasis al pulsar
theme-color-on-accent = Texto sobre el color de énfasis
theme-color-accent-text = Texto en color de énfasis
theme-color-control = Fondo de los botones
theme-color-control-hover = Fondo de los botones bajo el puntero
theme-color-control-pressed = Fondo de los botones al pulsar
theme-color-selection = Fondo de las selecciones
theme-color-on-selection = Texto seleccionado
theme-color-focus = Decoración del foco
theme-color-error = Errores
theme-color-warning = Advertencias
theme-color-success = Éxito
theme-color-shadow = Sombra
theme-color-paper = Papel de la partitura
theme-color-ink = Tinta de la partitura
theme-color-ink-selected = Selección en la partitura
theme-color-selection-fill = Fondo de las selecciones en la partitura

## The notation view (F2.21a2, ADR-0061 NV6): the name assistive technologies give the score, and
## the description read after it, the number of pages ($count, a whole number from 1).
score-view = Partitura
score-view-pages =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }
# Since F2.21c2a (ADR-0063 SL5), with what is selected: $selected objects (a whole number from
# 1; glossary: selected_items), or a range of $bars bars on $staves staves (glossary: measure,
# staff). One message each, so every language builds its own sentence.
score-view-pages-objects =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }, { $selected ->
        [one] { $selected } elemento seleccionado
       *[other] { $selected } elementos seleccionados
    }
score-view-pages-range =
    { $count ->
        [one] { $count } página
       *[other] { $count } páginas
    }, { $bars ->
        [one] { $bars } compás seleccionado
       *[other] { $bars } compases seleccionados
    } en { $staves ->
        [one] { $staves } pentagrama
       *[other] { $staves } pentagramas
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
        [one] { $count } elemento seleccionado
       *[other] { $count } elementos seleccionados
    }
score-pitch =
    { $step ->
        [c] do
        [d] re
        [e] mi
        [f] fa
        [g] sol
        [a] la
       *[b] si
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}sostenido{" "}
        [flat] {" "}bemol{" "}
        [double-sharp] {" "}doble sostenido{" "}
        [double-flat] {" "}doble bemol{" "}
        [triple-sharp] {" "}triple sostenido{" "}
        [triple-flat] {" "}triple bemol{" "}
    }{ $octave }
score-pitch-microtonal =
    { $step ->
        [c] do
        [d] re
        [e] mi
        [f] fa
        [g] sol
        [a] la
       *[b] si
    }{ $octave } { $direction ->
        [down] menos
       *[up] más
    } { $num }/{ $den } de tono
score-duration =
    { $value ->
        [maxima] máxima
        [longa] longa
        [breve] cuadrada
        [whole] redonda
        [half] blanca
       *[quarter] negra
        [eighth] corchea
        [sixteenth] semicorchea
        [thirty-second] fusa
        [sixty-fourth] semifusa
        [hundred-twenty-eighth] garrapatea
        [two-hundred-fifty-sixth] semigarrapatea
        [five-hundred-twelfth] nota de 1/512
        [thousand-twenty-fourth] nota de 1/1024
    }{ $dots ->
        [1] {" "}con puntillo
        [2] {" "}con doble puntillo
        [3] {" "}con triple puntillo
        [4] {" "}con cuádruple puntillo
       *[0] {""}
    }
score-rest =
    { $value ->
        [maxima] silencio de máxima
        [longa] silencio de longa
        [breve] silencio de cuadrada
        [whole] silencio de redonda
        [half] silencio de blanca
       *[quarter] silencio de negra
        [eighth] silencio de corchea
        [sixteenth] silencio de semicorchea
        [thirty-second] silencio de fusa
        [sixty-fourth] silencio de semifusa
        [hundred-twenty-eighth] silencio de garrapatea
        [two-hundred-fifty-sixth] silencio de semigarrapatea
        [five-hundred-twelfth] silencio de 1/512
        [thousand-twenty-fourth] silencio de 1/1024
    }{ $dots ->
        [1] {" "}con puntillo
        [2] {" "}con doble puntillo
        [3] {" "}con triple puntillo
        [4] {" "}con cuádruple puntillo
       *[0] {""}
    }
score-rest-whole-bar =
    silencio de compás completo
score-reading-chord =
    acorde de { $count } notas
score-reading-note-of =
    nota { $index } de { $count }
score-reading-tied =
    ligada
score-reading-let-ring =
    dejar vibrar
score-reading-grace =
    { $kind ->
        [acciaccatura] acciaccatura
       *[appoggiatura] appoggiatura
    }
score-reading-voice =
    voz { $number }
score-reading-tuplet =
    { $kind ->
        [triplet] tresillo
       *[other] grupillo { $actual }:{ $normal }
    }
score-reading-bar =
    compás { $number }
score-reading-bar-unnumbered =
    compás sin número
score-reading-unnumbered =
    sin número
score-reading-beat =
    tiempo { $beat }
score-reading-beat-between =
    tiempo { $beat } y { $num }/{ $den }
score-reading-staff =
    { $instrument }
score-reading-staff-of =
    { $instrument }, pentagrama { $staff }
score-reading-range =
    { $bars ->
        [one] { $bars } compás seleccionado
       *[other] { $bars } compases seleccionados
    } en { $staves ->
        [one] { $staves } pentagrama
       *[other] { $staves } pentagramas
    }, { $bars ->
        [one] compás { $from }
       *[other] del compás { $from } al compás { $to }
    }, { $staves ->
        [one] { $first }
       *[other] de { $first } a { $last }
    }
# F2.21c2b2b (ADR-0065 RD9): what the screen reader says about the other objects. Same shape as
# a note's: what it is, then where ($place is an already read "measure 4, beat 1" or "beat 1";
# $what says which it starts with, bar or beat, for the languages whose preposition agrees with
# it), then whose. $clef, $kind, $mode, $mark select a name; $text is a dynamic's own text;
# $first and $last are instruments' names. Glossary: clef_names, key_names, barline_kinds,
# dynamic_words, hairpin, ottava_lines, group_brackets, slur.
score-reading-barline =
    { $kind ->
       *[single] barra de compás
        [double] doble barra
        [final] doble barra final
        [repeat-start] barra de inicio de repetición
        [repeat-end] barra de fin de repetición
        [repeat-both] barra de fin e inicio de repetición
    }
# F2.22b3 (ADR-0066 AH14): after the name of one selected bar, what its + or - shows.
score-reading-bar-more = más lleno que su indicación de compás
score-reading-bar-less = más corto que su indicación de compás
score-reading-bar-end = final del { $bar }
# F2.22d3: a bar-repeat sign, then the bar it repeats ($bar is score-reading-bar). Glossary: bar_repeat.
# $bars is 1, 2 or 4, the bars the sign repeats (F2.22g); $bar is then score-reading-bars.
score-reading-bar-repeat =
    { $bars ->
       *[1] repetición de compás
        [2] repetición de dos compases
        [4] repetición de cuatro compases
    }
score-reading-bar-repeat-source =
    { $bars ->
        [1] repite el { $bar }
       *[other] repite los { $bar }
    }
score-reading-bars =
    { $bars ->
        [2] compases { $from } y { $to }
       *[other] compases { $from } a { $to }
    }
score-reading-clef =
    { $clef ->
       *[treble] clave de sol
        [treble-8vb] clave de sol ottava bassa
        [treble-8va] clave de sol ottava alta
        [treble-15mb] clave de sol quindicesima bassa
        [treble-15ma] clave de sol quindicesima alta
        [french-violin] clave de sol en primera línea
        [bass] clave de fa
        [bass-8vb] clave de fa ottava bassa
        [bass-8va] clave de fa ottava alta
        [baritone-f] clave de fa en tercera línea
        [sub-bass] clave de fa en quinta línea
        [soprano] clave de do en primera línea
        [mezzo-soprano] clave de do en segunda línea
        [alto] clave de do en tercera línea
        [tenor] clave de do en cuarta línea
        [baritone-c] clave de do en quinta línea
        [percussion] clave de percusión
    }
score-reading-clef-other = clave de { $sign ->
        [g] sol
        [f] fa
       *[c] do
    }, línea { $line }
score-reading-key-signature = armadura
score-key =
    { $step ->
       *[c] do
        [d] re
        [e] mi
        [f] fa
        [g] sol
        [a] la
        [b] si
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}sostenido
        [flat] {" "}bemol
        [double-sharp] {" "}doble sostenido
        [double-flat] {" "}doble bemol
        [triple-sharp] {" "}triple sostenido
        [triple-flat] {" "}triple bemol
    } { $mode ->
       *[major] mayor
        [minor] menor
        [dorian] dorio
        [phrygian] frigio
        [lydian] lidio
        [mixolydian] mixolidio
        [locrian] locriano
        [none] {""}
    }
score-reading-key-accidentals =
    { $kind ->
        [sharps] { $count ->
            [one] { $count } sostenido
           *[other] { $count } sostenidos
        }
        [flats] { $count ->
            [one] { $count } bemol
           *[other] { $count } bemoles
        }
       *[none] sin alteraciones
    }
score-reading-key-none = sin armadura
score-reading-key-follow = armadura de la partitura
score-reading-dynamic =
    dinámica { $mark ->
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
            [diminuendo] diminuendo (texto)
           *[crescendo] crescendo (texto)
        }
       *[wedge] { $kind ->
            [diminuendo] regulador diminuendo
           *[crescendo] regulador crescendo
        }
    }{ $niente ->
        [yes] { $kind ->
            [diminuendo] {" "}al niente
           *[crescendo] {" "}dal niente
        }
       *[no] {""}
    }
score-reading-slur = ligadura de expresión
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
       *[bracket] corchete
        [sub-bracket] corchete secundario
    }
score-reading-group-span =
    { $same ->
        [yes] { $first }
       *[no] de { $first } a { $last }
    }
score-reading-from =
    { $what ->
        [beat] del { $place }
       *[bar] del { $place }
    }
score-reading-to =
    { $what ->
        [beat] al { $place }
       *[bar] al { $place }
    }
