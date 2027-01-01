// SPDX-License-Identifier: GPL-3.0-or-later
// Chapter 5 — Progetti e file (Italian). English counterpart: docs/guide/en/chapters/05-projects-and-files.typ

#import "/docs/guide/template.typ": screenshot, tip

= Progetti e file

Questo capitolo spiega come Orchestra conserva il tuo lavoro: un progetto nuovo, aprire e salvare, e come
ritrovare le modifiche dopo una chiusura inattesa.

== Nuovo progetto, aprire e salvare

Tutto quello che scrivi in Orchestra sta in un *progetto*: un solo file che finisce con
`.orchestra`. Il titolo della finestra mostra il nome del progetto, seguito da quello di Orchestra
(*Brano — Orchestra*); un progetto che non hai mai salvato si chiama *Senza titolo*. Finché il
progetto ha modifiche non ancora salvate, il titolo comincia con un pallino: *• Brano — Orchestra*.

- *File → Nuovo* (Ctrl+N, ⌘N) comincia un progetto vuoto: una battuta vuota in 4/4, a ♩ = 120, in
  Do maggiore, senza strumenti (vedi *Strumenti* nel capitolo _Scrivere la musica_). Una finestra per scegliere questi valori
  arriverà più avanti.
- *File → Apri…* (Ctrl+O, ⌘O) apre un progetto che scegli. Prende il posto di quello che avevi
  aperto.
- *File → Salva* (Ctrl+S, ⌘S) scrive il progetto sopra il suo file. La prima volta chiede dove
  salvarlo, come *Salva come*.
- *File → Salva come…* (Ctrl+Maiusc+S, ⇧⌘S) salva il progetto in un file nuovo, che da quel
  momento è il file del progetto.

Se scrivi un nome senza `.orchestra`, Orchestra lo aggiunge. Se un file con quel nome c'è già,
Orchestra chiede prima di sostituirlo. Invio ed Esc rispondono entrambi *Annulla*, che conserva il
file: per sostituirlo devi scegliere tu *Sostituisci*, così non succede mai per sbaglio.

Salvare non rovina mai il file che avevi: Orchestra scrive la nuova versione accanto e la mette al
suo posto solo quando è completa, così se qualcosa va storto (il disco pieno, una chiavetta USB
tolta) il vecchio file è ancora lì com'era.

Aprire e salvare avvengono in sottofondo, così la finestra continua a rispondere anche con un
progetto molto grande. Mentre un progetto viene aperto o salvato, il puntatore mostra che Orchestra
è occupato e per quell'istante la finestra non accetta clic né tasti; di solito è troppo breve per
accorgersene. Se chiudi la finestra mentre un progetto viene salvato, Orchestra finisce prima il
salvataggio e poi si chiude.

Prima di Nuovo, prima di Apri e prima di chiudere la finestra, Orchestra controlla se ci sono
modifiche non salvate. Se ci sono, chiede se salvarle prima:

#screenshot(
  "/dist/screenshots/save-changes-dialog.png",
  [Prima di chiudere un progetto con modifiche non salvate Orchestra chiede se salvarle.],
  width: 70%,
)

- *Salva* salva il progetto (chiedendo dove, se non è mai stato salvato), poi prosegue.
- *Non salvare* butta via le modifiche e prosegue.
- *Annulla* (o Esc) torna al progetto, e non succede nulla.

Se un progetto non si può aprire o salvare, Orchestra ti dice perché: il file non esiste più, non
hai il permesso di leggerlo o di scriverlo, il disco è pieno, il file non è un progetto di
Orchestra, è stato salvato da una versione più recente di Orchestra, oppure è danneggiato. Sotto il
messaggio trovi il percorso completo del file.

== Scegliere un file

*File → Apri…* (Ctrl+O, ⌘O su un Mac) e *File → Salva come…* (Ctrl+Maiusc+S, ⇧⌘S) aprono la
finestra del tuo sistema per scegliere un file, la stessa che usano tutti gli altri programmi del
computer: quella standard su Windows e macOS, quella del tuo desktop su Linux (di KDE, di GNOME…).
Mostra solo i progetti di Orchestra (i file che finiscono con `.orchestra`); quando salvi un
progetto per la prima volta propone il nome *Senza titolo*.

