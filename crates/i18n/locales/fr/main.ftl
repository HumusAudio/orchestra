# SPDX-License-Identifier: GPL-3.0-or-later
#
# Orchestra interface messages — French. Terminology: crates/i18n/glossary.toml.

## Application

app-name = Orchestra

## Main menu

menu-file = Fichier
    .mnemonic = f
menu-file-new = Nouveau
    .mnemonic = n
menu-file-open = Ouvrir…
    .mnemonic = o
menu-file-save = Enregistrer
    .mnemonic = s
menu-file-save-as = Enregistrer sous…
    .mnemonic = g
menu-file-quit = Quitter
    .mnemonic = q
menu-edit = Éditer
    .mnemonic = é
menu-edit-undo = Annuler
    .mnemonic = a
menu-edit-redo = Rétablir
    .mnemonic = r
menu-edit-cut = Couper
    .mnemonic = u
menu-edit-copy = Copier
    .mnemonic = c
menu-edit-paste = Coller
    .mnemonic = e
# F2C.01b (ADR-0070 CP10, AO5): the selection written again right after itself. Glossary: repeat_selection.
menu-edit-repeat-selection = Répéter la sélection
    .mnemonic = l
menu-edit-delete = Supprimer
    .mnemonic = s
# F2.22b1 (ADR-0066 AH3): the bars themselves go, on every staff. Glossary: insert_bars.
menu-edit-delete-bars = Supprimer les mesures sélectionnées
    .mnemonic = m
menu-edit-select-all = Tout sélectionner
    .mnemonic = t
# F2.22f2 (ADR-0066 AB10): the next name of the same sound (C sharp, D flat). Glossary: next_spelling.
menu-edit-next-spelling = Changer l'orthographe enharmonique
    .mnemonic = h
menu-edit-respell = Réécrire les notes selon l'armure
    .mnemonic = n
menu-edit-preferences = Préférences…
    .mnemonic = p
menu-view = Affichage
    .mnemonic = a
menu-view-full-screen = Plein écran
    .mnemonic = é
menu-view-zoom-in = Augmenter le zoom
    .mnemonic = a
menu-view-zoom-out = Diminuer le zoom
    .mnemonic = d
menu-view-actual-size = Taille réelle
    .mnemonic = t
# F2.22d2a (ADR-0066 V1, V2): what is written on the selection. Glossary: menu_add, tuplet,
# plain_values, ottava_actions.
menu-add = Ajouter
    .mnemonic = j
menu-add-instruments = Instruments…
    .mnemonic = i
# F2.22b1 (ADR-0066 AH1): empty bars put in. Glossary: insert_bars.
menu-add-bars = Mesures
    .mnemonic = m
menu-add-insert-bar = Insérer une mesure avant
    .mnemonic = i
menu-add-insert-bars = Insérer des mesures…
    .mnemonic = m
menu-add-append-bar = Ajouter une mesure à la fin
    .mnemonic = a
menu-add-tuplets = Divisions irrégulières
    .mnemonic = d
menu-add-plain-values = Convertir en notes normales
    .mnemonic = c
# F2.22f1 (ADR-0066 AB1, AB5): dynamics and hairpins on the selection. The signs are written as in the
# score, with the word they stand for, the same in every language. Glossary: dynamics, hairpin,
# dynamic_words, dynamic_actions.
menu-add-dynamics = Nuances
    .mnemonic = n
menu-add-dynamic = Nuance…
    .mnemonic = u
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
menu-add-hairpins = Soufflets
    .mnemonic = s
menu-add-crescendo = Soufflet de crescendo
    .mnemonic = c
menu-add-diminuendo = Soufflet de diminuendo
    .mnemonic = d
menu-add-crescendo-text = cresc. (texte)
    .mnemonic = t
menu-add-diminuendo-text = dim. (texte)
    .mnemonic = m
menu-add-ottavas = Lignes d'octave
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
menu-add-slur = Liaison d'expression
    .mnemonic = e
menu-add-key-signature = Armure…
    .mnemonic = a
# F2.22b2 (ADR-0066 AH5-AH10): the meter, and how its beats are grouped. Glossary: group_beats.
menu-add-time-signature = Indication de mesure…
    .mnemonic = t
menu-add-group-beats = Regrouper les temps…
    .mnemonic = g
# F2.22g (ADR-0066 AG1): the submenu of the three signs that repeat bars. Glossary: bar_repeat.
menu-add-bar-repeats = Répétitions de mesure
    .mnemonic = r
menu-add-repeat-bar = Répéter la mesure précédente
    .mnemonic = r
menu-add-repeat-two-bars = Répéter les deux mesures précédentes
    .mnemonic = d
menu-add-repeat-four-bars = Répéter les quatre mesures précédentes
    .mnemonic = q
# F2.22d1 (ADR-0066 U9): how the music is laid out. Glossary: menu_format, layout_breaks,
# stem_actions.
menu-format = Format
    .mnemonic = o
menu-format-system-break = Saut de système
    .mnemonic = s
menu-format-page-break = Saut de page
    .mnemonic = p
# F2.22b3 (ADR-0066 AH11): opens the dialog of bar-dialog-title. Glossary: bar_properties.
menu-format-bar-properties = Propriétés de la mesure…
    .mnemonic = r
menu-format-flip-stem = Changer le sens
    .mnemonic = h
menu-format-auto-stem = Sens automatique des hampes
    .mnemonic = m
# The notation view's movements of the selection (F2.21c2b1, ADR-0064 KS2): actions of the
# notation context, in no menu (no mnemonic); their names show in the shortcut editor.
action-notation-previous-bar = Aller à la mesure précédente
action-notation-next-bar = Aller à la mesure suivante
action-notation-extend-previous-bar = Ajouter à la sélection : mesure précédente
action-notation-extend-next-bar = Ajouter à la sélection : mesure suivante
action-notation-note-up = Sélectionner la note ou la portée supérieure
action-notation-note-down = Sélectionner la note ou la portée inférieure
action-notation-first = Aller au début de la partition
action-notation-last = Aller à la fin de la partition
# F2.22a2a (ADR-0066 SI4): the actions of note input. Glossary: note_input, note_input_actions,
# note_value_names, pitch_names (the letters' notes; German B is H).
action-notation-note-input = Activer / Désactiver la saisie des notes
action-notation-duration-64th = Choix de la durée : quadruple croche
action-notation-duration-32nd = Choix de la durée : triple croche
action-notation-duration-16th = Choix de la durée : double croche
action-notation-duration-eighth = Choix de la durée : croche
action-notation-duration-quarter = Choix de la durée : noire
action-notation-duration-half = Choix de la durée : blanche
action-notation-duration-whole = Choix de la durée : ronde
action-notation-duration-breve = Choix de la durée : carrée
action-notation-duration-longa = Choix de la durée : longue
action-notation-dot = Ajouter / Supprimer le point d'augmentation
action-notation-enter-a = Saisir la note la
action-notation-enter-b = Saisir la note si
action-notation-enter-c = Saisir la note do
action-notation-enter-d = Saisir la note ré
action-notation-enter-e = Saisir la note mi
action-notation-enter-f = Saisir la note fa
action-notation-enter-g = Saisir la note sol
action-notation-enter-rest = Saisir un silence
# F2.22a2b (ADR-0066 SI4): chords and pitch. Glossary: chord_pitch_actions, pitch_names (German B is H).
action-notation-add-a = Ajouter la note la à l'accord
action-notation-add-b = Ajouter la note si à l'accord
action-notation-add-c = Ajouter la note do à l'accord
action-notation-add-d = Ajouter la note ré à l'accord
action-notation-add-e = Ajouter la note mi à l'accord
action-notation-add-f = Ajouter la note fa à l'accord
action-notation-add-g = Ajouter la note sol à l'accord
action-notation-interval-2 = Saisir un intervalle : seconde au-dessus
action-notation-interval-3 = Saisir un intervalle : tierce au-dessus
action-notation-interval-4 = Saisir un intervalle : quarte au-dessus
action-notation-interval-5 = Saisir un intervalle : quinte au-dessus
action-notation-interval-6 = Saisir un intervalle : sixte au-dessus
action-notation-interval-7 = Saisir un intervalle : septième au-dessus
action-notation-interval-8 = Saisir un intervalle : octave au-dessus
action-notation-interval-9 = Saisir un intervalle : neuvième au-dessus
action-notation-octave-up = Monter d'une octave
action-notation-octave-down = Descendre d'une octave
# F2.22c1 (ADR-0066 L1–L7): the double dot, the tie, and what is said when an edit is refused. Glossary: editing_actions, tie.
action-notation-double-dot = Ajouter / Supprimer la double pointée
action-notation-tie = Liaison de prolongation
# F2.22c2a (ADR-0066 M1, M6): the voices of note input. Glossary: voice, voice_actions.
action-notation-voice-1 = Utiliser la voix 1
action-notation-voice-2 = Utiliser la voix 2
action-notation-voice-3 = Utiliser la voix 3
action-notation-voice-4 = Utiliser la voix 4
# F2.22c2c2 (ADR-0066 M11, P9): the tuplets of Primary+2…9, in the Add menu since F2.22d2a.
# Glossary: tuplet, tuplet_names.
action-notation-tuplet-2 = Duolet
    .mnemonic = d
