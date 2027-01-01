// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 1 — Introduzione (Italian). English counterpart: docs/guide/en/chapters/01-introduction.typ

#import "/docs/guide/template.typ": music, note, screenshot, smufl, tip

= Introduzione

Orchestra è un unico programma per _scrivere_, _produrre_ e _sonorizzare_ la musica per le
immagini. Unisce un editor di notazione musicale, una workstation audio digitale (DAW) e un
semplice editor video e, a differenza di un insieme di strumenti separati, mantiene *un solo*
progetto: la partitura che scrivi e le tracce che produci sono la stessa musica.

== Un progetto, più viste

Quando scrivi una #music(smufl.text-quarter-note) semiminima su un rigo, la stessa identica nota
compare nella vista DAW, dove puoi suonarla, spostarla leggermente per darle un andamento più
umano o cambiarne l'intensità d'attacco. Niente viene copiato e niente va sincronizzato: la vista
di notazione e la vista DAW sono due modi di guardare le stesse note.

- La *vista di notazione* mostra la musica come è scritta: righi, battute, articolazioni,
  dinamiche, ritornelli.
- La *vista DAW* mostra la musica come viene suonata: i ritornelli sono srotolati, quindi un
  passaggio suonato due volte compare due volte sulla linea temporale, e ogni ripetizione resta
  collegata alla battuta da cui proviene.
- Il *video* è semplicemente un altro tipo di traccia sulla stessa linea temporale, così musica e
  immagini non possono mai andare fuori sincrono.

In questa anteprima c'è la vista di notazione, in cui si legge e si scrive la partitura. La vista DAW,
l'ascolto e il video arrivano con le prossime fasi dello sviluppo.

== La finestra principale

Quando Orchestra si avvia, la sua finestra ha i menu in alto e, sotto, l'area in cui si vede la
partitura. Un progetto nuovo non ha ancora strumenti, quindi la sua partitura è una sola pagina
bianca, con una breve nota al centro che dice come aggiungerne uno (vedi *Strumenti* nel capitolo _Scrivere la musica_).

#screenshot(
  "/dist/screenshots/main-window.png",
  [La finestra principale: i menu in alto, sotto l'area della partitura.],
  width: 85%,
)

== La barra dei menu

Su Linux e Windows i menu sono in cima alla finestra: File, Modifica, Vista, Aggiungi, Formato e
Aiuto. Su macOS
sono nella barra dei menu in cima allo schermo, come in ogni programma per Mac. Lì il primo menu si
chiama Orchestra e ha ciò che ha ogni programma per Mac: *Informazioni su Orchestra*,
*Impostazioni…* (⌘,, le Preferenze), i
*Servizi* del sistema, *Nascondi Orchestra* (⌘H), *Nascondi altre* (⌥⌘H), *Mostra tutte* ed *Esci
da Orchestra* (⌘Q). Un menu *Finestra*, prima di Aiuto, ha *Contrai* (⌘M), *Ridimensiona* e
*Porta tutto in primo piano*, e macOS vi aggiunge l'elenco delle finestre di Orchestra. Poiché ⌘H,
⌥⌘H e ⌘M appartengono a questi comandi del sistema, su un Mac Orchestra non li assegna mai a un suo
comando.

Su GNOME il sistema non disegna la barra del titolo intorno alla finestra di un programma, quindi
Orchestra disegna la sua, con dentro i menu per lasciare più spazio alla partitura. Trascina la
parte vuota per spostare la finestra, fai doppio clic per ingrandirla o ripristinarla, e un clic
destro per il menu della finestra del sistema. I pulsanti a destra chiudono, ingrandiscono e
riducono a icona la finestra: quali compaiono, e da che lato, segue la scelta fatta nelle
impostazioni di GNOME (solo Chiudi, normalmente). Trascina i bordi o gli angoli della finestra per
ridimensionarla. Su ogni altro desktop la finestra tiene la barra del titolo del sistema, con i
menu sotto.

#screenshot(
  "/dist/screenshots/title-bar.png",
  [La barra del titolo che Orchestra disegna su GNOME: i menu, il nome del programma, i pulsanti
  della finestra.],
)

- *Con il mouse*, fai clic sul nome di un menu per aprirlo e poi su un comando. Puoi anche tenere
  premuto il tasto, spostarti su un comando e rilasciarlo lì. Mentre un menu è aperto, passando con
  il puntatore sul nome di un altro menu si apre quello; un nuovo clic sul nome del menu aperto lo
  chiude.
- *Con la tastiera*, premi *F10*, oppure premi e rilascia *Alt* da solo: il nome del primo menu si
  evidenzia. Spostati con le frecce a sinistra e a destra, apri il menu con la freccia in giù o con
  Invio, e scegli un comando con le frecce in su e in giù e con Invio. In un menu aperto le frecce a
  sinistra e a destra passano al menu vicino. Esc torna indietro di un passo; premilo ancora per
  lasciare i menu.
