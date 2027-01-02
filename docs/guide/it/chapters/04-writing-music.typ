// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 4 — Scrivere la musica (Italian). English counterpart: docs/guide/en/chapters/04-writing-music.typ

#import "/docs/guide/template.typ": screenshot

= Scrivere la musica

Questo capitolo spiega come si scrive tutto quello che Orchestra sa scrivere oggi: gli strumenti, le note, i
segni, le battute. Se è la prima volta, comincia da _Il tuo primo brano_.

== Strumenti

Una partitura nuova è vuota: per prima cosa scegli chi la suona. Premi il pulsante *Strumenti…* al
centro della pagina, oppure il tasto *I*, oppure scegli *Aggiungi → Strumenti…*.

#screenshot(
  "/dist/screenshots/empty-score.png",
  [Un progetto nuovo: la pagina resta bianca finché la partitura non ha uno strumento.],
)

La finestra ha due elenchi. A sinistra ci sono gli strumenti che puoi aggiungere, divisi per famiglia;
accanto a uno strumento traspositore vedi la sua tonalità, per esempio _in Si bemolle_. A destra ci sono gli
strumenti della tua partitura, nell'ordine che avranno sulla pagina.

- Per aggiungerne uno, selezionalo a sinistra e premi *Aggiungi*, oppure fai doppio clic, oppure premi
  la barra spaziatrice. Fallo due volte per due violini: diventano _Violino 1_ e _Violino 2_.
- Per toglierne uno, selezionalo a destra e premi *Rimuovi*, oppure il tasto *Canc*.
- Per cambiare i nomi di uno, selezionalo a destra e premi *Nomi…*, oppure fai doppio clic, oppure premi la
  barra spaziatrice: vedi _I nomi_ più avanti.
- *OK* (o *Invio*) cambia la partitura; *Annulla* (o *Esc*) la lascia com'era.

#screenshot(
  "/dist/screenshots/instruments-dialog.png",
  [La finestra Strumenti dopo aver aggiunto un pianoforte e due violini.],
)

Ogni strumento nuovo va al suo posto abituale: i legni in alto, poi gli ottoni, le tastiere e le corde
pizzicate, le voci, e gli archi in basso. Riceve le sue chiavi e una pausa in ogni battuta, pronto per
scriverci. Se non c'era niente di selezionato, viene selezionata la sua prima battuta: premi *N* e
scrivi.

Togliere uno strumento toglie anche la sua musica. Orchestra non chiede conferma, perché *Modifica →
Annulla* riporta tutto, e un solo *Annulla* disfa tutto quello che hai fatto nella finestra. Non puoi
ancora spostare uno strumento in su o in giù a mano.

=== I nomi

Quando gli strumenti sono almeno due, il loro nome sta a sinistra del primo sistema, e la musica si
sposta a destra per fargli posto. Un pianoforte ha un nome solo, a metà fra i suoi due righi; un nome
molto lungo continua su più righe. Prima degli altri sistemi c'è l'abbreviazione, se lo strumento ne ha
una: vedi _Vln._, _Vc._ e _Pno._ nella partitura d'esempio (in inglese) all'inizio del capitolo _Leggere e selezionare_. Uno
strumento da solo non mostra il nome.

Uno strumento nuovo riceve tutti e due i nomi da Orchestra, nella lingua che ha in quel momento: per
esempio _Violino 1_ e _Vl. 1_. Uno strumento già in partitura tiene i suoi: un secondo violino accanto a
_Violino_ si chiama _Violino 2_.

Per cambiarli, fai *doppio clic sul nome* nella partitura, oppure usa *Nomi…* nella finestra Strumenti.
Scrivi quello che vuoi, poi premi *OK* o *Invio*:

- il *nome* non può essere vuoto: se lo è, la finestra resta aperta e te ne chiede uno;
- l'*abbreviazione* può essere vuota, e allora davanti agli altri sistemi non c'è niente;
- *Suggerisci* scrive l'abbreviazione abituale di quello strumento, con il numero con cui finisce il suo
  nome. È comodo per i progetti fatti prima che Orchestra avesse le abbreviazioni.

#screenshot(
  "/dist/screenshots/names-dialog.png",
  [I nomi del secondo di due violini, aperti dalla finestra Strumenti.],
)

Dalla partitura, il cambio è un solo passo per *Annulla*. Dalla finestra Strumenti diventa effettivo,
insieme a tutto il resto, quando premi *OK* in quella finestra. Orchestra non mette mai un numero a un nome
che hai scritto tu.

== Scrivere le note

Orchestra scrive le note dalla tastiera, una dopo l'altra, come fa la maggior parte dei programmi di
notazione. Fai clic sulla nota o sulla battuta da cui vuoi cominciare (o su niente, per cominciare
dalla prima battuta che vedi), poi premi *N*: sei nell'_inserimento note_. Compare una linea blu
attraverso il rigo, subito prima della nota o della pausa che la prossima nota sostituirà, e sopra
di essa la durata corrente, disegnata in piccolo. Poi:

- da *1* a *9* scegli la durata: *4* una croma, *5* una semiminima, *6* una minima, *7* una
  semibreve; *3*, *2*, *1* quelle più brevi (semicroma, biscroma, semibiscroma) e *8*, *9* quelle
  più lunghe (breve, lunga). Si comincia con la semiminima.