action-notation-tuplet-3 = Triolet
    .mnemonic = t
action-notation-tuplet-4 = Quartolet
    .mnemonic = q
action-notation-tuplet-5 = Quintolet
    .mnemonic = u
action-notation-tuplet-6 = Sextolet
    .mnemonic = s
action-notation-tuplet-7 = Septolet
    .mnemonic = e
action-notation-tuplet-8 = Octolet
    .mnemonic = o
action-notation-tuplet-9 = Nonolet
    .mnemonic = n
score-refused = Impossible ici
score-refused-tuplet = Cela couperait une division irrégulière
score-refused-tuplet-fit = Cela ne tient pas dans la division irrégulière
# F2.22c2c2 (precision P9): refusals of Primary+2…9. Glossary: tuplet, barline, tuplet_names.
score-refused-tuplet-barline = Une division irrégulière ne peut pas franchir la barre de mesure
score-refused-tuplet-depth = Impossible d'imbriquer davantage de divisions irrégulières
score-refused-tie = Aucune note de même hauteur ne suit pour la liaison
# F2.22d1 (ADR-0066 U1–U4): notes moved to another voice; $voice is its number (1 to 4), $count the
# notes left where they were. Glossary: voice_actions.
score-refused-voice = Une autre note occupe déjà cette voix
score-voice-moved = Déplacé vers la voix { $voice }
score-voice-moved-some = Déplacé vers la voix { $voice }, { $count ->
        [one] { $count } note n'avait pas la place
       *[other] { $count } notes n'avaient pas la place
    }
# F2.22d1 (U5): Delete emptied $count bars, which stay. Glossary: measure, clear_measures.
score-measures-cleared = { $count ->
        [one] Mesure vidée
       *[other] Mesures vidées
    }
# F2.22b1 (ADR-0066 AH2-AH4): bars put in, bars taken away on every staff, and why not.
score-measures-added = { $count ->
        [one] Mesure ajoutée
       *[other] { $count } mesures ajoutées
    }
score-measures-deleted = { $count ->
        [one] Mesure supprimée
       *[other] { $count } mesures supprimées
    }
# F2.22b2 (ADR-0066 AH5-AH10): a time signature read on the score ($meter is 7/8, $grouping 2+2+3),
# the beats of $count bars grouped, and why not. Glossary: group_beats.
score-reading-meter = indication de mesure { $meter }
# F2.22b4 (ADR-0066 AI6): a time signature drawn as C or the cut C. $name is meter-common-time or
# meter-cut-time, $meter the numbers (4/4).
score-reading-meter-sign = indication de mesure { $name }, { $meter }
score-reading-grouping = temps { $grouping }
score-measure-changed = Propriétés de la mesure modifiées
score-beats-grouped = { $count ->
        [one] Temps regroupés dans une mesure
       *[other] Temps regroupés dans { $count } mesures
    }
score-refused-meter-repeat = L'indication de mesure ne peut pas changer sur une répétition de mesure
score-refused-length-repeat = Une mesure ne peut pas changer de durée sur une répétition de mesure
score-refused-meter-pickup = L'anacrouse est plus longue que cette indication de mesure
score-refused-first-meter = La première indication de mesure ne peut pas être supprimée : double-cliquez dessus pour la modifier
score-refused-beats = Les temps ne peuvent être regroupés que dans des mesures ayant la même indication de mesure
score-refused-insert-repeat = Impossible d'insérer des mesures dans une répétition de mesure
score-refused-no-measures-left = Une partition doit avoir au moins une mesure
score-refused-too-many-measures = Une partition ne peut pas avoir autant de mesures
# F2.22d2a (ADR-0066 V3–V8): $count lines added, tuplets unmade, objects removed by Delete, and two
# refusals. Glossary: ottava_actions, plain_values, objects_deleted.
score-ottava-added = { $count ->
        [one] Ligne d'octave ajoutée
       *[other] Lignes d'octave ajoutées
    }
score-tuplets-plain = { $count ->
        [one] Division irrégulière convertie en notes normales
       *[other] Divisions irrégulières converties en notes normales
    }
score-objects-deleted = { $count ->
        [one] Objet supprimé
       *[other] Objets supprimés
    }
score-refused-ottava = Il y a déjà une ligne d'octave ici
score-refused-ottava-tie = Une note liée dépasserait de la ligne d'octave
# F2.22f1 (ADR-0066 AB2–AB6): after a dynamic or a hairpin was put on the selection ($count of them,
# one per instrument), or only changed; when the same one was there already; why a hairpin cannot
# be put. Glossary: dynamic_actions.
score-dynamic-added = { $count ->
        [one] Nuance ajoutée
       *[other] Nuances ajoutées
    }
score-dynamic-changed = { $count ->
        [one] Nuance modifiée
       *[other] Nuances modifiées
    }
score-hairpin-added = { $count ->
        [one] Soufflet ajouté
       *[other] Soufflets ajoutés
    }
score-hairpin-changed = { $count ->
        [one] Soufflet modifié
       *[other] Soufflets modifiés
    }
score-mark-there = C'est déjà en place
score-refused-hairpin = Il y a déjà un soufflet ici
# F2.22f2 (ADR-0066 AB7–AB10): slurs put on the selection ($count of them), one opened or given up in note
# input, the side X put them on; why S or J did nothing. Glossary: slur, slur_actions, next_spelling.
score-slur-added = { $count ->
        [one] Liaison d'expression ajoutée
       *[other] Liaisons d'expression ajoutées
    }
score-slur-opened = Liaison d'expression ouverte
score-slur-cancelled = Liaison d'expression annulée
score-slur-above = Liaison d'expression au-dessus
score-slur-below = Liaison d'expression en dessous
score-slur-flipped = Sens des liaisons d'expression changé
score-refused-slur = Il n'y a pas de note où terminer la liaison d'expression
score-spelling-none = Ces notes n'ont pas d'autre orthographe
# F2.22d3 (ADR-0066 R1–R10): signs that repeat the previous bar (menu-add-repeat-bar): $count of them
# added, or removed by Delete; why something cannot be written under a sign, or a sign put. A
# selected sign is read by score-reading-bar-repeat below. Glossary: bar_repeat.
score-bar-repeats-added = { $count ->
        [one] Répétition de mesure ajoutée
       *[other] { $count } répétitions de mesure ajoutées
    }
score-bar-repeats-removed = { $count ->
        [one] Répétition de mesure supprimée
       *[other] { $count } répétitions de mesure supprimées
    }