- *Più in fretta*: tieni premuto *Alt* e la lettera sottolineata del nome di un menu per aprirlo
  (Alt+M apre Modifica), poi premi la lettera sottolineata di un comando per eseguirlo. Le lettere
  sono sottolineate mentre tieni premuto Alt o usi i menu dalla tastiera. Sono scelte per ogni
  lingua, così in inglese Alt+E apre _Edit_.

#tip("Suggerimento")[
  I comandi che non sono ancora disponibili, o che in quel momento non possono fare nulla, sono in
  grigio. Le loro scorciatoie sono comunque scritte accanto, così i menu sono anche un elenco delle
  scorciatoie.
]

#screenshot(
  "/dist/screenshots/menu-bar.png",
  [Il menu File aperto dalla tastiera, con le lettere sottolineate.],
  width: 85%,
)

== Menu contestuali

Fai clic con il tasto destro del mouse su una casella di testo (per esempio la casella di ricerca
della sezione *Tastiera* delle Preferenze, o il valore di un colore nell'editor dei temi) per aprire
il suo *menu contestuale*: Annulla e Ripristina, Taglia, Copia e Incolla, Seleziona tutto. Puoi aprirlo anche dalla
tastiera, con il tasto Menu oppure con Maiusc+F10: allora si apre al cursore del testo, con il primo
comando disponibile già evidenziato.

- Ogni comando mostra a destra la sua scorciatoia da tastiera, scritta come la scrive il tuo
  sistema (Ctrl+C su Linux e Windows, ⌘C su macOS): così il menu ti insegna anche le scorciatoie.
- I comandi che in quel momento non possono fare nulla sono in grigio: Copia, per esempio, finché
  non hai selezionato del testo.
- Spostati con i tasti freccia, Home e Fine; premi Invio o Spazio per eseguire il comando
  evidenziato; premi Esc per chiudere il menu.
- Con il mouse puoi premere il tasto destro, spostarti su un comando e rilasciare lì il tasto: il
  comando parte subito.
- Un comando con una freccia sulla destra apre un sottomenu: fermati un attimo con il puntatore,
  fai clic, oppure premi la freccia a destra; la freccia a sinistra richiude il sottomenu.

#note("Nota")[
  I comandi del menu agiscono sulla casella di testo in cui stavi lavorando: la casella tiene la
  tastiera mentre il menu è aperto, così Copia copia proprio il testo che avevi selezionato.
]

#screenshot(
  "/dist/screenshots/context-menu.png",
  [Il menu contestuale della casella di ricerca delle scorciatoie, con la scorciatoia di ogni comando
    a destra.],
  width: 85%,
)

== Finestre di dialogo

Quando Orchestra deve chiederti qualcosa, o dirti che qualcosa non è andato a buon fine, apre una
*finestra di dialogo* al centro della finestra, con una cornice spessa nel colore d'accento. Finché
è aperta, il resto della finestra aspetta: i menu e le scorciatoie non rispondono, e un clic fuori
dalla finestra di dialogo non fa nulla. Quando si chiude, la tastiera torna dov'era.

- I pulsanti stanno in basso a destra, nell'ordine del tuo sistema: su Windows e su KDE Plasma il
  pulsante che conferma viene per primo (*Salva, Non salvare, Annulla*), su macOS, su GNOME e sugli
  altri desktop Linux per ultimo (*Non salvare, Annulla, Salva*).
- Il pulsante evidenziato nel colore d'accento è quello che risponde a *Invio*. *Esc* preme il
  pulsante che annulla o chiude. Un comando che butta via qualcosa, come *Non salvare*, non è mai
  quello di Invio.
- *Tab* e *Maiusc+Tab* si spostano tra i pulsanti senza uscire dalla finestra di dialogo; *Spazio*
  preme quello che ha il fuoco.

Per vederne una, apri *Aiuto → Informazioni su Orchestra* (su macOS la
prima voce del menu Orchestra). Mostra il logo, la versione del programma, la licenza (Orchestra è
software libero, distribuito con la licenza GNU GPL versione 3 o successive; il logo non ne fa
parte), l'indirizzo dove trovare il codice sorgente e i caratteri inclusi nel programma con la loro
licenza. Premi *Chiudi*, Invio o Esc per tornare al lavoro.

#screenshot(
  "/dist/screenshots/about-dialog.png",
  [La finestra Informazioni su Orchestra: il logo, la versione, le licenze, il codice sorgente.],
  width: 70%,
)

== Scorciatoie da tastiera

I comandi di Orchestra hanno scorciatoie da tastiera che seguono le convenzioni del tuo sistema:
su Linux e Windows usano Ctrl, su macOS ⌘. Queste funzionano già:

- *F11* (⌃⌘F su macOS) attiva e disattiva lo schermo intero.
- *Ctrl+Q* (⌘Q su macOS) chiude Orchestra; su Windows chiudi la finestra con Alt+F4, come
  sempre.
- *Ctrl+=* o *Ctrl++* ingrandiscono la partitura, *Ctrl+-* la riducono, *Ctrl+0* la mostrano alle
  dimensioni effettive (⌘ su macOS).