- *.* (il punto) aggiunge il punto di valore alla durata, o lo toglie; anche scegliere un'altra
  durata lo toglie.
- da *A* a *G* scrivi quella nota (A = La, B = Si, C = Do, D = Re, E = Mi, F = Fa, G = Sol).
  Orchestra sceglie l'ottava più vicina alla nota precedente (su un rigo nuovo, la più vicina al
  centro del rigo) e i diesis o i bemolle dell'armatura di chiave. Su uno strumento traspositore
  scrivi le note come sono scritte sul suo rigo.
- *0* scrive una pausa.
- *←* e *→* spostano la linea blu da una nota o pausa alla successiva, senza scrivere niente.
- *Esc*, o di nuovo *N*, chiude l'inserimento note. Quello che hai selezionato resta selezionato;
  premi ancora Esc per non selezionare niente.

Ogni nota sostituisce quello che c'era, e il resto della battuta si riempie di pause raggruppate
secondo i movimenti del tempo, come le scriverebbe un copista: in 4/4 una semiminima sul primo
movimento è seguita da una pausa di semiminima e da una pausa di minima. Una nota più lunga di
quello che resta della battuta prosegue nella battuta seguente, legata; alla fine della partitura
si aggiungono battute nuove. La nota che hai appena scritto è selezionata, così un lettore di
schermo la legge, e la linea si sposta dopo di essa.

#screenshot(
  "/dist/screenshots/score-window-note-input.png",
  [L'inserimento note: tre crome scritte con 4, D, E, F. L'ultima è selezionata, e la linea blu sta
    dove andrà la prossima nota, con sopra una croma.],
)

*Ctrl+Z* (⌘Z su macOS) annulla l'ultima nota, una alla volta, e *Ctrl+Maiusc+Z* (e Ctrl+Y su
Windows) la riscrive; *Modifica → Annulla* e *Modifica → Ripristina* fanno lo stesso. Le lettere e
lo 0 non fanno niente fuori dall'inserimento note, così un tasto premuto per sbaglio non scrive mai
una nota. Con un lettore di schermo attivo senti _Inserimento note, semiminima_ quando comincia,
la durata ogni volta che la cambi, ogni nota che scrivi e _Inserimento note disattivato_ alla fine.
Ogni tasto si può cambiare in *Preferenze → Tastiera*, dove questi comandi sono elencati con gli
altri.

== Accordi e altezza

Per fare un accordo scrivi la nota più grave, poi aggiungi le altre sopra di essa mentre sei ancora
nell'inserimento note:

- *Maiusc+A* … *Maiusc+G* aggiungono quella nota sopra l'accordo appena scritto, la più vicina sopra
  la sua nota più acuta: dopo un Do, Maiusc+E aggiunge il Mi sopra di esso.
- *Alt+2* … *Alt+9* (da ⌥2 a ⌥9 su macOS) aggiungono un intervallo sopra la nota più acuta
  dell'accordo: *Alt+3* una terza, *Alt+5* una quinta, *Alt+8* un'ottava, fino ad *Alt+9*, una nona.
  L'intervallo segue l'armatura di chiave: in Do maggiore una terza sopra il Mi è il Sol.

La nota che aggiungi è selezionata, così la prossima va sopra di essa, e la linea blu resta dov'era:
la lettera seguente scrive un accordo nuovo dopo questo.

#screenshot(
  "/dist/screenshots/score-window-chord.png",
  [Un accordo costruito con 5, C, Maiusc+E e Alt+3: Do, Mi e il Sol sopra di loro. Il Sol, aggiunto
    per ultimo, è selezionato.],
)

*↑* e *↓* spostano le note selezionate di un semitono su o giù, e *Ctrl+↑* e *Ctrl+↓* (⌘↑ e ⌘↓ su
macOS) di un'ottava. Funzionano dentro e fuori dall'inserimento note, su una nota, un accordo intero
o le battute selezionate (tutte le note che contengono). Salendo Orchestra scrive diesis, scendendo
bemolle, a meno che l'armatura di chiave non abbia già la nota. Senza niente selezionato, o con solo
pause, *↑* e *↓* fanno scorrere la partitura come prima. Con un lettore di schermo senti ogni volta
la nuova altezza.

== Modificare ciò che hai scritto

Ciò che hai scritto si può cambiare dopo, dentro o fuori dall'inserimento note:

- *Canc* (su macOS anche Backspace), oppure *Modifica → Elimina*, trasforma le note e gli accordi
  selezionati in pause della stessa durata. Una sola nota selezionata in un accordo esce
  dall'accordo e le altre note restano. Con un intervallo di battute selezionato le svuota: le note
  e le pause spariscono, insieme alle dinamiche e alle forcelle che stanno tutte lì dentro, e
  resta una pausa di battuta intera. Le battute non vengono tolte, e restano anche chiavi,
  armature, tempi, linee di ottava e ritornelli.
  Toglie anche una legatura di portamento, una dinamica, una forcella, una linea di ottava o un
  cambio di chiave o di armatura su cui hai fatto clic; la chiave e l'armatura all'inizio della
  partitura restano.
- *1* … *9* e *.* funzionano anche fuori dall'inserimento note quando sono selezionate note o pause:
  danno loro quella durata, o aggiungono o tolgono il punto. Una nota più corta lascia delle pause
  dopo di sé; una più lunga scrive sopra quello che segue, oltre la stanghetta con una legatura se
  serve.