score-refused-bar-repeat = Il y a une répétition de mesure ici : supprimez-la d'abord
score-refused-repeat-first = Il n'y a pas assez de mesures à répéter avant celle-ci
# F2.22g (AG2, AG4, AG8): the bars a two- or four-bar sign needs; a sign of another kind, or out of step
# with these bars, beside; a system or page break asked for, or found, between the bars of one sign.
score-refused-repeat-two = Ce signe occupe deux mesures : sélectionnez-les, ou la première si la suivante est vide
score-refused-repeat-four = Ce signe occupe quatre mesures : sélectionnez-les, ou la première si les suivantes sont vides
score-refused-repeat-beside = Une autre répétition de mesure gêne ici
score-refused-repeat-break = Un saut de système ou de page ne peut pas se trouver dans une répétition de mesure
score-refused-repeat-length = La mesure à répéter n'a pas la même durée
score-refused-repeat-form = Une répétition de mesure ne peut pas franchir une reprise, une volta ou un renvoi
score-refused-repeat-staff = Des notes d'une autre portée sont dessinées ici
# F2C.01b (ADR-0070, AO6-AO8): $count measures, or notes and rests, copied, cut, pasted; the signs a paste
# left out; then why music cannot be copied or pasted. Glossary: copy_music.
score-copied-measures = { $count ->
        [one] { $count } mesure copiée
       *[other] { $count } mesures copiées
    }
score-copied-notes = { $count ->
        [one] { $count } note ou silence copié
       *[other] { $count } notes et silences copiés
    }
score-cut-measures = { $count ->
        [one] { $count } mesure coupée
       *[other] { $count } mesures coupées
    }
score-cut-notes = { $count ->
        [one] { $count } note ou silence coupé
       *[other] { $count } notes et silences coupés
    }
score-pasted-measures = { $count ->
        [one] { $count } mesure collée
       *[other] { $count } mesures collées
    }
score-pasted-notes = { $count ->
        [one] { $count } note ou silence collé
       *[other] { $count } notes et silences collés
    }
score-pasted-signs-left = { $count ->
        [one] { $count } signe non collé : un autre déjà présent se prolonge au-delà de la musique collée
       *[other] { $count } signes non collés : d'autres déjà présents se prolongent au-delà de la musique collée
    }
score-refused-copy-nothing = Les petites notes se copient avec la note dont elles dépendent
score-refused-copy-scattered = Pour copier, sélectionnez des notes qui se suivent dans une seule voix, ou des mesures entières
score-refused-copy-overfull = Une mesure trop remplie ne peut pas être copiée
score-refused-copy-tuplet = Sélectionnez toute la division irrégulière pour la copier
score-refused-copy-repeat = Sélectionnez toutes les mesures de la répétition de mesure pour la copier
score-refused-paste-staves = Il n'y a pas assez de portées à partir d'ici pour toutes celles qui ont été copiées
score-refused-paste-free = Des mesures entières ne peuvent pas être collées sur une mesure libre
score-refused-inside = Une note ou un silence est déjà en cours ici
score-refused-paste-place = Sélectionnez d'abord où coller
# F2C.01c (ADR-0070 AP5, AP7): why there is no music to paste on the system's clipboard, or why it did
# not take the music copied. Glossary: clipboard_music.
score-refused-clipboard-empty = Rien à coller
score-refused-clipboard-other = Le presse-papiers contient autre chose que de la musique d'Orchestra
score-refused-clipboard-version = Cette musique a été copiée avec une autre version d'Orchestra
score-refused-clipboard-unreadable = La musique du presse-papiers est illisible
score-refused-clipboard-failed = Le presse-papiers n'est pas disponible
score-refused-copy-large = Il y a trop de musique à copier en une seule fois
# F2.22e2 (ADR-0068 AA1–AA7): what a score without instruments shows over its page and N says there
# (it names menu-add-instruments, the button beside it), then what the screen reader says after the
# Instruments dialog: $count instruments added or removed. Glossary: instruments_dialog.
score-no-instruments = La partition n'a pas encore d'instruments. Ajoutez-en un avec Instruments… pour commencer à écrire.
score-instruments-added = { $count ->
        [one] { $count } instrument ajouté
       *[other] { $count } instruments ajoutés
    }
score-instruments-removed = { $count ->
        [one] { $count } instrument supprimé
       *[other] { $count } instruments supprimés
    }
score-instruments-renamed = { $count ->
        [one] { $count } instrument renommé
       *[other] { $count } instruments renommés
    }
# The dialog of menu-add-instruments: the list of kinds under their families, the score's list, a
# button under each, and what was just added or removed ($name is the instrument's name).
instruments-dialog-title = Instruments
instruments-dialog-message = Les nouveaux instruments prennent leur place habituelle dans la partition, avec un silence dans chaque mesure.
instruments-dialog-available = Instruments disponibles
instruments-dialog-score = Dans la partition
instruments-dialog-add = Ajouter
instruments-dialog-remove = Supprimer
instruments-dialog-added = Ajouté : { $name }
instruments-dialog-removed = Supprimé : { $name }
instruments-dialog-names = Noms…
instruments-dialog-renamed = Renommé : { $name }
# The dialog of instruments-dialog-names and of a double click on a name in the score. Suggest fills in
# the abbreviation of the instrument's kind; the last text shows under an empty name.
names-dialog-title = Noms de l'instrument
names-dialog-message = Le nom est imprimé avant le premier système, l'abréviation avant les suivants.
names-dialog-name = Nom
names-dialog-abbreviation = Abréviation
names-dialog-suggest = Suggérer
names-dialog-blank = Saisissez un nom.
# The families, headings of the list. Glossary: instrument_families.
instrument-family-woodwinds = Bois
instrument-family-brass = Cuivres
instrument-family-keyboards-plucked = Claviers et cordes pincées
instrument-family-voices = Voix
instrument-family-strings = Cordes
# The key of a transposing instrument, beside its name in the list; in words, because the
# interface font has no flat sign. Glossary: instrument_keys.
instrument-in-b-flat = en si bémol
instrument-in-e-flat = en mi bémol
instrument-in-f = en fa
# An instrument's name with its number when the score has several: "Violin 2".
instrument-numbered = { $name } { $number }
# The instruments: the name a new one gets, then the user's own text. The singing voices end in
# -voice: French writes the viola and the alto voice alike. Glossary: instrument_names.
instrument-piccolo = Piccolo
instrument-flute = Flûte
instrument-oboe = Hautbois
instrument-english-horn = Cor anglais
instrument-clarinet = Clarinette
instrument-bass-clarinet = Clarinette basse
instrument-alto-saxophone = Saxophone alto
instrument-tenor-saxophone = Saxophone ténor
instrument-baritone-saxophone = Saxophone baryton
instrument-bassoon = Basson
instrument-horn = Cor
instrument-trumpet = Trompette
instrument-trombone = Trombone
instrument-euphonium = Euphonium
instrument-tuba = Tuba
instrument-piano = Piano
instrument-harpsichord = Clavecin
instrument-organ = Orgue
instrument-harp = Harpe
instrument-guitar = Guitare
instrument-soprano-voice = Soprano
instrument-mezzo-soprano-voice = Mezzo-soprano
instrument-alto-voice = Alto
instrument-tenor-voice = Ténor
instrument-baritone-voice = Baryton
instrument-bass-voice = Basse
instrument-violin = Violon
instrument-viola = Alto
instrument-cello = Violoncelle
instrument-double-bass = Contrebasse
# Their abbreviations, printed before every system but the first: the key above and -short.
# Glossary: instrument_abbreviations.
instrument-piccolo-short = Picc.
instrument-flute-short = Fl.
instrument-oboe-short = Htb.
instrument-english-horn-short = C. A.
instrument-clarinet-short = Cl.
instrument-bass-clarinet-short = Cl. b.
instrument-alto-saxophone-short = Sax. a.
instrument-tenor-saxophone-short = Sax. t.
instrument-baritone-saxophone-short = Sax. bar.
instrument-bassoon-short = Bsn.
instrument-horn-short = Cor
instrument-trumpet-short = Trp.
instrument-trombone-short = Tbn.
instrument-euphonium-short = Euph.
instrument-tuba-short = Tba.
instrument-piano-short = Pno.
instrument-harpsichord-short = Clav.
instrument-organ-short = Org.
instrument-harp-short = Hpe.
instrument-guitar-short = Guit.
instrument-soprano-voice-short = S.
instrument-mezzo-soprano-voice-short = Ms.
instrument-alto-voice-short = A.
instrument-tenor-voice-short = T.
instrument-baritone-voice-short = Bar.
instrument-bass-voice-short = B.
instrument-violin-short = Vln.
instrument-viola-short = Alt.
instrument-cello-short = Vlc.
instrument-double-bass-short = Cb.
# F2.22d2b (ADR-0066 V9–V10, Q1–Q9): notes respelled by their key signature ($count of them, or none to
# change), then the dialog of menu-add-key-signature: its title, how far the key reaches, what
# happens to instruments with another key, the choice of the mode and the list of keys (named by
# score-key and score-reading-key-accidentals), with dialog-ok and dialog-cancel. Glossary:
# respell, key_dialog, key_signature.
score-respelled = { $count ->
        [one] { $count } note réécrite
       *[other] { $count } notes réécrites
    }
