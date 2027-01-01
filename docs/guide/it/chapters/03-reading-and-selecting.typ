// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 3 — Leggere e selezionare (Italian). English counterpart: docs/guide/en/chapters/03-reading-and-selecting.typ

#import "/docs/guide/template.typ": note, screenshot

= Leggere e selezionare

Questo capitolo spiega come si legge la partitura sullo schermo e come si sceglie ciò che vuoi cambiare. Per
scriverci dentro, vedi il capitolo _Scrivere la musica_.

== La partitura

La partitura si vede come verrà stampata: su pagine, una sotto l'altra, ciascuna con i suoi
margini, la musica disposta in sistemi che riempiono la larghezza della pagina. Per ora le pagine
sono A4; la scelta del formato della carta e della grandezza dei righi arriverà più avanti.

- *Scorri* con la rotella del mouse o il touchpad (tieni premuto Maiusc per scorrere di lato), con
  le barre di scorrimento, oppure con la tastiera: fai clic sulla partitura (o raggiungila con
  Tab), poi usa le frecce su e giù, Pagina su e Pagina giù, Inizio e Fine. Le frecce sinistra e
  destra spostano la selezione (vedi *Selezionare*).
- *Ingrandisci e riduci* con *Vista → Zoom avanti* e *Zoom indietro*, oppure *Ctrl+=* (anche
  Ctrl++) e *Ctrl+-* (⌘ su macOS); tieni premuti i tasti per continuare. Tenendo premuto Ctrl (⌘)
  mentre giri la rotella lo zoom avviene intorno al puntatore: la musica sotto di esso resta dov'è.
  Lo zoom va dal 25 % al 400 %.
- *Vista → Dimensioni effettive* (*Ctrl+0*, ⌘0 su macOS) torna al 100 %, dove una pagina è grande
  sullo schermo quanto sulla carta (secondo come il sistema misura lo schermo).

Ogni progetto si apre al 100 %, all'inizio della prima pagina.

#screenshot(
  "/dist/screenshots/score-window.png",
  [Una partitura al 75 %: la prima pagina, con i suoi sistemi per violino, violoncello e
    pianoforte.],
)

Un lettore di schermo annuncia la partitura come un documento chiamato *Partitura*, con il numero
delle sue pagine e ciò che è selezionato, e legge ogni nota o pausa che selezioni (vedi *Ascoltare la
selezione*).

#note("Nota")[
  I piccoli spostamenti di tempo fatti nella vista DAW, quelli che rendono umana un'esecuzione,
  non modificano la partitura. Solo uno spostamento più grande di una tolleranza configurabile
  cambia il punto in cui la nota è scritta. Sei tu a decidere quanto è severa questa tolleranza.
]

== Selezionare

Fai clic su una nota per selezionarla: diventa blu. Un clic seleziona ciò che sta sotto il
puntatore:

- una *testa* seleziona quella nota; un *gambo*, una *pausa*, una *coda* o un segno come il punto
  di staccato seleziona tutto l'accordo o la pausa;
- una *legatura*, una *dinamica*, una *forcella*, una *linea d'ottava* o un *cambio di chiave*
  seleziona quell'oggetto;
- la *parte vuota di una battuta* (o la sua stanghetta) seleziona quella battuta su quel rigo.

Tieni premuto *Ctrl* (⌘ su macOS) e fai clic per aggiungere un oggetto a ciò che è selezionato, o
per toglierlo. Tieni premuto *Maiusc* e fai clic su un'altra battuta per selezionare tutte le
battute dalla prima a quella, su tutti i righi in mezzo: un intervallo, mostrato su uno sfondo
azzurro tenue. Per non selezionare nulla, fai clic sulla carta lontano dalla musica, oppure premi
*Esc*.

#screenshot(
  "/dist/screenshots/score-window-selection.png",
  [Gli accordi di una battuta selezionati con un clic sul primo e Ctrl+clic sugli altri: le note,
    i gambi, le travature e i segni diventano blu.],
)

#screenshot(
  "/dist/screenshots/score-window-range.png",
  [Un intervallo: due battute su tutti i righi, selezionate con un clic su una battuta e un
    Maiusc+clic su un'altra.],
)

I colori della selezione vengono dalla carta della partitura, quindi si leggono bene sia su una
pagina chiara sia su una scura. Un lettore di schermo dice che cosa è selezionato dopo il numero
delle pagine: per esempio _3 pagine, 2 elementi selezionati_, oppure _3 pagine, 4 battute
selezionate su 2 righi_. Selezionare non cambia nulla nel progetto: non si salva e non si annulla.

== Selezionare con la tastiera

Fai clic sulla partitura, o premi Tab finché non la raggiungi: quando ci arrivi con Tab, un anello
dentro la vista mostra che ora i tasti vanno alla partitura (dopo un clic basta il blu della
selezione, e nessun anello viene disegnato). Poi:

- *←* e *→* selezionano la nota o la pausa precedente o seguente dello stesso rigo, attraverso le
  battute. Se nulla è selezionato, partono dalla prima che vedi.