- *Attiva/disattiva doppio punto* aggiunge due punti o li toglie. All'inizio non ha un tasto:
  assegnagliene uno in *Preferenze → Tastiera* se lo usi spesso.
- *+* lega le note. Nell'inserimento note riscrive l'accordo appena scritto, con la durata
  corrente, legato a esso. Fuori, lega le note selezionate alle stesse note subito dopo; premuto di
  nuovo, toglie la legatura.

#screenshot(
  "/dist/screenshots/score-window-tie.png",
  [Una legatura di valore scritta nell'inserimento note: Sol con 5 e G, poi + scrive un secondo Sol
    legato al primo.],
)

Dopo *Ctrl+Z* o *Ctrl+Maiusc+Z* è selezionato ciò che è tornato o è andato di nuovo, e
nell'inserimento note l'annullamento riporta la linea blu dove cominciavano le note annullate, così
puoi riscriverle. Il segno delle modifiche non salvate nel titolo sparisce quando annulli fino allo
stato che avevi salvato l'ultima volta. Quando qualcosa non si può fare (scrivere sopra una parte di un
gruppo irregolare, o una legatura senza una nota della stessa altezza dopo), non cambia niente e un
messaggio dice perché (vedi _Quando un comando non si può eseguire_).

Dentro un gruppo irregolare, come una terzina, scrivi come in qualunque altro punto: porta la linea
blu su una delle sue note o pause e digita. La nota si scrive nel tempo del gruppo, così una croma in
una terzina di crome occupa uno dei suoi tre posti, e quello che resta si riempie di pause del gruppo.
Una nota che finirebbe dopo il gruppo non viene scritta («Non entra nel gruppo irregolare»). Una nota
lunga scritta da prima di un gruppo lo sostituisce tutto quando lo copre per intero; se ne coprirebbe
solo una parte, non cambia niente («Taglierebbe un gruppo irregolare»).

== Copiare e incollare

Puoi scrivere un passaggio una volta sola e riusarlo altrove. Seleziona la musica e premi *Ctrl+C* (⌘C su macOS),
oppure *Modifica → Copia*; seleziona la nota, la pausa o la battuta dove deve andare e premi *Ctrl+V* (⌘V), oppure
*Modifica → Incolla*. *Ctrl+X* (⌘X), oppure *Modifica → Taglia*, copia la musica e poi la toglie, come fa *Canc*.

#screenshot(
  "/dist/screenshots/score-window-paste.png",
  [Due note incollate: dopo un clic sulla prima nota della seconda battuta, Maiusc+→ e Ctrl+C, poi Ctrl+→
    fino alla terza battuta e Ctrl+V. Le note incollate sono selezionate; il _f_ è venuto con loro.],
)

*Che cosa si può copiare.* Note e pause di fila in una sola voce, oppure battute intere, su uno o più righi. Le
note portano con sé articolazioni, legature e note di abbellimento; di un accordo puoi copiare anche solo alcune
note. Le battute portano tutto ciò che contengono, con tutte le voci. Dinamiche, forcelle e linee di ottava vengono
insieme quando stanno tutte dentro ciò che hai copiato. Chiavi, armature, indicazioni metriche e tempi no: la
musica incollata prende quelli del posto dove va, e le note conservano il loro suono. Un gruppo irregolare e una
ripetizione di battuta vanno selezionati per intero.

*Dove va.* La musica incollata comincia all'inizio di ciò che è selezionato e *scrive sopra* quello che c'è, per
tutta la sua durata: niente viene spinto avanti. Nell'inserimento note comincia dalla linea blu, nella voce in cui
stai scrivendo, e poi la linea blu si sposta alla fine della musica incollata. Le battute copiate cominciano sempre
all'inizio di una battuta, sul rigo più alto della selezione, e sostituiscono tutte le voci dei righi che coprono.
Se la musica supera l'ultima battuta, Orchestra aggiunge le battute che servono; se lì le battute hanno un'altra
durata, le note che attraversano una stanghetta vengono divise e legate. Non si può incollare dentro un gruppo
irregolare, né incollare battute intere sopra una battuta libera.

*I segni che ci sono già.* Una dinamica, una forcella o una linea di ottava che si trova dove ne va incollata
un'altra viene sostituita, a meno che continui oltre la musica incollata: allora resta, quella copiata non viene
incollata e un messaggio in fondo alla partitura lo dice.

*Tagliare* lascia le stesse cose di *Canc*: quando tagli delle note, le dinamiche e le forcelle sotto di loro restano
nella partitura, anche se vengono copiate. Quando tagli battute intere, quelle che stanno tutte lì dentro vanno
via con la musica.

Per ripetere ciò che hai appena scritto, selezionalo e premi *R*, oppure *Modifica → Ripeti la selezione*: subito dopo
ne viene scritta una copia, che resta selezionata, così premendo di nuovo *R* ne aggiungi un'altra. Ciò che avevi
copiato con *Ctrl+C* non viene toccato.

