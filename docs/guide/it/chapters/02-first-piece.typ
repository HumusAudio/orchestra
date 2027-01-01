// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 2 — Il tuo primo brano (Italian). English counterpart: docs/guide/en/chapters/02-first-piece.typ
//
// The keys of this chapter are typed by the scenes in crates/app/src/screenshots/first_piece.rs, whose
// tests check the music they write: change the two together.

#import "/docs/guide/template.typ": note, screenshot, tip

= Il tuo primo brano

In questo capitolo scrivi quattro battute per pianoforte, dall'inizio alla fine: una melodia con una terzina, una
seconda voce, la mano sinistra, una legatura e le dinamiche. Poi le salvi e le riapri. Bastano pochi minuti, e
alla fine avrai usato i comandi che servono più spesso. Gli altri capitoli li spiegano per intero.

Su macOS usa *⌘* dove leggi Ctrl e *⌥* dove leggi Alt.

#screenshot(
  "/dist/screenshots/first-piece-finished.png",
  [Il brano finito.],
)

== Il pianoforte

+ Apri Orchestra, oppure scegli *File → Nuovo*: la pagina è bianca.
+ Premi *I*. Nell'elenco a sinistra scegli *Pianoforte* e fai doppio clic, poi premi *OK*.

Compaiono i due righi del pianoforte, con una battuta vuota già selezionata. Altri strumenti si aggiungono allo
stesso modo: vedi *Strumenti* nel capitolo _Scrivere la musica_.

== La melodia

Le note si scrivono con le lettere: C è il Do, D il Re, E il Mi, F il Fa, G il Sol, A il La, B il Si. Le cifre
scelgono la durata. Non devi aggiungere battute: arrivano da sole mentre scrivi.

+ Premi *N* per cominciare a scrivere. Una linea blu mostra dove andrà la prossima nota; la durata è già la
  semiminima.
+ Prima battuta: *G C D E*, cioè Sol, Do, Re, Mi.
+ Seconda battuta: *Ctrl+3* apre una terzina; scrivi *F E D* (Fa, Mi, Re). Poi *6*, per la minima, e *C* (Do).
+ Terza battuta: *5*, per tornare alla semiminima, e *A B C D* (La, Si, Do, Re).
+ Quarta battuta: *7*, per la semibreve, e *C* (Do).
+ Premi *Esc* per smettere di scrivere.

#screenshot(
  "/dist/screenshots/first-piece-melody.png",
  [La melodia. L'ultima nota è blu perché è ancora selezionata.],
)

#tip("Suggerimento")[
  Hai sbagliato una nota? *Ctrl+Z* la toglie, e puoi riscriverla subito. Per correggerla più tardi, fai clic su di
  essa e premi *↑* o *↓*.
]

== La seconda voce

Sotto la melodia delle ultime due battute metti un'altra linea, con i gambi in giù.

+ Fai clic sulla prima nota della terza battuta, il La, e premi *N*.
+ Premi *Ctrl+Alt+2*: ora scrivi nella voce 2. Un piccolo 2 accanto alla linea blu lo ricorda.
+ Premi *6*, per la minima, e *F* (Fa). La nota va all'ottava più vicina a quella precedente, e qui è troppo
  alta: *Ctrl+↓* la abbassa di un'ottava.
+ Scrivi *G* (Sol), poi *7* ed *E* (Mi) per la quarta battuta.
+ Premi *Esc*.

Le voci possono essere quattro su ogni rigo: vedi *Scrivere a più voci*.

== La mano sinistra

+ Fai clic sulla prima battuta del rigo inferiore e premi *N*.
+ Premi *7* e *C*: un Do che dura tutta la battuta. Poi *+*: lo ripete nella seconda battuta, legato al primo.
+ Terza battuta: *6*, poi *F G* (Fa, Sol).
+ Quarta battuta: *7* e *C* (Do). Anche questa nota arriva troppo in alto: *Ctrl+↓*.
+ Premi *Esc*.

#screenshot(
  "/dist/screenshots/first-piece-two-hands.png",
  [Le due mani: la seconda voce è sotto la melodia, e i due Do della mano sinistra sono legati.],
)

== Legatura e dinamiche

+ *La legatura.* Fai clic sulla prima nota della melodia e premi *Ctrl+Maiusc+→*: sono selezionate le prime due
  battute. Premi *S*.
+ *Il mezzo forte.* Fai di nuovo clic sulla prima nota e premi *Ctrl+D*. Scrivi _mf_ e premi *Invio*.
+ *Il crescendo.* Fai clic sulla prima nota della terza battuta, premi tre volte *Maiusc+→* per selezionare anche
  le altre tre, poi premi *<*.
+ *Il forte.* Fai clic sull'ultima nota della melodia, premi *Ctrl+D*, scrivi _f_ e premi *Invio*.

Il brano è finito, come nell'immagine all'inizio del capitolo. Gli altri segni sono nel capitolo _Scrivere la
musica_.

== Annullare e ripristinare

Premi più volte *Ctrl+Z*: il brano si disfa un passo alla volta, fino alla pagina bianca. *Ctrl+Maiusc+Z* lo rifà
nello stesso ordine. Puoi quindi provare qualsiasi cosa senza timore.

== Salvare e riaprire

+ Premi *Ctrl+S*. La prima volta Orchestra chiede dove salvare e con quale nome: scrivi per esempio _Primo brano_.
  Il pallino davanti al titolo della finestra sparisce.
+ Scegli *File → Nuovo*: la pagina torna bianca.
+ Scegli *File → Apri…* e riprendi il tuo file. Il brano è come l'avevi lasciato.

#note("Nota")[
  Mentre lavori, Orchestra salva anche da solo una copia di sicurezza: vedi il capitolo _Progetti e file_.
]