score-respelled-none = Les notes sont déjà écrites selon l'armure
# The dialog of menu-add-dynamic (F2.22f1, ADR-0066 AB1), with dialog-ok and dialog-cancel: its title,
# what to type, the field's name. Glossary: dynamic_actions.
dynamic-dialog-title = Nuance
dynamic-dialog-message = Saisissez un signe, par exemple mf ou sfz, ou des mots, par exemple più f. La nuance se place au début de la sélection et vaut pour tout l'instrument.
dynamic-dialog-label = Nuance
# The dialog of menu-add-insert-bars (F2.22b1, ADR-0066 AH1), with dialog-ok and dialog-cancel: how
# many bars, where they go, and what shows under a number it cannot use. Glossary: insert_bars.
bars-dialog-title = Insérer des mesures
bars-dialog-message = Les nouvelles mesures sont vides sur toutes les portées.
bars-dialog-count = Nombre de mesures
bars-dialog-place = Où
bars-dialog-before = Avant la sélection
bars-dialog-after = Après la sélection
bars-dialog-start = Au début de la partition
bars-dialog-end = À la fin de la partition
bars-dialog-wrong = Saisissez un nombre de 1 à { $most }.
# The dialogs of menu-add-time-signature and menu-add-group-beats (F2.22b2, ADR-0066 AH5-AH10), with
# dialog-ok and dialog-cancel. $number is the whole numerator (7), $meter what was typed (7/8).
# Glossary: group_beats.
meter-dialog-title = Indication de mesure
meter-dialog-message = Elle s'applique du début de la première mesure sélectionnée jusqu'à la prochaine indication de mesure, et la musique comprise entre les deux est réécrite dans les nouvelles mesures.
meter-dialog-common = Indications de mesure courantes
# F2.22b4 (ADR-0066 AI3): the rows of C and the cut C, $name being one of the two names. Glossary:
# common_time.
meter-dialog-sign = { $meter }, { $name }
meter-common-time = C
meter-cut-time = C barré
meter-dialog-meter = Indication de mesure
meter-dialog-beats = Groupement des temps
meter-dialog-keep = Conserver le contenu des mesures
meter-dialog-usual = Temps habituels
meter-dialog-choose = Choisissez un groupement
meter-dialog-whole = { $number }, sans groupes
meter-dialog-wrong = Saisissez une indication de mesure, par exemple 7/8, 3+2+2/8, C ou C|.
meter-dialog-missing = Choisissez le groupement des temps.
meter-dialog-later = Le groupement pourra être modifié plus tard, mesure par mesure, avec Regrouper les temps…
meter-dialog-total = Saisissez des groupes dont la somme est { $meter }, par exemple 2+2+3 pour 7/8.
beats-dialog-title = Regrouper les temps
beats-dialog-message = Cela change la façon de compter les temps des mesures sélectionnées et leurs ligatures, pas l'indication de mesure.
beats-dialog-section = Comme l'indication de mesure
# The dialog of menu-format-bar-properties (F2.22b3, ADR-0066 AH11-AH12), with dialog-ok and
# dialog-cancel. $meter is the bar's time signature (4/4), $most the highest number.
# Glossary: bar_properties, pickup.
bar-dialog-title = Propriétés de la mesure
bar-dialog-message = Seule la première mesure sélectionnée est modifiée ; son indication de mesure est { $meter }.
bar-dialog-kind = Type de mesure
bar-dialog-normal = Normale
bar-dialog-pickup = Anacrouse
bar-dialog-irregular = Incomplète ou plus longue
bar-dialog-free = Libre, non mesurée
bar-dialog-length = Durée réelle
bar-dialog-uncounted = Ne pas compter cette mesure
bar-dialog-restart = Reprendre la numérotation à
bar-dialog-wrong-length = Saisissez une durée, par exemple 1/4 ou 5/8.
bar-dialog-wrong-pickup = Une anacrouse est plus courte que { $meter }.
bar-dialog-wrong-restart = Saisissez un nombre de 0 à { $most }, ou laissez le champ vide.
key-dialog-title = Armure
key-dialog-message = La tonalité vaut du début de la première mesure sélectionnée jusqu'au prochain changement d'armure.
key-dialog-instruments = C'est la tonalité réelle : les instruments transpositeurs affichent la leur. Les instruments qui ont leur propre armure la gardent.
key-dialog-mode = Mode
key-dialog-major = Majeur
key-dialog-minor = Mineur
key-dialog-keys = Tonalité
# F2.22d1 (U7, U10): $count breaks added or removed. Glossary: layout_breaks.
score-break-system = { $count ->
        [one] Saut de système ajouté
       *[other] Sauts de système ajoutés
    }
score-break-page = { $count ->
        [one] Saut de page ajouté
       *[other] Sauts de page ajoutés
    }
score-break-removed = { $count ->
        [one] Saut supprimé
       *[other] Sauts supprimés
    }
# F2.22a2a (choice J8): what the screen reader says entering and leaving note input; $duration
# is the duration of the next entry, read as score-duration reads a note's value.
score-note-input-on = Saisie des notes, { $duration }
score-note-input-off = Saisie des notes désactivée
# F2.22c2a (precision M6): note input entered in a voice other than the first, and a voice chosen;
# $voice is its number (2 to 4 entering note input, 1 to 4 when chosen).
score-note-input-on-voice = Saisie des notes, voix { $voice }, { $duration }
score-note-input-voice = Voix { $voice }
# F2.22c2b (ADR-0066 M10, choice N5): what the screen reader says after X or the automatic
# stem direction; $count is the number of chords. Glossary: stem, stem_actions.
score-stems-up = { $count ->
        [one] Hampe vers le haut
       *[other] Hampes vers le haut
    }
score-stems-down = { $count ->
        [one] Hampe vers le bas
       *[other] Hampes vers le bas
    }
score-stems-flipped = Sens des hampes inversé
score-stems-auto = { $count ->
        [one] Hampe automatique
       *[other] Hampes automatiques
    }
menu-help = Aide
    .mnemonic = d
menu-help-contents = Guide de l'utilisateur
    .mnemonic = g
menu-help-about = À propos d'{ app-name }
    .mnemonic = p

## macOS's own menus (F2.11e2, ADR-0048 AM9; glossary: mac_settings … mac_bring_all_to_front).
## Shown only in the system's menu bar on macOS: the application menu (Settings, Services, Hide,
## Hide Others, Show All, Quit) and the Window menu (Minimize, Zoom, Bring All to Front). The
## names are Apple's own in each language, so they match every other Mac program; { app-name }
## is the program's name, placed where the language wants it. No mnemonics: macOS has none.