Ciò che hai copiato sta negli appunti del sistema finché non copi qualcos'altro: puoi incollarlo in un altro
progetto e in un'altra finestra di Orchestra. Le due finestre devono essere della stessa versione di Orchestra,
altrimenti un messaggio dice che la musica è stata copiata con un'altra. Qualunque altra cosa negli appunti, come
delle parole copiate da una pagina web, non viene incollata nella partitura, e la musica non viene incollata nelle
caselle di testo. Negli altri programmi la musica appare come una riga di codice. Su Linux ciò che hai copiato può
andare perso quando chiudi Orchestra, a meno che il tuo desktop conservi la cronologia degli appunti. Ognuno di questi comandi si annulla con
un solo *Ctrl+Z*. Con un lettore di schermo senti che cosa è stato copiato o incollato: "2 battute copiate", "4
note e pause incollate".

== Scrivere a più voci

Un rigo può contenere fino a quattro linee indipendenti, le *voci*: una melodia con i gambi in su e
un accompagnamento con i gambi in giù sotto di essa, sullo stesso rigo. Nell'inserimento note,
*Ctrl+Alt+1* … *Ctrl+Alt+4* (⌘⌥1 … ⌘⌥4 su macOS) scelgono la voce in cui scrivi; un lettore di
schermo dice «Voce 2». La linea blu resta dov'è nella musica, così puoi tornare su una battuta
appena scritta e aggiungerle una seconda linea.

Se il rigo non ha ancora quella voce, la prima nota che scrivi la crea: i movimenti prima della nota
e il resto della battuta si riempiono di pause della nuova voce, e i suoi gambi vanno in giù mentre
quelli della prima voce vanno in su. Un piccolo numero dopo la durata sulla linea blu ti dice in
quale voce stai scrivendo; per la prima voce non c'è. Un solo *Ctrl+Z* toglie insieme la nota e la
voce. *Ctrl+Alt+1* ti riporta alla prima voce nello stesso punto.

#screenshot(
  "/dist/screenshots/score-window-voices.png",
  [Una seconda voce: dopo un clic sul primo accordo, 6 (minime), Ctrl+Alt+2, poi B e G (Si e Sol).
    Le due nuove note hanno i gambi in giù, sotto le crome della prima voce; il piccolo 2 sulla
    linea blu dice che anche la nota successiva va nella voce 2.],
)

*Canc* su una pausa della voce 2, 3 o 4 la toglie e lascia lo spazio vuoto, così una seconda voce
può fermarsi prima della fine della battuta. Una pausa della prima voce resta: tiene la battuta
completa.

== Spostare le note in un'altra voce

Le note già scritte si possono spostare. Fuori dall'inserimento note selezionale e premi
*Ctrl+Alt+1* … *Ctrl+Alt+4* (⌘⌥1 … ⌘⌥4 su macOS): vanno in quella voce, nello stesso punto e sullo
stesso rigo, e un lettore di schermo dice «Spostato nella voce 2». Articolazioni, legature e
abbellimenti le seguono; al loro posto resta una pausa. Puoi spostare una sola nota di un accordo,
o tutte le note di un intervallo di battute. Le note unite da una legatura di valore si spostano
insieme.

Le note prendono il posto delle pause dell'altra voce, e si uniscono a un accordo che comincia nello
stesso punto con la stessa durata. Se lì c'è altra musica restano dove sono («In quella voce c'è già
un'altra nota»); quando alcune ci stanno e altre no, le prime si spostano e il lettore di schermo dice
quante non avevano spazio. Un gruppo irregolare si sposta solo se è selezionato per intero. Tutto si
annulla con un solo *Ctrl+Z*.

#screenshot(
  "/dist/screenshots/score-window-moved.png",
  [Un accordo spostato nella voce 2: dopo un clic sul primo accordo della seconda battuta,
    Ctrl+Alt+2. Nella prima voce resta una pausa al suo posto.],
)

== Invertire i gambi

Orchestra sceglie da sé la direzione di ogni gambo: secondo la posizione delle note sul rigo,
secondo la voce quando un rigo ne ha due, secondo l'intero gruppo quando le note sono unite da una
travatura. Quando lo vuoi dall'altra parte, seleziona le note o gli accordi e premi *X*
(*Formato → Inverti direzione*): ogni accordo selezionato prende la direzione opposta a
quella che aveva, e la mantiene. Nell'inserimento note *X* inverte l'accordo appena scritto. Un
lettore di schermo dice «Gambo in su», «Gambi in giù», oppure «Gambi invertiti» quando alcuni sono
andati in su e altri in giù.

In un gruppo di note unite da una travatura il primo accordo di cui hai scelto la direzione decide
per tutto il gruppo, travatura compresa; le acciaccature e le appoggiature funzionano allo stesso
modo. Un accordo mantiene la sua direzione quando ne cambi l'altezza o lo sposti, e la perde quando
lo cancelli. *Formato → Direzione automatica dei gambi* restituisce gli accordi selezionati alla
scelta di Orchestra. All'inizio non ha un tasto: assegnagliene uno in *Preferenze → Tastiera* se la
usi spesso. Entrambe si annullano con un solo *Ctrl+Z*.

#screenshot(
  "/dist/screenshots/score-window-stems.png",
  [Un gambo invertito: dopo un clic sul primo accordo della seconda battuta, X. L'accordo era il
    primo del suo gruppo, quindi tutto il gruppo si è girato, con la travatura sopra; i punti di
    staccato e la legatura sono passati dall'altra parte.],
)

== Interruzioni di sistema e di pagina

