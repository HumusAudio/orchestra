# Scaletta di lavoro — Orchestra

> **Stato di questo documento: v1.98, approvata dal proprietario il 2027-01-02.**
> L'impianto è approvato; le voci marcate **❓ Decisione** restano domande aperte che Claude non
> risolve da solo, e ogni passo si avvia solo con il protocollo di §0.2.

## 0. A cosa serve e come si usa

### 0.1 Il ruolo dei documenti

| Documento | Cosa contiene | Chi lo cambia |
|---|---|---|
| `SCALETTA.md` (questo) | **Il piano**: fasi, passi, ordine, criteri di "fatto", decisioni da prendere e quando | Claude propone, il proprietario approva; il proprietario può modificarlo a mano in ogni momento |
| `ROADMAP.md` | **Lo stato**: cosa è stato fatto, dove siamo, cose aperte (CLAUDE.md §0) | Claude a fine sessione |
| `docs/adr/` | **Le decisioni** vincolanti, con motivazioni | Nuovo ADR solo dopo l'ok del proprietario |

La scaletta **non ripete** il contenuto degli ADR: li cita. Se una voce della scaletta e un ADR
"Accepted" sembrano in conflitto, vince l'ADR e Claude lo segnala.

### 0.2 Protocollo di lavoro (concordato il 2026-10-30)

1. **"briefing"** → Claude rilegge **sempre** questo file (può essere stato modificato a mano),
   `ROADMAP.md` e lo stato git, poi scrive un punto della situazione **brevissimo** e propone il
   lavoro della sessione (di norma: il prossimo passo ⬜ della scaletta, oppure una sua parte).