menu-mac-settings = Réglages…
menu-mac-services = Services
menu-mac-hide = Masquer { app-name }
menu-mac-hide-others = Masquer les autres
menu-mac-show-all = Tout afficher
menu-mac-quit = Quitter { app-name }
menu-mac-window = Fenêtre
menu-mac-minimize = Placer dans le Dock
menu-mac-zoom = Zoom
menu-mac-bring-all-to-front = Tout ramener au premier plan

## Our title bar's window buttons (F2.11b2, ADR-0049 TB10; glossary: window_close …
## window_minimize). Drawn only where the system draws no frame (GNOME on Wayland), so the names
## are GTK's own; they are what assistive technologies read and the buttons' tooltips.
## "restore" is the Maximise button's name while the window is maximised.

window-close = Fermer
window-maximize = Maximiser
window-restore = Restaurer
window-minimize = Réduire

## Keys' names in shortcuts, as menus write them next to an item, joined by "+" (glossary:
## key_ctrl … key_numpad; ADR-0048 AM12, F2.11d2a). $number is a function key's number (1–24),
## $digit a digit of the numeric keypad (0–9).

key-ctrl = Ctrl
key-shift = Maj
key-alt = Alt
key-super = Super
key-windows = Win
key-enter = Entrée
key-escape = Échap
key-tab = Tab
key-space = Espace
key-backspace = Retour arrière
key-delete = Suppr
key-insert = Inser
key-home = Origine
key-end = Fin
key-page-up = Pg. préc
key-page-down = Pg. suiv
key-left = Gauche
key-right = Droite
key-up = Haut
key-down = Bas
key-menu = Menu
key-function = F{ $number }
key-numpad = Num { $digit }

## Status bar (glossary: measure → "mesure", feminine). French CLDR plural "one" covers 0 and 1,
## so "0 mesure sélectionnée" is produced, which is correct French.

status-measures-selected =
    { $count ->
        [one] { $count } mesure sélectionnée
       *[other] { $count } mesures sélectionnées
    }

## Dialog buttons (glossary: restore_defaults, ok, cancel, dialog_close)

dialog-restore-defaults = Réinitialiser aux valeurs par défaut
dialog-ok = OK
dialog-cancel = Annuler
dialog-close = Fermer

## The About dialog (F2.12a3b, ADR-0050 DG10; glossary: about, version, license, source_code,
## bundled_fonts, all_rights_reserved, logo). Its title is menu-help-about. $version is the
## program's version ("0.0.0"), $url the source repository's address; the fonts' and the
## licences' names are proper names and stay in English.

about-version = Version { $version }
about-license = Logiciel libre distribué sous la Licence publique générale GNU, version 3 ou ultérieure.
about-logo-notice = Le logo est © 2026 Emanuele Rainoldi, tous droits réservés : il n'est pas couvert par cette licence.
about-source = Code source : { $url }
about-fonts = Polices incluses : Inter, Bravura et JetBrains Mono, sous licence SIL Open Font License 1.1.
about-logo = Logo d'{ app-name }

## The Preferences (F2.12a4a, ADR-0050 DG8–DG9; glossary: preferences, preferences_section,
## appearance, theme, theme_mode, system_mode, light, dark, blinking_cursor, theme_pairs). The
## title has no ellipsis (the menu item has one). The pairs' names are the ten built-in themes
## of ADR-0037 T1, translated where they are common words (owner's choice 8 of F2.12a4a).

prefs-title = Préférences
prefs-sections = Sections
prefs-section-appearance = Apparence
prefs-theme = Thème
prefs-mode = Mode
prefs-mode-system = Système
prefs-mode-light = Clair
prefs-mode-dark = Sombre
# The score's paper (ADR-0062, F2.21c1; glossary: score_paper_ink, score_paper_choice): which
# colours the page of the score takes, apart from the Mode. The values agree with "paper"
# (light paper, dark paper); the last one makes the page follow the Mode.
prefs-paper = Papier de la partition
prefs-paper-light = Clair
prefs-paper-dark = Sombre
prefs-paper-theme = Selon le thème
prefs-caret-blink = Curseur clignotant
theme-absolute = Absolu
theme-graphite = Graphite
theme-signal = Signal
theme-parchment = Parchemin
theme-slate = Ardoise
theme-studio = Studio
theme-forest = Forêt
theme-lagoon = Lagon
theme-nocturne = Nocturne
theme-snow = Neige

## The Preferences' Language and Keyboard sections (F2.12a4b1; glossary: language, keyboard,
## system_language, fine_adjustment, language_names). The languages' names are each written in
## its own language, the same in every catalogue (owner's choice 1 of F2.12a4b1). A new language
## applies at once (F2.13, ADR-0053); *System language* names, in brackets, the language the
## system's languages give ($language: one of the six names below, as written there).

prefs-section-language = Langue
prefs-section-keyboard = Clavier
prefs-language = Langue
prefs-language-system = Langue du système ({ $language })
prefs-fine-modifier = Réglage fin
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

prefs-section-playback = Lecture
prefs-playback-intro = Comment les accents et les nuances sont joués. Ces valeurs sont personnelles : elles valent pour tous les projets.
prefs-playback-articulations = Accents d'articulation
prefs-playback-dynamic-accents = Accents de nuance
prefs-playback-changes = Changements de niveau
prefs-playback-louder = Plus fort de
prefs-playback-back = Retour en
prefs-playback-held = Tenu
prefs-playback-change = Changement en
prefs-playback-ms = { $value } ms
prefs-playback-step = { $value }
articulation-soft-accent = Accent adouci
articulation-stress = Accentué
articulation-accent = Accent
articulation-marcato = Marcato
articulation-unstress = Inaccentué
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

file-untitled = Sans titre
file-filter-project = Projet { app-name }
file-open-title = Ouvrir un projet
file-save-title = Enregistrer le projet sous
file-chooser-unavailable-title = Impossible de choisir des fichiers
file-chooser-unavailable-message = { app-name } utilise la fenêtre du bureau pour choisir les fichiers, mais aucun service du bureau ne la fournit. Il faut le paquet xdg-desktop-portal avec celui du bureau utilisé (par exemple xdg-desktop-portal-kde ou xdg-desktop-portal-gnome).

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
project-save-changes-title = Enregistrer les modifications de « { $name } » ?
project-save-changes-message = Vos modifications seront perdues si vous ne les enregistrez pas.
dialog-save = Enregistrer
dialog-dont-save = Ne pas enregistrer
project-replace-title = Un fichier nommé « { $file } » existe déjà. Voulez-vous le remplacer ?
project-replace-message = Le remplacer écrasera son contenu.
dialog-replace = Remplacer
project-new-error-title = Impossible de créer un nouveau projet
project-new-error-message = Il s'agit d'une erreur d'{ app-name } : veuillez la signaler.
project-open-error-title = Impossible d'ouvrir « { $file } »
project-open-error-not-found = Ce fichier n'existe pas ou n'est pas accessible pour le moment.
project-open-error-permission = { app-name } n'a pas la permission de lire ce fichier.
project-open-error-read = Le fichier n'a pas pu être lu.
project-open-error-too-large = Le fichier est plus volumineux que ce qu'{ app-name } peut ouvrir.
project-open-error-not-project = Ce fichier n'est pas un projet { app-name }.
project-open-error-newer = Ce projet a été enregistré avec une version plus récente d'{ app-name }. Installez la dernière version pour l'ouvrir.
project-open-error-damaged = Le fichier est endommagé : une partie ne peut pas être lue comme un projet { app-name }.
project-save-error-title = Impossible d'enregistrer « { $file } »
project-save-error-permission = { app-name } n'a pas la permission d'écrire ce fichier ou son dossier.
project-save-error-full = Il n'y a pas assez d'espace sur le disque.
project-save-error-write = Le fichier n'a pas pu être écrit.
project-save-error-internal = Le projet n'a pas pu être préparé pour l'enregistrement. Il s'agit d'une erreur d'{ app-name } : veuillez la signaler.
project-save-error-kept = Le fichier qui s'y trouvait déjà, le cas échéant, est resté tel quel.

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