Orchestra decide da sé dove va a capo la musica. Per deciderlo tu, seleziona una nota o una battuta
e premi *Invio* (*Formato → Interruzione di sistema*): la musica dopo quella battuta comincia su un
nuovo sistema. *Ctrl+Invio* (⌘Invio su macOS, *Formato → Interruzione di pagina*) la fa cominciare su
una nuova pagina. Con più battute selezionate l'interruzione va prima della prima e dopo l'ultima,
così hanno un sistema o una pagina tutta per loro.

Lo stesso tasto premuto di nuovo toglie l'interruzione; l'altro la cambia da un tipo all'altro. Per
ora sulla partitura non c'è un segno che mostri dove sta un'interruzione: un lettore di schermo dice
quando la aggiungi e quando la togli, e dove un sistema finiva già, quindi niente si sposta, lo dice un
messaggio in basso sulla partitura.

#screenshot(
  "/dist/screenshots/score-window-break.png",
  [Un'interruzione di sistema: dopo un clic sul primo accordo della seconda battuta, Invio. La terza
    battuta comincia un nuovo sistema.],
)

== Gruppi irregolari

Un gruppo irregolare fa stare un certo numero di note nel tempo di un altro: tre nel tempo di due
per una terzina. Premi *Ctrl* (⌘ su macOS) con una cifra da 2 a 9: *Ctrl+2* una duina (due nel tempo
di tre), *Ctrl+3* una terzina, *Ctrl+4* una quartina (quattro nel tempo di tre), *Ctrl+5*, *Ctrl+6*
e *Ctrl+7* cinque, sei e sette nel tempo di quattro (quintina, sestina, settimina), *Ctrl+8*
un'ottina (otto nel tempo di sei), *Ctrl+9* una novina (nove nel tempo di otto), come in MuseScore. Le cifre funzionano dalla loro posizione sulla tastiera,
quindi su una tastiera francese non serve il Maiuscolo.

- *Nell'inserimento note* il gruppo si scrive dove sta la linea blu, fatto di pause della durata
  che hai scelto: con la semiminima, *Ctrl+3* scrive tre pause di semiminima nel tempo di una
  minima. La linea blu resta sulla sua prima pausa, così le lettere che scrivi dopo lo riempiono una
  dopo l'altra. Dentro un gruppo i tasti creano un gruppo al suo interno.
- *Fuori dall'inserimento note* ogni nota, accordo o pausa selezionati diventa la prima nota di un
  gruppo del suo valore: una semiminima selezionata con *Ctrl+3* diventa la prima di tre semiminime
  nel tempo di due, e mantiene articolazioni, legature e gambo. Con un intervallo di battute
  selezionato ne riceve uno ogni nota e pausa al suo interno; quelle inglobate dal gruppo precedente
  vengono saltate. Dopo, la prima nota è selezionata e la durata dell'inserimento note diventa
  quella del gruppo.

Un gruppo irregolare non può attraversare la stanghetta («Un gruppo irregolare non può attraversare
la stanghetta»), e i gruppi si annidano al massimo per quattro livelli («Non si possono annidare
altri gruppi irregolari»); una pausa di battuta intera non riceve gruppi. Quando alcune di più note
selezionate non possono averne uno, le altre lo ricevono comunque, tutto in un solo *Ctrl+Z*.

Per togliere un gruppo irregolare, cancellane le note: il primo *Canc* le trasforma in pause, un
secondo *Canc* su una delle sue pause sostituisce l'intero gruppo con pause normali. Per tenere
invece le note, scegli *Aggiungi → Gruppi irregolari → Trasforma in note normali*: tre crome di una
terzina diventano tre crome normali. Occupano più spazio di prima e scrivono sopra quello che segue,
come fa una nota più lunga; i gruppi che si seguono e sono selezionati insieme restano tutti, uno
dopo l'altro.

I gruppi irregolari sono anche nel menu *Aggiungi → Gruppi irregolari*, e puoi cambiarne i tasti in
*Preferenze → Tastiera*.

#screenshot(
  "/dist/screenshots/score-window-tuplet.png",
  [Una terzina: dopo un clic sul primo accordo della seconda battuta, N, 5 (semiminime), Ctrl+3,
    poi Do, Re e Mi. La parentesi con il suo 3 mostra tre semiminime nel tempo di due; la linea blu
    aspetta dopo la terzina.],
)

== Dinamiche e forcelle

Per scrivere una dinamica seleziona una nota, oppure delle battute, e premi *Ctrl+D* (⌘D su macOS). Scrivi
il segno, per esempio _mf_ o _sfz_, e premi *Invio*. Puoi scrivere anche delle parole, per esempio _più f_
o _dolce_: compaiono così come sono. I segni più comuni sono anche in *Aggiungi → Dinamiche*.
Nell'inserimento note la dinamica va sulla nota che hai appena scritto, e continui a scrivere.

La dinamica sta sotto la prima nota selezionata e vale per tutto lo strumento: per un pianoforte seleziona
note su entrambi i righi e va in mezzo. Se lì c'è già una dinamica, la nuova prende il suo posto; succede
lo stesso se fai clic su una dinamica e ne scegli un'altra.