- *Maiusc+←* e *Maiusc+→* aggiungono la nota o la pausa seguente a ciò che è selezionato; tornando
  indietro dall'altra parte le tolgono di nuovo, come quando selezioni un testo.
- *Maiusc+↑* e *Maiusc+↓* trasformano la selezione in un intervallo e lo allungano al rigo sopra o
  sotto.
- *Ctrl+←* e *Ctrl+→* (⌘ su macOS) vanno alla prima nota della battuta precedente o seguente;
  *Ctrl+Maiusc+←* e *Ctrl+Maiusc+→* allungano un intervallo di una battuta.
- *Alt+↑* e *Alt+↓* (⌥ su macOS) salgono e scendono fra le note di un accordo, poi passano al rigo
  sopra o sotto.
- *Ctrl+Inizio* e *Ctrl+Fine* (⌘) vanno alla prima o all'ultima nota del rigo.
- *Esc* non seleziona nulla.

La vista scorre da sola perché ciò che hai selezionato resti in vista. ↑ e ↓ da sole fanno
scorrere la partitura, a meno che siano selezionate delle note: allora le spostano (vedi *Accordi e
altezza* nel capitolo _Scrivere la musica_). Le scorciatoie con Ctrl o Alt sono comandi: puoi cambiarle in *Preferenze →
Tastiera*, dove sono elencate con le altre; le frecce semplici e Maiusc+frecce non si possono
cambiare.

== Ascoltare la selezione

Con un lettore di schermo attivo, Orchestra dice che cosa hai appena selezionato ogni volta che la
selezione cambia, con un clic o con i tasti qui sopra, senza spostarti: aspetta che il lettore di
schermo finisca quello che sta dicendo. Di una nota senti il nome, il valore, ciò che la riguarda,
poi dove si trova:

- _Fa diesis 4, croma col punto, legata, voce 1, battuta 1, movimento 2, Pianoforte, rigo 1_
- _accordo di 3 note, Do4, Mi4, Sol4, semiminima, battuta 5, movimento 1, Violino I_
- _pausa di semiminima, battuta 2, movimento 3 e 1/2, Flauto_

L'altezza è quella scritta sulla pagina: un clarinetto in Si♭ viene letto nella sua tonalità, come
lo vedi, a meno che la partitura non sia mostrata in suoni reali. L'ottava si conta dal Do
centrale, che è Do4. La voce viene detta solo su un rigo con più di una voce; il movimento conta i
movimenti dell'indicazione di tempo (due in 6/8), con la parte di movimento quando la nota inizia
tra due. Scorrendo le note di un accordo con Alt+↑ e Alt+↓ si aggiunge il posto della nota
nell'accordo (_nota 2 di 3_). Con più cose selezionate senti quante sono, poi l'ultima che hai
aggiunto; con un intervallo, le sue battute e i suoi righi (_4 battute selezionate su 2 righi,
dalla battuta 3 alla battuta 6, da Violino I a Viola_). Premere Tab per tornare nella partitura
ripete la selezione. Le parole sono quelle della lingua che hai scelto per Orchestra: in inglese
britannico _crotchet_ e _bar_, in tedesco _Fis_ e _Takt_.

Le altre cose che si possono cliccare nella partitura si leggono allo stesso modo: che cosa sono,
dove si trovano e a che cosa appartengono.

- _chiave di contralto, battuta 2, movimento 3, Pianoforte, rigo 2_
- _armatura di chiave, Re maggiore, 2 diesis, battuta 17, movimento 1_
- _dinamica mezzo forte, battuta 4, movimento 1, Flauto_: le dinamiche si dicono a parole, non a
  lettere.
- _forcella crescendo, dalla battuta 4, movimento 1, alla battuta 6, movimento 3, Flauto_; una
  legatura di portamento o una linea d'ottava allo stesso modo, da dove inizia a dove finisce.
- _parentesi quadra, da Violino I a Violoncello_ per la parentesi di un gruppo di strumenti.
- _doppia stanghetta, fine della battuta 8_ per una stanghetta.

Un cambio di armatura di tutta la partitura si legge in suoni reali, come è memorizzato. Le
indicazioni di tempo, le volte, i segni di ripetizione e i salti non si possono ancora cliccare;
quando si potrà, verranno letti anche loro.

== Aspetto chiaro e scuro

Orchestra ha un aspetto chiaro e uno scuro. In modo predefinito segue l'impostazione del tuo
sistema operativo e cambia insieme a lei; puoi anche scegliere tu chiaro o scuro, uno dei dieci temi
di colori o farne uno tuo (vedi *Aspetto* nel capitolo sulle Preferenze).

La partitura ha una carta tutta sua. In modo predefinito è chiara, qualunque sia l'aspetto:
nell'aspetto scuro la musica sta su una pagina chiara dentro la finestra scura, come nelle immagini
di questo capitolo. Se preferisci una pagina scura, con l'aspetto scuro o con quello chiaro, oppure una
pagina che cambia insieme all'aspetto, sceglila in *Carta della partitura* (vedi *Aspetto* nel
capitolo sulle Preferenze).

#screenshot(
  "/dist/screenshots/score-window-dark-paper.png",
  [La stessa partitura sulla carta scura.],
)