recovery-title = Récupérer les modifications non enregistrées ?
recovery-message = { app-name } s'est fermé de manière inattendue. Voulez-vous récupérer les modifications non enregistrées de « { $name } » ?
recovery-age-now = Enregistrées automatiquement il y a moins d'une minute.
recovery-age-minutes = { $count ->
    [one] Enregistrées automatiquement il y a { $count } minute.
   *[other] Enregistrées automatiquement il y a { $count } minutes.
}
recovery-age-hours = { $count ->
    [one] Enregistrées automatiquement il y a { $count } heure.
   *[other] Enregistrées automatiquement il y a { $count } heures.
}
recovery-age-days = { $count ->
    [one] Enregistrées automatiquement il y a { $count } jour.
   *[other] Enregistrées automatiquement il y a { $count } jours.
}
recovery-original-changed = « { $file } » a été enregistré depuis.
dialog-recover = Récupérer
dialog-discard = Abandonner
dialog-later = Plus tard
recovery-unreadable-title = Impossible de récupérer les modifications non enregistrées
recovery-unreadable-damaged = La copie enregistrée automatiquement est endommagée.
recovery-unreadable-newer = La copie a été enregistrée par une version plus récente d'{ app-name }. Installez la dernière version pour la récupérer.
recovery-unreadable-choice = Abandonnez la copie, ou choisissez Plus tard pour que la question vous soit reposée au prochain démarrage d'{ app-name }.
recovery-discard-error-title = Impossible d'abandonner les modifications non enregistrées
recovery-discard-error-permission = { app-name } n'est pas autorisé à supprimer la copie enregistrée automatiquement.
recovery-discard-error-other = La copie enregistrée automatiquement n'a pas pu être supprimée.
recovery-discard-error-again = La question vous sera reposée au prochain démarrage d'{ app-name }.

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

prefs-section-saving = Enregistrement
prefs-saving-intro = Tant qu'un projet a des modifications non enregistrées, { app-name } en garde une copie, pour que vous puissiez récupérer votre travail si le programme se ferme de façon inattendue. La copie ne remplace jamais votre fichier.
prefs-autosave = Enregistrer automatiquement
prefs-autosave-every = { $count ->
    [one] Enregistrer une copie toutes les minutes
   *[other] Enregistrer une copie toutes les { $count } minutes
}
prefs-autosave-interval = Intervalle entre les copies
prefs-saving-folder = Les copies sont conservées dans ce dossier :
autosave-unavailable-title = L'enregistrement automatique n'est pas disponible
autosave-unavailable-none = Ce système n'indique aucun dossier où { app-name } puisse conserver ses copies de récupération.
autosave-unavailable-folder = { app-name } n'a pas pu utiliser le dossier de ses copies de récupération.
autosave-permission = { app-name } n'est pas autorisé à écrire dans le dossier de ses copies de récupération.
autosave-unavailable-effect = Si { app-name } se ferme de façon inattendue, les modifications non enregistrées ne pourront pas être récupérées. Enregistrer fonctionne comme d'habitude.
autosave-error-title = Votre travail n'a pas pu être enregistré automatiquement
autosave-error-write = La copie de récupération n'a pas pu être écrite.
autosave-error-kept = Votre travail n'est pas perdu : vous pouvez toujours l'enregistrer avec Enregistrer. Ce message ne réapparaîtra pas tant que l'enregistrement automatique ne fonctionnera pas de nouveau.

## The shortcut editor in the Preferences' Keyboard section (F2.12c1, ADR-0048 AM7; glossary:
## shortcut, command, reassign, add, remove, search, restore_defaults, key_escape). $command and
## $owner are commands' names as the menus write them ("Save as…" keeps its ellipsis); $shortcut is a
## shortcut written as the menus write it ("Ctrl+Shift+S", "⇧⌘S"); $search is what the user typed in
## the search field. prefs-shortcut-capture is shown inside the box that waits for the keys;
## prefs-shortcut-fixed under it when a key that cannot be assigned is pressed. The two questions
## come when the shortcut, or a default being restored, belongs to another command; their button
## is dialog-reassign, with dialog-cancel.

prefs-shortcuts = Raccourcis
prefs-shortcuts-search = Rechercher des commandes
prefs-shortcuts-commands = Commandes
prefs-shortcuts-no-match = Aucune commande ne correspond à « { $search } ».
prefs-shortcuts-of = Raccourcis de « { $command } »
prefs-shortcuts-none = Aucun raccourci
prefs-shortcut-add = Ajouter…
prefs-shortcut-remove = Enlever
prefs-shortcuts-restore-all = Réinitialiser tous les raccourcis
prefs-shortcut-capture = Appuyez sur le raccourci, ou sur Échap pour annuler
prefs-shortcut-capture-name = Nouveau raccourci pour « { $command } »
prefs-shortcut-fixed = { $shortcut } ne peut pas être affecté : il sert à se déplacer dans le programme, aux menus ou au système.
prefs-shortcut-conflict-title = { $shortcut } est déjà affecté à « { $owner } »
prefs-shortcut-conflict-message = L'affecter plutôt à « { $command } » ? « { $owner } » ne l'aura plus.
prefs-shortcut-restore-conflict-title = Certains raccourcis par défaut de « { $command } » sont affectés à d'autres commandes
prefs-shortcut-restore-conflict-message = Les rendre à « { $command } » ? Les autres commandes ne les auront plus.
dialog-reassign = Réaffecter

## Importing and exporting the shortcuts (F2.12c2, ADR-0051; glossary: import, export, shortcut,
## replace). $file is a file's whole name ("Mine.orchestra-shortcuts"); $count a number of entries.
## file-shortcuts-name is the name proposed when exporting, without the extension (the program adds
## ".orchestra-shortcuts"). The question comes before an import replaces shortcuts the user had
## changed (buttons: dialog-replace, dialog-cancel). The report comes after an import when some
## entries of the file could not be used. The errors' other messages are those of the project's
## (project-open-error-*, project-save-error-*).

prefs-shortcuts-import = Importer…
prefs-shortcuts-export = Exporter…
file-filter-shortcuts = Raccourcis { app-name }
file-import-shortcuts-title = Importer les raccourcis
file-export-shortcuts-title = Exporter les raccourcis
file-shortcuts-name = Raccourcis
prefs-shortcuts-import-question-title = Remplacer vos raccourcis par ceux de « { $file } » ?
prefs-shortcuts-import-question-message = Les raccourcis que vous avez modifiés seront perdus.
prefs-shortcuts-imported-title = Raccourcis importés
prefs-shortcuts-imported-unused = Entrées de « { $file } » non utilisées : { $count }
prefs-shortcuts-import-error-title = Impossible d'importer « { $file } »
prefs-shortcuts-import-error-not-shortcuts = Ce fichier n'est pas un fichier de raccourcis { app-name }.
prefs-shortcuts-import-error-newer = Ce fichier a été enregistré avec une version plus récente d'{ app-name }. Installez la dernière version pour l'importer.
prefs-shortcuts-import-error-damaged = Le fichier est endommagé : il ne peut pas être lu comme des raccourcis { app-name }.
prefs-shortcuts-export-error-title = Impossible d'exporter « { $file } »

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

prefs-theme-duplicate = Dupliquer
prefs-theme-delete = Supprimer
prefs-theme-name = Nom
prefs-theme-copy-name = { $name } (copie)
prefs-theme-colors = Couleurs
prefs-theme-builtin = Les thèmes intégrés ne peuvent pas être modifiés : dupliquez-en un pour créer le vôtre.
prefs-theme-editing-light = Voici les couleurs de la moitié claire. Pour modifier la moitié sombre, choisissez Sombre dans Mode.
prefs-theme-editing-dark = Voici les couleurs de la moitié sombre. Pour modifier la moitié claire, choisissez Clair dans Mode.
prefs-theme-restore = Restaurer
prefs-theme-value-name = Valeur de « { $color } »
prefs-theme-readability = Lisibilité
prefs-theme-readability-ok = Tous les textes et contrôles se lisent bien.
prefs-theme-readability-problem =
    { $kind ->
        [graphic]
            { $severity ->
                [invisible] La couleur « { $color } » est presque invisible sur « { $background } ».
               *[hard] La couleur « { $color } » se distingue mal sur « { $background } ».
            }
       *[text]
            { $severity ->
                [invisible] La couleur « { $color } » est presque invisible sur « { $background } ».
                [hard] La couleur « { $color } » se lit difficilement sur « { $background } ».
               *[weak] La couleur « { $color } » se lit sur « { $background } », mais pas assez bien pour les personnes qui voient mal.
            }
    }