Per una forcella seleziona le note dalla prima all'ultima e premi *<* per un crescendo o *>* per un
diminuendo. Arriva alla nota dopo l'ultima; con una sola nota selezionata, alla nota seguente. In
*Aggiungi → Forcelle* ci sono anche _cresc._ e _dim._ scritti a parole, con i trattini. Sopra un'altra
forcella non cambia niente («Qui c'è già una forcella»). Se fai clic su una forcella, gli stessi tasti la
cambiano.

Per togliere una dinamica o una forcella, fai clic su di essa e premi *Canc*.

#screenshot(
  "/dist/screenshots/score-window-dynamics.png",
  [Una dinamica e una forcella: dopo un clic sul primo accordo della seconda battuta, Maiusc+→ tre
    volte, *Aggiungi → Dinamiche → p*, poi <.],
)

#screenshot(
  "/dist/screenshots/dynamic-dialog.png",
  [La finestra Dinamica, aperta con Ctrl+D su una nota che ha un _mf_: quello che scrivi lo sostituisce.],
)

== Legature di portamento

Per legare una frase seleziona le sue note, dalla prima all'ultima, e premi *S* (*Aggiungi → Legatura di
portamento*). Con una sola nota selezionata la legatura arriva alla seguente. Se selezioni delle battute, ogni
voce che lì ha almeno due note riceve la sua legatura, dalla prima all'ultima nota. Con note di più strumenti
selezionate, ogni strumento ne riceve una.

Mentre scrivi, premi *S* dopo la prima nota della frase: una piccola curva accanto alla linea blu dice che una
legatura è aperta. Scrivi le altre note, poi premi di nuovo *S* dopo l'ultima. Se lo premi due volte sulla
stessa nota, o esci dall'inserimento note, la legatura viene annullata.

Per spostare una legatura dall'altro lato delle note, fai clic su di essa e premi *X*. Per toglierla premi
*Canc*.

Se non c'è un'altra nota da raggiungere, leggi «Non c'è una nota su cui chiudere la legatura di portamento».

#screenshot(
  "/dist/screenshots/score-window-slur.png",
  [Una legatura mentre è aperta: dopo un clic sul primo accordo della seconda battuta, N, 5 (semiminime), Do
    (C), S, Re (D), Mi (E). La curva sopra la linea blu aspetta la seconda S.],
)

== Linee di ottava

Una linea di ottava risparmia i tagli addizionali: le note sotto un'8va sono scritte un'ottava più in
basso di come suonano. Seleziona le note, dalla prima all'ultima, oppure delle battute, e scegli *8va
alta*, *8va bassa*, *15ma alta* o *15ma bassa* in *Aggiungi → Linee di ottava*. Le note restano dove
sono sul rigo e suonano un'ottava sopra o sotto (due per la 15ma). La linea vale per tutte le voci del
rigo; se la selezione tocca più righi, ognuno riceve la sua.

C'è posto per una linea alla volta: sopra un'altra non cambia niente («Qui c'è già una linea di
ottava»). La ferma anche una nota legata a una fuori dalla linea («Una nota legata uscirebbe dalla
linea di ottava»): seleziona tutta la nota legata.

Per togliere una linea, fai clic su di essa e premi *Canc*. Le note restano di nuovo dove sono sul
rigo, quindi suonano come sono scritte.

All'inizio questi comandi non hanno un tasto: puoi assegnarne uno in *Preferenze → Tastiera*.

#screenshot(
  "/dist/screenshots/score-window-ottava.png",
  [Una linea di ottava: dopo un clic sul primo accordo della seconda battuta, Maiusc+→ cinque volte,
    poi *Aggiungi → Linee di ottava → 8va alta*. Le note selezionate non si sono mosse, e suonano
    un'ottava sopra.],
)

== Armature di chiave

Per cambiare tonalità, seleziona una nota o una battuta e scegli *Aggiungi → Armatura di chiave…*.
Scegli *Maggiore* o *Minore*, poi una delle quindici tonalità: ogni riga dice quanti diesis o bemolli
ha. Premi *Invio*, oppure *OK*. La tonalità vale dall'inizio della prima battuta selezionata fino al
cambio di armatura successivo, per tutti gli strumenti; sulla prima battuta è la tonalità della
partitura. Se scegli la tonalità che c'era già subito prima, il cambio sparisce, perché non direbbe
niente.

Gli strumenti traspositori, come il clarinetto, mostrano la loro armatura: nell'elenco scegli la
tonalità come suona. Uno strumento che ha un'armatura propria la tiene. Per togliere un cambio di
armatura puoi anche farci clic e premere *Canc*.

#screenshot(
  "/dist/screenshots/key-dialog.png",
  [La finestra Armatura di chiave: dopo un clic su una nota della seconda battuta, *Aggiungi →
    Armatura di chiave…*, poi ↓ per passare da Sol maggiore a Re maggiore.],
)

Le note tengono suono e nome, e ricevono le alterazioni che servono. Se alcune ora sembrano strane,
selezionale e scegli *Modifica → Riscrivi secondo l'armatura*: le note estranee alla tonalità
prendono i suoi nomi. In Do maggiore un Mi♯ diventa Fa e un Fa doppio diesis Sol; passando da Re♭
maggiore a Re maggiore, Sol♭ diventa Fa♯. Le alterazioni comuni restano come le hai scritte: in Do
maggiore vanno bene sia Do♯ sia Re♭. Il suono non cambia mai, e le note legate cambiano insieme. Con un
lettore di schermo senti quante note sono state riscritte.

Neanche questi due comandi hanno un tasto all'inizio.