Finché quella finestra è aperta, Orchestra la aspetta: nella finestra di Orchestra non reagisce
nulla, e non la si può chiudere finché non scegli un file o annulli.

Su Linux la finestra per scegliere i file viene da un servizio del desktop, il *portale XDG del
desktop*. Se il tuo sistema non ce l'ha, Orchestra te lo dice invece di non fare nulla: installa il
pacchetto `xdg-desktop-portal` insieme a quello del tuo desktop (per esempio
`xdg-desktop-portal-kde` su KDE Plasma o `xdg-desktop-portal-gnome` su GNOME), poi riprova.

== Se Orchestra si chiude inaspettatamente

Mentre lavori, Orchestra salva automaticamente una copia del progetto ogni due minuti (puoi
cambiare l'intervallo, o spegnerlo, nella sezione *Salvataggio* delle Preferenze), in una cartella
tutta sua: mai sopra il tuo file, che cambia solo quando salvi. Se Orchestra si chiude
inaspettatamente (un arresto anomalo, un'interruzione di corrente, il programma terminato a forza),
al successivo avvio trova la copia e chiede che cosa farne:

#screenshot(
  "/dist/screenshots/recovery-question.png",
  [Dopo una chiusura inattesa, Orchestra propone le modifiche che aveva salvato automaticamente.],
  width: 70%,
)

La domanda dice il nome del progetto e quanto tempo fa è stata fatta la copia. Se dopo quel
momento hai salvato il tuo file, lo dice.

- *Recupera* (o Invio) apre la copia. Il progetto appartiene al tuo file come prima, e il titolo
  mostra il pallino: le modifiche non sono ancora nel tuo file. Salvalo quando ti va bene; fino ad
  allora Orchestra tiene la copia, così nemmeno un secondo arresto fa perdere nulla.
- *Scarta* butta via la copia, con le modifiche che contiene. Orchestra non chiede una seconda
  volta.
- *Più tardi* (o Esc) lascia la copia dov'è: Orchestra lo chiederà di nuovo al prossimo avvio.

Un progetto che non avevi mai salvato torna come *Senza titolo*. Se ci sono copie di più sessioni,
Orchestra chiede della più recente; le altre aspettano gli avvii successivi.

Se la copia non si può leggere (è danneggiata, o è stata fatta da una versione più recente di
Orchestra), Orchestra lo dice e ti fa scegliere fra *Scarta* e *Più tardi*.

#tip("Prova")[
  Gli sviluppatori possono verificarlo senza un arresto vero: `cargo run -p orchestra-app --example
  crash` fa una modifica, lascia che Orchestra salvi la copia e si ferma di colpo. Avvia poi
  Orchestra e compare la domanda.
]

Se una copia automatica non si può scrivere (il disco è pieno, la cartella non c'è più, Orchestra
non ha il permesso), Orchestra te lo dice una volta, con il motivo:

#screenshot(
  "/dist/screenshots/autosave-error.png",
  [Quando una copia non si può salvare automaticamente, Orchestra dice perché, una volta.],
  width: 70%,
)

Il tuo lavoro non è perso: è ancora aperto, e *Salva* funziona come sempre. Orchestra riprova a ogni
intervallo senza chiedere di nuovo; il messaggio ritorna solo se il salvataggio automatico torna a
funzionare e poi fallisce ancora. Non compare mai nel mezzo di altro: se è aperta un'altra
finestra, un menu, o stai trascinando, aspetta che tu abbia finito.

Se il sistema non dà a Orchestra una cartella per le copie, o Orchestra non riesce a usarla, te lo
dice all'avvio e lavora senza salvataggio automatico:

#screenshot(
  "/dist/screenshots/autosave-unavailable.png",
  [All'avvio Orchestra dice quando non può salvare copie automaticamente.],
  width: 70%,
)