prefs-theme-readability-same =
    { $count ->
        [one] La couleur « { $culprit } » a le même problème avec une autre couleur.
       *[other] La couleur « { $culprit } » a le même problème avec { $count } autres couleurs.
    }
prefs-theme-readability-advice =
    { $advice ->
        [either]
            { $direction ->
                [lighter]
                    { $partner-direction ->
                        [lighter] Éclaircissez la couleur « { $culprit } », ou éclaircissez la couleur « { $partner } ».
                       *[darker] Éclaircissez la couleur « { $culprit } », ou assombrissez la couleur « { $partner } ».
                    }
               *[darker]
                    { $partner-direction ->
                        [lighter] Assombrissez la couleur « { $culprit } », ou éclaircissez la couleur « { $partner } ».
                       *[darker] Assombrissez la couleur « { $culprit } », ou assombrissez la couleur « { $partner } ».
                    }
            }
        [restore] Aucune couleur plus claire ou plus foncée à la place de « { $culprit } » ne suffit : cliquez sur « { prefs-theme-restore } » sur sa ligne.
       *[change]
            { $direction ->
                [lighter] Éclaircissez la couleur « { $culprit } ».
               *[darker] Assombrissez la couleur « { $culprit } ».
            }
    }
## The text, lines and density rows (F2.12b2a; glossary: text_size, font_roles, equal_width_digits,
## theme_lines, density). Plain words, not designers' terms: "Rounded corners" rather than
## "corner radius". prefs-theme-pixels writes a value in pixels and prefs-theme-percent a
## percentage, $value a whole number; follow the language's habit for the space before "%" (a
## no-break space where there is one). The family names other than Inter and JetBrains Mono (the
## fonts' own names, never translated) describe Inter with digits of the same width, for numbers
## that change in place.

prefs-theme-text = Texte
prefs-theme-text-size = Taille du texte
prefs-theme-family-ui = Police de l'interface
prefs-theme-family-numeric = Police des nombres
prefs-theme-family-code = Police des chemins et des détails
prefs-theme-family-inter = Inter
prefs-theme-family-inter-tabular = Inter, chiffres de même largeur
prefs-theme-family-mono = JetBrains Mono
prefs-theme-lines = Lignes, coins et ombres
prefs-theme-shape-corners = Coins arrondis
prefs-theme-shape-lines = Épaisseur des lignes
prefs-theme-shape-focus = Épaisseur de la décoration du focus
prefs-theme-shape-shadow-blur = Flou de l'ombre
prefs-theme-shape-shadow-distance = Distance de l'ombre
prefs-theme-shape-dialog-frame = Épaisseur du cadre des dialogues
prefs-theme-density = Densité
prefs-theme-density-comfortable = Confortable
prefs-theme-density-compact = Compacte
prefs-theme-pixels = { $value } px
prefs-theme-percent = { $value } %
## Theme files (F2.12b2b, ADR-0052; glossary: import, export, theme). As the shortcut files' texts
## above: file-filter-themes names the file type in the system's chooser; the error texts follow
## the project's and the shortcuts' wording. $file is a file's whole name, $count a number of
## entries.

prefs-theme-import = Importer…
prefs-theme-export = Exporter…
file-filter-themes = Thèmes { app-name }
file-import-theme-title = Importer un thème
file-export-theme-title = Exporter le thème
prefs-theme-imported-title = Thème importé
prefs-theme-imported-unused = Entrées de « { $file } » non utilisées : { $count }
prefs-theme-import-error-title = Impossible d'importer « { $file } »
prefs-theme-import-error-not-theme = Ce fichier n'est pas un fichier de thème { app-name }.
prefs-theme-import-error-newer = Ce fichier a été enregistré avec une version plus récente d'{ app-name }. Installez la dernière version pour l'importer.
prefs-theme-import-error-damaged = Le fichier est endommagé : il ne peut pas être lu comme un thème { app-name }.
prefs-theme-export-error-title = Impossible d'exporter « { $file } »
## The colour picker in the theme editor (F2.12b3b; glossary: color_picker_parts). prefs-theme-choose
## names the swatch button that opens the picker, $color the colour's name (a row of the editor).
## The three parts are named for screen readers, in plain words: the square (intensity, i.e.
## saturation, and brightness), the strip of hues, the strip of transparency.

prefs-theme-choose = Choisir la couleur « { $color } »
prefs-theme-picker-square = Intensité et luminosité
prefs-theme-picker-hue = Teinte
prefs-theme-picker-alpha = Transparence
prefs-theme-delete-title = Supprimer le thème « { $name } » ?
prefs-theme-delete-message = Ses couleurs seront perdues.
dialog-delete = Supprimer
theme-color-surface = Arrière-plan des fenêtres
theme-color-surface-raised = Arrière-plan des panneaux
theme-color-surface-sunken = Arrière-plan des champs
theme-color-surface-overlay = Arrière-plan des menus et dialogues
theme-color-border = Bordures et séparateurs
theme-color-control-border = Bordures des contrôles
theme-color-text = Texte standard
theme-color-text-muted = Texte secondaire
theme-color-text-disabled = Texte désactivé
theme-color-accent = Couleur d'accentuation
theme-color-accent-hover = Couleur d'accentuation sous le pointeur
theme-color-accent-pressed = Couleur d'accentuation enfoncée
theme-color-on-accent = Texte sur la couleur d'accentuation
theme-color-accent-text = Texte en couleur d'accentuation
theme-color-control = Arrière-plan des boutons
theme-color-control-hover = Arrière-plan des boutons sous le pointeur
theme-color-control-pressed = Arrière-plan des boutons enfoncés
theme-color-selection = Arrière-plan de sélection
theme-color-on-selection = Texte sélectionné
theme-color-focus = Décoration du focus
theme-color-error = Erreurs
theme-color-warning = Avertissements
theme-color-success = Succès
theme-color-shadow = Ombre
theme-color-paper = Papier de la partition
theme-color-ink = Encre de la partition
theme-color-ink-selected = Sélection dans la partition
theme-color-selection-fill = Arrière-plan de sélection dans la partition

## The notation view (F2.21a2, ADR-0061 NV6): the name assistive technologies give the score, and
## the description read after it, the number of pages ($count, a whole number from 1).
score-view = Partition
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
        [one] { $selected } élément sélectionné
       *[other] { $selected } éléments sélectionnés
    }
score-view-pages-range =
    { $count ->
        [one] { $count } page
       *[other] { $count } pages
    }, { $bars ->
        [one] { $bars } mesure sélectionnée
       *[other] { $bars } mesures sélectionnées
    } sur { $staves ->
        [one] { $staves } portée
       *[other] { $staves } portées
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
        [one] { $count } élément sélectionné
       *[other] { $count } éléments sélectionnés
    }
score-pitch =
    { $step ->
        [c] do
        [d] ré
        [e] mi
        [f] fa
        [g] sol
        [a] la
       *[b] si
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}dièse{" "}
        [flat] {" "}bémol{" "}
        [double-sharp] {" "}double dièse{" "}
        [double-flat] {" "}double bémol{" "}
        [triple-sharp] {" "}triple dièse{" "}
        [triple-flat] {" "}triple bémol{" "}
    }{ $octave }
score-pitch-microtonal =
    { $step ->
        [c] do
        [d] ré
        [e] mi
        [f] fa
        [g] sol
        [a] la
       *[b] si
    }{ $octave } { $direction ->
        [down] moins
       *[up] plus
    } { $num }/{ $den } de ton