== Indicazioni metriche

Per cambiare l'indicazione metrica, seleziona una nota o una battuta e premi *Maiusc+M*, oppure scegli
*Aggiungi → Indicazione metrica…*. Scegline una comune a sinistra, o scrivine un'altra: `7/8`, `15/16`, o una
somma come `3+2+2/8`. Premi *Invio*, oppure *OK*. Vale dall'inizio della prima battuta selezionata fino
all'indicazione metrica successiva.

La musica compresa tiene il suo ordine e le sue durate, e si spostano le stanghette: da 4/4 a 3/4 il quarto
movimento di ogni battuta passa in quella dopo. Le note a cavallo di una nuova stanghetta vengono divise e
legate. Le battute con sole pause restano vuote, con una pausa di battuta intera ciascuna. Per cambiare
l'indicazione metrica e lasciare ogni nota nella sua battuta, attiva *Mantieni il contenuto delle battute*:
alcune potranno contenere troppo o troppo poco, e deciderai tu che cosa farne.

#screenshot(
  "/dist/screenshots/score-window-meter.png",
  [Da 4/4 a 3/4 alla seconda battuta: le note proseguono nelle nuove battute.],
)

Nell'elenco ci sono anche *C e C tagliato*, accanto a 4/4 e 2/2; nel campo scrivi `C` oppure `C|`. C vuol dire
4/4 e il C tagliato 2/2. Passando da 4/4 a C cambia solo il segno: la musica resta com'è. Orchestra non
trasforma mai da solo 4/4 in C.

#screenshot(
  "/dist/screenshots/score-window-cut-time.png",
  [Tempo tagliato dalla seconda battuta.],
)

*5/8, 7/8, 11/8 e simili* si possono contare in più modi, perciò Orchestra lo chiede: 7/8 può essere 2+2+3, 3+2+2
o 2+3+2, oppure sette senza gruppi. Scegli una riga o scrivi i gruppi; fino ad allora *OK* resta spento e una riga
dice che cosa manca.

#screenshot(
  "/dist/screenshots/meter-dialog.png",
  [La finestra Indicazione metrica con 7/8: i movimenti sono ancora da raggruppare.],
)

Puoi cambiare il raggruppamento solo di alcune battute: selezionale e scegli *Aggiungi → Raggruppa i movimenti…*.
Funziona con ogni indicazione metrica, per esempio 9/8 contati 3+2+2+2. Le travature seguono i nuovi movimenti;
l'indicazione metrica sulla partitura non cambia. La prima riga torna ai movimenti dell'indicazione metrica.

Un *doppio clic* su un'indicazione metrica riapre la finestra. Per toglierne una, facci clic e premi *Canc*:
prosegue l'indicazione metrica precedente. La prima della partitura non si può eliminare, solo cambiare. E
l'indicazione metrica non può cambiare sopra una ripetizione di battuta: togli prima il segno.

== Levare e altre battute irregolari

Una battuta può essere più corta o più lunga della sua indicazione metrica. Selezionala, o seleziona qualcosa al suo
interno, e scegli *Formato → Proprietà della battuta…*:

- *In levare*: i pochi movimenti prima della prima battuta intera. Orchestra propone un movimento; se ti serve,
  scrivi un'altra durata, per esempio `3/8`. Sulla prima battuta della partitura attiva anche *Escludi dal conteggio
  delle battute*, così la prima battuta intera è la numero 1; puoi disattivarlo. Se poi scegli un altro tipo,
  si disattiva da solo.
- *Incompleta o più lunga*: per esempio la battuta corta prima di un ritornello. Per ottenerla puoi anche solo
  scrivere un'altra durata.
- *Libera, senza misura*: una cadenza.

#screenshot(
  "/dist/screenshots/bar-dialog.png",
  [*Formato → Proprietà della battuta…* sulla prima battuta, con *In levare* selezionato.],
)

Le pause seguono la nuova durata: si aggiungono a una battuta più lunga, e quelle che non ci stanno più spariscono.
Le tue note restano sempre. Un levare reso più lungo, o di nuovo normale, riceve le pause all'inizio: le note restano al
loro posto prima della battuta seguente. Al contrario, una battuta che diventa un levare perde prima le pause con cui
cominciano tutte le parti, poi quelle alla fine: le note restano di nuovo accanto alla battuta seguente. Un levare senza
note ha pause della sua stessa durata: una pausa di un quarto per un quarto. Se le note sono troppe per la battuta, sopra compare un piccolo *+*; un piccolo *−* segna una
battuta più corta della sua indicazione metrica. I due segni sono solo sullo schermo.

#screenshot(
  "/dist/screenshots/score-window-pickup.png",
  [Un levare, con il suo −. I numeri all'inizio delle righe non lo contano.],
)

== Numeri di battuta

Ogni riga della partitura comincia con il numero della sua prima battuta, tranne la prima. Per ricominciare da un
altro numero, per esempio in un nuovo movimento, scegli *Formato → Proprietà della battuta…* e scrivilo in *Ricomincia
la numerazione da*; svuota il campo per proseguire dalla battuta precedente. Una battuta esclusa dal conteggio non ha
numero, e lo prende la successiva.

== Do diesis o Re bemolle