- In una casella di testo, *Ctrl+Z* annulla quello che hai scritto, *Ctrl+Maiusc+Z* (e Ctrl+Y su
  Windows) lo ripristina, e *Ctrl+X*, *Ctrl+C*, *Ctrl+V* e *Ctrl+A* tagliano, copiano, incollano e
  selezionano tutto. Mentre scrivi in una casella, Annulla annulla solo ciò che hai scritto lì,
  mai una modifica al progetto.
- Nella partitura, *Ctrl+Z* e *Ctrl+Maiusc+Z* annullano e ripristinano le modifiche al progetto,
  come le note che scrivi (vedi il capitolo _Scrivere la musica_).

Le scorciatoie seguono le lettere stampate sui tasti, qualunque sia il layout della tua tastiera.
Con un layout che non scrive lettere latine, come il russo o il greco, usano il tasto nella
posizione della lettera US, quindi Ctrl+Z resta il tasto dove si trova la Z su una tastiera US. I
tasti dei numeri funzionano per posizione su ogni layout, così su una tastiera francese non serve
Maiusc per usarli.

#note("Nota")[
  Puoi cambiare ogni scorciatoia nelle Preferenze (vedi *Tastiera*). Alcuni tasti restano uguali su
  ogni sistema: Tab, le frecce, Invio, Esc e Spazio servono a muoversi nella finestra, e F10 apre
  i menu.
]

== Usare Orchestra con la tastiera e un lettore di schermo

Tutto quello che Orchestra sa fare oggi si può fare senza mouse:

- *Tab* e *Maiusc+Tab* passano da un controllo al successivo; il controllo che ha il fuoco della
  tastiera ha un anello colorato intorno.
- *Spazio* o *Invio* premono un pulsante o spuntano una casella; le frecce cambiano un cursore, si
  muovono in un elenco o scelgono un'opzione in un gruppo.
- *F10* (o Alt da solo su Linux e Windows) porta la tastiera sulla barra dei menu; le lettere
  sottolineate aprono un menu o scelgono un comando.
- In una finestra di dialogo *Invio* sceglie il pulsante evidenziato ed *Esc* annulla.

Orchestra dice ai lettori di schermo che cosa c'è sullo schermo: ogni controllo ha un nome, un
ruolo e uno stato (acceso o spento, il suo valore, disattivato), e una finestra di dialogo viene
annunciata quando si apre. Su Linux è stato verificato con Orca. Su Windows (Assistente vocale,
NVDA) e su macOS (VoiceOver) le stesse informazioni passano dall'interfaccia di accessibilità del
sistema, ma non sono ancora state verificate a mano. Ciò che viene detto della selezione
(*Ascoltare la selezione*, nel capitolo _Leggere e selezionare_) non è ancora stato verificato a mano con nessun lettore di
schermo.

== Regolare i valori

Ogni cursore e ogni manopola di Orchestra funziona allo stesso modo, ovunque si trovi:

- *Trascinalo*, oppure fai clic dove vuoi il valore.
- *Gira la rotella del mouse* con il puntatore sopra: non serve fare clic prima. Ogni scatto
  sposta il valore di poco; sul touchpad, scorri in su o in giù.
- *Tieni premuto Ctrl* (⌘ su macOS) mentre trascini, giri la rotella o premi le frecce per una
  regolazione più fine: il trascinamento va dieci volte più piano, uno scatto o una freccia
  spostano del passo più piccolo.
- *Fai doppio clic* per tornare al valore predefinito.
- Con la tastiera, quando è selezionato: le frecce, Pagina su e Pagina giù, Inizio e Fine.

#tip("Suggerimento")[
  Tieni premuto Maiusc mentre giri la rotella per far scorrere il pannello invece di cambiare il
  controllo sotto il puntatore.
]

== Stato di questa guida

Questa edizione di anteprima descrive ciò che Orchestra sa fare oggi: scrivere una partitura con la tastiera e
i menu, leggerla sulle sue pagine, salvarla e recuperarla dopo un crash, e adattare il programma a te con le
Preferenze. Ogni immagine di questa guida è fatta da Orchestra stesso, così mostra sempre il programma com'è.

Alcune cose non si possono ancora fare:

- *ascoltare* la musica: arriverà con la vista DAW, e con il video più avanti;
- *scrivere* articolazioni, abbellimenti, cambi di chiave, indicazioni di tempo, ritornelli e il titolo.
  Orchestra li disegna quando un progetto li contiene, ma non ha ancora i comandi per aggiungerli;
- *stampare*, o scambiare partiture con altri programmi.

#tip("Suggerimento")[
  Questa guida esiste in due lingue, italiano (GUIDA.pdf) e inglese (GUIDE.pdf), con esattamente
  gli stessi capitoli e le stesse illustrazioni. L'interfaccia stessa è disponibile in inglese
  americano e britannico, italiano, francese, tedesco e spagnolo.
]