score-duration =
    { $value ->
        [maxima] maxime
        [longa] longue
        [breve] carrée
        [whole] ronde
        [half] blanche
       *[quarter] noire
        [eighth] croche
        [sixteenth] double croche
        [thirty-second] triple croche
        [sixty-fourth] quadruple croche
        [hundred-twenty-eighth] quintuple croche
        [two-hundred-fifty-sixth] sextuple croche
        [five-hundred-twelfth] septuple croche
        [thousand-twenty-fourth] octuple croche
    }{ $dots ->
        [1] {" "}pointée
        [2] {" "}double pointée
        [3] {" "}triple pointée
        [4] {" "}quadruple pointée
       *[0] {""}
    }
score-rest =
    { $value ->
        [maxima] silence de maxime{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [longa] bâton de quatre pauses{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [breve] bâton de pause{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [whole] pause{ $dots ->
            [1] {" "}pointée
            [2] {" "}double pointée
            [3] {" "}triple pointée
            [4] {" "}quadruple pointée
           *[0] {""}
        }
        [half] demi-pause{ $dots ->
            [1] {" "}pointée
            [2] {" "}double pointée
            [3] {" "}triple pointée
            [4] {" "}quadruple pointée
           *[0] {""}
        }
       *[quarter] soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [eighth] demi-soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [sixteenth] quart de soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [thirty-second] huitième de soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [sixty-fourth] seizième de soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [hundred-twenty-eighth] trente-deuxième de soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [two-hundred-fifty-sixth] soixante-quatrième de soupir{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [five-hundred-twelfth] silence de septuple croche{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
        [thousand-twenty-fourth] silence d’octuple croche{ $dots ->
            [1] {" "}pointé
            [2] {" "}double pointé
            [3] {" "}triple pointé
            [4] {" "}quadruple pointé
           *[0] {""}
        }
    }
score-rest-whole-bar =
    pause de mesure entière
score-reading-chord =
    accord de { $count } notes
score-reading-note-of =
    note { $index } sur { $count }
score-reading-tied =
    liée
score-reading-let-ring =
    laisser vibrer
score-reading-grace =
    { $kind ->
        [acciaccatura] acciaccatura
       *[appoggiatura] appoggiature
    }
score-reading-voice =
    voix { $number }
score-reading-tuplet =
    { $kind ->
        [triplet] triolet
       *[other] division irrégulière { $actual }:{ $normal }
    }
score-reading-bar =
    mesure { $number }
score-reading-bar-unnumbered =
    mesure sans numéro
score-reading-unnumbered =
    sans numéro
score-reading-beat =
    temps { $beat }
score-reading-beat-between =
    temps { $beat } et { $num }/{ $den }
score-reading-staff =
    { $instrument }
score-reading-staff-of =
    { $instrument }, portée { $staff }
score-reading-range =
    { $bars ->
        [one] { $bars } mesure sélectionnée
       *[other] { $bars } mesures sélectionnées
    } sur { $staves ->
        [one] { $staves } portée
       *[other] { $staves } portées
    }, { $bars ->
        [one] mesure { $from }
       *[other] de la mesure { $from } à la mesure { $to }
    }, { $staves ->
        [one] { $first }
       *[other] de { $first } à { $last }
    }
# F2.21c2b2b (ADR-0065 RD9): what the screen reader says about the other objects. Same shape as
# a note's: what it is, then where ($place is an already read "measure 4, beat 1" or "beat 1";
# $what says which it starts with, bar or beat, for the languages whose preposition agrees with
# it), then whose. $clef, $kind, $mode, $mark select a name; $text is a dynamic's own text;
# $first and $last are instruments' names. Glossary: clef_names, key_names, barline_kinds,
# dynamic_words, hairpin, ottava_lines, group_brackets, slur.
score-reading-barline =
    { $kind ->
       *[single] barre de mesure
        [double] double barre de mesure
        [final] barre de mesure finale
        [repeat-start] barre de début de reprise
        [repeat-end] barre de fin de reprise
        [repeat-both] barre de fin et de début de reprise
    }
# F2.22b3 (ADR-0066 AH14): after the name of one selected bar, what its + or - shows.
score-reading-bar-more = plus remplie que son indication de mesure
score-reading-bar-less = plus courte que son indication de mesure
score-reading-bar-end = fin de la { $bar }
# F2.22d3: a bar-repeat sign, then the bar it repeats ($bar is score-reading-bar). Glossary: bar_repeat.
# $bars is 1, 2 or 4, the bars the sign repeats (F2.22g); $bar is then score-reading-bars.
score-reading-bar-repeat =
    { $bars ->
       *[1] répétition de mesure
        [2] répétition de deux mesures
        [4] répétition de quatre mesures
    }
score-reading-bar-repeat-source =
    { $bars ->
        [1] répète la { $bar }
       *[other] répète les { $bar }
    }
score-reading-bars =
    { $bars ->
        [2] mesures { $from } et { $to }
       *[other] mesures { $from } à { $to }
    }
score-reading-clef =
    { $clef ->
       *[treble] clé de sol
        [treble-8vb] clé de sol ottava bassa
        [treble-8va] clé de sol ottava alta
        [treble-15mb] clé de sol quindicesima bassa
        [treble-15ma] clé de sol quindicesima alta
        [french-violin] clé de sol 1re ligne
        [bass] clé de fa
        [bass-8vb] clé de fa ottava bassa
        [bass-8va] clé de fa ottava alta
        [baritone-f] clé de fa 3e ligne
        [sub-bass] clé de fa 5e ligne
        [soprano] clé d’ut 1re ligne
        [mezzo-soprano] clé d’ut 2e ligne
        [alto] clé d’ut 3e ligne
        [tenor] clé d’ut 4e ligne
        [baritone-c] clé d’ut 5e ligne
        [percussion] clé de percussion
    }
score-reading-clef-other = clé { $sign ->
        [g] de sol
        [f] de fa
       *[c] d’ut
    }, ligne { $line }
score-reading-key-signature = armure
score-key =
    { $step ->
       *[c] do
        [d] ré
        [e] mi
        [f] fa
        [g] sol
        [a] la
        [b] si
    }{ $alter ->
       *[natural] {""}
        [sharp] {" "}dièse
        [flat] {" "}bémol
        [double-sharp] {" "}double dièse
        [double-flat] {" "}double bémol
        [triple-sharp] {" "}triple dièse
        [triple-flat] {" "}triple bémol
    } { $mode ->
       *[major] majeur
        [minor] mineur
        [dorian] dorien
        [phrygian] phrygien
        [lydian] lydien
        [mixolydian] mixolydien
        [locrian] locrien
        [none] {""}
    }
score-reading-key-accidentals =
    { $kind ->
        [sharps] { $count ->
            [one] { $count } dièse
           *[other] { $count } dièses
        }
        [flats] { $count ->
            [one] { $count } bémol
           *[other] { $count } bémols
        }
       *[none] aucune altération
    }
score-reading-key-none = aucune armure
score-reading-key-follow = armure de la partition
score-reading-dynamic =
    nuance { $mark ->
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
            [diminuendo] diminuendo (texte)
           *[crescendo] crescendo (texte)
        }
       *[wedge] { $kind ->
            [diminuendo] soufflet de diminuendo
           *[crescendo] soufflet de crescendo
        }
    }{ $niente ->
        [yes] { $kind ->
            [diminuendo] {" "}al niente
           *[crescendo] {" "}dal niente
        }
       *[no] {""}
    }
score-reading-slur = liaison d’expression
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
       *[bracket] crochet
        [sub-bracket] crochet secondaire
    }
score-reading-group-span =
    { $same ->
        [yes] { $first }
       *[no] de { $first } à { $last }
    }
score-reading-from =
    { $what ->
        [beat] du { $place }
       *[bar] de la { $place }
    }
score-reading-to =
    { $what ->
        [beat] au { $place }
       *[bar] à la { $place }
    }