Lo stesso suono ha più nomi. Per sceglierne un altro seleziona una nota e premi *J* (*Modifica → Cambia grafia
enarmonica*): il Do♯ diventa Re♭, e ogni altra pressione dà il nome seguente, con al massimo due diesis o
bemolli, poi di nuovo il primo. Il suono non cambia mai, e le note legate cambiano insieme. Con più note
selezionate, ognuna passa al suo nome seguente.

== Aggiungere ed eliminare battute

Le nuove battute arrivano vuote, con una pausa di battuta intera su ogni rigo. I comandi sono in *Aggiungi →
Battute*:

- *Ins*, o *Inserisci una battuta prima*, mette una battuta prima di quella selezionata. Premilo ancora per
  metterne un'altra.
- *Ctrl+B* (⌘B su macOS), o *Aggiungi una battuta alla fine*, allunga la partitura di una battuta, qualunque cosa
  sia selezionata.
- *Ctrl+Ins* (⌘Ins su macOS), o *Inserisci battute…*, chiede quante battute vuoi, fino a 999 alla volta, e dove:
  prima o dopo la selezione, all'inizio o alla fine della partitura.

#screenshot(
  "/dist/screenshots/bars-dialog.png",
  [*Aggiungi → Battute → Inserisci battute…*: quante battute, e dove.],
)

#screenshot(
  "/dist/screenshots/score-window-bars.png",
  [Una battuta inserita prima della seconda: è vuota su tutti i righi, e un messaggio lo conferma.],
)

Per togliere delle battute, selezionale e premi *Ctrl+Canc* o *Ctrl+Backspace* (⌘ su macOS), oppure scegli
*Modifica → Elimina le battute selezionate*. Spariscono *su tutti i righi*, anche se ne hai selezionato uno
solo, con tutto quello che contengono. Un messaggio dice quante sono, e *Modifica → Annulla* le riporta. *Canc* da
solo invece svuota le battute e le lascia al loro posto.

Una partitura ha sempre almeno una battuta, quindi non si possono eliminare tutte. E non si possono inserire
battute dentro una ripetizione di battuta, cioè fra le battute ripetute e la fine del segno.

== Ripetere le battute precedenti

Quando una battuta è uguale a quella prima, puoi scrivere il segno di ripetizione al posto delle note.
Seleziona una nota o delle battute e scegli *Aggiungi → Ripetizioni di battuta → Ripeti la battuta
precedente*. Ogni battuta
selezionata riceve il segno, su ogni rigo selezionato, e la musica che c'era sparisce; *Modifica →
Annulla* la riporta. I segni uno dopo l'altro ripetono tutti l'ultima battuta scritta, e se cambi quella
cambia anche ciò che suonano.

#screenshot(
  "/dist/screenshots/score-window-repeat.png",
  [Una ripetizione di battuta nel violino: dopo un clic sul primo accordo della seconda battuta,
    *Aggiungi → Ripetizioni di battuta → Ripeti la battuta precedente*.],
)

Per due o quattro battute che ritornano, lo stesso menu ha *Ripeti le due battute precedenti* e *Ripeti le
quattro battute precedenti*. Un segno occupa due o quattro battute e sta sulla stanghetta in mezzo, con il
suo numero sopra il rigo. Seleziona le battute che occuperà: quattro battute danno due segni di due battute.
Se le battute dopo sono vuote, basta selezionare la prima. Le battute di un segno restano sempre sullo
stesso sistema.

#screenshot(
  "/dist/screenshots/score-window-repeat-two.png",
  [Una ripetizione di due battute nel violino: selezionate la terza e la quarta battuta, poi *Aggiungi →
    Ripetizioni di battuta → Ripeti le due battute precedenti*.],
)

Un clic su una qualsiasi delle sue battute seleziona un segno, e ← e → ci si fermano. *Canc* lo toglie e lascia una pausa; spariscono anche
i segni subito dopo, perché ripeterebbero la pausa. In una battuta con il segno non si possono scrivere
note: togli prima il segno.

Una battuta non si può ripetere se ha un'altra durata, e un segno ha bisogno di abbastanza battute prima di
sé. I segni non possono stare a cavallo di un ritornello, di una volta o di un salto, e un'interruzione di
sistema o di pagina non può cadere dentro un segno. E un segno non può ripetere battute che
stanno sotto un segno di un altro tipo. Un messaggio dice il motivo.

Neanche questi comandi hanno un tasto all'inizio.

== Quando un comando non si può eseguire

A volte un comando non può fare quello che chiedi: una nota sotto una ripetizione di battuta, un gruppo
irregolare a cavallo di una stanghetta, una voce dove c'è già un'altra nota. Allora non cambia niente, e
un breve messaggio in basso sulla partitura dice perché.

#screenshot(
  "/dist/screenshots/score-window-refusal.png",
  [N e C in una battuta con il segno di ripetizione: la nota non viene scritta, e il messaggio dice
    perché.],
)

Il messaggio sparisce da solo dopo cinque secondi, oppure appena selezioni qualcos'altro o un comando
riesce. Non devi chiuderlo: puoi continuare a scrivere, e un clic sul messaggio arriva alla partitura
che c'è sotto. Se ti è sfuggito, ripeti il comando. Con un lettore di schermo senti le stesse parole.

Un comando che non trova niente da cambiare lo dice allo stesso modo: per esempio *Riscrivi secondo
l'armatura* quando tutte le note seguono già la tonalità.