2. Il proprietario dà il **prompt** della sessione (o approva la proposta così com'è).
3. Claude **non parte**: analizza il prompt, segnala problemi, rischi e difficoltà, fa domande se
   mancano informazioni, propone miglioramenti o aggiunte utili. Se non c'è nulla da aggiungere lo
   dice esplicitamente ("va già tutto bene così") e **chiede l'ok**.
4. Solo dopo l'**ok** esplicito Claude lavora.
5. A fine passo Claude valuta se la scaletta va aggiornata (passi da dividere, aggiungere,
   spostare, stime sbagliate, decisioni emerse) e **propone** le modifiche; le applica solo dopo
   l'ok. Ogni modifica approvata finisce nel registro in fondo (§9).
6. Nessuna decisione progettuale autonoma: dove c'è una scelta, Claude presenta le opzioni con una
   raccomandazione motivata e aspetta.

### 0.3 Legenda

- Stato: ⬜ da fare · 🔄 in corso · ✅ fatto · ⏸ sospeso · ✂️ eliminato (resta scritto, barrato nel
  registro)
- **ID stabili** (es. `F1.04`): non si rinumerano mai, così briefing, commit e ROADMAP possono
  citarli. Un passo nuovo inserito in mezzo prende un suffisso (`F1.04b`).
- **Stima** in *sessioni* (una sessione = un blocco di lavoro con Claude che si chiude con commit,
  documentazione e ROADMAP aggiornati). Le stime sono volutamente prudenti e verranno corrette.
- **❓ Decisione** = va presa con il proprietario prima o durante quel passo. **ADR** = il passo
  produce o modifica un ADR.

### 0.4 Cosa vale per OGNI passo (non lo ripeto più sotto)

Ogni passo è "fatto" solo se rispetta la checklist di CLAUDE.md §12: `cargo xtask check` verde,
commenti inglesi completi, testi in 6 lingue con ricerca terminologica, benchmark sui percorsi
caldi, `DOCUMENTAZIONE.md`/`DOCUMENTATION.md` aggiornati e identici nella struttura, trailer
`User-visible` (e guide se `yes`), nessun ADR contraddetto, `ROADMAP.md` aggiornato, branch su
GitHub con CI verde su Linux, Windows e macOS. Un passo = un branch e una PR (passi piccoli
possono condividere una PR, se il proprietario è d'accordo).

---

## 1. Filosofia della scaletta

1. **Fare bene, non veloce.** Nessuna scadenza. Un passo si chiude quando è giusto, non quando è
   "abbastanza". Meglio dividere un passo in due che chiuderlo a metà.
2. **Dal basso verso l'alto, come le dipendenze dei crate.** Prima il tempo, poi il modello, poi
   ciò che lo legge (playback, layout, file), infine viste e audio. Ogni strato è testato da solo,
   senza display e senza audio, prima che qualcosa lo usi.
3. **Le strutture dati sono la prestazione** (ADR-0007). Le scelte che sono difficili da cambiare
   dopo (rappresentazione del tempo, identità degli oggetti nel modello, struttura delle voci,
   comandi e notifiche, formato del file) si fanno con un ADR, con alternative misurate quando
   serve, **prima** di scrivere il codice che ne dipende.
4. **Rischio prima, rifinitura dopo.** In ogni fase si affronta per primo il pezzo che può
   costringerci a cambiare idea (es. le misure GPU in Fase 2, la latenza dei bridge in Fase 4).
5. **Ogni fase finisce con una tappa dimostrabile** (§7), verificabile dal proprietario, non solo
   con i test.
6. **Niente lavoro "di riserva".** Non si scrive codice per funzioni future "perché poi servirà":
   si lascia lo spazio nell'architettura (trait, versioni del file) e basta.
7. **La CI su tre piattaforme è parte del lavoro, non un controllo finale.**

---

## 2. Visione d'insieme

| Orizzonte | Fasi | Obiettivo | Stima grezza |
|---|---|---|---|
| **Breve** | F0+ raccordo, **F1** | Il "motore" senza interfaccia: tempo esatto, modello unico a due strati, forma, comandi e undo, playback derivato, file di progetto v1 | 25–35 sessioni |
| **Medio** | **F2A** fondamenta UI, **F2B** notazione, **F2C** segni da scrivere, **F3** audio e timeline DAW | Il primo programma usabile: si scrive una partitura, la si vede come spartito e come DAW, la si ascolta, la si salva | 175–215 sessioni, di cui circa 110 già fatte |
| **Lungo** | **F4** plugin, **F5** video, **F6** prima alpha pubblica, oltre | Programma completo nelle tre anime, distribuito sulle tre piattaforme | da stimare a fine F3 |

Le stime del medio e lungo termine sono **ordini di grandezza**: verranno ricalcolate alla
chiusura di ogni fase, con i dati veri delle fasi precedenti.

---

## 3. BREVE TERMINE

### F0+ — Raccordo dopo la Fase 0 (1–2 sessioni)

Chiudere le code della Fase 0 prima di iniziare, così la Fase 1 parte pulita.

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F0.15 | **Verifica CI macOS**: la ROADMAP segnala il run macOS come punto aperto; verificare che sia verde e che lo resti | ✅ tutti i run su `main` verdi; run settimanale aggiunto | 0,5 |
| F0.16 | **Revisione dei lint "pedantic"** in `Cargo.toml` (proposta in attesa di revisione del proprietario) | ✅ pedantic confermato + lint `restriction` scelti | 0,5 |
| F0.17 | **Approvazione di questa scaletta** e collegamento da `ROADMAP.md` e `CLAUDE.md` §0 | ✅ | 0,5 |

- **Decisione F0.16 (D01), chiusa il 2026-10-30:** pedantic confermato con le tre eccezioni;
  aggiunti lint `restriction` scelti uno per uno; `indexing_slicing` in `core-time` e
  `core-model`, `arithmetic_side_effects` in `core-time`; scartati `nursery` e `as_conversions`.
  Dettagli in `Cargo.toml` e nella documentazione.
- Restano aperti e **non bloccano** la Fase 1: revisione del glossario da parte di madrelingua
  (voci `review = true`), "region" o "clip", soglia di tolleranza di default.

### F1 — `core-time`, `core-model`, playback di base, file di progetto (24–33 sessioni)

**Obiettivo:** tutto il cuore musicale esiste ed è testato **senza interfaccia e senza audio**.
Alla fine si può costruire da codice (o da un piccolo strumento di prova) una partitura con
ritornelli, salvarla, riaprirla, annullare e ripetere ogni modifica, ottenere la sua esecuzione
"srotolata" come lista di eventi.

**Perché in questo ordine:** ogni altra parte del programma legge questi dati. Un errore qui si
paga ovunque; per questo la fase è lunga e piena di ADR.

#### F1-A — Il tempo (`core-time`)

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F1.01 | **ADR: il tipo razionale** — rappresentazione, politica di overflow, normalizzazione | ✅ ADR-0015 | 1 |
| F1.02 | **Infrastruttura di test e benchmark**: `cargo xtask bench`, test di proprietà, contatore di allocazioni | ✅ ADR-0016 | 1–2 |
| F1.03 | **Implementazione del tipo razionale** + test di proprietà (con oracolo) + test "non alloca" | ✅ PR #8 | 1–2 |
| F1.03b | **Benchmark del tipo razionale + confronto con `main` in CI** (soglie di regressione) | ✅ ADR-0017, PR #9 | 1 |
| F1.04 | **ADR della mappa delle misure + tipi posizione e durata** | ✅ ADR-0018 | 1 |
| F1.04b | **Mappa delle misure (metri)**: battute/movimenti ↔ posizione razionale, battute irregolari e libere, numerazione, benchmark | ✅ ADR-0019, PR #11 | 1–2 |
| F1.05 | **ADR della mappa dei tempi + unità del tempo reale** (tempo, secondi, campioni, fotogrammi) | ✅ ADR-0020, PR #12 | 1 |
| F1.05b | **Mappa dei tempi (tempo map)**: posizione ↔ secondi ↔ campioni ↔ fotogrammi, in entrambe le direzioni, con i cambi graduali | ✅ ADR-0021, PR #13 | 2 |

Dettagli:

- **F1.01** (ADR-0005 §6 rimanda qui la politica di overflow). Punti da decidere:
  numeratore/denominatore `i64` sempre ridotti ai minimi termini; confronti senza overflow
  (prodotti incrociati in `i128`); operazioni `checked_*` con errore tipizzato; quando e se
  passare a interi grandi. ❓ **Decisione:** tipo nostro oppure un crate esistente (es.
  `num-rational`: da verificare su crates.io — licenza, manutenzione, dimensione, controllo
  dell'overflow). Raccomandazione preliminare di Claude: tipo nostro, piccolo e con overflow
  esplicito, ma la decisione è del proprietario dopo il confronto.
  **Decisione D02, chiusa il 2026-10-30:** tipo nostro, `i64` ai minimi termini con intermedi
  `i128`, errore tipizzato, solo metodi `checked_*` (niente operatori), niente interi grandi per
  ora. Dettagli e crate esaminati in ADR-0015.
- **F1.02** È il primo vero uso di `cargo xtask bench`. ❓ **Decisioni:** (a) strumento per
  misure deterministiche: conteggio istruzioni (Callgrind, disponibile solo su Linux) e/o tempi
  con un framework classico, e cosa gira in CI su quali piattaforme; (b) crate per i test di
  proprietà (es. `proptest`), da verificare; (c) contatore di allocazioni globale nei test
  (ADR-0007 regola 1), che servirà anche per il thread audio in F3. Ogni dipendenza nuova va
  valutata per licenza, dimensione e tempo di compilazione (CLAUDE.md §5, §10).
  **Decisione D03, chiusa il 2026-10-31:** benchmark solo con Gungraun (conteggio istruzioni
  sotto Valgrind; in CI su Linux, solo compilati su Windows e macOS), test di proprietà con
  `proptest`, contatore di allocazioni nostro, per thread, nel nuovo crate `test-support` (solo
  `[dev-dependencies]`). Confronto con `main` e soglie rimandati a F1.03b. Dettagli in ADR-0016.
- **F1.03** Implementa `Rational` secondo ADR-0015. **Oracolo** dei test di proprietà (ADR-0016
  §4): proposta di Claude, approvata il 2026-10-31, un calcolo di riferimento in `i128` scritto nei
  test stessi, senza crate nuovi; ogni operazione è confrontata con l'oracolo, compresi i casi
  limite di ADR-0015 (`i64::MAX`, zero, negativi, risultati che entrano in `i64` solo dopo la
  riduzione). Test "non alloca" con `orchestra-test-support`.
  **Fatto il 2026-10-31.** Scelte d'interfaccia approvate dal proprietario lo stesso giorno: solo il
  tipo base (i tipi specifici in F1.04); solo `Debug`, niente `Display`/`FromStr` (forma testuale
  in F1.15); `Display` dell'errore in inglese per gli sviluppatori (l'interfaccia tradurrà le
  varianti con chiavi Fluent); costruttori e aritmetica `const fn`.
- **F1.03b** Benchmark Gungraun di somma, prodotto, confronto e riduzione; nella CI il confronto
  di una pull request con `main` (baseline di Gungraun) e soglie di fallimento, tarate sui primi
  numeri reali (ADR-0016 §3). Diviso da F1.03 il 2026-10-31 perché insieme superavano la stima.
  Sono qui anche i benchmark che ADR-0015 §9 attribuiva a F1.03. Serve almeno un caso con valori
  oltre i 64 bit, per misurare il percorso a 128 bit del massimo comun divisore (non solo quello
  veloce a 64 bit).
  **Fatto il 2026-10-31 (decisioni in ADR-0017):** confronto nello stesso job con la base comune
  con `main`, soglia +5% sulle istruzioni, trailer `Bench-regression: accepted` per i peggioramenti
  voluti, job `bench` obbligatorio nella regola di `main`. Regole per tutti i benchmark futuri:
  ogni benchmark esegue un **lotto** di operazioni (conteggi nell'ordine delle migliaia), e un
  benchmark che cambia significato prende un **nome nuovo**.
- **F1.04** Casi da coprire con test: battuta in levare (anacrusi), cambi di metro, metri
  composti e additivi (3+2+2/8), metri non binari (es. 4/3, se li vogliamo: ❓), numerazione
  delle battute con eccezioni. Ricerca O(log n). Qui si progettano anche i **tipi specifici**
  sopra `Rational` (posizione e durata, ADR-0015 §3: posizione − posizione = durata, posizione +
  posizione non compila) e, se la mappa delle misure ne ha bisogno, un'operazione di resto
  (`rem`).
  **Fatto il 2026-10-31 (ADR-0018 Accepted):** diviso in F1.04 (ADR e tipi `Position`/`Duration`)
  e F1.04b (la mappa). Decisione D04 chiusa: metri non binari ammessi nel tipo (incisione in F2B,
  esportazione MIDI in F1.18). Scelte approvate: `Duration` con segno, al massimo 8 gruppi
  additivi, eccezioni di numerazione di base adesso (quelle legate alle volte con la forma),
  nessun `rem` per ora. Su richiesta del proprietario, le **cadenze libere** con sospensione del
  metro (battute `Free`: nessun movimento, il metro riprende dopo), con lunghezza esplicita e
  contate di default.
- **F1.04b** Implementa `Meter`, le battute irregolari (allineate all'inizio, alla fine, libere),
  la mappa a segmenti con ricerche O(log n) e la numerazione mostrata, come da ADR-0018. Casi da
  coprire con test: anacrusi (movimento 4 in 4/4), cambi di metro, composti (6/8 in due),
  additivi (3+2+2/8), non binari (4/3), cadenza libera su una o più battute con ripresa del
  metro, numerazione con battute non contate e ripartenze, errori tipizzati. Test di proprietà
  (posizione → battuta → posizione è l'identità), test "non alloca" sulle ricerche, benchmark a
  lotti (ADR-0017 §4).
  **Fatto il 2026-10-31 (ADR-0019 Accepted):** prima di partire il proprietario ha scelto che una
  battuta più lunga del suo metro ripeta lo schema dei movimenti con la numerazione che prosegue,
  e ha chiesto che la **suddivisione dei movimenti** sia separata dal metro scritto e modificabile
  per sezione o per singola battuta (9/8 contato 3+2+2+2; unità propria, quindi anche l'emiolia).
  Regola predefinita invariata: 7/8 conta sette crome. Requisito per l'interfaccia in F2.22b.
- **F1.05** Segmenti a tempo costante (esatti) e cambi graduali (accelerando/rallentando)
  integrati analiticamente; regola di arrotondamento ai campioni **documentata**; frame rate
  razionali (24/1, 25/1, 30000/1001); conversione inversa secondi → posizione (servirà a
  registrazione e DAW). Nessuna allocazione nelle conversioni usate dal thread audio (test).
  Benchmark: ricerca O(log n) misurata. ❓ **Decisione:** in quale grandezza è lineare un cambio
  graduale (BPM lineare nel tempo musicale o nel tempo reale): cambia le formule e il
  comportamento percepito. **Nota (da F1.01):** integrare un cambio graduale dà in generale un
  logaritmo, quindi i secondi dentro quei segmenti non sono razionali: F1.05 deve dichiarare fin
  dove arriva l'esattezza, prima dell'arrotondamento finale ai campioni (ADR-0015, Conseguenze).
  **Fatto il 2026-10-31 (ADR-0020 Accepted):** decisione D05 chiusa, i cambi graduali sono
  lineari nel **tempo reale** (accelerazione costante): le loro durate sono razionali, quindi i
  confini restano esatti. Verificato su Friberg e Sundberg (1999): q = 2 è "lineare nel tempo" ed
  è stata, con q = 3, la curva più apprezzata all'ascolto. Tempo come unità + BPM razionali; mappa
  sulle posizioni scritte (l'orologio srotolato è di `playback`); campione più vicino (pareggi al
  successivo) e fotogramma che contiene l'istante. Implementati `Tempo`, `Seconds`, `SampleRate`,
  `FrameRate` con gli arrotondamenti.
- **F1.05b** Implementa la mappa dei tempi di ADR-0020: segmenti costanti e graduali con istanti
  iniziali esatti cumulati, ricerca O(log n) nei due sensi, indice di campione e di fotogramma
  esatto anche dentro i cambi graduali (stima in `f64` + correzione esatta con l'inversa; ripiego
  `f64` in caso di overflow, da misurare), modifiche tutto-o-niente. Test contro un oracolo,
  test "non alloca" sulle conversioni, benchmark a lotti.
  **ADR-0021 Accepted il 2026-11-01:** una simulazione ha mostrato che gli istanti esatti cumulati
  escono dai limiti di `i64` dopo 8–13 cambi graduali (di `i128` dopo 31–53). Gli istanti di
  confine stanno quindi su una griglia di 1/705 600 000 s (al massimo mezzo tick di errore per
  confine), le posizioni dentro i cambi graduali si arrotondano alla stessa griglia in semibrevi,
  entrambe le conversioni si fermano ai bordi del segmento; un cambio graduale può avere un tempo
  di partenza ("Meno mosso, poco a poco accel."). Diviso in due parti. **Prima parte fatta il
  2026-11-01:** `TempoMap`, posizioni ⇄ secondi, modifiche, oracolo, test "non alloca". **Seconda
  parte:** indici esatti di campione e di fotogramma dentro i cambi graduali (controllo esatto in
  `i128`), misura di quanto spesso serve il ripiego `f64`, benchmark a lotti, PR.
  **Fatto il 2026-11-01 (PR #13):** `sample_at`/`frame_at` restituiscono `IndexAt::Exact` o
  `Estimated` (scelta del proprietario: il tipo non nasconde mai una stima); una partitura di prova
  di 2 h 16 min con 500 cambi graduali non ha avuto bisogno di nessuna stima a 44,1–384 kHz né a
  24/25/29,97 fps. Benchmark: ≈ 4500 istruzioni per un indice dentro un cambio graduale, ≈ 0,2 ms
  per una modifica. F1-A completata.

#### F1-B — Il modello (`core-model`)

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F1.06 | **ADR: architettura del modello** — identità degli oggetti, struttura in memoria, come sono organizzate voci e tracce | ✅ | 2 |
| F1.07 | **Altezza con grafia, intervalli, trasposizione** (tipi puri, molto testati) | ✅ | 1–2 |
| F1.08 | **Scheletro del documento**: progetto, tracce/strumenti/righi, voci, mappe del tempo condivise | ✅ PR #16 | 2 |
| F1.09 | **ADR del contenuto di una voce** (note a due strati, ADR-0004) | ✅ ADR-0024 | 1 |
| F1.09b | **Eventi, figure, gruppi irregolari, legature di valore, chiavi, armature**, `validate` | ✅ | 2 |
| F1.09c | **Abbellimenti, articolazioni, ornamenti, corone, legature di portamento, dinamiche, forcelle, indicazioni di tempo, scostamenti**, benchmark | ✅ PR #17 | 2 |
| F1.10 | **ADR della forma**: ritornelli, volte, segno/coda, D.C./D.S. — come marcature scritte | ✅ ADR-0025 | 1 |
| F1.10b | **Ritornelli, volte, segni e salti, ripetizioni di battuta, regole di passaggio, stile di numerazione**, `validate` | ✅ PR #18 | 2 |
| F1.11 | **ADR dei comandi, dell'undo/redo unico e delle notifiche di modifica a grana fine** | ✅ ADR-0026 | 1 |
| F1.11b | **Il motore dei comandi**: modifiche elementari con inversa, transazioni, cronologia, gesti, insiemi delle modifiche; inserimento e cancellazione di battute in `core-time`; comandi su eventi, marcature, forma e battute | ✅ PR #19 | 2–3 |
| F1.11c | **Cambio di metro** nelle due modalità (riscrittura di default, battute mantenute) | ✅ PR #20 | 1–2 |

Dettagli:

- **F1.06** È la decisione più importante della fase. Domande: ID stabili (indici generazionali
  o identificatori a 64 bit) che sopravvivono a undo/redo e al salvataggio; eventi di una voce in
  una struttura ordinata per posizione razionale (albero ordinato? vettore ordinato a blocchi per
  battuta?) con la complessità di inserimento/ricerca/scansione annotata; le battute sono oggetti
  memorizzati oppure derivate dalla mappa dei metri? (lo spartito ne ha bisogno, la DAW no:
  ADR-0003 vieta di duplicare); dove vivono le marcature che coprono un intervallo (forcelle,
  legature di portamento, ottave). Claude preparerà 2–3 alternative con un mini-prototipo e
  misure (inserimento in una partitura di riferimento da 100 battute × 10 righi). Da ADR-0018:
  decidere se le note memorizzano una posizione assoluta o relativa alla battuta (cambiare un
  metro non deve spostare per sbaglio tutte le note successive), e i comandi che allungano una
  battuta libera quando vi si inseriscono note. ❓
  **Fatto il 2026-11-01:** ADR-0022 Accepted (candidato P3, voci per strumento); prototipo e
  misure in `spikes/model/`. Sulla partitura pesante nessuna modifica misurata cresce con la
  lunghezza della partitura.
- **F1.07** Grafia (nome della nota, alterazione, ottava), enarmonie, intervalli con qualità,
  trasposizione di strumenti traspositori con grafia corretta (ADR-0004), altezza sonora MIDI
  derivata. Microtoni: ❓ **Decisione:** previsti nel tipo da subito (anche se non usati) o
  rimandati? Cambiarlo dopo tocca il formato del file.
  **Fatto il 2026-11-01:** ADR-0023 Accepted, modulo `pitch` di `core-model` (alterazione
  razionale in semitoni, armature tradizionali fino a ±14 quinte, grafia da MIDI, trasposizione).
- **F1.08** Implementa ADR-0022 §1–3: contatore unico e ID tipizzati, tracce → strumento → righi
  e voci (le voci appartengono allo strumento, ogni evento ha il suo rigo), elenco delle battute
  con `BarId`.
  **Fatto il 2026-11-02 (PR #16).** Decisioni del proprietario dello stesso giorno: i documenti
  nuovi si creano con un `DocumentBuilder` pubblico (file, generatore, test, benchmark), mentre un
  documento esistente cambierà solo con i comandi di F1.11 (ADR-0003 §4); chiave e armatura vanno
  in F1.09; uno strumento nuovo ha una voce per rigo; al massimo 16 righi e 256 voci per strumento
  (limiti tecnici contro i file corrotti, non musicali).
- **F1.09** Tutti i "casi difficili" della tabella di ADR-0004 devono avere un test.
  Gli scostamenti sono **delta**, mai copie assolute. Vincoli di ADR-0022 §4 e §6: blocchi per
  battuta con offset, un ID per ogni testa di nota, la battuta troppo piena è uno stato valido,
  le note che attraversano una stanghetta diventano catene di note legate, marcature estese legate
  alle note oppure a (battuta, offset). Da F1.08: la **chiave** iniziale di ogni rigo e i cambi di
  chiave e di armatura.
  **Fatto il 2026-11-02 (ADR-0024 Accepted):** il proprietario ha fissato l'ambito (corone e
  ornamenti dentro, testo cantato in un passo suo) e ha approvato tutte le raccomandazioni C1–C9:
  figura + punti salvati, durata ricavata; appartenenza ai gruppi irregolari sull'evento, al massimo
  4 livelli e termini fino a 255; gruppi irregolari a cavallo della stanghetta ammessi; legature di
  valore come collegamento in avanti; abbellimenti a durata metrica zero; chiavi per rigo, armature
  per documento con eccezioni per strumento; scostamenti nella nota, in tempo musicale; indicazioni
  di tempo a (battuta, offset) come fonte, mappa dei tempi ricavata. Emenda ADR-0022 §5 e §6.
- **F1.09b** Implementa ADR-0024 §1–§4 e §9: `Event`, `Chord`, `Rest`, `Note`, `NoteValue`,
  pausa di battuta intera, tabella dei gruppi irregolari per voce, legature di valore, chiavi per
  rigo, armature; `validate`; test dei casi difficili di ADR-0024 §13 che li riguardano.
- **F1.09c** Implementa ADR-0024 §5–§8, §10–§11. Il `DocumentBuilder` riceve le indicazioni di
  tempo invece della mappa già fatta (cambio di API, chiamanti aggiornati nello stesso commit).
  Misura della memoria per nota sulla partitura pesante (ADR-0007).
  **Fatto il 2026-11-03 (PR #17), in due sessioni.** Scelte del proprietario: E1–E7 (2026-11-02) e,
  il 2026-11-03, l'indicazione di tempo iniziale come campo del documento con un suo ID; nel ricavare
  la mappa dei tempi un offset oltre la stanghetta di una battuta troppo piena vale come la
  stanghetta, nella stessa posizione vince l'indicazione successiva, un graduale ridotto a niente è
  immediato; la mappa si ricalcola a ogni indicazione aggiunta, tutto o niente; una dinamica per
  ambito in un punto, forcelle dello stesso ambito senza sovrapposizioni; tetto di memoria di 285
  byte per nota (misurati 257 su 221 169 note).
- **F1.10** **Fatto il 2026-11-03 (ADR-0025 Accepted).** Ambito fissato dal proprietario: il nucleo
  (stanghette di ritornello, volte, segno, coda, Fine, D.C./D.S. e varianti) più le ripetizioni di
  battuta (%), la musica suonata solo in alcuni passaggi e i salti scritti come testo libero.
  Scelte approvate (F1–F10): marcature solo sulle stanghette; ritornello senza inizio che torna
  all'inizio della partitura; niente ritornelli annidati; per ogni salto la scelta se ripetere i
  ritornelli dopo (di default no, con l'ultima volta); un salto dentro un ritornello all'ultimo
  passaggio o al passaggio indicato; battute % senza note, suonate dall'origine, per rigo; regole
  di passaggio come intervalli; al massimo 64 esecuzioni. Per F9 il proprietario ha scelto **uno
  stile di numerazione per documento** (continua, stessi numeri con lettere, stessi numeri senza
  lettere; dopo le volte si riparte dalla più lunga).
- **F1.10b** Implementa ADR-0025 §2–§8 (ID nuovi, elenchi della forma, `PassSet`, metodi del
  builder, regole 8–11 di `validate`, stile di numerazione) con i test dei casi difficili di §10,
  un oracolo e ricerche senza allocazioni.
  **Fatto il 2026-11-03 (PR #18), in due sessioni.** Scelte del proprietario: le volte successive
  più lunghe della prima proseguono la numerazione e dopo le volte si riparte dalla più lunga; lo
  stile si applica sopra la numerazione di `core-time` e una ripartenza dentro le volte vince; con
  le volte `times` vale 2 oppure n. Correzione di ADR-0025 §3: ogni volta tranne l'ultima finisce
  con un ritornello ("1. :‖ 2. :‖ 3."). Precisazioni annotate in ADR-0025 §8: il "fino a" di un
  salto sta fra il bersaglio e il salto; un segno d'inizio, uno di fine e un salto per battuta;
  `OnPass(n)` solo dentro una sezione ripetuta; nessuna marcatura di forma dentro una ripetizione
  di battuta; regole di passaggio entro le esecuzioni della sezione e senza sovrapposizioni.
- **F1.11** Ogni comando reversibile; raggruppamento (una "transazione" = un passo di undo,
  es. incollare 200 note); notifiche che dicono **cosa** è cambiato, per l'aggiornamento
  incrementale di layout e playback (ADR-0003 §6, ADR-0007). Test di proprietà: per ogni
  sequenza di comandi, fare-poi-annullare riporta al documento identico. ❓ **Decisioni:** limite
  della cronologia di undo (numero di passi o memoria), comandi "fusi" (trascinamento continuo =
  un solo passo). ❓ **Decisione D21:** comportamento predefinito di un cambio di metro
  (mantenere il contenuto delle battute, oppure riscrivere la musica fino al cambio di metro
  successivo). In `core-time` servono l'inserimento e la rimozione di battute nella mappa dei
  metri (ADR-0022 §8). Da ADR-0024 §11: i cambi di tempo sono indicazioni a (battuta, offset) e
  seguono le battute da soli, quindi non servono più lo spostamento dei cambi di tempo né il suo
  test di proprietà; dopo ogni comando che li tocca la mappa dei tempi si ricalcola.
  Da F1.09c: la mappa dei tempi si ricalcola anche dopo ogni comando che cambia dove cominciano le
  battute (inserire o togliere battute, cambi di metro). Da ADR-0025: cancellare una battuta che
  porta una marcatura di forma cancella la marcatura nello stesso comando, e ogni comando lascia la
  forma valida.
  **Fatto il 2026-11-04 (ADR-0026 Accepted):** il proprietario ha approvato tutte le
  raccomandazioni U1–U11 e la divisione del passo. Modifiche elementari che restituiscono la propria
  inversa, comandi come dati, transazioni tutto-o-niente; cronologia lineare limitata in memoria
  (128 MB di default, l'ultimo passo sempre tenuto, non salvata nel file: D08); gesti espliciti per
  i trascinamenti; un insieme delle modifiche restituito da ogni transazione, undo e redo, più un
  numero di revisione. Battute inserite: prendono ciò che vale prima di loro; rifiutato dentro una
  ripetizione di battuta. Battute cancellate: metro, chiave, armatura e tempo passano alla battuta
  successiva, le dinamiche si cancellano, gli intervalli si accorciano, le marcature di forma rese
  non valide si cancellano a cascata, resta almeno una battuta. **D21:** il cambio di metro
  **riscrive** la musica fino al cambio di metro successivo (la musica resta dove suona, si spostano
  le stanghette), con "battute mantenute" come modalità esplicita.
- **F1.11b** Implementa ADR-0026 §1–§6, §8 e §9 (tutto tranne il cambio di metro). Test di
  proprietà: dopo ogni transazione `validate` passa; fare-poi-annullare dà il documento identico
  tranne il contatore degli ID, indici derivati compresi; fare-annullare-ripetere dà fare; gli indici
  aggiornati incrementalmente coincidono con quelli ricostruiti da zero; una transazione fallita non
  cambia nulla. Benchmark a lotti sulla partitura normale e pesante (una nota ≤ 1 ms), memoria per
  passo della cronologia.
  **Parte 1 fatta il 2026-11-04:** in `core-time` inserimento e cancellazione di battute
  (`BarSpan`, l'una l'inversa esatta dell'altra); in `core-model` le modifiche elementari con
  inversa, l'insieme delle modifiche, l'`Editor` (transazioni, cronologia, undo/redo, revisione) e
  il test di proprietà sulle fotografie. Scelte d'interfaccia confermate dal proprietario lo stesso
  giorno: `Edit`, `Object` e `Transaction::apply` pubblici (chi usa le modifiche elementari a mano
  risponde delle regole musicali); `Transaction::new_id` restituisce un `NonZeroU64` (i costruttori
  degli ID tipizzati restano interni); i test dell'editor dentro il crate (`src/editor_tests.rs`).
  La modifica in blocco della mappa dei metri passa a F1.11c, l'unico che la usa. La parte 2 è
  divisa in 2a e 2b (proprietario, 2026-11-04).
  **Parte 2a fatta il 2026-11-04:** prima di scrivere il codice il proprietario ha approvato le
  precisazioni V1–V9 e W1–W6, ora ADR-0026 §11: si inserisce solo nello spazio libero; oltre la
  stanghetta una catena di note legate scritta con le figure più lunghe per prime; una nota di
  gruppo irregolare a cavallo della stanghetta è rifiutata fino a F1.11c; la battuta libera si
  allunga; cancellare lascia un buco e porta via abbellimenti, legature di portamento e gruppi
  irregolari vuoti; spostare non divide mai; una nuova altezza segue la catena di note legate; niente
  oltre l'ultima battuta; cancellare battute accorcia i cambi di tempo graduali, porta il tempo come
  indicazione immediata e cancella in cascata la forma resa non valida; niente inserimenti fra
  l'origine e la fine di una ripetizione di battuta. Se si cancellano le prime battute nel mezzo di
  un cambio graduale, la partitura parte dal suo **tempo d'arrivo** (scelta del proprietario: così
  dalla fine del cambio in poi la musica suona come prima). Implementati i comandi (`Command`),
  `Transaction::execute` ed `Editor::execute` con comandi atomici, i gesti con la compattazione e la
  mappa dei tempi ricalcolata dal vivo, la verifica locale sulle celle toccate (`check_cells`) con un
  indice inverso delle legature di valore; 19 casi scritti a mano e un test di proprietà con il
  `validate` completo dopo ogni comando (sette bug iniettati presi).
  **Parte 2b:** i comandi su marcature e forma (aggiungere, spostare e togliere ogni indicazione,
  dinamica, forcella, legatura di portamento, gruppo irregolare e marcatura di forma, lasciando la
  forma valida), i benchmark dell'editor sulla partitura normale e pesante (una nota ≤ 1 ms,
  l'annullamento di un incolla di 200 note, inserire e cancellare una battuta, un gesto di 1 000
  passi) e la memoria per passo della cronologia, poi la PR con ADR-0026 e tutto F1.11b.
  **Parte 2b fatta il 2026-11-05 (PR #19):** prima del codice il proprietario ha approvato le
  precisioni X1–X10, ora ADR-0026 §11: volte aggiunte per gruppo intero e ritornelli a coppie;
  togliere cancella in cascata, aggiungere, spostare e cambiare non cancellano mai nulla; una
  ripetizione di battuta su battute con musica è rifiutata; cambiare una marcatura = la nuova
  descrizione intera, stesso ID e stesso tipo; chiavi e armature non cambiano le altezze; gruppi
  irregolari aggiunti vuoti, cambiati sul posto, tolti con le loro note; valori iniziali impostati,
  mai tolti; i dati per battuta che non spostano le stanghette qui, il resto in F1.11c; verifica
  locale anche sulle marcature. Il test di proprietà ha poi trovato che le battute inserite fra due
  volte cadevano fuori da entrambe: **X11** (scelta del proprietario), entrano nella volta
  precedente e il ritornello si sposta con loro. Benchmark sulla partitura pesante: una nota ≈ 8 700
  istruzioni, cancellare una battuta ≈ 978 000, un passo di gesto ≈ 14 500. La stima della memoria
  della cronologia coincide con la misura (passi ristretti alla loro lunghezza).
- **F1.11c** Implementa ADR-0026 §7: `Rewrite` (catene di note legate, battuta irregolare finale,
  divisione delle battute sotto le marcature di forma, pause di battuta intera) e `KeepBars`, con
  casi scritti a mano, test di proprietà e benchmark; le regole di §7 si possono precisare con
  l'ok del proprietario. Diviso in due parti (proprietario, 2026-11-05).
  **Parte 1 fatta il 2026-11-05:** prima del codice il proprietario ha approvato Y1–Y6, ora
  ADR-0026 §11: `ChangeMeter` e `SetIrregularBar` con un `MeterMode`; `KeepBars` tiene il contenuto
  di ogni battuta; i raggruppamenti per battuta che non tornano si tolgono; levate troppo lunghe e
  raggruppamenti sbagliati sono rifiutati; niente cambi dentro una ripetizione di battuta; la
  modifica in blocco della mappa dei metri passa alla parte 2. Il test di proprietà ha poi trovato
  due casi, decisi dal proprietario: **Y7**, rifiutato un cambio che lascia oltre una stanghetta
  accorciata una nota con legatura (di valore o di portamento) verso la battuta dopo; **Y8**,
  correzione di `InsertBars` (F1.11b): forcelle, regole di passaggio e cambi graduali che finiscono
  proprio sul punto d'inserimento restano prima delle battute nuove. Benchmark sulla partitura
  pesante: un 3/4 a metà ≈ 5,7 milioni di istruzioni (60 battute troppo piene verificate), una
  battuta irregolare ≈ 122 000.
  La parte 2 è divisa in 2a e 2b (proprietario, 2026-11-05).
  **Parte 2a fatta il 2026-11-05:** prima del codice il proprietario ha approvato Z1–Z5, ora
  ADR-0026 §11: la modifica in blocco della mappa dei metri (`MeterMap::replace_span`, modifica
  elementare `MeterEdit::Span`; 60 battute ≈ 77 000 istruzioni); nessuna per la mappa dei tempi,
  che si ricava già una volta per transazione; le note di gruppo irregolare a cavallo della
  stanghetta si dividono in note legate dentro lo stesso gruppo, scritte nei suoi valori, così
  `EnterEvent` non le rifiuta più (cade V4); una sola funzione di divisione per `EnterEvent` e
  `Rewrite`.
  **Parte 2b:** `Rewrite` (regole 1–5 di §7: la musica resta dove suona e si spostano le
  stanghette fino al prossimo cambio di metro; catene di note legate, battuta irregolare finale,
  divisione delle battute sotto le marcature di forma, pause di battuta intera), con casi scritti a
  mano, test di proprietà e benchmark, poi la PR di tutto F1.11c.
  **Parte 2b fatta il 2026-11-05 (PR #20):** prima del codice il proprietario ha approvato R1–R11,
  ora ADR-0026 §11: la regione fino al prossimo cambio di metro o battuta libera; una nuova divisione
  con un'ultima battuta irregolare, così nulla dopo si sposta; levate e battute libere tenute; lo
  stesso algoritmo per `SetIrregularBar` e per le rimozioni; eventi e marcature messi dove suonano,
  catene di note legate anche nei gruppi irregolari, legature e fini di legatura di portamento
  sull'ultima parte; pause di battuta intera scritte; battute divise sotto le marcature di forma;
  rifiutato se tocca una ripetizione di battuta. Costo misurato: 60 battute × 41 voci della
  partitura pesante ≈ 118 milioni di istruzioni (cronologia 2,9 MB), forse oltre i 16 ms: accettato
  dal proprietario per ora, da misurare in tempo reale in F2.23.

#### F1-C — Ciò che legge il modello (`playback`, `io`)

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F1.12 | **Srotolamento della forma** in passaggi (written note id, pass index) | ✅ PR #21 | 2 |
| F1.13 | **ADR delle regole di esecuzione v0**: dall'intento alle note suonate | ✅ ADR-0027 | 1 |
| F1.13b | **Note suonate**: legature di valore fuse, articolazioni, abbellimenti, arpeggi, scostamenti e limiti, regole di passaggio e segni % | ✅ | 1–2 |
| F1.13c | **Dinamiche e forcelle** → velocity, aggiornamento incrementale per cella, benchmark (una nota ≤ 1 ms sulla partitura pesante) | ✅ | 2 |
| F1.14 | **ADR della soglia di tolleranza**: il comando "sposta nota dal lato DAW" (ADR-0004) | ✅ ADR-0028 | 1 |
| F1.14b | **Spostamento dell'attacco dalla DAW**: soglia nel documento, modo "solo esecuzione", tabella degli scostamenti per passaggio, aggiornamento delle note suonate | ✅ | 1–2 |
| F1.14c | **Durate dalla DAW** oltre la soglia e "sposta comunque" (divisione in legature) | ✅ PR #23 | 1–2 |
| F1.15 | **ADR: formato concreto del file** (completa ADR-0010) | ✅ ADR-0029 | 1 |
| F1.15b | **Salvataggio e caricamento della versione 1**: schema del file in `io`, `Document::from_parts`, forma testuale di `Rational`, regola 13 e limiti, salvataggio sicuro, test di andata e ritorno e di robustezza, benchmark | ✅ | 2 |
| F1.15c | **File golden della versione 1 e meccanismo delle migrazioni**, documentazione, PR di tutto F1.15 | ✅ PR #25 | 1 |
| F1.16 | **Crate `test-scores` (ADR-0031) con il preset "plain"**: l'attuale generatore spostato senza cambiare i documenti, i 7 file che lo includono migrati | ✅ PR #27 | 1 |
| F1.16b | **Preset "full"**: la partitura di riferimento plausibile con tutto ciò che il modello contiene (forma, gruppi irregolari, legature, dinamiche, tempi…), organico vero, normale e pesante; test di copertura, andata e ritorno, impronte | ✅ PR #29 | 1–2 |
| F1.16c | **Benchmark di fase** sul preset "full" (`crates/test-scores/benches/phase.rs`): apertura (byte → documento → srotolamento → note suonate), modifica di una nota in un ritornello con aggiornamento incrementale, srotolamento, salvataggio | ✅ PR #31 | 1 |
| F1.18 | **Esportazione MIDI file** degli eventi suonati (`io`): primo ascolto del modello | ✅ PR #33, ADR-0032, ADR-0027 §15 (taratura a orecchio, giri 1–2); ADR-0033 (tasto a metà strada, PR #37) | 1–2 |
| F1.17 | **Chiusura fase**: documentazione, ROADMAP, revisione della scaletta, PR | ✅ PR #35, tappa M1 | 1 |

Dettagli:

- **F1.13** È il punto in cui il principio "intento + scostamenti" diventa concreto. L'uscita è
  un buffer di eventi pre-calcolato: è proprio ciò che il motore audio (F3) riceverà
  (ARCHITECTURE: `audio-engine` non vede `core-model`). Restano fuori dalla v0 l'**intonazione**
  (temperamenti, intonazione naturale) e i segni di comma (Helmholtz-Ellis, Sagittal): ADR-0023
  §2–§3 usa il 12-TET come riferimento. ❓ **Decisione D22:** in quale passo si fa l'intonazione.
  **Fatto il 2026-11-05 (ADR-0027 Accepted):** ricerca su Dorico, MuseScore, Sibelius e sui formati
  di scambio (MusicXML 4.0, file MIDI, MIDI 2.0, MIDI Tuning Standard). Il proprietario ha
  approvato G1–G14 cambiandone tre: le dinamiche vanno da *pppp* a *ffff* (più *p* o *f* si
  scrivono ma suonano come gli estremi; dieci livelli a passo uniforme: 10, 23, 36, 49, 62, 75, 88,
  101, 114, 127 su 7 bit); le **acciaccature prima del tempo**, rubando alla nota precedente (la
  principale parte all'istante scritto), le appoggiature sul tempo; le **corone rimandate**, e poi
  un suono allungato con tempo inserito, **mai** un tempo più lento. Uscita in tempo musicale
  esatto con altezza esatta in semitoni e velocity a 16 bit; una nota per catena di legature;
  ornamenti suonati come scritti; aggiornamento per cella. **D22:** 12-TET con microtoni esatti ora,
  intonazioni dopo F3.04. Diviso in F1.13b e F1.13c, con una PR unica alla fine (proprietario).
- **F1.13b** **Fatto il 2026-11-05:** prima del codice il proprietario ha approvato N1–N10, ora
  ADR-0027 §13: una legatura si segue solo dove la nota d'arrivo suona subito dopo lungo il
  percorso; ogni testa di un accordo è una nota; accorciamenti sull'ultima testa della catena,
  accenti sulla prima; tenuto con staccato suona come portato; l'acciaccatura ruba alla nota
  precedente della voce lungo il percorso, dopo gli abbellimenti "dopo"; arpeggi sul primo accordo;
  scostamenti della catena; *mf* per tutte fino alle dinamiche. Modulo `perform` di
  `orchestra-playback`; limite noto: su una nota molto corta abbellimenti "dopo" e acciaccature
  insieme possono superarne la metà (la nota scende alla durata minima).
- **F1.13c** Diviso in due parti (proprietario, 2026-11-05). **Parte 1 fatta il 2026-11-05:** prima
  del codice il proprietario ha approvato H1–H13 e, chiedendo che un accento sia più forte solo
  all'attacco e poi torni alla sua dinamica a velocità fissa (più lentamente dopo *sf* e simili),
  l'**emendamento H14–H17**, ora ADR-0027 §14: la dinamica in vigore si segue lungo il percorso;
  *rf* +1 livello, *sf* +2, *sffz* +3, solo sulle note che cominciano lì; *n* = velocity 1;
  l'arrivo di una forcella dentro la battuta della sua fine e nel verso giusto, altrimenti un
  livello; le dinamiche dentro una forcella la dividono; vince la voce sullo strumento; ogni nota
  suonata ha un **profilo d'attacco** (attacco, tenuta, ritorno in secondi, livello d'arrivo); gli
  accenti di articolazione sono gradini fissi (accento +15 in 0,2 s); *fp* è *f* tenuto 0,3 s poi
  *p* in 0,1 s, *pf* il contrario. Modulo `loudness` di `orchestra-playback`. **Parte 2:** H11–H13,
  cioè la lista degli strumenti con dinamiche cambiate nel `ChangeSet`, `Performance::update` per
  cella, i benchmark sulla partitura pesante; poi la PR di tutto F1.13.
  **Parte 2 fatta il 2026-11-05:** `ChangeSet::dynamics_changed` (anche per una dinamica tolta);
  `Performance::update`, identico al ricalcolo completo: dopo un cambio di dinamiche solo le velocity
  del tratto in cui la linea di una voce cambia davvero, dopo un cambio di cella una finestra di
  battute suonate ricalcolata e rimessa al suo posto; `PlayedBar::written_start`. Sulla partitura
  pesante: esecuzione completa ≈ 1,67 miliardi di istruzioni, una nota ≈ 1,24 milioni, una dinamica
  ≈ 2,11 milioni; `add_dynamic` dell'editor +8–9% per la lista nuova, accettato dal proprietario
  (`Bench-regression: accepted`). F1.13 completo.
- **F1.12** Da ADR-0024 §10: la tabella degli scostamenti per singolo passaggio (`NoteId`,
  indice del passaggio). Da ADR-0025: lo srotolamento segue le regole di §5; l'indice di passaggio
  di una battuta suonata è il numero di volte che la stessa battuta scritta è già stata suonata
  prima, da 0; le battute % si suonano dalle battute d'origine e le regole di passaggio filtrano le
  note.
  **Fatto il 2026-11-05 (PR #21):** prima del codice il proprietario ha approvato P1–P8, ora
  ADR-0025 §12: il percorso nel modulo `unroll` di `orchestra-playback`, dato ricavato; per ogni
  battuta suonata la battuta scritta, l'indice di passaggio, l'esecuzione della sezione, l'inizio
  esatto e uno spostamento nel tempo (esatto a meno di salti dentro un cambio graduale); dove si
  suona ogni battuta scritta; la battuta d'origine delle note per ogni rigo con %; le regole di
  passaggio come domanda per F1.13; ricostruzione intera quando cambiano forma, battute o mappe.
  La tabella degli scostamenti per passaggio passa a F1.14 (P6). Benchmark: ≈ 2,5 milioni di
  istruzioni per 900 battute suonate.
- **F1.13** (seguito) Da ADR-0024: pedale e glissando entrano con le regole di esecuzione che li
  usano. Da F1.09c: quale dinamica (o forcella) prevale per una voce quando valgono insieme una di
  strumento e una di voce; gli scostamenti di esecuzione sono salvati senza limiti, quindi le regole
  limitano i risultati (inizio ≥ 0, durata minima, scala della velocity).
- **F1.14** **Fatto il 2026-11-06 (ADR-0028 Accepted):** il proprietario ha approvato Q1–Q11 (soglia
  1/32 in tempo musicale con variante in ms; modo "solo esecuzione" come scelta consapevole; per la
  velocity il contrario: di default solo esecuzione, a scelta anche lo spartito). Diviso in F1.14b e
  F1.14c, con una PR unica alla fine.
- **F1.14b** **Fatto il 2026-11-06:** prima del codice il proprietario ha approvato T1–T7, ora
  ADR-0028 §10 (rifiutati oltre la soglia le teste in cui arriva una legatura e le note di gruppo
  irregolare; voci per passaggio lungo le catene come N8; la chiave distingue già le copie %; le
  voci delle note cancellate tolte dall'editor dopo ogni comando; millisecondi esatti tranne nei
  cambi graduali; una voce cambiata segna la cella della nota). Moduli `tolerance`, `pass_offsets`,
  `daw_command` di `core-model`; voci per passaggio nelle note suonate. Sulla partitura pesante un
  aggiornamento del trascinamento DAW ≈ 23 000 istruzioni; esecuzione completa +1,0%, aggiornamento
  di una nota +1,9%.
- **F1.14c** **Fatto il 2026-11-06:** prima del codice il proprietario ha approvato U1–U9, ora
  ADR-0028 §11 (il fattore delle regole passato da chi chiama, così il residuo è esatto; la stessa
  soglia per la durata, minimo un passo di griglia; la catena riscritta riusa gli ID dei pezzi;
  durate oltre la stanghetta ammesse; "sposta comunque" come `MoveMode::SplitAtBarlines`; T2
  confermato; una testa legata da prima si può ridimensionare; legature di portamento e
  abbellimenti `After` seguono la fine). `ResizePlayed` ≈ 74 000 istruzioni per aggiornamento sulla
  partitura pesante. F1.14 completo (PR #23).
- **F1.14** (testo originale): ❓ **Decisione:** valore di default della soglia (proposta di ADR-0004: 1/32) e se
  offrire da subito anche la variante in millisecondi. Da F1.12 (ADR-0025 §12 P6): qui entra nel
  modello la tabella degli scostamenti per singolo passaggio (ADR-0024 §10), con chiave (nota,
  indice di passaggio), con le sue modifiche elementari e il comando che la scrive; cancellare una
  nota ne cancella le voci.
- **F1.15** Candidati da confrontare con i tipi veri: testo strutturato (JSON, RON o simili,
  leggibile e confrontabile con git) eventualmente dentro un contenitore (zip o cartella) per i
  media. Criteri ADR-0010: robustezza, tempo di caricamento, confrontabilità, dimensione,
  facilità di migrazione, percorsi multipiattaforma. Rifiuto dei file "più nuovi" con errore
  tipizzato; politica sui campi sconosciuti. ❓ **Decisioni:** formato, contenitore, uso di
  `serde` (dipendenza da valutare), estensione del file (`.orchestra`? ❓). Da F1.08: un tetto al
  numero di tracce all'apertura di un file (righi e voci ce l'hanno già), e se rifiutare i cambi di
  metro e di tempo oltre l'ultima battuta (oggi nessuno lo controlla; vale anche per i comandi di
  F1.11).
  **Fatto il 2026-11-06 (ADR-0029 Accepted, D10 chiusa):** una prova in `spikes/fileformat/`
  sulle vere partiture normale e pesante (JSON compatto: 100 battute lette in ≈ 3 ms, la pesante in
  ≈ 100 ms; RON 3–5 volte più lento e senza migrazioni possibili sul suo albero; binario non
  confrontabile). Il proprietario ha approvato S1–S14: JSON con `serde`/`serde_json` solo in `io`;
  nella versione 1 un solo file JSON non compresso (la compressione potrà arrivare come versione
  nuova; audio e video accanto al file, mai dentro); un record per riga, scrittura deterministica;
  schema del file separato dal modello, caricamento con `Document::from_parts` che conserva gli ID e
  verifica tutto; versione come primo campo; frazioni canoniche, niente decimali; caricamento
  rigido (campi sconosciuti rifiutati); al massimo 1 024 tracce e 1 GiB; regola 13 contro i cambi di
  metro oltre l'ultima battuta; migrazioni sull'albero di `serde_json`; estensione `.orchestra`.
  Due precisazioni del proprietario: il lettore della versione 1 riconosce già zip e gzip come
  "fatto con un Orchestra più nuovo" (S5); si omettono solo le assenze strutturali, le impostazioni
  dell'utente si scrivono sempre (S6). Diviso in F1.15b e F1.15c, con una PR unica alla fine.
- **F1.15b** Implementa ADR-0029 S1–S10 e S12–S13 tranne i file golden: schema `io::project::v1`
  con il formattatore "un record per riga", API di lettura e `Document::from_parts` in
  `core-model`, `Display`/`FromStr` di `Rational` in `core-time`, regola 13 di `validate` e la
  verifica nel test di proprietà dei comandi, limiti, salvataggio sicuro (da provare anche su
  Windows in CI), test di andata e ritorno su documenti da sequenze casuali di comandi, test di
  robustezza (mai un panic), benchmark di salvataggio e caricamento, misura della dimensione del
  binario. Diviso in due parti (proprietario, 2026-11-06).
  **Parte 1 fatta il 2026-11-06:** prima del codice il proprietario ha approvato L1–L8, ora in
  ADR-0029 ("Precisions L1–L8"): `from_raw` su ogni tipo di ID e costruttori pubblici dei valori
  foglia; `DocumentParts` con `to_parts` e `from_parts`, che ripete la descrizione attraverso il
  builder con gli ID salvati (stesse verifiche del builder), controlla ID unici ed emessi e
  rifiuta gli elenchi fuori ordine; `MAX_TRACKS = 1024`; regola 13; `Display`/`FromStr` di
  `Rational`. Andata e ritorno verificata dopo ogni passo dei test di proprietà; 17 bug iniettati
  presi. Sulla partitura pesante `from_parts` ≈ 882 milioni di istruzioni, sulla normale ≈ 29
  milioni. Il test di proprietà dei comandi ha trovato un bug già presente del cambio di metro in
  `Rewrite` dopo una battuta libera (F1.11c): il proprietario ha scelto di ripristinare il metro
  precedente dopo la battuta libera, su un branch di correzione separato.
  **Parte 2:** il lato `io`: schema `io::project::v1` con il formattatore "un record per riga",
  lettura della versione prima del resto (con le firme zip e gzip), caricamento rigido, limite di
  1 GiB, salvataggio sicuro (provato anche su Windows in CI), test di andata e ritorno e di
  robustezza, benchmark di salvataggio e caricamento, misura della dimensione del binario.
  **Parte 2 fatta il 2026-11-06:** prima del codice il proprietario ha approvato I1–I10, ora in
  ADR-0029 ("Precisions I1–I10"): file diviso per proprietario, stringhe compatte solo per ciò che
  compare per nota, battute per ID anche nella mappa dei metri, API `save`/`load`/`to_bytes`/
  `from_bytes`, errori con riga e colonna, un record per riga. Modulo `project` di `orchestra-io`
  (codici di testo rigidi, schema serde, conversione, formattatore, intestazione), salvataggio
  sicuro con il primo modulo `platform/`; `serde` e `serde_json` nel workspace. Andata e ritorno
  byte per byte su un documento con ogni tipo di oggetto e sulle partiture normale e pesante,
  troncamenti e corruzioni senza panico, comandi casuali; 7 bug iniettati presi. Sulla macchina di
  sviluppo: 100 battute salvate in 5,5 ms e caricate in 11 ms (0,84 MB); la partitura pesante in
  168 e 396 ms (25,4 MB). Binario +0,6 MB. F1.15b completo.
- **F1.15c** Implementa ADR-0029 S11–S12: i file golden della versione 1 (uno per tipo di oggetto e
  uno con tutto), mai rigenerati; la catena delle migrazioni sull'albero, provata con una
  migrazione `v1 → v2` solo di test; poi la PR di tutto F1.15.
  **Fatto il 2026-11-06 (PR #25):** 15 file golden in `crates/io/tests/golden/v1/` (uno per tipo di
  oggetto salvato, un contatore esaurito, uno con tutto), costruiti anche da codice e confrontati
  con il documento e byte per byte; scritti una volta da un test ignorato che non sovrascrive mai;
  ogni troncamento rifiutato, JSON casuale senza panico. Catena delle migrazioni sull'albero JSON
  (vuota, provata con una catena di prova), `LoadError::Migration`. **Fatto dal proprietario il
  2026-11-07:** revisione a occhio dei file golden (ADR-0029 S12), nessun problema. F1.15 completo.
- **F1.16** La partitura di riferimento (100 battute × 10 righi) sarà riusata in F2 per il
  layout e in F3 per l'audio: si genera da codice, non si scrive a mano. Si parte dal generatore
  deterministico di `spikes/model/src/lib.rs` (partitura normale: 8 690 note; pesante: 255 776).
  Da F1.11b: il generatore riusabile sostituirà `crates/core-model/tests/common/score.rs`, oggi
  condiviso dal test della memoria, dal test della cronologia e dai benchmark dell'editor.
  **Deciso il 2026-11-07:** il generatore va in un crate nuovo solo per i test,
  `orchestra-test-scores` (ADR-0031, opzione B: ADR-0016 §6 vieta a `test-support` di dipendere da
  crate del workspace), con due preset: "plain" (l'attuale, documenti identici, così i benchmark
  esistenti restano confrontabili) in F1.16 e "full" in F1.16b. I benchmark di fase contano
  istruzioni; la misura in secondi dell'apertura resta in F2.23. Il "comando di prova" della tappa
  M1 si fa in F1.17.
  **F1.16 fatto il 2026-11-07 (PR #27):** il preset "plain" produce documenti identici a quelli
  di prima (impronte dei byte salvati uguali a quelle di `main`, fissate in
  `crates/test-scores/tests/plain_fingerprint.rs`; benchmark senza regressioni). **Per F1.16b:**
  un buon punto di partenza per il preset "full" è `crates/io/tests/common/everything.rs`, il
  documento con ogni tipo di oggetto usato dai file golden.
  **Scelte del 2026-11-07 per F1.16b/F1.16c:** partitura **plausibile** (sezioni con forma, frequenze
  realistiche) e non copertura densa; un test verifica che ogni tipo di oggetto di `everything.rs`
  compaia almeno una volta. Organico vero: 10 righi (pianoforte, flauto, oboe, clarinetto in Si♭,
  corno in Fa, violini I e II, viola, violoncello) e un'orchestra da 30 righi per la taglia pesante.
  Il preset "full" non è un file golden (può cambiare di proposito, ADR-0031 §7). I benchmark di
  fase stanno in `crates/test-scores/benches/phase.rs`; se il job dei benchmark si allunga troppo,
  la taglia pesante resta solo per l'apertura.
  **F1.16b fatto il 2026-11-07 (PR #29):** preset "full" in `crates/test-scores/src/full/` (piano del
  movimento, organico, note, segni); copertura di ogni tipo di oggetto di `everything.rs` (meno le tre
  eccezioni approvate: numerazione con lettere, ripresa della numerazione, ultima battuta corta), di
  ogni articolazione e ogni ornamento; srotolamento esatto (133 battute suonate per movimento, 1 330
  nella pesante); andata e ritorno; impronte fissate. **Densità realistica** (scelta A del
  proprietario): 3 939 teste di nota nella normale, 77 225 nella pesante, circa metà del "plain", che
  resta il caso denso. Il D.S. al Coda usa `RepeatsAfterJump::Play` perché con `Skip` i movimenti
  successivi perderebbero i ritornelli: osservazione annotata in ROADMAP per i documenti con più
  movimenti.
  **F1.16c fatto il 2026-11-07 (PR #31):** `crates/test-scores/benches/phase.rs` misura in istruzioni
  percorsi completi sul preset "full". Regola approvata dal proprietario: **1 istruzione per
  nanosecondo** sul portatile di riferimento (volutamente pessimista; i tempi veri in F2.23).
  Apertura di 100 battute (byte → documento → srotolamento → note suonate) 86,6 M ≈ 87 ms (budget
  1 s); pesante 2,03 G ≈ 2 s; modifica di una nota del violino I nel ritornello, dalla notazione o
  dalla DAW entro la soglia (comando + aggiornamenti) 0,38–0,49 M ≈ 0,5 ms (budget 50 ms);
  srotolamento 0,38 M; salvataggio 24 M. Una nota del pianoforte costa circa 1,6 M (finestra
  d'aggiornamento più grande). Il job dei benchmark in CI cresce di circa 2,5 minuti. F1.16
  completo; il prossimo passo è F1.18.

**"Primo ascolto" anticipato (approvato il 2026-10-30, D11):**
**F1.18:** esportazione **MIDI file** (crate `io`) degli eventi
di F1.13, così il proprietario può *ascoltare* il risultato del modello con qualunque lettore
già alla fine della Fase 1, senza aspettare il motore audio. Costo basso, verifica molto utile
delle regole di esecuzione. Si fa dopo F1.13 e prima della chiusura F1.17 (la tabella elenca i
passi per argomento, non in ordine stretto di esecuzione).

Da F1.13c (ADR-0027 §14): in **F1.18** si sceglie come scrivere il profilo d'attacco nel file MIDI
(MIDI 1.0 ha solo il CC11 per canale, che ne approssima la curva; MIDI 2.0 ha i controller per
nota), ed è il primo momento in cui Claude ricorda al proprietario di **tarare a orecchio** tutti i
tempi e i gradini di §14 (di nuovo con gli strumenti interni di F3).

**Tappa M1** (§7): "motore musicale senza interfaccia".

**F1.17 fatto il 2026-11-08 (PR #35): Fase 1 chiusa, tappa M1 raggiunta.** Il comando di prova è
un esempio di `orchestra-io`: `cargo run -p orchestra-io --example m1 -- CARTELLA [--heavy]
[--notes]`. Crea la partitura di riferimento "full" (normale, o pesante con `--heavy`), la salva
come `m1.orchestra`, la riapre e verifica che sia identica (musica, descrizione, byte), stampa
l'esecuzione srotolata (battute suonate con passaggio, sezione e secondi; note per strumento; ogni
nota con `--notes`) ed esporta `m1.mid`. Strumento per sviluppatori, guide invariate. Prossimo
passo: F2.01.

---

## 4. MEDIO TERMINE

### F2A — Fondamenta dell'interfaccia (25–35 sessioni)

**Obiettivo:** il nostro strato UI (ADR-0012) con temi (ADR-0014), testo, widget accessibili,
menu, dialoghi, screenshot headless. Alla fine c'è una finestra vera con menu, preferenze (tema,
lingua) e un documento vuoto, in 6 lingue, chiara e scura, navigabile da tastiera e da lettore di
schermo.

**Perché è così lunga:** abbiamo scelto di non usare un toolkit. È il prezzo (consapevole) del
controllo completo. Va fatta bene una volta sola.

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F2.01 | **Verifica e conferma dei mattoni** (ADR-0012 tabella): versioni, licenze, dimensioni di `winit`, `softbuffer`, `tiny-skia`, `skrifa`, `harfrust`, `accesskit`, `rfd`, `muda`; emendamento all'ADR | ✅ ADR-0036 | 1 |
| F2.02a | **Sistema dei temi** (ADR-0014): token semantici, dieci coppie chiaro/scuro incluse, temi personalizzati come modifiche, test WCAG 2.2 AA | ✅ ADR-0037 | 2 |
| F2.02b | **Rilevamento del tema di sistema** in `platform/` dietro un trait (ADR-0014 §5), con i cambi osservati a programma aperto | ✅ ADR-0038 | 1 |
| F2.03 | **Astrazione di disegno**: lista di comandi di disegno, backend `tiny-skia`, ridisegno delle sole aree cambiate; rendering headless su immagine | ✅ ADR-0039 | 2–3 |
| F2.04a | **Finestra, ciclo eventi, input**: `winit` + `softbuffer`, "modificatore primario" astratto, DPI/scala, ridimensionamento | ✅ ADR-0040 | 2 |
| F2.04b | **Tema di sistema su Windows e macOS** con `winit` (ADR-0038 S3) e **cambi di tema seguiti** a programma aperto: la callback del portale Linux portata al ciclo eventi con `EventLoopProxy` (ADR-0040 W3) | ✅ | 1 |
| F2.05 | **`cargo xtask screenshots`** (prima versione, tema scuro, en-US) | ✅ ADR-0041 | 1 |
| F2.06 | **Misura del percorso GPU** (`wgpu` + `vello`) fuori dalla sandbox, con il proprietario; ADR sul renderer GPU | ✅ ADR-0042 | 2–3 |
| F2.06b | **Backend `vello_cpu`** (ADR-0042): `Renderer` su `vello_cpu` con ridisegno delle sole aree cambiate e thread configurabili; collaudo con i test di pixel; benchmark e confronto con `tiny-skia`; poi `tiny-skia` esce e il PNG passa a `png` | ✅ ADR-0043 | 2 |
| F2.07 | **ADR del testo**: font inclusi, shaping, cache dei glifi, misure, a capo, token del testo; Bravura per i simboli musicali | ✅ ADR-0044 | 1 |
| F2.07b | **Testo, realizzazione** (ADR-0044): crate `orchestra-text` (font, shaping, `TextLayout`, a capo, metriche, profili), comando `GlyphRun`, cache dei glifi per `tiny-skia`, scelta della gamma a occhio, scelta fra `icu_segmenter` e il sottoinsieme nostro per l'a capo | ✅ | 2 |
| F2.07c | **Token del testo** (ADR-0044 TX11) nel tema, testo nella scena di riferimento e nel catalogo degli screenshot, budget del fotogramma intero (33 M istruzioni) | ✅ | 1 |
| F2.08 | **ADR: architettura dei widget** — modello ritenuto (retained) o immediato, algoritmo di layout, instradamento degli eventi, focus; nodo AccessKit per ogni widget fin dall'inizio | ✅ ADR-0045 | 2 |
| F2.09 | **Widget di base**: etichetta, pulsante, casella, interruttore, cursore, area scorrevole, divisore di pannelli | ✅ (F2.09a–d) | 3–4 |
| F2.09e | **Forme del puntatore**: un widget dice quale forma vuole sotto il puntatore (frecce di ridimensionamento, testo, mano…), la finestra la imposta con `winit`; serve al divisore, poi al campo di testo e alla barra del titolo | ✅ | 0,5 |
| F2.09f | **Etichette accorciate con i puntini** quando il testo non entra nella larghezza ricevuta (aperto dalla correzione del ritaglio, PR #76): regola di accorciamento, testo completo per le tecnologie assistive | ✅ PR #80 | 0,5 |
| F2.10 | **Campo di testo**: modifica, selezione, appunti, IME, undo interno al campo | ✅ (F2.10a–c) | 3 |
| F2.10a | **ADR del campo di testo** (posizioni e grafemi, tasti di ogni piattaforma, mouse, eventi di testo, IME, undo locale e undo del documento, cursore, selezione, accessibilità) e **misura del crate degli appunti** | ✅ ADR-0047 | 0,5 |
| F2.10b | **Campo di testo senza appunti né IME**: modifica, cursore lampeggiante, selezione da tastiera e mouse, forma `Text`, scorrimento interno, undo locale, accessibilità, benchmark | ✅ (F2.10b1–b3) | 2 |
| F2.10b1 | **Nucleo di modifica, senza display**: confini di grafemi e parole, `caret_x` e `hit_test`, `InputEvent::Text`, tabelle dei tasti delle tre piattaforme, `TextEditor`, undo locale, test di proprietà e "non alloca" | ✅ | 0,5 |
| F2.10b2 | **Il widget**: disegno, selezione in `on-selection`, segnaposto, cursore lampeggiante con la sveglia a tempo, mouse (doppio e triplo clic), forma `Text`, scorrimento interno, conferma ed Esc, benchmark, il campo "Nome traccia" nell'anteprima | ✅ | 1 |
| F2.10b3 | **Accessibilità del campo**: nodo `TextInput` con il figlio `TextRun` (identificativo con il bit alto riservato, precisazione di ADR-0045), azioni `SetValue` di testo, `ReplaceSelectedText`, `SetTextSelection` | ✅ PR #77 | 0,5 |
| F2.10c | **Appunti e IME**: `arboard` dietro un trait, composizione IME, prove a mano su X11 e Wayland | ✅ (F2.10c1–c2) | 2 |
| F2.10c1 | **Appunti**: trait `ClipboardSource`, appunti in memoria per i test, `arboard` in `platform/`, Taglia, Copia e Incolla nel campo, `deny.toml`, `native-deps.md`, prova a mano su Wayland e su X11 (XWayland) | ✅ PR #79 | 0,5–1 |
| F2.10c2 | **IME**: `InputEvent::Ime`, `Widget::accepts_text`, accensione solo con un campo a fuoco, posizione della finestra dei candidati, preedit sottolineato, regola contro i caratteri doppi, `TextRun` durante il preedit, prove a mano con Fcitx5 su Wayland e X11 | ✅ PR #81 | 1–1,5 |
| F2.11 | **Menu**: barra dei menu disegnata (Linux/Windows), menu contestuali, scorciatoie; `muda` su macOS | ✅ (F2.11a–e) | 2–3 |
| F2.11a | **ADR di azioni, scorciatoie, menu e popup**: registro unico delle azioni, contesti, scorciatoie per piattaforma e personalizzate, tasti fissi, modello unico dei menu, mnemonici, strato dei popup, suggerimenti, menu Modifica sul campo a fuoco | ✅ ADR-0048 | 0,5 |
| F2.11c | **Strato dei popup e suggerimento** al passaggio del puntatore (ADR-0048 AM11, AM14) | ✅ | 0,5–1 |
| F2.11d | **Registro delle azioni, barra dei menu e menu contestuali disegnati** (ADR-0048) | ✅ (F2.11d1–d2) | 1–1,5 |
| F2.11d1 | **Registro delle azioni e scorciatoie**: tasto fisico negli eventi, ricerca nei contesti con i due ripieghi, tasti fissi, scorciatoie dell'utente nell'API, stati, azioni di Modifica sul campo a fuoco, elenco delle azioni del programma con i nomi nei sei cataloghi, Esci e Schermo intero, benchmark | ✅ | 0,5–1 |
| F2.11d2 | **Barra dei menu e menu contestuali disegnati**: modello unico dei menu, tastiera, puntatore, mnemonici nei sei cataloghi, scorciatoie scritte nei menu, accessibilità, benchmark | ✅ (F2.11d2a–b) | 0,5–1 |
| F2.11d2a | **Menu contestuali**: modello unico dei menu, menu disegnati (tastiera, puntatore, sottomenu), menu contestuale del campo di testo, scorciatoie scritte nello stile della piattaforma e tradotte, puntini, accessibilità dei menu, benchmark | ✅ PR #85 | 0,5–1 |
| F2.11d2b | **Barra dei menu disegnata e mnemonici**: F10, Alt da solo, Alt+lettera, frecce tra i menu, passaggio tra i titoli col puntatore, mnemonici nei sei cataloghi con il test di unicità, sottolineatura con Alt, `access_key`, la barra nella finestra, screenshot, capitolo delle guide | ✅ PR #86 | 0,5–1 |
| F2.11e | **`muda` su macOS**: lo stesso modello dei menu, ruoli nel menu dell'app, misura di dimensione e compilazione in CI (ADR-0048 AM9, ADR-0036 B5) | ✅ (F2.11e1–e2) | 0,5–1 |
| F2.11e1 | **Descrizione e `muda`**: il menu di sistema descritto dal modello unico e provato su ogni piattaforma, `muda` dietro `SystemMenuHost`, voci con ruolo nel menu dell'app, scelte che tornano come azioni, stati aggiornati, test in CI su macOS, misura di dimensione e compilazione | ✅ PR #87 | 0,5 |
| F2.11e2 | **Voci di sistema di macOS**: nel menu dell'app Servizi, Nascondi, Nascondi altri, Mostra tutto; il menu Finestra con le voci del sistema; i testi nei sei cataloghi con la ricerca terminologica | ✅ PR #88 | 0,5 |
| F2.11b | **Barra del titolo nostra** al posto delle decorazioni di `winit` su Wayland (ADR-0036 B6): ADR su dove usarla (solo Linux, o ovunque con i pulsanti nativi su macOS), trascinamento, ridimensionamento, doppio clic, temi, accessibilità | ✅ (F2.11b1–b3) | 1,5–2,5 |
| F2.11b1 | **ADR della barra del titolo**: ricerca, schema TB1–TB13, scelte del proprietario | ✅ ADR-0049 | 0,5 |
| F2.11b2 | **Sonda, barra e pulsanti** (ADR-0049 TB1–TB6, TB8–TB10): sonda delle decorazioni con la sua misura, finestra senza decorazioni, `sctk-adwaita` fuori, barra con menu, titolo e pulsanti, trascinamento, doppio clic, menu della finestra, schermo intero, accessibilità, testi nei sei cataloghi | ✅ | 1 |
| F2.11b3 | **Bordi e disposizione dei pulsanti** (ADR-0049 TB4, TB7, TB11, TB12): fascia di ridimensionamento e angoli con le forme del puntatore, bordo, `button-layout` dal portale, benchmark, screenshot e capitolo delle guide, prove a mano su GNOME, KDE Wayland e X11 | ✅ | 0,5–1 |
| F2.12 | **Dialoghi**: file nativi (`rfd`), finestre modali nostre, finestra **Preferenze** (tema, lingua, opzioni di riproduzione) | ✅ (F2.12a–c) | 2–3 |
| F2.12a1 | **ADR delle finestre di dialogo, del file delle impostazioni e delle Preferenze**: livelli modali nella finestra, velo `scrim`, ordine dei pulsanti, `rfd` 0.18 asincrono, Nuovo/Apri/Salva collegati, file JSON con versione e lettura tollerante, cartella per piattaforma, modifiche applicate subito, sezioni, Informazioni su | ✅ ADR-0050 | 0,5 |
| F2.12a2 | **File delle impostazioni** (ADR-0050 DG6–DG7): schema in `io`, lettura tollerante, file di una versione più nuova mai sovrascritto, migrazioni e file golden, cartella per piattaforma, scrittura ritardata, conversione in `app`, benchmark | ✅ | 1 |
| F2.12a3 | **Finestre di dialogo nostre** (DG1–DG3, DG10): livello nella pila dei popup, token `scrim` nelle dieci coppie, pulsanti nell'ordine della piattaforma, domande ed errori, accessibilità, **Informazioni su Orchestra** con il logo, testi nei sei cataloghi | ✅ (F2.12a3a–b) | 1,5–2 |
| F2.12a3a | **Finestre di dialogo**: livello nella pila dei popup, cornice d'accento (token `dialog-frame`, niente velo), pulsanti nell'ordine del sistema, domande ed errori, tastiera e fuoco, accessibilità, testi *OK / Annulla / Chiudi* | ✅ | 1 |
| F2.12a3b | **Informazioni su Orchestra**: azione `help.about`, convertitore nostro dei tracciati del logo, la finestra con versione, licenza, link e licenze dei font; screenshot e capitolo "Finestre di dialogo" delle guide | ✅ PR #95 | 0,5–1 |
| F2.12a4 | **Preferenze** (DG8–DG9): sezioni Aspetto, Lingua, Riproduzione, Tastiera; modifiche applicate subito; `set_theme` con il modo scelto a mano; lampeggio, modificatore fine, valori di riproduzione; nomi delle coppie; screenshot e capitolo delle guide | ✅ (F2.12a4a–b) | 1–1,5 |
| F2.12a4a | **Struttura e Aspetto**: tema che cambia mentre il programma gira (`WindowRequest::SetTheme`), `run` con l'app in prestito e file delle impostazioni nella dimostrazione, menu a tendina, gruppo di opzioni, elenco, finestra di dialogo grande, lampeggio del cursore, sezione Aspetto, nomi delle coppie nei sei cataloghi | ✅ PR #96 | 1 |
| F2.12a4b | **Lingua, Riproduzione, Tastiera**: le tre sezioni, scorciatoie salvate applicate al registro, lingua e modificatore fine letti dal file, screenshot e capitolo delle guide | ✅ (F2.12a4b1–b2) | 0,5–1 |
| F2.12a4b1 | **Lingua e Tastiera**: le due sezioni, modificatore fine scelto dall'utente, impostazioni salvate applicate all'avvio (lampeggio, modificatore, scorciatoie), lingua dei testi dal file, capitolo "Preferenze" delle guide | ✅ PR #97 | 0,5–1 |
| F2.12a4b2 | **Riproduzione**: i valori di ADR-0027 §14–§15 come configurazione del crate `playback`, nomi stabili nel file, la sezione con i controlli e *Ripristina predefiniti*; precisioni di ADR-0027 | ✅ PR #98 | 1 |
| F2.12a5 | **Scelta dei file e progetto aperto** (DG4–DG5): `rfd` 0.18 rimisurato, finestra di scelta asincrona con il livello che blocca, errore senza portale; Nuovo, Apri, Salva, Salva con nome, titolo con il segno di modifica, "Salvare le modifiche?", errori tradotti; guide | ✅ (F2.12a5a–b) | 1–1,5 |
| F2.12a5a | **Finestra di scelta dei file** (DG4): `rfd` 0.18 rimisurato con la funzionalità `wayland`, scelta asincrona con la finestra principale come genitore, livello che blocca, controllo del portale ed errore senza portale, filtro e titoli nei sei cataloghi, *Apri…* e *Salva con nome…* aprono la scelta; paragrafo delle guide | ✅ PR #99 | 0,5–1 |
| F2.12a5b | **Progetto aperto** (DG5): contenuto di Nuovo, Nuovo, Apri, Salva, Salva con nome, titolo con il segno di modifica, "Salvare le modifiche?", errori tradotti, screenshot e guide | ✅ PR #100 | 0,5–1 |
| F2.12c | **Editor delle scorciatoie** (nelle Preferenze): ricerca dei comandi, nuova assegnazione, avviso dei conflitti, ripristino delle predefinite, importazione ed esportazione | ✅ (F2.12c1–c2) | 1–2 |
| F2.12c1 | **L'editor** (sezione Tastiera): elenco dei comandi con le scorciatoie, ricerca, cattura della scorciatoia, tasti fissi rifiutati, conflitti con *Riassegna*, rimozione, ripristino di uno o di tutti, salvataggio immediato; testi, screenshot e guide | ✅ PR #101 | 1–1,5 |
| F2.12c2 | **Importazione ed esportazione** di un file di scorciatoie: formato da decidere, finestre di scelta dei file, conflitti e azioni sconosciute all'importazione; testi e guide | ✅ PR #102 | 0,5 |
| F2.12b | **Editor dei temi** (ADR-0037 T7–T8): ogni token di colore e di forma, anteprima dal vivo, avvisi di contrasto (mai blocchi), ripristino del valore del tema di partenza, importazione ed esportazione di un tema | ✅ (F2.12b1–b3) | 3 |
| F2.12b1 | **Temi personalizzati e colori**: duplica, rinomina, elimina; ogni token di colore della metà mostrata con anteprima dal vivo e *Ripristina*; avvisi di leggibilità; testi, screenshot e guide | ✅ PR #103 | 1 |
| F2.12b2 | **Forme, testo, file**: token di forma e di testo (con la reimpaginazione di ADR-0044 TX9), importazione ed esportazione di un tema | ✅ (F2.12b2a–b) | 1–1,5 |
| F2.12b2a | **Testo, forme, densità** nell'editor: dimensione del testo in percentuale (85–150%), famiglie di interfaccia, numeri e codice, sei forme con limiti sicuri, densità; uguali nelle due metà; testi, screenshot e guide | ✅ PR #104 | 0,5–1 |
| F2.12b2b | **File dei temi**: ADR nuovo (`.orchestra-theme`, JSON con versione, un tema), *Importa…* ed *Esporta…*, nome reso unico, voci sconosciute riportate, file golden | ✅ PR #105 | 0,5 |
| F2.12b3 | **Selettore visivo dei colori**: scegliere un colore senza scriverne il codice (area colore e tonalità, trascinamento, tastiera, accessibilità), accanto al campo `#rrggbb` | ✅ (F2.12b3a–b) | 1–1,5 |
| F2.12b3a | **Il widget** `ColorPicker` in `orchestra-ui`: quadrato chiarezza/intensità, striscia della tinta, trasparenza solo se serve, campioni prima/adesso, disegnati come immagini; trascinamento, tastiera con regolazione fine, accessibilità; test e misure | ✅ PR #106 | 0,5–1 |
| F2.12b3b | **Nell'editor dei temi**: il campione apre il selettore dentro l'elenco sotto la riga (variante B), anteprima dal vivo, *Esc* annulla, *Invio* o un nuovo clic sul campione confermano; testi, screenshot, guide | ✅ PR #107 | 0,5 |
| F2.13 | **i18n a runtime**: cambio lingua senza riavvio, rilevamento della lingua di sistema | ✅ ADR-0053, PR #108 | 1 |
| F2.14 | **Salvataggio automatico e recupero dopo un crash** (collegato al file di progetto; da F2.12a5b: lettura e scrittura del progetto su un thread di lavoro) | ✅ ADR-0054, PR #109–#112 | 1–2 |
| F2.14a | **Thread di lavoro dei progetti** (ADR-0054 AR1): apertura e salvataggio manuale fuori dal thread dell'interfaccia, fotografia del documento con la sua revisione, strato di blocco e puntatore *attesa*, chiusura che aspetta la scrittura; benchmark della fotografia | ✅ | 0,5–1 |
| F2.14b | **Salvataggio automatico e recupero** (ADR-0054 AR2–AR7): cartella di recupero, sessione con lucchetto, formato della descrizione con file golden, timer (2 minuti, 1–60, nelle Preferenze), domanda all'avvio *Recupera / Scarta / Più tardi*, avviso del primo fallimento; test con un processo ucciso davvero; testi, guide | ✅ (F2.14b1, F2.14b2a–b) | 1–2 |
| F2.14b1 | **Il motore, senza interfaccia** (ADR-0054 AR2–AR5, AR7): cartella di recupero per sistema, sessione con lucchetto, copia e descrizione (formato nuovo con file golden), scansione delle sessioni bloccate, impostazioni versione 2 con la migrazione, timer, lavori sul thread di lavoro dei progetti, test con un processo ucciso davvero, benchmark | ✅ | 1 |
| F2.14b2a | **La domanda all'avvio** (ADR-0054 AR6, AQ7): *Recupera / Scarta / Più tardi* con l'età della copia, copia illeggibile, originale salvato dopo la copia, progetto recuperato modificato, *Scarta* non riuscito, testi nelle sei lingue con ricerca terminologica, screenshot, guide, esempio `crash` e prova a mano | ✅ PR #111 | 0,5–1 |
| F2.14b2b | **Il resto dell'interfaccia** (ADR-0054 AR2, AR4, AR7): finestra del primo fallimento, avviso "cartella non disponibile", sezione *Salvataggio* nelle Preferenze, testi, screenshot rimanenti, chiusura delle guide | ✅ PR #112 | 0,5–1 |
| F2.15 | **Chiusura fase**: guide (primi capitoli con screenshot), documentazione, PR | ✅ PR #113 | 1–2 |

- **F2.01** **Fatto il 2026-11-09 (ADR-0036 Accepted):** prima di partire il proprietario ha
  approvato un ADR nuovo invece di modificare ADR-0012, solo `skrifa` (niente `ttf-parser`), appunti
  e tema di sistema rimandati ai loro passi, librerie native registrate subito. La prova
  `spikes/gui-blocks` mette tutti i mattoni in un binario: 9,6 MB senza simboli (1,5 MB di font),
  163 crate su Linux, 213 s di compilazione da zero; AccessKit da solo +3,2 MB, +69 crate, +76 s.
  `rfd` 0.17 (libdbus-1 caricata con dlopen) preferito alla 0.16 (`ashpd`/`zbus`, +0,9 MB); `muda`
  solo su macOS; le versioni doppie (quasi tutte da `winit` 0.30) vanno in `deny.toml` con la loro
  uscita, nel passo che le porta; prime voci in `docs/native-deps.md`. Il proprietario ha provato
  la finestra sul suo desktop. Decorazioni di `winit` su Wayland per ora, poi la nostra barra del
  titolo in F2.11b (proprietario).
- **F2.02a** **Fatto il 2026-11-10 (ADR-0037 Accepted, emenda ADR-0014 §1, §3, §7):** il
  proprietario ha visto dieci proposte (pagina di confronto "Temi di Orchestra": tre in bianco e
  nero puri, sette diverse) e ha scelto di **tenerle tutte** come scelta dell'utente, con **Studio**
  predefinito e la personalizzazione di ogni dettaglio. L'impostazione è coppia + modo (*Sistema*
  predefinito); senza risposta dal sistema si usa lo **scuro** (T9, proprietario). 24 token di
  colore e 5 di forma (angoli e linee per coppia, anello di focus 2 px, ombra), 31 coppie WCAG;
  temi personalizzati come tema di partenza + modifiche, con avviso e mai blocco sotto le soglie.
  Modulo `theme` di `orchestra-ui`, nessuna dipendenza nuova. Nello stesso passo, con l'ok del
  proprietario, corretti nelle guide i testi in ambra e in verde sotto WCAG (numeri dei capitoli,
  "Figura N", etichette dei riquadri).
- **F2.02b** **Fatto il 2026-11-10 (ADR-0038 Accepted):** prima di partire il proprietario ha
  chiesto di verificare i candidati, misurati nello spike `gui-blocks`. Su Linux il nostro codice
  su `zbus` 5.19 (la versione di AccessKit: nessun crate in più accanto a lui); libdbus-1 caricata a
  runtime scartata (circa 600 righe di `unsafe`), `dark-light` scartato (su macOS controlla ogni
  secondo). Windows e macOS con `winit` in F2.04, fino ad allora scuro (T9). Il proprietario ha
  provato la lettura sul suo desktop (il portale manda ogni cambio tre volte: si scartano le
  ripetizioni) e ha scelto: lo 0 del portale ("nessuna preferenza", lo stile chiaro predefinito di
  GNOME) vale **chiaro**; la prima lettura aspetta **al massimo 250 ms**. Durante il lavoro
  `cargo deny` ha segnalato tre crate di zbus 5 come non più mantenuti (RUSTSEC-2026-0370/0371/0372,
  non vulnerabilità): ignorati come fa AccessKit, finché AccessKit non passa a zbus 6 (S7,
  proprietario); `syn` 2 in `skip` come prevedeva ADR-0036 B7.
- **F2.03** **Fatto il 2026-11-10 (ADR-0039 Accepted):** il proprietario ha scelto una lista piatta
  divisa in segmenti, i token del tema nei comandi, l'ombra analitica subito e niente PNG prima di
  F2.05. Modulo `draw` di `orchestra-ui`, `tiny-skia` 0.12 entra nel workspace (7 crate piccoli).
  Misurando, l'ombra ha avuto bisogno di 12 campioni invece di 4 (errore massimo 0,84 gradini a
  8 bit invece di 3,5), più la formula esatta per i rettangoli: D6 emendato con l'ok del
  proprietario. Benchmark sulla scena di riferimento: modificare una nota 0,55 M istruzioni,
  fotogramma intero 84,6 M contro un budget di 33 M, l'86 % per le teste di nota disegnate come
  tracciati al posto dei glifi.
- **F2.04a** **Fatto il 2026-11-10 (ADR-0040 Accepted):** il proprietario ha diviso F2.04 in due,
  ha approvato la struttura (fotogrammi su richiesta, il nostro fotogramma completo, i nostri eventi
  di input con il modificatore primario astratto), l'ordine di ADR-0036 B9 provato ora con un punto
  d'aggancio vuoto e una finestra di prova (`cargo run -p orchestra-app`). Provandola su KDE Plasma
  (Wayland e X11) ha trovato tre errori, tutti corretti con un test: pixel di bordo sbagliati nel
  ridisegno parziale (l'area d'appoggio ora contiene i tracciati interi), la lentezza che quella
  prima correzione aveva causato (ombre calcolate solo dove serve, formula esatta lontano dagli
  angoli: 0,5 ms a movimento del puntatore), e la finestra nera su X11 dopo averla riaperta (copia
  intera dopo `Occluded(false)`). `tiny-skia` riportato al requisito caret (ADR-0036 B1).
- **F2.05** Da ADR-0039 D8: scrittura PNG con la feature `png-format` di `tiny-skia`, e il
  doppione di `miniz_oxide` in `skip` di `deny.toml` come prevede ADR-0036 B7.
  **Fatto il 2026-11-11 (PR #61, ADR-0041 Accepted):** il proprietario ha approvato S1–S8 e ha
  scelto la **metà scura di Studio** per gli screenshot (emenda ADR-0014 §7 e ADR-0037 T10). Un
  binario per sviluppatori, `orchestra-screenshots`, mai distribuito, disegna il catalogo di scene
  `SCENES` della libreria di `orchestra-app` a scala 2; i PNG vanno in `dist/screenshots/`, non si
  committano mai e `cargo xtask guides` li ricrea ogni volta (artefatto `screenshots` nella CI).
  Generati su Linux, controllati in memoria sulle tre piattaforme, niente immagini di riferimento.
  La finestra di prova non entra nelle guide (S7).
- **F2.04b** **Fatto il 2026-11-10 (PR #60, nessun ADR nuovo):** come previsto da ADR-0038 S3 e
  ADR-0040 W3. Il proprietario ha approvato **una sola strada** per i cambi su tutte le
  piattaforme: su Windows e macOS una sorgente **alimentata dal ciclo eventi** (`system_theme()`
  prima della finestra, il tema della finestra subito dopo, poi ogni `ThemeChanged`) con lo stesso
  `Reporter` del portale; la callback manda il nostro evento con `EventLoopProxy` e la finestra
  ridisegna tutto solo quando la metà della coppia cambia. API: `WindowOptions` riceve coppia e
  modo, `system_appearance_source()` diventa privata del crate. AccessKit usa ancora zbus 5.19:
  restano le eccezioni di ADR-0038 S7. Il proprietario l'ha provato su KDE Plasma (Wayland e X11):
  un rallentamento percepito, confrontato con `main` sulla stessa build, è risultato identico.
  Windows e macOS solo nella CI (ADR-0040 W9). Il colore della barra del titolo con un modo
  forzato è rimandato (nota in F2.12).
- **F2.06** viene presto apposta: è il rischio aperto più grosso della UI (la sandbox non ha GPU).
  Richiede che il proprietario esegua i test sul proprio schermo.
  **Fatto il 2026-11-11 (ADR-0042 Accepted):** il proprietario ha approvato G1–G8 con tutti e
  quattro i candidati e ha chiesto anche la misura a 4K. Lo spike `spikes/gpu-render` disegna la
  scena di riferimento con `tiny-skia` (il nostro `CpuRenderer`), `vello_cpu`, `vello` e
  `vello_hybrid`, a 1920 × 1080 e 3840 × 2160. La macchina di sviluppo è un Intel N150, più debole
  del riferimento; le misure GPU vanno prese fuori dalla sandbox (dentro c'è solo Vulkan
  software). A 1080p la GPU non batte `vello_cpu` su 3 thread (7 ms a fotogramma intero); a 4K
  `tiny-skia` scende a 68 ms, `vello_cpu` resta a 16 ms; `vello` su GL è il più veloce a 4K ma parte
  in 4,4 s a cache fredda. Prova a occhio del proprietario: `vello_cpu` il più fluido (≈ 105 fps),
  `vello_hybrid` un po' a scatti. Scelta **B** con i punti 1–6: niente GPU per ora, `vello_cpu`
  dietro la nostra lista di disegno con segmenti e ridisegno parziale (F2.06b), un core sempre
  libero per l'audio, GPU da rimisurare con lo stesso spike alle condizioni di ADR-0042 R2.
- **F2.06b** **Fatto il 2026-11-11 (PR #63, ADR-0043 Accepted, sostituisce ADR-0042 R1, R3, R5,
  R6):** il backend `vello_cpu` è stato scritto e ha passato i test di pixel, ma misurandolo nel
  prodotto si è visto che il confronto dello spike era falsato: `tiny-skia` ricalcolava l'ombra del
  pannello a ogni fotogramma. A parità di condizioni `tiny-skia` è veloce quanto `vello_cpu` con la
  precisione delle curve scelta dal proprietario, su un solo thread: **`tiny-skia` resta**,
  `vello_cpu` e i suoi thread escono, niente GPU resta valido (R2), e una regola per confrontare i
  renderer a parità di condizioni (K4). La copertura delle ombre va in cache (32, LRU). Chiudendo il
  passo il proprietario ha visto gli screenshot con e senza ombra e l'ha tenuta (nei temi chiari un
  menu sopra lo spartito si legge peggio senza); ha scartato l'ombra già colorata (13,0 ms, 1,57
  gradini dalla formula) e scelto di riempire l'interno a copertura piena con una tabella per
  canale, miscelando solo la fascia sfumata: fotogramma a 1080p con un dialogo 1400 × 800 da 31,6 a
  7,3 ms (3,8 senza ombra), `draw_shadowed_panel_frame` 17,7 M istruzioni. Il PNG resta con
  `tiny-skia` (ADR-0039 D8).
- **F2.08** **Fatto il 2026-11-12 (ADR-0045 Accepted, D12 chiusa):** dopo lo spike `spikes/widgets`
  (un clic su 198 widget: 0,17 M istruzioni ritenuto contro 27–33 M immediato), widget ritenuti in
  un'arena, layout nostro a due passate (pila, riga, colonna, griglia), eventi con cattura e
  risalita, focus con trappola modale, un nodo AccessKit e un segmento per widget, messaggi tipizzati
  all'applicazione. AccessKit resta su zbus 5.19: le eccezioni di `deny.toml` restano.
- **F2.08** (testo originale) ❓ **Decisioni:** retained vs immediato; layout nostro o crate esistente (es.
  `taffy`, da verificare); crate per gli appunti (es. `arboard`, da verificare) in F2.10.
- **F2.08** Da ADR-0038 S7 (era una nota di F2.04b): quando entra AccessKit, ricontrollare se è
  passato a zbus 6; in quel caso ci passiamo anche noi nello stesso passo e togliamo da
  `deny.toml` le tre eccezioni RustSec e `syn` 2.
- **F2.08** Da ADR-0040 W7: l'adapter di AccessKit si aggancia al punto di preparazione già pronto
  (finestra creata invisibile, preparata, poi mostrata), provato da un test in F2.04a.
- **F2.07b** **Parte 1 fatta il 2026-11-12** (branch `feature/f2-07-text`): il crate
  `orchestra-text` (cinque font inclusi, shaping con `harfrust`, a capo con `icu_segmenter` scelto
  dal proprietario dopo la misura, metriche, profili). Resta la parte 2: il comando `GlyphRun`, la
  cache dei glifi per `tiny-skia`, i test di pixel e di allocazione, gli screenshot per la scelta
  della gamma.
  **Fatto il 2026-11-12 (parte 2):** comando `GlyphRun` con archivio dei glifi per segmento, cache
  dei glifi da 8 MB per `tiny-skia`, ridisegno parziale identico al fotogramma intero byte per byte,
  nessuna allocazione con la cache calda. Contrasto del testo scelto dal proprietario a occhio:
  γ = 1,45 (ADR-0044, precisazioni). Costo misurato: 200 etichette a 1080p ≈ 15,5 M istruzioni con
  la cache calda, quasi tutte nella fusione dei pixel.
- **F2.07b** Da ADR-0043 (che sostituisce ADR-0042 R6): la cache dei glifi si costruisce per
  `tiny-skia`, come previsto prima di ADR-0042.
- **F2.07c** **Fatto il 2026-11-12** (scelte TD1–TD6, ADR-0044 precisazioni): token del testo nel
  tema (famiglie, dimensioni 11–22 px, pesi), `Faces::glyph_box`, scena di riferimento con teste di
  nota di Bravura, nomi degli strumenti e numeri di battuta: registrazione + fotogramma intero
  **18,3 M istruzioni** (budget 33 M rispettato; 84,7 M con i tracciati), modifica di una nota
  0,25 M. La fusione dei pixel non è stata toccata (TD6). La finestra dimostrativa mostra titolo,
  numeri di battuta e teste di nota di Bravura.
- **F2.07c** Da F2.07b (2026-11-12): se il fotogramma della scena di riferimento supera i 33 M
  istruzioni, il primo intervento da valutare è la fusione dei pixel dei glifi (oggi circa 25
  istruzioni a pixel, in virgola mobile), per esempio con l'aritmetica intera, **prima** di aprire
  un ADR sul budget.
- **F2.07c** Da ADR-0039 D10: con i glifi presi da una cache, il benchmark del fotogramma intero
  della scena di riferimento deve rientrare nei 33 M istruzioni (30 fps in software con la regola
  di F1.16c); se non ci rientra, si apre un ADR sul budget.
- **F2.07c** Da ADR-0037: qui si definiscono anche i **token del testo** (carattere fra i font
  inclusi, scala delle dimensioni, pesi), personalizzabili come gli altri.
- **F2.09** Diviso nel briefing del 2026-11-12 in quattro parti: **F2.09a** il nucleo (albero ritenuto,
  layout, instradamento, focus, modali, densità), **F2.09b** AccessKit con etichetta e pulsante,
  **F2.09c** casella, interruttore, cursore e la demo sostituita da un pannello vero, **F2.09d**
  area scorrevole, divisore e il benchmark sui 200 widget. **F2.09a fatto il 2026-11-12** (scelte
  WB1–WB11, precisazioni in ADR-0045: il puntatore risale come la tastiera, uno strato modale blocca
  il puntatore fuori, i valori di densità): un clic su 200 widget 63 000 istruzioni disegno
  compreso (obiettivo 0,5 M), un widget che cresce 116 000, un layout completo 0,86 M; 14 difetti
  iniettati, tutti presi.
- **F2.09b** **Fatto il 2026-11-12** (scelte WC1–WC10, precisazioni in ADR-0045): AccessKit nel
  workspace (`accesskit` 0.25.2, `accesskit_winit` 0.34.2), descrizioni dei widget con tipi nostri,
  aggiornamenti incrementali, azioni di clic e focus, adapter nella finestra; i widget `Label` e
  `Button`. 14 difetti iniettati, tutti presi.
- **F2.09b2** (aggiunto il 2026-11-12, scelta del proprietario dopo la misura) **Fatto:** un clic su
  un pulsante vero costava 2,7 M istruzioni (tre ridisegni da 0,9 M, quasi tutto il riempimento e il
  bordo del rettangolo arrotondato in `tiny-skia`), sopra l'obiettivo di 0,5 M per evento; il
  renderer ora tiene in cache anche la copertura dei rettangoli arrotondati (`MaskCache<K>`, 4 MB,
  precisazione di ADR-0043): 1,12 M per tre ridisegni, 0,37 M per evento. 7 difetti iniettati, tutti
  presi.
- **F2.09c** Da F2.09b: la prova a mano dell'adapter AccessKit con Orca su KDE (proprietario), quando
  la finestra mostra widget veri; nella sandbox non si può (niente schermo).
- **F2.09c2** (aggiunto il 2026-11-12, richiesta del proprietario dopo la prova della demo)
  **Fatto:** convenzioni dei controlli di valore, **ADR-0046 Accepted** (scelte WE1–WE7): rotella
  sotto il puntatore (passo grosso = 2% dell'intervallo), regolazione fine con il modificatore
  primario (Ctrl, ⌘ su macOS), doppio clic al valore predefinito, Maiusc+rotella lasciata
  all'area scorrevole; conteggio dei clic nella finestra e modificatori in ogni evento. Uno scatto
  0,36 M istruzioni; 25 difetti iniettati, 24 presi e uno equivalente (riga superflua tolta).
- **Ogni nuovo controllo di valore** (manopole, fader, parametri dei plugin, campi numerici
  trascinabili) segue l'ADR-0046 V1–V6; i suoi test coprono rotella, regolazione fine e doppio
  clic.
- **F2.09d** Da F2.09a (scelta WB5): i rettangoli dei widget sono in pixel logici della finestra e i
  segmenti si registrano senza trasformazioni; l'area scorrevole deve decidere come spostare i
  figli (una trasformazione con clip per il suo contenuto, rettangoli e test del puntatore nello
  spazio del contenuto).
- **F2.09d** **Fatto il 2026-11-13** (scelte WF1–WF8, precisazioni in ADR-0045, ADR-0043 e
  ADR-0046): `ScrollArea` e `Splitter`. Scelta WF1 "A oggi, B solo se misurato": il contenuto si
  dispone di nuovo allo scostamento nuovo, ogni widget viene registrato dentro il ritaglio dei suoi
  antenati. Prima misura 397 M istruzioni per scatto di rotella su 200 widget veri (una maschera
  grande quanto il fotogramma per ogni segmento ritagliato); ritaglio solo ai widget sul bordo,
  ritagli vuoti scartati e, per scelta del proprietario, la maschera del ritaglio rettangolare
  riusata nel renderer: **17,7 M** (budget 33 M); trascinamento del divisore 19,1 M. Il divisore
  non usa la rotella (eccezione ad ADR-0046 V2); Maiusc+rotella orizzontale solo dove l'area scorre
  in orizzontale. Il clic del benchmark del nucleo +10,3% (costo fisso del ritaglio, accettato con il
  trailer di ADR-0017). 23 difetti iniettati, 21 presi, 2 senza effetti visibili.
- **F2.09** Da ADR-0045: AccessKit (`accesskit` 0.25, `accesskit_winit` 0.34) entra nel workspace
  qui, agganciato al punto di preparazione della finestra (ADR-0040 W7). Obiettivo dai benchmark: un
  evento su un pannello di 200 widget sotto 0,5 M istruzioni, disegno compreso; la finestra
  dimostrativa viene sostituita dai widget veri.
- **F2.09** Da ADR-0037: qui si definisce la **densità** (spaziature compatte o comode) come token
  del tema.
- **F2.09f** **Fatto il 2026-11-15 (PR #80):** `Label` a una riga, `Toggle` e `Button` che
  ricevono meno spazio del loro testo ne disegnano l'inizio seguito da `…` (U+2026), mai fuori dal
  loro spazio; taglio in fondo su un confine di grafema, spazi prima dei puntini tolti, i soli
  puntini e poi nulla alle larghezze minime; la regola in `orchestra-text` (`Shaper::elide`, il
  testo accorciato impaginato di nuovo), `ElidedText` condiviso dai tre controlli, testo intero
  alle tecnologie assistive. Precisazioni WJ1–WJ7 di ADR-0045 e una di ADR-0044. Una riga
  accorciata ≈ 149 000 istruzioni; un movimento del divisore che stringe 80 testi 9,5 M (budget
  33 M); benchmark esistenti invariati. Limiti annotati: solo da sinistra a destra, nessun taglio
  al centro (percorsi dei file), segnaposto del campo non accorciato. Provato a schermo dal
  proprietario il 2026-11-15: tutto a posto.
- **F2.10** Da F2.09d: un campo di testo dentro un'area scorrevole porta in vista il cursore di
  testo con `Widget::scroll_into_view`, che esiste già; i controlli a filo del bordo di un'area
  hanno bisogno di un margine interno per l'anello del fuoco.
- **F2.10a** **Fatto il 2026-11-13 (ADR-0047 Accepted):** offset in byte UTF-8 sui confini dei
  grafemi (`icu_segmenter`, già presente, anche per le parole); una riga sola per ora; i tasti di
  modifica della piattaforma, fissi dentro il campo; undo locale raggruppato per parole e tipo di
  modifica, un solo comando del documento alla conferma; cursore che lampeggia e si ferma dopo
  10 s; appunti misurati sull'app vera e scelti dal proprietario: `arboard` 3.7.0 con
  `wayland-data-control` (+561 KB, nativo su KDE, Sway, Hyprland, COSMIC, niri; XWayland su GNOME,
  che non ha *data-control*). Rimandati e annotati: la selezione primaria di Linux e il campo
  multiriga.
- **F2.10b** Da ADR-0047: `caret_x` e `hit_test` in `orchestra-text`; la sveglia a tempo per il
  lampeggio come precisazione di ADR-0040 W2 (`WindowApp::next_wakeup`); benchmark con il campo nel
  pannello di 200 widget (0,5 M istruzioni per tasto, 0,1 M per lampeggio); test di proprietà sui
  confini dei grafemi e sull'undo.
- **F2.10b2** **Fatto il 2026-11-14 (PR #74):** il widget `TextField`; sveglie a tempo
  (`WindowApp::advance`/`next_wakeup`, `Ui::advance`), segmento sovrapposto per il cursore, forma
  `Text`; nel renderer le forme e i glifi delle cache e i ritagli rettangolari non allargano più il
  ridisegno parziale. Un tasto 0,43 M istruzioni, un lampeggio 68 mila. Precisazioni di ADR-0040,
  ADR-0043, ADR-0045 (WH1–WH4) e ADR-0047 approvate dal proprietario. Provato a schermo dal proprietario
  il 2026-11-14 (ne è nata la correzione del ritaglio, PR #76).
- **F2.10b3** Da F2.10b2: il nodo `TextInput` esiste già (`AccessRole::TextInput`, con nome e
  stato); restano valore, cursore e selezione come `TextRun` e le azioni. L'identificativo del
  figlio usa il bit alto, come il segmento sovrapposto (`WidgetId::overlay_segment`).
- **F2.10b3** **Fatto il 2026-11-15 (PR #77):** AccessKit tiene in un byte gli inizi di parola e
  le lunghezze dei caratteri, quindi una riga è fatta di più `TextRun` da al massimo 255
  caratteri (bit 63, run nei bit 62–48, widget nei bit 47–0) e un grafema oltre i 255 byte è dato
  a pezzi; `AccessInfo::text` e `placeholder`; le tre azioni passano per `TextEditor`, e senza il
  fuoco un testo cambiato è confermato subito (anche per "sostituisci la selezione"); test letti
  con `accesskit_consumer` (solo test). Un tasto con l'aggiornamento di accessibilità 0,47 M
  istruzioni (+8,8%, accettato dal proprietario). Precisazioni WI1–WI4 di ADR-0045 e di ADR-0047.
  Provato a orecchio con Orca sull'app vera dal proprietario il 2026-11-15 (KDE, Wayland): tutto
  a posto.
- **F2.10c1** **Fatto il 2026-11-15 (PR #79):** la finestra crea gli appunti di sistema una volta e li
  consegna all'applicazione (`WindowApp::attach_clipboard`), la `Ui` ne ha di suoi in memoria
  fino ad allora; un Taglia che non riesce a copiare non cancella; errori ignorati, nessun
  messaggio all'utente per ora. Precisazioni di ADR-0040 e ADR-0047. Provato a mano dal
  proprietario il 2026-11-15 con un altro programma, su KDE Wayland e su X11 (XWayland): tutto
  a posto.
- **F2.10c2** Prima di partire va installato Fcitx5 sulla macchina di sviluppo (oggi non c'è
  nessun IME).
  **Fatto il 2026-11-17 (PR #81):** regola (b) senza filtro, dai sorgenti di `winit` 0.30.13 (la
  (a) avrebbe perso i tasti normali su X11 e macOS); scelte D1–D7 del proprietario (tasti al
  metodo di input durante la composizione, composizione al posto della selezione, clic che la
  chiude con un reset, fuoco perso che la butta, accessibilità come si vede, linea da 1 px e da
  2 px sotto il segmento, commit raggruppato come la digitazione). Precisazioni di ADR-0040,
  ADR-0045 e ADR-0047. Aggiornare la composizione costa 0,457 M istruzioni (budget di un tasto
  0,5 M). Provato a mano dal proprietario con Fcitx5 (Pinyin, Mozc) su KDE Wayland e su X11
  (XWayland): tutto a posto. Commit `User-visible: no` (la dimostrazione non è nelle guide).
- **Da F2.10c2, per un passo futuro da collocare con il proprietario:** un **font di riserva**
  per cinese, giapponese e coreano (limite di ADR-0044 TX4): oggi nel campo compaiono quadratini,
  mentre la finestra dei candidati del metodo di input li mostra bene. Da decidere: quale font
  (per esempio un sottoinsieme di Noto Sans CJK), il peso sul binario, se incluso o scaricato.
- **F2.10c** Da F2.10b3: la composizione IME cambia testo e selezione, quindi i `TextRun` del
  campo vanno rimandati anche durante il preedit.
- **F2.10c** Da ADR-0047: `arboard` dietro il trait `ClipboardSource` (le versioni doppie in
  `deny.toml` con la loro uscita); la regola contro i caratteri inseriti due volte con l'IME, decisa
  con le prove a mano su X11 e Wayland (Fcitx5 o IBus) e scritta come precisazione; se su GNOME ci
  sono problemi, la variante `smithay-clipboard` sostituisce `arboard` dietro lo stesso trait.
- **F2.10** Da F2.09e (ADR-0045 WG4): il campo di testo aggiunge la forma `Text` (la barra del
  testo) a `PointerShape` e la sua traduzione verso `winit`, e la risponde con
  `Widget::pointer_shape` sopra il testo modificabile.
- **F2.10** Da ADR-0045 WA8 (parte di D12): qui si sceglie il crate degli appunti; candidato
  `arboard` 3.7.0 (2026-10-15, MIT OR Apache-2.0), da misurare (dipendenze native, Wayland).
- **F2.10** Da F2.07b (scelta TB4): le funzioni per il cursore e il clic sul testo
  (`caret_x`, `hit_test`) si costruiscono sui cluster che `TextLayout` già registra (offset in byte
  UTF-8 per ogni glifo).
- **F2.12** Da F2.11e2 (scelta 1 del proprietario, 2026-11-23): l'azione **Informazioni su
  Orchestra** con la sua finestra, su tutte le piattaforme: ruolo *About*, quindi su macOS nel
  menu Orchestra (`SystemMenu::for_macos` la mette già al primo posto), su Linux e Windows in
  Aiuto.
- **F2.12** Da ADR-0037: i nomi delle dieci coppie e le parole *Sistema / Chiaro / Scuro* nei sei
  cataloghi (con il glossario), e il **file delle impostazioni** con versione e migrazioni (CLAUDE.md
  §9) che salva coppia, modo e temi personalizzati.
- **F2.12** Da ADR-0047 TF8: un'opzione nelle Preferenze per spegnere il lampeggio del cursore di
  testo. Da F2.10b2: si aggancia alla sveglia di `TextField` (`restart_blink`/`blink`): con il
  lampeggio spento il campo non chiede sveglie e il cursore resta acceso.
- **F2.12** Approvato dal proprietario il 2026-11-08: nelle Preferenze anche le **opzioni di
  riproduzione**, cioè i valori oggi fissi di ADR-0027 §14–§15 (gradini degli accenti, tenute e
  ritorni dei profili d'attacco), con i valori tarati a orecchio come predefiniti.
- **F2.12** Rimandato dal proprietario in F2.04b (2026-11-10): con *Chiaro* o *Scuro* scelti a mano,
  la **barra del titolo di sistema** (Windows, e Wayland con le decorazioni di `winit`) segue
  ancora il sistema e può non accordarsi con la finestra. Si accorda con `Window::set_theme`, e si
  torna a `set_theme(None)` quando il modo ritorna *Sistema*, perché finché il tema è fissato su
  Windows e macOS non arrivano più gli avvisi di cambio. Se nel frattempo F2.11b porta la nostra
  barra del titolo, lì il problema sparisce su Linux.
- **F2.12a1** **Fatto il 2026-11-23 (ADR-0050 Accepted):** il proprietario ha seguito tutte le
  raccomandazioni DG1–DG10. Finestre di dialogo come livelli modali nella pila dei popup, con il
  velo `scrim` (nuovo token, emenda ADR-0037 T3); pulsanti nell'ordine di ogni sistema (KDE come
  Windows, correzione dello schema); domande ed errori nostri; `rfd` 0.18 asincrono con la finestra
  principale come genitore; Nuovo, Apri, Salva e Salva con nome collegati al file di progetto; file
  `settings.json` con versione, lettura tollerante, mai sovrascritto da un Orchestra più vecchio,
  schema in `io`, cartella letta dalle variabili d'ambiente (niente `unsafe`, `dirs` di riserva);
  Preferenze applicate subito (Aspetto, Lingua al riavvio fino a F2.13, Riproduzione, Tastiera);
  `help.about` con il logo convertito da noi in tracciati, senza un motore SVG.
- **F2.12a2** **Fatto il 2026-11-23:** scelte S1–S9 e precisioni P1–P6 di ADR-0050 approvate dal
  proprietario. Modulo `orchestra_io::settings` (lettura tollerante, file rovinato spostato in
  `settings.json.broken`, file più nuovo mai sovrascritto, file golden `settings-v1`, migrazioni con
  il motore ora in comune con il file di progetto), cartella dalle variabili d'ambiente, testo delle
  scorciatoie nelle impostazioni (`Primary+Shift+z`), conversione e `SettingsStore` con il thread di
  scrittura in `app`; all'avvio si applicano tema e modo. Lettura del file grande ≈ 3,1 M istruzioni.
- **F2.12a4a** **Fatto il 2026-11-24:** scelte 1–8 approvate dal proprietario (tema a runtime con
  `WindowRequest::SetTheme`, `run(&mut app)`, `DropDown`/`RadioGroup`/`ListBox`, tema personalizzato
  in uso nell'elenco, `Ui::set_caret_blink`, `Ui::open_large_dialog`, solo la sezione Aspetto, nomi
  delle coppie approvati). Aprire le Preferenze costa circa 10,4 M istruzioni, aprire l'elenco del
  menu a tendina circa 10,3 M. La sveglia del file delle impostazioni è agganciata alla finestra.
  Precisioni in ADR-0050, ADR-0040 e ADR-0048. Il cambio di tema nella finestra vera è stato
  provato a mano dal proprietario il 2026-11-24: funziona.
- **F2.12a4b1** **Fatto il 2026-11-24:** scelte 1–6 approvate dal proprietario (nomi delle lingue
  nei cataloghi, sezione Tastiera con il solo modificatore fine, Maiusc+rotella fine quando Maiusc
  è il modificatore, impostazioni applicate all'avvio, capitolo delle guide con segnaposto, prova
  del tema annotata). Precisioni in ADR-0050 e ADR-0046.
- **F2.12a5b** **Fatto il 2026-11-25 (PR #100):** provato a mano dal proprietario, funziona. Scelte 1–7 approvate dal proprietario il 2026-11-25 (tutte le raccomandazioni); precisioni di ADR-0050, ADR-0040, ADR-0049 e ADR-0026 §12 approvate. Nuovo crea 4/4, ♩ = 120, Do maggiore, **una battuta vuota**, nessuna traccia: i test hanno trovato che inserire battute in un documento senza battute violava la regola 13 della validazione, e il proprietario ha scelto entrambi i rimedi (una battuta, e la correzione in `orchestra-core-model`). Estensione aggiunta con la nostra domanda prima di sostituire un file; "Salvare le modifiche?" prima di Nuovo, Apri e della chiusura; titolo con il segno di modifica; errori tradotti. **Limiti annotati:** modificare e annullare lascia il segno di modifica (da rivedere in F2.22); lettura e scrittura sul thread dell'interfaccia fino a F2.14; i dettagli tecnici degli errori aspettano un registro (decisione S4 di F2.12a2).
- **F2.12a5b** (nota originale, da F2.12a5a): aggiungere l'estensione `.orchestra` al nome salvato che non ce l'ha (non tutti i sistemi la aggiungono); il percorso scelto è già conservato in `Demo::chosen_file`.
- **F2.12a5a** **Fatto il 2026-11-24 (PR #99):** provato a mano dal proprietario su KDE Wayland e su X11, funziona. Scelte 1–6 approvate dal proprietario il 2026-11-24 (tutte le raccomandazioni): funzionalità `wayland` di `rfd` accesa (genitore anche su Wayland, misura prima); su Linux il portale si interroga con `zbus` sul thread di lavoro prima della scelta, errore nostro se il portale non risponde e `zenity` non è nel `PATH`, il caso raro rimasto (portale presente, libdbus-1 assente, niente `zenity`) annotato come limite; codice in `orchestra-ui` (`platform/file_chooser.rs`) dietro un trait con un falso per i test, richiesta con `WindowRequest`, risposta `Chosen`/`Cancelled`/`Unavailable`; livello invisibile che prende ogni input, seconda richiesta ignorata, chiusura della finestra ignorata finché la scelta è aperta; *Apri…* e *Salva con nome…* aprono già la scelta (percorso usato da F2.12a5b), paragrafo nel capitolo "Finestre di dialogo" delle guide; testi del filtro, dei titoli e dell'errore nei sei cataloghi.
- **F2.12a4b2** **Fatto il 2026-11-24:** scelte 1–6 approvate dal proprietario (solo i 18 valori di
  §14–§15, `Tuning` nel crate `playback` con `Performance::with_tuning`/`set_tuning`, nomi stabili e
  millisecondi interi nel file, cursori con il valore accanto, sezione che scorre in tre gruppi con
  *Ripristina predefiniti*, parte "Riproduzione" nelle guide). ADR-0027 §17, precisioni di ADR-0050.
  Nessuno ascolta ancora: l'esecuzione userà la configurazione con l'audio (F3).
- **F2.12a4b2** (nota originale) I valori di riproduzione oggi sono costanti del crate `playback`: serve una
  configurazione passata al calcolo dell'esecuzione, con i valori tarati a orecchio come
  predefiniti; il file li tiene come mappa nome → intero (scelta S2 di F2.12a2). Manca un campo
  numerico: va deciso se bastano i cursori.
- **F2.12a4b** (resta da F2.12a2 e F2.12a4a): applicare le scorciatoie salvate al registro della
  finestra (`apply_settings_shortcuts`); lingua e modificatore fine letti dal file; screenshot
  `preferences-dialog` e capitolo delle guide.
- **F2.12a4** (nota originale) Da F2.12a2 (P5): agganciare `SettingsStore::next_wakeup`/`advance` alla finestra
  (`WindowApp`) con la prima modifica delle Preferenze, e applicare le scorciatoie salvate al
  registro della finestra (`apply_settings_shortcuts`); lingua, lampeggio e modificatore fine
  letti dal file.
- **F2.12a3a** **Fatto il 2026-11-23:** scelte C1–C9 approvate dal proprietario. Il velo
  semitrasparente costava circa 47 M istruzioni per aprire una finestra di dialogo (fusione di
  `tiny-skia` su ogni pixel), oltre il budget di 33 M: dopo gli screenshot il proprietario ha
  scelto una **cornice d'accento di 3 px e niente velo** (modifica di ADR-0050 DG2, nuovo token di
  forma `dialog-frame`, `scrim` tolto): circa 13 M, indipendente dalla finestra. Precisioni annotate
  in ADR-0050.
- **F2.12a3b** **Fatto il 2026-11-24:** scelte 1–4 approvate dal proprietario: convertitore del
  logo in compilazione (`build.rs`, tracciati in `OUT_DIR`, mai committati perché il logo non è
  GPL), indirizzo del repository come testo semplice, versione da `CARGO_PKG_VERSION`, contenuto
  della finestra (logo, versione, licenza, nota sul logo, sorgenti, caratteri). Finestre di
  informazione con logo e più dettagli; ordine dei pulsanti del sistema all'avvio. Aprire la
  finestra costa circa 24,1 M istruzioni (13,2 M una domanda, il resto il riempimento del logo).
  Precisioni annotate in ADR-0050.
- **F6** Da F2.12a3b (scelte 2 e 3): link cliccabili (un widget link e l'apertura del browser di
  sistema su tre piattaforme, con una dipendenza da valutare) e l'hash del commit nella versione,
  insieme al packaging.
- **F2.12a3b** (nota originale) Da F2.12a3a: l'azione `help.about` con il ruolo *About*; il pulsante *Chiudi*
  (`dialog-close`) esiste già nei cataloghi; la finestra si apre con `Ui::open_dialog_with` o con
  una `DialogSpec`; serve `Ui::set_button_order(system_button_order())` all'avvio in `main.rs`;
  porta lo screenshot e il capitolo "Finestre di dialogo" delle guide (C8).
- **Più avanti** Da F2.12a2 (S4): un sistema di log vero al posto dell'uscita degli errori per gli
  avvisi delle impostazioni (e per il resto del programma); da decidere in un passo suo.
- **F2.11a** **Fatto il 2026-11-17 (ADR-0048 Accepted):** si chiamano *azioni* le voci del
  registro, per non confonderle con i comandi di ADR-0026; contesti decisi subito (servono allo
  step input di F2.22); scelte del proprietario: solo combinazioni singole, tasto logico con due
  ripieghi sul tasto fisico (layout non latini, riga dei numeri), regolazione fine come opzione
  delle Preferenze, Modifica → Preferenze su Linux e Windows, suggerimento solo al passaggio del
  puntatore. Il salvataggio delle scorciatoie dell'utente arriva con il file delle impostazioni
  (F2.12). I popup restano dentro la finestra (`winit` 0.30 non ha `xdg_popup`). F2.11 è diviso
  in F2.11a, F2.11c, F2.11d, F2.11e (F2.11b resta la barra del titolo).
- **F2.11c** **Fatto il 2026-11-17:** strati nella lista di disegno (precisione di ADR-0039 D1),
  popup come radici nella stessa arena, menu (`Ui::open_menu`, `close_menu`, `MenuClosed`) con
  pressione fuori consumata insieme al rilascio, tasti al menu più in alto, metodo di input spento;
  suggerimento dopo 500 ms, subito sul controllo vicino, chiuso da tasti, clic e rotella, posizione
  arrotondata ai pixel interi. Scelta B del proprietario dopo le misure: **suggerimento senza
  ombra** (con l'ombra 15,4 M istruzioni, senza 2,0 M la prima volta e 0,23 M dopo). Precisioni di
  ADR-0039 e ADR-0048; scenario `demo-tooltip` negli screenshot.
- **F2.11d1** **Fatto il 2026-11-18:** il proprietario ha diviso F2.11d in F2.11d1 e F2.11d2 e ha
  approvato le scelte A–E, ora precisioni di ADR-0048: (A) lettere in minuscolo con Shift come
  modificatore, cifre per posizione, per gli altri caratteri il carattere prodotto senza Shift;
  prima la scorciatoia logica, poi il ripiego per posizione; (B) frecce, Tab, Invio, Esc, Spazio
  e F10 fissi solo senza modificatori o con il solo Shift, il tasto Menu sempre, Alt+lettera su
  Linux e Windows; (C) l'azione arriva all'app come suo messaggio (`Ui::set_actions`); (D)
  `Widget::context()`; (E) registrate le quattordici azioni di AM6, Esci e Schermo intero
  funzionanti, le sei di Modifica sul campo, le altre disabilitate finché non esistono. Più una
  precisione di ADR-0040 (tasto fisico, richieste alla finestra). Misure: un Ctrl+S intero 26 174
  istruzioni, una ricerca circa 180, nessuna allocazione.
- **F2.11d2** Da F2.11d1: il testo delle scorciatoie nei menu e in `keyboard_shortcut` va scritto
  nello stile della piattaforma e **tradotto** (nomi dei tasti: "Strg" in tedesco, "Maj" in
  francese, "Maiusc" in italiano), con la ricerca terminologica di CLAUDE.md §7; decidere se i nomi
  delle voci che aprono una finestra portano i puntini ("Salva come…"); il registro segna le azioni
  il cui stato cambia (AM2) quando servono ai menu disegnati e a `muda` (F2.11e); i menu usano
  `Ui::action_state` e richiamano le azioni con lo stesso percorso delle scorciatoie.
- **F2.11d2a** **Fatto il 2026-11-19:** il proprietario ha diviso F2.11d2 in F2.11d2a e F2.11d2b
  e ha approvato le scelte S1 (scorciatoie nello stile della piattaforma con i nomi dei tasti
  tradotti: Ctrl, Alt, Maiusc, poi Super/Win, uniti da "+"; i simboli di Apple su macOS), S2 (i
  puntini nei cataloghi: Apri…, Salva come…, Preferenze…) e S3 (un insieme di bit delle azioni
  cambiate nel registro), la voce "Guida per l'utente" e il menu contestuale del campo di testo
  come primo menu. Scelta B del proprietario dopo misure e screenshot dei due aspetti: **niente
  ombra sui menu** (con l'ombra aprire il menu contestuale costava 27,1 M istruzioni e spostare
  l'evidenziazione 0,82 M; senza, 4,6 M e 0,17 M). Precisioni di ADR-0048 approvate; 23 nomi di
  tasti nel glossario.
- **F2.11d2b** Da F2.11d2a: la barra usa `Ui::open_menu_model` con un `owner` (il titolo) e i
  `MenuClosed`; Destra e Sinistra nel primo menu passano al menu vicino della barra (oggi Sinistra
  lì non fa nulla); le lettere dentro un menu aperto oggi sono consumate e non fanno nulla, da qui
  scelgono i mnemonici; serve la chiave del sottomenu Aiuto (`menu-help`, glossario `help`).
- **F2.11d2b** **Fatto il 2026-11-19:** scelte 1–6 del proprietario (contenuto della barra, Alt da
  solo senza nulla in mezzo, Alt+lettera alla barra prima del widget con il fuoco su Linux e
  Windows con `AltGr` intatto, niente barra disegnata su macOS fino a F2.11e, mnemonici in ogni
  menu aperto sottolineati solo con Alt o dalla tastiera, la barra in cima alla finestra);
  precisioni di ADR-0048 approvate; mnemonici dai cataloghi di MuseScore (glossario
  `menu_mnemonics`); la lettera sottolineata è la prima a inizio parola. Provato a mano dal
  proprietario. Con F2.11d2b è chiuso F2.11d.
- **F2.11e1** **Fatto il 2026-11-23:** il proprietario ha diviso F2.11e in F2.11e1 ed F2.11e2 e
  approvato i punti 1–8 (niente prova a mano su un Mac per ora: solo CI, ADR-0040 W9). Il menu di
  sistema è prima una descrizione (`SystemMenu`, `Ui::system_menu`, `SystemMenu::for_macos`),
  provata anche su Linux, poi `muda` dietro `SystemMenuHost`; le scelte tornano come
  `ShellEvent::MenuAction` e `Ui::run_action`; un solo lettore delle azioni cambiate (scelta 3a)
  più il confronto delle sei azioni di modifica; scorciatoie come tasti logici; il menu
  predefinito di `winit` spento. Misura una tantum su macOS: binario +248 KB dopo lo `strip`
  (+3,9%), circa 8 s di compilazione in più, quattro crate nuovi; costo accettato. Precisioni di
  ADR-0048 approvate dal proprietario.
- **F2.11e2** **Fatto il 2026-11-23:** scelte 1–4 del proprietario (niente About per ora; i nomi
  di macOS passati dall'app come testi già risolti; il menu Finestra solo nella descrizione per
  macOS; ⌘H, ⌥⌘H e ⌘M tasti fissi su macOS). Menu dell'app nell'ordine di Apple (Impostazioni…,
  Servizi, Nascondi, Nascondi altre, Mostra tutte, Esci da Orchestra), menu Finestra prima di
  Aiuto, voci predefinite di `muda`; dieci messaggi `menu-mac-*` e dieci voci del glossario
  `mac_*` (i menu di macOS di Firefox e le guide di Apple). Precisioni di ADR-0048 approvate dal
  proprietario. Da controllare su un Mac appena possibile: i nomi nella barra e le voci che
  AppKit aggiunge da sé (possibile doppione di Vista → Schermo intero). Con F2.11e2 è chiuso
  F2.11e.
- **F2.11e** Da F2.11d2a: l'interfaccia svuota a ogni frame i segni delle azioni cambiate
  (`Registry::drain_changed`); va deciso come li legge anche `muda` (per esempio l'interfaccia
  che li consegna, oppure due consumatori). **Risolto in F2.11e1:** l'interfaccia li consegna
  (scelta 3a).
- **F2.11d** Da F2.11c: i menu entrano nell'albero di accessibilità (ruoli `Menu`, `MenuItem`…);
  il menu riceve i tasti nella sua radice e muove da sé l'evidenziazione tra le voci; le voci
  chiudono i menu con `Ui::close_menu`. Se i menu contestuali (che si aprono sotto il puntatore)
  misurano troppo per l'ombra, una cache delle ombre per dimensione e frazione di pixel
  (precisione di ADR-0043 K2).
- **F2.11b1** **Fatto il 2026-11-23 (ADR-0049 Accepted):** la nostra barra solo dove il sistema non
  ne disegna una (Wayland senza decorazioni del compositore, cioè GNOME), scoperto con una sonda
  all'avvio; menu dentro la barra del titolo; pulsanti secondo `button-layout` di GNOME; niente
  opzione nelle Preferenze per ora; screenshot senza barra più uno della barra. F2.11b diviso in
  F2.11b1–b3.
- **F2.11b2–b3** **Fatti il 2026-11-23** (una PR sola, scelta (a) del proprietario): sonda delle
  decorazioni (1,5–3,1 ms su KDE), barra del titolo con i menu, titolo e pulsanti, trascinamento,
  doppio clic, menu della finestra, a schermo intero restano i menu; fascia di ridimensionamento
  di 6 px dentro la finestra (sopra la barra in alto), angoli da 16 px, linea di bordo;
  `button-layout` di GNOME letto una volta dal portale; `sctk-adwaita` e il secondo `tiny-skia`
  fuori; testi di GTK nei sei cataloghi; cambio di fuoco 0,39 M. Provati a mano dal proprietario
  su KDE Plasma (con `ORCHESTRA_DECORATIONS=own` e senza). Precisioni di ADR-0049 approvate. Da
  provare su un GNOME vero (macchina virtuale) quando possibile: la sonda che risponde "client" e
  `button-layout` letto davvero. Limite noto: una finestra affiancata a metà schermo tiene la
  fascia (`winit` non segnala quello stato).
- **Futuro** Da ADR-0049 TB7: quando esce `softbuffer` 0.5 (trasparenza, `AlphaMode`), un passo
  che lo adotta (cambio di dipendenza, ADR-0036) e dà alla nostra barra l'ombra, gli angoli
  arrotondati e la fascia di ridimensionamento fuori dalla finestra.
- **F2.11b** Da F2.09e (ADR-0045 WG4): i bordi e gli angoli della nostra barra del titolo e della
  finestra aggiungono le loro forme di ridimensionamento a `PointerShape` (orizzontale, verticale,
  le due diagonali), con le corrispondenti di `winit`.
- **F2.11** Da F2.09f (approvato dal proprietario il 2026-11-15): un **suggerimento al passaggio
  del puntatore** che mostra il testo intero di un controllo accorciato con i puntini; i controlli
  rispondono già a `is_elided()`. È il primo passo con elementi che compaiono sopra gli altri.
- **F2.11** Da ADR-0047 TF3: Taglia, Copia, Incolla e Annulla del menu Modifica agiscono sul campo
  che ha il fuoco; i tasti di modifica restano fissi dentro i campi anche quando una scorciatoia di
  comando viene riassegnata.
- **F2.11** Richiesta del proprietario del 2026-11-12: **tutte le scorciatoie dei comandi sono
  personalizzabili**. Qui un ADR fissa il registro unico dei comandi con le scorciatoie predefinite
  per piattaforma (menu e scorciatoie nascono insieme) e il salvataggio delle modifiche
  dell'utente nelle impostazioni. Restano fissi i tasti di navigazione dei widget (Tab, frecce,
  Spazio, Invio, Esc: convenzioni di sistema e accessibilità); il modificatore della regolazione
  fine (ADR-0046 V3) può diventare un'opzione.
- **F2.12c1** **Fatto il 2026-11-25 (PR #101):** provato a mano dal proprietario, funziona. Scelte 1–8 approvate dal proprietario il 2026-11-25 (tutte le raccomandazioni): sezione Tastiera con ricerca (nome e testo della scorciatoia, solo maiuscole/minuscole), elenco dei 15 comandi con le scorciatoie a destra, cattura con `ShortcutCapture` (tasti fissi rifiutati con il motivo, Esc e Tab annullano), conflitti con *Riassegna* predefinito, cambiamenti applicati e salvati subito; precisioni di ADR-0048, ADR-0045 e ADR-0050 approvate. **Limite annotato:** la scorciatoia di un contesto che copre una globale non si mostra finché tutte le azioni sono globali (F2.21).
- **F2.12c2** **Fatto il 2026-11-25 (PR #102):** provato a mano dal proprietario, funziona. Scelte 1–7 approvate e **ADR-0051 Accepted** (file di scorciatoie `.orchestra-shortcuts`: JSON versionato, si esporta l'intera tastiera, l'importazione sostituisce chiedendo conferma solo se ci sono scorciatoie personalizzate e riporta le voci non usate, limite di 1 MiB, file golden v1).
- **F2.12c2** (nota originale, da F2.12c1): decidere il formato del file di scorciatoie (probabilmente le stesse voci del file delle impostazioni, con versione), e che cosa fare all'importazione con conflitti e azioni sconosciute (AM7: vince l'ultima voce, le sconosciute si conservano).
- **F2.12c** L'editor delle scorciatoie usa il registro di F2.11; approvato dal proprietario il
  2026-11-12.
- **F2.12b1** **Fatto il 2026-11-26 (PR #103):** provato a mano dal proprietario, funziona. Scelte 1–8 approvate dal proprietario il 2026-11-25 (scelta 6 corretta: il separatore decimale nei cataloghi); precisioni di ADR-0037, ADR-0040, ADR-0050 e ADR-0041 approvate il 2026-11-26; provato a mano dal proprietario il 2026-11-26. Il proprietario chiede avvisi di contrasto più visibili (in cima) e scritti in modo colloquiale, comprensibile anche a chi non sa nulla di grafica: fatto il 2026-11-26 ("Leggibilità" sotto il nome, una frase per colore senza numeri, soglie 2:1 e 3:1 approvate).
- **F2.12b2a** **Fatto il 2026-11-26 (PR #104):** provato a mano dal proprietario, funziona. Scelte approvate dal proprietario il 2026-11-26: Nome → Leggibilità → Testo → Forme → Densità → Colori; dimensione del testo con un cursore unico in percentuale (85–150%, le sei misure scalate insieme); famiglie solo per interfaccia, numeri e codice (Bravura fissa); forme con limiti (raggio 0–16, linee 1–4, fuoco 2–6, sfocatura 0–32, spostamento 0–16, cornice 1–8 px); densità comoda o compatta; testo, forme e densità uguali nelle due metà; *Ripristina* per riga.
- **F2.12b2b** **Fatto il 2026-11-26 (PR #105):** provato a mano dal proprietario, funziona. Scelte 1–7 approvate e **ADR-0052 Accepted** (file dei temi `.orchestra-theme`: JSON con versione, un tema personalizzato; si esporta il tema scelto, l'importazione aggiunge sempre un tema nuovo con nome unico e lo sceglie; base sconosciuta → Studio, metà allineate, token sconosciuti conservati, resoconto delle voci non usate; file golden v1).
- **F2.12b3** (proprietario, 2026-11-26): scegliere un colore anche **visivamente** (un selettore di colore), non solo con il codice `#rrggbb`, che la maggior parte delle persone non sa interpretare. Scelte 1–7 approvate il 2026-11-26: il campione apre un riquadro sotto la riga; quadrato chiarezza/intensità e striscia della tinta (HSV), campioni prima/adesso; trasparenza solo per i colori trasparenti nel tema di partenza; anteprima dal vivo, *Esc* annulla, *Invio* o clic fuori confermano; frecce con regolazione fine, nomi e valore per i lettori di schermo; disegno con immagini generate dal widget (nessun comando nuovo, ADR-0039 invariato); divisione in b3a e b3b.
- **F2.12b** Da F2.07c (2026-11-12): cambiare un token del testo (famiglia o dimensione) vuol dire
  impaginare di nuovo i testi e registrare di nuovo i loro segmenti, non solo ridisegnare
  (ADR-0044 TX9): l'editor dei temi deve farlo.
- **F2.15** Da ADR-0041: i primi screenshot veri nelle guide, una voce nuova in `SCENES` per ogni
  vista mostrata; con le viste vere si riconsiderano i confronti con immagini di riferimento
  (ADR-0041 S5). **Fatto il 2026-11-30 (PR #113):** ogni segnaposto delle guide sostituito da
  uno screenshot vero, sezione su tastiera e lettore di schermo, edizione "Fase 2A"; prova di M2A
  del proprietario su Linux e sul suo PC Windows. **F2A fatta, tappa M2A raggiunta.**
- **F2.13** **Fatto il 2026-11-27 (ADR-0053 Accepted, PR #108):** raccomandazioni 1–8 approvate dal
  proprietario. La lingua scelta vale subito: le viste si ricostruiscono dal modello e dalle
  impostazioni (registro, barra dei menu e pulsanti della barra del titolo rinominati sul posto,
  contenuto ricostruito con quello che l'utente aveva cambiato, Preferenze riaperte su Lingua);
  regola per le viste future: ricostruibili dal modello, dalle impostazioni e da un piccolo stato
  di vista. Lingue del sistema con `sys-locale` dietro `LanguageSource`, lette all'avvio e quando
  si sceglie *Lingua del sistema*, che nomina la lingua ricavata tra parentesi (le parentesi
  doppie di *System language (English (US))* confermate dal proprietario). Benchmark `language`:
  17,2 M istruzioni. Provato a mano dal proprietario: funziona.
- **F2.14** Proposta di Claude, **confermata dal proprietario il 2026-11-08** (D13 chiusa):
  anticiparlo qui perché un musicista che perde lavoro smette di usare il programma.
  **ADR-0054 Accepted il 2026-11-27** (raccomandazioni 1–8 approvate, poi il testo così com'è):
  diviso in F2.14a (il thread di lavoro) e F2.14b (salvataggio automatico e recupero). Il
  registro tecnico degli errori (S4 di F2.12a2) resta fuori (AR8): passo da collocare.
  **F2.14a fatto il 2026-11-27:** precisioni AP1–AP7 di ADR-0054 approvate dal proprietario (la
  fotografia costa 0,51 M / 2,24 M istruzioni grazie ai blocchi condivisi di ADR-0022 §7;
  `WindowWaker`; lo strato occupato con il puntatore di attesa; un lavoro interrotto da un errore
  del programma detto con i testi esistenti). Provato a mano dal proprietario con la partitura
  pesante: funziona.
  **F2.14b diviso in F2.14b1 e F2.14b2** (proprietario, 2026-11-29), con tutte le raccomandazioni
  dell'analisi approvate: prova a mano con un esempio che si blocca apposta, file delle
  impostazioni alla versione 2, sezione nuova *Salvataggio* dopo *Lingua*, età della copia invece
  di data e ora (niente fuso orario nella libreria standard), progetto recuperato modificato finché
  non si salva. **F2.14b1 fatto il 2026-11-29:** precisioni AQ1–AQ7 di ADR-0054 approvate dal
  proprietario (copia e rimozione sullo stesso thread di lavoro, in ordine; versione 2 delle
  impostazioni; due Orchestra che partono insieme; dettagli del timer; percorsi non Unicode;
  forma della descrizione; le scelte per F2.14b2). Il turno del salvataggio automatico costa
  0,51 M / 2,24 M istruzioni sul thread dell'interfaccia. Niente di visibile fino a F2.14b2.
  **F2.14b2 diviso in F2.14b2a e F2.14b2b** (proprietario, 2026-11-30), con le scelte B–D e i
  punti 1–6 dell'analisi approvati (la copia aperta dov'è e spostata sotto la sessione solo dopo
  averla letta; solo la copia più recente offerta). **F2.14b2a fatto il 2026-11-30:** provato a mano
  dal proprietario con l'esempio `crash`: funziona. **F2.14b2b fatto il 2026-11-30** (punti A–F
  dell'analisi approvati: errore del primo fallimento che aspetta che niente trattenga l'utente,
  un solo avviso all'avvio per cartella assente o inutilizzabile, sezione *Salvataggio* con la
  cartella e senza *Ripristina predefiniti*; precisioni AS1–AS5 di ADR-0054 approvate). Provati a
  mano dal proprietario la sezione e l'avviso; il fallimento non si può provocare a mano finché
  nessuna vista modifica il progetto (opzione 2 del proprietario: test e screenshot, prova a mano
  con F2.21). **F2.14 fatto.**

**Tappa M2A** — raggiunta il 2026-11-30.

### F2B — Notazione (35–50 sessioni)

**Obiettivo:** vedere e scrivere musica. Incisione incrementale (ADR-0007: mai ricalcolare tutta
la partitura), vista notazione, inserimento note da tastiera, tutto via comandi.

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F2.15b | **Correzione: l'anello di focus del divisore dentro la sua fascia** (trovato nella prova di M2A) | ✅ PR #114 | 0,5 |
| F2.15c | **Correzione: la descrizione per l'accessibilità del campo di testo**, un inizio di parola alla fine di un testo che termina con un carattere di unione (ZWJ); test di proprietà che fallisce anche su `main` | ✅ PR #115 | 0,5 |
| F2.16 | **ADR: architettura dell'incisione** — cache per battuta/sistema, invalidazione dalle notifiche del modello, cosa produce `notation-layout` (glifi posizionati, nessun disegno) | ✅ ADR-0056 | 2 |
| F2.17a | **Metadati SMuFL di Bravura**: tabella compilata dei glifi usati (riquadri, ancoraggi, avanzamenti, valori di incisione), verificata contro `Bravura.json` e contro il font | ✅ | 1 |
| F2.17b | **Primitive** (rigo, chiavi, armature, indicazioni di metro, stanghette) come elementi compatti, e la scena campionario | ✅ | 1–2 |
| F2.18a | **Regole d'incisione v0 e celle**: regole (ADR-0056, chiude D14) e cella S1 di una voce: teste, alterazioni, tagli, punti, pause, gambi, bandierine, gruppi di travatura | ✅ | 1–2 |
| F2.18b1 | **Colonne e fila di battute**: colonna S2 con molle e aste, prefisso e stanghette, fila di battute posata a una forza, vista continua in uno screenshot | ✅ | 1 |
| F2.18c1 | **Travature e taratura**: travature in S4 (prima di F2.18b2, opzione A del proprietario) e taratura a occhio della spaziatura sulla vista continua | ✅ | 1 |
| F2.18c2 | **Misure**: benchmark di cella, colonna e fila, memoria per cella, test dei numeri sulle tre piattaforme | ✅ | 1 |
| F2.18b2a | **Motore incrementale e compattazione**: `Engraver` con celle e colonne per ID, aggiornamento dal `ChangeSet` con arresto anticipato, indice delle chiavi e armature disegnate; colonne e intervalli compattati | ✅ | 1 |
| F2.18b2b | **Oracolo a proprietà e chiusura di F2.18**: test con comandi casuali, annulla e ripeti (incrementale = da zero), benchmark dell'aggiornamento | ✅ | 1 |
| F2.19a1 | **Segni sugli accordi e cambi dentro la battuta**: articolazioni, ornamenti, corone, tremoli, arpeggi; cambi di chiave e di armatura a metà battuta, bequadri verso un'armatura senza alterazioni | ✅ | 1 |
| F2.19a2 | **Gruppi irregolari**: cifre e parentesi nella fila, dopo le travature; quelli oltre la stanghetta con la sola cifra fino a F2.19b | ✅ | 1 |
| F2.19a2b | **Compattazione della cella**: i vettori quasi sempre vuoti (travature, gruppi irregolari, alterazioni portate) come sezioni fisse (`Box<[T]>`, 16 byte invece di 24), circa 32 byte per cella in meno; tetto della memoria riabbassato | ✅ | 0,5 |
| F2.19a3 | **Abbellimenti**: note piccole (scala 0,7, segnate nel byte libero dell'elemento glifo), travature piccole, barretta dell'acciaccatura, spazio fisso prima della colonna (o dopo, per quelli dopo la nota) | ✅ | 1 |
| F2.19b1 | **Legature di valore**: dal lato opposto al gambo (accordi divisi), oltre la stanghetta, lascia vibrare, mezze legature agli a capo; un elemento per legatura (altezza dalla lunghezza) | ✅ | 1 |
| F2.19b2 | **Legature di portamento** (forma che scavalca teste, gambi e travature) e **parentesi unica dei gruppi irregolari oltre la stanghetta** (ADR-0056 R22) | ✅ | 1 |
| F2.19c1 | **Dinamiche e forcelle**, disegnate nella fila dopo le legature: centro ottico, catene su una linea, due linee per battuta, aperte a metà agli a capo (ADR-0056 R33–R36) | ✅ | 1 |
| F2.19c2a | **Linee d'ottava nel modello**: tipo, comandi, notifiche, versione 2 del file con migrazione; nessun effetto sul suono (ADR-0024 C1 e §14) | ✅ PR #150 | 1 |
| F2.19c2b | **Incisione delle linee d'ottava**: la linea nella fila, le teste spostate delle sue ottave nella cella, la scritta dell'8vb (scelta di incisione), la linea in vigore in un punto, `ottavas_changed` nel motore | ✅ PR #151 | 1 |
| F2.19d1 | **Parole nella partitura**: un font corsivo nel programma (ADR-0057, sostituisce l'elenco dei font di ADR-0044 TX3), *cresc.*/*dim.* con i trattini, dinamiche a testo libero | ✅ PR #152 | 1 |
| F2.19d2 | **Espressioni come dinamiche a testo libero** (*dolce*, *espress.*, "p dolce"): nessun oggetto nuovo, nessun cambio di formato (ADR-0024 §15) | ✅ PR #153 | 0,5 |
| F2.20a1 | **Più voci sullo stesso rigo**: gambi per voce, pause spostate, teste che si toccano spostate di lato, unisoni condivisi; tutto nella cella, nessun cambio del file | ✅ | 1 |
| F2.20a2a1 | **Coordinate per rigo**: in ogni battuta disposta una lista di elementi per rigo, nelle coordinate del rigo; la posizione dei righi tenuta a parte (precisazione di EG9, opzione A del proprietario); nessun limite al numero di righi | ✅ PR #156 | 1 |
| F2.20a2a2 | **Distanza fra i righi e pianoforte**: distanza dall'ingombro reale con un profilo per colonne (D1), minimi 6 spazi fra strumenti e 5 nel pianoforte, margine 1,5 (D2), uguale su tutta la riga (D3); graffa e stanghetta attraverso i righi di uno strumento (D4); dinamiche fra i due righi | ✅ PR #157 | 1 |
| F2.20a2b1 | **Gruppi di strumenti nel documento**: parentesi quadre e sotto-parentesi come intervalli di tracce consecutive (G1), stanghette unite per gruppo con un'opzione (G2), solo gruppi espliciti (G3), comandi, formato v3 con migrazione e file golden (G4), ADR; gruppi nella partitura di prova completa (G6) | ✅ PR #158 | 1 |
| F2.20a2b2 | **Gruppi di strumenti disegnati**: parentesi e sotto-parentesi di Bravura, stanghette attraverso il gruppo, posizione della graffa del pianoforte in un gruppo (G5, da decidere con le fonti) | ✅ PR #159 | 0,5–1 |
| F2.20a3a | **Sistemi e pagine** (S3): ripartizione ottima con la forza esatta, nuove interruzioni dal sistema modificato in poi ≤ 1 ms (EG5), segni di cortesia agli a capo, vista a pagine A4 (P1–P9, ADR-0056 R58–R63) | ✅ PR #160 | 1,5–2 |
| F2.20a3b | **Interruzioni forzate** come prima scelta di incisione nel file (comandi, nuova versione 4 con migrazione e file golden; punti fissi della ripartizione, EG5; B1–B10, ADR-0059) | ✅ PR #161 | 1 |
| F2.20a3c | **Profili per cella** (opzione B di F2.20a2a2, P7 di F2.20a3a): ogni cella tiene in S1 il proprio profilo verticale e la riga li unisce; misurare il guadagno sul costo accettato in F2.20a2a2 | ✅ PR #162 | 0,5–1 |
| F2.20a4 | **Indice degli oggetti disegnati** con la cache di S4 (ADR-0056 EG3, spostato da F2.19b) e indice per posizione delle legature di portamento (D10 di F2.19c1) | ✅ PR #163 | 0,5–1 |
| F2.20b1 | **Spaziatura nel modello e nel file** (requisito del proprietario): densità, contrasto e margine globali, fattore per battuta e per passaggio come proprietà della battuta (opzione 1), comandi, regola 16, formato v5 con migrazione e file golden (S1–S9, ADR-0060) | ✅ PR #164 | 0,5–1 |
| F2.20b2 | **Spaziatura nell'incisione**: i fattori moltiplicano la cedevolezza delle molle (mai le lunghezze minime), densità, contrasto e margine al posto delle costanti di `column.rs`, invalidazione nel motore e nella ripartizione solo dove serve, benchmark | ✅ PR #165 | 0,5–1 |
| F2.21a1 | **Finestra principale**: `demo.rs` diviso nel modulo `window` (`MainWindow`, solo collegamento), contenuto dimostrativo tolto, area della partitura; colori `paper` e `ink` (inchiostro su carta ≥ 7:1); screenshot e guide spostati dalla dimostrazione (V1, V2, V6) | ✅ PR #166 | 1 |
| F2.21a2 | **Vista notazione**: pagine e sistemi come widget, zoom (25–400 %, 100 % = misura reale), scorrimento, un nodo di accessibilità, scena `score-window` e sezione "La partitura" delle guide, ADR-0061 (V3–V5, V7, V8) | ✅ PR #167 | 1–2 |
| F2.21b | **Incisione solo quando serve** (ADR-0056 EG6): subito i sistemi visibili, gli altri dopo (L1–L7, ADR-0056 R66–R69, ADR-0061 NV10–NV12) | ✅ PR #168 | 1 |
| F2.21c1 | **Carta della partitura** scelta a parte dal tema: chiara (predefinita), scura o come il tema; file delle impostazioni v3 (ADR-0062, sostituisce ADR-0014 §4) | ✅ PR #169 | 0,5 |
| F2.21c2a | **Selezione col clic** (ricerca dell'elemento sotto il puntatore, selezione per ID fuori dal documento: oggetti o intervallo di battute, Primario e Maiusc, due token della pagina leggibili su carta chiara e scura, descrizione per il lettore di schermo; ADR-0063) | ✅ PR #170 | 1 |
| F2.21c2b1 | **Selezione dalla tastiera** (frecce e Maiusc come tasti fissi della partitura; 8 azioni configurabili del contesto `notation` con Primario/Alt; la vista segue la selezione; anello di fuoco solo da tastiera; ADR-0064) | ✅ PR #171 | 1 |
| F2.21c2b2a | **Lettura della selezione: note, accordi, pause, intervalli** (nodo live accanto alla vista, una frase per cambio di selezione e a Tab, altezza scritta, battuta e movimento, nelle 6 lingue; ADR-0065) | ✅ PR #172 | 1–1,5 |
| F2.21c2b2b | **Lettura degli altri oggetti** (cambi di chiave e di armatura, armature proprie, dinamiche, forcelle, legature di portamento, linee d'ottava, parentesi dei gruppi, stanghette: cosa, dove, di chi; `Document::object`; ADR-0065 RD9) | ✅ PR #173 | 0,5–1 |
| F2.22a1 | **Step input nel modello**: cursore d'inserimento con le sue fermate, sovrascrittura (`Command::Overwrite`) con le pause scritte per movimenti e le battute aggiunte in fondo, altezza delle lettere vicino alla nota precedente, semitono e ottava (`Command::ShiftPitch`); ADR-0066 | ✅ PR #174 | 1 |
| F2.22a2a | **Step input nell'interfaccia, prima parte**: modalità N ed Esc, durate 1–9, punto, lettere A–G, pausa 0, ←/→ per fermate, cursore disegnato in `ink-selected` con la durata corrente, Annulla/Ripristina collegati all'editor, lettura per il lettore di schermo, testi nelle 6 lingue, screenshot, guide; esempio `empty-piano` per la prova a mano (precisazioni J1–J12 dell'ADR-0066) | ✅ PR #175 | 1 |
| F2.22a2b | **Step input nell'interfaccia, seconda parte**: accordi (Maiusc+lettera, Alt+2…9), altezza della selezione (↑/↓ semitono, Primario+↑/↓ ottava, `Command::ShiftPitch`), testi nelle 6 lingue, screenshot, guide | ✅ PR #176 | 0,5–1 |
| F2.22c1 | **Modifica della selezione**: Elimina, durata e punto della selezione fuori dall'inserimento note, doppio punto, legature di valore (`+`), selezione e segno di modifica dopo un annulla, rifiuti letti (ADR-0066 L1–L8) | ✅ PR #177 | 1 |
| F2.22c2a | **Voci**: scelta della voce nell'inserimento note (Ctrl+Alt+1–4), la voce creata dalla prima nota nella stessa transazione, il punto d'inserimento che tiene il suo posto, le pause prima della nota, Canc sulle pause delle voci 2–4, il numero della voce sul punto d'inserimento e letto (ADR-0066 M1–M7, ADR-0026 §16) | ✅ PR #178 | 1 |
| F2.22c2b | **Direzione dei gambi**: X inverte, azione "automatica" senza tasto, scelta nella sezione `layout`, formato del file versione 6 con migrazione e test sui file "golden" (ADR-0066 M8–M10, nuovo ADR-0067) | ✅ PR #179 | 1 |
| F2.22c2c1 | **Gruppi irregolari, modello**: comando che crea un gruppo al cursore (annidato se dentro un gruppo, rifiutato oltre la stanghetta), scrittura dentro un gruppo nel suo tempo, sovrascrittura di un gruppo intero o rifiutata se lo taglia, durate e pause allineate all'unità dentro un gruppo, gruppo di sole pause reso pause semplici, test a proprietà (ADR-0066 M11–M12, P1–P8, ADR-0026 §18) | ✅ PR #180 | 0,5–1 |
| F2.22c2c2 | **Gruppi irregolari, finestra**: Ctrl+2…9 in inserimento e sulla selezione (anche intervallo: primo evento di ogni rigo), Canc su un gruppo di sole pause, nomi delle 8 azioni e rifiuti nelle 6 lingue, letture, benchmark, screenshot, guide (ADR-0066 P4, P5, P7, P9, P10; precisioni T1–T8); prova a mano fatta dal proprietario | ✅ PR #181 | 0,5–1 |
| F2.22d1 | **Voci, battute vuote, interruzioni**: note selezionate spostate in un'altra voce (Ctrl+Alt+1–4 fuori dall'inserimento, `Command::MoveToVoice`), Canc su un intervallo che svuota le battute (`Command::ClearBars`), interruzioni di sistema e di pagina da tastiera (Invio, Ctrl+Invio) e dal nuovo menu Formato, che riceve anche i gambi; testi nelle 6 lingue, benchmark, screenshot, guide (ADR-0066 M7, U1–U10) | ✅ PR #183 | 1 |
| F2.22d2a | **Menu Aggiungi, linee di ottava, Canc sugli oggetti, gruppi irregolari in note normali**: menu *Aggiungi* con i gruppi irregolari e le linee 8va, 8vb, 15ma, 15mb (le note restano ferme sul rigo e suonano un'ottava sopra o sotto); Canc toglie linee di ottava, legature, dinamiche, forcelle, cambi di chiave e d'armatura; `Command::PlainValues`; testi nelle 6 lingue, benchmark, screenshot, guide (ADR-0066 V1–V8) | ✅ PR #184 | 1 |
| F2.22d2b | **Armature e ritrascrittura**: dialogo *Armatura di chiave…* nel menu Aggiungi (15 tonalità, maggiore o minore, tutti gli strumenti, dall'inizio della prima battuta selezionata) e comando *Riscrivi secondo l'armatura* nel menu Modifica, che cambia solo la grafia (ADR-0066 V9–V10, Q1–Q9) | ✅ | 1 |
| F2.22d3 | **Ripetizione di battuta (%)**: comando (svuota le battute e mette il segno, ADR-0026 X4), disegno, lettura; solo il segno di una battuta (ADR-0066 R1–R10) | ✅ | 0,5–1 |
| F2.22h | **Il motivo di un rifiuto a schermo**: un breve messaggio in basso sopra la partitura, che sparisce da solo, con le frasi che oggi sente solo il lettore di schermo (ADR-0066 W1–W8, che cambiano L7); prima di F2.22e | ✅ | 0,5–1 |
| F2.22e1 | **Strumenti, modello**: tipo di strumento (30 tipi in ordine di partitura, dall'ottavino al contrabbasso), comandi per aggiungere e togliere una traccia intera in un passo di annullamento, pause di battuta intera, gruppi che si restringono, posizione automatica, formato del file versione 7 con migrazione e file "golden" (nuovo ADR-0068, scelte Z1–Z4, Z6, Z7) | ✅ PR #188 | 1 |
| F2.22e2 | **Strumenti, finestra**: dialogo *Strumenti…* nel menu Aggiungi (elenco e strumenti della partitura, OK applica tutto come un solo passo), messaggio nella partitura vuota, nomi nella lingua dell'interfaccia, testi nelle 6 lingue con ricerca terminologica e verifica dell'ordine di partitura sulle fonti, screenshot, guide (ADR-0068 IN8, scelte Z5, Z8–Z10, AA1–AA9); M2B ne ha bisogno | ✅ PR #189 | 1 |
| F2.22e3a | **Nomi degli strumenti sulla partitura**: modello (abbreviazione, cambio del nome), file versione 8, nome intero al primo sistema e abbreviato ai seguenti, rientro del margine (ADR-0068 AC1–AC7, AC9) | ✅ PR #192 | 1 |
| F2.22e3b | **Abbreviazioni e cambio dei nomi dalla finestra**: abbreviazioni dei 30 strumenti nelle 6 lingue, numeri anche nelle abbreviazioni, finestra con *Nome* e *Abbreviazione* (doppio clic sul nome o *Nomi…*), guide (ADR-0068 AC8–AC10, AD1–AD5, AE1–AE8); prima di chiudere F2B | ✅ PR #193 | 1 |
| F2.22f1 | **Dinamiche e forcelle dalla finestra**: finestra *Dinamica…* (Ctrl+D), sottomenu *Dinamiche* e *Forcelle*, tasti `<` e `>` (ADR-0066 AB1–AB6); M2B ne ha bisogno | ✅ PR #190 | 1 |
| F2.22f2 | **Legature di portamento e grafia di una nota dalla finestra**: S sulla selezione e nell'inserimento note, X per cambiare lato, J per passare da una grafia all'altra (Do♯ ↔ Re♭; ADR-0066 AB7–AB10, Q10); M2B ne ha bisogno | ✅ PR #191 | 0,5–1 |
| F2.22g | **Ripetizioni di due e quattro battute**: comando, segni a cavallo delle stanghette, battute tenute sullo stesso sistema (ADR-0066 R1); AG1–AG10 | ✅ | 1 |
| F2.22b1 | **Inserire e togliere battute dalla finestra**: Ins, Ctrl+B, *Inserisci battute…* (Ctrl+Ins), *Elimina le battute selezionate* (Ctrl+Canc), pause di battuta intera su ogni rigo (ADR-0066 AH1–AH4) | ✅ PR #197 | 1 |
| F2.22b2 | **Metri dalla finestra**: finestra *Indicazione metrica…* (Maiusc+M), metri misti con il raggruppamento chiesto subito, cambi di metro, doppio clic sul tempo disegnato, *Raggruppa i movimenti…* (ADR-0066 AH5–AH10) | ✅ PR #198 | 1 |
| F2.22b3 | **Battute irregolari e numeri di battuta**: finestra *Proprietà della battuta…* (levare, incomplete o più lunghe, libere, non contate, numerazione), numeri disegnati all'inizio di ogni sistema, + e − sopra le battute (ADR-0066 AH11–AH14) | ✅ PR #199 | 1–2 |
| F2.22b5 | **Rifiniture del levare**: riportando la prima battuta a *Normale*, *Escludi dal conteggio delle battute* si spegne da solo; da normale a levare le pause iniziali si tolgono quando le note stanno alla fine, così andata e ritorno coincidono. Prima di F2.22b4 | ✅ PR #200 | 0,5 |
| F2.22b4 | **Tempo ordinario e tagliato** (C e C tagliato): oggi non sono nel modello; cambio di formato del file con migrazione. Prima una breve analisi con le scelte del proprietario | ✅ PR #202 | 1 |
| F2.23a | **Benchmark di fase, le misure**: `cargo xtask timings` (tempi veri, anche in una finestra), benchmark con molti abbellimenti e note lunghe; risultati nell'ADR-0007. Partitura normale entro tutti i budget; scorrimento 165 e zoom 136 fotogrammi/s senza GPU | ✅ PR #203 | 1 |
| F2.23b | **Abbellimenti nell'esecuzione** (D5): via la ricerca della nota precedente fra tutte quelle dello strumento; il risultato suonato resta identico, il guadagno si legge nel benchmark `graces`. Prima una breve analisi | ✅ PR #204 | 0,5 |
| F2.24a | **Chiusura fase, le guide**: il primo capitolo diviso in quattro, nuovo capitolo *Il tuo primo brano* con i tasti provati da un test, testi superati corretti | ✅ PR #205 | 1 |
| F2.24b | **Chiusura fase, tappa M2B**: prova a mano su Linux e Windows, riassunto della fase nella ROADMAP, stime e decisioni aperte riviste | 🔄 | 0,5 |

- **F2.15c** Trovato il 2026-12-01 eseguendo `cargo xtask check` per F2.15b: il test
  `any_text_and_selection_are_described_exactly` (`crates/ui/tests/field_access.rs`) si aspetta un
  inizio di parola in più, alla fine del testo, che la descrizione non riporta. Seme e testo ridotto
  nella ROADMAP. Decisione presa il 2026-12-01: aveva ragione il widget (un inizio di parola dentro
  l'ultimo grafema non ha un carattere da indicare); corretto l'oracolo del test, seme salvato, un
  caso fisso aggiunto; nessun codice di libreria cambiato.
- **F2.16** **Fatto il 2026-12-03 (ADR-0056 Accepted).** In tre stadi come F1.06. Prima di
  partire il proprietario ha deciso: le scelte di incisione dell'utente stanno nel documento come
  strato a sé (A); vista a pagine **e** vista continua (B); prototipo dentro il passo (C). Analisi
  con le fonti (Gourlay 1987, Hegazy e Gourlay 1987, tesi di Renz 2002, LilyPond, MuseScore) in
  `spikes/engraving/ANALYSIS.md`, domande Q1–Q8 approvate come raccomandate; prototipo
  `spikes/engraving` con un test oracolo (aggiornamento incrementale identico all'incisione da
  zero, tre bug iniettati presi) e misure: partitura normale, ogni modifica ≤ 0,8 ms; pesante, una
  nota 0,1–4,6 ms, un cambio di chiave lungo 499 battute 17–18 ms, cache 107 MB. Da qui tre
  raccomandazioni nuove approvate: sistemi incisi solo quando servono, elementi compatti in una
  sola copia, nuove interruzioni ≤ 1 ms sulla partitura pesante. ADR-0056 EG1–EG13.
- ✅ **Decisione F2.18 (D14), chiusa il 2026-12-03 in F2.18a:** algoritmo di spaziatura (esistono approcci noti in letteratura, es.
  quelli basati sulle durate e sulle "molle"): Claude fa una ricerca e propone.
- **F2.17a** **Fatto il 2026-12-03.** Scelte M1–M6 del proprietario: `Bravura.json` dalla stessa
  release del font (1.482, OFL) in `assets/fonts/bravura/`; nomi e codici SMuFL scritti da noi
  (il `glyphnames.json` di SMuFL non ha una licenza propria) e verificati contro i contorni del
  font; tabella generata in Rust (`src/smufl/table.rs`) e verificata da un test, niente JSON
  all'avvio; tabella in `notation-layout`; passo diviso in F2.17a e F2.17b; armature oltre i sette
  accidenti con doppi diesis e doppi bemolle. Precisazione di ADR-0056 EG12 approvata: la libreria
  non dipende da `orchestra-text` finché il suo codice non ne ha bisogno (oggi solo i test).
- **F2.17b** Primitive come elementi compatti (ADR-0056 EG9) in spazi del rigo: rigo a cinque
  linee con gli spessori di Bravura, chiavi alla loro linea, armature fino a ±14 quinte (ADR-0023)
  nell'ordine tradizionale, con doppi diesis e doppi bemolle oltre il settimo (scelta M6; la
  semplificazione enarmonica resta alla trasposizione), indicazioni di metro in cifre anche
  additive (3+2+2/8), stanghette semplici, doppie, finali e di ritornello. **Scena campionario**
  negli screenshot, fuori dalle guide (scelta M7), con il piccolo ponte fra elementi incisi e
  lista di disegno.
- **F2.17b** **Fatto il 2026-12-03.** Scelte P1–P7 approvate come raccomandate: elementi da 16
  byte (ID del modello, coordinate `i16` in 1/256 di spazio, indice del glifo o lunghezza della
  linea, tipo che decide lo spessore dai valori di Bravura); y verso il basso dalla linea più alta
  del rigo; il ponte verso la lista di disegno in `ui` (`record_items`); tonalità oltre i sette
  accidenti con i doppi in fondo, come LilyPond (non esiste uno standard); posizioni dell'armatura
  per regola (schemi della chiave di violino spostati dalla chiave, schema basso per i diesis della
  chiave di tenore, primo candidato senza tagli addizionali); metri impilati e centrati, gruppi
  additivi uniti dal segno più; campionario `engraving-specimen` fuori dalle guide, controllato a
  occhio dal proprietario. `notation-layout` vieta gli indici che possono andare in panic.
- **F2.18a** **Fatto il 2026-12-03.** Diviso in F2.18a/b/c dal proprietario. Scelte S1–S10
  approvate come raccomandate e scritte come "Regole d'incisione v0" (R1–R9) in ADR-0056: molle di
  Gourlay con a = 0,6 e s₀ = 2,4 spazi (i valori di LilyPond), la croma come durata di riferimento
  fissa per tutta la partitura (non battuta per battuta come LilyPond), gambi in giù sulla linea
  centrale, lunghi 3,5 spazi e fino alla linea centrale, travature per movimento della suddivisione
  della battuta con le mezze battute in 4/4, alterazioni per stato della battuta senza alterazioni
  di cortesia, seconde e alterazioni impilate negli accordi, pause e punti secondo l'uso, altezze
  scritte di default. Modulo `cell` con i test di ogni regola.
- **F2.18b1** **Fatto il 2026-12-03.** F2.18b diviso in F2.18b1 e F2.18b2 dal proprietario; scelte
  T1–T8 approvate come raccomandate (aste per rigo su più molle alla Haken e Blostein, la durata più
  breve che suona con le note tenute, margine 0,3, prefisso e stanghette dedotte, documento
  dimostrativo costruito in `app`, fila posata alla forza naturale senza travature, taratura a
  occhio, moduli `column` e `line`). Guardando lo screenshot il proprietario ha trovato gambi di
  spessore diverso (corretto: il ponte verso il disegno usa comandi di linea, ADR-0039 D7) e crome
  che sembrano semiminime senza travatura: scelta A, le travature (F2.18c) prima del motore
  incrementale (F2.18b2), e la taratura dei valori provvisori dopo le travature.
- **F2.18c1** **Fatto il 2026-12-03.** Diviso in F2.18c1 e F2.18c2 dal proprietario. Scelte B1–B7
  approvate come raccomandate: tipo di elemento `Beam` (sempre 16 byte, dislivello in 1/16 di spazio
  nell'ultimo byte libero), inclinazione v0 (metà dell'intervallo fra la prima e l'ultima nota, al
  massimo uno spazio, orizzontale se concava), altezza dalle lunghezze di LilyPond, travature
  secondarie a 0,75 spazi, monconi rivolti all'indietro tranne sul primo gambo, travature calcolate
  nella posa della fila, taratura a occhio. Dopo la prova a occhio del proprietario: i gambi finiscono
  sulla linea centrale della travatura (prima sporgevano dai bordi inclinati); spaziatura tarata in
  tre giri a s₀ = 2,0, a = 0,7, margine 0,45 (ADR-0056 R1 tarata).
- **F2.18c1** Da F2.18b1 (opzione A): la taratura a occhio dei valori provvisori, sulla vista
  continua con le travature. Da F2.18a: oltre ai valori provvisori qui sotto, anche gli spazi fra alterazione e
  testa (0,2), testa e punto (0,25) e fra due punti (0,2); la colonna con la pausa di battuta
  intera si centra nella battuta.
- **F2.18c1** Da F2.17b: due valori provvisori da tarare con la spaziatura: lo spazio fra gli
  accidenti dell'armatura (`KEY_SIGNATURE_GAP`, 0,12 spazi) e gli spazi chiave → armatura →
  metro → prima nota (oggi li sceglie chi chiama; il campionario usa 1,5 spazi). Da verificare
  anche, in un campionario o su una fonte, le posizioni dell'armatura delle chiavi rare (soprano,
  mezzosoprano, baritono), oggi date dalla regola.
- Da F2.17a: le indicazioni di metro **C** e **C tagliato** non esistono nel modello (gruppi e
  denominatore soltanto); serviranno un passo sul modello e una versione del formato del file.
- **F2.18** Da ADR-0056: S1 e S2 (celle e colonne) per un rigo e una voce, con elementi compatti
  (EG9, circa 16 byte) e la memoria per cella misurata di nuovo; il test oracolo a proprietà
  (EG13: incrementale = da zero dopo comandi casuali); il test dei numeri sulle tre piattaforme e
  il `log2` deterministico (EG8). Le battute si vedono nella vista continua (EG10).
- **F2.19** Da ADR-0056 EG3: le marcature estese in S4 e l'indice degli oggetti disegnati, che
  trova dove stava un oggetto rimosso o spostato.
- **F2.18c2** **Fatto il 2026-12-03.** Scelte M1–M4 approvate come raccomandate: benchmark Gungraun
  di celle, colonne, fila con travature e partiture intere (i dati in ingresso restituiti, così la
  loro distruzione non si misura: nel primo giro era il 70% del caso pesante); memoria per cella
  misurata (1,34–1,40 KB, circa 40 MB sulla partitura pesante) con un **tetto provvisorio di 1 500
  byte** approvato dal proprietario; test dei numeri sulle tre piattaforme con il file golden
  `tests/golden/row.txt`. Una nota ≈ 1 ms da reincidere, la partitura normale ≈ 41 ms da aprire.
- **F2.18b2a** **Fatto il 2026-12-03.** F2.18b2 diviso in F2.18b2a e F2.18b2b dal proprietario;
  scelte E1–E6 approvate come raccomandate. Colonne da 64 a 40 byte, intervalli da 32 a 24: memoria
  1 148–1 203 byte per cella (≈ 34 MB sulla partitura pesante), tetto del test portato a **1 300**
  (approvato dal proprietario: la stima di 1 200 era appena sotto la misura). `Engraver`: una nota
  ricalcola 1 cella e 1 colonna; una chiave che vale fino alla chiave successiva ricalcola solo le
  battute in mezzo; ogni caso confrontato con un'incisione da zero dopo annulla e ripeti; la vista
  continua usa il motore, identica bit per bit. Resta aperto l'obiettivo di circa 1 KB per cella
  (ADR-0056 EG9): il prossimo margine è nella struttura della cella (176 byte, quasi tutti contesto
  e intestazioni dei vettori).
- **F2.18b2** Da F2.18c2 (scelta del proprietario): compattare colonne (64 byte) e intervalli degli
  eventi (32 byte), che ripetono le stesse informazioni, verso circa 1 KB per cella (≈ 30 MB sulla
  partitura pesante, l'obiettivo di ADR-0056 EG9 con i sistemi fuori vista non tenuti), poi
  abbassare il tetto del test della memoria.
- **F2.18b2b** **Fatto il 2026-12-04.** Oracolo a proprietà (`tests/oracle.rs`): comandi casuali
  su eventi, chiavi, armature (anche a metà battuta e proprie di uno strumento), metri, battute
  irregolari e raggruppamenti, battute inserite e tolte, annulla e ripeti; pianoforte e clarinetto
  in Si♭, altezze scritte o reali. Ha trovato tre errori, corretti con le scelte del proprietario
  (ADR-0056 C1, C2): travature non rifatte dopo un metro che lascia la battuta lunga uguale (la
  disposizione dei movimenti ora è tenuta una volta per battuta, `MeterMap::beat_counting`), la
  chiave iniziale di un rigo ignorata, l'arresto anticipato che si fermava su un cambio nascosto
  (ora ogni cambio di chiave o armatura ha una **portata**). Ogni errore è anche un test fisso.
  Benchmark `update`: una nota 0,13 / 0,71 milioni di istruzioni (normale / pesante). F2.18 completo.
- **F2.23a** **Fatto il 2027-01-01 (PR #203; AJ1–AJ8 come raccomandate).** Tempi veri sulla macchina di
  sviluppo (Intel N150, più debole del portatile di riferimento), tabelle nell'ADR-0007: circa 4
  istruzioni per nanosecondo, non 1 o 1,5, quindi le stime in millisecondi delle note qui sotto sono
  troppo alte. La partitura normale è entro tutti i budget. Sulla pesante, dove sono obiettivi,
  **il proprietario ha scelto di lasciare così** (comandi rari o sforamenti piccoli; tempo peggiore):
  apertura 1105 ms, tonalità 538, strumento aggiunto 407, metro 119, riscrittura di 60 battute 33,
  esecuzione dopo una dinamica 1,7. Incidere solo le battute in vista richiederebbe un nuovo ADR. Anche le
  **note lunghe** (D6) restano così: l'aggiornamento costa quanto un ricalcolo (≈ 4 ms su 1 000 battute
  di note sovrapposte), ma non per `Summary::new`. La GPU non va rimisurata. L'inchiostro delle
  dinamiche (F2.19d1) non è stato misurato da solo.
- **F2.23b** **Fatto il 2027-01-01 (PR #204; AK1–AK5 come raccomandate).** Un indice delle note di ogni
  voce con abbellimenti (`perform/voice_notes.rs`) al posto di tre ricerche fra tutte le note: 969 → 67
  milioni di istruzioni con 4 000 acciaccature, 204 → 53 con 4 000 appoggiature, il resto invariato
  (+3 % per una nota modificata fra gli abbellimenti). Le vecchie ricerche restano nei test come
  riferimento. Il punto D5 della revisione è chiuso e F2.23 è completa.
- **Finestra della spaziatura** (quando si farà) Da F2.23a: cambiare la spaziatura della partitura
  pesante costa ≈ 160 ms; con un cursore da trascinare si noterebbero. Da riprendere allora, per
  esempio ricostruendo prima le colonne in vista.
- **F2.23** (**misurato in F2.23a**) Da F2.18b2b: un cambio di armatura vicino all'inizio della partitura pesante tocca circa
  30 000 celle e 1 000 colonne, stimato ≈ 1,4 s, molto oltre i 16 ms (misurato: dieci battute dalla
  fine 12,1 milioni di istruzioni). Deciso in F2.23a: resta così. Le alternative erano incidere solo le battute in vista (EG6 esteso
  alle celle) oppure ottimizzare celle e colonne.
  **Misurato in F2.22d2b** (benchmark `key_step`, tonalità iniziale cambiata dalla finestra): 57
  milioni di istruzioni sulla partitura di riferimento, dentro il budget di 50 ms; 1737 milioni sulla
  pesante, circa un secondo. Il costo è lineare nelle celle e il profilo non mostra sprechi.
- **F2.19a1** **Fatto il 2026-12-04.** F2.19 diviso dal proprietario in a1, a2, b, c. Scelte:
  tutti i segni che il modello tiene sugli accordi; posizioni di Gould (*Behind Bars*); bequadri
  solo verso un'armatura senza alterazioni (anche nel prefisso); arpeggi come segmenti di Bravura
  con il contorno ruotato in `ui` (ADR-0039 non ruota); segni dal lato del gambo delle travature in
  su spostati dalla fila oltre la travatura vera. ADR-0056 R14–R19. Trovato a occhio: uno staccato
  su una nota su una linea toccava la testa (corretto: primo spazio libero). Trovato dall'oracolo:
  le battute con un cambio di armatura a metà dentro la portata di un cambio (corretto). Celle
  +2,9% di istruzioni sulle partiture senza segni, fila +0,3%; memoria 1 226 byte per cella. Chiusa
  la nota di F2.18b2b sull'armatura a metà battuta.
- **F2.19a2** **Fatto il 2026-12-04.** F2.19a2 diviso dal proprietario in a2 (gruppi
  irregolari) e a3 (abbellimenti). Scelte: lato dei gambi; `Auto` senza parentesi sotto una sola
  travatura; gruppi oltre la stanghetta rimandati a F2.19b (sola cifra fino ad allora);
  abbellimenti al 70% segnati nel byte libero dell'elemento (per F2.19a3). ADR-0056 R20–R22.
  Memoria 1 250 byte per cella (+24, il vettore dei gruppi), 50 sotto il tetto: da qui il passo
  di compattazione F2.19a2b prima degli abbellimenti.
- **F2.19a2b** **Fatto il 2026-12-04.** Approvato come proposto ed esteso a tutti i sette vettori
  della cella e (detto al proprietario) ai tre di ogni gruppo di travatura: sezioni fisse
  `Box<[T]>`, bozza privata `Draft` durante l'incisione. Memoria 1 157 / 1 105 byte per cella
  (prima 1 250 / 1 192), struttura della cella 200 → 144 byte, tetto del test 1 250 byte. Costo
  circa +0,6% di istruzioni per cella (i vettori dei gruppi costruiti della misura esatta).
- **F2.19a3** **Fatto il 2026-12-04.** Scelte: gambi sempre in su; barretta come glifo di Bravura
  agli ancoraggi della bandierina; Nachschlag prima della nota seguente (a destra dell'ultima a fine
  battuta); niente segni sugli abbellimenti per ora. Le alterazioni degli abbellimenti aggiornano lo
  stato della battuta (come LilyPond; R26, modificabile). ADR-0056 R23–R26. Trovati: un costo fisso
  del 5,9% sulle celle senza abbellimenti (ora +0,2%) e un errore di F2.19a2 nel motore (le battute
  vicine a un gruppo irregolare), corretto con un test fisso.
- **F2.19b1** **Fatto il 2026-12-04.** F2.19b diviso dal proprietario in b1 e b2. Scelte: altezza
  della curva dalla lunghezza (regola di LilyPond, un elemento per legatura); lato opposto al gambo,
  accordi divisi; mezze legature agli a capo già ora; indice EG3 spostato in F2.20 (oggi S4 non è in
  cache). ADR-0056 R27–R29. Trovato a occhio: la mezza legatura entrante cominciava sopra
  l'indicazione di metro (corretto con `PlacedBar::prefix_end`). Memoria 1 173 byte per cella.
- **F2.19b2** **Fatto il 2026-12-04.** Scelte: due elementi per legatura di portamento (curva e
  picco); lato ed estremi secondo Gould; legature e parentesi oltre la stanghetta in un solo passo.
  ADR-0056 R30–R32, R22 completata. Trovato a occhio: gli estremi cadevano sugli staccati (ora
  scavalcano i segni della propria nota). Nessuna memoria in più per cella; nella fila della
  partitura full circa il 7% delle istruzioni.
- **F2.19c1** **Fatto il 2026-12-05.** F2.19c diviso dal proprietario in c1 (dinamiche e forcelle)
  e c2 (linee d'ottava, che il modello non ha). Scelte D1–D10 come raccomandate; D6 cambiata con
  l'ok del proprietario durante il passo: centro ottico (`opticalCenter` di Bravura) invece del
  centro del riquadro. Regola della stanghetta prima della dinamica (`to-barline` di LilyPond),
  trovata a occhio. ADR-0056 R33–R36. Fila della partitura completa −31% di istruzioni (prima versione
  +16%, fermata dal controllo dei benchmark; opzione 2 del proprietario: costo ridotto, anche
  correggendo `staff_items` delle legature di portamento, con file identiche); nessuna memoria in
  più per cella. **D10** non fattibile come proposta (le legature di portamento sono
  ordinate per ID, ADR-0024 §7): opzione 1 del proprietario, un indice per posizione nel motore con
  la cache di S4 (vedi la nota di F2.20).
- **F2.19c2a** **Fatto il 2026-12-06.** F2.19c2 diviso dal proprietario in c2a (modello) e c2b
  (incisione). Scelte O1–O8 come raccomandate (ADR-0024 §14, precisazioni di ADR-0026 §13 e di
  ADR-0029 "versione 2"). La voce della scaletta parlava di un "effetto sul playback": vince
  ADR-0024 C1, confermato dal proprietario, le linee non cambiano il suono (un test di `playback`
  lo verifica). Formato del file versione 2, prima migrazione reale (`v1 → v2`, solo il numero);
  le sei impronte delle partiture di riferimento aggiornate in un commit a sé (cambia solo il byte
  della versione). Per F2.19c2b: `OttavaReach` riporta anche la battuta della fine quando la fine
  cade al suo inizio (una cella in più, per prudenza).
- **F2.19c2b** **Fatto il 2026-12-06.** Scelte P1–P9 come raccomandate (ADR-0056 R37–R40): teste
  spostate nella cella (abbellimenti compresi, alterazioni sulle altezze scritte), la linea nella
  fila (sigle di MuseScore, "(8)" dopo l'a capo, trattini fino all'ultima testa, gancio, fuori da
  tutto compreso le dinamiche), il motore da `ottavas_changed`. Trovato a occhio: la sigla partiva
  dalla nota principale, a destra delle sue appoggiature (ora parte dalla prima). Celle +0,4%, fila
  da −0,25% a −2,5%. Con F2.19c2a, F2.19c2 è fatto.
- **F2.19d1** **Fatto il 2026-12-06.** F2.19d diviso dal proprietario in d1 (parole) e d2
  (espressioni). Scelte T1–T7 come raccomandate; ADR-0057 Accepted (Source Serif 4 Italic, una
  parola composta dal motore, un elemento `TextGlyph` per glifo); ADR-0056 R41–R43. Il controllo dei
  benchmark ha fermato la prima versione (+21% sulla fila della partitura completa, un compositore
  per fila): opzione A del proprietario, `Words` tenuto dal chiamante con una cache delle parole
  (precisione di ADR-0057 ST2). Il +10,3% rimasto (due oggetti prima saltati, ora disegnati) è
  accettato con il trailer `Bench-regression: accepted` (ADR-0017 §6).
- **F2.19d2** **Fatto il 2026-12-06.** Analisi di tre strade (A: un oggetto "testo del rigo" con
  file v3; B: le espressioni sono dinamiche a testo libero, come in Dorico; C: rimandare): il
  proprietario ha scelto **B** e approvato ADR-0024 §15. Nessuna modifica al codice: due test fissano
  incisione e playback. Il file resta alla versione 2. Con F2.19d1, F2.19d e quindi tutto F2.19 sono
  fatti.
- **F2.20b2** **Fatto il 2026-12-11.** Scelte Z1–Z4 come raccomandate (precisazione di ADR-0060
  SP8): densità e fattore per battuta come scala applicata alla forza (opzione B, O(1) per battuta,
  nessuna cella letta), contrasto e margine come `SpacingRule` che ricostruisce tutte le colonne,
  battute riscalate segnalate come cambiate (la vista a pagine non ridispone più tutto), forza 1 =
  spaziatura naturale alla densità scelta. Con F2.20b2 anche F2.20b è fatto.
- **F2.20a3c** **Fatto il 2026-12-10.** Profilato prima: il profilo era circa un quinto della
  riga, e un rettangolo esatto per elemento non stava nella memoria (l'85 % degli elementi esce dal
  rigo). Opzione A del proprietario: due rettangoli per colonna ritmica, sopra e sotto il rigo
  (`ColumnInk`, 12 byte; 1 215 byte per cella), letti dalla riga invece degli elementi copiati
  (ADR-0056 R64). Gambi e code contati a parte (nei rettangoli allontanavano i righi fino a 3
  spazi). Distanze: 4 su 153 più larghe di 0,4–1,0 spazi sulla "plain", 1 di 0,2 sulla "full".
  Celle +18 % nella prima versione; opzione 3 del proprietario (ottimizzare): finali riga −12,7 % /
  −1,9 %, pagine −8,1 %, celle +8/+11 %, incisione completa +6/+7,5 %, cambi di armatura e di metro
  +6,5/+7 %; regressione accettata dal proprietario (`Bench-regression: accepted`).
- **F2.20a3b** **Fatto il 2026-12-09.** Scelte B1–B10 come raccomandate (ADR-0059). Interruzioni
  di sistema e di pagina prima di una battuta, legate al suo ID, cancellate con lei; file versione 4
  con la sezione `layout`; punti fissi della ripartizione, il sistema prima giustificato. Mettere
  un'interruzione sulla partitura pesante: 32 000 istruzioni.
- **F2.20a3a** **Fatto il 2026-12-09.** F2.20a3 diviso dal proprietario in a3a (sistemi e pagine)
  e a3b (interruzioni forzate, file v4). Scelte P1–P9 come raccomandate (ADR-0056 R58–R63), salvo
  P7 (profili per cella), spostato in F2.20a3c. Trovati dall'oracolo: un'armatura uguale a quella in
  vigore cambia la stanghetta prima di lei, un cambio d'armatura cambia i bequadri dei cambi
  successivi, un cambio di metro tocca i sistemi disposti (corretti); un errore del motore già su
  `main` (i gruppi irregolari accanto alle battute inserite o tolte), corretto. Una nota ripartita
  di nuovo sulla partitura pesante: 0,15 milioni di istruzioni (obiettivo 1 ms).
- **F2.20a2b** Diviso dal proprietario il 2026-12-08 in b1 (documento, comandi, formato v3, ADR) e
  b2 (disegno). G1–G4 e G6 approvati come raccomandati; G5 si decide in b2. Oggi nessun comando
  aggiunge, toglie o riordina le tracce: l'ADR fissa già come i gruppi seguiranno quei comandi.
  Da G3: i gruppi automatici per famiglia (legni, ottoni, archi) arriveranno con la libreria degli
  strumenti, quando il modello saprà la famiglia di uno strumento.
- **F2.20a2a2** **Fatto il 2026-12-07.** D1–D4 ed E1–E4 come raccomandate (ADR-0056 R51–R54):
  graffa di Bravura come nuovo tipo di elemento, linea d'inizio attraverso tutti i righi, dinamiche
  del pianoforte al centro fra i righi, strisce dello screenshot a 4 spazi dall'ingombro precedente.
  Trovato dall'oracolo: `Engraver::walk` si fermava prima della battuta dopo una battuta cancellata
  (errore già su `main`), corretto. Benchmark: riga normale +68 %, riga della partitura completa
  +26 % (circa mezzo millisecondo contro i 16 ms); il proprietario ha scelto l'opzione A
  (accettare con il trailer `Bench-regression: accepted`) e rimandato l'opzione B a F2.20a3.
- **F2.20a2** Diviso dal proprietario il 2026-12-07 in F2.20a2a (distanze e pianoforte, senza
  cambiare il file) e F2.20a2b (gruppi di strumenti, formato v3); D1–D4 come raccomandate. Poi,
  trovato all'inizio del lavoro: con la y misurata dal primo rigo le coordinate a 16 bit (±128
  spazi, EG9) non bastano per più di una dozzina di righi distanziati davvero, e una lista unica
  perde il rigo di ogni elemento; il proprietario ha scelto l'opzione A (una lista per rigo, nelle
  sue coordinate) e diviso ancora F2.20a2a in a2a1 (coordinate per rigo) e a2a2 (distanze).
- **F2.20a1** **Fatto il 2026-12-07.** F2.20 diviso dal proprietario in a1–a4. Scelte V1–V7 come
  raccomandate (ADR-0056 R44–R48), più i gambi delle celle a più voci che non raggiungono la linea
  centrale (Gould, approvato). Trovato dai test: le travature di mezza battuta in 4/4 non si
  univano con due voci. Benchmark: opzione B del proprietario (cercare ancora): il profilo ha
  trovato due costi più vecchi (trasposizione di un unisono per ogni nota, somma della fine di
  ogni evento), tolti; celle −11% e incisione completa −7% rispetto a `main`.
- **Limiti noti di F2.20a1**: travature di due voci che si toccano; abbellimenti della voce
  inferiore con il gambo in su; una pausa di battuta intera accanto alle note di un'altra voce non
  è centrata (sta all'inizio della battuta); la direzione dei gambi scelta dall'utente (scelta di
  incisione, EG11) arriva con la modifica in F2.22.
- **Limiti noti di F2.19d1**: il *niente* nello stile testuale non è disegnato; le parole non
  allargano la spaziatura; il corsivo, più sottile delle dinamiche di Bravura, è da valutare a
  occhio (alternativa: Edwin, licenza da verificare); distanze provvisorie (corpo 2,2, trattino 0,5
  ogni 1,5, 0,4 dopo la parola).
- **Limiti noti di F2.19c2b**: le linee non allargano la spaziatura né la distanza fra i righi; una
  legatura di valore che entra o esce da una linea unisce due altezze scritte diverse; distanze
  provvisorie (1,0 dal rigo, margine 0,5, trattino 0,5 ogni 1,0, gancio 1,0), da tarare a occhio.
- **Limiti noti di F2.19c1**: due dinamiche su note vicine possono toccarsi (le dinamiche non
  allargano la spaziatura); dinamiche sopra il rigo per le voci cantate e fra i due righi del
  pianoforte rimandate a F2.20; distanze provvisorie (1,0 dal rigo, margine 0,5, apertura 1,0,
  distanza 0,5), da tarare a occhio.
- **Limiti noti di F2.19b2**: legatura che attraversa una fila intera; legature fra voci diverse o
  con abbellimenti; accenti e marcati che con una legatura dovrebbero stare fuori dalla curva; la
  parentesi oltre la stanghetta non è nello screenshot (solo nei test).
- **Limiti noti di F2.19b1**: una legatura da una nota puntata non comincia dopo il punto; la mezza
  legatura entrante sceglie il lato dalla sola testa d'arrivo (approssimato per gli accordi).
- **Limiti noti di F2.19a3** (da riprendere quando servono): segni, punti e legature sugli
  abbellimenti; le seconde negli accordi di abbellimenti (teste nella stessa colonna).
- **Limiti noti di F2.19a1** (da riprendere quando servono): le chiavi d'ottava cambiate a metà
  battuta restano a grandezza piena (SMuFL non ha la forma di cambio); il trillo non mostra
  alterazioni doppie o microtonali della nota ausiliaria; i tagli del tremolo non allungano il
  gambo quando sono molti; le distanze dei segni (0,25, 0,3, 0,5 spazi) sono provvisorie, da
  tarare a occhio.
- **F2.23** Da F2.19d1 (scelta del proprietario): rendere più veloce la lettura dell'inchiostro
  delle dinamiche (`dynamics::staff_ink`, che scorre tutti gli elementi delle battute raggiunte):
  in F2.19d1 due oggetti in più nella fila della partitura completa sono costati +10,3% (solo
  `Item::bounds` da 0,32 a 0,46 milioni di istruzioni), accettato con il trailer.
- **F2.23** Da F2.18c2: una colonna costa ≈ 150 000 istruzioni (≈ 0,15 ms), dominate dai confronti
  fra durate esatte; da ottimizzare se le misure sul portatile di riferimento lo chiedono. Aprire la
  partitura pesante costa ≈ 1,3 miliardi di istruzioni (≈ 1,3 s, il caso di stress).
- **F2.20b** Requisito del proprietario (2026-12-03, F2.18c1): i valori di spaziatura tarati in
  F2.18c1 sono solo i predefiniti; l'utente deve poter rendere la scrittura più fitta o più larga,
  con ampio margine, **globalmente** (impostazione dell'impaginazione: s₀, a, margine), **per
  battuta** e **per passaggio** (un tratto di battute, come fattore di spaziatura). Sono scelte di
  incisione nel documento (ADR-0056 EG11): legate agli ID delle battute, modificate solo con
  comandi (un solo annulla), salvate nel file con una nuova versione e la sua migrazione; nella
  regola dello spazio diventano un fattore per battuta (l'architettura non cambia). Dopo F2.20,
  perché sistemi e giustificazione servono a vedere l'effetto di una regolazione locale. Da decidere
  all'inizio del passo: limiti, interfaccia, interazione con la giustificazione. Diviso dal
  proprietario (2026-12-10) in F2.20b1 (modello e file, fatto) e F2.20b2 (incisione); l'interfaccia
  arriva con F2.21/F2.22.
- Da F2.18c1: una formula di spaziatura alternativa a Gourlay ("a potenza": spazio proporzionale a
  una potenza della durata minore di 1), se il proprietario vorrà semiminime vicine e minime larghe
  insieme: Gourlay aggiunge lo stesso spazio a ogni raddoppio. Sarebbe una precisazione di ADR-0056
  R1.
- **F2.20** Da F2.19c2b: anche le linee d'ottava (come le dinamiche) dovranno contare nella
  distanza fra i righi.
- **F2.20** Da F2.19c1 (D10, opzione 1 del proprietario): con la cache di S4, un indice per
  posizione delle legature di portamento nel motore, così una fila trova le sue con una ricerca
  invece di scorrere tutta la lista di ogni strumento (oggi il modello le ordina per ID).
- **F2.20** Da ADR-0056: S3, la vista a pagine e le interruzioni forzate, prima scelta di incisione
  dell'utente nel file (EG11: nuova versione del formato con migrazione, ADR-0029); nuove
  interruzioni dal sistema modificato in poi, **≤ 1 ms sulla partitura pesante** (EG5: forza di
  ogni riga risolta in modo esatto, coda fermata quando le interruzioni tornano a coincidere); la
  riottimizzazione completa come comando esplicito.
- **F2.20a3c** Da F2.20a2a2 (opzione B, rimandata dal proprietario; P7 di F2.20a3a, rimandato a un passo a sé): ogni cella tiene in S1 il
  proprio profilo verticale e la riga si limita a unirli, così le righe in cache dei sistemi
  recuperano il costo accettato in F2.20a2a2 (riga normale +68 %, partitura completa +26 %).
- **F2.21** Da F2.18b1: il ponte verso il disegno (`ui::record_items`) disegna le linee del rigo, i
  gambi e le stanghette come comandi di linea, il cui spessore il renderer arrotonda una volta sola
  ai pixel (ADR-0039 D7); i rettangoli pieni, allineati bordo per bordo, davano gambi di 1 o 2 pixel.
- **F2.21** Da F2.20a3a: la vista a pagine impila i sistemi con la loro altezza vera, quindi oggi
  li dispone tutti; per incidere solo ciò che si vede (EG6) servirà una stima dell'altezza dei
  sistemi fuori vista (per esempio dai profili per cella di F2.20a3c).
- **F2.21** Da F2.20a3c: per quella stima ci sono ora, oltre a `top` e `bottom` della cella, i
  rettangoli dell'inchiostro di ogni colonna (`ColumnInk`), senza disporre la riga.
- **F2.23** Da F2.20a3a: la ripartizione all'apertura della partitura pesante costa 73 milioni di
  istruzioni, quasi tutte nella misura del prefisso d'inizio sistema di ogni battuta; si può tenere
  in memoria per le battute con lo stesso contesto (chiavi, armature, metro, ritornello).
- **F2.23** (**misurato in F2.23a**) Da F2.20b2: un cambio di contrasto o di margine ricostruisce le colonne di ogni battuta
  dalle celle: 543 milioni di istruzioni (≈ 0,5 s) sulla partitura pesante, 15,9 milioni sulla
  normale. Modifica rara e globale; si potrà ridurre (per esempio ricostruendo prima le colonne in
  vista), da valutare con le misure sul portatile di riferimento.
- **F2.23** (**misurato in F2.23a**) Da F2.22e3a: *Ripeti la battuta precedente* sulla partitura pesante (`repeat_bar_step`)
  costa ≈ 95 milioni di istruzioni, ≈ 63 ms contro il limite di 50 dall'input al fotogramma (≈ 57 ms
  prima dei nomi degli strumenti): da misurare in tempo reale e, se serve, da alleggerire.
- **F2.23** Da F2.20a3c: l'apertura della partitura costa +6/+7 % per i rettangoli dell'inchiostro
  delle celle (circa 16 istruzioni per elemento in S1). Se l'apertura diventasse un problema, va
  rivalutato il calcolo dell'inchiostro mentre S1 disegna gli elementi, oggi scartato (lì S1 ha solo
  un'estensione verticale approssimata: servirebbe comunque il rettangolo completo di ogni elemento).
- **F2.23** (**misurato in F2.23a**) Da F2.21b: con i sistemi pigri aprire la partitura pesante costa 1603 milioni di
  istruzioni (≈ 1,07 s sul portatile di riferimento), quasi tutti nell'incisione di ogni cella e
  colonna (S1, S2), che EG6 tiene immediata. Valutare celle e colonne pigre per le partiture molto
  grandi con le misure sul portatile di riferimento: servirebbe un nuovo ADR.
- **F2.21b** (**fatto in F2.21b**: 1946 → 1603 milioni) Da F2.21a2: aprire la partitura pesante nella vista costa 1946 milioni di istruzioni
  (≈ 1,3 s sul portatile di riferimento), perché ogni sistema è inciso e messo in pagina; la normale
  63,9 milioni. Misurare di nuovo con il benchmark `notation_view` (`open`) dopo i sistemi pigri.
- **F2.21** Da ADR-0056: sistemi incisi solo quando servono (EG6: subito quelli visibili più un
  margine), un segmento della lista di disegno per sistema (EG7), selezione per ID del modello.
- **F2.17** Da F2.07b (2026-11-12): i simboli SMuFL si cercano **solo** in Bravura
  (`Faces::glyph_for_char` con `FaceId::Bravura`), perché Inter usa gli stessi punti di codice
  dell'area a uso privato per glifi suoi.
- **F2.17** Da F2.07c (2026-11-12): i riquadri dei simboli vengono dai metadati SMuFL
  (`glyphBBoxes` di Bravura); `Faces::glyph_box` resta come riserva per i glifi che non li hanno. Mai
  il riquadro dell'intero font per i simboli: per Bravura è largo 2,75 em e alto 3,9 em.
- **F2.23** (**misurato in F2.23a**) Da ADR-0042 R2: se un budget sfora anche con `vello_cpu`, si rimisura il percorso GPU
  con `spikes/gpu-render` sulle versioni del momento.
- **F2.23** (**misurato in F2.23a**) Da F2.22b2: un cambio di metro dalla finestra (`meter_step`) costa 73 milioni di istruzioni
  sulla partitura normale (circa 48 ms stimati, appena entro i 50 dall'input al fotogramma) e 285 su
  quella pesante. È un comando raro (ADR-0026 R11): misurarlo in tempo reale.
- **F2.23** (**misurato in F2.23a**) Da F1.11c (ADR-0026 §11 R11): misurare in tempo reale sul portatile di riferimento il
  cambio di metro `Rewrite` di una sezione lunga della partitura pesante (60 battute × 41 voci,
  ≈ 118 milioni di istruzioni); se supera i 16 ms, ottimizzarlo (per esempio con uno spostamento in
  blocco degli eventi di un tratto di battute, che richiede un emendamento ad ADR-0026 §1).
  Da F1.13c: misurare lì anche `Performance::update` dopo una nota e dopo una dinamica sulla
  partitura pesante (≈ 1,2 e ≈ 2,1 milioni di istruzioni; sulla macchina di sviluppo ≈ 0,6–1 ms),
  con il budget di 1 ms di ADR-0027 §9.
  Da F1.15b: misurare lì l'apertura della partitura pesante (sulla macchina di sviluppo ≈ 0,4 s,
  2,2 miliardi di istruzioni; atteso ≈ 1 s), oltre alle 100 battute del budget di ADR-0007.
  Dalla revisione del codice (2026-11-08, PR #37–#42): i conteggi di istruzioni citati qui e nella
  chiusura di F1.16 sono cambiati (il caricamento e i comandi del modello sono più veloci) e non
  si riscrivono nel testo storico: si rimisurano qui. Si aggiunge un benchmark con molti
  abbellimenti e note lunghe, per decidere se le scansioni lineari di `playback` sugli abbellimenti
  (`previous_end`, `shorten_previous`) e sulle note che coprono più battute (`Summary::new`)
  vanno ottimizzate (punti D5 e D6 della revisione).
- **F2.21** (**fatto in F2.21a1**: modulo `window`, `MainWindow`) Dalla sesta revisione del codice (P4, 2026-12-01): `crates/app/src/demo.rs` (oltre 2400
  righe) concentra tutta l'applicazione in un solo oggetto, `Demo`. Con le viste vere va diviso
  per vista (notazione, DAW, Preferenze, file e recupero), ognuna con il suo stato e i suoi
  messaggi; `Demo` resta solo il collegamento fra di esse.
- **F2.21c2b2** Da F2.21c2a (ADR-0063): la selezione esiste per ID (`Selection` in `core-model`),
  una per finestra; i colori della pagina sono risolti (SL4). L'anello dopo un clic è deciso da
  F2.21c2b1 (ADR-0064 KS6: solo per un fuoco arrivato da tastiera). Da F2.21c2b1 (R10, indicazione
  del proprietario): l'ottava si legge con la grafia scientifica; le grafie diverse saranno
  configurabili più avanti dall'utente. Il cursore e l'ordine dei righi sono quelli di ADR-0064
  KS3.
- **F2.21c2b2b** Da F2.21c2b2a (ADR-0065, E1–E10 approvate, scostamenti confermati dal
  proprietario il 2026-12-21): il nodo live, la frase a segmenti Fluent e la ripetizione con Tab
  esistono; un oggetto che non è nota, accordo o pausa dice per ora solo "1 elemento selezionato"
  (`Reader::object`, `Selected::Object`). Ruolo `Status` invece di un campo `live`; con più
  oggetti si legge l'ultimo scelto (il cursore); una linea d'ottava non cambia l'altezza letta.
  Da verificare a mano con Orca e NVDA.
- **F2.22** Da F2.21c2b2b (ADR-0065 RD9, G1–G9 approvate, scostamenti confermati dal proprietario
  il 2026-12-21): si leggono solo gli oggetti che l'incisore disegna oggi con un ID. Indicazioni di
  tempo, volte, segni di ripetizione, segno e coda, salti e ripetizioni di battuta dicono ancora
  "1 elemento selezionato": quando un passo li renderà cliccabili, aggiunge la loro frase in
  `notation/reading/objects.rs` (un metodo per tipo) con i testi nelle 6 lingue. `Document::object`
  è una scansione O(oggetti del documento), ≈ 15 600 istruzioni per clic (`object_lookup`);
  l'armatura di tutta la partitura si legge in suoni reali; una fine esattamente a fine battuta si
  legge con la sola battuta. Da verificare a mano con Orca e NVDA.
- **F2.22** Da F2.21c2a (ADR-0063 SL3): gli oggetti tornati con un annulla non vengono
  riselezionati; decidere con i comandi se farlo.
- **F2.22** Da F2.20a3b (ADR-0059): i comandi da tastiera e da menu per mettere, cambiare e togliere
  le interruzioni di sistema e di pagina (`Command::SetBreak` esiste già). Fatto in F2.22d1.
- **Oltre F2.22d1** (ADR-0066 U10): un segno per le interruzioni forzate, visibile sullo schermo ma mai
  stampato (come in MuseScore). Per ora le dice solo il lettore di schermo.
- **F2.22** Da ADR-0026 §11 (X4, X6, X7), comandi composti rimandati qui: svuotare le battute e
  mettere la ripetizione di battuta; ritrascrivere le note dopo un cambio di armatura; trasformare
  le note di un gruppo irregolare in valori normali.
- **F2.22** Da F2.19c2a (ADR-0024 §14): "aggiungi 8va lasciando le note scritte dove sono" (come si
  aspetta chi viene da Sibelius) è la composizione di due comandi esistenti in una transazione: la
  linea e lo spostamento delle note delle sue ottave.
- **F2.22c** Da F2.22a1 (ADR-0066, I1–I12 approvate il 2026-12-22): `Command::Overwrite` rifiuta di
  sovrascrivere le note di un gruppo irregolare (`OverwritesTuplet`) e dentro un gruppo inserisce
  solo nello spazio libero; le pause scritte seguono ADR-0066 SI3 (in 6/8 una croma lascia due
  pause di croma, non una semiminima: da rivedere con le fonti se serve); la nota di riferimento di
  una lettera è la più bassa dell'accordo precedente. `Command::InsertBars` resta senza pause
  (ADR-0026 §6): l'azione "inserisci battute" dell'interfaccia le aggiungerà come comando composto.
- **F2.22b2** Requisito del proprietario (2026-10-31, ADR-0019): quando si inserisce un metro misto
  (5/8, 7/8, 11/8…) l'interfaccia chiede **subito** quale raggruppamento usare, elencando le
  opzioni (5/8: 2+3, 3+2 o tenere 5; 7/8: 2+2+3, 3+2+2, 2+3+2 o tenere 7; ecc.), e ricorda che
  si potrà poi cambiare battuta per battuta. Levare, battute non contate e cadenze libere
  (ADR-0018) sono in F2.22b3.
- Da ADR-0023: il simbolo da disegnare per le alterazioni microtonali (Stein-Zimmermann, frecce
  di Gould…); la semplificazione enarmonica delle armature trasposte (9 diesis mostrati come
  3 bemolle); i nomi delle note nelle sei lingue, con il Si tedesco «H» (glossario).
- Da ADR-0025: disegnare le lettere della numerazione nelle volte e i segni di ripetizione di
  battuta (%).
- Da F1.09c: l'interfaccia deve mostrare quando una battuta troppo piena porta un'indicazione di
  tempo sulla stanghetta (il modello la sposta lì senza segnalarlo).
- Fuori da questa fase (vedi §5): parti staccate, stampa/PDF, MusicXML.

**Tappa M2B.**

### F2C — Ciò che si vede ma non si può ancora scrivere (8–12 sessioni)

**Obiettivo:** scrivere un brano vero, non solo le note. Il modello, l'incisione e la riproduzione conoscono
già quasi tutti questi segni: mancano i comandi nell'interfaccia. Prima di F3, così la musica che si
ascolterà sarà completa (scelta AL1 del proprietario, 2027-01-01). Ogni passo comincia con la sua analisi.

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F2C.01a | **Taglia, copia e incolla, il modello**: ADR-0070, frammento di musica e comando che lo incolla, test di proprietà (AN1–AN12) | ✅ | 1 |
| F2C.01b | **Taglia, copia e incolla, la finestra**: menu, tasti, R per ripetere (AN14), messaggi in 6 lingue, lettore di schermo, benchmark, guide | ✅ | 1 |
| F2C.01c | **Appunti di sistema**: copiare tra finestre e progetti, testo JSON con versione (AN13) | ✅ | 1 |
| F2C.02 | **Articolazioni, ornamenti e corone** | ⬜ | 1 |
| F2C.03 | **Cambi di chiave** | ⬜ | 1 |
| F2C.04 | **Indicazioni di tempo**: metronomo, parole, *rall.* e *accel.* | ⬜ | 1–2 |
| F2C.05 | **Ritornelli, volte e salti**; con questo passo, il rifiuto dei file di D28 | ⬜ | 1–2 |
| F2C.06 | **Abbellimenti**: acciaccature, appoggiature, note dopo | ⬜ | 1 |
| F2C.07 | **Titolo e autore** sulla prima pagina; poi la chiusura della fase | ⬜ | 1–2 |

### F3 — Motore audio e timeline DAW (55–90 sessioni)

**Obiettivo:** ascoltare. Motore in tempo reale con le regole ferree di §5 di CLAUDE.md, vista
DAW srotolata collegata allo spartito, mixer essenziale, tracce audio.

| ID | Passo | Stato | Stima |
|---|---|---|---|
| F3.01 | **ADR: architettura audio** — grafo, thread, code lock-free a capacità fissa, comunicazione UI ↔ motore tramite `app`, test "il thread audio non alloca" | ⬜ | 2 |
| F3.02 | **Backend null/offline** e rendering offline su file WAV | ⬜ | 2 |
| F3.03 | **Strumenti interni minimi** (servono al "progetto di riferimento" di ADR-0007) | ⬜ | 3–4 |
| F3.04 | **ADR + backend dei dispositivi reali** dietro trait (Linux prima; Windows e macOS compilati e testati in CI) | ⬜ | 3–4 |
| F3.05 | **Trasporto**: play/stop/loop, cursore di riproduzione, sincronia con le viste | ⬜ | 2 |
| F3.06 | **Vista DAW**: timeline srotolata, collegamento alle posizioni dello spartito, piano roll, soglia di tolleranza in azione, corsia della velocity | ⬜ | 4–5 |
| F3.07 | **Tracce audio**: importazione file, regioni/clip, cache delle forme d'onda, ancoraggio musicale o assoluto (ADR-0005 §5) | ⬜ | 3 |
| F3.08 | **Mixer essenziale**: volume, panorama, mute/solo, mandate, bus | ⬜ | 2–3 |
| F3.09 | **Ingresso MIDI** (tastiera per l'inserimento note) e **registrazione** audio/MIDI | ⬜ | 3 |
| F3.10 | **Progetto di riferimento + benchmark**: callback ≤ 2,6 ms, zero xrun in 10 minuti | ⬜ | 2 |
| F3.11 | **Chiusura fase** | ⬜ | 1–2 |

- **F3.01** **Requisito del proprietario (2026-11-08, ADR-0032):** **MIDI 2.0 di default
  all'interno del programma**: gli eventi tra la riproduzione e gli strumenti non scendono mai
  sotto la precisione del MIDI 2.0 (velocity a 16 bit, microtoni, controller per nota); verso i
  dispositivi MIDI esterni si usa UMP, con ripiego automatico su MIDI 1.0 se il dispositivo non
  lo supporta; per i plugin le espressioni per nota di CLAP e VST3. Il MIDI 1.0 resta solo
  nell'esportazione di file v0 (F1.18).
- **F3.03** Da ADR-0024 §10: i dati di controller per nota (ADR-0004) arrivano con il primo
  strumento che li usa.
- **F3.03** **Richiesta del proprietario (2026-11-08, F1.18):** con gli strumenti interni
  **rivedere a orecchio tutte le dinamiche** (livelli, accenti, profili d'attacco di ADR-0027 §14–§15),
  come nuovo giro di §15. Il file d'ascolto è quello dell'esempio
  `cargo run -p orchestra-io --example export_midi -- listening OUT.mid`.
- ❓ **Decisione F3.03:** quali strumenti interni (sintetizzatore semplice? campionatore SFZ/SF2?)
  e **quali suoni**, con licenze compatibili: è una scelta che pesa sull'esperienza d'uso.
- ❓ **Decisione F3.04:** crate esistente (es. `cpal`, da verificare) o backend nostri (ALSA /
  PipeWire / JACK, WASAPI, CoreAudio); su Linux il kernel del proprietario è PREEMPT_RT, utile
  per le misure ma non rappresentativo dell'utente medio.
- **F3.04** Da ADR-0042 R3: con il progetto di riferimento, zero xrun in 10 minuti **mentre la
  partitura scorre** con i thread di disegno di `vello_cpu` attivi; solo dopo questa misura il
  numero predefinito di thread di disegno è definitivo.
- ❓ **Decisione F3.07:** decodifica dei formati audio (es. `symphonia`, da verificare).
- La scelta del termine "region"/"clip" (glossario) va chiusa **prima di F3.06**.

**Tappa M3** = primo programma realmente usabile per un piccolo brano.

---

## 5. Filoni trasversali (si agganciano alle fasi, non hanno una fase propria)

| Filone | Quando (proposta) | Note |
|---|---|---|
| **Esportazione MIDI** | F1.18 (approvato) | Primo ascolto; SMF 1.0 (ADR-0032) |
| **Esportazione MIDI 2.0 su file** (MIDI Clip File) | con F3.04 | Tasto e bend di una nota da `MidiNote::nearest`, la regola unica di ADR-0033 (tasto inferiore a metà strada). Opzione accanto a SMF 1.0, che resta il default finché pochi programmi leggono il nuovo formato (proprietario, 2026-11-08; da riverificare lo stato dello standard) |
| **Importazione MIDI** | dopo F3.06 | ADR-0004: va *dedotto* l'intento (quantizzazione, grafia, voci): difficile, merita un ADR. Grafia secondo il contesto melodico (ADR-0023 §6) |
| **MusicXML import/export** | dopo F2B | Fondamentale per l'interoperabilità con gli altri software di notazione. **Da ricordare:** le armature non tradizionali (Bartók, klezmer, maqam e makam), rimandate dal proprietario, come secondo caso di `Key` con la loro regola di grafia (ADR-0023 §5); le armature diverse per rigo (ADR-0024 C6) |
| **Stampa ed esportazione PDF** | dopo F2B | Sempre in colori chiari (ADR-0014) |
| **Parti staccate e strumenti traspositori in vista** | dopo F2B | Nessun dato duplicato (ADR-0004) |
| **Accessibilità** | ogni passo UI | Nodi AccessKit fin dal primo widget; test con lettore di schermo a ogni tappa |
| **Guide utente** | ogni tappa | Capitoli e screenshot crescono con le funzioni visibili |
| **Glossario e traduzioni** | ogni testo nuovo | Revisione dei madrelingua quando possibile |
| **Windows e macOS** | sempre in CI; prove su macchine reali a ogni tappa | ❓ Il proprietario ha accesso a macchine Windows/macOS per le prove manuali? |
| **Prestazioni** | ogni percorso caldo | Benchmark in CI, regressioni visibili nelle PR. In F2.23: un benchmark con molti abbellimenti e note lunghe, per decidere D5/D6 della revisione del 2026-11-08 |
| **Formato del file** | ogni cambio del modello | Migrazione + golden file (ADR-0010) |

---

## 6. LUNGO TERMINE

Dettaglio volutamente minore: si espande alla chiusura di F3, con quello che avremo imparato.

### F4 — Plugin (ADR-0011) (stima da rifare a fine F3)

1. ADR: protocollo dei bridge, segnalazione in tempo reale con attesa limitata, politica di
   riavvio; benchmark del round trip contro il budget di ADR-0007 (il p99 dello spike, 1–2 ms,
   va abbassato).
2. Scansione in processo separato, cache dei risultati.
3. Host **CLAP** (primo: API più pulita) → **VST3** → **LV2** (con voce in
   `docs/native-deps.md` per `lilv`) → **AU** su macOS.
4. Editor dei plugin in finestre separate possedute dal bridge.
5. Parametri, automazione, stato dei plugin nel file di progetto (cambio di formato → migrazione).
6. Recupero dai crash e dai blocchi dei plugin, con interfaccia chiara per l'utente.
7. Riprendere i problemi dello spike: crash LSP CLAP/VST3, uscita VST3 silenziosa.

### F5 — Video

1. ❓ ADR sulla decodifica (probabile libreria C, es. FFmpeg → `docs/native-deps.md`, licenze da
   valutare con attenzione rispetto alla GPL).
2. Tracce video sulla stessa timeline, file proxy a bassa risoluzione (ADR-0007), sincronia al
   fotogramma con frame rate razionali (ADR-0005).
3. Montaggio semplice: tagli, spostamenti, dissolvenze base.
4. Esportazione audio+video.

### F6 — Prima alpha pubblica

1. Pacchetti: Linux (❓ Flatpak / AppImage / pacchetti di distribuzione), Windows (installer),
   macOS (app firmata e notarizzata: certificati **mai** nel repository).
2. Icone generate dal logo (ADR-0014), sostituibilità del logo per le distribuzioni.
3. Sito, guida per chi vuole contribuire, modelli per segnalare bug.
4. Politica di versionamento dell'applicazione (separata dalla versione del formato, ADR-0010).

### Oltre (idee da valutare, nessun impegno)

Da ADR-0027 (rimandi decisi, da collocare): la **realizzazione degli ornamenti** (trillo,
gruppetti, mordenti, tremolo: nota ausiliaria dall'armatura e dall'alterazione sopra il segno,
velocità); le **corone** come tempo inserito nella linea del tempo srotolata, con il suono delle
note allungato e mai un tempo più lento (emendamento di ADR-0025 §12); le **intonazioni**
(temperamenti, intonazione naturale, segni di comma) dopo F3.04; i valori di articolazioni e
dinamiche come opzioni modificabili nella finestra Preferenze (F2.12), compresi i tempi e i gradini
del profilo d'attacco di ADR-0027 §14.

Da collocare (ADR-0024 C9): tremolo tra due note, testo cantato (sillabe, strofe, allineamento),
sigle degli accordi, diteggiature e indicazioni di tecnica (da F2.19d2, ADR-0024 §15: i testi di
tecnica sopra il rigo, *pizz.*, *arco*, *con sord.*, arrivano come oggetto del modello con il loro
playback, non come semplice testo; le espressioni sono già dinamiche a testo libero). Da ADR-0025: le ripetizioni di
movimento (un segno che ripete un movimento) e più movimenti in un solo file ("l'inizio della
partitura" dei salti diventerà allora "l'inizio del movimento").

Da F2.20a3a (ADR-0056 R59): un costo dei sistemi basato sullo spazio aggiunto invece che sulla
forza, per le partiture in cui le distanze minime dominano sulle molle (la forza di un sistema della
partitura pesante è circa 3 anche se aggiunge poco spazio).

Da F2.20a3b (B1): "tieni insieme queste battute", cioè vietare un a capo dentro un tratto, come
seconda scelta di incisione accanto alle interruzioni forzate.

Da F2.20b1 (ADR-0059, scelta del proprietario): il **sistema non giustificato prima di
un'interruzione forzata** (spaziatura naturale, come l'ultimo sistema), come opzione; rimandato,
non incluso in F2.20b.

Da F2.22b4 (ADR-0018 §7, AI2): il **C tagliato per 4/2**, che si trova nella musica antica; oggi il C
tagliato vale solo 2/2.

Scripting, tema ad alto contrasto, notazioni speciali (tablature, percussioni, notazione antica),
collaborazione, supporto microtonale completo, internazionalizzazione oltre le 6 lingue.

---

## 7. Tappe (milestone) — cosa il proprietario può verificare con mano

| Tappa | Fine di | Verifica concreta |
|---|---|---|
| **M1** | F1 | Un comando di prova crea una partitura di riferimento con ritornelli, la salva, la riapre identica; si stampa l'esecuzione srotolata; si ascolta il file MIDI esportato (F1.18) |
| **M2A** | F2A | Si apre Orchestra: finestra, menu, Preferenze; tema chiaro/scuro/di sistema; 6 lingue senza riavvio; navigazione da tastiera; screenshot generati da `cargo xtask screenshots` |
| **M2B** | F2B | Si scrive da tastiera un brano per pianoforte a due voci con legature, gruppi irregolari e dinamiche, si annulla/ripete, si salva e si riapre; scorrimento fluido della partitura di riferimento |
| **M3** | F3 | Lo stesso brano si ascolta, si vede nella vista DAW srotolata, si sposta una nota con microtiming senza cambiare lo spartito, si aggiunge una traccia audio; zero xrun in 10 minuti |
| **M4** | F4 | Un plugin CLAP/VST3/LV2 suona e si apre il suo editor; un plugin che va in crash non chiude Orchestra |
| **M5** | F5 | Un video sulla timeline, sincronizzato al fotogramma, esportato con la musica |
| **M6** | F6 | Pacchetti installabili sulle tre piattaforme |

---

## 8. Decisioni aperte (indice)

Elenco unico delle ❓ della scaletta, con il passo entro cui vanno prese. Si aggiorna a ogni
modifica.

| # | Decisione | Entro | Stato |
|---|---|---|---|
| D01 | Lint pedantic da tenere | F0.16 | **chiusa** 2026-10-30: vedi F0.16 |
| D02 | Tipo razionale: nostro o crate esistente; politica di overflow | F1.01 | **chiusa** 2026-10-30: ADR-0015 |
| D03 | Strumenti di benchmark e di test di proprietà | F1.02 | **chiusa** 2026-10-31: ADR-0016 |
| D04 | Metri non binari (es. 4/3): sì o no | F1.04 | chiusa: sì nel tipo (ADR-0018) |
| D05 | Cambi di tempo graduali: lineari in quale grandezza | F1.05 | chiusa: nel tempo reale (ADR-0020) |
| D06 | Architettura del modello (ID, strutture, battute memorizzate o derivate) | F1.06 | **chiusa** 2026-11-01: ADR-0022 |
| D07 | Microtoni nel tipo di altezza fin da subito | F1.07 | **chiusa** 2026-11-01: ADR-0023 (alterazione razionale in semitoni; l'intonazione è rimandata) |
| D08 | Limite della cronologia di undo; fusione dei comandi continui | F1.11 | **chiusa** 2026-11-04: ADR-0026 (memoria, 128 MB; gesti espliciti) |
| D09 | Soglia di tolleranza di default; variante in ms | F1.14 | **chiusa** 2026-11-06: ADR-0028 (1/32, variante in ms) |
| D10 | Formato concreto del file, contenitore, `serde`, estensione | F1.15 | **chiusa** 2026-11-06: ADR-0029 (JSON semplice, `serde` solo in `io`, `.orchestra`) |
| D11 | Esportazione MIDI anticipata (F1.18) | fine F1-B | **chiusa** 2026-10-30: sì |
| D12 | Widget retained o immediato; layout; appunti | F2.08 | **chiusa** 2026-11-12: ADR-0045 (ritenuti, layout nostro); appunti in F2.10 |
| D13 | Salvataggio automatico già in F2A | F2.14 | **chiusa** 2026-11-08: sì |
| D14 | Algoritmo di spaziatura orizzontale | F2.18 | **chiusa** 2026-12-03: molle di Gourlay, a = 0,6, s₀ = 2,4, croma di riferimento fissa (ADR-0056 R1–R2) |
| D15 | Strumenti interni e suoni | F3.03 | aperta |
| D16 | Backend audio: crate esistente o nostri | F3.04 | aperta |
| D17 | "Region" o "clip" | F3.06 | aperta (esiste già nella ROADMAP) |
| D18 | Accesso a macchine Windows/macOS per prove manuali | F2A | **chiusa** 2026-11-30: Windows sul PC del proprietario; macOS solo in CI finché il proprietario non avrà un Mac (vedi D23) |
| D19 | Lingua della scaletta: italiano (attuale) o inglese come gli altri documenti di progetto | F0.17 | **chiusa** 2026-10-30: italiano |
| D20 | Ordine alternativo: incisione headless (F2B in PNG) **prima** delle fondamenta UI (F2A) | F0.17 | **chiusa** 2026-10-30: F2A poi F2B |
| D21 | Cambio di metro: mantenere le battute o riscrivere la musica | F1.11 | **chiusa** 2026-11-04: ADR-0026 (riscrivere di default, mantenere come modalità) |
| D22 | Intonazione (temperamenti, intonazione naturale, segni di comma): in quale passo | F1.13 | **chiusa** 2026-11-05: ADR-0027 (12-TET con microtoni esatti ora, intonazioni dopo F3.04) |
| D23 | Prima prova a mano su macOS (quando il proprietario avrà un Mac) | F6 | aperta |
| D24 | Prova su una macchina virtuale GNOME vera (decorazioni, portali, tema di sistema) | F6 | aperta (spostata da F2B a F6, prima dell'alpha pubblica: proprietario, 2027-01-01) |
| D25 | Registro degli errori per gli sviluppatori (ADR-0054 AR8) | F6 | aperta |
| D26 | Font di ripiego per il cinese, il giapponese e il coreano | F6 | aperta |
| D27 | Revisione del glossario da parte di madrelingua (49 voci marcate `review`) | F6 | aperta |
| D28 | File con un segno di due o quattro battute che ripete battute sotto un segno %: oggi suona silenzio; rifiutare il file o suonare le battute dietro al segno | F2C.05 | **chiusa** 2027-01-01: rifiutare il file con un messaggio chiaro (l'interfaccia lo impedisce già); da realizzare in F2C.05 |

Nota su **D20**: `notation-layout` non dipende da `ui`, quindi in teoria si potrebbe incidere la
musica su immagini PNG (headless) subito dopo la Fase 1, vedendo prima i risultati musicali.
Contro: servono comunque testo e font (F2.07), e ADR-0012/ADR-0014 parlano di "UI foundation
della Fase 2 che parte dai temi" — invertire l'ordine non cambia la sostanza di quegli ADR (temi
prima del primo widget), ma va approvato esplicitamente. Decisione del proprietario (2026-10-30): **F2A poi F2B**, come
raccomandato.

---

## 9. Registro delle modifiche alla scaletta

| Data | Versione | Modifica | Approvata da |
|---|---|---|---|
| 2026-10-30 | 0.1 | Prima proposta | — |
| 2026-10-30 | 0.2 | Scaletta approvata; D11 (sì a F1.18), D19 (italiano), D20 (F2A poi F2B) chiuse; F0.17 fatto; protocollo aggiunto a `CLAUDE.md` §0 | proprietario |
| 2026-10-30 | 0.3 | F0.15 e F0.16 fatti, D01 chiusa | proprietario |
| 2026-10-30 | 0.4 | F1.01 fatto (ADR-0015 Accepted), D02 chiusa; nota sull'esattezza dei cambi di tempo graduali in F1.05 | proprietario |
| 2026-10-31 | 0.5 | F1.02 fatto (ADR-0016 Accepted), D03 chiusa; F1.03 diviso in F1.03 (tipo + oracolo `i128`) e F1.03b (benchmark + confronto con `main`) | proprietario |
| 2026-10-31 | 0.6 | F1.03 fatto (PR #8) con le scelte d'interfaccia approvate; note su F1.03b (benchmark di ADR-0015 §9, caso oltre i 64 bit) e F1.04 (tipi specifici, eventuale `rem`) | proprietario |
| 2026-10-31 | 0.7 | F1.03b fatto (ADR-0017 Accepted, PR #9); regole dei benchmark: lotti e nome nuovo se cambia significato | proprietario |
| 2026-10-31 | 0.8 | F1.04 fatto (ADR-0018 Accepted, tipi `Position`/`Duration`), D04 chiusa; nuovo F1.04b (la mappa) con le cadenze libere richieste dal proprietario; note per F1.06 | proprietario |
| 2026-10-31 | 0.9 | F1.04b fatto (ADR-0019 Accepted, PR #11): suddivisione dei movimenti separata dal metro scritto; nuovo F2.22b (inserimento dei metri) con il requisito dei metri misti | proprietario |
| 2026-10-31 | 0.10 | F1.05 fatto (ADR-0020 Accepted, PR #12), D05 chiusa; nuovo F1.05b (la mappa dei tempi) | proprietario |
| 2026-11-01 | 0.11 | ADR-0021 Accepted (istanti di confine su una griglia fissa, posizioni arrotondate dentro i cambi graduali, tempo di partenza facoltativo); F1.05b in corso, prima parte fatta (posizioni ⇄ secondi) | proprietario |
| 2026-11-01 | 0.12 | F1.05b fatto (PR #13): indici esatti di campione e di fotogramma, nessun ripiego misurato; F1-A completata | proprietario |
| 2026-11-01 | 0.13 | F1.06 fatto (ADR-0022 Accepted), D06 chiusa; nuova D21 (comportamento del cambio di metro) per F1.11; vincoli di ADR-0022 annotati in F1.08, F1.09, F1.11, F1.16 | proprietario |
| 2026-11-01 | 0.14 | F1.07 fatto (ADR-0023 Accepted), D07 chiusa; nuova D22 (intonazione) per F1.13; armature non tradizionali da ricordare nel filone MusicXML, grafia dal contesto nel filone importazione MIDI, note di ADR-0023 in F2B | proprietario |
| 2026-11-02 | 0.15 | F1.08 fatto (PR #16): builder pubblico, una voce per rigo, tetti di 16 righi e 256 voci per strumento; chiave e armatura spostate in F1.09; tetto delle tracce e cambi oltre l'ultima battuta annotati in F1.15 | proprietario |
| 2026-11-02 | 0.16 | F1.09 fatto (ADR-0024 Accepted, emenda ADR-0022 §5 e §6); nuovi F1.09b e F1.09c; F1.11 non sposta più i cambi di tempo; rimandi annotati in F1.12, F1.13, F2.19, F3.03, filone MusicXML e "Oltre" | proprietario |
| 2026-11-02 | 0.17 | F1.09b fatto (eventi, gruppi irregolari, legature di valore, chiavi, armature, `validate`) | proprietario |
| 2026-11-03 | 0.18 | F1.09c fatto (PR #17): dinamiche, forcelle, indicazioni di tempo con la mappa ricavata, limite alla stanghetta, tetto di memoria; note per F1.11, F1.13 e F2B | proprietario |
| 2026-11-03 | 0.19 | F1.10 fatto (ADR-0025 Accepted, uno stile di numerazione per documento); nuovo F1.10b; note per F1.11, F1.12, F2B e "Oltre" | proprietario |
| 2026-11-03 | 0.20 | F1.10b fatto (PR #18): ritornelli, volte, stile di numerazione, segni e salti, ripetizioni di battuta, regole di passaggio; ADR-0025 corretto (§3) e precisato (§8); F1-B resta con F1.11 | proprietario |
| 2026-11-04 | 0.21 | F1.11 fatto (ADR-0026 Accepted), D08 e D21 chiuse; F1.11 diviso in F1.11b (il motore dei comandi) e F1.11c (il cambio di metro) | proprietario |
| 2026-11-04 | 0.22 | F1.11b in corso, parte 1 fatta (modifiche elementari, editor, cronologia); confermate le scelte d'interfaccia; benchmark dell'editor spostati nella parte 2, modifica in blocco della mappa dei metri in F1.11c | proprietario |
| 2026-11-04 | 0.23 | F1.11b: parte 2 divisa in 2a e 2b, parte 2a fatta (comandi su eventi e battute, gesti, verifica locale); precisazioni V1–V9 e W1–W6 in ADR-0026 §11, con la partenza dal tempo d'arrivo per un cambio graduale tagliato all'inizio; parte 2b definita | proprietario |
| 2026-11-05 | 0.24 | F1.11b fatto (PR #19): parte 2b con le precisioni X1–X11 in ADR-0026 §11; note per F1.16 (generatore condiviso) e F2.22 (comandi composti rimandati) | proprietario |
| 2026-11-05 | 0.25 | F1.11c diviso in due parti, parte 1 fatta (`KeepBars`, precisioni Y1–Y8 in ADR-0026 §11, Y8 corregge `InsertBars`); parte 2 definita | proprietario |
| 2026-11-05 | 0.26 | F1.11c: parte 2 divisa in 2a e 2b, parte 2a fatta (modifica in blocco della mappa dei metri, note di gruppo irregolare divise alla stanghetta; precisioni Z1–Z5 in ADR-0026 §11); parte 2b definita | proprietario |
| 2026-11-05 | 0.27 | F1.11c fatto (PR #20): parte 2b, `Rewrite`, con le precisioni R1–R11 in ADR-0026 §11 e il budget accettato da misurare in F2.23; F1-B completata, si passa a F1-C | proprietario |
| 2026-11-05 | 0.28 | F1.12 fatto (PR #21): srotolamento della forma, precisioni P1–P8 in ADR-0025 §12; la tabella degli scostamenti per passaggio passa a F1.14 | proprietario |
| 2026-11-05 | 0.29 | F1.13 fatto (ADR-0027 Accepted), D22 chiusa; nuovi F1.13b e F1.13c; rimandi di ADR-0027 (ornamenti, corone, intonazioni, opzioni di esecuzione) in "Oltre" | proprietario |
| 2026-11-05 | 0.30 | F1.13b fatto: le note suonate, precisioni N1–N10 in ADR-0027 §13 | proprietario |
| 2026-11-05 | 0.31 | F1.13c diviso in due parti, parte 1 fatta (precisioni H1–H13 ed emendamento H14–H17 in ADR-0027 §14: profilo d'attacco); note per F1.18 (codifica del profilo, taratura a orecchio) e F2.12 | proprietario |
| 2026-11-05 | 0.32 | F1.13c fatto (parte 2: aggiornamento incrementale, benchmark), F1.13 completo; misura in tempo reale dell'aggiornamento delle note suonate in F2.23 | proprietario |
| 2026-11-06 | 0.33 | F1.14 fatto (ADR-0028 Accepted), D09 chiusa; nuovi F1.14b e F1.14c, PR unica per F1.14 | proprietario |
| 2026-11-06 | 0.34 | F1.14b fatto (precisioni T1–T7 in ADR-0028 §10); note per F1.14c (T2, "sposta comunque") | proprietario |
| 2026-11-06 | 0.35 | F1.14c fatto (precisioni U1–U9 in ADR-0028 §11), F1.14 completo (PR #23) | proprietario |
| 2026-11-06 | 0.36 | F1.15 fatto (ADR-0029 Accepted, precisazioni S5 e S6 del proprietario), D10 chiusa; nuovi F1.15b e F1.15c, PR unica per F1.15 | proprietario |
| 2026-11-06 | 0.37 | F1.15b diviso in due parti, parte 1 fatta (precisioni L1–L8 in ADR-0029); bug del `Rewrite` dopo una battuta libera da correggere su un branch separato (opzione A) | proprietario |
| 2026-11-06 | 0.38 | F1.15b fatto (parte 2: precisioni I1–I10 in ADR-0029); misura dell'apertura della partitura pesante in F2.23 | proprietario |
| 2026-11-06 | 0.39 | F1.15c fatto, F1.15 completo (PR #25); revisione dei file golden da parte del proprietario | proprietario |
| 2026-11-07 | 0.40 | F1.16 diviso in F1.16 (crate `test-scores`, ADR-0031 opzione B, preset "plain") e F1.16b (preset "full", benchmark di fase); comando di prova di M1 in F1.17 | proprietario |
| 2026-11-07 | 0.41 | F1.16 fatto (PR #27, ADR-0031): crate `test-scores` con il preset "plain"; nota per F1.16b (`everything.rs` come punto di partenza); revisione dei file golden fatta dal proprietario, nessun problema | proprietario |
| 2026-11-07 | 0.42 | F1.16b diviso in F1.16b (preset "full" plausibile, organico vero) e F1.16c (benchmark di fase in `test-scores`) | proprietario |
| 2026-11-07 | 0.43 | F1.16b fatto (PR #29): preset "full" plausibile, densità realistica (scelta A), `Play` sul D.S.; osservazione sui ritornelli dopo un salto in ROADMAP | proprietario |
| 2026-11-07 | 0.44 | F1.16c fatto (PR #31): benchmark di fase sul preset "full", regola 1 istruzione/ns; F1.16 completo, prossimo passo F1.18 | proprietario |
| 2026-11-08 | 0.45 | F1.18 avviato (bozza di ADR-0032, scelte E1–E12 approvate); requisito "MIDI 2.0 di default all'interno" in F3.01; esportazione MIDI 2.0 su file come filone con F3.04 | proprietario |
| 2026-11-08 | 0.46 | F1.18 fatto (PR #33): esportazione MIDI 1.0, profili d'attacco tarati a orecchio (ADR-0027 §15, giri 1–2); in F3.03 la revisione a orecchio di tutte le dinamiche | proprietario |
| 2026-11-08 | 0.47 | F1.17 fatto (PR #35): Fase 1 chiusa, tappa M1 raggiunta (comando `m1`); D13 chiusa (F2.14 confermato); opzioni di riproduzione nelle Preferenze di F2.12; prossimo passo F2.01 | proprietario |
| 2026-11-08 | 0.48 | Revisione del codice dopo M1 (PR #37–#42): duplicazioni e codice inutile rimossi, ADR-0033 (tasto inferiore a metà strada, emenda ADR-0032 E9), indice delle voci nel documento; in F2.23 la rimisura dei conteggi e un benchmark con abbellimenti e note lunghe (D5, D6); prossimo passo resta F2.01 | proprietario |
| 2026-11-09 | 0.49 | Seconda revisione del codice (PR #44–#49): pratiche poco raccomandabili corrette (nomi temporanei unici nel salvataggio, conversioni "impossibili" controllate in debug, costanti razionali verificate in compilazione, errori con causa e posizione, `MigrationError` tipizzato, timeout della CI, permessi e link simbolici nel salvataggio); ADR-0034 (moduli privati, un solo percorso per elemento, errori esaustivi); nei commenti le sigle delle decisioni si scrivono con il loro ADR; funzioni lunghe divise nei loro passi; prossimo passo resta F2.01 | proprietario |
| 2026-11-09 | 0.50 | F2.01 fatto (ADR-0036 Accepted): mattoni dell'interfaccia verificati e misurati insieme; nuovo F2.11b (la nostra barra del titolo, con un suo ADR) | proprietario |
| 2026-11-10 | 0.51 | F2.02 diviso in F2.02a (fatto, ADR-0037: dieci coppie di temi, Studio predefinito, personalizzazione) e F2.02b (tema di sistema); nuovo F2.12b (editor dei temi); note in F2.07 (token del testo), F2.09 (densità), F2.12 (nomi dei temi, file delle impostazioni); ambra delle guide corretta | proprietario |
| 2026-11-10 | 0.52 | F2.02b fatto (ADR-0038 Accepted: portale XDG con `zbus` 5.19 su Linux, `winit` su Windows e macOS in F2.04, lo 0 del portale vale chiaro, prima lettura entro 250 ms, avvisi RustSec di zbus 5 ignorati con AccessKit); nota in F2.04 (tema di sistema con `winit`, passaggio a zbus 6 con AccessKit); prossimo passo F2.03 | proprietario |
| 2026-11-10 | 0.53 | F2.03 fatto (ADR-0039 Accepted, D6 emendato: ombra a 12 campioni misurati); note in F2.04 (presentazione con `softbuffer`), F2.05 (PNG e `miniz_oxide`), F2.07 (budget del fotogramma intero con la cache dei glifi); prossimo passo F2.04 | proprietario |
| 2026-11-10 | 0.54 | F2.04 diviso in F2.04a (fatto, ADR-0040: finestra, ciclo eventi, input; tre errori trovati dal proprietario e corretti) e F2.04b (tema di sistema su Windows e macOS, cambi di tema seguiti); note di F2.04 spostate in F2.04b; nota in F2.08 (AccessKit nel punto di preparazione); prossimo passo F2.04b | proprietario |
| 2026-11-10 | 0.55 | F2.04b fatto (PR #60): tema di sistema su Windows e macOS con `winit`, cambi seguiti a programma aperto su una sola strada (`EventLoopProxy`); nota di zbus 6 spostata in F2.08; nota in F2.12 (barra del titolo con un modo forzato); prossimo passo F2.05 | proprietario |
| 2026-11-11 | 0.56 | F2.05 fatto (PR #61, ADR-0041 Accepted: screenshot senza finestra da un binario per sviluppatori, catalogo di scene, metà scura di Studio che emenda ADR-0014 §7 e ADR-0037 T10, mai committati); nota in F2.15 (primi screenshot veri, immagini di riferimento); prossimo passo F2.06 | proprietario |
| 2026-11-11 | 0.57 | F2.06 fatto (ADR-0042 Accepted: GPU misurata a 1080p e 4K, niente GPU per ora, `vello_cpu` dietro la nostra lista di disegno); nuovo F2.06b (backend `vello_cpu`); note in F2.07 (glifi per `vello_cpu`), F2.23 (rimisura della GPU), F3.04 (xrun con i thread di disegno); prossimo passo F2.06b | proprietario |
| 2026-11-11 | 0.58 | F2.06b fatto (PR #63, ADR-0043 Accepted: `tiny-skia` resta, `vello_cpu` scartato dopo un confronto falsato, ombre in cache con l'interno riempito da tabella); nota in F2.07 (cache dei glifi per `tiny-skia`); prossimo passo F2.07 | proprietario |
| 2026-11-12 | 0.59 | F2.07 diventa l'ADR del testo (fatto, ADR-0044 Accepted: crate `orchestra-text`, cinque font inclusi, cache dei glifi da 8 MB, `GlyphRun`, a capo secondo UAX #14, token del testo); nuovi F2.07b (realizzazione) e F2.07c (token, scena di riferimento, budget); note di F2.07 spostate in F2.07b e F2.07c; un'unica PR per l'intero passo; prossimo passo F2.07b | proprietario |
| 2026-11-12 | 0.60 | F2.07b fatto (glyph run e cache dei glifi, contrasto del testo γ = 1,45 scelto dal proprietario); note in F2.07b (risultati), F2.10 (cursore sui cluster), F2.17 (SMuFL solo in Bravura), F2.07c (fusione dei pixel prima di un ADR sul budget); prossimo passo F2.07c | proprietario |
| 2026-11-12 | 0.61 | F2.07c fatto e con esso F2.07 (token del testo, `Faces::glyph_box`, scena di riferimento con glifi a 18,3 M istruzioni entro il budget di 33 M); note in F2.07c (risultati), F2.17 (riquadri SMuFL), F2.12b (cambiare un token del testo reimpagina); prossimo passo F2.08 | proprietario |
| 2026-11-12 | 0.62 | F2.08 fatto (ADR-0045 Accepted, D12 chiusa: widget ritenuti, layout nostro, eventi, focus, AccessKit per widget); note in F2.09 (AccessKit, obiettivo 0,5 M per evento) e F2.10 (appunti, `arboard`); prossimo passo F2.09 | proprietario |
| 2026-11-12 | 0.63 | F2.09 diviso in F2.09a–d; F2.09a fatto (nucleo dei widget, densità; un clic su 200 widget 63 000 istruzioni); nota in F2.09d (scorrimento e coordinate); prossimo passo F2.09b | proprietario |
| 2026-11-12 | 0.64 | F2.09b fatto (AccessKit, etichetta, pulsante); aggiunto e fatto F2.09b2 (cache dei rettangoli arrotondati: un evento su un pulsante da 0,9 M a 0,37 M istruzioni); nota in F2.09c (prova con Orca); prossimo passo F2.09c | proprietario |
| 2026-11-12 | 0.65 | F2.09c fatto (casella, interruttore, cursore, anteprima Riproduzione); aggiunto e fatto F2.09c2 (ADR-0046 Accepted: convenzioni dei controlli di valore); nota in F2.11 (registro delle scorciatoie personalizzabili); nuovo F2.12c (editor delle scorciatoie). *Riga ricostruita il 2026-11-13 dal registro della ROADMAP: mancava* | proprietario |
| 2026-11-13 | 0.66 | F2.09d fatto e con esso F2.09 (area scorrevole e divisore; precisazioni in ADR-0043, ADR-0045, ADR-0046; uno scatto di rotella su 200 widget a 17,7 M istruzioni); nuovo F2.09e (forme del puntatore); nota in F2.10 (cursore di testo portato in vista, margine per l'anello del fuoco); prossimo passo F2.09e | proprietario |
| 2026-11-13 | 0.67 | F2.09e fatto (PR #71; precisazioni WG1–WG5 di ADR-0045 e una di ADR-0040: la forma del puntatore chiesta al widget per un punto, doppia freccia sopra il divisore, divisore più discreto sotto il puntatore per scelta del proprietario; 621 istruzioni per la domanda; provato a mano dal proprietario); note in F2.10 (forma `Text`) e F2.11b (forme dei bordi della finestra); prossimo passo F2.10 | proprietario |
| 2026-11-13 | 0.68 | F2.10 diviso in F2.10a–c; F2.10a fatto (PR #72, ADR-0047 Accepted: il campo di testo; appunti `arboard` con *data-control*, scelti dal proprietario sulle misure); note in F2.10b, F2.10c, F2.11 (menu Modifica e campo con il fuoco), F2.12 (lampeggio del cursore); rimandati la selezione primaria e il campo multiriga; prossimo passo F2.10b | proprietario |
| 2026-11-14 | 0.69 | F2.10b1 fatto (PR #73: il nucleo di modifica senza display); F2.10b diviso in F2.10b1–b3: l'accessibilità del campo passa nel nuovo F2.10b3; in F2.10b2 il segnaposto e il campo "Nome della traccia" nell'anteprima (scelte del proprietario); prossimo passo F2.10b2 | proprietario |
| 2026-11-14 | 0.70 | F2.10b2 fatto (PR #74: il widget del campo di testo, sveglie a tempo, segmento sovrapposto, forme in cache nei ridisegni parziali; un tasto 0,43 M, un lampeggio 68 mila); precisazioni di ADR-0040, ADR-0043, ADR-0045 e ADR-0047 approvate; note in F2.10b3 (nodo `TextInput` già presente) e F2.12 (lampeggio spento); prossimo passo F2.10b3 | proprietario |
| 2026-11-15 | 0.71 | F2.10b3 fatto (PR #77: accessibilità del campo di testo, più run per riga, tre azioni di testo, `accesskit_consumer` nei test; un tasto 0,47 M accettato); nota in F2.10c (run durante il preedit); nuovo F2.09f (etichette accorciate con i puntini); F2.10b2 provato a schermo | proprietario |
| 2026-11-15 | 0.72 | F2.10c diviso in F2.10c1 (appunti, scritto: manca la prova a mano) e F2.10c2 (IME, per cui va installato Fcitx5); precisazioni di ADR-0040 e ADR-0047 per gli appunti | proprietario |
| 2026-11-15 | 0.73 | F2.10c1 fatto (PR #79): appunti provati a mano dal proprietario su Wayland e su X11 (XWayland); prossimo passo F2.10c2 (dopo l'installazione di Fcitx5) oppure F2.09f | proprietario |
| 2026-11-15 | 0.74 | F2.09f fatto (PR #80): testi accorciati con i puntini in etichette, interruttori e pulsanti (precisazioni WJ1–WJ7 di ADR-0045 e una di ADR-0044), provato a schermo dal proprietario; nota in F2.11 (suggerimento con il testo intero); prossimo passo F2.10c2, dopo l'installazione di Fcitx5 | proprietario |
| 2026-11-17 | 0.75 | F2.10c2 fatto (PR #81): metodi di input nel campo di testo, regola (b) senza filtro, scelte D1–D7, precisazioni di ADR-0040, ADR-0045 e ADR-0047, provato a mano dal proprietario con Fcitx5 su Wayland e X11; F2.10b, F2.10c e F2.10 chiusi; nota per un passo futuro sul font di riserva CJK; prossimo passo F2.11 | proprietario |
| 2026-11-17 | 0.76 | F2.11 diviso in F2.11a, F2.11c, F2.11d, F2.11e; F2.11a fatto (ADR-0048 Accepted: azioni, contesti, scorciatoie per piattaforma e personalizzate, modello unico dei menu, strato dei popup, suggerimenti); prossimo passo F2.11c | proprietario |
| 2026-11-17 | 0.77 | F2.11c fatto: strati della lista di disegno, menu e suggerimento; suggerimento senza ombra (scelta B del proprietario sulle misure); precisioni di ADR-0039 e ADR-0048; note in F2.11d; prossimo passo F2.11d | proprietario |
| 2026-11-18 | 0.78 | F2.11d diviso in F2.11d1 e F2.11d2; F2.11d1 fatto (registro delle azioni e scorciatoie, scelte A–E del proprietario e precisioni di ADR-0048, precisione di ADR-0040: tasto fisico e richieste alla finestra; dodici termini nuovi nel glossario); note in F2.11d2; prossimo passo F2.11d2 | proprietario |
| 2026-11-19 | 0.79 | F2.11d2 diviso in F2.11d2a e F2.11d2b; F2.11d2a fatto (modello unico dei menu, menu contestuali, scorciatoie nello stile della piattaforma e tradotte, puntini, "Guida per l'utente"; scelte S1–S3, menu senza ombra per scelta B del proprietario, precisioni di ADR-0048); note in F2.11d2b e F2.11e; prossimo passo F2.11d2b | proprietario |
| 2026-11-19 | 0.80 | F2.11d2b fatto (barra dei menu disegnata, F10 e Alt da solo, Alt+lettera prima del widget con il fuoco, mnemonici nei sei cataloghi; scelte 1–6 e precisioni di ADR-0048 del proprietario); F2.11d chiuso; prossimo passo F2.11e | proprietario |
| 2026-11-23 | 0.81 | F2.11e diviso in F2.11e1 ed F2.11e2; F2.11e1 fatto (PR #87: il menu di sistema descritto dal modello unico, `muda` dietro `SystemMenuHost`, un solo lettore delle azioni cambiate, test in CI su macOS; misura: binario +3,9% dopo lo `strip`, circa 8 s di compilazione, costo accettato; precisioni di ADR-0048); prossimo passo F2.11e2 | proprietario |
| 2026-11-23 | 0.82 | F2.11e2 fatto (PR #88: voci di sistema del menu dell'app e menu Finestra su macOS, ⌘H ⌥⌘H ⌘M tasti fissi, nomi di Apple nei sei cataloghi; scelte 1–4 e precisioni di ADR-0048); F2.11e chiuso; nota in F2.12 (Informazioni su Orchestra); prossimo passo F2.11b | proprietario |
| 2026-11-23 | 0.83 | F2.11b diviso in F2.11b1–b3; F2.11b1 fatto (ADR-0049 Accepted: la nostra barra del titolo solo dove il sistema non ne disegna una, sonda delle decorazioni, menu nella barra, pulsanti di GNOME); nota futura su `softbuffer` 0.5; prossimo passo F2.11b2 | proprietario |
| 2026-11-23 | 0.84 | F2.11b2 e F2.11b3 fatti (una PR: sonda, barra del titolo nostra con menu e pulsanti, fascia di ridimensionamento, `button-layout` di GNOME; precisioni di ADR-0049; provati a mano su KDE); F2.11b chiuso; nota per una prova su GNOME vero; prossimo passo F2.12 | proprietario |
| 2026-11-23 | 0.85 | F2.11 segnato ✅; F2.12 diviso in F2.12a1–a5; F2.12a1 fatto (ADR-0050 Accepted: finestre di dialogo come livelli modali, file delle impostazioni, Preferenze applicate subito, Informazioni su; raccomandazioni DG1–DG10 seguite dal proprietario); prossimo passo F2.12a2 | proprietario |
| 2026-11-23 | 0.86 | F2.12a2 fatto (file delle impostazioni: scelte S1–S9 e precisioni P1–P6 di ADR-0050); note in F2.12a4 (sveglia dell'archivio, scorciatoie salvate) e per un log futuro; prossimo passo F2.12a3 | proprietario |
| 2026-11-23 | 0.87 | F2.12a3 diviso in F2.12a3a e F2.12a3b; F2.12a3a fatto (finestre di dialogo; cornice d'accento al posto del velo dopo le misure e gli screenshot, modifica di ADR-0050 DG2); nota in F2.12a3b; prossimo passo F2.12a3b | proprietario |
| 2026-11-24 | 0.88 | F2.12a3b fatto (Informazioni su Orchestra, scelte 1–4 e precisioni di ADR-0050), quindi F2.12a3 fatto; nota in F6 (link cliccabili, hash del commit); prossimo passo F2.12a4 | proprietario |
| 2026-11-24 | 0.89 | F2.12a4 diviso in F2.12a4a e F2.12a4b; F2.12a4a fatto (struttura delle Preferenze e Aspetto, scelte 1–8, precisioni di ADR-0050, ADR-0040, ADR-0048); note in F2.12a4b; prossimo passo F2.12a4b | proprietario |
| 2026-11-24 | 0.90 | F2.12a4b diviso in F2.12a4b1 e F2.12a4b2; F2.12a4b1 fatto (Lingua, Tastiera, impostazioni all'avvio, capitolo delle guide; scelte 1–6, precisioni di ADR-0050 e ADR-0046); note in F2.12a4b2; prossimo passo F2.12a4b2 | proprietario |
| 2026-11-24 | 0.91 | F2.12a4b2 fatto (Riproduzione: la configurazione dei valori tarati a orecchio; scelte 1–6, ADR-0027 §17, precisioni di ADR-0050), quindi F2.12a4b e F2.12a4 fatti; prossimo passo F2.12a5 | proprietario |
| 2026-11-24 | 0.92 | F2.12a5 diviso in F2.12a5a (finestra di scelta dei file) e F2.12a5b (progetto aperto); scelte 1–6 di F2.12a5a approvate; prossimo passo F2.12a5a | proprietario |
| 2026-11-24 | 0.93 | F2.12a5a fatto (PR #99: finestre di scelta dei file con `rfd` 0.18, sonda del portale, livello che blocca; provato a mano dal proprietario su KDE Wayland e X11); nota in F2.12a5b (estensione aggiunta al nome salvato); prossimo passo F2.12a5b | proprietario |
| 2026-11-25 | 0.94 | F2.12a5b fatto, quindi F2.12a5 fatto (PR #100: il progetto aperto, Nuovo con una battuta, il bug delle battute in un documento vuoto corretto in `core-model`; provato a mano dal proprietario); limiti annotati per F2.14 e F2.22; prossimo passo F2.12c | proprietario |
| 2026-11-25 | 0.95 | F2.12c diviso in F2.12c1 (l'editor) e F2.12c2 (importazione ed esportazione); F2.12c1 fatto (PR #101; provato a mano dal proprietario); limite dei contesti annotato; prossimo passo F2.12c2 | proprietario |
| 2026-11-25 | 0.96 | F2.12c2 fatto (PR #102, ADR-0051: file di scorciatoie; provato a mano dal proprietario), quindi F2.12c fatto; prossimo passo F2.12b | proprietario |
| 2026-11-26 | 0.97 | F2.12b diviso in F2.12b1 (temi personalizzati e colori, in corso) e F2.12b2 (forme, testo, importazione ed esportazione); F2.12b3 (selettore visivo dei colori, chiesto dal proprietario); nota in F2.12b1: avvisi di leggibilità in cima, a parole e senza numeri | proprietario |
| 2026-11-26 | 0.98 | F2.12b1 fatto (PR #103: temi personalizzati, colori della metà mostrata, avvisi di leggibilità con consigli calcolati, anelli del fuoco non più tagliati nelle aree che scorrono; provato a mano dal proprietario); prossimo passo F2.12b2 | proprietario |
| 2026-11-26 | 0.99 | F2.12b2 diviso in F2.12b2a (testo, forme, densità; uguali nelle due metà, cursore unico in percentuale per il testo, limiti sicuri, nessun avviso aggiuntivo, ordine Testo → Forme → Densità prima dei colori) e F2.12b2b (file dei temi) | proprietario |
| 2026-11-26 | 1.00 | F2.12b2a fatto (PR #104: testo, linee e densità nell'editor dei temi, uguali nelle due metà; le Preferenze stanno nella finestra in ogni lingua con il testo al 150%; provato a mano dal proprietario); prossimo passo F2.12b2b | proprietario |
| 2026-11-26 | 1.01 | F2.12b2b fatto (PR #105, ADR-0052: file dei temi `.orchestra-theme`, *Importa…* ed *Esporta…*; provato a mano dal proprietario), quindi F2.12b2 fatto; prossimo passo F2.12b3 | proprietario |
| 2026-11-26 | 1.02 | F2.12b3 diviso in F2.12b3a (il widget) e F2.12b3b (nell'editor dei temi); scelte 1–7 approvate dal proprietario | proprietario |
| 2026-11-26 | 1.03 | F2.12b3a fatto (PR #106: il widget `ColorPicker` e le immagini dei widget, precisioni di ADR-0039 D4 e ADR-0045 approvate dal proprietario; non ancora visibile all'utente); prossimo passo F2.12b3b | proprietario |
| 2026-11-26 | 1.04 | F2.12b3b avviato: il selettore si apre dentro l'elenco sotto la riga del colore (variante B, scelta del proprietario) invece che in un livello sopra l'interfaccia; punti 1–7 approvati | proprietario |
| 2026-11-26 | 1.05 | F2.12b3b fatto (PR #107: il selettore dei colori nell'editor dei temi, sotto la riga; profilo di sviluppo che ottimizza le dipendenze e i crate di disegno, precisione di ADR-0035; selettore fermo durante il trascinamento; provato a mano dal proprietario), quindi F2.12b3, F2.12b e F2.12 fatti; prossimo passo F2.13 | proprietario |
| 2026-11-27 | 1.06 | F2.13 fatto (PR #108, ADR-0053: la lingua cambia subito ricostruendo le viste dal modello e dalle impostazioni; *Lingua del sistema* letta con `sys-locale` e nominata tra parentesi; regola di ripiego per lingua e, per l'inglese, per regione; provato a mano dal proprietario); prossimo passo F2.14 | proprietario |
| 2026-11-27 | 1.07 | F2.14 avviato: ADR-0054 Accepted (thread di lavoro dei progetti, salvataggio automatico ogni 2 minuti in una copia di recupero, crash riconosciuto da un lucchetto del sistema, domanda all'avvio); F2.14 diviso in F2.14a e F2.14b | proprietario |
| 2026-11-27 | 1.08 | F2.14a fatto (aprire e salvare su un thread di lavoro, fotografia del documento, strato occupato con il puntatore di attesa, chiusura che aspetta; precisioni AP1–AP7 di ADR-0054; provato a mano dal proprietario); prossimo passo F2.14b | proprietario |
| 2026-11-29 | 1.09 | F2.14b diviso in F2.14b1 (il motore) e F2.14b2 (l'interfaccia); F2.14b1 fatto (cartella e sessione di recupero con lucchetto, descrizione con file golden, impostazioni versione 2, timer, test con un processo ucciso davvero; precisioni AQ1–AQ7 di ADR-0054 approvate dal proprietario); prossimo passo F2.14b2 | proprietario |
| 2026-11-30 | 1.10 | F2.14b2 diviso in F2.14b2a (la domanda all'avvio *Recupera / Scarta / Più tardi*, la copia illeggibile, l'esempio `crash`) e F2.14b2b (la finestra del primo fallimento, l'avviso "cartella non disponibile", la sezione *Salvataggio*); F2.14b2a fatto e provato a mano dal proprietario; prossimo passo F2.14b2b | proprietario |
| 2026-11-30 | 1.11 | F2.14b2b fatto (PR #112: errore del primo fallimento del salvataggio automatico, avviso "non disponibile" all'avvio, sezione *Salvataggio* nelle Preferenze; precisioni AS1–AS5 di ADR-0054); con lui F2.14b e F2.14 fatti; la prova a mano del fallimento rimandata a F2.21 (opzione 2 del proprietario); prossimo passo F2.15 | proprietario |
| 2026-11-30 | 1.12 | F2.15 fatto (PR #113: guide con tutti gli screenshot, edizione "Fase 2A"); F2A fatta, tappa M2A raggiunta (prova del proprietario su Linux e Windows); D18 chiusa; nuove D23–D27; stime ricalcolate con i dati di F2A (circa 50 PR di passo contro 25–35 sessioni stimate): F2B 35–50, F3 40–65, medio termine 125–165; prossimo un piccolo passo `fix/` per lo spazio attorno alla marcatura del divisore, poi F2.16 | proprietario |
| 2026-12-01 | 1.13 | F2.15b fatto (PR #114: l'anello di focus del divisore dentro la fascia, larga `max(spazio piccolo, 6, 2 × spessore del focus + 6)`, 10 px con i temi predefiniti; opzione A del proprietario, `User-visible: no`); nuovo F2.15c (correzione della descrizione per l'accessibilità del campo di testo, trovata durante F2.15b), da fare prima di F2.16 per scelta del proprietario | proprietario |
| 2026-12-01 | 1.14 | F2.15c fatto (PR #115: aveva ragione il widget, corretto l'oracolo del test di proprietà del campo di testo, seme salvato e caso fisso; `User-visible: no`); prossimo passo F2.16 | proprietario |
| 2026-12-01 | 1.15 | Quarta revisione del codice (fuori dai passi): duplicati in `ui`, `io`, `app` e nei test, codice obsoleto, dipendenze interne non usate, spike GUI rimossi, aggiornamenti compatibili, bug di `bench --compare` corretto (PR #116–#121, tutto approvato dal proprietario); `muda` 0.22 e `zbus` 6 da valutare in un passo a sé; prossimo passo F2.16 | proprietario |
| 2026-12-01 | 1.16 | Quinta revisione del codice (fuori dai passi): 128 `allow` inutili rimossi e `#[expect]` come regola (ADR-0055), un solo errore per i file di scorciatoie e di tema e un solo `SaveError`, piccoli aggiustamenti, una voce superata di `deny.toml` (PR #122–#125, tutto approvato dal proprietario); prossimo passo F2.16 | proprietario |
| 2026-12-01 | 1.17 | Sesta revisione del codice (fuori dai passi), sulle pratiche: crate `orchestra-invariant` e indici senza panic in tutte le librerie, errori impossibili dell'app resi visibili, un solo orologio, risposte del thread di lavoro al passo successivo (ADR-0054 AT1, causa dei test intermittenti), indicatori con un nome invece di booleani, `TempDir` per i test, `rust-toolchain.toml` (PR #126–#129, tutto approvato dal proprietario; P2.2 tolto dal proprietario); nota per F2.21 sulla divisione di `Demo`; prossimo passo F2.16 | proprietario |
| 2026-12-01 | 1.18 | Settima revisione del codice (fuori dai passi), sulle pratiche: limite di 100 000 battute (precisazione di ADR-0022), `#[must_use]` sui risultati da non buttare, sottosequenze "impossibili" rese visibili nelle build di debug, errore tipizzato della barra dei menu di macOS, nota sui numeri nei testi tradotti (PR #130–#133, tutto approvato dal proprietario); prossimo passo F2.16 | proprietario |
| 2026-12-03 | 1.19 | F2.16 fatto (ADR-0056 Accepted: quattro stadi in cache, celle (rigo, battuta) con arresto anticipato, invalidazione dal `ChangeSet` con indice degli oggetti disegnati, layout sincrono, sistemi incisi solo quando servono, elementi compatti, `f32` deterministici, scelte di incisione come strato a sé, vista a pagine e continua; prototipo e misure in `spikes/engraving`); note in F2.17–F2.21; prossimo passo F2.17 | proprietario |
| 2026-12-03 | 1.20 | F2.17 diviso in F2.17a e F2.17b; F2.17a fatto (metadati SMuFL di Bravura come tabella compilata e verificata; scelte M1–M6, campionario M7 per F2.17b; precisazione di ADR-0056 EG12); nota sui metri C e C tagliato; prossimo passo F2.17b | proprietario |
| 2026-12-03 | 1.21 | F2.17b fatto (elementi incisi da 16 byte, primitive, `ui::record_items`, campionario approvato a occhio dal proprietario; scelte P1–P7), quindi F2.17 fatto; nota in F2.18 sui valori provvisori di spaziatura e sulle chiavi rare; prossimo passo F2.18 | proprietario |
| 2026-12-03 | 1.22 | F2.18 diviso in F2.18a, F2.18b e F2.18c; F2.18a fatto (regole d'incisione v0 in ADR-0056, cella S1 di una voce; scelte S1–S10); D14 chiusa; note in F2.18b; prossimo passo F2.18b | proprietario |
| 2026-12-03 | 1.23 | F2.18b diviso in F2.18b1 e F2.18b2; F2.18b1 fatto (colonne S2, fila di battute, vista continua; scelte T1–T8; gambi di spessore uniforme dopo la prova a occhio del proprietario); opzione A del proprietario: F2.18c (travature e taratura) prima di F2.18b2; nota in F2.21; prossimo passo F2.18c | proprietario |
| 2026-12-03 | 1.24 | F2.18c diviso in F2.18c1 e F2.18c2; F2.18c1 fatto (travature, scelte B1–B7; spaziatura tarata a occhio dal proprietario: s₀ 2,0, a 0,7, margine 0,45); nuovo F2.20b (spaziatura personalizzabile globale, per battuta e per passaggio, requisito del proprietario); nota su una formula di spaziatura alternativa; prossimo passo F2.18c2 | proprietario |
| 2026-12-03 | 1.25 | F2.18c2 fatto (benchmark, memoria per cella con tetto provvisorio di 1 500 byte, test dei numeri sulle tre piattaforme; scelte M1–M4); compattazione delle cache in F2.18b2; nota in F2.23 sul costo delle colonne; prossimo passo F2.18b2 | proprietario |
| 2026-12-03 | 1.26 | F2.18b2 diviso in F2.18b2a e F2.18b2b; F2.18b2a fatto (motore incrementale `Engraver`, compattazione delle cache, tetto della memoria a 1 300 byte approvato dal proprietario; scelte E1–E6); nota sull'obiettivo di circa 1 KB per cella; prossimo passo F2.18b2b | proprietario |
| 2026-12-04 | 1.27 | F2.18b2b fatto (oracolo a proprietà, tre errori del motore corretti: disposizione dei movimenti per battuta, chiave iniziale, portata dei cambi; ADR-0056 C1, C2; benchmark dell'aggiornamento); F2.18 completo; note in F2.23 (cambio di armatura sulla partitura pesante ≈ 1,4 s stimati) e in F2.19/F2.20 (armatura a metà battuta non disegnata); prossimo passo F2.19 | proprietario |
| 2026-12-04 | 1.28 | F2.19 diviso in F2.19a1, F2.19a2, F2.19b, F2.19c; F2.19a1 fatto (segni sugli accordi e cambi dentro la battuta, ADR-0056 R14–R19); chiusa la nota sull'armatura a metà battuta; limiti noti annotati; prossimo passo F2.19a2 | proprietario |
| 2026-12-04 | 1.29 | F2.19a2 diviso in F2.19a2 (gruppi irregolari) e F2.19a3 (abbellimenti); F2.19a2 fatto (ADR-0056 R20–R22); nuovo F2.19a2b (compattazione della cella); parentesi unica dei gruppi oltre la stanghetta in F2.19b; prossimo passo F2.19a2b | proprietario |
| 2026-12-04 | 1.30 | F2.19a2b fatto (vettori della cella e dei gruppi di travatura come sezioni fisse; memoria 1 157 / 1 105 byte per cella, tetto 1 250); prossimo passo F2.19a3 | proprietario |
| 2026-12-04 | 1.31 | F2.19a3 fatto (abbellimenti, ADR-0056 R23–R26; errore di F2.19a2 corretto nel motore); limiti noti degli abbellimenti annotati; prossimo passo F2.19b | proprietario |
| 2026-12-04 | 1.32 | F2.19b diviso in F2.19b1 e F2.19b2; F2.19b1 fatto (legature di valore, ADR-0056 R27–R29); indice EG3 spostato in F2.20; limiti noti delle legature annotati; prossimo passo F2.19b2 | proprietario |
| 2026-12-04 | 1.33 | F2.19b2 fatto (legature di portamento, parentesi dei gruppi oltre la stanghetta; ADR-0056 R30–R32); F2.19c senza l'indice (passato a F2.20); limiti noti annotati; prossimo passo F2.19c | proprietario |
| 2026-12-05 | 1.34 | F2.19c diviso in F2.19c1 e F2.19c2; F2.19c1 fatto (dinamiche e forcelle, ADR-0056 R33–R36); nuovo F2.19d (testi nella partitura); D10: indice per posizione delle legature in F2.20 (opzione 1); limiti noti annotati; prossimo passo F2.19c2 | proprietario |
| 2026-12-06 | 1.35 | F2.19c2 diviso in F2.19c2a e F2.19c2b; F2.19c2a fatto (linee d'ottava nel modello, formato del file versione 2; ADR-0024 §14, ADR-0026 §13, ADR-0029 versione 2); corretto l'"effetto sul playback" (nessuno, ADR-0024 C1); nota in F2.22 (8va che lascia le note scritte); prossimo passo F2.19c2b | proprietario |
| 2026-12-06 | 1.36 | F2.19c2b fatto (linee d'ottava incise, ADR-0056 R37–R40), quindi F2.19c2 fatto; limiti noti annotati; nota in F2.20 (linee d'ottava nella distanza fra i righi); prossimo passo F2.19d | proprietario |
| 2026-12-06 | 1.37 | F2.19d diviso in F2.19d1 e F2.19d2; F2.19d1 fatto (parole nella partitura, ADR-0057, ADR-0056 R41–R43); limiti noti annotati; nota in F2.23 (lettura più veloce dell'inchiostro delle dinamiche); prossimo passo F2.19d2 | proprietario |
| 2026-12-06 | 1.38 | F2.19d2 fatto (espressioni come dinamiche a testo libero, strada B, ADR-0024 §15), quindi F2.19d e F2.19 fatti; nota in "Oltre" sui testi di tecnica; prossimo passo F2.20 | proprietario |
| 2026-12-07 | 1.39 | F2.20 diviso dal proprietario in F2.20a1 (più voci su un rigo), F2.20a2 (più righi e accollature), F2.20a3 (sistemi e interruzioni di riga), F2.20a4 (indice degli oggetti disegnati); F2.20a1 fatto (ADR-0056 R44–R48; costi più vecchi della cella tolti con l'opzione B); limiti noti annotati; prossimo passo F2.20a2 | proprietario |
| 2026-12-07 | 1.40 | F2.20a2 diviso dal proprietario in F2.20a2a1 (coordinate per rigo, opzione A, ADR-0056 R49–R50), F2.20a2a2 (distanze, graffa e pianoforte; D1–D4 come raccomandate) e F2.20a2b (gruppi di strumenti, formato v3); F2.20a2a1 fatto; prossimo passo F2.20a2a2 | proprietario |
| 2026-12-08 | 1.41 | F2.20a2a2 fatto (PR #157; distanza fra i righi dall'ingombro, graffa e stanghette del pianoforte, dinamiche fra i righi; ADR-0056 R51–R54; regressione dei benchmark accettata, opzione A); nota in F2.20a3 (profili per cella, opzione B); prossimo passo F2.20a2b | proprietario |
| 2026-12-08 | 1.42 | F2.20a2b diviso dal proprietario in F2.20a2b1 (gruppi nel documento, formato v3) e F2.20a2b2 (gruppi disegnati); G1–G4 e G6 approvati; nota sui gruppi automatici per famiglia | proprietario |
| 2026-12-08 | 1.43 | F2.20a2b1 fatto (PR #158; gruppi di strumenti nel documento, comandi, file versione 3; ADR-0058 approvato con le precisazioni ADR-0026 §14 e ADR-0029 "Versione 3"); prossimo passo F2.20a2b2 | proprietario |
| 2026-12-08 | 1.44 | F2.20a2b2 fatto (PR #159; parentesi, sotto-parentesi e graffa di uno strumento raggruppato spostata fuori, G5 = A; stanghette attraverso una parentesi; H1–H4; ADR-0056 R55–R57; corretta la linea d'inizio che non attraversava l'ultimo rigo); prossimo passo F2.20a3 | proprietario |
| 2026-12-09 | 1.45 | F2.20a3 diviso dal proprietario in F2.20a3a (sistemi e pagine) e F2.20a3b (interruzioni forzate, file v4); F2.20a3a fatto (PR #160; P1–P9 come raccomandate, ADR-0056 R58–R63; corretto un errore del motore già su `main`, i gruppi irregolari vicini alle battute inserite); nuovo F2.20a3c (profili per cella, P7 rimandato); note in F2.21 (altezze dei sistemi fuori vista), F2.23 (prefisso d'inizio sistema in memoria) e in "Oltre" (costo dallo spazio aggiunto); prossimo passo F2.20a3b | proprietario |
| 2026-12-09 | 1.46 | F2.20a3b fatto (PR #161; B1–B10 come raccomandate, ADR-0059 approvato con le precisazioni ADR-0026 §15 e ADR-0029 "Versione 4"; file versione 4 con la sezione `layout`; interruzioni nella partitura "full"); note in F2.22 (comandi da tastiera per le interruzioni) e in "Oltre" ("tieni insieme queste battute"); prossimo passo F2.20a3c | proprietario |
| 2026-12-10 | 1.47 | F2.20a3c fatto (PR #162; inchiostro delle colonne delle celle, opzione A, gambi e code contati a parte, ADR-0056 R64; ottimizzazione con l'opzione 3, regressione dei benchmark accettata); note in F2.21 (rettangoli per la stima delle altezze) e in F2.23 (costo dell'apertura); prossimo passo F2.20a4 | proprietario |
| 2026-12-10 | 1.48 | F2.20a4 fatto (PR #163; indice degli oggetti disegnati nell'`Engraver`, sistemi ridisposti solo dove l'oggetto era ed è, legature della riga lette dall'indice, ADR-0056 R65; una dinamica da 343 sistemi a uno sulla partitura pesante); prossimo passo F2.20b | proprietario |
| 2026-12-10 | 1.49 | F2.20b diviso dal proprietario in F2.20b1 (modello e file) e F2.20b2 (incisione); F2.20b1 fatto (PR #164; S1–S9 come raccomandate, opzione 1: fattore per battuta come proprietà della battuta senza ID; densità al posto di s₀; file v5; ADR-0060 accettato); in "Oltre" il sistema non giustificato prima di un'interruzione forzata; prossimo passo F2.20b2 | proprietario |
| 2026-12-11 | 1.50 | F2.20b2 fatto (PR #165; scelte Z1–Z4 come raccomandate, precisazione di ADR-0060 SP8: scala dei fattori applicata alla forza, `SpacingRule` per contrasto e margine), quindi F2.20b fatto; nota in F2.23 (cambio di contrasto o margine ≈ 0,5 s sulla partitura pesante); prossimo passo F2.21 | proprietario |
| 2026-12-11 | 1.51 | F2.21 diviso in F2.21a1, F2.21a2, F2.21b e F2.21c; F2.21a1 fatto (PR #166; V1–V9 come raccomandate, precisazione di ADR-0037: `paper` e `ink`, coppia a 7:1); corretto in `orchestra-ui` il menu contestuale dei campi nei dialoghi; nota P4 della sesta revisione fatta; prossimo passo F2.21a2 | proprietario |
| 2026-12-12 | 1.52 | F2.21a2 fatto (PR #167; V3–V5, V7, V8 come raccomandate, ADR-0061 Accepted: NV1–NV9); nota per F2.21b sul costo di apertura della partitura pesante (benchmark `notation_view`); prossimo passo F2.21b | proprietario |
| 2026-12-13 | 1.53 | F2.21b fatto (PR #168; L1–L7 come raccomandate: stima dell'altezza dalle celle, vista ferma sul primo sistema in vista, margine di una finestra, lavoro a blocchi nei momenti liberi; precisazioni di ADR-0056 R66–R69 e ADR-0061 NV10–NV12); nota in F2.23 (celle e colonne pigre, nuovo ADR); prossimo passo F2.21c | proprietario |
| 2026-12-16 | 1.54 | F2.21c diviso in F2.21c1 e F2.21c2; F2.21c1 fatto (PR #169; W1–W5 come raccomandate, poi la carta scelta a parte dal tema e chiara in modo predefinito: ADR-0062, che sostituisce la prima frase di ADR-0014 §4; file delle impostazioni versione 3); nota in F2.21c2 (colori leggibili su carta chiara e scura); prossimo passo F2.21c2 | proprietario |
| 2026-12-20 | 1.55 | F2.21c2 diviso in F2.21c2a e F2.21c2b; F2.21c2a fatto (PR #170; Q1–Q8 come raccomandate, ADR-0063 con lo scostamento da Q6: si ridisegnano i sistemi in vista; precisazioni di ADR-0037, ADR-0061, ADR-0062); note in F2.21c2b e F2.22; prossimo passo F2.21c2b | proprietario |
| 2026-12-20 | 1.56 | F2.21c2b diviso in F2.21c2b1 e F2.21c2b2; F2.21c2b1 fatto (PR #171; R1–R11 approvate, R5 rivista per ADR-0048 AM8; ADR-0064 con le due scelte: Maiusc+↑/↓ scorre senza selezione, ←/→ su un intervallo lo riducono sul rigo dell'ancora; precisazioni di ADR-0045, ADR-0048, ADR-0061); nota R10 in F2.21c2b2; prossimo passo F2.21c2b2 | proprietario |
| 2026-12-21 | 1.57 | F2.21c2b2 diviso in F2.21c2b2a e F2.21c2b2b; F2.21c2b2a fatto (PR #172; E1–E10 approvate; ADR-0065 accettato con le precisazioni di ADR-0061 NV6 e ADR-0045 WA5; scostamenti confermati: ruolo `Status`, l'ultimo oggetto scelto, l'ottava non cambia l'altezza letta; regressione di `select_range` +9 % accettata); nota in F2.21c2b2b; prossimo passo F2.21c2b2b | proprietario |
| 2026-12-21 | 1.58 | F2.21c2b2b fatto (PR #173; G1–G9 come raccomandate; precisazione RD9 di ADR-0065 accettata; scostamenti confermati: `Document::object` è una scansione e non una ricerca binaria, l'armatura della partitura in suoni reali, la fine a fine battuta letta con la sola battuta); nota in F2.22 (gli oggetti non ancora cliccabili); prossimo passo F2.22 | proprietario |
| 2026-12-22 | 1.59 | F2.22 diviso in F2.22a (step input), F2.22c (modifica), F2.22d (comandi composti e residui) e nuovo F2.22e (strumenti: un progetto nuovo non ne ha, M2B ne ha bisogno); F2.22a diviso in F2.22a1 (modello) e F2.22a2 (interfaccia); scelte I1–I12 approvate come raccomandate (ADR-0066); nota in F2.22c; prossimo passo F2.22a1 | proprietario |
| 2026-12-22 | 1.60 | F2.22a1 fatto (PR #174; ADR-0066 accettato: cursore d'inserimento, `Command::Overwrite` con le pause scritte per movimenti e le battute aggiunte in fondo, altezza delle lettere, `Command::ShiftPitch`; ADR-0026 §6 invariato, le pause dal comando composto); prossimo passo F2.22a2 | proprietario |
| 2026-12-22 | 1.61 | F2.22a2 diviso in F2.22a2a (modalità, durate, lettere, pausa, cursore, Annulla/Ripristina, lettura) e F2.22a2b (accordi e altezza); scelte J1–J12 approvate come raccomandate (precisazioni dell'ADR-0066); F2.22a2a fatto (PR #175), prova a mano fatta dal proprietario; prossimo passo F2.22a2b | proprietario |
| 2026-12-22 | 1.62 | Scelte K1–K8 di F2.22a2b approvate come raccomandate (precisazioni dell'ADR-0066); F2.22a2b fatto (PR #176), prova a mano fatta dal proprietario; prossimo passo F2.22c | proprietario |
| 2026-12-22 | 1.63 | F2.22c diviso in F2.22c1 (modifica della selezione) e F2.22c2 (voci, gruppi irregolari, direzione dei gambi); scelte L1–L8 approvate come raccomandate (precisazioni dell'ADR-0066, L6 anche dell'ADR-0050 DG5); F2.22c1 fatto (PR #177), prova a mano fatta dal proprietario; prossimo passo F2.22c2 | proprietario |
| 2026-12-23 | 1.64 | F2.22c2 diviso in F2.22c2a (voci), F2.22c2b (direzione dei gambi, formato del file versione 6, nuovo ADR-0067) e F2.22c2c (gruppi irregolari); scelte M1–M12 approvate come raccomandate (precisazioni dell'ADR-0066, ADR-0026 §16); F2.22c2a fatto, provato a mano dal proprietario il 2026-12-23 | proprietario |
| 2026-12-24 | 1.65 | F2.22c2b fatto (direzione dei gambi, ADR-0067, formato del file versione 6; scelte N1–N7 approvate come raccomandate; PR #179); aggiunto «PR #178» alla riga di F2.22c2a | proprietario |
| 2026-12-24 | 1.66 | F2.22c2c diviso in F2.22c2c1 (modello) e F2.22c2c2 (finestra); precisioni P1–P10 approvate come raccomandate (ADR-0066, ADR-0026 §18); F2.22c2c1 fatto (PR #180) | proprietario |
| 2026-12-25 | 1.67 | F2.22c2c2 fatto (PR #181; scelte T1–T8 approvate come raccomandate, precisioni dell'ADR-0066; T4 corregge P5: su un intervallo un gruppo per ogni evento, come MuseScore; T1 aggiunge `keep` a `OverwriteTuplet` nel modello); corretto il bug di `Caret::after` dentro un gruppo irregolare (di F2.22c2c1); prossimo passo F2.22d | proprietario |
| 2026-12-25 | 1.68 | Prova a mano di F2.22c2c2 fatta dal proprietario; nomi dei gruppi irregolari: it «Ottina», «Novina» e fr «Nonolet» al posto delle frasi di MuseScore, gli altri nomi e i rifiuti approvati | proprietario |
| 2026-12-26 | 1.69 | F2.22d diviso in F2.22d1 (voci, battute vuote, interruzioni), F2.22d2 (8va, ritrascrittura, gruppi in valori normali) e F2.22d3 (ripetizione di battuta); F2.22d1 fatto (PR #183; scelte U1–U10 approvate come raccomandate, precisioni dell'ADR-0066: menu Formato, che corregge M10); inserire e togliere battute dalla finestra aggiunto a F2.22b; nota sul segno delle interruzioni sullo schermo; prossimo passo F2.22d2 | proprietario |
| 2026-12-26 | 1.70 | Prova a mano di F2.22d1 fatta dal proprietario; F2.22d2 diviso in F2.22d2a (menu Aggiungi, linee di ottava, Canc sugli oggetti, gruppi in note normali) e F2.22d2b (armature e ritrascrittura); nuovo F2.22f (dinamiche, forcelle, legature dalla finestra, necessarie a M2B); scelte V1–V10 approvate come raccomandate (precisioni dell'ADR-0066; V1 completa P10); F2.22d2a fatto (PR #184) e provato a mano dal proprietario, dettagli confermati; prossimo passo F2.22d2b | proprietario |
| 2026-12-26 | 1.71 | Scelte Q1–Q10 di F2.22d2b approvate come raccomandate (precisioni dell'ADR-0066; Q6 = B: si riscrivono solo le note estranee alla tonalità); il cambio a mano della grafia di una nota aggiunto a F2.22f; F2.22d2b scritto; prossimo passo F2.22d3 | proprietario |
| 2026-12-26 | 1.72 | F2.22d2b fatto (PR #185): prova a mano e dettagli confermati dal proprietario; in F2.23 la misura di un cambio di tonalità dalla finestra, per decidere se incidere prima solo la parte in vista | proprietario |
| 2026-12-26 | 1.73 | Scelte R1–R10 di F2.22d3 approvate come raccomandate (precisioni dell'ADR-0066; R1 = B: solo il segno di una battuta; R7 = A; R8 = A); nuovo F2.22g per i segni di due e quattro battute; F2.22d3 scritto; prossimo passo F2.22e | proprietario |
| 2026-12-26 | 1.74 | F2.22d3 fatto (PR #186, prova a mano ok, dettagli confermati); dalla prova: un rifiuto non dice il motivo a schermo; nuovo F2.22h (soluzione A: messaggio breve in basso), subito dopo F2.22d3 e prima di F2.22e | proprietario |
| 2026-12-26 | 1.75 | Scelte W1–W8 di F2.22h approvate come raccomandate (precisioni dell'ADR-0066; W1 = A: anche i comandi senza effetto visibile; W4 = A: cinque secondi); F2.22h scritto; prossimo passo F2.22e | proprietario |
| 2026-12-26 | 1.76 | F2.22h fatto (PR #187, prova a mano ok, dettagli confermati); prossimo passo F2.22e | proprietario |
| 2026-12-27 | 1.77 | F2.22e diviso in F2.22e1 (modello) e F2.22e2 (finestra), nuovo F2.22e3 (nomi sulla partitura); scelte Z1–Z11 approvate come raccomandate (nuovo ADR-0068), con cinque strumenti aggiunti dal proprietario all'elenco (clarinetto basso, sax baritono, eufonio, mezzosoprano, baritono); in F2.23 la misura di uno strumento aggiunto o tolto, che reincide tutta la partitura; riordino a mano degli strumenti rimandato a un passo da pianificare; F2.22e1 scritto | proprietario |
| 2026-12-27 | 1.78 | F2.22e1 fatto (PR #188, dettagli confermati); prossimo passo F2.22e2 | proprietario |
| 2026-12-27 | 1.79 | F2.22e2 fatto (PR #189, prova a mano ok); scelte AA1–AA9 approvate come raccomandate (precisioni dell'ADR-0068); in F2.23 la misura di *OK* nella finestra Strumenti; avviso RUSTSEC-2026-0724 di zbus 5 ignorato finché AccessKit non passa a zbus 6, da controllare a ogni aggiornamento delle dipendenze (ADR-0038 S8); prossimo passo F2.22f, poi F2.22e3 | proprietario |
| 2026-12-29 | 1.80 | F2.22f diviso in F2.22f1 (dinamiche, forcelle) e F2.22f2 (legature di portamento, grafia di una nota); scelte AB1–AB10 approvate come raccomandate (precisioni dell'ADR-0066); F2.22f1 fatto (PR #190, dettagli confermati, prova a mano ok); prossimo passo F2.22f2, poi F2.22e3 | proprietario |
| 2026-12-29 | 1.81 | F2.22f2 fatto (dettagli confermati, prova a mano ok); prossimo passo F2.22e3 | proprietario |
| 2026-12-29 | 1.82 | F2.22e3 diviso in F2.22e3a (modello, file versione 8, nomi disegnati) e F2.22e3b (abbreviazioni nelle 6 lingue, finestra dei nomi, guide); scelte AC1–AC10 approvate come raccomandate (precisioni dell'ADR-0068); F2.22e3a fatto (dettagli confermati, prova a mano fatta); PR #191 per F2.22f2; prossimo passo F2.22e3b | proprietario |
| 2026-12-29 | 1.83 | F2.22e3b fatto (dettagli confermati, prova a mano ok); scelte AD1–AD5 (tabella delle abbreviazioni) e AE1–AE8 (finestra dei nomi) approvate come raccomandate (precisioni dell'ADR-0068); prossimo passo F2.22g | proprietario |
| 2026-12-30 | 1.84 | F2.22e3a: corrette le regressioni evitabili dei benchmark, accettate dal proprietario le 7 rimaste (PR #192); `zbus` 5.19.2 e `zvariant` 5.15.2 (ADR-0038 S9); in F2.23 la nota sulla ripetizione di battuta sulla partitura pesante; PR #193 per F2.22e3b; prossimo passo F2.22g | proprietario |
| 2026-12-31 | 1.85 | Benchmark della CI divisi in quattro parti parallele, senza rimisurare lo stesso codice (ADR-0069, scelte AF1–AF8 come raccomandate; PR #195, che contiene la #194); prossimo passo F2.22g | proprietario |
| 2026-12-31 | 1.86 | F2.22g fatto (prova a mano ok, dettagli confermati); scelte AG1–AG10 approvate come raccomandate (precisioni dell'ADR-0066, R70–R71 dell'ADR-0056; AG2 = A, AG7 = A, AG8 = A); PR #196; nuova decisione aperta D28; prossimo passo F2.22b | proprietario |
| 2026-12-31 | 1.87 | F2.22b diviso in F2.22b1 (battute inserite e tolte), F2.22b2 (metri e suddivisioni) e F2.22b3 (battute irregolari e numeri di battuta), una PR ciascuno; scelte AH1–AH14 approvate come raccomandate (precisioni dell'ADR-0066; AH5 = A, AH13 = A); F2.22b1 fatto (prova a mano ok dopo la correzione della pagina bianca, dettagli confermati; PR #197); prossimo passo F2.22b2 | proprietario |
| 2026-12-31 | 1.88 | F2.22b2 fatto (PR #198; prova a mano ok, dettagli confermati); nuovo F2.22b4 (tempo ordinario e tagliato, con cambio di formato del file), dopo F2.22b3; in F2.23 la misura di un cambio di metro dalla finestra; prossimo passo F2.22b3 | proprietario |
| 2026-12-31 | 1.89 | F2.22b3 fatto (PR #199; prova a mano ok, dettagli confermati), con tre richieste del proprietario: un levare allungato cresce dall'inizio, una sola indicazione metrica quando si inseriscono battute all'inizio, pause lunghe quanto il levare quando non ha note; nuovo F2.22b5 (rifiniture del levare), prima di F2.22b4; prossimo passo F2.22b5 | proprietario |
| 2027-01-01 | 1.90 | F2.22b5 fatto (PR #200; prova a mano ok, dettagli confermati): si toglie prima il silenzio iniziale comune alle parti, poi le pause in fondo; se un segno non trova posto non si sposta niente; i righi senza note ritrovano la pausa di battuta intera. `zbus` 5.19.3 per un avviso di sicurezza (PR #201, ADR-0038 S10); prossimo passo F2.22b4 | proprietario |
| 2027-01-01 | 1.91 | F2.22b4 fatto (PR #202; prova a mano ok, dettagli confermati): C e C tagliato, scelte AI1–AI8 come raccomandate, file di progetto versione 9; il C tagliato per 4/2 in "Oltre"; prossimo passo F2.23 | proprietario |
| 2027-01-01 | 1.92 | F2.23 diviso in F2.23a e F2.23b; F2.23a fatto (PR #203; AJ1–AJ8 come raccomandate, misura in finestra del proprietario): partitura normale entro tutti i budget; sulla pesante gli sforamenti restano così, e anche le note lunghe (D6); la spaziatura si riprende con la sua finestra; F2.23b corregge solo gli abbellimenti (D5); prossimo passo F2.23b | proprietario |
| 2027-01-01 | 1.93 | F2.23b fatto (PR #204; AK1–AK5 come raccomandate): gli abbellimenti trovano la nota da cui prendono il tempo con un indice, il suono non cambia; punto D5 chiuso, F2.23 completa; prossimo passo F2.24 (chiusura della fase) | proprietario |
| 2027-01-01 | 1.94 | F2.24 diviso in F2.24a (guide, PR #205, capitolo *Il tuo primo brano* provato dal proprietario) e F2.24b (tappa M2B); nuova fase **F2C** prima di F3, con sette passi (AL1, AM1); stime ricalcolate con i dati di F2B (circa 60 PR di passo in un mese contro 35–50 sessioni stimate): F3 55–90, F2C 8–12, medio termine 175–215; D24 spostata a F6; D28 chiusa (rifiutare il file, in F2C.05); prossimo passo F2C.01 dopo la prova di M2B | proprietario |
| 2027-01-02 | 1.95 | F2C.01 diviso in F2C.01a (modello), F2C.01b (finestra) e F2C.01c (appunti di sistema); AN1–AN14 come raccomandate; stima da 2 a 3 sessioni | proprietario |
| 2027-01-02 | 1.96 | F2C.01a ✅ (PR #207): ADR-0070 accettato con i sette dettagli; CP5 corretto secondo ADR-0026 R5 (una legatura di portamento che finiva su una nota divisa arriva all'ultima parte); le legature tra due righi di uno strumento si perdono se i righi si incollano su due strumenti diversi; prossimo passo F2C.01b | proprietario |
| 2027-01-02 | 1.97 | F2C.01b ✅ (PR #208): AO1–AO9 come raccomandate; precisazione di CP2 nell'ADR-0070 (fuori dall'inserimento note si incolla dall'inizio della selezione); corretto un difetto: con una finestra di dialogo aperta e un pulsante attivo, Ctrl+Z agiva sulla partitura; prossimo passo F2C.01c | proprietario |
| 2027-01-02 | 1.98 | F2C.01c ✅ (PR #209): AP1–AP10 come raccomandate, precisazioni di CP11 nell'ADR-0070; AP2 sostituisce AO2 (Incolla attivo ogni volta che c'è un rigo); prova a mano degli appunti di sistema fatta dal proprietario su Linux, tutto bene; su Windows con le prove di M2B; prossimo passo F2C.02 | proprietario |
