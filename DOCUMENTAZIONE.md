# Orchestra — documentazione per sviluppatori

Questa è la documentazione per sviluppatori di Orchestra, in italiano. Il suo gemello inglese è
`DOCUMENTATION.md`: i due file dicono le stesse cose con **la stessa struttura** (stessi titoli
agli stessi livelli, stessi blocchi di codice, identici byte per byte); cambia solo la lingua del
testo. Un hook di Claude Code e `cargo xtask check` lo verificano entrambi, così i due documenti
non possono divergere.

Il *perché* di ogni decisione importante sta negli ADR (`docs/adr/`); la mappa dei crate sta in
`docs/ARCHITECTURE.md`; lo stato dei lavori in `ROADMAP.md`. Questo documento spiega *cosa c'è in
ogni file e come funziona*, in modo colloquiale e con frammenti di codice veri. Cresce insieme al
codice: chi modifica un file sorgente aggiorna la sezione corrispondente qui, in entrambe le
lingue, nello stesso passaggio.

## Dove si trovano le cose

Dopo la Fase 0 il repository è fatto così:

```text
orchestra/
├── Cargo.toml              workspace manifest: members, shared metadata, lints, dependencies
├── Cargo.lock              exact dependency versions (committed: we build an application)
├── rustfmt.toml            formatter settings (edition repeated for single-file rustfmt)
├── clippy.toml             clippy settings (test exemptions, domain words for doc lints)
├── deny.toml               cargo-deny policy: licenses, sources, duplicates, advisories
├── .cargo/config.toml      the `cargo xtask` alias
├── .gitattributes          LF line endings everywhere, binary assets untouched
├── .gitignore              build output, generated PDFs, editor files, secrets
├── .github/workflows/      CI: cargo xtask check on 3 OS, guides as artifacts
├── .githooks/commit-msg    enforces the `User-visible: yes|no` trailer
├── .claude/settings.json   Claude Code: sandbox network, rustfmt and documentation hooks
├── scripts/                helper scripts used by the hooks
├── crates/                 the program, one crate per responsibility
├── xtask/                  project automation (`cargo xtask …`)
├── assets/fonts/           bundled OFL fonts (text, code, SMuFL music font)
├── assets/logo/            the only Orchestra logo (outlined SVG, single colour)
├── docs/                   ADRs, architecture, i18n process, user guide sources
├── spikes/                 Phase 0 evaluation prototypes (separate workspace, never shipped)
├── CLAUDE.md               permanent rules for every development session
├── ROADMAP.md              status, next steps, open decisions
├── DOCUMENTAZIONE.md       this document, in Italian
└── DOCUMENTATION.md        this document, in English
```

(Le descrizioni nell'albero restano in inglese perché i blocchi di codice devono essere identici
nei due documenti.)

## Il workspace Cargo

### Il manifest principale

`Cargo.toml` dichiara il workspace. Alcune scelte meritano una spiegazione.

**Cartelle e nomi dei pacchetti.** Ogni crate vive in `crates/<responsabilità>/` (lo strumento di
automazione in `xtask/`, come vuole la convenzione cargo-xtask). I nomi dei pacchetti hanno il
prefisso `orchestra-`: `crates/io` è il pacchetto `orchestra-io`, che in Rust si importa come
`orchestra_io`. Nomi nudi come `io` o `ui` confonderebbero accanto a `std::io` e andrebbero in
conflitto con crates.io se un giorno pubblicassimo qualcosa.

**Metadati condivisi.** Versione, edition, versione minima di Rust, licenza e repository sono
scritti una volta sola in `[workspace.package]` e ogni crate li eredita:

```toml
[workspace.package]
version = "0.0.0"
edition = "2024"
rust-version = "1.99"
license = "GPL-3.0-or-later"
repository = "https://github.com/HumusAudio/orchestra"
publish = false
```

L'edition 2024 è la più recente tra quelle stabili (rustc 1.99.1 rifiuta `2027`, verificato il
28/10/2026). `rust-version` è la toolchain con cui sviluppiamo: la si alza di proposito, insieme a
quella della CI, invece di lasciarla scivolare. `publish = false` impedisce un `cargo publish` per
errore.

**Dipendenze interne.** Ogni crate è elencato in `[workspace.dependencies]` con il suo percorso, e
i membri lo richiamano con `orchestra-core-time.workspace = true`. Spostare un crate significa
quindi cambiare una riga sola. Nella stessa tabella stanno le dipendenze esterne, ognuna con un
commento che dice chi l'ha verificata e dove è giustificata.

**Resolver 3.** È già il predefinito per l'edition 2024, ma lo scriviamo esplicitamente: rende la
risoluzione delle dipendenze consapevole di `rust-version`, preferendo versioni che compilano con
la nostra toolchain minima.

**Profilo release (ADR-0035).** Le build ottimizzate (`cargo build --release`, e i benchmark, il
cui profilo `bench` eredita da `release`) usano **una sola unità di generazione del codice
(codegen unit) per crate** invece delle 16 predefinite di Cargo:

```toml
[profile.release]
codegen-units = 1
```

Perché: con 16 unità LLVM ottimizza ogni crate in 16 pezzi separati, e una funzione non generica
viene incorporata (inlining) in un altro pezzo solo se è marcata `#[inline]`. Quale funzione
finisce in quale pezzo dipende da come sono divisi i file sorgente, quindi un semplice refactoring
può cambiare il codice generato: dividere `document.rs` in una cartella ha reso `to_parts` più
lento del 6% senza toccare il codice. Con una sola unità l'ottimizzatore vede tutto il crate e la
disposizione dei file smette di contare. Le misure dell'ADR-0035 (tutti i 97 benchmark): in media
il 2,6% di istruzioni in meno, nessun benchmark peggiore di più del 2,0%, un binario più piccolo
del 30%, build dei benchmark non più lente. Il prezzo è che un singolo binario release richiede
circa il doppio del tempo per essere compilato. Sono state misurate anche la LTO thin e la LTO fat,
e scartate: la thin triplica i tempi di build per un guadagno simile, la fat rende tre benchmark
più lenti di oltre la soglia del 5%. Le build di tutti i giorni (`dev`, `test`, `cargo xtask
check`) non cambiano.

### I lint: le regole che fa rispettare il compilatore

Le tabelle `[workspace.lints]` trasformano le regole di stile di `CLAUDE.md` in errori del
compilatore, così non dipendono dalla memoria di nessuno:

```toml
[workspace.lints.rust]
missing_docs = "deny"
unsafe_op_in_unsafe_fn = "deny"

[workspace.lints.clippy]
missing_docs_in_private_items = "deny"
undocumented_unsafe_blocks = "deny"
unwrap_used = "deny"
expect_used = "deny"
panic = "deny"
```

- `missing_docs` (di rustc) copre l'API pubblica; `missing_docs_in_private_items` (di clippy) copre
  tutto il resto: ogni funzione, struct, campo e costante, anche privati, vuole un doc comment.
- `undocumented_unsafe_blocks` richiede un commento `// SAFETY:` su ogni blocco `unsafe`.
- `unwrap_used`, `expect_used` e `panic` vietano le scorciatoie che fanno andare in panico il
  codice di libreria: gli errori sono tipizzati e restituiti. `clippy.toml` toglie questi tre
  divieti dentro le funzioni `#[test]`, dove un'asserzione fallita *è* il modo giusto di
  segnalare un errore.
- `dbg_macro`, `todo` e `unimplemented` sono avvisi in locale, ma `cargo xtask check` esegue
  clippy con `-D warnings`, quindi nella CI diventano anch'essi errori.

Il gruppo **pedantic** è attivo, con tre lint disattivati (`module_name_repetitions`,
`must_use_candidate`, `similar_names`) e un commento in `Cargo.toml` che spiega ogni scelta; il
proprietario ha approvato questa selezione il 2026-10-30 (passo F0.16 della SCALETTA, decisione
D01). I lint sulle conversioni numeriche (cast) restano attivi di proposito: il codice audio e del
tempo converte di continuo tra numero di campioni, fotogrammi e numeri decimali, e ogni
conversione con perdita deve essere visibile.

Oltre a pedantic, alcuni lint sono scelti uno per uno dal gruppo `restriction` di clippy (mai
attivato per intero: i suoi lint si contraddicono a vicenda per costruzione) e da rustc:

```toml
string_slice = "deny"                     # slicing a str off a char boundary panics
get_unwrap = "deny"                       # v.get(i).unwrap() is an unwrap in disguise
unreachable = "deny"                      # unreachable!() is a panic with another name
allow_attributes_without_reason = "warn"  # every silenced lint says why
allow_attributes = "deny"                 # silence with #[expect], never #[allow] (ADR-0055)
print_stdout = "warn"                     # libraries never print
print_stderr = "warn"
exit = "warn"                             # libraries never end the process
mem_forget = "warn"                       # nor leak on purpose
```

- I primi tre completano la regola "niente panic nel codice di libreria", quindi sono `deny` come
  lei.
- `allow_attributes_without_reason` vuol dire che un lint disattivato deve portare con sé la sua
  spiegazione: `#[expect(clippy::panic, reason = "...")]`. È la nostra regola "commenta ogni
  scelta", verificata dal compilatore.
- `allow_attributes` (ADR-0055, 2026-12-01) vieta `#[allow]`: un lint si disattiva con
  `#[expect]`, che fa fallire la compilazione quando il lint non scatta più, così una
  disattivazione diventata inutile si toglie nel commit che l'ha resa inutile. La quinta
  revisione del codice ha trovato 128 dei 352 `allow` di allora che non disattivavano nulla. Il
  codice compilato in modo diverso per piattaforma o per i test scrive
  `#[cfg_attr(<dove il lint scatta>, expect(...))]`; solo i moduli condivisi `tests/common`
  tengono `#![allow(dead_code)]`, perché ogni file di test che li include usa solo alcuni aiuti
  (clippy non segnala gli attributi interni).
- Le librerie non stampano: l'output spetta a chi le chiama. Il crate `app` disattiva i due lint
  di stampa nella sua radice (con il motivo), perché l'eseguibile è il posto giusto per scrivere
  sul terminale. Servirà anche per i bridge dei plugin, il cui stdout deve restare pulito
  (ADR-0011).
- Dal lato di rustc: `unreachable_pub` (un elemento `pub` che nessuno fuori dal crate può
  raggiungere sembra API pubblica ma non lo è: si usa `pub(crate)`), `unused_qualifications` e
  `missing_debug_implementations` (ogni tipo pubblico implementa `Debug`, per i messaggi di
  errore e i test falliti).

Due lint più severi sono attributi in cima alla radice dei crate, perché un crate che dichiara
`[lints] workspace = true` non può aggiungere una tabella sua:

```rust
// crates/core-time/src/lib.rs
#![deny(clippy::indexing_slicing, clippy::arithmetic_side_effects)]
// every other library crate (core-model since F0.16, the rest since the sixth codebase review)
#![deny(clippy::indexing_slicing)]
```

`indexing_slicing` vieta `v[i]` (va in panic se `i` è fuori dai limiti: si usa `get` o si
itera); `arithmetic_side_effects` vieta `+ - *` semplici sugli interi in `core-time`, così ogni
operazione sul tipo razionale passa dall'aritmetica controllata e dalla politica di overflow di
ADR-0005, progettata nel passo F1.01. `clippy.toml` esenta i test da `indexing_slicing` e dai lint
di stampa.

`indexing_slicing` copriva solo `core-time` e `core-model` fino alla sesta revisione del codice
(P1.3, decisione del proprietario): attivato ovunque, ha trovato 24 indici che potevano andare in
panic nel codice di libreria (12 nello scrittore MIDI, 9 nella tabella di taratura della
riproduzione, 2 nello scrittore dei byte MIDI, 1 nel renderer). Ora usano `get` e gli iteratori;
l'unico indice rimasto è nell'inizializzazione di una costante, che valuta il compilatore (lì un
indice fuori dai limiti è un errore di compilazione, non un panic), con un `expect` che lo dice.

Scartati, con i motivi in `Cargo.toml`: il gruppo `nursery` (lint ancora in sviluppo, che
romperebbero la CI a ogni aggiornamento del compilatore) e `as_conversions` (i lint pedantic sulle
conversioni segnalano già quelle pericolose).

`unsafe_code` non è nella tabella del workspace. La radice di ogni crate comincia con
`#![forbid(unsafe_code)]`, tranne `audio-engine`, `plugin-host` e `io`, i tre crate che parleranno
con API in C. Un `forbid` a livello di workspace non si potrebbe allentare solo per quei tre, e
l'attributo rende l'eccezione visibile proprio in cima al crate. Quei tre cominciano invece con
`#![deny(unsafe_code)]`: anche lì `unsafe` resta un errore finché l'elemento che ne ha bisogno non
dice `#[expect(unsafe_code, reason = "...")]` accanto al suo commento `// SAFETY:`, così non può
entrare senza che nessuno se ne accorga e una ricerca di quell'`allow` elenca tutti i punti che lo
usano.

`xtask` non eredita questa tabella: è uno strumento per sviluppatori che stampa messaggi ed esce
con codici di errore, quindi dichiara la sua (documentazione obbligatoria, pedantic attivo,
`unreachable_pub` e `unused_qualifications` attivi, `unsafe` vietato).

### Formattatore, clippy e l'alias di cargo

`rustfmt.toml` ripete l'edition. Sembra ridondante, ma l'hook PostToolUse esegue `rustfmt` su
singoli file, fuori da cargo, e senza quella riga rustfmt presumerebbe l'edition 2015.

`clippy.toml` contiene le esenzioni per i test descritte sopra e l'elenco delle parole del nostro
dominio che il lint `doc_markdown` non deve chiedere di mettere tra apici inversi (SMuFL, MusicXML,
PipeWire, CoreAudio…).

`.cargo/config.toml` definisce l'alias che fa funzionare `cargo xtask` senza installare nulla:

```toml
[alias]
xtask = "run --quiet --package xtask --"
```

**La toolchain, fissata (sesta revisione del codice, P3.2).** `rust-toolchain.toml` nella radice
dice a rustup di usare esattamente Rust 1.99.1 (con clippy e rustfmt) per ogni comando `cargo`
nel repository, lo stesso compilatore della CI. Fino ad allora la versione era scritta nella CI
(`RUST_TOOLCHAIN`) e in `rust-version`, e coincideva sulla macchina di uno sviluppatore solo per
caso. Le tre si aggiornano insieme. Su una macchina che ha solo `stable`, rustup chiede di
installare una volta la versione fissata: `rustup toolchain install 1.99.1 --profile minimal -c
clippy,rustfmt`.

### cargo-deny: licenze, fonti, duplicati, vulnerabilità

`deny.toml` (schema di cargo-deny 0.20) è la politica sulle dipendenze dell'ADR-0002:

- **licenze**: solo licenze compatibili con la distribuzione di Orchestra sotto
  GPL-3.0-or-later (MIT, Apache-2.0, BSD, ISC, Zlib, MPL-2.0, LGPL, GPL-3.0, GPL-2.0-*or-later*,
  Unicode-3.0…). La GPL-2.0-*only* non è compatibile e quindi manca;
- **divieti**: due versioni dello stesso crate sono un errore (`multiple-versions = "deny"`),
  perché costano tempo di compilazione e dimensione del binario; le versioni "jolly" (`*`) sono
  vietate;
- **fonti**: solo crates.io;
- **avvisi di sicurezza**: vulnerabilità note e crate non più mantenuti, dal database RustSec.

Il grafo viene controllato per tutti e sei i target che distribuiremo (Linux, Windows e macOS, su
x86_64 e aarch64), così una dipendenza solo-Windows con una licenza sbagliata viene scoperta anche
su Linux. Il database RustSec sta in `target/advisory-dbs` invece che in `~/.cargo`, che nel
sandbox di Claude Code è in sola lettura.

**Le eccezioni**, ognuna con il suo motivo e l'evento che la toglie (il campo `reason`):

- `[bans] skip`: `syn` 2, un doppione solo di compilazione accanto a `syn` 3. Viene da due macro
  procedurali di `zbus` 5 (`enumflags2_derive`, `tracing-attributes`), come prevedeva ADR-0036 B7.
  Uscita: quelle macro che passano a syn 3, oppure zbus 6.
- `[bans] skip`: `miniz_oxide` 0.8, accanto alla 0.9. `png` 0.18 (portato dalla feature
  `png-format` di `tiny-skia` per gli screenshot, ADR-0041) usa la 0.8 direttamente e la 0.9
  attraverso `flate2`, come prevedeva ADR-0036 B7. Uscita: un `png` nuovo.
- `[advisories] ignore`: RUSTSEC-2026-0370, -0371 e -0372, gli avvisi "non più mantenuto" di
  `zvariant`, `zbus_names` e `zvariant_derive`. zbus 6 li ha incorporati in `zbus` stesso. Non
  sono vulnerabilità, e un ID ignorato vale solo per sé, quindi un nuovo avviso di sicurezza sugli
  stessi crate fa ancora fallire il controllo. Restiamo su zbus 5.19 perché ci resta AccessKit
  (ADR-0038 S7). Uscita: AccessKit che passa a zbus 6, e noi con lui nello stesso passo.
- `[advisories] ignore`: RUSTSEC-2026-0724, una vera vulnerabilità di `zbus` prima della 6.9.0,
  accettata dal proprietario (ADR-0038 S8): un programma sullo stesso computer può tagliare fuori
  Orchestra da D-Bus; nessun file e nessun dato è esposto. Nessuno zbus 5 ha la correzione. Stessa
  uscita, con zbus 6.9.0 o successivo.
- Quando la correzione c'è nelle versioni che possiamo usare, si aggiorna invece di ignorare:
  RUSTSEC-2026-0740 e -0741 (un messaggio che chiude la connessione a D-Bus, esaurisce la memoria o
  provoca un panic) sono risolti con `zbus` 5.19.2 e `zvariant` 5.15.2 (ADR-0038 S9), e
  RUSTSEC-2026-0752 (un blocco che impedisce a un servizio D-Bus di rispondere) con `zbus` 5.19.3 (S10). `zbus` è fissato
  alla versione esatta in `Cargo.toml`, quindi un aggiornamento così è sempre una modifica voluta.

### Fine riga e file ignorati

`.gitattributes` salva ogni file di testo con LF e lo estrae con LF su ogni sistema, Windows
compreso. Gli script di shell devono essere LF o bash li rifiuta, e l'impronta della parità dei
documenti deve essere identica ovunque. Font, immagini, PDF e file audio sono marcati come
binari.

`.gitignore` esclude `target/`, `dist/` (i PDF generati non si committano mai), le cartelle degli
editor e i file `.env`.

### Commenti: i riferimenti alle decisioni

I commenti spiegano il codice **com'è adesso**: perché è scritto così, mai com'era prima (quella
storia appartiene a git e alle pull request). Quando un commento rimanda a una decisione, nomina il
documento che la contiene. Gli ADR etichettano le loro decisioni con sigle brevi (`V2`, `T1`, `P3`),
e la stessa sigla vuol dire cose diverse in ADR diversi (`T1` è un'opzione dell'ADR-0024 e una
decisione dell'ADR-0028; `U1`–`U9` esistono sia nell'ADR-0026 sia nell'ADR-0028), quindi una sigla
si scrive con il suo ADR: `(ADR-0026 V2)`. Dentro una parentesi che nomina già l'ADR (`(ADR-0028
§10, T1)`) o sotto un titolo che lo nomina (gli elenchi di decisioni in cima a `command.rs`,
`mark_command.rs` e `meter_command.rs`) la sigla resta nuda. Le decisioni del piano di lavoro si
scrivono `SCALETTA D04`.

### L'API pubblica dei crate di libreria (ADR-0034)

I crate di libreria (`core-time`, `core-model`, `playback`, `io`) tengono i loro **moduli
privati**: la loro API è ciò che la radice del crate riesporta con `pub use`, un solo percorso per
elemento (`orchestra_core_model::Pitch`, mai `orchestra_core_model::pitch::Pitch`). Così i file
si possono dividere o spostare senza rompere nessun chiamante, e un elemento `pub` solo per un
modulo fratello viene segnalato da `unreachable_pub`. Un modulo resta pubblico solo come spazio
dei nomi con un nome che serve, con il motivo accanto al suo `pub mod`:
`orchestra_core_time::invariant` (`convert_or` senza di esso non dice niente) e `orchestra_io::midi`
(`midi::save` accanto al `save` del file di progetto).

Gli enum di errori e di avvisi sono **esaustivi** (niente `#[non_exhaustive]`): l'interfaccia
assocerà ogni variante a una chiave Fluent, e una variante nuova deve rompere quel `match` finché
non ha la sua chiave in sei lingue. `#[non_exhaustive]` resta solo dove chi usa il tipo deve avere
un caso generico, con il motivo accanto: `ChangeSet` (ADR-0026), e gli enum dei comandi che i
chiamanti costruiscono invece di confrontare (`Command`, `EventChange`, `MarkSpec`, `MeterMode`).

Le funzioni lunghe sono divise nei loro passi naturali, ciascuno con un nome e un commento di
documentazione: `Document::place_object` smista a un `place_<tipo>` per ogni tipo di oggetto,
`change_event` a `move_event`, `change_value`, `add_note` e `remove_note`, `enter_event` usa
`entry_kind` e `barline_parts`, lo srotolamento cammina con `Walk` (`skipped_volta`, `play`,
`next_after`, le regole dell'ADR-0025 §5 nell'ordine). Un `#[expect(clippy::too_many_lines)]` resta
solo dove la lunghezza è un elenco piatto che dividere sparpaglierebbe: un `Display` con una riga
per errore, le mappature campo per campo dello schema del file, i costruttori di
`mark_command::object_of`, e le tabelle dei test.

Il controllo dei benchmark ha verificato la divisione. All'inizio ha misurato `add_dynamic` più
lento dell'11%: da quando `place_dynamic` è un metodo a sé, LLVM non inlineava più la ricerca della
battuta nel suo controllo dei duplicati, che scandiva tutte le dinamiche dello strumento. Ora il
controllo cerca il punto con una ricerca binaria nella lista ordinata e confronta solo le dinamiche
lì, O(log n + d) invece di O(n) ricerche, e `add_dynamic` è più veloce del 12,6% rispetto a prima
della divisione. `BarList::key` e `index_of` sono `#[inline]`, perché `structure.rs` è un'unità di
compilazione a sé (tra unità diverse LLVM inlinea una funzione non generica solo se è marcata).

### Risultati che non si devono buttare (`#[must_use]`)

Il lint pedantic `must_use_candidate` è spento (chiederebbe `#[must_use]` su ogni metodo di
lettura), quindi `#[must_use]` si scrive a mano dove ignorare un risultato è un bug. La settima
revisione del codice (R1.2, approvata dal proprietario) ha trovato 48 metodi che cambiano lo stato
e restituiscono qualcosa su cui agire senza averlo, e ha marcato i 28 in cui buttare il risultato è
un bug, ciascuno con il suo motivo:

- le azioni del flusso del progetto (`new_project`, `open`, `close`, `recover`, `finished`, `save`,
  `save_as`, `save_answer`, `chosen`, `replace_answer`) restituiscono il `ProjectEffect` da
  eseguire: un chiamante che lo dimenticasse semplicemente non salverebbe;
- le risposte del thread di lavoro (`take_ran_here`, `try_take`, `wait`) e le richieste che si
  prendono una volta sola (`take_window_request`, `take_file_request`, `take_put_away`,
  `take_recovered`): buttate, si perdono;
- le risposte "è cambiato, registralo di nuovo" dei widget (`set_title`, i metodi dei titoli e
  delle voci dei menu, `set_choice` e `set_system` del tema) e il tipo `Refresh` stesso;
- l'annulla e il ripeti locali del campo di testo (la selezione da ripristinare) e
  `IdRefs::remove` (una voce vuota deve lasciare l'indice).

I metodi di accesso come `project_mut` o `slot_mut` non sono marcati. Accendere gli attributi ha
trovato un solo punto che ignorava un risultato, la prima risposta del tema all'avvio, dove è
giusto (il primo fotogramma disegna tutto): ora lo dice con `let _ =` e un commento.

### Pulizia della quarta revisione del codice

La quarta revisione del codice (2026-12-01, approvata dal proprietario) ha tolto ciò che era
diventato obsoleto. Per l'utente non cambia nulla.

- **Dipendenze interne dichiarate solo quando servono (C6).** `orchestra-ui` dichiarava
  `core-time`, `core-model`, `playback`, `notation-layout` e `video` senza usarne nessuno; `app`
  dichiarava `notation-layout`, `audio-engine`, `plugin-host` e `video`; i crate vuoti
  (`audio-engine`, `notation-layout`, `plugin-host`, `video`) dichiaravano i crate che useranno.
  Una dipendenza non usata fa comunque ricompilare il crate a ogni modifica della dipendenza: ogni
  modifica di `core-model` ricompilava le 35 000 righe di `orchestra-ui`. Le sezioni
  `[dependencies]` ora elencano solo ciò che il codice usa, ciascuna con una nota che lo dice, e la
  tabella di `docs/ARCHITECTURE.md` dice da che cosa ogni crate **può** dipendere; un crate
  acquista la dipendenza successiva nel passo che la usa per primo.
- **Commenti che parlavano al futuro di passi conclusi (C1).** Una decina di commenti diceva ancora
  "fino a F2.13", "arriva con F2.11d2b", "non c'è ancora: arriva con F2.12", "la forma arriva in
  F1.10" e simili; ora descrivono il codice com'è (si segue la lingua del sistema, le lettere
  scelgono le voci dei menu, About è nel menu dell'applicazione di macOS, il documento contiene la
  forma).
- **Una promessa non mantenuta (C2).** La documentazione del divisore diceva che la sua quota
  sarebbe stata salvata con le impostazioni in F2.12; non lo è. Il commento ora lo dice, e la
  disposizione della finestra (quali pannelli, le loro dimensioni) è una questione aperta per le
  viste vere di F2.21 nella ROADMAP.
- **Codice morto (C3).** `Damage::add_damage` di `orchestra-ui` non aveva chiamanti ed è rimosso.
- **Testi non usati (C4).** Le chiavi `menu-view-score`, `menu-view-tracks` e `menu-view-mixer`,
  nei cataloghi dalla Fase 0 per viste che non esistono ancora, sono rimosse dalle sei lingue. I
  loro termini restano in `crates/i18n/glossary.toml`, la cui ricerca servirà alle viste quando
  arriveranno.

## I crate

Nella Fase 0 ogni crate conteneva solo la sua documentazione di crate (scopo, responsabilità,
cosa *non* deve fare, dipendenze ammesse), tranne `orchestra-i18n`, che funziona già. La Fase 1 li
riempie dal basso: per ora esistono `orchestra-test-support`, `orchestra-test-scores` e, in `orchestra-core-time`, il
tipo razionale, i tipi posizione e durata, la mappa delle misure e le unità del tempo reale. Le
regole sulle
dipendenze sono riassunte in `docs/ARCHITECTURE.md`; qui c'è a cosa serve ciascun crate.

### orchestra-invariant

Il crate più in basso del workspace, senza dipendenze (sesta revisione del codice, P1.2, scelta
(a) del proprietario). Contiene le tre regole per ciò che **non può fallire finché il programma è
corretto**: il codice di libreria non va mai in panic (CLAUDE.md §4), quindi anche il caso
impossibile riceve una risposta, ma mai in silenzio.

- `convert_or(valore, ripiego)`: una conversione `TryFrom`; se fallisce, il ripiego nelle build
  di release e un `debug_assert!` fallito nelle build di debug (e quindi in ogni esecuzione dei
  test), alla riga del chiamante (`#[track_caller]`).
- `some_or(opzione, ripiego)`: lo stesso per un `Option` che è sempre `Some`.
- `ok_or_bug(risultato)`: lo stesso per un `Result` i cui soli errori sono nostri bug, e dà un
  `Option`: `None` nelle build di release, un `debug_assert!` fallito in quelle di debug.

Stavano in `orchestra-core-time` (`core-time::invariant`, seconda revisione del codice) e
servivano solo ai crate che dipendono da lui; l'interfaccia, il crate del testo e l'applicazione
avevano gli stessi ripieghi "impossibili" scritti con un semplice `unwrap_or`. Spostate qui, ogni
crate può usarle: gli scostamenti in pixel del renderer, il passo della cache dei glifi, gli
scostamenti in byte dell'impaginazione del testo, le miscele dei colori e le lunghezze dei
caratteri del campo ora fermano le build di debug alla riga rotta invece di disegnare o misurare
qualcosa di plausibile e sbagliato. Dove un ripiego è un esito legittimo (un valore che satura
apposta, un suggerimento di capacità), resta il semplice `unwrap_or`, con un commento.

**La forma a metodo, `SomeOr` (settima revisione del codice, R1.3).** Il divieto degli indici che
vanno in panic ha trasformato molti `v[a..b]` in `v.get(a..b).unwrap_or(&[])`; dove l'intervallo è
un nostro invariante, uno rotto diventava una sequenza vuota senza dire nulla. Il trait `SomeOr` dà
`some_or` e `some_or_default` come metodi di `Option`, così cambia la fine di una catena e nient'altro:

```rust
let stops = self.carets.get(line.carets.clone()).some_or_default();
```

Ora lo usano 29 di queste sequenze: gli intervalli di righe e di posizioni del cursore
dell'impaginazione del testo, i tratti di glifi dell'andare a capo, il taglio dell'ellissi, gli
intervalli di elementi e di glifi della lista di disegno, la riga inchiostrata della cache dei
glifi, la lista dei danni, i tratti dell'accessibilità, la selezione e l'archivio dell'annulla del
campo di testo, i gruppi di volte della forma, i gruppi del metro, le battute di una riscrittura e
un intervallo di battute suonate. Circa 25 altre restano semplici: i loro limiti vengono da
`partition_point` o da un controllo fatto subito prima (non possono fallire nemmeno con un bug),
oppure l'assenza è legittima (una chiave che non c'è in una mappa, un valore di modello mancante).

### orchestra-core-time

Il tempo musicale esatto: posizioni e durate come frazioni di semibreve, l'unica mappa dei tempi,
le conversioni in secondi, campioni e fotogrammi video (ADR-0005). Le funzioni di conversione
verranno chiamate dal thread audio, quindi non devono allocare memoria. Nessuna dipendenza
all'interno del workspace (in `[dev-dependencies]` solo `orchestra-test-support` e `proptest`, per
i test). Per ora contiene il tipo razionale (passo F1.03), i tipi posizione e durata (F1.04) e la
mappa delle misure con le suddivisioni dei movimenti (F1.04b), le unità del tempo reale (F1.05:
tempo, secondi, campioni, fotogrammi) e la mappa dei tempi con i cambi graduali e gli indici esatti
di campione e di fotogramma (F1.05b).

#### Invarianti e costanti razionali

Due piccoli strumenti, usati da tutti i crate, per i valori che **non possono essere sbagliati**
finché il programma è corretto. Il codice di libreria non va mai in panic (CLAUDE.md §4), quindi
anche il caso "impossibile" ha bisogno di una risposta; il pericolo è darla *in silenzio*. Un
`u32::try_from(index).unwrap_or(0)` trasforma un invariante rotto in un valore plausibile ma
sbagliato (un'ottava 0, un tick 0) che prosegue senza che nessuno se ne accorga.

- `convert_or(valore, ripiego)` (nel suo crate, `orchestra-invariant`, dalla sesta revisione del
  codice; vedi la sezione di quel crate) converte con `TryFrom`; se
  fallisce restituisce il ripiego nelle build di release e fa fallire un `debug_assert!` nelle
  build di debug, così ogni esecuzione dei test si ferma sulla conversione rotta, con la riga del
  chiamante (`#[track_caller]`). `some_or(opzione, ripiego)` fa lo stesso per un
  `Option`. Dove un fallimento è un input legittimo (un suggerimento di capacità, un valore che
  satura apposta, una ricerca che fallisce da sola con `None`) resta il semplice `unwrap_or`, con
  un commento che spiega perché.
- `rational!(n, d)` e `rational!(n)` (definite in `src/lib.rs`, esportate) scrivono una costante
  razionale. L'espansione è un blocco `const` in linea, valutato sempre dal compilatore: un
  letterale non valido come `rational!(1, 0)` è un **errore di compilazione** (lo verifica un
  doctest `compile_fail`), mai un panic a run time, e mai un `Rational::ZERO` silenzioso.

```rust
// An index that always fits a `u32` while the program is correct: release builds fall back to
// `u32::MAX`, debug builds (and every test) stop right here if it ever does not.
let from = orchestra_invariant::convert_or(p, u32::MAX);

// A constant checked by the compiler: `rational!(1, 0)` would not compile.
const GRID: Rational = orchestra_core_time::rational!(1, 32);
```

#### Il tipo razionale

`Rational` (in `src/rational.rs`, riesportato alla radice del crate insieme a `RationalError`) è
il numero che ogni altro crate userà per dire "quando" e "quanto dura": una frazione di due `i64`,
misurata in semibrevi. Una semiminima è `1/4`, una croma di terzina `1/12`, la battuta 3 di un
brano in 4/4 comincia a `2/1`. È stato progettato in ADR-0015; ecco come funziona in pratica.

```rust
use orchestra_core_time::{Rational, RationalError};

let triplet_eighth = Rational::new(1, 12)?;
let three = triplet_eighth.checked_add(triplet_eighth)?.checked_add(triplet_eighth)?;
assert_eq!(three, Rational::new(1, 4)?); // exactly a quarter note
assert_eq!(Rational::new(6, -8)?.numerator(), -3); // always reduced: -3/4
assert_eq!(Rational::new(1, 0), Err(RationalError::DivisionByZero));
```

**Sempre ridotto ai minimi termini.** I due campi sono privati, e ogni costruttore e ogni
operazione lascia il valore con tre proprietà (gli *invarianti*): il denominatore è almeno 1 (il
segno sta nel numeratore), numeratore e denominatore non hanno fattori comuni (quindi zero è
sempre `0/1`), e il numeratore non è mai `i64::MIN`. Siccome ogni valore si può scrivere in un
solo modo, uguaglianza e hash sono semplicemente "stessi campi", e la terza regola fa sì che `-x`
e `abs` non possano mai andare in overflow: `Neg` è l'unico operatore che il tipo implementa.

**Perché niente `+`, `-`, `*`, `/`.** Un operatore deve restituire un valore, quindi in caso di
overflow potrebbe solo far crashare il programma, "girare" (wrap) o saturare, e una posizione
girata o saturata è una nota sbagliata nel posto sbagliato, senza che nessuno se ne accorga. Per
questo le operazioni che possono fallire sono metodi (`checked_add`, `checked_sub`,
`checked_mul`, `checked_div`, `checked_recip`) che restituiscono
`Result<Rational, RationalError>`, con due errori: `Overflow` e `DivisionByZero`. I testi degli
errori (`Display`) sono in inglese, per gli sviluppatori; l'interfaccia tradurrà ogni variante
con una chiave Fluent, come ogni testo visibile all'utente.

**Esatto anche con numeri enormi.** Ogni operazione allarga i valori a `i128`, calcola lì, riduce,
e solo alla fine controlla che il risultato rientri in `i64`. Quindi fallisce solo quando il
risultato *ridotto* non ci sta: `(i64::MAX/3) · (3/i64::MAX)` dà `1`, anche se il prodotto
semplice dei numeratori sarebbe enorme. È proprio ciò che un crate esistente come `num-rational`
non fa (fallisce appena un passaggio intermedio va in overflow). La somma, per esempio:

```rust
pub const fn checked_add(self, rhs: Self) -> Result<Self, RationalError> {
    // Fast path: equal denominators (very common: notes in the same tuplet, integer bars).
    if self.den == rhs.den {
        let num = or_overflow!(wide(self.num).checked_add(wide(rhs.num)));
        return Self::from_wide(num, wide(self.den));
    }
    // ... otherwise (a·(d/g) + c·(b/g)) / ((b/g)·d) in i128, then reduce and narrow.
}
```

I prodotti di due `i64` stanno sotto 2¹²⁶ e la loro somma sotto 2¹²⁷, quindi in `i128` nulla può
andare in overflow; il codice usa comunque `checked_*`, così un errore in questo ragionamento
diventerebbe un errore e non un valore sbagliato. Lo stesso limite rende il confronto (`Ord`)
esatto e infallibile: `a/b < c/d` equivale a `a·d < c·b` calcolato in `i128`, con una scorciatoia
quando i denominatori sono uguali.

**Massimo comun divisore.** La riduzione usa l'algoritmo binario (di Stein), che usa solo
scorrimenti di bit e sottrazioni invece della lenta divisione intera dell'algoritmo di Euclide, e
una versione a 64 bit quando entrambi i numeri ci stanno (quasi sempre: i denominatori musicali
sono piccoli). La moltiplicazione semplifica *in croce* prima di moltiplicare (`a` con `d`, `c`
con `b`), quindi non ha bisogno di una riduzione finale. Costo: O(log n) per l'aritmetica, O(1)
per i confronti e **nessuna allocazione** in alcun punto. I benchmark a conteggio di istruzioni
sono il passo F1.03b.

**`const fn`.** Costruttori e aritmetica possono girare durante la compilazione, quindi un valore
fisso viene controllato quando si compila il programma:

```rust
const QUARTER: Rational = match Rational::new(1, 4) {
    Ok(r) => r,
    Err(_) => panic!("1/4 is a valid rational"),
};
```

Essere `const` costa un po' di prolissità: dentro una `const fn` non si possono ancora usare `?` e
`TryFrom`, quindi il crate ha due piccole macro che fanno il lavoro di `?`: `const_try!`, definita
una volta sola alla radice del crate (`lib.rs`, prima delle righe `mod`, così ogni modulo la vede:
prima era copiata in tre file), e `or_overflow!` in questo file; e alcune conversioni `as`, ognuna
con il suo motivo. Anche il GCD binario è scritto una volta sola, come macro `stein_gcd!` espansa
da `gcd_u64` e `gcd_u128` (una funzione generica non può chiamare i metodi degli interi in una
`const fn`). Le forme `Debug` di `Position`, `Duration` e `Seconds` stampano il razionale interno
con il suo `Display` (`Position(3/8)`). Gli altri metodi sono `abs`,
`signum`, `is_zero`, `is_positive`, `is_negative`, `is_integer`, `floor`/`ceil`/`trunc` (verso
`i64`, non possono fallire) e `to_f64`, un'approssimazione solo per la visualizzazione che non
deve mai rientrare nel modello. `Debug` stampa `Rational(3/8)`; la forma testuale canonica del file di
progetto è data da `Display` e `FromStr`, descritti più sotto.

Poiché `core-time` vieta `+ - *` semplici sugli interi (`clippy::arithmetic_side_effects`), ogni
operazione intera nel file è `checked_*` oppure `wrapping_*` con un commento che dimostra che non
può "girare". Una curiosità: clippy rifiuta anche `wrapping_div` (potrebbe andare in panico con un
divisore zero), così `trunc` è scritto come `floor` o `ceil` a seconda del segno.

#### Come è testato

Tre file di test in `crates/core-time/tests/`, ciascuno un eseguibile a sé:

- `rational_oracle.rs`: **test di proprietà** con proptest confrontati con un **oracolo**, un
  calcolo esatto indipendente scritto nel test stesso in `i128`. L'oracolo usa le formule dei
  libri di scuola (`a/b + c/d = (a·d + c·b)/(b·d)`) e il MCD di Euclide, mentre la libreria usa
  altri algoritmi (divisione preventiva per il MCD, semplificazione in croce, Stein): se uno dei
  due sbaglia, non sono d'accordo.

  ```rust
  /// Oracle sum: `(a·d + c·b) / (b·d)`.
  fn oracle_add(x: Rational, y: Rational) -> Result<(i64, i64), RationalError> {
      let ((a, b), (c, d)) = (wide(x), wide(y));
      expected(a * d + c * b, b * d)
  }
  ```

  Degli `i64` casuali uniformi non cadono quasi mai sui casi interessanti, quindi gli ingressi
  vengono da un insieme di generatori: valori vicini a `i64::MAX` e `i64::MIN`, potenze di due,
  prodotti di primi piccoli (come le terzine di terzine) e coppie *collegate* (uguali, opposte,
  reciproche, con lo stesso grande denominatore) in cui i valori intermedi sono enormi ma il
  risultato ci sta. Ogni proprietà prova 2048 casi. Per essere sicuri che i test colgano davvero
  gli errori, durante lo sviluppo sono stati introdotti di proposito due bug (un `<` al posto di
  `<=` nel controllo dell'intervallo, una regola del segno sbagliata): entrambi sono stati trovati
  subito, con un controesempio minimo.
- `rational_cases.rs`: i casi limite scritti a mano, verificabili su carta: `i64::MIN` come
  ingresso, risultati che ci stanno solo dopo la riduzione, gli overflow che devono essere
  segnalati (`-i64::MAX − 1` sarebbe esattamente `i64::MIN`), gli arrotondamenti dai due lati
  dello zero, la forma `Debug`, una semiminima puntata `const`.
- `rational_no_alloc.rs`: installa l'allocatore contatore di `orchestra-test-support` e verifica
  che nessuna operazione tocchi lo heap, sia quando riesce sia quando restituisce un errore.

Dentro `src/rational.rs` un piccolo modulo `#[cfg(test)]` controlla le funzioni private (Stein
contro Euclide, il controllo dell'intervallo).

I benchmark (`benches/rational.rs`, passo F1.03b) e i loro primi numeri sono descritti più sotto,
in "Benchmark e test di proprietà".

#### La forma testuale canonica

Il file di progetto scrive ogni razionale come testo (ADR-0029 S6), e quel testo si decide qui:
`Display` scrive `3/16`, `-1/8`, e gli interi senza denominatore (`0`, `2`, `-5`). Poiché il tipo
è sempre ridotto con il segno sul numeratore, **un valore ha un solo testo**, quindi un file
salvato cambia solo dove un valore è cambiato davvero, e salvare due volte dà gli stessi byte.

`FromStr` legge esattamente quella forma e rifiuta tutto il resto, con un errore tipizzato
`ParseRationalError`:

```rust
let x: Rational = "-3/16".parse()?;
assert_eq!(x.to_string(), "-3/16");
assert_eq!("2/4".parse::<Rational>(), Err(ParseRationalError::NotCanonical)); // not reduced
assert_eq!("3/1".parse::<Rational>(), Err(ParseRationalError::NotCanonical)); // write "3"
assert_eq!(" 1/2".parse::<Rational>(), Err(ParseRationalError::Malformed));   // no spaces
assert_eq!("3/0".parse::<Rational>(), Err(ParseRationalError::DivisionByZero));
```

Le varianti sono `Empty`, `Malformed` (non è `[-]cifre[/cifre]` con cifre ASCII: spazi, `+`,
virgole decimali, cifre di altri alfabeti), `NotCanonical` (zeri iniziali, `-0`, `/1`, non
ridotto), `DivisionByZero` e `Overflow` (una parte oltre `i64::MAX`, oppure il numeratore
`i64::MIN`). Quando un testo ha più problemi vince il primo in quest'ordine: la forma di
**entrambe** le parti si controlla prima della loro grandezza, la grandezza prima del denominatore
zero, e questo prima della forma canonica. Il lettore guarda ogni parte in due passate: prima che
sia fatta solo di cifre, poi il suo valore con aritmetica controllata, segnalando a chi chiama
overflow e zeri iniziali invece di fermarsi subito. Quest'ordine l'ha trovato il test con
l'oracolo: una prima versione dava `01/0/2` come "non canonico" perché giudicava lo zero iniziale
del numeratore prima di vedere la seconda barra.

Il testo è per i file e per gli sviluppatori, mai per l'utente: l'interfaccia mostra le durate a
modo suo (figure, battute e movimenti), tramite Fluent.

**Test** (`tests/rational_text.rs`): casi scritti a mano per ogni forma accettata e ogni variante
d'errore (compresi `i64::MAX`, `-i64::MAX` e l'overflow di `i64::MIN`); 20 000 valori casuali
scritti e riletti; e un oracolo che classifica 20 000 testi casuali costruiti con i pezzi della
grammatica (segni, cifre con e senza zeri iniziali, barre, caratteri estranei), in `u128` e con il
massimo comun divisore di Euclide, senza codice in comune con il lettore. Tre bug iniettati
(accettare `-0`, accettare frazioni non ridotte, accettare `/1`) sono stati presi.

#### Posizioni e durate

`src/position.rs` aggiunge i due **tipi di dominio** di ADR-0018 §1, riesportati alla radice del
crate: `Position` (un punto della linea del tempo scritta, in semibrevi dall'inizio della battuta
0, che è la battuta in levare quando c'è) e `Duration` (la distanza con segno fra due posizioni).
Entrambi sono un `Rational` travestito: stessi 16 byte (`#[repr(transparent)]`), stesso costo.
Quello che aggiungono è **quali operazioni hanno senso**:

```rust
use orchestra_core_time::{Duration, Position, Rational};

let quarter = Duration::from_rational(Rational::new(1, 4)?);
let beat_two = Position::ZERO.checked_add(quarter)?; // position + duration = position
let gap = beat_two.checked_duration_since(Position::ZERO)?; // position − position = duration
let dotted = quarter.checked_mul(Rational::new(3, 2)?)?; // duration × number = duration
let per_bar = Duration::from_rational(Rational::new(6, 8)?).checked_ratio(dotted)?; // 2
```

Sommare due posizioni o moltiplicare una posizione non compila: la documentazione del modulo ha
due doctest `compile_fail` che lo dimostrano. Con `Rational` ovunque, "inizio battuta + posizione
della nota" per errore compilerebbe e finirebbe una battuta più in là; qui lo ferma il
compilatore.

Alcuni dettagli:

- **Segni.** Entrambi i tipi accettano valori negativi. Una posizione prima di zero è un punto
  prima della partitura (la mappa delle misure la rifiuterà, ma una prima nota anticipata da uno
  scostamento di microtiming suona lì); una durata è negativa quando si misura all'indietro.
  "Una nota dura più di zero" è una regola del modello, non del tipo.
- **Il nome `checked_duration_since`** segue `std::time::Instant::duration_since`: il ricevente
  è la posizione successiva, l'argomento quella precedente.
- **`Duration::checked_ratio`** risponde a "quante volte questa sta in quella": le unità si
  semplificano, quindi restituisce un semplice `Rational`. Il suo `floor` dirà alla mappa delle
  misure quale battuta di una serie di battute uguali contiene una posizione, quindi su
  `Rational` non serve un'operazione di resto.
- **Vie d'ingresso e d'uscita:** `from_rational` e `as_rational` sono esplicite apposta. Le
  useranno la mappa dei tempi e il formato del file, e vederle in un diff vuol dire "qui un
  valore esce (o entra) dalla protezione dei tipi".
- Ogni metodo è una `const fn` che inoltra all'operazione di `Rational`, con gli stessi errori.
  La negazione chiama `negated` di `Rational`, privata al crate, invece dell'operatore `-`,
  perché `arithmetic_side_effects` di clippy non sa distinguere `-razionale` (infallibile) da una
  negazione intera che potrebbe traboccare.
- `Debug` stampa `Position(3/8)` e `Duration(-1/4)`; niente `Display` fino a F1.15.

I test sono in due file. `tests/position.rs` controlla con proptest che ogni metodo restituisca
esattamente ciò che restituisce la sua operazione di `Rational` (errori compresi), poi l'algebra
per cui i tipi esistono (`(p + d) − p = d`, `a − b = −(b − a)`, rapporto × unità = durata), poi
casi musicali scritti a mano. Un bug inserito apposta (`checked_sub` che somma invece di
sottrarre) è stato preso da due proprietà insieme. `tests/position_no_alloc.rs` controlla con
l'allocatore contatore che nulla allochi, sui percorsi di successo e di errore.

#### Metri e suddivisioni dei movimenti

`src/meter.rs` contiene due tipi piccoli che rispondono a due domande diverse su una battuta
(ADR-0018 §2, ADR-0019):

- **`Meter`**: come la battuta è *scritta*, l'indicazione di tempo stampata nella partitura. Da 1
  a 8 gruppi al numeratore e un denominatore: 4/4 è `[4]/4`, l'additivo 3+2+2/8 è `[3, 2, 2]/8`.
  Si accetta qualunque denominatore da 1 a 65535, non solo le potenze di due (decisione D04): 4/3
  dura quattro minime di terzina.
- **`BeatGrouping`**: come la battuta è *contata*, se la regola predefinita non è quella che
  l'utente vuole. Da 1 a 16 movimenti, ciascuno di `gruppo/unità` semibrevi, con un'unità propria:

```rust
use orchestra_core_time::{BeatGrouping, Meter, MeterChange, MeterMap};

let nine_eight = Meter::new(&[9], 8)?; // written "9/8"
let mixed = Meter::new(&[3, 2, 2], 8)?; // written "3+2+2/8"
// 9/8 still written "9/8", but counted 3+2+2+2 for the whole section:
let counted = BeatGrouping::new(&[3, 2, 2, 2], 8)?;
let map = MeterMap::new(MeterChange::with_grouping(nine_eight, counted))?;
// A 3/4 bar counted as two dotted quarters (hemiola): the grouping has its own unit.
let hemiola = BeatGrouping::new(&[3, 3], 8)?;
```

Entrambi tengono i gruppi in un array fisso (8 o 16 posti) più una lunghezza, quindi sono `Copy` e
non allocano mai. I posti non usati sono sempre zero: è questo che rende corretti l'uguaglianza e
l'hash derivati. Gli ingressi non validi (nessun gruppo, troppi, un gruppo zero, un denominatore
zero) sono un `MeterError`. `Debug` scrive `Meter(3+2+2/8)` e `BeatGrouping(3+2+2+2/8)`.

Il **conteggio predefinito**, usato quando non c'è una suddivisione, sta nella mappa delle misure:
un metro additivo ha un movimento per gruppo scritto; un numeratore unico multiplo di 3 maggiore di
3 è composto (6/8 in due semiminime puntate, 12/8 in quattro); tutto il resto è semplice, un
movimento per unità. Quindi 7/8 conta sette crome: il proprietario ha scelto di non indovinare
2+2+3 o 3+2+2, e l'interfaccia chiederà quale suddivisione usare quando si inserisce un metro misto
(ADR-0019, Conseguenze).

#### La mappa delle misure

`src/meter_map.rs` trasforma battute e movimenti in posizioni e viceversa. Conserva i **dati
sorgente** che il documento memorizza e i comandi modificano, in liste ordinate per battuta:

- i cambi di metro (`MeterChange`: un metro, una suddivisione facoltativa per la sua sezione e il segno con cui si
  disegna), il primo sempre alla battuta 0. Il segno, `MeterSymbol`, sono i numeri, C (solo con 4/4) o il C tagliato
  (solo con 2/2); `change.drawn(MeterSymbol::Common)` lo imposta, e non cambia altro che il disegno (F2.22b4, ADR-0018 §7);
- le battute irregolari (`IrregularBar`: una lunghezza esplicita e un `BarKind`): `AlignStart`
  (l'inizio di una battuta nominale, per esempio la battuta incompleta prima di un ritornello, o
  una battuta più lunga del suo metro), `AlignEnd` (la fine di una battuta nominale: il levare),
  `Free` (metro sospeso: una cadenza libera);
- le suddivisioni per singola battuta, che vincono su quella della sezione;
- le regole di numerazione: battute non contate e ripartenze.

Da questi ricava i **segmenti**, serie di battute con lo stesso metro, la stessa lunghezza e lo
stesso conteggio, ciascuno con la sua prima battuta e la sua posizione iniziale già sommata:

```text
bars:      0      1    2    3    4    5   …      (bar 0 a 1/4 pickup, 3/4 from bar 3)
segments: [pickup][ 4/4 × 2 ][ 3/4 forever  …
starts:    0      1/4        9/4
```

Così ogni ricerca è una ricerca binaria (`partition_point`) seguita da una o due divisioni
esatte: `locate` (posizione → battuta e scostamento), `bar_start`, `position_of`, `beat_of` (punto
→ movimento, oppure `None` in una battuta libera), `beat_length` (la durata di un movimento di una
battuta, F2.21c2b2a), `beat_position` (l'inversa), `beat_range` (i
movimenti che iniziano dentro una battuta, per il metronomo), `display_number`, `beat_counting`
(un valore opaco e confrontabile di dove cadono i movimenti di una battuta: metro scritto,
conteggio dei movimenti, lo spostamento di un'anacrusi allineata alla fine; il motore d'incisione
ne tiene uno per battuta e li confronta dopo una modifica del metro, F2.18b2b), e sui dati di
partenza `meter_change_at` (la voce scritta in una battuta) e `meter_change_in_force` (l'ultima in
quella battuta o prima), che i comandi del modello cercavano scorrendo la lista. `BarSpan` risponde
alle stesse due domande sui suoi dati; entrambi passano da un'unica implementazione sui dati di
partenza che hanno in comune (`Sources`). Nessuna alloca
(`tests/meter_map_no_alloc.rs`). L'ultimo segmento continua per sempre: dove finisce la partitura
è affare del modello.

Alcune regole da sapere:

- **I movimenti si numerano da 0** e si contano dall'inizio virtuale della battuta nominale. Un
  levare di semiminima in 4/4 è il movimento 3 (il "quarto movimento" del musicista), e
  `beat_range` dà `3..4`; un levare di croma dà l'intervallo vuoto `4..4`, perché l'unico
  movimento che tocca è iniziato prima.
- **Una battuta più lunga del suo metro** ripete lo schema e continua a contare (opzione "a" del
  proprietario): un 5/4 in 4/4 ha i movimenti `0..5`; un 3+2+2/8 allungato a 9/8 ha un quarto
  movimento di 3/8 troncato a 2/8 dalla stanghetta.
- **Le battute libere** non hanno movimenti, ma il metro resta registrato e riprende alla prima
  battuta regolare; un cambio di metro messo su una battuta libera è "il metro dopo la cadenza".
  Nella numerazione contano, salvo che siano marcate come non contate.
- **Numerazione:** la battuta 0 ha il numero 0 se è un levare, altrimenti 1; le battute non
  contate non hanno numero e non fanno avanzare il conteggio; una ripartenza fissa il numero della
  sua battuta.

**Le modifiche sono tutto o niente.** Ogni modifica (`set_meter_change`, `set_irregular_bar`,
`set_bar_grouping` e i loro `remove_*`) lavora su una copia dei dati sorgente, ricostruisce i
segmenti e convalida tutto; solo allora sostituisce la mappa:

```rust
fn edit<T>(&mut self, change: impl FnOnce(&mut Sources) -> T) -> Result<T, MeterMapError> {
    let mut sources = self.sources.clone();
    let result = change(&mut sources);
    let segments = build_segments(&sources)?;
    self.sources = sources;
    self.segments = segments;
    Ok(result)
}
```

Quindi una modifica che lascerebbe incoerente qualche battuta (un levare ora più lungo di un nuovo
metro, una suddivisione per battuta che non torna più) restituisce un `MeterMapError` tipizzato e
la mappa resta esattamente com'era, come richiedono i comandi di ADR-0003. Ogni modifica
restituisce il valore precedente, che è ciò che un annulla memorizzerà. La ricostruzione costa
O(n log n) nel numero di voci sorgente e alloca, il che va bene sul percorso di modifica.

**Test.** `tests/meter_map_cases.rs` ha 20 casi scritti a mano, uno per voce dell'elenco della
SCALETTA (levare, cambi di metro, composti, additivi, 4/3, cadenza libera su una e più battute,
emiolia, suddivisioni che non tornano, numerazione, errori). `tests/meter_map_oracle.rs` costruisce
mappe da sequenze casuali di modifiche e confronta ogni battuta e punti casuali con un **oracolo
ingenuo** che cammina battuta per battuta dai dati sorgente, con scansioni lineari ed elenchi
espliciti dei movimenti, e controlla che le modifiche fallite lascino la mappa invariata. Due bug
inseriti apposta (composto da 3 invece che da 6; sommare una sola battuta per segmento invece di
tutte) sono stati presi da entrambi i file.

**Benchmark** (`benches/meter_map.rs`): usano una mappa di riferimento di 256 battute con circa 150
segmenti, molti più di una partitura reale, e lotti di 64 ricerche; la mappa è costruita nelle
funzioni di preparazione di Gungraun, che non vengono misurate. Primi numeri (macchina di sviluppo,
2026-10-31):

```text
locate            61609 instructions / 64 lookups ≈  960 each
bar_start         29850                            ≈  470
beat_of           59567                            ≈  930
beat_position     72693                            ≈ 1140
display_number     6557                            ≈  100
edit_meter_change 97488 for one edit (clone, rebuild, validation)
```

Gran parte del costo è l'aritmetica razionale esatta (i massimi comun divisori), non la ricerca.
Una ricerca da circa mille istruzioni sta ben sotto il microsecondo sull'hardware di riferimento.

#### Inserire e cancellare battute

I comandi di F1.11b inseriscono e cancellano battute (ADR-0022 §8, ADR-0026 §1), quindi la mappa
delle misure ha due operazioni che sono l'una l'**inversa esatta** dell'altra.
`insert_bars(at, &span)` inserisce le battute di un `BarSpan` prima della battuta `at` e sposta in
avanti di altrettante battute ogni voce dei dati di origine da `at` in poi; `remove_bars(at, count)`
toglie `count` battute, restituisce ciò che portavano (cambi di metro, battute in levare,
suddivisioni, battute non contate, ripartenze della numerazione, a indici relativi allo span) e
riporta indietro le voci successive. Reinserire lo span restituito ridà la stessa identica mappa,
che è ciò che serve all'undo.

```rust
let mut map = MeterMap::new(MeterChange::new(Meter::new(&[4], 4)?))?;
map.set_meter_change(BarIndex::new(4), MeterChange::new(Meter::new(&[3], 4)?))?;
// Two empty 4/4 bars before bar 2: the 3/4 moves to bar 6, still on the same written bar.
map.insert_bars(BarIndex::new(2), &BarSpan::empty(2))?;
// Taking them out again returns what they carried (nothing) and gives back the same map.
let span = map.remove_bars(BarIndex::new(2), 2)?;
assert!(span.has_no_entries());
```

Le battute nuove sono esattamente ciò che dice lo span: con `BarSpan::empty(n)` seguono il metro in
vigore subito prima di `at`, e una voce che stava in `at` si sposta con la sua battuta. Inserire alla
battuta 0 sposta anche il cambio di metro della battuta 0, quindi lo span deve portarne uno suo (la
mappa ne vuole sempre uno alla battuta 0); togliere battute può far sparire il cambio di metro che
era in vigore dopo di loro. Decidere che cosa deve conservare la musica che resta è compito del
comando del documento (ADR-0026 §6), non della mappa. Entrambe le operazioni sono tutto-o-niente e
costano O(n log n) nelle voci dei dati di origine, qualunque sia il numero di battute.

**Test** (`tests/meter_map_bars.rs`): otto casi scritti a mano (le battute nuove seguono il metro in
vigore, una voce nel punto d'inserimento si sposta con la sua battuta, inserire all'inizio richiede un
metro, una voce fuori dal suo span è rifiutata, le voci tolte se ne vanno con le loro battute,
togliere l'inizio richiede un metro dopo, oltre l'ultima battuta, zero battute) e due test di
proprietà contro un oracolo che sposta le voci una per una in `BTreeMap`, controllando che le battute
prima del punto di modifica non si muovano e che ogni operazione annulli l'altra. Due bug iniettati
(una voce nel punto d'inserimento lasciata indietro; le voci dopo una rimozione non riportate
indietro) sono stati presi. **Benchmark** (stesso file delle ricerche): inserire quattro battute a
metà della mappa di riferimento ≈ 95 000 istruzioni, toglierne quattro ≈ 94 700, circa quanto un
cambio di metro.

#### Sostituire un tratto di battute in un colpo solo

Il cambio di metro che riscrive la musica (F1.11c parte 2, `Rewrite`) cambia insieme lunghezze, tipi e
raggruppamenti di molte battute. Una modifica per battuta ricostruirebbe la mappa una volta per
battuta e potrebbe passare per stati che la mappa rifiuta (una levata per un istante più lunga di un
metro che sta per cambiare). Da F1.11c parte 2a (ADR-0026 §11 Z1) `replace_span(at, &span)` sostituisce
in un colpo solo i dati di origine delle `span.count()` battute da `at` in poi con quelli dello span, e
restituisce quelli che avevano: rimetterli è l'inversa esatta. Il numero di battute non cambia.
`BarSpan` ha avuto i metodi che gli mancavano (`set_irregular_bar`, `set_bar_grouping`,
`set_numbering`, `set_numbering_restart`), così un comando può costruire i dati nuovi di un tratto.
`set_numbering(bar, BarCounting::Uncounted)` (su `BarSpan` e su `MeterMap`) prende e restituisce un
`BarCounting` (`Counted` o `Uncounted`) invece di un `bool`, così una chiamata dice cosa fa e lo
stato precedente restituito non si può leggere al contrario; `BarCounting::uncounted_if` e
`is_uncounted` convertono per i dati che tengono l'indicazione come `bool` (le modifiche, il file di
progetto).

```rust
// 60 bars from bar 100 rewritten at once: a 3/4 on the first, a bar of a half as the last.
let mut span = BarSpan::empty(60);
span.set_meter_change(BarIndex::new(0), MeterChange::new(Meter::new(&[3], 4)?));
span.set_irregular_bar(
    BarIndex::new(59),
    IrregularBar { length: half, kind: BarKind::AlignStart },
);
let old = map.replace_span(BarIndex::new(100), &span)?;
// Putting the old data back is the exact inverse.
map.replace_span(BarIndex::new(100), &old)?;
```

Per la mappa dei tempi non esiste un'operazione simile (Z2): si ricava dalle indicazioni di tempo una
volta sola, alla fine di ogni transazione (ADR-0024 §11), il che è già "in un colpo solo".

**Test** (stesso file): due casi scritti a mano (un tratto sostituito e rimesso; voci fuori dallo span
e un tratto alla battuta 0 senza metro rifiutati) e un test di proprietà contro l'oracolo, con lo span
preso da un'altra mappa casuale; un bug iniettato (voci dello span spostate sulla battuta sbagliata) è
stato preso. **Benchmark:** sostituire 60 battute a metà della mappa di riferimento ≈ 77 000
istruzioni, meno di un cambio di metro, qualunque sia la lunghezza del tratto.

#### Tempo, secondi, campioni e fotogrammi

`src/tempo.rs` e `src/clock.rs` contengono le unità del tempo reale che usa la mappa dei tempi
(passo F1.05b) (ADR-0020 §2, §5, §7):

- **`Tempo`**: un'unità di movimento (una `Duration`: ♩ = 1/4, ♩. = 3/8) e un numero razionale di
  movimenti al minuto (120, oppure `185/2` per 92,5). Quello che conta per il suono è la sua
  **velocità**, `unità × bpm / 60` semibrevi al secondo, quindi ♩ = 120 e ♩. = 80 sono scritti
  diversamente ma vanno alla stessa velocità. A tempo costante `seconds_for` e `duration_in`
  convertono in modo esatto nei due sensi.
- **`Seconds`**: un istante esatto, un newtype sopra `Rational`; `to_f64` esiste solo per la
  visualizzazione.
- **`SampleRate`**: un numero intero di Hz, mai zero. `sample_at(t)` dà il campione **più
  vicino**, `⌊t·rate + 1/2⌋`, con i pareggi al successivo; `time_of_sample(n)` è esattamente
  `n/rate`.
- **`FrameRate`**: un razionale positivo (24, 25, 30000/1001). `frame_at(t)` dà il fotogramma che
  **contiene** `t`, `⌊t·fps⌋`; `frame_start(k)` è esattamente `k/fps`.

```rust
use orchestra_core_time::{Duration, FrameRate, Rational, SampleRate, Seconds, Tempo};

let rate = SampleRate::new(48_000)?;
let half_sample = Seconds::from_rational(Rational::new(1, 96_000)?);
assert_eq!(rate.sample_at(half_sample)?, 1); // a tie goes to the later sample
let ntsc = FrameRate::new(Rational::new(30_000, 1001)?)?;
assert_eq!(ntsc.frame_at(Seconds::from_rational(Rational::ONE))?, 29); // the frame containing 1 s
let quarter_120 = Tempo::new(Duration::from_rational(Rational::new(1, 4)?), Rational::from_integer(120)?)?;
let dotted_80 = Tempo::new(Duration::from_rational(Rational::new(3, 8)?), Rational::from_integer(80)?)?;
assert_eq!(quarter_120.speed()?, dotted_80.speed()?); // both 1/2 whole note per second
```

Perché due regole diverse: un campione è un istante, quindi la risposta giusta è il più vicino e
l'errore è al massimo mezzo campione; un fotogramma è un intervallo di tempo mostrato sullo
schermo, quindi un istante appartiene al fotogramma che lo contiene. È tutto aritmetica razionale
esatta, quindi ogni piattaforma dà lo stesso indice. Gli indici sono `i64` e possono essere
negativi (pre-roll).

Test: `tests/clock.rs` controlla con proptest le regole di arrotondamento **per definizione** (per
esempio `(n − 1/2)/rate ≤ t < (n + 1/2)/rate` ogni volta che `sample_at(t) = n`), che le inverse
ricadano sul proprio indice, che le conversioni a tempo costante tornino al punto di partenza e
che ♩ = x abbia la velocità di ♩. = 2x/3; più pareggi, istanti negativi, un'ora di NTSC ed errori
scritti a mano. Un bug inserito apposta (arrotondare per difetto invece che al campione più
vicino) ha fatto fallire due test. `tests/clock_no_alloc.rs` controlla che nessuna conversione
allochi.

#### La mappa dei tempi

`src/tempo_map.rs` trasforma le posizioni scritte in secondi e viceversa (ADR-0020, corretto da
ADR-0021). I suoi **dati di origine** sono un elenco di `TempoChange` ordinato per posizione, al
più uno per posizione, il primo sempre un cambio immediato alla posizione 0 (il tempo iniziale):

- `TempoChange::Immediate(tempo)`: da qui in poi, questo tempo;
- `TempoChange::Gradual(GradualChange { from, to, end })`: da qui a `end` la velocità va
  linearmente **nel tempo** (accelerazione costante, ADR-0020 §1) fino a `to`, che poi resta.
  `from` è un tempo di partenza facoltativo per "Meno mosso, poco a poco accel." (salto, poi
  cambio graduale); senza, il cambio parte dal tempo in vigore.

Un cambio strettamente dentro un cambio graduale è un errore, mentre un cambio immediato proprio
alla sua fine ("rit. … a tempo") e due cambi graduali uno dopo l'altro vanno bene. Dai dati di
origine la mappa ricava i **segmenti**, costanti o graduali; dopo un cambio graduale non seguito
subito da un altro cambio, un segmento costante implicito mantiene il tempo d'arrivo:

```text
changes:   0: ♩=120        8: rit. to ♩=60 until 12        16: ♩=96
segments: [ constant 120 ][ gradual 120 → 60 ][ constant 60 ][ constant 96 … forever
positions: 0               8                   12             16
```

Il primo segmento copre anche le posizioni e gli istanti negativi (il primo tempo prolungato
all'indietro); l'ultimo continua per sempre.

**Istanti d'inizio su una griglia.** Gli istanti esatti cumulati supererebbero i limiti di
qualunque frazione a larghezza fissa dopo qualche decina di cambi graduali (le misure sono in
ADR-0021). Perciò ogni segmento comincia all'inizio del precedente più la durata **esatta** del
segmento precedente, arrotondata al tick più vicino di `TIME_GRID` = 705 600 000 tick al secondo
(la "flick", divisibile per tutte le frequenze di campionamento e i fotogrammi al secondo comuni).
Dato che l'inizio precedente sta già sulla griglia, basta arrotondare la durata, e gli istanti
d'inizio si tengono come semplici numeri interi di tick:

```rust
// `t_k` is on the grid, so `round(t_k + D) = t_k + round(D)`: integers only.
ticks = ticks
    .checked_add(rational_ticks(duration)?)
    .ok_or(OVERFLOW)?;
```

L'errore è al massimo mezzo tick (≈ 0,7 ns) per confine ed è lo stesso su ogni piattaforma. Dato
che un segmento occupa così `[t_k, t_{k+1})`, che può differire dalla sua durata esatta di mezzo
tick, entrambe le conversioni si **fermano** ai bordi del segmento, così da non tornare mai
indietro attraversando un confine.

**Le due conversioni** sono una ricerca binaria sugli inizi dei segmenti (posizioni o istanti)
seguita da calcoli O(1), senza allocare:

- `time_at(position)` restituisce un `TimeAt`: `Exact(Seconds)` nei segmenti costanti e
  all'inizio di ogni segmento, `Approximate(f64)` dentro un cambio graduale, dove l'istante è
  irrazionale. Lì si calcola come `τ(x) = 2x / (s₀ + √(s₀² + 4h·x))`, con `h = (s₁² − s₀²)/(4L)`
  metà dell'accelerazione: questa forma evita la cancellazione di quella dei libri quando `h` è
  piccolo.
- `position_at(seconds)` è esatto nei segmenti costanti; dentro un cambio graduale calcola
  `s₀·τ + h·τ²` in modo esatto con intermedi `i128` (il valore esatto raramente sta in una
  frazione `i64`) e lo arrotonda al più vicino `1/TIME_GRID` di semibreve, circa 2,8 ns a ♩ = 120.

```rust
let mut map = TempoMap::new(tempo(120)?)?;
let rit = GradualChange { from: None, to: tempo(60)?, end: at(6, 1)? };
map.set_change(at(2, 1)?, TempoChange::Gradual(rit))?;
assert_eq!(map.time_at(at(6, 1)?)?, TimeAt::Exact(secs(44, 3)?)); // 4 s + 32/3 s
assert!(matches!(map.time_at(at(4, 1)?)?, TimeAt::Approximate(_)));
```

L'arrotondamento alla griglia separa prima la parte intera, perché il prodotto con la griglia
resti piccolo; per un istante il cui denominatore non divide la griglia (diciamo `n/3001` s) quel
prodotto può comunque uscire dai limiti, e allora la frazione si riduce col massimo comun divisore
e il prodotto si riprova una volta. Quel che resta è un errore di overflow tipizzato: nei test è
successo per l'1,3% di questi istanti artificiali e mai per istanti di campioni, di fotogrammi o
decimali.

**Le modifiche** funzionano come nella mappa delle misure: `set_change` e `remove_change`
cambiano una copia dei dati di origine, ricostruiscono i segmenti e convalidano tutto,
sostituiscono la mappa solo se va tutto bene (`TempoMapError`: `BeforeStart`, `NoTempoAtStart`,
`GradualAtStart`, `NonPositiveGradual`, `ChangeInsideGradual`, `Arithmetic`) e restituiscono il
valore precedente per l'annullamento.

**Costruire in un colpo solo** (F1.09c, la modifica in blocco di ADR-0022 §8). Siccome il documento
ricava la sua mappa dei tempi dalle indicazioni di tempo dopo ogni modifica che le tocca,
`TempoMap::from_changes` costruisce una mappa da tutto l'elenco dei cambi in una volta: controlla che
le posizioni crescano strettamente (altrimenti `TempoMapError::Unsorted`), poi applica esattamente le
regole delle modifiche. Un test di proprietà ricostruisce ogni mappa modificata a caso dal suo stesso
elenco di cambi e la trova identica.

```rust
// The document rebuilds its tempo map in one go from the changes derived from the tempo marks:
// the same map as one `set_change` per change, in O(t) instead of O(t²).
let map = TempoMap::from_changes(vec![
    (Position::ZERO, TempoChange::Immediate(andante)),
    (at(4, 1)?, TempoChange::Gradual(GradualChange { from: None, to: lento, end: at(5, 1)? })),
])?;
```

**Test.** `tests/tempo_map_cases.rs` ha 12 casi calcolati a mano: il ritardando della tabella di
ADR-0020 (32/3 s), posizioni dentro un cambio sulla griglia e fuori, confini arrotondati per
difetto (♩ = 77) e per eccesso (♩ = 71) con il loro fermo ai bordi, il tempo di partenza
facoltativo, cambi adiacenti, gli errori con la mappa invariata, i valori precedenti, le
posizioni negative, la monotonia. `tests/tempo_map_oracle.rs` confronta mappe casuali con un
**oracolo** che non condivide codice con la libreria: frazioni `i128` sue, segmenti suoi
ricostruiti con un percorso lineare, ricerche lineari, la forma del trapezio `τ·(s₀ + s(τ))/2` e
un altro integrale per gli istanti approssimati; controlla anche che ogni confine stia entro mezzo
tick per ogni confine precedente dall'istante esatto cumulato. Tre bug inseriti apposta (niente
fermo ai bordi, una `h` sbagliata, pareggi arrotondati per difetto) sono stati tutti trovati;
l'oracolo ha trovato anche l'overflow sui denominatori estranei che ora gestisce il ripiego col
massimo comun divisore. `tests/tempo_map_no_alloc.rs` controlla che nessuna ricerca allochi,
compreso il percorso lento.

**Indici di campione e di fotogramma.** `sample_at(position, rate)` dà il campione più vicino e
`frame_at(position, fps)` il fotogramma che contiene l'istante, come `IndexAt`: `Exact(n)` oppure,
solo se il controllo esatto va in overflow, `Estimated(n)` (la stessa idea di `TimeAt`: un'approssimazione non si nasconde mai; il thread audio chiama
semplicemente `.value()`). Nei segmenti costanti si arrotonda l'istante esatto. Dentro un cambio graduale l'istante è irrazionale, ma
l'indice no: l'indice `n` copre un intervallo di tempo con estremi razionali, e la **posizione**
raggiunta in un istante razionale è esatta. Dato che la posizione cresce col tempo, "il punto suona
durante l'indice `n`" equivale a "il punto sta tra le posizioni raggiunte quando l'indice `n`
comincia e quando finisce": due confronti esatti in `i128`. L'istante in `f64` dà la prima ipotesi,
che i confronti confermano o spostano di uno, al massimo quattro volte (un limite fisso, per il
thread audio):

```rust
for _ in 0..=MAX_CORRECTIONS {
    match segment.locate_in_index(x, n, grid, values) {
        Some(Ordering::Equal) => return Ok(IndexAt::Exact(n.min(cap))),
        Some(Ordering::Less) => n = n.checked_sub(1).ok_or(OVERFLOW)?,
        Some(Ordering::Greater) => n = n.checked_add(1).ok_or(OVERFLOW)?,
        None => break,
    }
}
Ok(IndexAt::Estimated(estimate.min(cap)))
```

`cap` è l'indice dell'inizio del segmento successivo: lì `time_at` si ferma, e l'indice deve dargli
ragione. Campioni e fotogrammi condividono il codice attraverso un piccolo `IndexGrid` (l'indice `n`
copre `[(n − offset)/rate, (n + 1 − offset)/rate)`, con `offset` 1/2 per i campioni e 0 per i
fotogrammi). Fuori dal cambio il confronto usa la posizione d'inizio o di fine, mai il polinomio,
che in un rallentando tornerebbe indietro. `position_of_sample(n, rate)` e
`position_of_frame(k, fps)` fanno il percorso inverso, passando per `position_at`.

**Quanto spesso serve la stima?** `tests/tempo_map_fallback.rs` costruisce una partitura scomoda di
2 h 16 min con 750 cambi, 500 dei quali graduali, indicazioni metronomiche con fattori primi grandi
e diverse unità di battito, e chiede 12 834 punti a 44,1, 48, 96, 192 e 384 kHz (384 kHz non divide
la griglia) e a 24, 25 e 30000/1001 fps: **nessuna stima**. Il test fallisce se una frequenza che
divide la griglia ne avesse mai bisogno.

I test degli indici: altri 5 casi calcolati a mano (tempo costante, pareggi, un ritardando
confrontato con un istante calcolato a mano, ogni campione di un cambio che torna a sé stesso, il
fermo ai bordi), un test di proprietà che controlla ogni indice **per definizione** con le frazioni
proprie dell'oracolo, più la monotonia e il ritorno attraverso `position_of_sample`. Cinque bug
inseriti apposta nel codice degli indici sono stati trovati; due solo dopo aver aggiunto due casi
mirati (un indice che oltrepassa il fermo, visibile solo con intervalli più brevi di un tick; un
cambio più breve di un fotogramma, dove il polinomio torna indietro).

**Benchmark** (`benches/tempo_map.rs`): una mappa di riferimento di 150 cambi, due terzi graduali,
circa 250 segmenti, con lotti di 64 ricerche. Primi numeri (macchina di sviluppo, 2026-11-01):

```text
time_at              57893 instructions / 64 lookups ≈  900 each
position_at         129175                            ≈ 2020
sample_at_constant  148272                            ≈ 2320
sample_at_gradual   288218                            ≈ 4500
frame_at            215446                            ≈ 3370
edit_tempo_change   572602 for one edit (clone, rebuild of every segment)
```

Come nella mappa delle misure, quasi tutto il costo è l'aritmetica razionale esatta (i massimi comuni
divisori di denominatori grandi, perché quasi tutti i confini sono fuori dalla griglia), non la
ricerca. 4500 istruzioni sono circa 1,5 µs sull'hardware di riferimento; una modifica circa 0,2 ms,
ben dentro i 16 ms di un aggiornamento dell'interfaccia.

### orchestra-core-model

L'unico documento di progetto (ADR-0003): tracce, note con i loro due strati (intento scritto e
scostamenti di esecuzione, ADR-0004), la forma del brano, i comandi e l'unica cronologia di
annulla/ripristina. Non sa nulla di viste, impaginazione, audio o file. La sua architettura (ID
stabili, eventi come scostamenti relativi alla battuta in blocchi per battuta, voci per strumento)
è fissata da ADR-0022; le parti implementate sono il modulo delle altezze, lo scheletro del
documento, il contenuto delle voci (eventi, gruppi irregolari, legature di valore, chiavi e
armature) e i segni sugli eventi con le legature di portamento.

I test condividono una scorciatoia, `d(n, den)` per una durata di `n/den` di semibreve: i test
unitari la prendono da `src/test_util.rs` (compilato solo per i test), i test di integrazione e i
benchmark da `tests/common/duration.rs`, incluso con `#[path]` perché ogni target di test è un
crate a sé. Gli helper con lo stesso nome ma un altro significato in un file restano in quel file.

#### Altezze, intervalli e tonalità

`src/pitch.rs` (passo F1.07, ADR-0023) contiene i tipi puri di cui è fatta l'altezza di ogni nota.
Un `Pitch` è ciò che scrive un musicista: una lettera (`Step`, da C a B, cioè da Do a Si), un'
`Alteration` e un'ottava. Due altezze sono uguali solo se hanno la **stessa grafia**, perché
ADR-0004 conserva l'intento scritto: Fa♯4 e Sol♭4 sono note diverse che per caso suonano uguali, e
`sounds_like` è la domanda separata.

```rust
let b_sharp_3 = Pitch::new(Step::B, Alteration::SHARP, 3);
let c_4 = Pitch::new(Step::C, Alteration::NATURAL, 4);
assert_ne!(b_sharp_3, c_4); // spelled differently…
assert!(b_sharp_3.sounds_like(c_4)?); // …same sound
assert_eq!(c_4.midi()?.key, 60);
```

**L'alterazione è un numero razionale di semitoni** (decisione D07): 1 è un diesis, −1 un bemolle,
1/2 un quarto di diesis, 1/3 un sesto di tono, fino al triplo diesis o triplo bemolle. È il modo in
cui MusicXML scrive `<alter>`, quindi importazione ed esportazione sono dirette, ed è coerente con
il resto del progetto, dove niente è un numero decimale. Quale simbolo disegna un quarto di tono è
affare dell'incisione (F2B); i segni di comma dell'intonazione naturale non sono numeri di semitoni
e aspettano l'intonazione, che sarà una regola successiva di `playback`.

**Le ottave sono scientifiche** (Do4 è il Do centrale) e cambiano al Do: Si♯3 suona come Do4, Do♭4
come Si3. L'**altezza sonora** è esatta, `12 × (ottava + 1) + semitoni della nota naturale +
alterazione` sulla scala MIDI, e `midi()` la trasforma in un `MidiNote`: il tasto più vicino e uno
scostamento (bend) in semitoni. Un quarto di tono cade esattamente tra due tasti; la regola sceglie
il tasto **sotto** e piega verso l'alto di mezzo semitono, così il risultato è deterministico. Un
tasto fuori da 0–127 è un `PitchError::MidiOutOfRange`, mai tagliato in silenzio. Le altezze
cromatiche prendono una scorciatoia con semplici somme di interi. La regola vera e propria sta in
`MidiNote::nearest(sounding)`, che accetta qualunque altezza sonora esatta: `midi()` la chiama per
le grafie microtonali e l'esportazione MIDI la chiama per le note suonate, così il modello e il
file danno sempre a una nota lo stesso tasto (ADR-0033). Ha la stessa scorciatoia per gli interi di
`midi()`, così le note cromatiche dell'esportazione non costano aritmetica razionale.

Un **`Interval`** è una coppia (passi diatonici, semitoni), entrambi con segno: la stessa coppia che
MusicXML usa per gli strumenti traspositori. La **qualità** si ricava dalla differenza tra i suoi
semitoni e quelli dell'intervallo maggiore o giusto dello stesso numero: per unisoni, quarte e
quinte 0 è giusto e ±n è n volte eccedente o diminuito; per gli altri 0 è maggiore, −1 minore, +n
eccedente, −(n+1) diminuito. Un intervallo microtonale non ha una qualità standard e risponde
`None`.

```rust
let c4 = Pitch::new(Step::C, Alteration::NATURAL, 4);
let third = Interval::from_quality(Quality::Major, 3, false)?;
assert_eq!(c4.transposed(third)?, Pitch::new(Step::E, Alteration::NATURAL, 4));
// The B♭ clarinet sounds a major second lower than written:
let clarinet = Interval::from_quality(Quality::Major, 2, true)?;
let written = c4.transposed(clarinet.reversed())?; // D4
```

La **trasposizione** aggiunge i passi al posto dell'altezza nella sequenza delle lettere (che dà la
nuova lettera e l'ottava), poi sceglie l'alterazione che sposta il suono esattamente
dell'intervallo: Fa♯4 più una sesta eccedente è Re𝄪5, mai Mi5. Un risultato oltre il triplo diesis
è un errore.

Le **tonalità** (`Key`, `TraditionalKey`, `Mode`) contano diesis o bemolli in quinte, da −14 a +14
(le tonalità oltre sette, come Re♯ maggiore per un clarinetto in Si♭ che suona in Do♯ maggiore,
escono dalla trasposizione), con sette modi più "nessuno". `Key` è di proposito un enum con un solo
caso: le armature libere (Bartók, maqam…) le ha rimandate il proprietario e saranno un secondo caso,
all'importazione MusicXML (dopo F2B) o al primo bisogno concreto.
I calcoli usano la **linea delle quinte** (… Si♭ −2, Fa −1, Do 0, Sol 1, Re 2 …): una tonalità di k
quinte occupa i sette posti `[k − 1, k + 5]`, quindi l'alterazione di ogni lettera, la tonica di
ogni modo e la trasposizione di una tonalità sono una somma ciascuna. `Pitch::spell_midi` sceglie la
grafia di un tasto MIDI dentro una finestra di dodici quinte, `[k − 4, k + 7]` (Do maggiore: Do♯ Mi♭
Fa♯ La♭ Si♭), spostata di una in minore perché la sensibile sia un diesis (La minore: Sol♯).

**Test.** `tests/pitch_cases.rs` ha 14 gruppi di casi scritti a mano che un musicista può
controllare (Si♯3 e Do♭4, quarti di tono in MIDI, qualità da più che diminuita a più che eccedente,
clarinetto in Si♭, corno in Fa, ottavino, contrabbasso, tonalità teoriche). `tests/pitch_oracle.rs`
confronta la libreria con un oracolo che non condivide con lei nessuna formula: le note naturali
percorrendo la scala maggiore, le tonalità applicando un'alterazione alla volta nell'ordine dei
diesis, le qualità da una tabella di manuale, le toniche come gradi della scala maggiore; controlla
anche ogni tasto MIDI in ogni tonalità e modo, in modo esaustivo. Cinque bug iniettati apposta sono
stati scoperti; uno (una tonica del lidio sbagliata) solo dopo aver aggiunto l'oracolo delle toniche.
`tests/pitch_no_alloc.rs` controlla che niente allochi.

**Benchmark** (`benches/pitch.rs`, lotti da 64, istruzioni per chiamata): conversione MIDI ≈ 155 su
un insieme con un quarto di tono ogni otto note (≈ 650 prima della scorciatoia cromatica),
trasposizione ≈ 560, intervallo e qualità ≈ 800, grafia di un tasto MIDI ≈ 100.

#### Lo scheletro del documento

`src/id.rs` e `src/document/` (passo F1.08, ADR-0022 §1–3) contengono la **struttura** del
documento. `document/` è un solo modulo diviso in file solo per tenerli leggibili: `mod.rs`
contiene `Document` stesso, i suoi indici derivati e i suoi test, `error.rs` il `DocumentError`,
`structure.rs` tracce, strumenti, righi, voci e la `BarList`, `builder.rs` il `DocumentBuilder`;
`mod.rs` li riesporta, quindi i percorsi non cambiano; gli eventi dentro le voci sono descritti nella sezione seguente, la forma arriva in
F1.10.

**ID.** Ogni oggetto a cui qualcos'altro può fare riferimento ha un ID: `TrackId`, `InstrumentId`,
`StaffId`, `VoiceId`, `BarId` (i passi successivi aggiungono eventi, teste di nota e marcature
estese). Sono tipi distinti, quindi il compilatore rifiuta un rigo dove serve una voce, ma sotto
sono tutti valori `u64` presi da **un solo contatore per documento**, che parte da 1 e cresce
soltanto. Un ID non viene mai dato due volte, nemmeno dopo un annulla, così selezioni, cache e passi
di ripristino non possono mai confondere due oggetti. Il valore è un `NonZeroU64`: 0 non è mai un
ID, quindi un `Option<BarId>` occupa 8 byte e non 16. Esaurire gli ID (impossibile in pratica: un
miliardo di oggetti al secondo per 584 anni) è un errore tipizzato, mai un ritorno a capo.

**Struttura.** Documento → tracce (per ora solo tracce di strumento) → uno `Instrument` per traccia,
con il nome che gli ha dato l'utente (testo suo, non una chiave di traduzione), la sua trasposizione
(l'intervallo da scritto a reale di ADR-0023 §7) e i suoi **righi** (un rigo è l'insieme delle righe
su cui si scrivono le note) e le sue **voci**. Una voce appartiene allo strumento, non a un rigo: ha
un *rigo di riferimento*, e da F1.09 ogni nota registra il rigo su cui è disegnata, così una melodia
che passa dalla mano destra alla sinistra di un pianoforte resta una voce sola.

**Battute.** La `BarList` è l'elenco ordinato dei `BarId`: dice quale battuta è quale e quante
sono, e nient'altro. Lunghezze, metri e numeri delle battute restano nella mappa delle misure, che
il documento tiene accanto alla mappa dei tempi: ripeterli qui sarebbe la duplicazione che ADR-0003
vieta. Ciò che è attaccato a una battuta (da F1.09 le note) usa come chiave il `BarId`, così
inserire una battuta non sposterà nient'altro. Un indice inverso (`BarId` → posizione) risponde in
O(1) in media, con una funzione di hash nostra: una moltiplicazione per 2⁶⁴/φ invece del `SipHash`
standard, che difende da chiavi scelte da un attaccante, mentre le nostre chiavi vengono dal nostro
contatore. La funzione di hash e le due mappe costruite su di essa, `IdMap` e `IdSet`, sono
pubbliche: `playback` e `io` le usano per le proprie mappe con chiave un ID (catene di legature,
arpeggi, le battute di un file in caricamento), così ogni mappa del genere nel workspace usa lo
stesso hash. Dentro il modello, `BarList::key(battuta)` è l'indice della battuta come chiave di
ordinamento (`u32::MAX` per una battuta sconosciuta), l'unico posto di una regola prima scritta
nove volte.

**Come si crea un documento.** Con un `DocumentBuilder` (decisione del proprietario, 2026-11-02):
serve per i documenti che non esistono ancora (il file che si apre, il generatore della partitura di
riferimento, test e benchmark), mentre un documento esistente cambierà solo con i comandi di F1.11
(ADR-0003 §4). Uno strumento nuovo riceve **una voce per rigo**, ognuna con il proprio rigo come
rigo di riferimento; `add_voice` ne aggiunge altre su qualunque rigo dello stesso strumento. Non
esistono metro, tempo o tonalità predefiniti: li sceglie chi crea il documento. Da F1.09b il
builder riceve l'armatura iniziale (in suoni reali) e una chiave per rigo al posto del numero di
righi, così non si può costruire un rigo senza chiave né una partitura senza armatura (decisione
del proprietario, 2026-11-02), e `build` restituisce un `Result`. Da F1.09c riceve l'**indicazione
di tempo** iniziale al posto di una mappa dei tempi già fatta, e anche `new` restituisce un
`Result`: la mappa dei tempi si ricava dalle indicazioni (sezioni seguenti).

```rust
let c_major = Key::traditional(0, Mode::Major)?;
let mut builder = DocumentBuilder::new(meter_map, initial_tempo_mark, c_major)?;
for _ in 0..8 {
    builder.add_bar()?;
}
// A piano: two staves with their clefs, so two voices, one at home on each staff.
let unison = Interval::new(0, Rational::ZERO);
let piano = builder.add_instrument_track("Piano", unison, &[Clef::TREBLE, Clef::BASS])?;
let upper = builder.document().track(piano).unwrap().instrument().staves()[0].id();
builder.add_voice(upper)?; // a second line in the right hand
let document = builder.build()?; // build() validates the document (next section)
assert_eq!(document.bars().len(), 8);
```

Il builder prende gli ID in un ordine documentato (una battuta uno; una traccia di strumento quello
della traccia, quello dello strumento, uno per rigo, uno per voce), così le stesse chiamate danno
sempre lo stesso documento, ID compresi. Un errore lascia il builder com'era e non consuma nessun
ID. Gli oggetti che possono creare anche i comandi (eventi, gruppi irregolari, legature di
portamento, segni, dinamiche, forcelle, la forma, ripetizioni di battuta, regole di passata) li
mette al loro posto lo **strato delle modifiche**, `Document::place_object`, lo stesso codice che
esegue un `Edit::Insert`: il builder prende gli ID, costruisce l'oggetto e restituisce gli ID
(`IdCounter::give_back`) se lo strato delle modifiche lo rifiuta. Così le regole su dove può
andare un oggetto, quali doppioni si rifiutano e come resta ordinata ogni lista esistono una volta
sola, condivise dal builder e dai comandi (punto A1 della revisione: prima erano scritte due volte,
tre per gli eventi). Battute, tracce e voci, che nessuna modifica crea una per una, restano compito
del builder.

**Limiti** (decisione del proprietario, 2026-11-02): al massimo **16 righi** e **256 voci** per
strumento. Non sono limiti musicali (l'interfaccia potrà comunque offrire quattro voci per rigo, o
qualunque altro numero) ma tecnici: nessuna partitura vera ci si avvicina, e impediscono a un file
corrotto o malevolo di chiedere milioni di voci quando lo si apre. Alzarli cambia una costante, non
il formato del file.

**Ricerche.** Le battute sono molte, quindi hanno l'indice hash; tracce e righi sono pochi
(qualche centinaio in una grande partitura orchestrale) e si trovano scorrendoli. Anche le **voci**
hanno un indice (`voice_index`, voce → la sua traccia e il suo posto tra le voci dello strumento),
pur essendo altrettanto poche: ogni evento messo, cercato o modificato ha bisogno della sua voce, e
lo scorrimento è stato misurato in ≈ 70 M istruzioni sulle ≈ 890 M del caricamento della partitura
di riferimento pesante (revisione, 2026-11-08). Voci e tracce si aggiungono soltanto, in coda e dal
builder, quindi l'indice non deve mai spostare una voce. L'indice da ID a posizione descritto da
ADR-0022 §1 è per gli eventi, che sono centinaia di migliaia (F1.09).

**Test.** `tests/document_cases.rs` ha 12 casi scritti a mano (ID in sequenza tra tipi diversi, una
voce per rigo, voci aggiunte, strumenti traspositori, inizio delle battute dopo una levare, i limiti
a 16 e 256 senza nulla consumato quando si rifiuta, righi e battute sconosciuti, determinismo, testi
degli errori); `src/id.rs` e `src/document/` provano dall'interno l'esaurimento del contatore.
`tests/document_oracle.rs` applica sequenze casuali di chiamate al builder sia alla libreria sia a un
oracolo ingenuo scritto nel test (un semplice contatore e vettori di numeri), confronta l'intero
documento dopo ogni chiamata e controlla che ogni ID sia distinto e che l'indice delle battute sia
l'esatto inverso dell'elenco. Quattro bug iniettati apposta (voci sul rigo sbagliato, limite delle
voci sbagliato di uno, controllo dello spazio nel contatore tolto, indice di battuta sbagliato) sono
stati tutti scoperti. `tests/document_no_alloc.rs` controlla che nessuna ricerca allochi.

**Benchmark** (`benches/document.rs`, uno scheletro grande come la partitura pesante di ADR-0022:
1 000 battute, 20 strumenti, 30 righi, 40 voci; lotti da 64, istruzioni per chiamata): `BarId` →
indice ≈ 42, inizio della battuta ≈ 510 (indice più ricerca nella mappa delle misure tra 20
segmenti), voce per ID con il suo strumento ≈ 280.

#### Il contenuto delle voci

`src/event.rs`, `src/content.rs`, `src/marks.rs` e `src/validate.rs` (passo F1.09b, ADR-0024
§1–§4 e §9) riempiono le voci di musica. I segni sugli eventi, gli scostamenti di esecuzione e le
legature di portamento sono nella sezione seguente, dinamiche, forcelle e indicazioni di tempo in
quella dopo.

**Eventi.** Una voce ha un **blocco** per battuta, allineato all'elenco delle battute: un blocco è
vuoto (`None`, nessuna memoria usata) oppure un `Arc` di un vettore di eventi ordinati per
**offset** dall'inizio della battuta (gli eventi allo stesso offset restano nell'ordine in cui sono
stati inseriti). L'`Arc` serve alle istantanee (ADR-0022 §7): chi legge in background condivide i
blocchi, e una modifica copia solo il blocco che tocca. Un evento è un `Chord` (accordo) o un `Rest`
(pausa), con il suo `EventId` e il rigo su cui è disegnato (di norma il rigo di riferimento della
voce, qualunque rigo dello stesso strumento per le note che passano all'altro rigo; il builder lo
ricava in un solo punto, `DocumentBuilder::staff_of`). Un accordo ha
una o più `Note`, ognuna con il suo `NoteId`, la sua altezza con grafia in suoni reali e la sua
legatura di valore; le teste di nota restano ordinate per suono (Fa♯4 prima di Sol♭4, per lettera),
e una nota singola non costa nessuna allocazione propria.

**Figure.** Si salva la figura scritta: un `BaseValue` (dalla massima alla 1024ª) e fino a quattro
punti. La lunghezza in semibrevi è **ricavata**, mai salvata: `NoteValue::length` la costruisce con
degli scorrimenti di bit, `Voice::metric_duration` moltiplica il rapporto di ogni gruppo irregolare
che contiene l'evento. Salvare anche il numero vorrebbe dire due copie dello stesso fatto
(ADR-0003). Una **pausa di battuta intera** (`RestValue::WholeBar`) dura quanto dura la sua battuta
nella mappa delle misure, levare comprese, così un cambio di metro non può renderla sbagliata.

**Gruppi irregolari.** `Tuplet::new(3, 2, croma)` vuol dire "tre crome nel tempo di due". I gruppi
irregolari stanno in una tabella della loro voce, e ogni evento registra il gruppo più interno che
lo contiene; `parent` fa dell'annidamento una catena di al massimo quattro (con termini fino a 255
nulla può traboccare). Un gruppo irregolare può attraversare una stanghetta: la nota che starebbe a
cavallo diventa due note legate, entrambe del gruppo. Un gruppo incompleto è uno stato valido
(capita mentre si scrive).

**Legature di valore.** Una legatura di valore è un collegamento salvato sulla testa di nota da cui
parte: `Tie::To(nota)`, oppure `Tie::LetRing` per un laissez-vibrer. La nota di arrivo può stare in
un'altra voce dello stesso strumento e avere un'altra grafia, purché suoni uguale e venga dopo
nell'ordine di partitura (vedi "Ordine di partitura" più sotto).

**Chiavi e armature.** Non possono essere eventi di una voce: un rigo porta più voci, e una voce può
passare da un rigo all'altro. Ogni rigo ha la sua chiave iniziale e un elenco di cambi di chiave a
(battuta, offset); il documento ha la sua armatura iniziale (in suoni reali) e un elenco di cambi;
uno strumento può scostarsi dall'armatura da un punto in poi (`KeyOverride`: un'altra armatura,
"nessuna armatura" per i corni scritti senza, oppure di nuovo quella della partitura). `clef_at`,
`key_at`, `instrument_key_at` e `written_key_at` rispondono con una ricerca binaria; l'armatura
scritta di uno strumento traspositore si ricava dalla sua trasposizione (un clarinetto in Si♭ in Do
maggiore mostra Re maggiore).

```rust
// A triplet of eighths on beat 1, then a dotted quarter from 5/8 to the barline, tied to an
// eighth at the start of the next bar.
let eighth = NoteValue::plain(BaseValue::Eighth);
let triplet = builder.add_tuplet(voice, Tuplet::new(3, 2, eighth)?, None)?;
let g4 = Pitch::new(Step::G, Alteration::NATURAL, 4);
for i in 0..3 {
    // Offsets 0, 1/12 and 2/12 of a whole note.
    let offset = Duration::from_rational(Rational::new(i, 12)?);
    builder.add_chord(Placement::new(voice, bar0, offset).in_tuplet(triplet), eighth, &[g4])?;
}
let dotted_quarter = NoteValue::new(BaseValue::Quarter, 1)?;
let five_eighths = Duration::from_rational(Rational::new(5, 8)?);
let long = builder.add_chord(Placement::new(voice, bar0, five_eighths), dotted_quarter, &[g4])?;
let next = builder.add_chord(Placement::new(voice, bar1, Duration::ZERO), eighth, &[g4])?;
builder.set_tie(long.notes[0], Tie::To(next.notes[0]))?;
let document = builder.build()?;
// Derived, never stored: a dotted quarter lasts 3/8.
assert_eq!(document.metric_duration(long.event)?, Duration::from_rational(Rational::new(3, 8)?));
```

**Cosa controlla `build`.** Ogni metodo del builder controlla ciò che vede localmente prima di
creare qualcosa (battuta, voce, rigo e gruppo irregolare esistono e stanno insieme, gli offset non
sono negativi, l'annidamento è di al massimo quattro livelli). `Document::validate`, che `build`
esegue, controlla le regole che chiedono di più: due eventi di una voce non si sovrappongono dentro
una battuta (i vuoti vanno bene, e una battuta **troppo piena** resta valida: le sue ultime note
vanno semplicemente oltre la stanghetta), una pausa di battuta intera è da sola, e ogni legatura di
valore va allo stesso suono, più avanti, nello stesso strumento. La prima violazione torna come
`Violation` tipizzata, con l'evento o la testa di nota.

**Ricerche.** Un indice ricavato da `EventId` e `NoteId` a (voce, battuta) trova qualunque evento o
testa di nota: una ricerca hash, lo scorrimento delle voci, lo scorrimento di un blocco.
`events(voce, battuta)` dà un blocco, `metric_duration` ed `event_position` il tempo ricavato di un
evento, e `point_position` la posizione scritta di un qualunque `ScorePoint` (inizio della battuta
più scostamento), che `playback` usa per le regole di passata, le dinamiche e le forcelle. Nessuna
di queste alloca.

**Test.** `tests/voice_cases.rs` ha 16 casi scritti a mano, uno per ciascun caso di ADR-0024 §13 di
questo passo (accordo enarmonico, gruppi irregolari annidati con 1/12 e 1/30, gruppo incompleto,
gruppo a cavallo della stanghetta con la nota divisa e legata, battuta troppo piena, pausa di
battuta intera dopo una levare e un cambio di metro, legature di valore ammesse e vietate, cambi di
chiave a metà battuta, armature di un clarinetto in Si♭, di un corno senza armatura e di un violino
con un'eccezione, note sull'altro rigo, errori di posizionamento). `tests/voice_oracle.rs` confronta
voci casuali con gruppi irregolari annidati casuali con un oracolo che ha le sue frazioni `i128`:
ogni durata, e se `build` riesce o quale violazione riporta; un'altra proprietà confronta
`clef_at` con uno scorrimento lineare. Sei bug iniettati apposta (lunghezza sbagliata con due
punti, gruppo genitore ignorato, sovrapposizione con `<=`, ricerca della chiave sbagliata di un
punto, eventi allo stesso offset inseriti nell'ordine sbagliato, regola della pausa di battuta
allentata) sono stati tutti scoperti; quello dell'ordine di inserimento solo dall'oracolo.
`tests/voice_no_alloc.rs` controlla che nessuna ricerca allochi e che `validate` faccia una sola
allocazione.

**Benchmark** (`benches/voice.rs`, 200 battute × 10 voci, 10 000 eventi con terzine e accordi di
due note; istruzioni per chiamata): durata mentre si percorre un sistema ≈ 320, durata per ID
dell'evento ≈ 625, evento per ID ≈ 200, `clef_at` ≈ 470, `written_key_at` ≈ 555; `validate`
dell'intera partitura ≈ 5,5 milioni (≈ 550 per evento, circa 2 ms).

#### Segni sugli eventi e legature di portamento

`src/marking.rs` e `src/slur.rs` (prima parte del passo F1.09c, ADR-0024 §5–§7 e §10) aggiungono ciò
che è scritto **sugli** eventi, e le legature di portamento. Dinamiche, forcelle e indicazioni di
tempo sono nella sezione seguente.

**Abbellimenti.** Un accordo d'abbellimento è un accordo con un `Grace`: un'acciaccatura o
un'appoggiatura, messa **prima** dell'evento che orna (all'offset di quell'evento) oppure **dopo**
l'evento che segue (all'offset in cui quell'evento finisce: il *Nachschlag*, o le note di chiusura di
un trillo). Conserva la sua figura scritta (la croma che si disegna) ma la sua durata metrica è
**zero**, quindi non sposta mai gli eventi successivi; quanto tempo toglie ai vicini quando suona è
una regola di esecuzione (F1.13). Dato che ora più eventi possono stare allo stesso offset, un
frammento è ordinato per (offset, **slot**): prima gli abbellimenti `After` dell'evento che finisce
lì, poi gli abbellimenti `Before` dell'evento che comincia lì, poi quell'evento. Lo slot si ricava
dall'abbellimento, non si salva. Gli abbellimenti non possono stare in un gruppo irregolare
(`DocumentError::GraceInTuplet`).

**Articolazioni, ornamenti, corone, arpeggi.** Appartengono all'accordo, perché si disegnano una
volta per gambo: un `ArticulationSet` (un insieme di bit in un `u16`: accento, marcato, staccato,
staccatissimo, spiccato, tenuto, portato, stress, unstress, accento morbido; il portato è un segno a
sé, non staccato + tenuto), al massimo un `Ornament` (trillo con l'eventuale alterazione della nota
ausiliaria, gruppetto, gruppetto rovesciato, mordente e mordente superiore, con i nomi di SMuFL
perché quelli di MusicXML vengono spesso scambiati, tremolo su una nota con da 1 a 4 tagli), una
`Fermata` (corona breve, normale, lunga, molto lunga; anche su una pausa, così una pausa generale è
una pausa di battuta intera con la corona) e un `Arpeggio` (semplice, verso l'alto, verso il basso, o
la parentesi di "non arpeggiato"). Mettere su una pausa uno dei segni riservati agli accordi dà
`DocumentError::NotAChord`.

**Scostamenti di esecuzione.** Ogni testa di nota porta i suoi `PerformanceOffsets` al proprio
interno: `onset` e `length` come durate con segno in **tempo musicale** (una nota anticipata di un
sessantaquattresimo ha `onset = −1/64`, così il "feeling" segue ogni cambio di tempo) e `velocity`
come differenza con segno sulla scala a 16 bit di MIDI 2.0. Valgono zero per default e si salvano
esattamente come arrivano: i limiti (una nota prima dello zero, una lunghezza negativa, una velocity
fuori scala) li applica l'esecuzione al risultato, così non si perde nulla quando più avanti
cambiano le dinamiche scritte.

**Legature di portamento.** Uno `Slur` unisce un evento di partenza e uno di arrivo e sta nella
tabella del suo **strumento**, ordinata per ID, perché può unire due voci dello strumento (una frase
che passa da una mano all'altra del pianoforte). Le legature possono annidarsi e condividere gli
estremi. Un indice derivato risponde a "quali legature cominciano o finiscono su questo evento"
(`slurs_at`) con una sola ricerca nella tabella hash; fino a due legature per evento tiene gli ID al
proprio interno, quindi non costa un'allocazione per voce dell'indice.

**Ordine di partitura.** Con gli abbellimenti "dopo" non vuol più dire solo "in una posizione
successiva": un'acciaccatura e la sua nota principale cominciano nello stesso punto.
`Document::comes_before` confronta gli eventi per posizione, poi per slot, poi (dentro un frammento)
per il loro posto nel frammento; due eventi di voci diverse con la stessa posizione e lo stesso slot
sono simultanei. Le legature di valore e di portamento devono andare avanti in quest'ordine
(decisione del proprietario del 2026-11-02), così un'acciaccatura può essere legata, di portamento o
di valore, alla sua nota principale; per gli eventi senza abbellimenti la regola è la stessa di
prima.

```rust
// An acciaccatura slurred to an accented quarter with a trill; the quarter played a 64th early.
let quarter = NoteValue::plain(BaseValue::Quarter);
let main = builder.add_chord(Placement::new(voice, bar, Duration::ZERO), quarter, &[g4])?;
let grace = Grace { kind: GraceKind::Acciaccatura, attach: GraceAttach::Before };
let eighth = NoteValue::plain(BaseValue::Eighth);
let a4 = Pitch::new(Step::A, Alteration::NATURAL, 4);
let small = builder.add_grace_chord(Placement::new(voice, bar, Duration::ZERO), grace, eighth, &[a4])?;
builder.set_articulations(main.event, ArticulationSet::EMPTY.with(Articulation::Accent))?;
builder.set_ornament(main.event, Some(Ornament::Trill { auxiliary: None }))?;
let early = PerformanceOffsets { onset: Duration::from_rational(Rational::new(-1, 64)?), ..PerformanceOffsets::NONE };
builder.set_offsets(main.notes[0], early)?;
let slur = builder.add_slur(small.event, main.event, SlurPlacement::Auto)?;
let document = builder.build()?;
// The grace lasts zero and comes first in score order, although both start at the same point.
assert_eq!(document.metric_duration(small.event)?, Duration::ZERO);
assert!(document.comes_before(small.event, main.event)?);
assert_eq!(document.slurs_at(main.event), [slur]);
```

**Cosa aggiunge `validate`.** Regola 4: un abbellimento `Before` ha un evento principale al suo
offset nella sua voce e battuta, un abbellimento `After` sta esattamente dove finisce l'evento
principale precedente del suo frammento (anche più d'uno di fila); un abbellimento dentro un evento
principale viene segnalato come sovrapposizione. Regola 5: i due estremi di una legatura di
portamento esistono e appartengono al suo strumento, e l'arrivo viene dopo la partenza nell'ordine
di partitura. Le due regole girano nella stessa unica passata sui frammenti e non aggiungono
allocazioni.

**Test.** `tests/marking_cases.rs` ha 9 casi scritti a mano (andata e ritorno delle articolazioni e
il portato, abbellimenti di durata zero e il loro ordine per slot, un abbellimento rifiutato in un
gruppo irregolare, abbellimenti senza il loro evento principale, ornamenti con i limiti del tremolo e
corone sulle pause, scostamenti per testa di nota, legature che si annidano e passano da una voce
all'altra con l'indice, ordine di partitura con abbellimenti e voci simultanee, errori sulle legature
che non consumano ID). `tests/marking_oracle.rs` costruisce battute casuali di note principali e
abbellimenti con legature casuali e le confronta con un oracolo che conta in sedicesimi come semplici
interi: l'ordine del frammento, se `build` riesce, `comes_before` su ogni coppia, `slurs_at` su ogni
evento e la durata zero degli abbellimenti. Quattro errori introdotti apposta (slot scambiati, la
regola `After` spenta, lo spareggio dell'ordine di partitura dentro un frammento rovesciato, l'indice
che perde la terza legatura) sono stati tutti scoperti dall'oracolo. `tests/marking_no_alloc.rs`
controlla che nessuna ricerca allochi e che `validate` faccia ancora una sola allocazione.

**Benchmark** (`benches/marking.rs`, 200 battute × 10 voci, 12 000 eventi con un abbellimento prima
e dopo ogni battuta, 4 500 legature; istruzioni per chiamata): `slurs_at` ≈ 48, legatura per ID
≈ 640, `comes_before` ≈ 1 670; `validate` dell'intera partitura ≈ 13,8 milioni (≈ 1 150 per evento,
circa 4,5 ms). La regola 4 gira dentro la passata della regola 1 e ne riusa le durate già calcolate:
una passata separata aveva raddoppiato il costo di `validate`. Sulla partitura di `benches/voice.rs`,
che non ha abbellimenti né legature di portamento, `validate` è passato da ≈ 5,49 a ≈ 5,76 milioni
(+5%, circa 27 istruzioni per evento per i controlli nuovi); tutte le ricerche sono rimaste entro
±0,5%.

#### Dinamiche, forcelle e indicazioni di tempo

`src/dynamic.rs` e `src/tempo_mark.rs` (seconda parte del passo F1.09c, ADR-0024 §8 e §11)
aggiungono quanto forte e quanto veloce la musica è scritta. Entrambe sono **ancorate a una
posizione**: stanno in un `ScorePoint` (una battuta e un offset, nuovo in `src/marks.rs`), non su una
nota, così un *p* sotto una pausa o un cambio di tempo a metà di un accordo tenuto sono scrittura
normale, e seguono la loro battuta quando se ne inseriscono altre prima.

**Dinamiche.** Una `Dynamic` dice un `DynamicMark`: un livello della scala (`DynamicLevel`, da
*pppppp* a *ffffff*, ordinati dal piano al forte così che `Ord` risponda a "è più forte?"), uno degli
accenti e delle combinazioni (*sf*, *sfz*, *sffz*, *fz*, *rf*, *rfz*, *fp*, *sfp*, *sfpp*, *pf*,
*n*), oppure un testo libero (`OtherDynamic`, "subito p", con un livello facoltativo per
l'esecuzione). I nomi standard sono italiani in tutte le lingue e si disegnano, non si traducono; il
testo libero è dell'utente e non è mai vuoto (`DocumentError::EmptyText`). Ogni strumento tiene le
sue dinamiche in un elenco ordinato secondo la partitura. Un `DynamicPlacement` contiene due cose
distinte: l'**ambito** (tutto lo strumento, il caso normale, compresa la dinamica di un pianoforte
fra i due righi, oppure una sola voce, per i divisi) e il **rigo** su cui è disegnata, che non cambia
nulla nell'esecuzione. C'è al massimo una dinamica per ambito in un punto (`DuplicateMark`); una
dinamica di strumento e una di voce possono condividerlo. Qui niente è una velocity: l'esecuzione
(F1.13) ricava le velocity dalle dinamiche, e gli scostamenti di velocity delle note sono delta in
più, perciò un test controlla che aggiungere dinamiche non tocchi mai una nota.

**Forcelle.** Una `Hairpin` va da un punto d'inizio a un punto di fine **escluso**, con una
`HairpinShape` (crescendo o diminuendo, a cuneo o a testo, *al niente*). Il builder rifiuta una
forcella che non va in avanti (`HairpinNotForward`); `validate` (regola 6) rifiuta due forcelle dello
stesso ambito che si sovrappongono, con una sola passata sull'elenco dello strumento ordinato per
inizio, ricordando l'ultima fine per ambito. Toccarsi va bene ("cresc. fino a qui, dim. da qui"), e
così una dinamica dentro una forcella.

**Indicazioni di tempo** (scelta C5 = T2 di ADR-0024). Un `TempoMark` è ciò che si stampa, testo e/o
un cambio: `TempoMarkChange::Immediate(Metronome)` (un tempo, stampato o nascosto: uno nascosto è
l'automazione del tempo di chi usa la DAW) oppure `Gradual(GradualMark)` (verso un tempo, fino a un
punto di fine esplicito, con un eventuale salto iniziale a un tempo di partenza). La **mappa dei
tempi si ricava dalle indicazioni** e non si modifica mai direttamente, così la partitura non può
dire 120 e suonare 90. Le regole approvate dal proprietario (E1–E3): l'indicazione iniziale è un
campo del documento con il suo `TempoMarkId`, prende il primo ID del documento e deve fissare subito
un tempo (`InitialTempoNotImmediate`); un'indicazione di solo testo non cambia nulla nella mappa; un
cambio graduale finisce in un suo punto.

Come si ricava la mappa (`Document::walk_tempo_marks`, poi `TempoMap::from_changes`): le indicazioni
si leggono in ordine di partitura; un cambio graduale deve finire dopo l'inizio e nessun altro cambio
può cominciare al suo interno, giudicati entrambi in ordine di partitura, su ciò che vede l'utente
(`Violation::GradualTempoNotForward`, `Violation::TempoChangeInsideGradual`). Ogni punto diventa
l'inizio della sua battuta più l'offset, **fermato alla stanghetta** (decisione del proprietario del
2026-11-03): una battuta troppo piena è uno stato valido, e senza questo limite un'indicazione
all'offset 5/4 di una battuta in 4/4 finirebbe dopo un'indicazione all'inizio della battuta seguente.
Il limite mantiene l'ordine; due indicazioni possono allora cadere nella stessa posizione, e vince
quella che viene dopo nella partitura (l'altra resta scritta); un cambio graduale ridotto a niente
vale come cambio immediato al suo tempo d'arrivo. `add_tempo_mark` mette l'indicazione al suo
posto, ricava la mappa e, se qualcosa non va, la toglie di nuovo e ne restituisce l'ID: tutto o
niente, nessun ID consumato. `validate` (regola 7) fa lo stesso percorso
senza costruire la mappa, quindi non alloca nulla di più.

```rust
// "Andante ♩ = 60" at the start, a ritardando over bar 4 and "a tempo" at bar 5.
let quarter = Duration::from_rational(Rational::new(1, 4)?);
let andante_tempo = Tempo::new(quarter, Rational::from_integer(60)?)?;
let andante = TempoMark::immediate(Some("Andante"), Metronome::shown(andante_tempo))?;
let mut builder = DocumentBuilder::new(meter_map, andante, c_major)?;
let bars: Vec<BarId> = (0..8).map(|_| builder.add_bar()).collect::<Result<_, _>>()?;
let rit = GradualMark { from: None, to: Tempo::new(quarter, Rational::from_integer(40)?)?, end: ScorePoint::start_of(bars[5]) };
builder.add_tempo_mark(ScorePoint::start_of(bars[4]), TempoMark::new(Some("rit."), Some(TempoMarkChange::Gradual(rit)))?)?;
builder.add_tempo_mark(ScorePoint::start_of(bars[5]), TempoMark::immediate(Some("a tempo"), Metronome::hidden(andante_tempo))?)?;
// A p for the whole piano under the upper staff, and a crescendo over bar 2.
builder.add_dynamic(piano, ScorePoint::start_of(bars[0]), DynamicPlacement::instrument(upper), DynamicMark::Level(DynamicLevel::P))?;
builder.add_hairpin(piano, ScorePoint::start_of(bars[2]), ScorePoint::start_of(bars[3]), DynamicPlacement::instrument(upper), HairpinShape::CRESCENDO)?;
let document = builder.build()?;
// The tempo map is derived: 0 → ♩ = 60, 4 → rit. to ♩ = 40 until 5, 5 → ♩ = 60.
assert_eq!(document.tempo_map().changes().len(), 3);
```

**Test.** `tests/dynamic_cases.rs` (7 casi: l'ordine dei livelli, l'ordinamento e una dinamica per
ambito, i controlli di collocazione senza ID consumati, il testo libero, "una dinamica non tocca mai
gli scostamenti di una nota" di ADR-0024 §13, forcelle che si toccano, sovrapposizioni solo dentro un
ambito) e `tests/tempo_mark_cases.rs` (11 casi calcolati a mano: l'indicazione iniziale, le
indicazioni vuote, quelle di solo testo e nascoste, un ritardando con "a tempo", un tempo di
partenza, un cambio dentro un graduale rifiutato tutto o niente, cambi graduali che non vanno in
avanti, i punti, i metri, il limite alla stanghetta con "vince la successiva", un cambio graduale
ridotto a niente). `tests/tempo_mark_oracle.rs` confronta indicazioni e forcelle casuali su metri
casuali con un oracolo che conta in crome: se ogni indicazione è accettata e con quale errore, il
builder invariato dopo un rifiuto, la mappa ricavata e la prima sovrapposizione di forcelle che
`build` segnala. Sette bug iniettati (niente limite alla stanghetta, vince l'indicazione precedente,
un cambio graduale ridotto a niente tenuto, "dentro" con `<=`, forcelle che si toccano trattate come
sovrapposte, ambiti fusi, dinamiche duplicate ammesse) sono stati tutti scoperti, i primi sei anche
dall'oracolo. `tests/dynamic_no_alloc.rs` controlla che leggere gli elenchi, l'indicazione in vigore
in un punto e la mappa ricavata non allochino mai, e che `validate` faccia al massimo due
allocazioni.

**Memoria per nota** (scelta E7 del proprietario). `tests/memory.rs` costruisce con il builder vero
una partitura con la forma di quella pesante di `spikes/model/` (1 000 battute, 30 righi, 41 voci,
221 169 teste di nota; niente gruppi irregolari) e misura ciò che il documento trattiene con il nuovo
`net_bytes` di `orchestra-test-support`: **257 byte per nota** (56,9 MB), compresi eventi, indici
ricavati e scostamenti in linea. Il test fallisce oltre **285** (la misura più circa il 10%), così che
una struttura che cresce sia una decisione voluta. Da F1.11b parte 2b la partitura viene dal
generatore condiviso con i benchmark dell'editor; da F1.16 quel generatore è il preset "plain" di
`orchestra-test-scores` (ADR-0031), con lo stesso risultato.

**Benchmark** (`benches/dynamic.rs`; istruzioni): aggiungere un'indicazione di tempo vicino all'inizio
di 1 000 battute con 250 indicazioni, metà graduali, che ricava di nuovo tutta la mappa, ≈ 985 000
(circa 0,3 ms, dentro la stima di 0,6 ms di ADR-0024); l'indicazione in vigore in un punto ≈ 620;
`validate` di 200 battute × 10 strumenti con 8 000 eventi, 2 000 dinamiche e 2 000 forcelle ≈ 3,3
milioni. Rispetto alla prima parte di F1.09c tutti i benchmark del programma già esistenti sono
rimasti entro ±0,9%.

#### La forma: ritornelli e volte

`src/form.rs` (prima parte del passo F1.10b, ADR-0025 §2–§3) aggiunge la forma del brano: ciò che è
scritto una volta e che `orchestra-playback` (F1.12) **srotolerà** in ciò che si suona. Segni, salti,
ripetizioni di battuta e regole di passaggio sono nella sezione seguente.

**Sulle stanghette, nel documento.** Un `RepeatStart` (‖:) appartiene all'inizio di una battuta, un
`RepeatEnd` (:‖) alla sua fine, una `Volta` a una serie di battute intere (ADR-0025 F1): niente ha
un offset, quindi un passaggio suonato è sempre una serie di battute intere. Un ritornello a metà
di una battuta scritta si scrive dividendo la battuta in due battute irregolari, come ADR-0018
permette già. La forma appartiene al **documento** (`Document::form`), non a uno strumento: una
stanghetta di ritornello attraversa tutto il sistema.

**Passaggi.** Un `PassSet` è un insieme di passaggi 1–64 in un solo `u64` (il bit `k − 1` per il
passaggio `k`): appartenenza, unione, disgiunzione e "è esattamente 1..=n?" sono singole operazioni
sui bit. 64 è `MAX_PLAYS`, il massimo di esecuzioni di una sezione (F10).

**Ritornelli.** Una fine di ritornello porta `times`, il numero totale di esecuzioni (2 di default,
da 2 a 64). Una fine senza inizio torna all'inizio della partitura (F2); le sezioni ripetute non si
annidano né si sovrappongono mai (F3). Le **volte** formano gruppi: un gruppo comincia dalla volta
che contiene il passaggio 1, le volte seguenti vengono subito dopo con passaggi più alti, insieme
contengono esattamente 1..=n, sono almeno due, e **ogni volta tranne l'ultima finisce con una fine
di ritornello** della sezione ("1. :‖ 2. :‖ 3."; il proprietario ha corretto ADR-0025 su questo
punto durante l'implementazione). Con le volte, `times` deve valere 2 oppure n: una contraddizione
si rifiuta, non si ignora (decisione del proprietario del 2026-11-03).

**Cosa aggiunge `validate`.** La regola 8 unisce gli inizi e le fini di ritornello in ordine di
partitura e li accoppia: un inizio non deve trovarne un altro aperto; una fine senza un inizio
aperto va bene solo come prima fine della partitura, o come fine successiva di un gruppo di volte.
La regola 9 legge le volte una volta sola, le divide in gruppi e controlla ognuno. Nessuna delle due
alloca.

**Numeri di battuta** (`Document::bar_label`, ADR-0025 F9). Uno stile `BarNumbering` per documento:
`Continue` (il default: il numero è la battuta scritta), `SameAsFirstLettered` ("8a", "8b") e
`SameAsFirst` ("8", "8"). Il numero semplice viene dalla mappa delle misure con le sue battute non
contate e le ripartenze; gli altri due stili lo modificano sopra: le battute di una volta successiva
prendono i numeri delle battute contate della prima volta (proseguendo se la volta successiva è più
lunga: 8a | 8b 9b), le battute dopo un gruppo tornano indietro di quanto il gruppo aggiunge oltre la
sua volta più lunga, e una ripartenza della numerazione dentro un gruppo vince sullo stile. Le
battute contate di una volta si contano con due ricerche binarie nell'elenco delle battute non
contate, quindi un numero costa O(v log u) per le v volte che lo precedono.

```rust
// ‖: bars 1–7 [1. bar 8 :‖] [2. bar 9]: the first example of ADR-0025 §3.
builder.add_repeat_start(bars[0])?;
builder.add_volta(bars[7], bars[7], PassSet::range(1, 1)?, true, None)?;
builder.add_repeat_end(bars[7], 2)?;
builder.add_volta(bars[8], bars[8], PassSet::range(2, 2)?, false, None)?;
builder.set_bar_numbering(BarNumbering::SameAsFirstLettered);
let document = builder.build()?;
// The second volta is "8b", and the bar after it is 9 again.
let label = document.bar_label(bars[8])?.unwrap();
assert_eq!((label.number, label.letter()), (8, Some('b')));
assert_eq!(document.bar_label(bars[9])?.unwrap().number, 9);
```

**Test.** `tests/form_cases.rs` ha 12 casi scritti a mano: insiemi di passaggi, ritornelli
semplici, annidamento rifiutato, volte e "1.–3.", "1. :‖ 2. :‖ 3.", ogni regola delle volte, i
controlli del builder, e i numeri di battuta degli esempi di ADR-0025 nei tre stili, con volte
successive più lunghe, più gruppi, battute non contate e ripartenze. `tests/form_oracle.rs` genera
sezioni, volte e mutazioni casuali (metà dei casi validi, metà no) e le confronta con un oracolo che
ridice le regole e numera le battute **una per una** con un contatore, come farebbe un copista,
mentre la libreria calcola ogni numero da solo con degli spostamenti. L'oracolo ha trovato un caso
vero: una prima volta con tutte le battute non contate, dove la libreria usava il numero della
battuta stessa; ora le volte partono dalla prima battuta contata del gruppo. Nove bug iniettati
sono stati tutti scoperti, sette dall'oracolo fin dall'inizio e gli altri due dopo aver aggiunto le
mutazioni che li producono (un gruppo di una sola volta, un `times` contraddittorio).
`tests/form_no_alloc.rs` controlla che i numeri e gli elenchi della forma non allochino mai e che le
regole 8 e 9 non aggiungano allocazioni a `validate`.

**Benchmark** (`benches/form.rs`, 400 battute in 50 sezioni con 150 volte, molto più di una
partitura reale; istruzioni per chiamata): `bar_label` con `Continue` ≈ 112, con lo stile a lettere
≈ 13 800 per battute dopo 25–50 gruppi di volte (circa 275 per gruppo: una partitura reale ne ha
pochi), da ≈ 18 800 prima del conteggio con le ricerche binarie; `validate` della forma ≈ 178 000. Tutti i benchmark già
esistenti sono rimasti entro ±0,01% rispetto a `main`.

#### Segni, salti, ripetizioni di battuta e regole di passaggio

`src/jump.rs` e `src/bar_repeat.rs` (seconda parte del passo F1.10b, ADR-0025 §4 e §6–§7)
completano la forma.

**Segni e salti.** Un `Marker` è un segno o una coda all'inizio della sua battuta, oppure un Fine o
un "To Coda" alla sua fine (`MarkerKind::at_start`). Un `Jump`, alla fine della sua battuta, è la
terna che usano tutti i programmi di notazione, "vai a / suona fino a / continua da", in forma di
`JumpSpec`: `to` (l'inizio della partitura o un segno), `until` (un Fine o un "To Coda"), `then`
(la coda dopo un "To Coda"), più le due scelte di ADR-0025: `RepeatsAfterJump` (`Skip` di default:
ogni sezione ripetuta una volta, solo la sua ultima volta; `Play`) e `JumpFires` (`AfterRepeats` di
default: all'ultimo passaggio della sezione che contiene il salto; `OnPass(n)`). I segni si
indicano per **ID**, mai con un'etichetta, così un D.S.S. non può puntare al segno sbagliato.
`JumpSpec::da_capo()`, `dal_segno(segno)`, `.al_fine(fine)` e `.al_coda(to_coda, coda)` costruiscono
quelli usuali; un `text` sostituisce le parole ricavate per i salti scritti come testo libero
("D.C. senza ritornelli"), e ce l'hanno anche segni e volte. Al massimo un segno d'inizio, un segno
di fine e un salto per battuta.

**Ripetizioni di battuta** (`BarRepeat`): `count` battute da `first`, su un solo **rigo**, ripetono
le `span` battute precedenti (`BarRepeatSpan::One`, `Two`, `Four`); `count` è un multiplo positivo
dell'ampiezza. Le battute ripetute **non contengono eventi** su quel rigo: F1.12 suonerà le battute
d'origine, e una modifica dell'origine arriva a ogni ripetizione, perché non c'è nessuna copia.
**Regole di passaggio** (`PassRule`): un tratto di uno strumento o di una voce suonato solo nei
passaggi di un `PassSet` della sezione ripetuta che lo contiene ("tacet la 1ª volta" = {2}).

**Cosa aggiunge `validate`.** Regola 10: i bersagli sono del tipo giusto, il segno del "fino a" sta
fra il bersaglio e il salto in ordine di partitura (altrimenti il salto non si fermerebbe mai lì), e
`OnPass(n)` vale solo per un salto dentro una sezione ripetuta con almeno n esecuzioni. Regola 11:
una ripetizione di battuta ha le sue battute d'origine, le sue battute non contengono eventi sul suo
rigo, due dello stesso rigo non si sovrappongono, e nessuna marcatura di forma sta fra la sua prima
battuta d'origine e la sua ultima battuta ripetuta (altrimenti "le battute precedenti"
dipenderebbero dalla strada fatta); una regola di passaggio sta dentro una sola sezione ripetuta, i
suoi passaggi sono entro le esecuzioni della sezione, e due dello stesso ambito non si
sovrappongono. Entrambe hanno bisogno della "sezione ripetuta che contiene questa battuta":
`Document::form_sections` legge la forma una volta in un `FormSections` (le stanghette di
ritornello unite come la regola 8, una sezione allungata fino alle fini successive delle sue volte,
le volte raggruppate e legate alla loro sezione, che ne prende il numero di esecuzioni), e
`FormSections::repeated_at` trova la sezione la cui parte ripetuta (fino all'ultimo ritornello di
fine, `last_end`) contiene la battuta. La stessa struttura è quella che percorre `playback` (che usa
`last`, che comprende anche l'ultima volta), così le regole e il lettore sono sempre d'accordo sulle
sezioni; prima le calcolavano con due algoritmi diversi. I controlli la leggono solo quando c'è
qualcosa da controllare (una regola di passaggio, un salto a un dato passaggio), quindi la maggior
parte dei documenti non alloca nulla per essa.

```rust
// Segno at bar 2, a repeated chorus 2–4 with "To Coda" at the end of bar 3, D.S. al Coda at the
// end of bar 5, coda at bar 6: the jump is taken after the chorus's last pass, and the repeat is
// skipped after it (the classical convention, ADR-0025 F4).
let segno = builder.add_marker(bars[2], MarkerKind::Segno, None)?;
builder.add_repeat_start(bars[2])?;
let to_coda = builder.add_marker(bars[3], MarkerKind::ToCoda, None)?;
builder.add_repeat_end(bars[4], 2)?;
let coda = builder.add_marker(bars[6], MarkerKind::Coda, None)?;
builder.add_jump(bars[5], JumpSpec::dal_segno(segno).al_coda(to_coda, coda), None)?;
// Two bars of the piano's left hand repeated with the two-bar sign; the trumpet tacet the first
// time through the chorus.
builder.add_bar_repeat(lower_staff, bars[7], 2, BarRepeatSpan::Two)?;
builder.add_pass_rule(trumpet, ScorePoint::start_of(bars[2]), ScorePoint::start_of(bars[5]),
    DynamicScope::Instrument, PassSet::range(2, 2)?, Some("1st time tacet"))?;
let document = builder.build()?;
```

**Test.** `tests/jump_cases.rs` ha 11 casi scritti a mano: un D.S. al Coda intorno a un ritornello,
un D.C. al Fine con i ritornelli suonati e un testo libero, un salto a un passaggio scelto, due
segni, i tipi dei bersagli, il "fino a" fra bersaglio e salto, `OnPass` fuori da una sezione o oltre
le sue esecuzioni, i controlli del builder, ripetizioni di battuta sul rigo inferiore del pianoforte
con una sovrapposizione e un rigo non vuoto, l'origine e le marcature di forma di una ripetizione di
battuta, le regole di passaggio con le loro violazioni, e una sezione con "1. :‖ 2. :‖ 3." che
arriva alla sua seconda volta. `tests/jump_oracle.rs` costruisce una forma valida con segni, salti,
ripetizioni di battuta, regole di passaggio e note della mano sinistra casuali (ogni caso con solo
alcuni di questi, circa un terzo dei casi valido) e confronta `build` con un oracolo che ridice le
regole 10 e 11 su semplici interi. Dieci bug iniettati sono stati tutti scoperti, otto
dall'oracolo; all'inizio il generatore produceva quasi solo casi non validi (109 validi su 1 024,
pochissimi con salti), ed è stato orientato verso oggetti validi. `tests/form_no_alloc.rs` ora ha
anche segni, un salto e una ripetizione di battuta: leggerli non alloca mai, e `validate` fa ancora
una sola allocazione (il controllo delle regole di passaggio alloca un piccolo elenco di ambiti solo
quando uno strumento ha regole di passaggio).

**Benchmark** (`benches/form.rs`, stessa partitura): `validate` con un segno, un Fine e un D.S. al
Fine al passaggio 2 in ognuna delle 50 sezioni ≈ 933 000 istruzioni, circa 15 000 per salto per la
ricerca della sezione su una partitura molto oltre quelle reali; erano ≈ 1,96 milioni prima che la
ricerca si fermasse alla prima sezione dopo la battuta e calcolasse le esecuzioni una volta sola.

#### Modifiche, transazioni e undo

Dalla prima parte di F1.11b un documento esistente cambia solo attraverso un **`Editor`**
(ADR-0003 §4, ADR-0026): il documento, la sua unica cronologia di undo e la transazione in corso.
Quattro moduli nuovi:

- `edit`: le **modifiche elementari**, tre verbi su un unico enum di tipi di oggetto più le
  operazioni sulle battute e sul metro e i valori che il documento ha una volta sola:

  ```text
  Edit = Insert(Object) | Remove(ObjectRef) | Replace(Object)
       | InsertBars { at, ids, meter } | RemoveBars { at, count }
       | Meter(MeterEdit) | SetInitial(Initial)
  ```

  Applicare una modifica (`Document::apply_edit`, interna al crate) restituisce la sua **inversa
  esatta**: un `Insert` dà il `Remove` dello stesso ID, un `Remove` l'`Insert` dell'oggetto intero
  con il suo posto esatto, un `Replace` un `Replace` con il contenuto vecchio, `InsertBars` dà
  `RemoveBars` e viceversa. L'undo applica le inverse in ordine contrario, e ciò che restituisce è
  esattamente il redo.
- `change`: l'**insieme delle modifiche** (`ChangeSet`) che ogni transazione, undo e redo
  restituisce: le celle (voce, battuta) i cui eventi sono cambiati, gli oggetti inseriti, tolti e
  sostituiti (battute comprese), la prima battuta da cui la mappa delle misure può rispondere
  diversamente, la prima posizione da cui la mappa dei tempi è diversa, se la forma è cambiata e (da
  F1.13c, ADR-0027 §14 H11) gli strumenti le cui dinamiche o forcelle sono cambiate. Ogni modifica
  registra le proprie voci, quindi nessuna notifica può essere dimenticata; gli elenchi
  si ordinano e si ripuliscono dai doppioni una volta sola alla fine. "La forma è cambiata" vuol
  dire che lo srotolamento va ricalcolato: un segno della forma (`ObjectRef::is_form_marking`,
  l'unico elenco di quei segni, letto anche dalla verifica locale) oppure una battuta o lo stile di
  numerazione, che cambiano le battute suonate senza essere segni di cui la verifica locale
  controlla le regole.
- `editor`: `Editor::transact` esegue una chiusura come **una transazione = un passo di undo**; se
  la chiusura restituisce un errore, ogni modifica che ha applicato viene annullata. La mappa dei
  tempi si ricava di nuovo una volta sola, alla fine, e solo se è cambiata un'indicazione di tempo o
  l'inizio di una battuta; se fallisce, anche la transazione viene annullata. La cronologia è
  **lineare** e limitata in **memoria** (`DEFAULT_HISTORY_LIMIT`, 128 MB, l'ultimo passo sempre
  tenuto), e il documento ha ora un numero di **revisione**. Da F2.22c1 l'editor tiene anche uno
  **stato della cronologia** (`Editor::history_state`): ogni transazione confermata prende un numero
  nuovo, mai usato prima, e ogni passo conservato ricorda lo stato a cui porta (`Step::target`),
  così un annulla restituisce lo stato di prima del passo e un ripristina quello di dopo. Stati
  uguali vogliono dire lo stesso contenuto raggiunto attraverso la cronologia; il progetto li
  confronta per sapere se ci sono modifiche non salvate (ADR-0050, precisazione di DG5).
- `editor_tests` (solo test, vedi sotto).

```rust
let mut editor = Editor::new(document);
// One transaction = one step of undo. `?` on a refused edit reverts the whole transaction.
let changes = editor.transact(|tx| {
    tx.apply(Edit::Remove(ObjectRef::Event(grace)))?;
    tx.apply(Edit::Remove(ObjectRef::Slur(slur)))
})?;
assert_eq!(changes.removed().len(), 2);
editor.undo()?;   // both come back, with the same IDs and in the same places
editor.redo()?;   // and go again
```

**Che cosa controlla una modifica.** La struttura: il contenitore giusto, elenchi ordinati, indici
derivati allineati, ID unici e già distribuiti dal contatore (un ID non ancora distribuito
entrerebbe in collisione con un oggetto futuro). Gli invarianti musicali (niente sovrapposizioni in
una voce, legature di valore alla stessa altezza, una forma valida) sono compito dei comandi, nella
seconda parte. Ne segue una regola: **un inserimento controlla solo ciò che nessun'altra modifica
può togliere**. Le battute si possono togliere solo quando nulla vi fa riferimento
(`BarsNotEmpty`), i gruppi irregolari solo quando nessun evento li usa (`TupletInUse`); una legatura
di portamento invece non controlla che i suoi eventi esistano, né un salto che esistano i suoi segni,
perché una modifica successiva della stessa transazione può averli tolti, e allora l'undo
fallirebbe.

**Un documento senza battute** (F2.12a5b). La mappa dei metri sposta le sue voci quando si
inseriscono battute, quindi un inserimento in un documento senza battute spingerebbe il metro
iniziale oltre l'ultima battuta nuova (la regola 13 della validazione lo vieta). `InsertBars` in un
documento così tiene allora solo le voci dello span e il metro iniziale, rifiutando uno span la cui
prima battuta ha un altro metro (`BarSpanMismatch`), e `RemoveBars` di tutte le battute (lo fa solo
l'annulla) restituisce il metro della prima battuta come metro iniziale: i due restano inversi
esatti.

**Ordini che non dipendono dalla storia.** Dove un elenco può avere più oggetti nello stesso punto
(dinamiche, forcelle, volte, ripetizioni di battuta, regole di passaggio) sono ordinati per (punto,
ID), e l'indice "legature su un evento" per ID: togliere un oggetto e reinserirlo dà un elenco
identico. Gli eventi sono l'eccezione, perché nello stesso (offset, slot) il loro ordine è musicale
(abbellimenti in fila): un evento tolto ricorda il suo posto nel blocco (`Chunk::remove` e
`Chunk::insert_at`). Un blocco svuotato torna a "nessuna allocazione", quindi risulta uguale a un
blocco che non ha mai contenuto nulla. `Document::same_content` confronta due documenti ignorando il
contatore degli ID e la revisione, che crescono soltanto; `Document::indices_are_consistent`
ricostruisce ogni indice derivato e confronta.

**Test** (`src/editor_tests.rs`, dentro il crate perché i costruttori degli oggetti sono interni):
nove casi scritti a mano (abbellimenti di nuovo nel loro ordine dopo un undo, una transazione fallita,
una transazione vuota, gli insiemi delle modifiche delle due mappe, battute occupate, ID mai
distribuiti, la cronologia limitata e lineare, rifiuti strutturali) e un test di proprietà: un
documento ricco (ogni tipo di oggetto) riceve transazioni casuali di modifiche casuali, molte
rifiutate, alternate a undo e redo, contro un modello fatto di una fotografia per ogni passo della
cronologia; dopo ogni passo gli indici devono coincidere con una ricostruzione da zero e la mappa
dei tempi con le indicazioni. Il test ha scoperto subito che una transazione può fallire anche alla
fine, quando un'indicazione di tempo spostata finisce dentro un cambio graduale: ora il modello lo
prevede. Cinque bug iniettati (undo nell'ordine sbagliato, indice delle teste di nota lasciato
indietro da una sostituzione, voce dell'indice delle legature lasciata indietro, nessun blocco per
le battute nuove, un evento tolto che dimentica il suo posto) sono stati tutti presi; il secondo solo
dopo che il generatore ha imparato a cambiare le teste di nota di un accordo. I benchmark dell'editor
sono arrivati con la parte 2b (vedi sotto).

#### Comandi, gesti e verifica locale

Da F1.11b parte 2a il documento si cambia con i **comandi** (modulo `command`, ADR-0026 §1, §4, §6
e le precisazioni di §11): un `Command` dice *che cosa* vuole l'utente, come dato, e si espande in
modifiche elementari dentro una transazione. La cronologia tiene le inverse delle modifiche, mai il
comando, quindi il redo non riesegue mai un comando e non distribuisce mai ID nuovi.

```rust
let mut editor = Editor::new(document);
// One command = one step of undo.
let changes = editor.execute(&Command::EnterEvent(NewEvent {
    at: Placement::new(flute, bar_4, quarter * 3),
    body: NewBody::Chord { value: dotted_half, pitches: vec![g4], grace: None },
}))?;
// A dotted half from the last beat of a 4/4 bar: a quarter tied to a half in the next bar.
// Several commands in one step (a paste):
editor.transact(|tx| {
    tx.execute(&Command::DeleteEvent(a))?;
    tx.execute(&Command::DeleteEvent(b))
})?;
```

I comandi della parte 2a:

- `EnterEvent(NewEvent)`: un accordo, un abbellimento o una pausa, **solo nello spazio libero** (V2:
  sopra un altro evento è rifiutato). Se attraversa la stanghetta diventa una **catena di note
  legate** (V3): si taglia a ogni stanghetta, ogni pezzo si scrive con le figure più lunghe per
  prime (al massimo due punti: cinque crome sono una minima e una croma), le teste di un accordo si
  legano altezza per altezza; una pausa diventa più pause. Oltre la fine di una battuta **libera**
  la battuta invece si allunga (V5). Una nota di gruppo irregolare a cavallo
  della stanghetta era rifiutata (V4) fino a F1.11c parte 2a, che la divide dentro il suo gruppo
  (vedi sotto). Rifiutati: oltre l'ultima battuta (W3), una durata che nessuna figura può scrivere
  (`NotWritable`).
- `DeleteEvent(EventId)`: lascia un **buco** (V6: non si scrive nessuna pausa, la riempie
  l'incisione, come le pause implicite di Dorico), e porta via con sé gli abbellimenti che ornano
  l'evento, le legature di portamento su di lui e i gruppi irregolari rimasti vuoti; le legature di
  valore che arrivano a lui diventano `Tie::None`.
- `ChangeEvent { event, change }`: un aspetto per ogni variante di `EventChange` (spostamento,
  figura, altezza, aggiungere o togliere una testa di nota, legatura di valore, articolazioni,
  ornamento, corona, arpeggio, scostamenti di esecuzione, rigo). Lo spostamento porta con sé gli
  abbellimenti e **non divide mai** (W1: oltre la stanghetta la battuta diventa troppo piena, uno
  stato valido); una nuova altezza cambia **tutta la catena di note legate** (W2); togliere l'ultima
  testa di nota cancella l'evento.
- `InsertBars { at, count }`: battute vuote con il metro, la chiave, l'armatura e il tempo in vigore
  prima di loro; gli intervalli a cavallo del punto si allungano; fra due volte di un gruppo le
  battute nuove entrano nella precedente (X11, parte 2b). Rifiutato dalla prima battuta d'origine di
  una ripetizione di battuta fino alla sua fine (W6).
- `DeleteBars { at, count }`: gli eventi se ne vanno (come con `DeleteEvent`), le dinamiche anche;
  il metro, la chiave, l'armatura e il tempo in vigore per ultimi dentro le battute passano alla
  prima battuta dopo (all'inizio della partitura diventano i valori iniziali); forcelle, regole di
  passaggio, volte, ripetizioni di battuta e cambi di tempo graduali si **accorciano** (W4: se le
  battute cancellate aprono la partitura nel mezzo di un cambio graduale, la partitura parte dal
  tempo d'arrivo del cambio, perché un cambio graduale non può aprire la partitura); poi una
  **cascata** (W5) ripete i controlli della forma di `validate` e cancella la marcatura che ciascuno
  indica, finché la forma è valida. Resta sempre almeno una battuta.

**Comandi atomici.** Un comando che fallisce viene annullato subito, anche dentro una transazione
più grande: l'editor ricorda dove cominciano le sue modifiche e ne applica le inverse
(`Editor::execute_open`).

**La verifica locale** (`Document::check_cells`, in `validate.rs`). I comandi sugli eventi non
controllano le regole musicali una per una: emettono le loro modifiche e poi l'editor controlla,
**solo sulle celle (voce, battuta) toccate dal comando**, le regole di `validate` che un cambio di
eventi può rompere: nessuna sovrapposizione, la pausa di battuta intera da sola, abbellimenti con il
loro evento principale, le legature di valore che partono da lì e quelle che vi **arrivano**, le
legature di portamento su quegli eventi, nessun evento sotto una ripetizione di battuta. Per questo
inserire una nota sopra un'altra fallisce con `Violation::Overlap`. Per trovare le legature in
arrivo senza scorrere tutto lo strumento, il documento ha un nuovo **indice inverso delle legature
di valore** (`tie_index`, arrivo → partenze, con `Document::ties_into`), tenuto aggiornato da ogni
modifica come l'indice delle legature di portamento. Le sue voci sono un `IdRefs<T>`, il piccolo
insieme ordinato (due ID in linea) che l'indice delle legature di portamento usava già, ora generico
in `id.rs`. Per controllare le regole di un blocco, `validate` è stato diviso: `check_chunk`
controlla una cella, e `validate` la chiama per ogni cella.

**Gesti** (un trascinamento, ADR-0026 §4):

```rust
editor.begin_gesture()?;
for offset in mouse_positions {
    // Each update is applied live and returns its own change set, for the views.
    let live = editor.update_gesture(&Command::ChangeEvent {
        event: note,
        change: EventChange::Move { bar, offset },
    })?;
}
editor.end_gesture()?;     // the whole drag is one step of undo
// or: editor.cancel_gesture()?;  (Esc) back to the state before the drag
```

Mentre un gesto è aperto `transact`, `execute`, `undo` e `redo` sono rifiutati con
`CommandError::GestureOpen`. **Compattazione:** l'inversa di un `Replace` di un oggetto già
sostituito nello stesso gesto viene scartata, quindi un trascinamento di 200 passi tiene un solo
valore vecchio (misurato: meno di 1 KB di cronologia). Un passo rifiutato si annulla da solo e il
gesto resta aperto; la mappa dei tempi si ricalcola dopo ogni passo che la sposta.

**Test** (`src/command_tests.rs`): diciannove casi scritti a mano, uno per ogni regola qui sopra, e un
test di proprietà: sequenze casuali di comandi casuali sul documento ricco di `editor_tests`, con
undo e redo; dopo **ogni** comando deve passare il `validate` completo e gli indici devono coincidere
con una ricostruzione, un comando rifiutato non deve cambiare nulla, e annullare tutto deve ridare
l'originale. In un'esecuzione (proptest sceglie casi nuovi ogni volta): 892 comandi eseguiti e 332 rifiutati,
con 13 tipi di rifiuto diversi. Sette bug iniettati (legature verso una nota cancellata non tolte, niente
compattazione, chiave non trasportata, niente cascata, la verifica locale che salta le legature di
portamento o quelle in arrivo, abbellimenti non cancellati, il tempo sbagliato
all'inizio dopo un accelerando tagliato) sono stati tutti presi.

#### Comandi su marcature, forma e gruppi irregolari

F1.11b parte 2b completa i comandi di ADR-0026 §9 (modulo `mark_command`, con le precisazioni
X1–X11 di ADR-0026 §11, approvate dal proprietario il 2026-11-05). Una marcatura si descrive con una
**`MarkSpec`**: che cosa è e dove sta, **senza ID**. L'ID di una marcatura nuova viene dal contatore
del documento, e una marcatura cambiata tiene il suo, così la stessa descrizione serve sia per
aggiungere sia per cambiare, e nessuno costruisce un oggetto con un ID scelto da sé.

```rust
// A dynamic: described without an ID; the ID comes from the counter.
let changes = editor.execute(&Command::AddMark(MarkSpec::Dynamic {
    instrument: piano,
    at: ScorePoint::start_of(bar_3),
    placement: DynamicPlacement::instrument(lower_staff),
    mark: DynamicMark::Level(DynamicLevel::F),
}))?;
let dynamic = changes.inserted()[0];
// Moved to bar 4: same ID, same kind, the whole new description (X5).
editor.execute(&Command::ChangeMark { mark: dynamic, to: forte_at_bar_4 })?;
// Removed; the form markings it leaves invalid would go in cascade (X2).
editor.execute(&Command::RemoveMark(dynamic))?;
// A first and a second ending, with the end repeat the first one lacks (X1).
editor.execute(&Command::AddVoltas(vec![first_ending, second_ending]))?;
```

I comandi nuovi:

- `AddMark(MarkSpec)`, `ChangeMark { mark, to }`, `RemoveMark(ObjectRef)`: ogni marcatura (legature
  di portamento, dinamiche, forcelle, indicazioni di tempo, cambi di chiave e di armatura, armature
  di uno strumento) e ogni marcatura di forma (stanghette di ritornello, volte, segni, salti,
  ripetizioni di battuta, regole di passaggio). **Aggiungere, spostare e cambiare non cancellano
  mai nulla** (X3): un risultato che viola una regola è rifiutato con la violazione tipizzata (una
  forcella sovrapposta a un'altra dello stesso ambito, un tempo dentro un cambio graduale, un salto
  senza il suo segno, una ripetizione di battuta su battute che contengono musica, X4). Un cambio
  tiene l'ID e il **tipo** (X5: una dinamica non può diventare una forcella, `MarkKindMismatch`); un
  trascinamento lo manda dentro un gesto, e la compattazione tiene un solo valore vecchio.
  **Togliere** cancella in **cascata** le marcature di forma rese non valide (X2, come per la
  cancellazione di battute): togliere il segno porta via il D.S., nello stesso passo. Eventi, gruppi
  irregolari, battute e valori iniziali non sono marcature (`NotAMark`): hanno comandi propri.
- `AddRepeat { start, end, times }` e `AddVoltas(Vec<NewVolta>)` (X1): una volta da sola non è mai
  valida (un gruppo ne ha almeno due, con il ritornello di fine della sezione), quindi le volte si
  aggiungono **un gruppo intero alla volta**, insieme ai ritornelli di fine che mancano al gruppo
  (con il numero di esecuzioni del gruppo), e una sezione ripetuta con le sue due stanghette.
- `AddTuplet`, `ChangeTuplet`, `RemoveTuplet` (X7): un gruppo irregolare si aggiunge **vuoto** (un
  gruppo incompleto è uno stato valido) e si riempie con `EnterEvent`; cambiarne il rapporto o
  l'aspetto lo sostituisce **sul posto** (il nuovo percorso di modifica
  `Document::replace_tuplet_in_place`, che nomina le celle dei suoi eventi perché le loro durate
  cambiano, così la verifica locale rifiuta un rapporto che li fa sovrapporre); toglierlo porta via
  gli eventi che contiene e i gruppi annidati.
- `SetInitial(Initial)` (X8): il tempo iniziale (immediato), l'armatura, la chiave di un rigo, lo
  stile di numerazione; si impostano, non si tolgono. Un'armatura o una chiave nuova **non cambia
  nessuna altezza** (X6): le altezze sono scritte come suonano, con la loro grafia, e ritrascriverle
  sarà un comando a parte.
- `SetBarGrouping`, `SetUncounted`, `SetNumberingRestart` (X9): i dati per battuta che non spostano
  le stanghette. Battute irregolari e libere e cambi di metro, che le spostano, arrivano con F1.11c.

**Fra due volte (X11).** Il test di proprietà ha trovato che `InsertBars` (parte 2a) metteva le
battute nuove fra una prima e una seconda volta, fuori da entrambe, rendendo il gruppo non valido:
nessun intervallo copre quel punto. Il proprietario ha scelto che le battute nuove **entrino nella
volta precedente**, e il ritornello che la chiudeva si sposta alla fine dell'ultima battuta nuova.

**La verifica locale, seconda metà** (`Document::check_objects`, X10). Dopo ogni comando tranne quelli
sulle battute e `RemoveMark` (che rispettano le regole per costruzione o con la cascata),
`command::check` esegue `check_cells` sulle celle e `check_objects` sulle marcature che il comando ha
inserito o sostituito: le estremità di una legatura di portamento, le forcelle del suo strumento, il
passaggio sulle indicazioni di tempo una volta se ne è cambiata una, i controlli della forma una
volta se è cambiata una marcatura di forma. Senza di essa un tempo dentro un cambio graduale
fallirebbe solo quando la transazione ricava la mappa dei tempi alla fine, portando con sé i comandi
buoni della stessa transazione.

**Test** (`src/mark_command_tests.rs`): sedici casi scritti a mano, uno per ogni decisione X1–X11, e
il test di proprietà di `command_tests`, che ora sceglie fra 21 tipi di comando (12 nuovi: marcature
aggiunte, spostate e tolte, legature di portamento, tempi, ritornelli, gruppi di volte, segni, salti,
ripetizioni di battuta, gruppi irregolari, chiavi, armature, dati per battuta). Dopo la correzione di
X11 sono passate 12 000 sequenze casuali. Sette bug iniettati (niente controllo delle forcelle, niente
cascata alla rimozione, celle del gruppo irregolare non nominate, ritornello di fine del gruppo di
volte non aggiunto, ritornello non spostato da X11, niente controllo della forma, niente controllo
del tempo) sono stati tutti presi; l'ultimo solo dopo aver aggiunto un test di un tempo rifiutato
dentro una transazione più grande.

#### Benchmark dell'editor e memoria della cronologia

Le partiture normale e pesante (100 battute × 10 righi, 1 000 battute × 30 righi) sono generate dal
preset "plain" di `orchestra-test-scores` (ADR-0031; fino a F1.16 `tests/common/score.rs`, incluso
con `#[path]`), usato da `tests/memory.rs` (che misura gli stessi 257
byte per nota di prima), `tests/history_memory.rs` e `benches/editor.rs`; uno **strumento di
lavoro** vuoto e facoltativo in fondo riceve le note che i benchmark inseriscono. `benches/editor.rs`
conta le istruzioni sulle due partiture (partitura pesante; lotti da 64 divisi per 64): inserire una
nota dall'inizio alla fine ≈ 8 700, aggiungere una dinamica ≈ 5 200, annullare un incolla di 200 note
≈ 385 000, inserire una battuta ≈ 132 000, cancellarne una ≈ 978 000 (con taglio, trasporto e
cascata), un passo di un gesto da 1 000 passi ≈ 14 500. La preparazione controlla che ogni comando
di un lotto riesca, così nessun rifiuto viene misurato per sbaglio. Tutto è molto sotto 1 ms per una
nota e i 16 ms di ADR-0007.

`tests/history_memory.rs` misura la memoria che un passo della cronologia trattiene davvero: un
editor con limite 0 tiene solo l'ultimo passo, e riportarlo al suo documento libera esattamente la
cronologia. La prima esecuzione ha trovato che i passi tenevano la capacità in più dei loro vettori
(un incolla di 200 note tratteneva 53 kB per una stima di 42 kB): ora `Step::undoing` li stringe, e la
stima è esatta, a parte i testi che non conta:

```text
step                                         estimate     measured
one small edit (overhead)                         208          336
one note entered                                  208          336
200 notes pasted                                41600        41728
1 000-update gesture                              208          336
100 bars of the heavy score deleted           4567688      4567896
```

La differenza di 128 byte è il contenitore della cronologia stessa. Il test fallisce se la stima
scende sotto il 90% della misura, così il limite di 128 MB resta onesto.

#### Cambi di metro e battute irregolari (KeepBars)

F1.11c parte 1 aggiunge i comandi che cambiano la lunghezza delle battute (modulo `meter_command`,
ADR-0026 §7 con le precisazioni Y1–Y7 di §11, approvate dal proprietario il 2026-11-05):
`ChangeMeter { bar, change, mode }` imposta un cambio di metro, o lo toglie con `None` (mai alla
battuta 0), e `SetIrregularBar { bar, irregular, mode }` rende una battuta più lunga o più corta,
una levata o una battuta libera, o di nuovo regolare. Entrambi prendono un **`MeterMode`**, che dice
cosa succede alla musica già scritta. Questa parte realizza **`KeepBars`**: ogni battuta tiene i suoi
eventi, le marcature e le marcature di forma ai loro offset, cambiano solo le lunghezze, e la musica
dopo il cambio si sposta nel tempo. `Rewrite`, il default che offrirà l'interfaccia (la musica resta
dove suona e si spostano le stanghette), arriva nella parte 2; per questo `MeterMode` è
`#[non_exhaustive]`.

```rust
// A 3/4 from bar 9: the bars keep their music, the bars after them move in time.
editor.execute(&Command::ChangeMeter {
    bar: bar_9,
    change: Some(MeterChange::new(Meter::new(&[3], 4)?)),
    mode: MeterMode::KeepBars,
})?;
// The first bar becomes a pickup of one quarter.
editor.execute(&Command::SetIrregularBar {
    bar: first_bar,
    irregular: Some(IrregularBar { length: quarter, kind: BarKind::AlignEnd }),
    mode: MeterMode::KeepBars,
})?;
```

Cosa fa il comando oltre alla modifica della mappa dei metri:

- **Y3**: i raggruppamenti per battuta della sezione che non tornano più con il nuovo metro si tolgono
  nello stesso passo (descrivevano come si contava il metro vecchio); una battuta libera perde il suo
  raggruppamento.
- **Y4**: una levata più lunga del nuovo metro, o un raggruppamento della sezione che non torna, è
  rifiutato con l'errore della mappa (`PickupLongerThanMeter`, `GroupingLengthMismatch`).
- **Y5**: dentro una ripetizione di battuta il cambio è rifiutato (`InsideBarRepeat`), perché una
  battuta ripetuta avrebbe una lunghezza diversa dalla sua origine; un cambio di metro proprio alla
  prima battuta d'origine cambia allo stesso modo tutte le battute dell'intervallo ed è accettato.
- **Y7**: una battuta accorciata può diventare troppo piena (valido, ADR-0022 §4), ma se una nota
  oltre la nuova stanghetta è legata (di valore o di portamento) alla battuta dopo, la sua legatura
  non va più in avanti nell'ordine della partitura, che è per posizione (ADR-0024): il cambio è
  rifiutato con `TieNotForward` o `SlurNotForward`. Il test di proprietà ha trovato il caso; il
  proprietario ha scelto il rifiuto. La verifica (`check_overfull`) guarda l'ultimo evento di ogni
  chunk delle battute cambiate ed esegue la verifica locale solo sulle celle troppo piene.

Le indicazioni di tempo oltre una stanghetta accorciata non chiedono nulla: la mappa dei tempi le
limita già alla loro stanghetta (F1.09c).

**Y8, una correzione di `InsertBars`.** Il test di proprietà ha trovato anche che una regola di
passaggio che finisce proprio all'inizio della battuta *i* (la fine è esclusiva) si allungava sulle
battute inserite prima della *i*, e poteva uscire dalla sua sezione ripetuta. Il proprietario ha
scelto che una fine che cade proprio sul punto d'inserimento non lo copra: forcelle, regole di
passaggio e cambi di tempo graduali che finiscono lì continuano a finire prima delle battute nuove,
ancorati all'inizio della prima.

**Test** (`src/meter_command_tests.rs`): otto casi scritti a mano (la musica che si sposta, un cambio
tolto, i raggruppamenti che non tornano, le contraddizioni, la ripetizione di battuta, battute
irregolari e libere, la legatura di Y7, le fini di Y8) e due nuovi tipi di comando nel test di proprietà (23 in
tutto; 12 000 sequenze passate). Sei bug iniettati (niente verifica Y7, raggruppamenti vecchi
tenuti, niente controllo delle ripetizioni di battuta, prima battuta d'origine rifiutata, battuta
libera che tiene il raggruppamento, niente Y8) sono stati tutti presi. **Benchmark** (`benches/editor.rs`,
partitura pesante): un 3/4 alla battuta di mezzo ≈ 5,7 milioni di istruzioni (la sua sezione di 60
battute diventa troppo piena in ogni voce e viene verificata), una battuta di due quarti ≈ 122 000:
al più qualche millisecondo, sotto i 16 ms di ADR-0007.

#### Note di gruppo irregolare a cavallo della stanghetta

Da F1.11c parte 2a (ADR-0026 §11 Z3–Z5) una nota di gruppo irregolare che scavalca la stanghetta non è
più rifiutata (V4 cade): si divide in note legate che **restano nello stesso gruppo irregolare**, come
prescrive ADR-0024 (C4) e come fa Dorico ("spans barline"). Il tratto che resta in ogni battuta si
riporta ai valori scritti del gruppo, dividendolo per il prodotto dei rapporti della sua catena di
gruppi (annidati compresi), e si scrive con i valori più lunghi prima, come fuori da un gruppo (V3). Un
tratto che nessuna figura con al più due punti può scrivere è rifiutato (`NotWritable`); l'errore
`TupletAcrossBarline` non esiste più.

```rust
// A triplet eighth (1/12 in the bar) entered 1/24 before the barline:
editor.execute(&Command::EnterEvent(NewEvent {
    at: Placement::new(voice, bar_1, Duration::from_rational(Rational::new(23, 24)?))
        .in_tuplet(triplet),
    body: NewBody::Rest(RestValue::Value(NoteValue::plain(BaseValue::Eighth))),
}))?;
// Now two triplet sixteenths: 1/24 before the barline, 1/24 after it, both in the triplet.
```

Lo fa una sola funzione (`command::split_values`, con `tuplet_ratio`), condivisa adesso da `EnterEvent`
e nella parte 2b dal cambio di metro che riscrive la musica (Z5). **Test** (`src/command_tests.rs`): tre
casi scritti a mano (una nota di terzina a cavallo, un tratto di due figure distanziate secondo il
rapporto, una terzina annidata in una quintina), il vecchio caso di rifiuto diventato un caso
`NotWritable`, e il test di proprietà che ora inserisce note dentro i gruppi irregolari. Due bug
iniettati (il tratto non diviso per il rapporto, le figure di un tratto non distanziate secondo il
rapporto) sono stati presi, il secondo solo dal caso scritto apposta: un buco fra due figure è uno
stato valido, quindi `validate` non può vederlo.

**Le catene di note legate, in un solo modulo** (`src/chain.rs`). Tre comandi scrivono una durata
come catena di eventi legati: l'inserimento di una nota a cavallo di una stanghetta, la riscrittura
delle battute di un cambio di metro, e uno spostamento o un ridimensionamento dal lato DAW oltre la
soglia. Condividono tre piccole funzioni invece di tre copie degli stessi cicli: `push_parts` scrive
un tratto di battuta con le figure più lunghe prima, scalate dal rapporto del gruppo irregolare;
`chain_ids` assegna gli ID di ogni parte, tenendo quelli che il chiamante ha già (nessuno per una
nota nuova, quelli dell'evento per la prima parte di un evento riscritto, quelli della vecchia
catena per uno spostamento DAW) e prendendone di nuovi in un ordine fisso, così lo stesso comando
produce sempre gli stessi ID; `tie_to_next` lega la `k`-esima testa di nota di una parte alla
`k`-esima della successiva, o dà all'ultima parte la legatura con cui finiva la catena. Gli
oggetti che i comandi spostano o accorciano (forcelle, regole di passata, volte, ritornelli,
marker, salti, ripetizioni di battuta, legature di portamento, segni, indicazioni di tempo
graduali) hanno piccoli metodi `with_…` (`with_points`, `with_bars`, `with_bar`, `with_end`,
`moved_to`, `with_gradual_end`) che cambiano uno o due campi e tengono il resto.

#### Rewrite: la musica resta dove suona

F1.11c parte 2b aggiunge il cambio di metro che riscrive la musica (modulo `rewrite`, ADR-0026 §7 con
le precisazioni R1–R11 di §11, approvate dal proprietario il 2026-11-05): `MeterMode::Rewrite`, la
modalità che l'interfaccia offrirà di default, come fanno Dorico, MuseScore e Sibelius. La musica
resta dove suona e si spostano le stanghette, dalla battuta del cambio fino al prossimo cambio di
metro, alla prossima battuta libera o alla fine della partitura (la **regione**, R1).

```rust
// 8 bars of 4/4; a 3/4 at bar 3 rewrites bars 3–7 (20 quarters) into new bars.
editor.execute(&Command::ChangeMeter {
    bar: bar_3,
    change: Some(MeterChange::new(Meter::new(&[3], 4)?)),
    mode: MeterMode::Rewrite,
})?;
// A whole note of old bar 3 is now a dotted half tied to a quarter of bar 4; the Fine at the end
// of old bar 4 split a bar of 3/4 into 2/4 + 1/4 (the second uncounted), so the form plays as it did.
```

Come funziona, in ordine (`rewrite::rewrite`):

1. **La regione e la nuova divisione** (R1–R4): battute del metro dall'inizio della regione,
   un'ultima battuta irregolare con ciò che resta così che nulla dopo la regione si sposti (alla fine
   della partitura l'ultima battuta resta intera), una levata o una battuta libera al cambio tenuta
   come prima battuta. Lo stesso algoritmo serve `SetIrregularBar` in modalità `Rewrite` (aggiungere
   una levata a musica già scritta sposta ogni stanghetta) e la rimozione di un cambio.
2. **Le divisioni per la forma** (R9): una vecchia stanghetta che porta un ritornello, una volta, un
   segno o un salto e che non è una stanghetta della nuova divisione divide la battuta nuova che la
   contiene in due battute irregolari, la seconda non contata, come ADR-0025 §1 scrive un ritornello
   a metà battuta.
3. **Battute nuove** in fondo alla regione se la divisione ne ha di più.
4. **Gli eventi** (R5, R6, R8), letti tutti prima di spostare qualcosa (le battute nuove riusano gli
   ID delle battute della regione, quindi leggere una battuta vecchia dopo che gli spostamenti verso
   di lei sono cominciati rileggerebbe eventi già spostati: la prima versione lo faceva, e tutti i
   test fallivano): ognuno si sposta con un `Replace`; uno che ora scavalca una stanghetta diventa una
   catena di note legate dentro il suo gruppo irregolare (`split_values`, Z5), con la prima parte che
   tiene ID e segni; le sue legature ripartono dall'ultima parte, e così le legature di portamento che
   finivano su di lui; gli abbellimenti "dopo" restano in fondo alla loro battuta; le pause di battuta
   intera diventano pause scritte, tranne in una battuta riempita da sole pause (F2.22b2, ADR-0066 AH8).
5. **Le marcature e le marcature di forma** (R7, R9): tolte, poi reinserite al loro posto nuovo (due
   fasi, così una marcatura non arriva mai dove un'altra non se n'è ancora andata).
6. **La mappa dei metri** della regione in una modifica in blocco (`MeterEdit::Span`, Z1), poi si
   tolgono le battute che la nuova divisione non usa più.
7. **Il metro dopo una battuta libera** (R12, scelta del proprietario del 2026-11-06): quando la
   regione finisce a una battuta libera, il metro di prima viene rimesso, con un cambio di metro
   esplicito, alla prima battuta dopo le battute libere (a meno che quella battuta abbia già un suo
   cambio di metro, o che le battute libere arrivino alla fine). Una battuta libera sospende il
   metro senza chiuderlo, quindi senza questo passo il nuovo metro arriverebbe alle battute dopo la
   battuta libera lasciando la loro musica com'era, come con `KeepBars`. L'ha trovato il test di
   proprietà dei comandi: quelle battute diventavano troppo piene e una legatura di valore a
   cavallo di una loro stanghetta puntava all'indietro (`TieNotForward`), l'unico sintomo visibile,
   perché le battute troppo piene sono uno stato valido. `meter_after_free_bars` legge la battuta e
   il suo metro **prima** della riscrittura (per ID di battuta, perché la riscrittura aggiunge o
   toglie battute), e l'ultimo passo lo confronta con il metro in vigore dopo.

Una ripetizione di battuta che tocca la regione fa rifiutare la riscrittura (R10). Poi la verifica
locale controlla ogni cella e ogni marcatura toccata.

**Costo** (R11, `benches/editor.rs`):

```text
operation (heavy score)                       instructions
rewrite of 60 bars × 41 voices (≈ 14 000 events)   ≈ 118 000 000
the same before the fixes found by the profile     ≈ 200 000 000
rewrite of 10 bars of the normal score             ≈   5 300 000
```

Il profilo ha mostrato due sprechi, ora tolti: le celle dell'insieme delle modifiche (ogni evento
spostato registrava le sue due celle, e la lista si ordinava con migliaia di doppioni: ora
`ChangeSet::cell` scarta una cella uguale a una delle ultime due, e l'editor toglie i doppioni prima
della verifica locale) e una scansione di tutte le battute nuove per ogni evento (ora due ricerche
binarie). Resta circa 8 000 istruzioni per evento spostato. Il proprietario l'ha accettato per ora:
una riscrittura di una sezione lunga della partitura pesante può superare i 16 ms; si misurerà in
tempo reale con l'interfaccia (F2.23). La cronologia trattiene 2,9 MB per le 60 battute
(`tests/history_memory.rs`, stima esatta).

**Test** (`src/meter_command_tests.rs`): nove casi scritti a mano (il caso di riferimento con il Fine
diviso e il D.S. alla fine, la fermata al prossimo cambio di metro con un'ultima battuta irregolare,
pause di battuta intera tagliate e allineate, la fine di una legatura di portamento spostata, una
legatura di valore e un abbellimento "dopo" conservati, una levata aggiunta e conservata, il rifiuto
per la ripetizione di battuta), e `Rewrite` nel test di proprietà, metà dei cui casi ora parte senza
la ripetizione di battuta del documento ricco così che le riscritture vengano eseguite (12 000
sequenze passate). Sette bug iniettati sono stati presi, cinque solo dopo aver scritto un caso
apposta (i documenti del test di proprietà non avevano una nota spezzata già legata, un abbellimento
"dopo", una ripartenza della numerazione, una pausa di battuta intera allineata, una sezione che
finisce prima del cambio di metro successivo). Per R12, due casi in più: la sequenza trovata dal
test di proprietà (con la verifica che ogni evento dopo la regione suoni dove suonava, che fallisce
senza la correzione), e una battuta libera seguita da una battuta che ha già un suo metro (nulla
aggiunto); il seme del test di proprietà è conservato in `proptest-regressions/command_tests.txt`.

#### Lo spostamento dalla DAW e la soglia di tolleranza

F1.14b (ADR-0028, con le precisazioni T1–T7 approvate dal proprietario il 2026-11-06) traduce in
codice la regola di ADR-0004. Una nota trascinata nella vista DAW resta uno **scostamento di
esecuzione** (lo spartito non cambia) oppure **si sposta nello spartito**, secondo la **soglia di
tolleranza** della sua traccia.

```rust
// The DAW view computes the onset the user wants, from the note's current written start.
editor.execute(&Command::MovePlayed(MovePlayed {
    note,                         // the played note's first notehead (PlayedNote::note)
    pass: None,                   // Some(p): only pass p, always an offset of that pass
    onset: target.checked_duration_since(written_start)?,
    grid: sixteenth,              // the DAW's active grid, from the start of each bar
    mode: MoveMode::ByThreshold,  // or MoveMode::PerformanceOnly: never touch the score
}))?;
// Played start = written start + inline onset (+ the pass entry): always exactly the target.
```

- **La soglia** (modulo `tolerance`): `Tolerance::Musical(Duration)`, di default una
  trentaduesima, oppure `Tolerance::Millis(u32)`, convertita all'inizio scritto della nota con
  l'unica mappa dei tempi (esatta nei tratti a tempo costante, in `f64` dentro un cambio graduale,
  T6). `ToleranceSettings` fa parte del documento: un valore di progetto e le sostituzioni per
  traccia ordinate per ID, cambiati con il comando annullabile `Command::SetTolerance` (il valore di
  progetto non si può togliere; `ChangeSet::tolerance_changed`).
- **La regola** (modulo `daw_command`): entro la soglia (inclusa) l'attacco diventa lo scostamento
  d'attacco della testa. Oltre, la nota va al punto della griglia più vicino a `scritto + attacco`,
  contato dall'inizio della battuta in cui cade, stanghetta compresa; a metà strada vince il punto
  più lontano dalla posizione scritta, così l'arrotondamento non annulla mai uno spostamento. Il
  resto diventa il nuovo scostamento, quindi l'inizio suonato è sempre esattamente quello voluto.
  Se la griglia riporta la nota al suo posto si salva solo lo scostamento.
- **Mai lo spartito**: `MoveMode::PerformanceOnly` (la scelta consapevole dell'utente: scostamenti
  di qualunque ampiezza), lo spostamento di un solo passaggio, una testa di un accordo con altre
  teste.
- **Rifiutati** oltre la soglia, con un errore tipizzato e nulla cambiato: un abbellimento, una
  testa in cui arriva una legatura (T1), una nota di un gruppo irregolare (T2), un pezzo che
  supererebbe la stanghetta o l'ultima battuta, una destinazione occupata (`Overlap` della verifica
  locale). L'interfaccia offrirà al loro posto il modo "solo esecuzione".
- **Le catene di legature** si spostano intere, ogni evento della stessa quantità con i suoi
  abbellimenti.
- **Scostamenti per passaggio** (modulo `pass_offsets`): una tabella per strumento, ordinata per
  (nota, passaggio), senza mai voci a zero, scritta da `Edit::SetPassOffsets`. Uno spostamento di un
  passaggio salva la differenza dallo scostamento in linea. Quando un comando toglie teste dal
  documento, l'editor cancella le loro voci nello stesso comando (T5), tra il comando e la sua
  verifica locale, così nessun comando può dimenticarlo; l'undo le rimette. Un gesto tiene un solo
  valore vecchio per voce. Scrivere una voce segna la cella della nota, così il playback la ricalcola
  con le celle che segue già (T7). `validate` ha la regola 12: le voci nominano una testa del loro
  strumento, le sostituzioni una traccia esistente.

**Costo** (`benches/editor.rs`, `daw_drag`):

```text
operation (heavy score)                               instructions
drag from the DAW: 1 000 MovePlayed in one gesture    ≈ 23 300 000  (≈ 23 000 per update)
drag of the same note with ChangeEvent::Move          ≈ 13 700 000
```

Le 10 000 istruzioni in più per aggiornamento sono la soglia, la quantizzazione e la seconda
sostituzione (lo scostamento residuo). Ogni comando ora chiede anche se qualche strumento ha
scostamenti per passaggio prima di cancellarli: +2,4% sul gesto normale, sotto la soglia del 5%.

**Test** (`src/daw_command_tests.rs`): dodici casi scritti a mano (entro e oltre la soglia e il suo
bordo, il residuo, la griglia che riporta la nota indietro, accordi e modo "solo esecuzione", ogni
rifiuto, una catena spostata intera, i millisecondi, il comando della soglia, uno spostamento di
passaggio e la cancellazione della sua voce con la nota, un trascinamento oltre la soglia in un
solo gesto, gli scostamenti in linea condivisi) e un test di proprietà (256 sequenze di spostamenti
e cancellazioni casuali sul documento ricco: dopo ognuno `validate`, gli indici, l'inizio suonato
esattamente dove chiesto, lo spartito invariato quando deve; annullando tutto si torna
all'originale). Sette bug iniettati sono stati presi (uno solo dal test unitario di `tolerance`),
una mutazione era equivalente.

#### Durate dalla DAW e "sposta comunque"

F1.14c (ADR-0028 §11, precisazioni U1–U9 approvate dal proprietario il 2026-11-06) applica la
stessa regola alla fine di una nota, e permette a uno spostamento di superare la stanghetta quando
l'utente lo chiede.

```rust
// The DAW view drags the end of a note: the length offset it wants from what the rules give,
// and the factor the rules scale the written length by (a staccato: 1/2).
editor.execute(&Command::ResizePlayed(ResizePlayed {
    note,
    pass: None,
    length: target_length.checked_sub(rules_length)?,
    scale: Rational::new(1, 2)?,
    grid: sixteenth,
    mode: MoveMode::ByThreshold,
}))?;
// "Move anyway": a move that would cross a barline is rewritten as tied notes.
editor.execute(&Command::MovePlayed(MovePlayed { mode: MoveMode::SplitAtBarlines, ..order }))?;
```

- **La regola** (`ResizePlayed`): entro la soglia lo scostamento di durata voluto va alle teste
  della catena (la prima prende quello che le altre non danno già, N8). Oltre, la fine scritta va
  al punto di griglia più vicino (almeno un passo di griglia dopo l'inizio) e il resto,
  `length − Δ × scale`, resta come scostamento: poiché le regole scalano la durata scritta
  (`scale`, U1), la fine suonata cade comunque esattamente dove l'utente l'ha lasciata.
- **La riscrittura della catena** (`rewrite_chain`, U3, U4, U9): da un inizio e una durata totale,
  divisa a ogni stanghetta e scritta con i valori più lunghi prima. Gli ID dei pezzi esistenti si
  riusano nell'ordine, ID nuovi solo per i pezzi in più, quelli in avanzo cancellati (con le loro
  voci per passaggio). Il primo pezzo tiene segni e scostamenti, gli altri sono semplici. Le
  legature di portamento che finivano sul vecchio ultimo pezzo finiscono sul nuovo, gli
  abbellimenti `After` seguono la nuova fine. Una durata oltre la stanghetta è ammessa; uno spazio
  occupato è rifiutato dalla verifica locale. La funzione si legge come i cinque passi della sua
  documentazione, ciascuno una funzione a sé (`ChainShape::read`, `ChainGraces::read`,
  `retarget_slurs`, `write_pieces`, `move_kept_graces`).
- **"Sposta comunque"** (`MoveMode::SplitAtBarlines`, U5): uno spostamento oltre la soglia il cui
  pezzo supererebbe la stanghetta riscrive la catena dal nuovo inizio invece di essere rifiutato.
- **Mai scritte** (U6): abbellimenti, accordi con più teste, `PerformanceOnly`, un solo passaggio
  (una voce di quel passaggio). Le note di gruppo irregolare sono rifiutate oltre la soglia (T2
  confermato). Una testa in cui arriva una legatura si può ridimensionare (U7): si riscrive solo la
  catena da lì in avanti.

**Costo** (`benches/editor.rs`, `daw_resize`):

```text
operation (heavy score)                                   instructions
end of a note dragged: 1 000 ResizePlayed in one gesture  ≈ 73 800 000  (≈ 74 000 per update)
```

**Test** (`src/daw_command_tests.rs`): sette casi in più (il valore scritto sulla griglia, il
fattore dello staccato con un residuo esatto, una catena allungata e accorciata con i pezzi
riusati, la legatura di portamento e l'abbellimento `After` che seguono, i rifiuti, "sposta
comunque", un ridimensionamento di passaggio, il "let ring", la durata minima, gli scostamenti di
durata condivisi) e ridimensionamenti e spostamenti divisi alla stanghetta nel test di proprietà,
il cui invariante è la durata suonata (`scritta × scale + scostamenti`); ridimensionamenti e
divisioni anche tra i comandi casuali del test dell'aggiornamento del playback. Nove bug iniettati
sono stati presi, tre solo dopo casi scritti apposta.

#### Documenti salvati: la descrizione e il caricamento

Il file di progetto (crate `orchestra-io`) ha un suo schema, così che un riordino del modello non
cambi mai il file per sbaglio (ADR-0029 S4). `core-model` gli va incontro con `src/parts.rs`:
**`DocumentParts`**, una descrizione semplice e pubblica di tutto ciò che un documento salva
(ADR-0029 S7), nei tipi di valore del modello stesso con i loro ID, e le due strade fra essa e un
`Document`. `core-model` non ha alcuna dipendenza di serializzazione.

```rust
let parts: DocumentParts = doc.to_parts();       // a copy of the saved data
let back = Document::from_parts(&parts)?;         // checked as the builder checks
assert!(back.same_content(&doc));                 // same music, same IDs, same counter
```

**Cosa contiene la descrizione.** Il prossimo valore del contatore degli ID (`next_id`, `None` una
volta esaurito), la mappa dei metri, l'elenco delle battute, l'indicazione di tempo iniziale con
il suo ID e le indicazioni di tempo, l'armatura iniziale e i cambi d'armatura, gli elenchi della
forma e lo stile di numerazione, le impostazioni della tolleranza, e un `TrackParts` per traccia:
ID, nome e trasposizione dello strumento, i suoi righi (`StaffParts`: chiave iniziale, cambi di
chiave), le sue voci (`VoiceParts`: rigo di casa, gruppi irregolari ordinati per ID, le celle **non
vuote** come `CellParts { bar, events }`), eccezioni d'armatura, legature di portamento,
dinamiche, forcelle, ripetizioni di battuta, regole di passaggio e scostamenti per passaggio. Ogni
elenco è nell'ordine in cui lo tiene il documento. I dati ricavati (mappa dei tempi, indici) e la
revisione non ci sono; la cronologia di undo non c'è mai.

**Costruire i valori foglia.** Chi legge un file deve creare note, accordi, marcature… con i loro
ID salvati, cosa che finora poteva fare solo il crate. Scelta L1 del proprietario (2026-11-06):
ogni tipo di ID ha `from_raw(u64) -> Option<Self>` (`None` per 0), e i tipi di valore hanno
costruttori pubblici che prendono il loro ID (`Note::new(id, pitch).with_tie(..).with_offsets(..)`,
`Chord::new(value, tuplet, grace, notes)` con `with_articulations`, `with_ornament`,
`with_fermata`, `with_arpeggio`, `Rest::new(..).with_fermata(..)`, `Tuplet::with_parent`,
`Event::new`, `PlacedEvent::new`, `Mark::new`, `Slur::new`, `Dynamic::new`, `Hairpin::new`,
`RepeatStart::new`, `RepeatEnd::new`, `Volta::new`, `Marker::new`, `Jump::new`,
`BarRepeat::new`, `PassRule::new`). **Descrivono** soltanto degli oggetti: un documento si crea
ancora solo con il builder, con `from_parts` o con i comandi, che verificano tutti. `Chord::new`
mantiene apposta l'ordine dato delle teste di nota: un accordo fuori ordine viene rifiutato dal
caricamento, non riordinato in silenzio.

**Come verifica `from_parts`: una ripetizione attraverso il builder.** Invece di un secondo
insieme di regole per il caricamento, che potrebbe allontanarsi da quelle del builder, la
descrizione viene ripetuta attraverso i metodi di `DocumentBuilder` nell'ordine salvato:
`add_bar` per ogni battuta, una traccia di strumento senza voci e poi `add_voice` per ogni voce (le
voci salvate non sono per forza una per rigo), `add_tuplet`, `add_chord` / `add_grace_chord` /
`add_rest` e i `set_*` dei segni per ogni evento, poi legature di valore, scostamenti, legature di
portamento, dinamiche, forcelle, scostamenti per passaggio, tolleranza, i segni della forma, e
infine `build()` con il `validate` completo. Il builder prende i suoi ID dal contatore; per il
caricamento il contatore passa in **modalità copione** (`IdCounter::restored`, `set_script`):
prima di ogni chiamata il caricatore gli consegna esattamente gli ID salvati che quella chiamata
prende, nell'ordine documentato del builder (un accordo: il suo evento, poi le sue teste di nota).
Un metodo che vuole più ID trova il copione esaurito, uno che ne prende meno ne lascia; entrambi
sono un bug del caricatore e danno `DocumentError::Inconsistent`. Fuori dal caricamento il copione
è `None` e costa un ramo per ID.

`DocumentError::Inconsistent` è l'errore "questo è un bug" del modello, usato al posto di un panic
in una sessantina di controlli. Perché una segnalazione di bug serva a qualcosa, porta con sé
**dove** è stato rilevato, `Inconsistent { at }` con `at: &'static std::panic::Location`, che il
suo `Display` stampa come `file:riga`. Si costruisce sempre con `DocumentError::inconsistent()`,
un costruttore `#[track_caller]`, così la posizione è la riga del controllo stesso: si scrive
`.ok_or(DocumentError::inconsistent())`, non `.ok_or_else(DocumentError::inconsistent)`, perché
attraverso un puntatore a funzione la posizione sarebbe quella della libreria standard.
Costruirlo subito costa un puntatore a dati statici.

```rust
// The loader's single entry to the builder: claim the saved IDs, script them, run the method,
// check that it took them all.
self.call(&ids, |b| match chord.grace() {
    Some(grace) => b.add_grace_chord(at, grace, chord.value(), &pitches),
    None => b.add_chord(at, chord.value(), &pitches),
})?;
```

Ciò che il builder non può vedere, il caricatore lo controlla da sé (L4): ogni ID salvato è
**unico fra tutti i tipi** (`DocumentError::DuplicateId`) e **sotto il prossimo valore salvato**
del contatore (`IdNotIssued`), così nessun oggetto futuro può riceverlo di nuovo; e la descrizione
del documento ricostruito deve essere uguale a quella data, così un elenco fuori ordine (eventi in
un blocco, teste di un accordo, marcature per punto) viene rifiutato (`NotCanonical`) invece di
essere riordinato in silenzio, cosa che farebbe differire un nuovo salvataggio dal file. `ZeroId`
serve al lettore del file, che incontra numeri grezzi.

**Un limite alle battute (settima revisione del codice, precisazione di ADR-0022).**
`MAX_BARS = 100 000`: la lista delle battute rifiuta un inserimento oltre il limite con
`DocumentError::TooManyBars`, che venga da un comando, da una riscrittura del metro o da un file, e
`InsertBars` e la riscrittura del metro lo controllano prima di riservare memoria per le nuove
battute. Fino ad allora un comando che chiedeva quattro miliardi di battute faceva terminare il
programma per memoria esaurita invece di essere rifiutato; lo verifica il test
`inserting_past_the_bar_limit_is_refused_at_once`.

**Due regole nuove** (L6). `MAX_TRACKS = 1024` (ADR-0029 S9): il builder rifiuta una traccia in
più (`TooManyTracks`), così non può esistere un documento che un file non saprebbe contenere.
**Regola 13** di `validate` (ADR-0029 S10): nessuna voce della mappa dei metri (cambio di metro,
battuta irregolare, suddivisione dei movimenti, battuta non contata, ripartenza della numerazione)
a un indice di battuta che il documento non ha, salvo il metro iniziale all'indice 0
(`Violation::MeterChangePastLastBar`). I test di proprietà dei comandi, che eseguono il `validate`
completo dopo ogni comando, mostrano che nessun comando crea una voce del genere.

**Test.** `editor_tests::assert_consistent`, chiamata dopo ogni passo di ogni test di proprietà
delle modifiche e dei comandi, ora controlla anche l'andata e ritorno: un documento valido torna
con lo stesso contenuto, gli stessi indici, una descrizione identica e revisione 0; uno non
valido (le modifiche grezze del test delle fotografie possono produrne) viene rifiutato.
`src/parts_tests.rs` aggiunge un documento con ciò che i comandi casuali non creano mai (ogni
ornamento, corone su un accordo e su una pausa di battuta intera, un arpeggio, articolazioni, una
legatura "let ring", scostamenti, un gruppo irregolare annidato, una voce in più, un'eccezione
d'armatura, una tolleranza per traccia, eccezioni e stile di numerazione) e un caso per ogni
rifiuto: ID doppi dello stesso tipo e fra tipi diversi, un ID non emesso, un contatore esaurito
(accettato), una battuta sconosciuta, eventi e teste di nota fuori ordine, una sovrapposizione, un
cambio di metro oltre l'ultima battuta (e uno sull'ultima, accettato), la traccia numero 1 025.
Quattordici bug iniettati nel caricatore e nella regola 13 sono stati presi, tre (un ornamento
perso, una corona di pausa persa, nessun confronto finale) solo dopo i casi scritti apposta.

**Costo** (`benches/parts.rs`):

```text
operation                         normal score     heavy score
to_parts (a copy of the document)    1 230 000      35 670 000 instructions
from_parts (replay, validate,       29 320 000     882 330 000 instructions
            comparison)
snapshot (Document::clone, F2.14a)     512 694       2 239 626 instructions
```

La partitura normale (100 battute) si ricostruisce in pochi millisecondi, molto sotto il secondo
di ADR-0007 per aprirla, che comprende anche la lettura del file (F1.15b parte 2).

#### Linee d'ottava

`src/ottava.rs` (passo F2.19c2a, ADR-0024 §14, scelte O1–O8 del proprietario del 2026-12-06)
aggiunge al modello le linee "8va", "8vb", "15ma"… La prima cosa da sapere è che cosa **non**
fanno: non cambiano mai il suono. Orchestra salva ogni altezza come **suona** (ADR-0004), quindi un
Do6 sotto un "8va" resta un Do6; la linea dice solo che è **scritto** un'ottava sotto, per
risparmiare tagli addizionali. Aggiungere, spostare o togliere una linea lascia quindi intatti
la riproduzione e l'esportazione MIDI, e nessuna nota tiene una copia della linea sotto cui sta:
l'incisione (F2.19c2b) chiederà quale linea vale in quel punto e disegnerà la testa un'ottava più
in là. Sibelius fa il contrario (l'altezza salvata è quella scritta e la linea traspone il
suono); l'ADR-0024 C1 l'aveva già escluso, perché la vista DAW, che mostra il suono, dovrebbe
applicare ogni linea al contrario.

Una linea è un valore piccolo:

```rust
pub struct Ottava {
    id: OttavaId,       // from the document's one counter
    start: ScorePoint,  // (bar, offset), included
    end: ScorePoint,    // (bar, offset), excluded, as for hairpins
    staff: StaffId,     // the staff it belongs to; it also names the instrument
    kind: OttavaKind,   // OttavaAlta, OttavaBassa, Quindicesima…, Ventiduesima…
}
```

`OttavaKind::octaves()` dà +1 per "8va", −1 per "8vb", ±2 e ±3 per le altre: di quanto le note
**suonano** lontano da dove sono scritte, l'unico numero che l'incisione leggerà. Una linea
appartiene a **un rigo** e vale per tutte le voci disegnate lì (un "8vb" sotto la mano sinistra del
pianoforte lascia stare la destra, come in MusicXML e in Dorico). Le linee di tutti i righi di uno
strumento stanno in un solo elenco, `Instrument::ottavas()`, ordinato per (punto d'inizio, ID),
accanto alle forcelle: poche per partitura, quindi un elenco costa meno di uno per rigo. Il
builder ha `add_ottava(staff, start, end, kind)`, e un documento salvato le porta in
`TrackParts::ottavas`.

**Le regole.** Una linea deve finire dopo l'inizio (l'edit la rifiuta con
`DocumentError::OttavaNotForward`), e due linee dello stesso rigo non si sovrappongono mai: è la
regola **6b** di `validate` (`Violation::OttavaOverlap`), controllata in un solo passaggio
sull'elenco ordinato ricordando l'ultima fine per rigo, esattamente come la regola 6 fa per le
forcelle per ambito. Linee che si toccano (una finisce dove comincia la successiva) vanno bene, e
così linee di righi diversi nello stesso momento.

**I comandi.** Nessun verbo nuovo: una linea è un tipo di segno in più, `MarkSpec::Ottava { staff,
start, end, kind }`, aggiunto con `Command::AddMark`, cambiato con `ChangeMark` (tiene il suo ID e
resta una linea) e tolto con `RemoveMark`, tutti con l'annullamento. Un comando che sovrapporrebbe
un'altra linea del rigo viene rifiutato dal controllo locale; nulla viene accorciato alle spalle
dell'utente (è una scelta dell'interfaccia). I comandi sulle battute trattano una linea come una
forcella: cancellare battute la taglia (o la toglie se non ne resta nulla), inserire battute al
suo interno la allunga, e battute inserite proprio alla sua fine esclusa la lasciano prima di loro
(ADR-0026 Y8), così non cresce mai fino a una linea del suo rigo che comincia lì; la riscrittura
delle battute dopo un cambio di metro sposta le sue estremità con la musica.

**Che cosa dice il change set.** L'incisione deve ridisegnare le note sotto una linea arrivata,
tolta o spostata, ma una linea tolta non è più nel documento per dire dov'era. Così ogni edit che
inserisce, toglie o sostituisce una linea registra un `OttavaReach { staff, first, last }`, letto
dalla linea stessa (la battuta dell'inizio e quella della fine), prima e dopo uno spostamento;
`ChangeSet::ottavas_changed()` li elenca, ordinati. La battuta della fine è compresa anche quando
la fine cade proprio al suo inizio: una cella in più da guardare, in cambio di non dover mai
chiedere al documento. La riproduzione non legge nulla lì, e non segnala nulla: `dynamics_changed()`
resta vuoto.

**Test.** `src/ottava_tests.rs` (5 casi: sovrapposizioni rifiutate sullo stesso rigo per ogni
tipo, linee che si toccano e altri righi accettati, un allungamento che sovrappone rifiutato; una
linea all'indietro, trasformata in un altro tipo di segno o su un rigo sconosciuto rifiutata; i
passaggi di un'aggiunta, di uno spostamento, di una rimozione e del suo annullamento; battute
cancellate che tagliano e poi tolgono una linea; battute inserite dentro una linea e alla sua
fine). Due bug iniettati (nessun controllo delle sovrapposizioni, nessun ancoraggio alla fine)
sono stati presi entrambi. Il documento ricco dei test dei comandi ora contiene un "8vb", e il
test di proprietà dei comandi estrae un ventiquattresimo tipo di comando, che aggiunge, sposta o
toglie linee a caso (3 000 casi eseguiti una volta a mano, nessun errore). In `orchestra-playback`,
`tests/ottava_cases.rs` tiene la riproduzione al "nessun suono": su 24 partiture casuali con tutti
gli extra, ogni aggiunta, spostamento e rimozione di linee dei sei tipi, e ogni annullamento e
ripristino, lascia identica l'esecuzione calcolata da zero; e l'aggiornamento incrementale dal
change set di un comando d'ottava non ricostruisce nulla e non cambia nulla.

**Costo.** `add_ottava` in `benches/editor.rs` aggiunge 64 linee, una per transazione: circa 7 800
istruzioni per comando sulla partitura pesante (l'inserimento ordinato, la regola 6b sulle linee
dello strumento, il change set).

#### Gruppi di strumenti

`src/group.rs` (passo F2.20a2b1, ADR-0058, scelte G1–G4 e G6 del proprietario del 2026-12-08)
aggiunge al modello le **parentesi quadre** e le **sotto-parentesi** di una partitura. In una
partitura d'orchestra i legni, gli ottoni e gli archi stanno ciascuno dentro una parentesi spessa a
sinistra di ogni sistema, e le stanghette attraversano tutta la famiglia; dentro una parentesi una
sotto-parentesi sottile unisce un gruppo più piccolo (Violini I e II, i quattro corni). È un fatto
della partitura, non di una vista: per questo sta nel documento, si salva nel file e cambia solo con
comandi, annullabili. Questo passo lo mette nel modello; disegnarlo è F2.20a2b2.

Un gruppo è un valore piccolo, e il documento ne tiene un solo elenco, `Document::groups()`,
ordinato per ID:

```rust
pub struct Group {
    id: GroupId,      // from the document's one counter
    kind: GroupKind,  // Bracket { barlines_joined } or SubBracket
    first: TrackId,   // the highest track it covers
    last: TrackId,    // the lowest; `first` itself for a group of one track
}
```

Un gruppo nomina **la prima e l'ultima traccia**, quindi copre sempre tracce vicine: una parentesi
non si può disegnare sopra un buco. Sono state scartate due alternative: un campo "gruppo" su ogni
traccia (lo stesso fatto scritto una volta per traccia, che un bug o un file modificato a mano
potrebbero rendere contraddittorio) e un albero di gruppi di profondità qualsiasi (le partiture
usano due livelli). Un gruppo unisce tracce intere, mai righi singoli: un pianoforte dentro una
parentesi entra con entrambi i suoi righi.

**Le stanghette** (G2) sono una scelta della parentesi: `barlines_joined: true`, il valore
predefinito (`GroupKind::BRACKET`), le fa passare attraverso tutto il gruppo come in un'orchestra;
`false` le ferma a ogni strumento, come in un coro, dove il testo cantato ha bisogno dello spazio
fra i righi. Una sotto-parentesi non ha una scelta sua e segue la sua parentesi, così le due non si
contraddicono mai. Nulla viene raggruppato automaticamente per famiglia (G3): il modello non sa
ancora a quale famiglia appartiene uno strumento; arriverà con la libreria degli strumenti, come un
comando che aggiunge questi stessi gruppi.

**Le regole** sono la regola **14** di `validate` (`Document::check_groups`): la prima traccia non
viene dopo l'ultima (`Violation::GroupTracksReversed`); due parentesi non condividono mai una
traccia, e nemmeno due sotto-parentesi (`Violation::GroupOverlap`); ogni sotto-parentesi sta dentro
una parentesi (`Violation::SubBracketOutside`). Il controllo trasforma ogni gruppo in un intervallo
di posizioni di traccia, ordina parentesi e sotto-parentesi per la prima posizione, così "nessuna
traccia in comune" diventa un controllo fra vicini, e trova la parentesi attorno a una
sotto-parentesi con una ricerca binaria (l'ultima parentesi che comincia prima o insieme a lei deve
anche finire dopo o insieme a lei): O(t + g log g) per t tracce e g gruppi, e nessuna allocazione
per un documento senza gruppi.

**I comandi** sono tre: `Command::AddGroup(GroupSpec)` (un ID nuovo; le tracce si controllano prima
di prendere l'ID, così una traccia sconosciuta non ne consuma), `Command::ChangeGroup { group, to }`
(stesso ID, nuovo tipo e nuove tracce) e `Command::RemoveGroup(group)`, che per una parentesi toglie
prima le sotto-parentesi al suo interno, tutto in un passo che l'annullamento ribalta per intero. Un
risultato che viola la regola 14 viene **rifiutato**, mai riparato: restringere una parentesi così
che una sotto-parentesi sporga viene rifiutato, non seguito da una sotto-parentesi ristretta, come
per le marcature. La modifica primitiva (`Object::Group`) controlla solo che le due tracce esistano
(una traccia nominata da un gruppo non si può togliere, quindi l'annullamento può sempre rimettere
il gruppo); il resto
è il controllo locale dopo il comando, che guarda tutti i gruppi ogni volta che uno è cambiato,
rimozioni comprese. Il builder ha `add_group(kind, first, last)` e controlla le regole quando
costruisce, quindi una sotto-parentesi può essere aggiunta prima della sua parentesi.

**Cosa dice il change set.** `ChangeSet::groups_changed()` è vero quando un gruppo è stato
inserito, tolto o sostituito: l'incisione dovrà ridisporre ogni fila. Un gruppo non cambia suoni,
celle né forma, quindi la riproduzione lì non legge nulla. `ChangeSet` ora ha quattro flag
indipendenti (forma, gruppi, tolleranza, mappa dei tempi); il lint `struct_excessive_bools` di
clippy è zittito con `#[expect]` e questo motivo, perché ogni combinazione è possibile.

**Quando le tracce arrivano e se ne vanno.** L'ADR-0058 GR7 dice cosa succede ai gruppi, e da
F2.22e1 i comandi sugli strumenti lo fanno (vedi `instrument` più avanti): togliere la prima o
l'ultima traccia di un gruppo lo restringe, un gruppo rimasto vuoto sparisce, una traccia inserita
dentro un gruppo ne fa parte. Nessun comando riordina ancora le tracce; uno spostamento che
spezzerebbe un gruppo dovrà dire cosa gli succede.

**Test.** `src/group_tests.rs` (7 casi, su una piccola orchestra di sette tracce con un pianoforte
in mezzo): una disposizione orchestrale costruita passo per passo, con change set che nominano il
gruppo e non riportano altro; parentesi che condividono una traccia rifiutate in quattro modi,
quelle che si toccano accettate; sotto-parentesi fuori, sporgenti o a cavallo di due parentesi
rifiutate, sotto-parentesi sovrapposte rifiutate; tracce nell'ordine sbagliato e una traccia
sconosciuta rifiutate, quest'ultima senza consumare ID; modifiche che tengono l'ID e rifiutano una
sotto-parentesi lasciata fuori; la rimozione a cascata e il suo annullamento; builder e caricatore
che controllano le stesse regole. Il test di proprietà dei comandi estrae un venticinquesimo tipo di
comando (`op` 24): parentesi e sotto-parentesi casuali aggiunte, cambiate e tolte in mezzo a tutti
gli altri comandi, con `validate`, gli indici e il giro salva–carica controllati dopo ogni passo.
Nessun benchmark: un comando sui gruppi è un'azione rara dell'utente, non un percorso caldo.

#### Interruzioni forzate

`src/breaks.rs` (passo F2.20a3b, ADR-0059, le scelte B1–B10 del proprietario del 2026-12-09)
aggiunge la prima **scelta di incisione** del documento (ADR-0056 EG11): un'**interruzione di
sistema** forzata ("da questa battuta comincia un nuovo rigo di musica") o un'**interruzione di
pagina** ("da qui una pagina nuova", che comprende l'a capo). Come i gruppi, è un fatto della
partitura deciso dall'utente, quindi sta nel documento, si salva e si annulla; a differenza
dell'intento scritto, non cambia né ciò che è scritto né ciò che si suona. Il documento tiene un
solo elenco, `Document::breaks()`, ordinato per ID, e `Document::break_at(bar)` trova
l'interruzione di una battuta:

```rust
pub struct SystemBreak {
    id: BreakId,     // from the document's one counter
    bar: BarId,      // the bar that opens the new system (or page)
    kind: BreakKind, // System or Page
}

editor.execute(&Command::SetBreak { bar, kind: Some(BreakKind::Page) })?; // set or change
editor.execute(&Command::SetBreak { bar, kind: None })?;                  // remove
```

Un'interruzione sta **prima della battuta che apre il nuovo sistema**, indicata con il suo ID (B2):
inserire o cancellare battute prima di lei la lascia con la musica davanti a cui era stata messa.
**Regola 15** di `validate` (`Document::check_breaks`): mai sulla prima battuta
(`Violation::BreakOnFirstBar`), al massimo una per battuta (`Violation::TwoBreaksOnBar`). **Un solo
comando**, `SetBreak` (B4), mette, cambia (stesso ID) o toglie l'interruzione di una battuta;
chiedere ciò che c'è già non registra nessun passo, e un'interruzione sulla prima battuta è
rifiutata prima di prendere un ID.

**Un'interruzione se ne va con la sua battuta** (B5). `DeleteBars` toglie le interruzioni del tratto
cancellato, e quella della battuta che diventa la prima quando il tratto comincia la partitura;
una riscrittura del metro che ha bisogno di meno battute toglie le interruzioni delle battute che
lascia cadere. Entrambi passano da `breaks::remove_breaks_on`. La modifica elementare `RemoveBars`
rifiuta battute che portano ancora un'interruzione, così nessuna transazione può lasciarne una
appesa.

**Cosa dice il change set.** `ChangeSet::breaks_changed()` elenca le battute la cui interruzione è
stata messa, cambiata o tolta, lette dall'interruzione mentre la modifica la applica
(un'interruzione tolta non dice più dov'era). La ripartizione in sistemi riparte da lì (vedi
"Sistemi e pagine"); celle e colonne la ignorano; la riproduzione lì non legge nulla.

**Test.** `src/breaks_tests.rs` (6 casi): messa, cambiata e tolta con i loro change set; rifiutata
sulla prima battuta e su una battuta sconosciuta; tenuta sulla sua battuta quando si inseriscono
battute; cancellata con le sue battute e quando la sua battuta diventa la prima; lasciata cadere da
una riscrittura del metro; builder e caricatore che controllano le stesse regole. Il test di
proprietà dei comandi estrae un ventiseiesimo tipo di comando (`op` 25).
`crates/playback/tests/break_cases.rs` tiene la riproduzione al "nessun suono" (B9): su 16
partiture casuali, un'interruzione prima di ogni battuta, metà poi trasformate in interruzioni di
pagina, infine tutte tolte, con ogni annullamento e ripristino, lasciano l'esecuzione identica,
calcolata da zero e aggiornata dal change set.

#### La spaziatura

`src/spacing.rs` (passo F2.20b1, ADR-0060, le scelte S1–S9 e l'opzione 1 del proprietario del
2026-12-10) aggiunge la seconda **scelta di incisione** del documento: quanto la musica è fitta o
larga. L'incisore dà a ogni nota uno spazio ideale che cresce con la sua durata,
`s₀ · (1 + a · log₂(d / d₀))`, e tiene uno spazio minimo fra note vicine; i valori tarati a occhio
in F2.18c1 diventano i predefiniti del documento, che l'utente può cambiare a tre livelli:

```rust
pub struct Spacing {
    density: SpacingFactor, // a factor on every ideal space (the same as changing s₀), 50–200
    contrast: u16,          // Gourlay's a in hundredths, 30–100 (70 = 0.7)
    padding: u16,           // the minimum gap, hundredths of a staff space, 20–100 (45 = 0.45)
}

editor.execute(&Command::SetSpacing(Spacing::new(120, 70, 45)?))?;  // the whole score
editor.execute(&Command::SetBarSpacing {                            // one bar, or a passage
    bars: vec![bar_10, bar_11, bar_12],
    factor: Some(SpacingFactor::new(80)?),                          // None takes them away
})?;
```

**Perché tre valori e non quattro.** Un fattore su ogni spazio ideale è esattamente un nuovo s₀,
quindi la densità prende il posto di s₀ come impostazione invece di stargli accanto (S1). **Perché
numeri interi.** Ogni valore è un `u16` di centesimi: due documenti con le stesse scelte sono
esattamente uguali (annulla e il controllo di forma canonica del file confrontano documenti), e il
file non contiene mai un decimale. Un valore fuori dal suo intervallo non si può costruire:
`Spacing::new` e `SpacingFactor::new` lo rifiutano con `Violation::SpacingOutOfRange`, quindi né un
comando né un file possono farne entrare uno.

**Il fattore di una battuta è una proprietà della battuta** (opzione 1). Il documento tiene
`bar_spacing: IdMap<BarId, SpacingFactor>`: al massimo un fattore per battuta per costruzione,
trovato in O(1) (`Document::bar_spacing(bar)`), nessun ID speso. Un passaggio di 300 battute
imposta 300 fattori, quindi un oggetto con un ID per battuta, come per le interruzioni forzate,
sarebbe costato un ID ciascuno e una ricerca lineare per battuta. `Document::bar_spacings()` li
elenca in ordine di partitura (scorre le battute, così l'ordine non dipende mai dalla tabella hash).
Il change set nomina un fattore con la sua battuta, `ObjectRef::BarSpacing(bar)`, e la spaziatura
globale come `ObjectRef::Spacing` (un `Edit::SetInitial` con `Initial::Spacing`, come gli altri
valori che il documento ha una volta sola). `check_new` considera nuovo il fattore di una battuta
quando la battuta non ne ha, perché non ha un ID da controllare.

**I comandi.** `SetSpacing` non registra nulla quando la spaziatura è già quella del documento.
`SetBarSpacing` fa al massimo una modifica per battuta (inserisce, sostituisce o toglie), salta le
battute che hanno già quanto chiesto e quelle nominate due volte, e controlla ogni battuta prima di
qualunque modifica: una battuta sconosciuta rifiuta l'intero passaggio. Tutte le sue modifiche sono
un solo passo di annullamento.

**Battute che arrivano e se ne vanno.** Le battute inserite **dentro** un passaggio (le battute
prima e dopo hanno lo stesso fattore) lo ricevono anche loro (`spacing::extend_passage`, chiamata da
`InsertBars`); alla fine di un passaggio, fra due fattori diversi o ai due estremi della partitura
non ne ricevono, così aggiungere battute non allunga mai un passaggio. Cancellare battute toglie
prima i loro fattori (`spacing::remove_bar_spacings_on`, da `DeleteBars` e da una riscrittura del
metro che lascia cadere battute), e la modifica primitiva `RemoveBars` rifiuta una battuta che ne
porta ancora uno. **Regola 16** di `validate`: ogni battuta con un fattore è una battuta del
documento.

Da F2.20b2 l'incisore legge la spaziatura (vedi "La spaziatura del documento nell'incisione"
più sotto): la densità e i fattori moltiplicano la lunghezza per unità di forza delle molle, mai
le loro lunghezze minime. La riproduzione non la legge mai.

**Test.** `src/spacing_tests.rs` (8 casi): gli intervalli ai due estremi; la spaziatura globale
impostata una volta; un passaggio impostato, cambiato in parte (una battuta nominata due volte) e
tolto; una battuta sconosciuta che rifiuta il passaggio; battute inserite dentro un passaggio che vi
entrano, e altrove no; un fattore cancellato con la sua battuta e lasciato cadere da una
riscrittura del metro; builder e caricatore che tengono l'ordine di partitura e rifiutano una
descrizione fuori ordine o con una battuta sconosciuta. Ogni comando passa da `execute_checked`
(valido, coerente, salvato e ricaricato, annulla e ripristina esatti). Il test di proprietà dei
comandi estrae un ventisettesimo tipo di comando (`op` 26): fattori su gruppi da una a quattro
battute, alcuni fuori intervallo, e nuove spaziature globali.

### orchestra-playback

Ricava ciò che si suona da ciò che è scritto: ritornelli e salti srotolati, legature di valore
unite, dinamiche trasformate in velocity e curve, gli scostamenti in linea e per passaggio
aggiunti. Il suo risultato è una cache, mai una seconda copia modificabile. La soglia di
tolleranza che decide se uno spostamento nella DAW è microtiming o una nuova posizione scritta è un
comando del modello (`core-model`, F1.14b), perché cambia il documento.

#### Lo srotolamento della forma

Da F1.12 (ADR-0025 §5 per le regole, §12 P1–P8 per le scelte, approvate dal proprietario il
2026-11-05) il modulo `unroll` trasforma la forma nel **percorso**: le battute nell'ordine in cui si
suonano. Una partitura di 8 battute con le battute 1–2 ripetute, un segno alla battuta 3, un Fine alla
fine della battuta 4 e un D.S. al Fine alla fine della battuta 7 suona 0, 1, 2, 1, 2, 3, 4, 5, 6, 7,
3, 4.

```rust
let unrolled = Unrolled::new(&document)?;
for (k, played) in unrolled.played().iter().enumerate() {
    // The written bar, its pass index, its section's play, where it starts.
    let (bar, pass, play, start) = (played.bar, played.pass, played.section_play, played.start);
    // The time of its first beat in the performance, exact wherever the tempo map is.
    let seconds = unrolled.time_at(&document, k, Duration::ZERO)?;
    // Whether the flute plays there (a "tacet 1st time" says no on play 1).
    let plays = unrolled.plays(&document, flute, k, Duration::ZERO)?;
}
// After an edit: rebuilt only if the form, the bars or the maps changed.
unrolled.update(editor.document(), &changes)?;
```

Ogni `PlayedBar` conosce la sua battuta scritta, il suo **indice di passaggio** (quante volte quella
battuta scritta è stata suonata prima, da 0: la chiave degli scostamenti per passaggio che arriveranno
con F1.14, P6), l'esecuzione della sua sezione ripetuta (1, 2, … per le regole "tacet la prima
volta"), l'inizio scritto della sua battuta (da F1.13c), il suo inizio sulla linea del tempo
srotolata in semibrevi esatte, e uno **spostamento** in secondi. Dentro un cambio di tempo graduale l'istante di una stanghetta è irrazionale (ADR-0021),
quindi invece di un tempo assoluto ogni battuta suonata memorizza quanto il suo tempo
nell'esecuzione dista dal tempo della mappa all'inizio scritto; lo spostamento cambia solo dove il
percorso salta, quindi resta esatto a meno che un salto parta o arrivi dentro un cambio graduale.
Intorno al percorso: `plays_of(bar)` elenca dove si suona una battuta scritta (P5), `content(played,
staff)` dà la battuta scritta da cui un rigo con ripetizioni di battuta prende le note, con il loro
passaggio (P3), e `plays(voice, played, offset)` applica le regole di passaggio (P4).

**Il cammino** (`Unrolled::new`) legge la forma una volta in indici (le sezioni e i gruppi di volte
da `Document::form_sections`, la stessa lettura della validazione, i salti con le battute dei loro
segni), poi percorre le battute: salta le volte in cui questa esecuzione non entra,
suona la battuta, poi alla sua fine il Fine o il To Coda del salto attivo, un salto che scatta adesso
(dopo l'ultima esecuzione della sezione, o con `OnPass(n)`), un ritornello di fine con esecuzioni
rimaste. Una sezione in cui si entra da fuori comincia dall'esecuzione 1; dopo un salto che salta i
ritornelli ogni sezione si suona una volta, come esecuzione 1. Ogni salto si prende una volta sola,
quindi il percorso è finito (P8). `update` ricostruisce tutto il percorso quando l'insieme delle
modifiche segnala un cambio della forma, delle battute o delle mappe (P7).

**Test:** `tests/unroll_cases.rs`, sedici casi (i casi difficili di ADR-0025 §10: ritornello ×3,
fine senza inizio, prima e seconda volta, "1.–3." e "4.", "1. :‖ 2. :‖ 3.", D.C. al Fine, D.S. al
Coda con un ritornello dentro, D.C. con i ritornelli risuonati, due segni, un salto dentro un
ritornello all'ultima esecuzione e alla prima, segni di ripetizione di una e di due battute, un
tacet, spostamenti esatti accanto a un cambio graduale, l'aggiornamento); `tests/unroll_props.rs`,
un test di proprietà su 4 096 forme casuali costruite con il builder vero (circa il 70% è rifiutato da
`validate`, e ne resta circa un migliaio con ritornelli, volte, salti o ripetizioni di battuta), che
controlla che gli indici di passaggio siano conteggi, che le battute si susseguano senza buchi, che i
tempi non tornino indietro, che gli elenchi all'indietro coincidano, e che una partitura senza forma
si suoni battuta per battuta; 40 000 casi passati. Otto bug iniettati sono stati presi, uno solo dopo
aver aggiunto un caso con un segno di due battute scritto due volte. **Benchmark**
(`benches/unroll.rs`, la partitura di 400 battute dei benchmark della forma): ≈ 2,5 milioni di
istruzioni per 900 battute suonate, ≈ 3,9 milioni con un D.S. in ogni sezione (1 450 battute
suonate); la preparazione controlla entrambe le lunghezze.

#### Le note suonate

Da F1.13b (ADR-0027 §1–§8, con le precisazioni N1–N10 di §13 approvate dal proprietario il
2026-11-05) il modulo `perform` trasforma le note scritte lungo il percorso nelle note che suonano: una
`Performance` con, per ogni strumento, le sue `PlayedNote` ordinate per inizio e poi per altezza. Una
nota suonata ha un inizio e una fine esatti sulla linea del tempo srotolata (solo tempo musicale: i
secondi vengono dal percorso, così una modifica del tempo qui non ricalcola nulla), la sua altezza
esatta (`Pitch::sounding`, 60 = Do4, quarti di tono compresi), un profilo d'attacco sulla scala a
16 bit, e
la strada per tornare allo spartito.

```rust
let path = Unrolled::new(&document)?;
let performance = Performance::new(&document, &path)?;
for note in performance.notes(piano) {
    // Exact start and end on the unrolled timeline, exact sounding pitch (60 = C4), 16-bit velocity,
    // and the way back to the score: the first notehead of its tie chain, the played bar, the pass.
    let seconds = path.time_at(&document, note.played as usize, note.start - bar_start)?;
}
```

I passi, voce per voce:

1. **Gli elementi**: gli eventi della voce battuta per battuta lungo il percorso; su un rigo con
   ripetizioni di battuta, dalla battuta d'origine con il suo passaggio; quelli che le regole di
   passaggio fanno tacere, esclusi. Un elemento prende in prestito il suo evento dal documento
   invece di copiarlo, così suonare un accordo a ogni passaggio non alloca nulla.
2. **Catene di legature** (N1, N2): una testa di nota si segue lungo la sua legatura solo se la nota
   d'arrivo suona subito dopo lungo il percorso, così una legatura alla fine di una prima volta si
   ferma alla stanghetta quando la musica torna indietro, e prosegue la volta che porta alla battuta
   dopo. Una catena è una nota.
3. **Articolazioni** (N3, N4): staccato 1/2, staccatissimo e spiccato 1/4, portato e marcato 3/4
   sull'**ultima** testa della catena; gli accenti sulla **prima** (vedi Il volume, sotto); tenuto con
   staccato suona come portato.
4. **Abbellimenti** (N5, N6): acciaccature **prima del tempo**, 1/32 ciascuna, prese dalla nota
   precedente della voce (nel silenzio dopo una pausa; prima dello zero prima della prima nota),
   così la nota principale parte quando è scritta; appoggiature sul tempo, metà della nota
   principale (2/3 di una puntata); abbellimenti "dopo" in fondo alla nota che seguono, prima delle
   acciaccature della nota seguente. La nota precedente è la nota della voce con la fine più tarda
   entro il tempo **fra quelle che iniziano prima di esso** (`previous_end`): a questo punto le note
   non sono ancora limitate (passo 6), quindi una nota con un grande scostamento di durata negativo
   può finire prima di iniziare, e senza questo controllo veniva presa come nota precedente di
   un'acciaccatura alcune battute prima (un caso trovato dal test di proprietà dell'aggiornamento
   sulla CI di macOS il 2026-11-23, ora un test fisso, `a_note_starting_later_is_never_the_previous_note`).
5. **Arpeggi** (N7): 1/64 fra una nota e l'altra, verso l'alto o verso il basso, tutte finiscono
   insieme.
6. **Scostamenti e limiti** (N8): anticipo e velocity dalla prima testa, gli scostamenti di durata
   di tutte; poi almeno 1/1024 di durata.
7. **Il volume** (F1.13c): il profilo d'attacco, sotto.

**Test:** `tests/perform_cases.rs`, quattordici casi (note semplici, una catena di legature, una
legatura seguita solo nel passaggio che suona dopo la sua nota d'arrivo, staccato sull'ultima nota
di una catena, portato e accento, acciaccature dopo una nota, dopo una pausa e all'inizio, un
appoggiatura puntata, un abbellimento "dopo", un abbellimento "dopo" seguito da un'acciaccatura, un
arpeggio verso il basso, scostamenti e limiti, un tacet, una ripetizione di battuta);
`tests/perform_props.rs`, un test di proprietà su partiture casuali con un ritornello e note, pause,
legature, articolazioni, abbellimenti, arpeggi e scostamenti casuali (note ordinate, limiti, altezze
come scritte, e senza le aggiunte una nota per ogni nota scritta e per ogni esecuzione, dove è
scritta). Dieci bug iniettati sono stati presi, nove dai casi, ciascuno sulla sua regola.

#### Le note da cui un abbellimento prende il tempo (`perform/voice_notes.rs`, F2.23b)

Un'acciaccatura accorcia la nota che la precede, un'appoggiatura ritarda quella che la segue. Prima ogni abbellimento cercava
quella nota fra tutte quelle dello strumento; ora la voce ha un indice, costruito solo se ha abbellimenti:

```rust
pub(super) struct VoiceNotes {
    by_end: BTreeSet<(Position, Reverse<usize>)>,
    by_item: Vec<(usize, usize)>,
}
```

`by_end` risponde a "quale nota finisce per ultima, entro questo punto?" e `by_item` a "quali note partono da questo
elemento?". Un cursore che avanza con gli abbellimenti sarebbe più semplice ma sbagliato: una nota spostata a mano (uno
scostamento di esecuzione) può finire prima o dopo le vicine, quindi le note non sono nell'ordine in cui sono scritte. Il
posto nella lista è rovesciato (`Reverse`) per le teste di un accordo, che finiscono insieme ma possono iniziare in momenti
diversi: andando all'indietro si incontra per prima la prima della lista, come faceva la vecchia ricerca.

**Nulla di ciò che suona cambia.** Le vecchie ricerche restano nei test, e nelle compilazioni di test ogni domanda è posta a
entrambe: una risposta diversa fa fallire il test. Un test di proprietà le interroga su partiture casuali con due voci,
accordi, legature, un ritornello, i tre tipi di abbellimento e scostamenti fino a sei movimenti nei due sensi. Cinque errori
inseriti apposta sono stati tutti scoperti.

#### Il volume: dinamiche, forcelle, accenti

Da F1.13c (ADR-0027 §4 e §14, precisazioni H1–H13 ed emendamento H14–H17 approvati dal
proprietario il 2026-11-05) il modulo interno `loudness` decide quanto forte suona ogni nota. Le
regole sono scritte sulla solita scala 0–127 (*pppp* 10, *ppp* 23, *pp* 36, *p* 49, *mp* 62,
*mf* 75, *f* 88, *ff* 101, *fff* 114, *ffff* 127: un livello ogni 13; più *p* o più *f* suonano
come gli estremi) e calcolate lì con frazioni esatte; solo alla fine il valore passa alla scala a
16 bit (un intero replicando i bit, una frazione fra i due interi vicini, arrotondata al più
vicino).

- **Lungo il percorso** (H1, H2): la dinamica in vigore è l'ultima *suonata* prima della nota,
  letta nel punto scritto della nota, come la ricorda un musicista: dopo un ritornello che torna a
  una battuta senza dinamica, resta il *f* della fine del ritornello. Prima di ogni dinamica, *mf*.
- **La linea di una voce**: costruita una volta percorrendo il percorso, dice da quale punto
  (battuta suonata, offset) il livello è costante o è la rampa di una forcella, e dove stanno gli
  accenti dinamici. Una nota la interroga in O(log n). Si leggono solo le dinamiche dello strumento
  e quelle della voce; nello stesso punto vince quella della voce (G5, H9).
- **Forcelle** (H5–H8): lineari nella posizione scritta, dal livello che si sente al loro inizio
  al loro arrivo: la prima dinamica alla fine o dopo, dentro la battuta che contiene la fine, se va
  nel verso giusto, altrimenti un livello in su o in giù (*al niente*: fino al nulla). Una
  dinamica dentro divide la rampa; dopo la forcella resta l'arrivo; una forcella suonata due volte
  riparte ogni volta dal livello in vigore in quel momento.
- **Accenti dinamici** solo sulle note che cominciano esattamente nel loro punto (H3, H16, come
  tarati a orecchio nel §15, giri 1–2): *rf*/*rfz* un livello sopra, di ritorno al livello in
  0,4 s; *sf*/*sfz*/*fz* due livelli, 0,6 s; *sffz* tre, 0,8 s; *fp* è *f* tenuto 0,6 s poi *p* in
  0,1 s; *sfp*/*sfpp* *fff* tenuto 0,2 s poi *p*/*pp* in 0,2 s; *pf* *p* tenuto 0,6 s poi *f* in
  0,1 s; *n* è velocity 1. Gli abbellimenti prendono il
  livello della loro nota principale senza il suo accento (H10).
- **Accenti di articolazione** a gradini fissi (H15, emenda le percentuali di §3): stress e
  accento morbido +7 di ritorno in 0,2 s, accento +22 in 0,25 s, marcato +30 in 0,3 s (§15);
  unstress −7
  su tutta la nota. Con un accento dinamico gli attacchi si sommano e vince il tempo più lungo
  (H17); lo scostamento di velocity sposta sia l'attacco sia il livello d'arrivo.

Il **profilo d'attacco** (H14) è una richiesta del proprietario: un accento è più forte solo
all'attacco, poi il suono torna alla dinamica a velocità fissa, qualunque sia la durata della nota
(poco percepibile su una nota breve, essenziale su una lunga). I tempi sono in secondi, così una
modifica del tempo continua a non ricalcolare nulla. Ogni tempo e livello qui è provvisorio, da
tarare a orecchio in F1.18 e in F3.

```rust
// The attack profile of a played note (ADR-0027 §14, H14): the sound starts at `velocity`, stays
// there for `hold`, then goes linearly to `settle_to` in `settle_in` and keeps it.
let note = performance.notes(violin)[0];
let accented = note.velocity != note.settle_to; // false: no profile, hold and settle_in are zero
let fades_in: Seconds = note.settle_in;        // seconds: a fixed speed, whatever the tempo
```

**Test:** `tests/loudness_cases.rs`, sedici casi (la tabella e gli estremi, il livello lungo il
percorso dopo un ritornello, *sf* e simili, *fp*/*pf*/*sfpp*, *niente*, un crescendo verso il suo
arrivo scritto, arrivi che non vanno bene, la finestra dell'arrivo, una dinamica dentro una
forcella, *al niente*, una forcella suonata due volte, voce contro strumento, abbellimenti, gradini
delle articolazioni, arrotondamento); `tests/perform_props.rs` ora aggiunge dinamiche, accenti
dinamici e forcelle casuali, controlla che ogni profilo sia ben formato e, sulle partiture
semplici, confronta ogni velocity con un oracolo che risale il percorso dalla nota all'indietro.
Nove bug iniettati sono stati presi (due solo dopo un caso scritto apposta; uno solo dall'oracolo).

#### L'aggiornamento incrementale

Da F1.13c parte 2 (ADR-0027 §9 e §14, H11–H13) `Performance::update(doc, path, changes)` aggiorna
le note suonate dopo una transazione, dato il percorso già aggiornato con `Unrolled::update`. Il
risultato è **identico** a `Performance::new` sul documento nuovo; cambia solo il costo.

```rust
// After every transaction: first the path, then the played notes, with the same change set.
let changes = editor.execute(&command)?;
path.update(editor.document(), &changes)?;
performance.update(editor.document(), &path, &changes)?; // == Performance::new(...), only cheaper
```

- **Cosa ricalcola cosa**: un cambio della forma o delle battute ricalcola tutto; un cambio del
  tempo nulla (tempo musicale, profili in secondi); un cambio delle dinamiche di uno strumento (il
  nuovo elenco `ChangeSet::dynamics_changed`, che dice di chi era anche una dinamica tolta)
  ricostruisce le sue linee e rilegge solo le velocity delle note del tratto in cui una linea è
  davvero diversa (`Timeline::changed` confronta la vecchia e la nuova dai due capi); una cella
  cambiata ricalcola una **finestra** di battute suonate attorno a ogni esecuzione della battuta.
- **La finestra** (modulo `perform::update`): lo stesso codice del calcolo completo
  (`perform_range` su un intervallo di battute suonate) gira su un intervallo calcolato `[c, e]` e le
  note dell'intervallo tenuto `[a, b]` sostituiscono le vecchie. È larga quanto chiedono i legami
  fra le note: la battuta prima (la sua ultima nota dà tempo alle acciaccature della battuta
  cambiata), ogni catena di legature che la tocca per intero, la battuta dopo la fine di ogni
  catena (i suoi abbellimenti sono limitati dalla catena), le note prima come contesto. Ogni nota
  ricorda fin dove **arriva** lungo il percorso; un solo passaggio sulle note vecchie raccoglie, per
  battuta suonata, fin dove arrivano e dove cominciano, così la finestra si assesta battuta per
  battuta; cresce soltanto, quindi il suo ciclo finisce.
- **Sostituzione sul posto**: le note dello strumento restano ordinate in un ordine totale (inizio,
  altezza, voce, testa di nota, battuta suonata); si ricostruisce solo il tratto fra il primo e
  l'ultimo inizio toccati e lo si rimette con `Vec::splice`, senza allocare una nuova lista dello
  strumento.
- Il percorso ha ora `PlayedBar::written_start`, la posizione scritta dell'inizio della sua
  battuta, che il cammino calcolava comunque e che il volume legge per ogni nota.

**Misure** (partitura pesante, istruzioni): l'esecuzione intera ≈ 1,67 miliardi (≈ 0,45–0,65 s qui,
una volta all'apertura); l'aggiornamento dopo una nota ≈ 1,24 milioni (in tempo reale ≈ 0,6 ms in
media qui, al peggio ≈ 0,96 ms); dopo una dinamica ≈ 2,11 milioni. Tre correzioni trovate con il
profilo: il passaggio alla scala a 16 bit con interi invece dell'aritmetica razionale (−66% sulle
dinamiche), il riassunto per battuta (−27% su una nota), la sostituzione sul posto (−55% su una nota,
e metà del tempo reale).

**Test:** `tests/update_cases.rs`, sei casi con l'editor vero (una legatura tolta all'inizio di una
catena, i cui abbellimenti dopo cambiano limite; una legatura aggiunta che allunga una catena;
acciaccature inserite dopo una catena di due battute prima; gli abbellimenti della prima battuta
tenuta; dinamiche e *sfz*; un cambio di tempo che non ricalcola nulla), ciascuno confrontato con un
calcolo completo anche dopo undo e redo; `tests/update_props.rs`, partiture casuali e sequenze
casuali di undici tipi di comando con undo e redo, l'esecuzione aggiornata confrontata con una
completa dopo ogni passo. Le partiture casuali sono ora condivise in `tests/common/mod.rs`. Tredici
mutazioni: dieci bug veri presi (tre solo dopo casi scritti apposta), tre equivalenti; una
faceva girare il ciclo all'infinito, e ha mostrato che assestare una finestra poteva riportare
indietro un confine cresciuto sulle note nuove: ora i confini si muovono solo verso l'esterno.

#### Gli scostamenti per passaggio nelle note suonate

Da F1.14b (ADR-0028 §5, T3, T4) una nota suonata aggiunge agli scostamenti in linea le voci della
tabella per passaggio del suo strumento, prima dei limiti di ADR-0027 §8:

```rust
// Inline offsets + the entry of the pass being played (onset and velocity of the first notehead,
// the lengths of every notehead of the chain in its own pass).
let offsets = with_pass(first_note.offsets(), passes.get(first_note.id(), first.pass))?;
```

- Il passaggio è quello che il percorso dà alle note (`StaffContent::pass`): su un rigo con segni
  % conta anche le copie, quindi l'originale e ogni copia % hanno voci distinte (T4).
- Lungo una catena di legature attacco e velocity vengono dalla voce della prima testa, le durate
  dalle voci di ogni testa nel suo passaggio (T3, come N8); gli abbellimenti aggiungono la propria.
- Senza voci si usano gli scostamenti in linea così come sono: sommare razionali nulli per ogni
  nota costava +7% sull'esecuzione completa della partitura pesante; con la scorciatoia il costo è
  +1,0% (completa) e +1,9% (aggiornamento di una nota).
- L'aggiornamento incrementale non ha bisogno di nulla di nuovo: una voce cambiata segna la cella
  della sua nota (T7).

**Test:** tre casi in `tests/perform_cases.rs` (una voce del secondo passaggio di un ritornello,
un segno % distinto dalla sua battuta d'origine, una catena di legature) e spostamenti DAW di tutti
i passaggi e di uno solo tra i comandi casuali di `tests/update_props.rs`. Quattro bug iniettati
sono stati presi.

#### La selezione (`selection`, F2.21c2a)

**Che cos'è** (ADR-0063 SL3). Quello che l'utente ha scelto in una finestra: niente, alcuni
**oggetti**, oppure un **intervallo** di battute su più righi. È un valore semplice, `Selection`,
che vive **accanto** al documento e mai dentro: non si salva, selezionare non è una modifica e la
cronologia di annulla non lo vede mai (ADR-0003 §2, ADR-0026 §3). Sta in `orchestra-core-model` solo
perché ogni vista e ogni comando dipendono già da questo crate: oggi seleziona la vista della
notazione, in F3 la vista DAW selezionerà le stesse note, e i comandi di F2.22 agiranno su di essa.
Ogni finestra ne tiene esattamente una.

**La sua forma.** Oggetti e intervalli non si mescolano mai, quindi il tipo è un'enumerazione:

```rust
pub enum Selection {
    #[default]
    None,
    Objects(Vec<Selected>),
    Range(BarRange),
}
```

`Selected` distingue note ed eventi da tutto il resto (`Note(NoteId)`, `Event(EventId)`,
`Object(NonZeroU64)`): un evento si disegna anche attraverso le sue teste, che portano gli ID delle
loro note, e il documento sa dire subito se una nota o un evento esistono ancora. Ogni altro oggetto
(una legatura, una dinamica, un cambio di chiave…) si tiene per il suo ID grezzo: l'incisione dà alla
vista solo ID grezzi, e siccome un unico contatore dà tutti gli ID del documento (ADR-0022 §1), il
valore grezzo basta a nominarlo. `Document::selectable(raw)` trasforma l'ID grezzo di un elemento
cliccato in un `Selected` con due ricerche in tabelle hash, costruendo gli ID tipizzati con
`from_counter` (dentro il crate; `from_raw` resta per il caricamento dei file). Un `BarRange` è un
`anchor` e un `focus`, ciascuno un `BarCell` (un rigo e una battuta): il rettangolo fra i due,
qualunque venga prima.

**Le operazioni** seguono i clic di ADR-0063 SL2: `select_only` (un clic semplice su un oggetto),
`toggle` (Primario+clic: aggiunge o toglie; togliere l'ultimo lascia `None`; un intervallo viene
sostituito), `select_bar` (un clic semplice su una battuta), `extend_to` (Maiusc+clic: sposta il
fuoco e tiene l'ancora; senza intervallo seleziona la cella), `clear`. Aggiungere e togliere è una
scansione lineare di un vettore piccolo, che conserva anche l'ordine in cui gli oggetti sono stati
scelti.

**Dopo una modifica** la finestra chiama `prune(&document, &change)`: una nota o un evento che il
documento non ha più se ne vanno, un altro oggetto se ne va se l'insieme delle modifiche lo elenca
fra i tolti (i suoi ID grezzi si raccolgono e si ordinano una volta, poi ogni oggetto selezionato è
una ricerca binaria), un intervallo se ne va se l'ancora o il fuoco nominano una battuta o un rigo
che non ci sono più. Un oggetto solo **sostituito** tiene il suo ID e resta selezionato, così chi
modifica una nota selezionata può continuare a lavorarci.

**Test** (nel modulo): aggiungere e togliere, i due tipi che si sostituiscono a vicenda,
l'estensione, la potatura di una legatura tolta con una vera transazione dell'editor, di ID che il
documento non ha mai avuto e di un intervallo su una battuta mancante, e `selectable` che distingue
una nota, un evento e una legatura.

#### Muovere la selezione dalla tastiera (`navigate`, F2.21c2b1)

**Che cos'è** (ADR-0064 KS3–KS5). Le regole che spostano una `Selection` quando l'utente preme una
freccia nella partitura: `Selection::navigate(&document, step, in_sight)`, con `step` un `Move` e
`in_sight` la prima battuta che la vista mostra. Stanno accanto alla selezione, in
`orchestra-core-model`, perché leggono solo il documento: anche la vista DAW (F3) potrà usarle, e i
test non hanno bisogno di una finestra.

```rust
pub enum Move {
    Event(Direction),        // ← →
    ExtendEvent(Direction),  // Shift+← →
    Bar(Direction),          // Primary+← →
    ExtendBar(Direction),    // Primary+Shift+← →
    Vertical(Direction),     // Alt+↑ ↓
    ExtendStaff(Direction),  // Shift+↑ ↓
    First,                   // Primary+Home
    Last,                    // Primary+End
}
```

`Direction` è `Previous` o `Next`; per un movimento verticale `Previous` significa **su** (i righi
sono elencati dall'alto in basso). `navigate` risponde se la selezione è cambiata: un movimento
oltre una delle estremità della voce, o da qualcosa che non può muoversi, la lascia com'è, e allora
la finestra non fa nulla.

**Il cursore.** Ogni movimento parte da un punto solo: l'ultimo oggetto di una selezione di oggetti
(quello scelto per ultimo, così una serie di Maiusc+→ prosegue dalla sua fine), il suo accordo se è
una nota, una cella dell'intervallo per un intervallo. Una legatura o una dinamica non hanno
cursore: → da lì riparte come dal nulla, Alt+↓ non fa nulla. Dal nulla, ← e → selezionano il primo
evento della battuta in vista sul primo rigo.

**L'ordine.** I righi nell'ordine della partitura (le tracce, poi i righi di ogni strumento,
l'ordine dell'incisore); su un rigo, la prima voce dello strumento che ha quel rigo come rigo di
casa; gli eventi per battuta, poi nell'ordine del blocco della battuta (le acciaccature prima del
loro evento principale); le battute vuote si saltano. Primario+← va prima all'inizio della battuta
corrente, poi alla battuta precedente, come Ctrl+← in un testo. Alt+↑ e Alt+↓ percorrono le note
dell'accordo (dall'accordo intero: la più alta salendo, la più bassa scendendo), poi saltano al
rigo sopra o sotto che ha un evento nella stessa battuta, quello che suona all'offset del cursore,
entrando in un accordo dalla nota più vicina.

**Estendere.** Maiusc+→ aggiunge l'evento accanto al cursore e lo rende il nuovo cursore; se
quell'evento è già selezionato (l'utente è tornato indietro) è invece il cursore a lasciare la
selezione, come si restringe una selezione di testo. Maiusc+↑/↓ e Primario+Maiusc+←/→ creano un
intervallo di ADR-0063, che parte dalla cella del cursore. ← o → su un intervallo lo riducono al suo
primo o ultimo evento sul rigo dell'ancora.

**Costo.** O(righi) per elencare i righi (l'unica allocazione), più le battute saltate e gli eventi
di una battuta: una volta per pressione di tasto, lontano dal budget di un fotogramma.

**Test** (nel modulo, sul documento dei test dell'editor con un pianoforte e un flauto): le frecce
attraverso battute e acciaccature e alle estremità, le battute e quelle vuote, Primario+Inizio e
Fine, le note dell'accordo e poi il rigo sotto, le estensioni per eventi, righi e battute, un
intervallo che si riduce, un oggetto senza cursore.

**Le note di una selezione** (`Selection::notes`, `Selection::has_notes`, F2.22a2b). I comandi che
agiscono sulle note (↑ e ↓, ADR-0066 SI4) hanno bisogno delle note che una selezione nomina: una
nota selezionata; tutte le note di un accordo selezionato; e in un intervallo, tutte le note di
tutti gli accordi (acciaccature comprese) disegnati sui suoi righi, in ogni voce, nelle sue battute.
Le pause e gli altri oggetti non ne nominano. `notes` le raccoglie; `has_notes` si ferma alla prima,
così la vista può chiedere con poca spesa se ↑ sposta delle note o fa scorrere. Entrambe percorrono
la selezione una volta sola con una `visit_notes` privata, che chiama una chiusura e si ferma quando
questa restituisce `ControlFlow::Break`:

```rust
for object in self.objects() {
    match *object {
        Selected::Note(id) => if doc.note(id).is_some() { f(id)?; },
        Selected::Event(id) => chord_notes(id, f)?,
        _ => {}
    }
}
```

Una nota nominata due volte (una nota e il suo stesso accordo) compare due volte:
`Command::ShiftPitch` sposta comunque ogni catena di legature una volta sola. Costo: O(oggetti
selezionati × note di un accordo), o per un intervallo O(righi) più gli eventi delle sue battute.

#### L'inserimento passo passo nel modello (`step_input`, F2.22a1)

**Che cos'è** (ADR-0066). Tutto ciò che serve allo step input e che si può decidere senza una
finestra: dove va la prossima nota (il **cursore d'inserimento**), quale altezza indica una
lettera, quali pause riempiono una battuta, e i due comandi che i tasti manderanno. I tasti veri e
propri, il cursore disegnato sulla pagina e Annulla/Ripeti nel menu arrivano con F2.22a2; questa
parte è il modello, provato da solo.

```rust
// Where the next event goes (view state, never saved).
pub struct Caret { pub voice: VoiceId, pub bar: BarId, pub offset: Duration }

let caret = Caret::start(&doc, &selection, in_sight)?;          // from the selection
let pitch = caret.letter(&doc, Step::E)?;                         // the key E, at concert pitch
editor.execute(&Command::Overwrite(NewEvent { at: caret.placement(), body }))?;
let caret = caret.after(editor.document(), value)?;              // past what was entered
editor.execute(&Command::ShiftPitch { notes, shift: PitchShift::SemitoneUp })?; // ↑
```

**Il cursore d'inserimento** (SI1). Un valore semplice, come la selezione: vive nella vista, mai
nel documento né nella cronologia. `Caret::start` lo mette al cursore della selezione (l'accordo
di una nota selezionata, la prima battuta di un intervallo sul rigo dell'ancora, oppure, senza
selezione, la prima battuta in vista sul primo rigo). Si ferma solo sulle **fermate**: l'inizio di
un evento della sua voce, l'inizio di un buco, l'inizio di una battuta vuota e la fine della
partitura. `step` va alla fermata precedente o successiva (ogni battuta ne ha una, quindi basta
sempre una battuta), `after` va oltre ciò che è stato inserito (nella battuta dopo, se finisce su
una stanghetta), `is_valid` dice alla vista che un annulla ha tolto la sua battuta.

**Sovrascrivere** (`Command::Overwrite`, SI2). Il comando che ADR-0026 V2 lasciava a questo passo:
"cancella l'intervallo, poi inserisci". Rifiuta un cursore dentro un evento (`InsideEvent`) e
uno spazio che taglierebbe un gruppo irregolare (`OverwritesTuplet`; da F2.22c2c1 un cursore dentro
un gruppo scrive dentro di esso, vedi "I gruppi irregolari nell'inserimento note"); aggiunge battute in
fondo alla partitura quando la nota ne ha bisogno, ognuna con una pausa di battuta intera nella
prima voce di ogni rigo; cancella gli eventi della voce che cominciano sotto la nota nuova (un
evento che comincia sotto e dura di più se ne va intero, la musica dopo non si sposta); inserisce
la nota (una catena di legature di valore oltre la stanghetta, come `EnterEvent`); e riempie il
resto della sua ultima battuta di pause. Un'acciaccatura, o un evento dentro un gruppo irregolare,
si inserisce nello spazio libero come fa `EnterEvent`. Un comando, un passo di annullamento.

**Le pause** (SI3). Scritte come eventi, così si selezionano, si leggono ad alta voce e si
cancellano come tutto il resto: una battuta intera è una pausa di battuta intera; una battuta
libera prende prima i valori più lunghi; altrimenti il buco si taglia secondo i movimenti di
`MeterMap` (ADR-0019). Una parte di movimento prende valori semplici che cominciano su un multiplo
di sé stessi (una semicroma, poi una croma, dopo una nota semicroma); un movimento intero è una
pausa sola (una semiminima puntata in 6/8); più movimenti interi si uniscono solo quando la pausa
unita comincia su un multiplo della propria lunghezza, contando dall'inizio della battuta: una
pausa di minima sul terzo movimento del 4/4, mai sul secondo (Gould). La funzione privata
`rest_values` fa i conti, `fill_rests` scrive gli eventi.

**L'altezza di una lettera** (SI5). `Caret::letter` risponde l'altezza che inserisce un tasto A–G,
in suoni reali: l'alterazione dell'armatura che mostra la parte (Fa è Fa♯ in Sol maggiore),
l'ottava più vicina alla nota precedente della voce (entro una quarta), oppure alla linea centrale
della chiave per la prima nota, e la trasposizione dello strumento (il Re scritto di un clarinetto
in Si♭ è un Do reale). `note_above` (Maiusc+lettera) e `interval_above` (Alt+2…9) aggiungono a un
accordo sopra la sua nota più alta. La linea centrale della chiave viene da
`Clef::bottom_line_index`, che prima era copiata due volte nell'incisore (`cell` e `primitive` di
`notation-layout`): ora c'è una sola funzione, nel modello.

**Un semitono, un'ottava** (`Command::ShiftPitch`, SI6). ↑ e ↓ lo manderanno. Sull'altezza scritta:
la nota della tonalità che suona il bersaglio, se c'è (La su in Fa maggiore è Si♭), altrimenti
salendo si alza la nota della tonalità sotto (Do su è Do♯) e scendendo si abbassa quella sopra (Re
giù è Re♭); l'ottava tiene la grafia. Una catena di legature di valore si sposta intera, una volta
sola anche se ne sono elencate più note.

**Costo.** Ogni comando tocca le celle sotto la nota e il buco dopo. Il benchmark `overwrite_note`
(in `benches/editor.rs`, 64 semiminime scritte sopra la musica all'inizio delle battute) misura
circa 1,5 milioni di istruzioni per il lotto sulla partitura pesante: circa 24 000 per pressione di
tasto, intorno a 0,02 ms, contro un budget di 1 ms.

**Test** (`step_input_tests.rs`): le pause in 4/4, 3/4, 6/8, 12/8, 5/8 (2+3), in una battuta in
levare e in una battuta libera; la sovrascrittura di eventi più corti e più lunghi, oltre la
stanghetta, in fondo alla partitura (battute aggiunte, annullate in un passo), i rifiuti e il caso
del gruppo irregolare; l'inizio, le fermate e i movimenti del cursore; lettere vicino alla nota
precedente e alla chiave, in una tonalità, su un clarinetto in Si♭; note e intervalli aggiunti a un
accordo; semitoni in Do e Fa maggiore, ottave, una catena di legature spostata una volta; e un test
a proprietà che mescola sovrascritture e spostamenti casuali con i comandi casuali di
`command_tests` sul documento ricco (valido dopo ogni comando, invariato dopo un rifiuto,
fai–annulla–ripeti esatto, l'originale ritrovato annullando tutto). Per condividerli, `random_command`, `OPS` ed
`expected_refusal` di `command_tests.rs` ora sono `pub(crate)`: i due test a proprietà pescano dagli
stessi comandi casuali.

**Per l'interfaccia** (F2.22a2a). `Caret::event` nomina l'evento non di abbellimento che comincia
nel punto del cursore, così la finestra può selezionare quello su cui sta il cursore; alla fine di
una battuta guarda l'inizio della battuta seguente, dove un inserimento alla fine della partitura
mette il suo evento. Il suo test è in `the_caret_walks_its_stops`.

#### I comandi di modifica dell'inserimento passo passo (`step_input`, F2.22c1)

**Cosa sono** (precisazioni L2 e L4 dell'ADR-0066). Due comandi che cambiano ciò che è stato
scritto senza riscriverlo, così gli eventi modificati tengono i loro ID (la selezione, il lettore di
schermo e la vista DAW continuano a seguirli):

- `Command::ChangeDuration { event, value }` dà a un evento un nuovo valore scritto dove si trova
  (una cifra o il punto con l'evento selezionato). `step_input::change_duration` tratta tre casi.
  Un'acciaccatura o un evento di una battuta libera prendono solo il valore (`EventChange::Value`);
  un membro di un gruppo irregolare cambia dentro il suo gruppo, nel suo tempo (F2.22c2c1, vedi "I
  gruppi irregolari nell'inserimento note"). **Più corto**: il valore cambia, poi `fill_rests` scrive pause sullo spazio
  liberato, raggruppate per movimenti (SI3). **Più lungo**: come `Overwrite`, si aggiungono battute
  alla fine della partitura (`add_bars_until`), si cancellano gli altri eventi della voce che
  cominciano dentro il nuovo spazio (`overwritten`), poi l'evento si scrive di nuovo; dentro la sua
  battuta è solo il nuovo valore, oltre le stanghette è una catena di legature la cui prima parte
  tiene gli ID, le teste e i segni dell'evento. Infine `fill_after` scrive le pause fino al
  prossimo evento della voce.

```rust
// Longer across the barline: one bar of parts after another, the first keeping the IDs.
loop {
    let to = if at == last.bar { last.offset } else { length_here };
    push_parts(&mut parts, id_here, from, to.checked_sub(from)?, Rational::ONE)?;
    // … next bar, from its start
}
write_parts(tx, voice, &event, &parts)?;
```

- `Command::TieForward { notes }` è il tasto `+`. `tie_target` trova, per una testa, la testa
  esattamente della stessa altezza nell'accordo (non acciaccatura) della sua voce che comincia dove
  finisce il suo accordo (nella battuta seguente quando finisce sulla stanghetta). Ogni testa
  elencata che può ricevere una legatura la riceve (`EventChange::Tie`); quando nessuna può, quelle
  già legate lì vengono slegate, così `+` fa da interruttore; quando non cambia proprio niente il
  comando viene rifiutato con il nuovo `DocumentError::NothingToTie`.

**Due pezzi condivisi, non copiati.** `rewrite::write_parts`, la scrittura di un evento spezzato
del cambio di metro (la prima parte tiene gli ID dell'evento, ogni testa legata alla parte
seguente), ora riceve le parti con dei `BarId` veri invece di un indice della griglia, così il
comando nuovo la chiama direttamente. `fill_after` è il passo 7 di `overwrite` (il 6 prima di F2.22c2a), tirato fuori perché
entrambi i comandi riempiano allo stesso modo la fine dell'ultima battuta.

**Test** (`step_input_tests.rs`): più corto e più lungo in una battuta con l'ID tenuto, una pausa
di battuta intera che riceve un valore, oltre la stanghetta con battute aggiunte e un annulla, un
nuovo valore di un membro di gruppo irregolare che non entra (`DoesNotFitTuplet` da F2.22c2c1), `+` che lega oltre la stanghetta, slega, e rifiuta senza un
vicino di quell'altezza. Il test a proprietà ora mescola i due comandi con i comandi casuali di
`command_tests`.

#### Le voci nell'inserimento passo passo (`step_input`, `edit`, F2.22c2a)

**Che cos'è** (precisazioni M1–M4 dell'ADR-0066, ADR-0026 §16). Fino a oggi le voci di un
documento le creava solo il costruttore, e niente poteva aggiungerne una dopo. L'inserimento note
ha bisogno di una seconda voce su un rigo nel momento in cui l'utente ci scrive, quindi la voce è
diventata un oggetto del livello delle modifiche, e `step_input` ha guadagnato le funzioni che
nominano, creano e usano le voci.

**Una voce come oggetto.** `Object::Voice { id, home_staff }` e `ObjectRef::Voice(id)`. Inserirne
una (`Document::place_voice`) **accoda** una voce vuota, un pezzo vuoto per battuta, allo strumento
che possiede `home_staff`, e la registra nell'indice delle voci. Accodare conta: l'indice delle
voci tiene la posizione di ogni voce nel suo strumento, e il motore di incisione ordina le voci di
un rigo secondo quella posizione (gambi in su per la prima), quindi una voce messa altrove
sposterebbe le altre. Toglierne una (`take_voice`) è rifiutato con il nuovo
`DocumentError::VoiceNotRemovable` a meno che la voce sia l'**ultima** del suo strumento e
**vuota**: nessun evento, nessun gruppo irregolare, nessuna dinamica, forcella o regola di passaggio
che la nomini. Solo un annulla toglie una voce, e la trova sempre in quello stato, perché le
modifiche che l'avevano riempita vengono annullate prima.

```rust
let last = v.checked_add(1) == Some(instrument.voices.len());
let empty = voice.content.tuplets.is_empty()
    && voice.content.chunks.iter().all(|c| c.events().is_empty());
if !(last && empty && unnamed) {
    return Err(DocumentError::VoiceNotRemovable(id));
}
```

**Dare un nome a una voce.** `staff_voice(doc, staff, rank)` è la "voce `rank + 1`" di un rigo: la
voce numero `rank` del suo strumento che ha quel rigo come casa. `voice_rank` fa l'inverso. La voce
1 è quella disegnata con i gambi in su, come in MuseScore e Dorico.

**Crearla con la prima nota.** `staff_voice_for_entry(tx, staff, rank)` gira dentro la transazione
dell'inserimento: aggiunge voci vuote al rigo finché la voce `rank` esiste e ne restituisce l'ID.
Non c'è un `Command` apposito, perché un comando non potrebbe restituire il nuovo ID alla
finestra. Un solo annulla toglie poi insieme la nota, le sue pause e la voce.

**Il punto d'inserimento in un'altra voce.** `Caret::in_voice(doc, voice)` tiene battuta e
posizione del punto d'inserimento nella nuova voce; quando quel punto cade dentro un suo evento,
torna all'inizio dell'evento, così l'inserimento successivo sovrascrive l'evento invece di essere
rifiutato.

**Pause prima della nota** (precisazione M4). `overwrite` ha un nuovo passo 5, `fill_before`: il
vuoto della voce che finisce al punto d'inserimento, dentro la sua battuta, viene scritto con pause
raggruppate per movimenti (SI3). La voce 2 inserita sul terzo movimento di una battuta in 4/4
comincia con una pausa di minima. Nella voce 1 le fermate del punto d'inserimento lo rendono raro:
un inserimento in una battuta lasciata vuota da *Inserisci battute*, lontano dal suo inizio. Tre
test esistenti che inserivano a metà di una battuta vuota ora si aspettano quelle pause.

**Chi la segue.** L'insieme delle modifiche elenca la voce in `inserted()` o `removed()`. Non
disegna niente, quindi il piazzamento delle pagine la esclude dagli oggetti che fanno ripiazzare
ogni sistema. Un annulla che toglie una voce riporta anche celle la cui voce non esiste più. Il
motore di incisione (`mark_cells`) non può più risalire al loro strumento, quindi reincide quelle
battute, e quelle ai lati, su ogni rigo. La riproduzione ricostruisce la sua esecuzione, come già
faceva per una voce sconosciuta.

**Test** (`step_input_tests.rs`): la prima nota della voce 2 la crea (pause prima e dopo, un
annulla, il ripristino), la voce 3 crea le voci 2 e 3 (la voce 2 resta vuota, senza pause), il punto d'inserimento tiene il suo posto
in un'altra voce, una voce con eventi o non ultima è rifiutata (e un doppio inserimento), un
inserimento dentro un vuoto scrive le pause prima di sé. Il test di proprietà ora estrae anche
inserimenti nelle voci 2–4 di righi a caso (`voice_entry`), con annulla e ripristino: in un giro
97 su 99 sono riusciti, quindi non è vuoto.

#### I gruppi irregolari nell'inserimento note (`tuplet_input`, F2.22c2c1)

`src/tuplet_input.rs` (passo F2.22c2c1, ADR-0066 M11–M12 e le precisioni P1–P10 del proprietario del
2026-12-24, ADR-0026 §18) insegna all'inserimento note i gruppi irregolari: crearne uno al cursore,
scrivere dentro un gruppo, scrivere sopra un gruppo e disfare un gruppo di sole pause.

```rust
// A triplet of eighths on beat 1: three triplet rests, then the bar's rests by the beats.
editor.execute(&Command::OverwriteTuplet {
    at: Placement::new(voice, bar, Duration::ZERO),
    tuplet: Tuplet::new(3, 2, NoteValue::plain(BaseValue::Eighth))?,
})?;
// A C at the same caret now goes INTO the triplet, as its first eighth.
editor.execute(&Command::Overwrite(NewEvent { at, body: c5_eighth }))?;
// A tuplet of rests alone becomes plain rests again (the second Delete).
editor.execute(&Command::ClearTuplet(triplet))?;
```

**Lo spazio di un gruppo si ricava.** Il documento tiene un gruppo come rapporto, unità e genitore;
sono i suoi membri a nominarlo. `span_of` trova dove sta: dal suo primo membro, per `normal × unità`
scalato dai gruppi che lo contengono. Nessun inizio viene memorizzato, quindi niente può diventare
vecchio (ADR-0003). Uno `Span` porta anche il fattore dei membri (2/3 per una terzina) e l'unità.

**In quale gruppo scrive il cursore** (P3). Il cursore resta solo una voce, una battuta e una
distanza. `containing` guarda i gruppi con un membro nella battuta del cursore e sceglie il **più
interno** il cui spazio contiene il cursore: sul primo membro di un gruppo è il gruppo stesso, così
scrivere all'inizio di una terzina scrive dentro di essa, come in MuseScore. `Overwrite` lo chiede
subito dopo il controllo "non dentro un evento", e passa un cursore dentro un gruppo a
`overwrite_in_tuplet`.

**Coperto o tagliato** (P6). `overwritten_in` sostituisce il vecchio `overwritten`: per un inserimento
scritto in un gruppo *contenitore* (`None` fuori dai gruppi) se ne vanno i membri del contenitore, un
gruppo annidato in esso se ne va **intero** quando l'inserimento lo copre tutto, e uno coperto in
parte rifiuta con `OverwritesTuplet`, che ora significa "taglierebbe un gruppo irregolare".
`delete_doomed` cancella gli eventi, poi toglie ogni gruppo coperto con `RemoveTuplet`. La stessa
funzione serve `Overwrite`, la pausa di battuta intera e `ChangeDuration`, così una minima scritta dal
primo movimento sopra una terzina sul secondo toglie la terzina con le sue pause.

**Dentro un gruppo** un inserimento si misura nel tempo del gruppo e deve finire entro la sua fine,
altrimenti `DoesNotFitTuplet` («Non entra nel gruppo irregolare»). Il nuovo evento si scrive **prima**
di cancellare ciò che copre: cancellare prima tutti i membri farebbe togliere a `delete_events` il
gruppo rimasto vuoto (ADR-0026 V6) e l'inserimento non avrebbe più dove andare; il controllo locale
vede solo lo stato finale. Lo spazio dopo si riempie con `tuplet_rests`: valori semplici allineati
all'**unità** fino al suo multiplo successivo, poi pause dell'unità. Una semicroma all'inizio di una
terzina di crome lascia una pausa di semicroma, poi le altre due crome restano.

**Creare un gruppo** (`overwrite_tuplet`, P2, P4). Rifiutato dentro un evento; annidato nel gruppo in
cui sta il cursore (la sua lunghezza scalata dal fattore del genitore, rifiutato con
`DoesNotFitTuplet` oltre la fine del genitore; la modifica rifiuta una profondità > 4 con
`TupletTooDeep`); al livello più alto si aggiungono battute in fondo alla partitura e un cursore alla
fine passa nella nuova battuta (`room_at_the_top`), e un gruppo che attraverserebbe la stanghetta
viene rifiutato (`TupletCrossesBarline`). Poi ciò che copre viene sovrascritto, lo spazio prima
riceve pause (M4), `write_tuplet` aggiunge il gruppo e le sue `actual` pause dell'unità, e il resto
dello spazio dopo riceve pause: per movimenti al livello più alto, allineate all'unità del genitore
dentro un gruppo.

**Una durata nuova dentro un gruppo** (`change_duration_in_tuplet`, P8): più corta, il valore cambia e
lo spazio liberato riceve `tuplet_rests`; più lunga, i membri seguenti vengono sovrascritti come
sopra, dentro il gruppo.

**Disfare un gruppo di pause** (`clear_tuplet`, P7): rifiutato con `TupletHasNotes` se un membro è un
accordo; le pause che lo sostituiscono si scrivono prima (nell'unità del genitore quando è annidato,
per movimenti al livello più alto, una pausa di battuta intera quando il gruppo riempiva da solo la
battuta), poi il gruppo se ne va con `RemoveTuplet`. Il formato del file non cambia: i gruppi
irregolari erano già salvati.

**Test.** `src/tuplet_input_tests.rs` (8 casi): una terzina scritta con le sue pause e annullata;
inserimenti dentro una terzina (dentro di essa al suo inizio, una semiminima che prende due crome, una
semicroma che lascia una pausa di semicroma, una semiminima che non entra); un gruppo tolto intero o
rifiutato quando tagliato, e da una pausa di battuta intera; la stanghetta e la fine della partitura;
una terzina annidata, e una che non entra nel genitore; una durata nuova dentro; un gruppo di pause
reso semplice (per movimenti, battuta intera, annidato) e rifiutato con una nota; una pausa inserita
dentro e il rifiuto "dentro un evento". Il test a proprietà dell'inserimento note estrae due passi in
più (6: un gruppo con i rapporti di MuseScore a un cursore a caso; 7: un gruppo della voce disfatto);
sul documento ricco circa tre su quattro di ciascuno riescono, il resto sono rifiuti attesi.
F2.22c2c2 aggiunge quattro casi (un accordo tenuto con la sua direzione del gambo, una pausa tenuta
che annida e i rifiuti di `keep`, `holds_only_rests`, il cursore che percorre una terzina), e il
passo 6 del test a proprietà tiene l'evento al cursore una volta su due.

**Tenere l'evento selezionato** (F2.22c2c2, ADR-0066 T1). `OverwriteTuplet` ha un terzo campo,
`keep: Option<EventId>`. Con `Some(evento)` l'evento che comincia in `at` non viene sovrascritto: è
tolto dall'elenco di ciò che se ne va, e `write_tuplet` lo sposta nel nuovo gruppo al posto della
prima pausa, con un `Edit::Replace` che cambia solo il suo gruppo (`Event::set_tuplet`). Il suo ID
resta, quindi sopravvive tutto ciò che il documento appende a quell'ID: la direzione del gambo
scelta, le legature e gli scostamenti delle teste, le acciaccature. Prima `check_keep` rifiuta, con
il nuovo `NotTupletStart`, un evento che non comincia esattamente in `at` nella voce, un accordo di
abbellimento, o uno il cui valore non è l'unità del gruppo (una pausa di battuta intera non va mai
bene: non ha un valore).

```rust
// Ctrl+3 on a selected quarter D: D stays, a triplet of quarters is built around it.
editor.execute(&Command::OverwriteTuplet {
    at: Placement::new(voice, bar, d_offset),
    tuplet: Tuplet::new(3, 2, NoteValue::plain(BaseValue::Quarter))?,
    keep: Some(d),
})?;
```

**È un gruppo di sole pause?** `holds_only_rests(doc, gruppo)` (pubblica) risponde se ogni membro,
gruppi annidati compresi, è una pausa: è ciò che Canc chiede prima di mandare `ClearTuplet` (T6).

**Il cursore dentro un gruppo** (un bug corretto in F2.22c2c2). `Caret::after` spostava il cursore
della lunghezza scritta dell'inserimento; dentro una terzina di semiminime è una semiminima invece
di un sesto, quindi il cursore cadeva dentro il membro successivo e la seconda lettera veniva
rifiutata. Ora trova l'evento inserito al cursore e moltiplica il valore per il rapporto della
catena dei suoi gruppi (`chain_ratio`). Lo screenshot `score-window-tuplet` ha mostrato il bug: delle
tre lettere entrava solo la prima.

#### Spostare le note in un'altra voce, svuotare le battute (`voice_move`, `clear_bars`, F2.22d1)

Due comandi composti del passo F2.22d1 (ADR-0066 M7, le precisioni U1–U6 del proprietario del
2026-12-26) e una domanda sulla selezione.

```rust
// The window: one command per unit, in one transaction; a refused unit stays where it is.
for unit in voice_move_units(document, &notes, rank) {
    let moved = tx.execute(&Command::MoveToVoice { notes: unit, rank });
}
// Delete on a range.
editor.execute(&Command::ClearBars(range))?;
```

**`src/voice_move.rs`.** `voice_move_units` divide le note selezionate in **unità** che si spostano
insieme o per niente: le note di un accordo, una catena intera di legature di valore, un intero
gruppo irregolare di primo livello. Le note già nella voce di arrivo, e gli abbellimenti da soli,
restano fuori. `MoveToVoice` trova la voce di arrivo sul rigo di casa dell'accordo, o la crea con
quelle prima di lei, poi per ogni accordo:

- **Si spostano tutte le sue note:** si sposta l'evento stesso con il suo ID (`Edit::Replace` con
  un'altra voce), quindi legature di portamento, articolazioni, gambo forzato e scostamenti di
  esecuzione lo seguono senza copie; i suoi abbellimenti vengono con lui (`move_graces`).
- **Se ne spostano alcune:** diventano un nuovo accordo dello stesso valore; le teste tengono i loro
  ID, quindi le legature di valore e la selezione restano valide.
- **Nella voce di arrivo c'è già un accordo:** stesso inizio e stesso valore, le note si uniscono a
  lui (`join_slurs` riassegna le legature di portamento); ogni altro caso è `VoiceOccupied`.
  `make_room` sostituisce le pause e scrive il resto del vuoto con pause secondo i movimenti.
- **Al loro posto:** una pausa dello stesso valore; `drop_lone_rests` svuota una voce 2–4 a cui
  nella battuta restano solo pause.

Un gruppo irregolare passa da `move_tuplet`: ogni suo accordo dev'essere nominato per intero,
altrimenti `OverwritesTuplet`; viene riscritto nella voce di arrivo con gli stessi ID.

**`src/clear_bars.rs`.** `ClearBars(range)` cancella gli eventi delle voci il cui **rigo di casa** è
nell'intervallo, le dinamiche lì e le forcelle che stanno tutte dentro, poi scrive una pausa di
battuta intera nella prima voce di ogni rigo. Una cella che ha già solo quella pausa non viene
toccata, così svuotare battute vuote non registra un passo di annullamento. Chiavi, armature, tempi,
linee d'ottava, ritornelli e interruzioni restano.

**`Selection::break_bars`** (`navigate.rs`, U8) risponde con le battute *prima delle quali* agisce
un'interruzione: quella dopo l'ultima selezionata, e per un intervallo di più battute anche la sua
prima; mai la prima battuta della partitura, né una oltre l'ultima. Il documento tiene "prima della
battuta X" (ADR-0059 BR2).

**Test.** `voice_move_tests.rs` (6) e `clear_bars_tests.rs` (3); il test a proprietà dell'inserimento
note estrae anche questi due comandi, con annulla, ripristina e `validate` dopo ognuno.

#### Dinamiche e forcelle da una selezione (`dynamic_input`, F2.22f1)

La finestra non sa dove va una dinamica: lo decide il modello, con le regole AB1–AB6 dell'ADR-0066.
`DynamicMark::from_text` legge quello che l'utente scrive: i venticinque segni con un nome, maiuscole o no, e
tutto il resto come testo libero senza livello di esecuzione; `text` fa il contrario. I due elenchi di comandi
si preparano senza toccare il documento:

```rust
let commands = dynamic_commands(doc, &selection, &DynamicMark::from_text("mf")?)?;
// One transaction: AddMark for each instrument, ChangeMark where a sign is already there.
```

**Dove.** `spans` parte da `Selection::ottava_spans`, che dà un tratto per rigo, e unisce quelli dello stesso
strumento: un segno solo, sul rigo più alto fra quelli toccati, che l'incisione disegna fra i due righi del
pianoforte. La dinamica va all'inizio del tratto; la forcella arriva alla sua fine, che è l'inizio della nota
seguente. Se la fine è la stanghetta, `at_barline` la scrive come inizio della battuta dopo (ADR-0024 §8): è lo
stesso istante, ma solo così tocca la dinamica che sta lì, e le due stanno su una riga.

**Che cosa sostituiscono.** Una dinamica già nel punto, o selezionata, cambia con `ChangeMark` e tiene il suo ID;
lo stesso vale per una forcella selezionata. Una forcella sopra un'altra la rifiuta il controllo del modello
(`HairpinOverlap`). Un elenco vuoto vuol dire che non c'è niente da cambiare.

**Test.** `dynamic_input_tests` e il passo 14 del test a proprietà di `step_input_tests`, con annulla e ripeti.

#### Legature di portamento e grafia di una nota (`slur_input`, `key_input`, F2.22f2)

Le regole AB7–AB10 dell'ADR-0066 stanno nel modello, che prepara comandi già esistenti:

```rust
let commands = slur_commands(doc, &selection)?;       // S on a selection
let command = slur_between(doc, first, last)?;        // S twice in note input
let commands = next_spelling_commands(doc, &notes)?;  // J
```

**Quali note unisce S.** `slur_commands` tiene, per ogni strumento, il primo e l'ultimo accordo selezionato
nell'ordine della partitura (`comes_before`): una legatura non esce dal suo strumento. Con un accordo solo,
`next_chord` cerca il seguente nella sua voce, oltre le pause e gli abbellimenti. In un intervallo di battute
`range_pairs` fa lo stesso per ogni voce. Senza due note da unire c'è l'errore `NoNoteToSlur`; una legatura con
gli stessi estremi non viene raddoppiata.

**Il lato** resta automatico, finché `slur_side_command` non lo fissa: gli estremi e l'ID non cambiano.

**Il giro delle grafie.** Sulla linea delle quinte i nomi di uno stesso suono distano dodici posti, e quelli con
al massimo due alterazioni vanno da −15 a 19: tre nomi per suono, due per Sol♯/La♭. `next_spellings` li ordina
per numero di segni, poi i diesis prima dei bemolli, e comincia da quello dopo il nome di adesso. Non c'è niente
da ricordare fra una pressione e l'altra: il nome scritto dice già a che punto si è. Il cambio è una
trasposizione di alcuni gradi e zero semitoni, quindi il suono non può cambiare.

**Test.** `slur_input_tests` (7) e il passo 15 del test a proprietà di `step_input_tests`.

#### Linee di ottava e valori normali (`ottava_input`, `plain_values`, F2.22d2a)

Quello che il menu *Aggiungi* della finestra fa al documento (passo F2.22d2a, ADR-0066 V3–V8).

```rust
// The window: one line per staff the selection touches, everything in one transaction.
for (staff, start, end) in selection.ottava_spans(document)? {
    commands.extend(add_ottava_commands(document, staff, start, end, kind)?);
}
// One command per run of tuplets that follow one another.
for run in plain_value_runs(document, &events) {
    tx.execute(&Command::PlainValues(run))?;
}
```

**`src/ottava_input.rs`.** Nel modello una linea di ottava è **solo visiva**: le altezze sono salvate
come suonano, e sotto un'8va le note sono disegnate un'ottava più in basso (ADR-0024 §14). Chi mette
un'8va sopra note già scritte vuole il contrario: le note restano dove sono sul rigo e suonano
un'ottava sopra. Perciò non c'è un comando nuovo, ma un elenco di comandi esistenti per una sola
transazione:

- `Selection::ottava_spans` dice dove va la linea: su ogni rigo, dall'inizio del primo evento
  selezionato alla fine dell'ultimo, oppure le battute intere di un intervallo. Una fine sulla
  stanghetta è data come fine della battuta precedente, così la linea resta con le sue battute.
- `add_ottava_commands` risponde con `AddMark` e poi un `ShiftPitch` per ogni ottava, per **tutte** le
  note sotto la linea, in ogni voce disegnata su quel rigo. La linea viene per prima: se ce n'è già
  un'altra, il rifiuto arriva prima che qualcosa si muova.
- `remove_ottava_commands` fa l'esatto contrario, per Canc.

Le note legate hanno una sola altezza, quindi si muovono insieme. Una linea che coprirebbe una nota ma
non una legata a essa è rifiutata (`DocumentError::TieLeavesOttava`); togliere una linea così (un file
può averla) lascia stare il suono di quelle note, perciò una linea si può sempre togliere.

**`src/plain_values.rs`.** `PlainValues(tuplets)` toglie i gruppi irregolari e tiene il valore
**scritto** delle loro note: tre crome di una terzina diventano tre crome normali. Prende fuori i
membri con i loro abbellimenti, toglie i gruppi (prima quelli annidati), poi rimette i membri uno dopo
l'altro con gli stessi ID, così legature, gambi e selezione restano. Un membro che attraversa la
stanghetta è diviso in parti legate (`write_parts`, in comune con il cambio di durata). Quello che le
note ora coprono è sovrascritto come da una nota allungata; quello che una duina libera diventa pause.

`plain_value_runs` raccoglie i gruppi selezionati in **serie**: quelli che si seguono senza spazi sono
un solo comando, perché il primo da solo crescerebbe sopra il secondo e sarebbe rifiutato. Prende
sempre il gruppo più esterno. `Selection::has_tuplet` dice alla finestra se c'è qualcosa da fare.

**Test.** `ottava_input_tests.rs` (5) e `plain_values_tests.rs` (8); il test a proprietà
dell'inserimento li estrae entrambi, con annulla, ripristina e `validate` dopo ognuno.

#### Armature di chiave e ritrascrittura (`key_input`, F2.22d2b)

Quello che *Armatura di chiave…* e *Riscrivi secondo l'armatura* fanno al documento (passo F2.22d2b,
ADR-0066 V9–V10, Q1–Q9). Come per le linee di ottava non c'è un comando nuovo: due funzioni preparano
comandi esistenti, e la finestra li esegue in una transazione.

```rust
// The key from the start of `bar` to the next change: no command, or one.
let commands = key_commands(document, bar, key)?;
// One pitch change per note foreign to its key.
let commands = respell_commands(document, &selection.notes(document))?;
```

**Una nuova tonalità.** `Selection::key_bar` risponde con la prima battuta selezionata. `key_commands` non
risponde niente se la tonalità è già in vigore lì; sulla prima battuta `SetInitial`; altrove `AddMark`,
oppure `ChangeMark` quando in quel punto c'è già un cambio, oppure `RemoveMark` quando la nuova tonalità è
quella in vigore subito prima, perché il cambio non direbbe niente.

**La ritrascrittura.** Ogni grafia ha un posto sulla **linea delle quinte** (… Si♭, Fa, Do, Sol, Re …, poi
i diesis). Le sette note di una tonalità sono sette posti di seguito; intorno ci sono le due grafie comuni
degli altri cinque suoni, sei posti in giù e cinque in su. Una nota dentro quei diciassette posti resta
come l'ha scritta l'utente: in Do maggiore sia Do♯ sia Re♭.

```rust
// The ordinary spellings of a key of `fifths`, on the line of fifths.
if (fifths - 6..=fifths + 10).contains(&place) {
    return 0;
}
```

Una nota fuori (Mi♯, Do♭, un doppio diesis) prende la grafia che l'inserimento MIDI darebbe al suo suono
(ADR-0023 §6). Due grafie di un suono distano dodici quinte, e dodici quinte in giù sono un grado in su
sul rigo: riscrivere è trasportare di qualche **grado** e di **zero semitoni**, quindi il suono non può
cambiare, e Si♯3 diventa Do4 da solo. La tonalità e la grafia sono quelle che legge l'esecutore, così un
clarinetto è riscritto nella sua armatura. Una catena di note legate è una nota sola, guardata dove
comincia (`chain_start`); le note microtonali non si toccano.

**Test.** `key_input_tests.rs` (8): fra questi tutte le 49 grafie fino alla tripla alterazione nelle trenta
tonalità, il cui suono non deve cambiare e di cui esattamente 32 vengono riscritte. Il test a proprietà
dell'inserimento li estrae entrambi, con annulla, ripristina e `validate` dopo ognuno.

#### La ripetizione di battuta (`repeat_input`, F2.22d3)

Il modello conosce le ripetizioni di battuta da F1.10b (ADR-0025 §6); questo passo permette all'utente di
metterle (ADR-0066 R1–R10).

```rust
editor.execute(&Command::RepeatBars { range, span: BarRepeatSpan::One })?; // a sign in every bar
document.repeated_bar(staff, bar);               // the bar whose music is played there
```

**Una sola serie.** Un `BarRepeat` copre più battute, e tutte ripetono l'unica battuta scritta prima di lui.
Due ripetizioni affiancate sarebbero sbagliate: la seconda ripeterebbe una battuta sotto un segno, che non
contiene eventi, e suonerebbe silenzio. Per questo `plan` unisce le serie toccate dai segni nuovi, da
entrambi i lati, e solo dopo controlla che prima ci sia una battuta e che tutte durino quanto lei. La
musica se ne va con `clear_bars::empty`, condivisa con `ClearBars`, che ora può non lasciare proprio niente
invece di una pausa di battuta intera (`Leave`).

**Togliere i segni.** `ClearBars` taglia ogni serie al primo segno nell'intervallo (`cuts`): spariscono anche i
segni dopo, che ripeterebbero la pausa rimasta. `BarRange::bar_repeats_cleared` li conta per il lettore di
schermo.

**Selezionare un segno.** Il suo ID indicherebbe tutta la serie, quindi un segno si seleziona come la sua
battuta sul suo rigo (`Selection::bar_repeat_sign`). In `navigate.rs`, `first_stop`, `last_stop` e `beyond` si
fermano su un segno come su un evento.

**Rifiuti**: `NothingToRepeat`, `BarRepeatLength`, `NotesOfAnotherStaff`, `InsideBarRepeat`, e le violazioni
`BarRepeatAcrossForm` e, per una nota scritta sotto un segno, `BarRepeatNotEmpty`.

**Test.** `repeat_input_tests.rs` (6): la musica sostituita e annullata, i segni messi in tre ordini diversi,
una serie tagliata, ogni rifiuto, le frecce, le note scelte. Il test a proprietà dell'inserimento mette
segni su battute a caso.

#### I segni di due e quattro battute (`repeat_input`, F2.22g)

Lo stesso comando mette i segni che ripetono due o quattro battute (ADR-0066 AG1–AG10): `span` dice quante.
Un «segno» ora è un gruppo di `span` battute, e una serie è una fila di gruppi che ripetono tutti le stesse
battute scritte.

```rust
let range = range.for_bar_repeats(document, BarRepeatSpan::Two)?; // whole groups, or why not
editor.execute(&Command::RepeatBars { range, span: BarRepeatSpan::Two })?;
document.bar_repeat_sign(staff, bar);                             // the first and last bar of a sign
```

**Quali battute.** `for_bar_repeats` accetta un intervallo fatto di gruppi interi. Una battuta sola si allarga
al suo gruppo quando le battute dopo non hanno note (`has_notes`); altrimenti, o oltre la fine della
partitura, risponde `BarRepeatGroup(span)`. La chiama anche la finestra, per sapere che cosa selezionare
dopo.

**Unire le serie.** `plan` unisce una serie vicina solo se ha lo stesso `span` ed è al passo con i gruppi
nuovi; ogni altro segno dà `InsideBarRepeat`. Ogni battuta si confronta poi con quella che ripete, quindi le
due battute di un gruppo possono avere durate diverse.

**Interruzioni.** Un'interruzione forzata non può cadere dentro un gruppo. `RepeatBars` rifiuta un gruppo che
ne scavalca una e `set_break` ne rifiuta una nuova lì: `BreakInBarRepeat`. Un file può contenerla, quindi
cambiarla o toglierla resta permesso. `bars_inside_repeat_signs` elenca le battute legate a quella prima, per
la divisione in sistemi.

**Una fermata sola.** `select_bar_or_sign` trasforma un clic su una battuta qualsiasi nel segno intero, e in
`navigate.rs` le frecce attraversano un segno in un passo.

**Test.** Altri cinque in `repeat_input_tests.rs`: gruppi di due e di quattro, una battuta che sta per il suo
gruppo, durate, interruzioni, una fermata sola. Il test a proprietà sorteggia i tre `span`.

#### Copiare e incollare la musica (`fragment`, `paste`, F2C.01a)

La metà del modello di taglia, copia e incolla (ADR-0070): un valore che contiene un pezzo di musica, e il comando
che lo scrive. I menu e i tasti sono della finestra (F2C.01b, "Taglia, copia, incolla e ripeti nella finestra"), gli
appunti di sistema sono di F2C.01c ("La musica negli appunti di sistema").

```rust
let fragment = Fragment::copy(document, &selection)?;       // a value, without any ID
let at = PastePlace::at_caret(document, &caret);            // staff, rank of the voice, bar, offset
editor.execute(&Command::Paste { at, fragment: Arc::new(fragment) })?; // one step of undo
```

**Un valore senza ID.** Un `Fragment` non nomina niente del documento da cui viene: eventi, gruppi irregolari e
righi sono indicati dal loro **posto** al suo interno (`EventPlace`, `NotePlace`, `VoicePlace`), i tempi si contano
dal suo inizio. Così resta valido qualunque cosa succeda a quel documento, e tutto ciò che si incolla è nuovo. I
tipi sono due (`FragmentKind`): un **passaggio**, cioè eventi di fila di una sola voce, e un **intervallo**, cioè
battute intere di uno o più righi con tutte le voci che ci abitano.

**`src/fragment.rs`.** `copy` legge la selezione. `Copier` copia ogni voce, ricorda il posto di ogni evento e di
ogni testa di nota, e solo alla fine risolve legature di valore e di portamento (`links`): se un estremo resta
fuori, la legatura si perde. Le note di abbellimento seguono quella che ornano. Rifiuti: `NothingToCopy`, `NotAPassage`
(più voci, o un buco fra le note), `CopyOverfullBar`, `CopyPartOfTuplet`, `CopyPartOfBarRepeat`. I campi sono
pubblici perché un frammento si leggerà da un testo che può arrivare da chiunque: `check` ne verifica la struttura
prima che l'incolla cambi qualcosa (`BrokenFragment`).

**`src/paste.rs`.** Il lavoro procede in quest'ordine:

1. **Il posto** (`room_for_passage`, `room_for_range`): si creano le voci mancanti, si aggiungono battute in fondo,
   un passaggio allunga una battuta libera. Un passaggio cancella ciò che inizia al suo interno nella propria voce,
   come quando si scrive; un intervallo parte da una stanghetta e svuota ogni voce dei suoi righi, con le
   dinamiche, le forcelle tutte dentro e le ripetizioni di battuta.
2. **Il piano** (`plan`): dove cade ogni evento, tagliato alle stanghette (`barline_parts`), e gli ID di tutte le
   sue parti. Una legatura di valore nomina la testa di nota a cui va, che può venire dopo o stare in un'altra voce:
   ogni ID deve quindi esistere prima di scrivere il primo evento.
3. **La scrittura** (`write_parts`): la prima parte tiene i segni, gli scostamenti e il gambo; la legatura propria
   dell'evento riparte dall'ultima (ADR-0026 R5). Una pausa di battuta intera diventa ciò che chiedono le battute
   nuove (`write_bar_rest`).
4. **Il resto**: i vuoti delle prime voci, le legature di portamento, i segni, le ripetizioni di battuta
   (`put_signs`, condivisa con `RepeatBars`).

**Segni che ne incontrano altri.** Una dinamica, una forcella o una linea d'ottava già presente cede il posto a
quella incollata se sta tutta dentro la destinazione. Se sporge fuori resta, e quella incollata si omette:
incollare non cambia mai la musica attorno. `Fragment::left_out` li conta dal `ChangeSet`.

**Fra strumenti.** Le altezze sono suoni reali, quindi il suono resta. Una legatura fra due righi di un pianoforte
si perde quando si incollano su due strumenti diversi.

**Rifiuti** dell'incolla: `NotEnoughStaves`, `PasteInFreeBar` (solo per un intervallo), `InsideEvent`,
`OverwritesTuplet`, `TupletCrossesBarline`, `BarRepeatLength`, quelli di `RepeatBars`, `NotWritable` per un silenzio
che nessuna pausa può scrivere, `BrokenFragment`.

**Test.** `paste_tests.rs` (18): un caso per ogni regola, tredici frammenti rotti, e un test a proprietà: un
intervallo a caso incollato su se stesso lascia la stessa musica, incollato in uno spartito di un altro metro è
valido o rifiutato. Il test a proprietà dell'inserimento ha due passi in più, il 19° (le proprietà delle battute,
scritto in F2.22b3 ma finora mai estratto) e il 20°, una copia e un'incolla a caso.

#### Battute inserite ed eliminate (`bar_input`, F2.22b1)

`Command::InsertBars` mette battute senza niente dentro, com'è giusto per chi importa un file. Chi inserisce una
battuta dalla finestra si aspetta invece una pausa di battuta intera su ogni rigo. `src/bar_input.rs`
(ADR-0066 AH1–AH4) aggiunge il comando composto, `Command::AddBars`:

```rust
pub(crate) fn add_bars(tx: &mut Transaction<'_>, at: BarIndex, count: u32) -> Result<(), CommandError> {
    insert_bars(tx, at, count)?; // the refusal inside a bar repeat gets a name of its own
    rest_bars(tx, at, count)
}
```

`rest_bars` scrive le pause nella prima voce di ogni rigo. La usa anche l'inserimento note quando scrive oltre la
fine della partitura (`add_bars_until`), così c'è un modo solo di fare una battuta nuova. Un unico comando vuol
dire un unico passo di annullamento.

**Dentro una ripetizione di battuta** l'inserimento è rifiutato con `DocumentError::InsertInBarRepeat`, distinto
da `InsideBarRepeat` perché la frase mostrata all'utente è un'altra.

**Quali battute nomina una selezione.** `Selection::bar_span` dà la prima e l'ultima; `key_bar` ora la usa.
`delete_bars_commands` prepara i `DeleteBars` per la selezione: solo le battute che contengono qualcosa di
selezionato, un comando per ogni serie di battute vicine, dall'ultima alla prima, così ogni indice resta giusto.

**Una sola indicazione metrica.** Le battute inserite all'inizio prendono il metro della vecchia prima battuta, che lo
conservava: il 4/4 compariva due volte. `AddBars` toglie il secondo (F2.22b3).

**Test.** `bar_input_tests.rs` (6): le pause su ogni rigo all'inizio, in mezzo e alla fine, le battute prima di
un'anacrusi, il rifiuto nella ripetizione, il limite di battute, le battute di una selezione, l'eliminazione. Il
test a proprietà dell'inserimento note ha un passo in più, il 16.

#### Metri e movimenti dalla finestra (`meter_input`, `rewrite`, F2.22b2)

I comandi sui metri c'erano da F1.11c. `src/meter_input.rs` (ADR-0066 AH5–AH10) è ciò che serve alla finestra
intorno a loro: testi letti e scritti, scelte da offrire, comandi preparati per una selezione.

```rust
let (meter, symbol) = parse_meter("7/8")?; // "C" gives 4/4 and MeterSymbol::Common
let change = MeterChange { meter, grouping: parse_grouping("2+2+3", &meter)?, symbol };
let command = set_meter_command(doc, bar, change, false)?; // None: it is there already
```

**Testi.** `parse_meter` legge `7/8` e `3+2+2/8`, anche con spazi; `meter_text` lo riscrive. Da F2.22b4 legge anche
`C` e `C|` (o `c`, `c|`, `¢`), e risponde il segno accanto al metro; `meter_sign_text` scrive ciò che mostra il campo,
segno compreso, mentre `meter_text` dà sempre i numeri, per i messaggi sulle lunghezze. `parse_grouping`
risponde a due domande insieme: l'`Option` esterna dice se il testo è valido, quella interna è il valore del
modello, dove `None` è il modo consueto di contare. `is_mixed` dice per quali metri non c'è un modo consueto (5/8,
7/8, 11/8…), e `grouping_choices` elenca i modi da offrire.

**Comandi.** `set_meter_command` sceglie `Rewrite`, o `KeepBars` quando il contenuto delle battute deve restare. Lo
stesso metro con un altro raggruppamento o un altro segno è sempre `KeepBars`: nessuna stanghetta si sposta. Da 4/4 a C
restano i raggruppamenti delle singole battute, e una ripetizione di battuta non lo rifiuta, come fa con un altro metro
(AI4).
`remove_meter_command` non risponde niente per la prima battuta. `beats_of` dà il metro comune alle battute
selezionate e il raggruppamento proprio della prima; `group_beats_commands` cambia solo le battute che ne hanno
bisogno.

**Una battuta vuota resta vuota** (AH8, precisazione di ADR-0026 R6). Prima una riscrittura trasformava ogni pausa
di battuta intera in pause da un quarto e da due quarti, e una partitura vuota da 4/4 a 3/4 se ne riempiva. Ora
`silent_bars` guarda gli eventi di una voce prima che si spostino:

```rust
enum Silence { No, Wanted, Written } // for each new bar, what one voice leaves in it
```

Una battuta nuova riempita da semplici pause riceve una sola pausa di battuta intera. La vecchia pausa tiene il suo
ID nella prima di queste battute. Una pausa con corona, in un gruppo irregolare o su un altro rigo dice qualcosa di
suo e resta com'è scritta. Si misurano solo le pause: misurare anche ogni nota rendeva l'intera riscrittura più cara
del 20 %, e la CI l'ha rifiutata. La musica di una battuta troppo piena che sta sopra delle pause viene scritta lo
stesso (`Silent::keep`), quindi non si perde niente e la sovrapposizione è rifiutata come prima. Quando l'ultima battuta della partitura risulta più lunga della musica che le resta,
`short_voices` trova le voci che arrivavano alla fine, e delle pause riempiono ciò che manca.

**Un'indicazione metrica si può selezionare.** `Selected::Meter(BarId)`: un'indicazione metrica non ha un ID, e il
numero della sua battuta indica già la stanghetta. `BarId::meter_target` accende il bit più alto di quel numero,
l'impaginazione lo scrive nelle cifre disegnate e `Document::selectable` lo rilegge.

**Un rifiuto tutto suo.** Un cambio di metro sopra una ripetizione di battuta ora è
`DocumentError::MeterInBarRepeat`: la frase di `InsideBarRepeat` parlava di segni vicini.

**Test.** `meter_input_tests.rs`: i testi all'andata e al ritorno, le scelte, i comandi, le battute vuote, la coda
della partitura. Il test di proprietà dell'inserimento note ha un 17° passo.

#### Le proprietà di una battuta (`bar_properties`, F2.22b3)

`src/bar_properties.rs` (ADR-0066 AH11, AH12, AH14) è ciò che serve alla finestra *Proprietà della battuta…*: che cos'è
una battuta (`bar_properties`), la sua durata come testo (`parse_length`, `length_text`) e i comandi che la rendono
qualcos'altro.

```rust
let new = BarProperties { irregular: Some(IrregularBar { length, kind: BarKind::AlignEnd }), uncounted: true, restart: None };
let commands = bar_properties_commands(doc, bar, new)?; // only what differs: ResizeBar, SetUncounted…
```

**Le pause seguono la durata.** `Command::ResizeBar` è `SetIrregularBar` con le battute mantenute, poi le pause: una
battuta più lunga viene riempita, una più corta perde le pause che non ci stanno più, e quella a cavallo della nuova
fine viene tagliata. Una battuta di sole pause riceve una pausa di battuta intera. Le note non si tolgono mai: la
battuta è allora troppo piena, uno stato valido. Una voce che finiva prima della battuta resta com'è. Sopra una
ripetizione di battuta il rifiuto è `LengthInBarRepeat`.

**Un levare cresce dall'inizio.** È la fine di una battuta, perciò quando diventa più lungo le sue note restano prima
della stanghetta successiva e le pause vengono davanti (`grow_at_start`): da un levare di 1/4 a un 4/4 normale, tre
movimenti di pausa e poi le stesse note. Tutte le voci si spostano insieme, con dinamiche, forcelle e linee d'ottava;
ciò che sta sulla stanghetta (una chiave, un'armatura, un tempo) no. I segni li sposta `rewrite::move_marks`, in comune
con il cambio di metro. Una battuta con troppa musica si sposta solo fino alla stanghetta.

**Una battuta che diventa levare perde l'inizio** (F2.22b5, `shrink_at_start`). È il percorso inverso: in un 4/4 con tre
movimenti di pausa e un Do, un levare di 1/4 contiene solo il Do. Prima se ne va il silenzio iniziale comune a tutte le
voci che hanno note, poi, se non basta, le pause in fondo. Così un levare reso normale e poi di nuovo levare torna com'era,
anche se finisce con delle pause. Le voci si spostano tutte della stessa quantità: se una suona dal primo movimento,
nessuna si muove. Una dinamica, o l'inizio di una forcella o di una linea d'ottava, che stava sul silenzio tolto va
all'inizio del levare. `marks_fit` controlla prima che ogni segno trovi posto: se due dinamiche finirebbero nello stesso
punto, se una linea resterebbe senza lunghezza o se una chiave, un'armatura o un tempo cadrebbe sulla stanghetta
iniziale, non si sposta niente. Nessun segno si perde, e il + dice che la battuta è troppo piena. Nei due versi, le voci
senza note non si spostano: `resize_bar` misura le loro pause sulla fine della battuta di prima, così ritrovano la pausa
di battuta intera.

**Un levare senza note** ha pause della sua stessa durata, una pausa di un quarto per un quarto, e non il segno di battuta
intera: lo decide `step_input::empty_bar_rests` per ogni comando che svuota una battuta, e un cambio di metro lascia
quelle pause come sono.

**Più piena o più corta.** `bar_fullness` risponde `More` per una battuta più lunga del suo metro o con musica oltre la
fine, `Less` per una più corta, niente per una libera.

**La battuta 1 dopo un levare.** `MeterMap::display_number` (`core-time`) partiva da 0 ogni volta che la prima battuta
era in levare. Se quel levare non era contato, la battuta dopo diventava 0. Ora solo un levare contato è 0, e la prima
battuta intera è 1 in ogni caso.

**Test.** `bar_properties_tests.rs` (16), un caso in più in `meter_map_cases.rs`; il test di proprietà dell'inserimento
note ha un passo in più, il diciottesimo.

#### Direzioni dei gambi scelte dall'utente (`stem`, `editor`, F2.22c2b)

`src/stem.rs` (passo F2.22c2b, ADR-0067, ADR-0066 M8–M10, le scelte N1–N7 del proprietario del
2026-12-24) aggiunge la terza **scelta di incisione** del documento: il gambo di un accordo forzato
in su o in giù. Quando non c'è una scelta l'incisore decide ancora da solo (la posizione delle note,
la voce, il gruppo con travatura); una scelta prevale su tutto questo.

```rust
pub enum StemDirection { Up, Down }

editor.execute(&Command::SetStem {
    events: vec![chord_a, chord_b],
    direction: Some(StemDirection::Down), // None: automatic again
})?;
assert_eq!(editor.document().stem(chord_a), Some(StemDirection::Down));
```

**Dove sta.** Il documento tiene `stems: IdMap<EventId, StemDirection>`, con chiave l'evento
dell'accordo, come i fattori di spaziatura delle battute: nessun ID proprio, trovato in O(1).
Nessuna voce significa automatico. `Document::stems()` elenca le scelte in ordine di ID
dell'evento (per il file e per i confronti, mai nell'ordine della tabella hash). L'insieme delle
modifiche chiama una scelta `ObjectRef::Stem(event)`; la modifica segna la cella dell'accordo
`(voce, battuta)`, così l'incisore reincide solo quella cella, e l'esecuzione la ignora (la
direzione di un gambo non suona nulla).

**Solo accordi.** Un accordo di abbellimento conta; una pausa no: `stem::check_chord` risponde
`UnknownEvent` o `Violation::StemOnRest`. `SetStem` controlla prima ogni evento, così un solo
evento sbagliato rifiuta tutto il comando; un evento nominato due volte o già nello stato chiesto
non produce modifiche.

**La scelta se ne va con il suo accordo, in un solo punto.** Molti comandi tolgono eventi: Canc, la
sovrascrittura dell'inserimento note, `DeleteBars`, la riscrittura di un tempo, la rimozione
dell'ultima testa di un accordo (l'accordo diventa una pausa), un abbellimento tolto con il suo
accordo principale. Invece di insegnarlo a ciascuno, l'editor esegue
`clear_stems_of_gone_events` dopo **ogni** comando, nella stessa transazione, subito dopo la
pulizia degli scostamenti per passaggio che funziona allo stesso modo:

```rust
// For every event the command removed or replaced: if it had a choice and is now gone,
// or is now a rest, the choice goes too (Edit::Remove(ObjectRef::Stem(event))).
```

Senza scelte ritorna subito (la mappa è vuota); altrimenti costa una ricerca per evento tolto o
sostituito. La parte delicata è l'annullamento: riapplica le modifiche inverse in ordine inverso,
quindi la scelta torna **prima** del suo evento. Il livello delle modifiche accetta perciò un gambo
il cui evento in quel momento manca, e le garanzie stanno dove si conosce l'intera transazione: il
controllo locale (`check_objects`) e la **regola 17** di `validate` (ogni scelta nomina un accordo
del documento).

**Documenti salvati.** `DocumentParts::stems` e `DocumentBuilder::set_stem` (lo stesso controllo
del comando; l'elenco dev'essere in ordine di ID dell'evento, altrimenti `NotCanonical`).

**Test.** `src/stem_tests.rs` (10 casi): impostare, cambiare e togliere in un passo; i rifiuti; la
cella nell'insieme delle modifiche; la scelta cancellata con il suo accordo (Canc, ultima testa,
abbellimento con il suo accordo principale, sovrascrittura, `DeleteBars`) e mantenuta quando
l'accordo si sposta o cambia altezza; il costruttore e il caricatore; le funzioni sulle direzioni.
Il test a proprietà dei comandi estrae un 28° tipo di comando (`op` 27): da uno a tre eventi, in
su, in giù o automatici.

#### Strumenti: tipo, aggiunta e rimozione (`instrument`, `edit`, F2.22e1)

`src/instrument.rs` (passo F2.22e1, ADR-0068, le scelte Z1–Z7 del proprietario del 2026-12-27)
dice **che cos'è** uno strumento e contiene i due comandi che ne aggiungono e ne tolgono uno. Prima
gli strumenti li faceva solo il builder, e il modello ne conosceva solo il nome.

```rust
let kind = InstrumentKind::Violin;
let instrument = NewInstrument::of_kind(kind, "Violino")?;
let at = kind.score_position(editor.document());
editor.execute(&Command::AddInstrument { instrument, at })?;
editor.execute(&Command::RemoveInstrument(track))?;
```

**Il tipo.** Il nome è testo dell'utente ("Vl. 1"); `Instrument::kind()` è un
`Option<InstrumentKind>` che dice che è un violino, comunque si chiami e in qualunque lingua. I
tipi sono 30, in ordine di partitura (l'ordine delle varianti, quindi quello di `Ord`), divisi in
cinque famiglie: legni, ottoni, tastiere e corde pizzicate, voci, archi. `None` vuol dire "non si
sa" ed è valido quanto gli altri: è il caso di ogni strumento di un file più vecchio. Il tipo
**descrive e non comanda**: dà righi, chiavi e trasposizione di partenza a uno strumento *nuovo*;
dopo, quei dati sono dello strumento e nessuno li confronta con il tipo. Perciò la tabella non è una
seconda copia di nulla. Chitarra e tenore hanno la chiave di violino con l'8 sotto, che contiene già
l'ottava, e quindi non traspongono; ottavino e contrabbasso hanno chiavi normali e traspongono di
un'ottava.

**Il posto in partitura.** `score_position` risponde: dopo l'ultima traccia il cui tipo non viene
più tardi (così un secondo violino va sotto il primo); se non c'è, prima della prima traccia di tipo
noto; se nessun tipo è noto, in fondo. Le tracce senza tipo non si confrontano e non si spostano. Il
comando accetta qualunque posizione: l'ordine è una proposta, non una regola del documento.

**Aggiungere.** `AddInstrument` controlla la posizione e i righi prima di prendere ID, costruisce la
traccia intera con `Track::empty` (la stessa funzione usata dal builder, così i due non possono
divergere), scrive una pausa di battuta intera in ogni battuta di ogni rigo e la inserisce con
**una sola modifica**.

**Togliere.** `RemoveInstrument` toglie prima ciò che nomina la traccia da fuori: i gruppi che
iniziano o finiscono lì si restringono (o spariscono, se erano solo quella traccia), la sua
tolleranza, le direzioni dei gambi dei suoi accordi; poi la traccia. Si può togliere anche l'ultima.
Undo applica le modifiche inverse in ordine inverso, quindi la traccia torna prima di ciò che ne ha
bisogno, con gli stessi ID.

**Sotto: `Object::Track { at, track }`.** Il livello delle modifiche riceve la traccia intera, in
una `Box` perché le altre modifiche restino piccole. La cronologia tiene la traccia stessa, spostata
e mai copiata, e `Track::heap_bytes` ne conta la musica nel limite di memoria. L'indice delle voci
contiene la **posizione** della traccia, quindi `place_track` e `take_track` reindicizzano le voci
delle tracce più in basso; eventi, note, legature di valore e di portamento entrano ed escono dai
loro indici. `take_track` rifiuta (`TrackInUse`) una traccia che un gruppo o una tolleranza nomina
ancora: rimetterli conterebbe su una traccia che non c'è.

**Chi ascolta.** `ChangeSet::tracks_changed()` è vero quando una traccia è arrivata o se n'è andata.
L'esecuzione prima confrontava il **numero** delle tracce, quindi non avrebbe visto uno strumento
tolto e uno aggiunto nello stesso passo: ora legge questo flag e ricalcola tutto. L'incisore
confronta già l'elenco dei righi. Se la traccia ha ripetizioni di battuta o regole di passaggio
risulta cambiata anche la forma, perché il percorso srotolato le legge.

**Costo** (`benches/editor.rs`, istruzioni, partitura normale / pesante): `add_instrument`, un
pianoforte in mezzo, 0,47 / 1,66 milioni; `remove_instrument`, il primo strumento con la sua musica,
0,34 / 3,57 milioni. La reincisione di tutta la partitura che ne segue si misurerà in F2.23.

**Test.** `src/instrument_tests.rs` (13 casi): la tabella in ordine e con gli intervalli chiamati
per nome; ogni tipo al suo posto qualunque sia l'ordine di aggiunta; le tracce di tipo ignoto; le
pause; i rifiuti che non consumano ID; i gruppi attorno e quelli che si restringono; ogni strumento
del documento ricco tolto e rimesso; la modifica primitiva che rifiuta una traccia in uso o doppia.
Il test a proprietà dei comandi estrae un 29° tipo di comando (`op` 28), fino a una partitura senza
strumenti; lo fanno anche l'oracolo dell'incisione (op 32) e `tests/update_props.rs`
dell'esecuzione, che ha in più il caso fisso dello strumento sostituito.

**L'abbreviazione e il cambio del nome (F2.22e3a, AC1, AC8, AC9).** Uno strumento ha anche una
`abbreviation()`, testo dell'utente come il nome, vuota quando non c'è; `NewInstrument` ha lo stesso
campo. `Command::RenameInstrument { track, name, abbreviation }` cambia tutti e due con una sola modifica
(`Edit::SetNames`) e un solo passo di annulla; chiedere quello che c'è già non fa nulla. Un nome senza
caratteri visibili è rifiutato (`BlankInstrumentName`): gli elenchi e il lettore di schermo hanno bisogno di
qualcosa da dire. Un file vecchio con il nome vuoto si apre lo stesso. `ChangeSet::names_changed()` avvisa
l'incisore; la riproduzione lo ignora.

### orchestra-text

Il crate da cui passano tutti gli altri per mettere lettere e simboli musicali sullo schermo
(ADR-0044). Sta proprio in fondo al workspace, accanto a `orchestra-core-time`, senza dipendenze
interne, così sia l'interfaccia (`orchestra-ui`) sia l'incisione (`orchestra-notation-layout`, fase
F2B) possono usare gli stessi font e le stesse misure. **Non** trasforma i glifi in pixel: la
rasterizzazione e la cache dei glifi sono di `orchestra-ui`, l'unico crate che conosce `tiny-skia`
(ADR-0044 TX2, TX8; passo F2.07b parte 2). Le sue dipendenze esterne sono `skrifa` 0.50 (lettura dei
font, profili), `harfrust` 0.16 (shaping, un port di HarfBuzz) e `icu_segmenter` 2.4 (le regole
Unicode per andare a capo); le prime due si aggiornano sempre insieme, perché condividono
`read-fonts`.

Ecco come lo usa chi lo chiama:

```rust
use orchestra_text::{FaceId, Faces, Shaper, TextLayout, TextStyle};

let faces = Faces::bundled()?;
let mut shaper = Shaper::new();
let mut layout = TextLayout::new();
let style = TextStyle::new(FaceId::InterRegular, 13.0);
shaper.layout(&faces, "Quarter note · Crotchet · Viertelnote", style, Some(120.0), &mut layout)?;
assert!(layout.lines().len() > 1);
```

Tre oggetti, tre ruoli: `Faces` contiene i font, `Shaper` la memoria di lavoro dello shaping,
`TextLayout` il risultato. Chi chiama li tiene tutti e tre e li riusa: è questo che rende un
secondo layout della stessa dimensione libero da allocazioni.

#### I font inclusi

`src/face.rs`. Nel programma ci sono sei font, inclusi con `include_bytes!` direttamente da
`assets/fonts/`, mai modificati (l'OFL vieta copie modificate con i nomi dei font): Inter Regular,
SemiBold e Bold per l'interfaccia, Bravura per i simboli musicali, JetBrains Mono Regular per il
testo tipo codice e, da F2.19d1, Source Serif 4 Italic per le parole stampate nella partitura
(*cresc.*, "dolce": ADR-0057, che sostituisce l'elenco dei font di ADR-0044 TX3). Circa 3,2 MB del
binario. Inter Italic, Bravura Text e gli altri stili di Source Serif restano solo per le guide.

Un font è un enum chiuso, `FaceId`, di un byte, `Copy`: starà in ogni sequenza di glifi e in ogni
chiave di cache. `Faces::bundled()` li analizza tutti e sei una volta; l'analisi legge solo
l'indice delle tabelle di ogni file (le tabelle si leggono quando servono), quindi costa
microsecondi. Non c'è stato globale: l'applicazione possiede il `Faces` e lo presta (scelta del
proprietario TB2). Anche la ricerca di un font analizzato evita qualunque indice che possa andare in
panico, destrutturando l'array:

```rust
let [inter_regular, inter_semibold, inter_bold, bravura, mono, serif_italic] = &self.fonts;
match face {
    FaceId::InterRegular => inter_regular,
    FaceId::InterSemiBold => inter_semibold,
    FaceId::InterBold => inter_bold,
    FaceId::Bravura => bravura,
    FaceId::JetBrainsMono => mono,
    FaceId::SourceSerifItalic => serif_italic,
}
```

`Faces::glyph_for_char` è una semplice ricerca nella tabella `cmap`, senza shaping: è così che si
trovano i simboli SMuFL in Bravura dal loro punto di codice (una testa di nota nera è U+E0A4). Una
scoperta dei test: Inter associa alcuni punti di codice dell'area a uso privato a glifi suoi, quindi
un punto di codice SMuFL vuol dire un simbolo musicale **solo** in Bravura, e i simboli si cercano
sempre lì.

#### Lo shaping e il layout

`src/shape.rs`, `src/layout.rs`, `src/style.rs`. Un `TextStyle` è un font, una dimensione in pixel
logici per em e le feature facoltative (oggi solo le cifre tabulari, `tnum`, per contatori e numeri
di battuta). `Shaper::layout` controlla prima gli ingressi (una dimensione non finita o non
positiva, una larghezza negativa, un testo oltre i 4 GiB sono errori tipizzati, mai posizioni NaN
che viaggiano fino al renderer), poi fa lo shaping dell'intero testo una volta sola con `harfrust`,
come un'unica sequenza, da sinistra a destra. La direzione si imposta **prima** che lo shaper
indovini le altre proprietà, perché l'ipotesi riempie solo ciò che non è impostato: un testo ebraico
diventerebbe altrimenti da destra a sinistra, e ADR-0044 TX5 tiene tutto da sinistra a destra per
ora.

```rust
self.buffer.clear();
self.buffer.push_str(text);
self.buffer.set_direction(Direction::LeftToRight);
self.buffer.guess_segment_properties();
```

I piani di shaping compilati si tengono, fino a 32, sostituiti a turno quando sono pieni
(ricompilarne uno costa microsecondi). `harfrust` dà gli avanzamenti in unità del font; si scalano in
pixel logici (`size / units_per_em`) mentre si copiano nel nostro elenco di glifi. I marcatori di
isolamento di Fluent U+2068 e U+2069 escono come glifi invisibili senza avanzamento, come fa HarfBuzz
con ogni carattere da ignorare; i caratteri di controllo (una tabulazione, un a capo) li nascondiamo
noi, perché i font non hanno glifi per loro e disegnerebbero i quadratini `.notdef`.

Il risultato, un `TextLayout`, ha i glifi posizionati (`PositionedGlyph`: glifo, x e y in pixel
logici dall'angolo in alto a sinistra del layout, e l'offset in byte del suo **cluster** nel testo),
le righe (`Line`: l'intervallo di glifi, l'intervallo di testo, la linea di base, la larghezza del
contenuto, se è stato aggiunto un trattino) e l'estensione. Le posizioni non sono arrotondate: il
disegno arrotonderà a un quarto di pixel del dispositivo in orizzontale e al pixel intero in
verticale (TX7). Un testo vuoto ha comunque una riga vuota, così un cursore ha dove stare (F2.10).

#### Andare a capo

`src/wrap.rs`. I punti in cui si può andare a capo vengono da `icu_segmenter`, configurato senza
dizionari (scelto dal proprietario dopo la misura: +52 KB, +14 crate, +2,6 s di compilazione da
zero), e sono quelli dello standard Unicode, UAX #14: niente a capo prima di un `?` francese scritto
dopo uno spazio non divisibile, un a capo dopo `pre-`, uno a ogni trattino morbido di
`Takt­art­wechsel`, uno fra due caratteri cinesi. Quali a capo siano **obbligatori** (dopo un
ritorno a capo) non è nell'API stabile di `icu_segmenter`, quindi lo ricaviamo dalla regola stessa
dello standard: un a capo obbligatorio viene subito dopo un carattere di fine riga.

```rust
mandatory: before.chars().next_back().is_some_and(is_hard_break),
soft_hyphen: before.ends_with('\u{AD}'),
```

Le righe si riempiono in modo avido, come fanno i browser per i testi dell'interfaccia: a ogni punto
ammesso la riga fin lì è una candidata; quando una candidata non ci sta più, la riga si taglia alla
precedente. Gli spazi a fine riga sporgono oltre la larghezza e non contano. Un trattino morbido
diventa un trattino visibile (U+2010, dallo stesso font) solo dove la riga si spezza, e la sua
larghezza conta. Una parola più larga della riga si taglia all'ultimo cluster che ci sta, mai fra
una lettera e il suo accento; una sequenza di spazi al suo interno (uno spazio non divisibile) ci sta
sempre, perché a fine pezzo sporge anch'essa:

```rust
let hangs = cluster.iter().all(|glyph| glyph.space);
```

Quest'ultima regola l'ha trovata il test di proprietà, come lo sporgere degli spazi in un taglio di
emergenza. Un testo che finisce con un ritorno a capo ha un'ultima riga vuota, come la mostra un
editor di testo.

#### Metriche e profili

`src/metrics.rs`, `src/outline.rs`. `Faces::line_metrics` prende le metriche tipografiche di `OS/2`
quando il font le chiede (`USE_TYPO_METRICS`, impostato in Inter e JetBrains Mono), altrimenti
`hhea`: una riga di Inter è 1,21 em, come in una pagina web. Tutti i valori sono girati con la y
verso il basso: un'ascendente è una distanza positiva sopra la linea di base, un riquadro ha il
bordo superiore negativo. `Faces::bounds` è il riquadro del font (un `GlyphBox`), che allarga i
limiti di una sequenza di glifi, così un ridisegno parziale non taglia mai un glifo che sporge;
`TextLayout::bounds` è lo stesso tipo di riquadro per un intero layout (le origini dei suoi glifi
allargate dal riquadro del font), calcolato una volta quando il layout viene costruito. Per i
simboli piazzati uno a uno, `Faces::glyph_box` dà il riquadro proprio di un glifo dal suo profilo
(calcolato una volta per glifo e dimensione): il riquadro di Bravura è largo 2,75 em, troppo per
registrarci le teste di nota (F2.07c). `Faces::draw_outline` consegna il profilo di un glifo senza hinting, scalato alla dimensione
e girato con la y verso il basso, al nostro trait `OutlineSink`, così né `skrifa` finisce in `ui` né
`tiny-skia` in questo crate.

#### Come è testato

- `tests/shaping.rs`: i cinque font si analizzano; **ogni carattere di ogni catalogo** delle sei
  lingue esiste nei tre Inter (i cataloghi si leggono come file, perché questo crate non deve
  dipendere da `orchestra-i18n`); una frase per lingua senza `.notdef`; la crenatura (AV); le cifre
  tabulari; marcatori di isolamento invisibili e senza larghezza; un carattere mancante come
  `.notdef`; tabulazioni nascoste; cluster in ordine, con un accento combinato tenuto nel cluster
  della sua lettera; l'ebraico da sinistra a destra; le ricerche SMuFL (una testa di nota nera è
  larga 0,295 em, 1,18 spazi di rigo come nei metadati di Bravura); dimensioni e larghezze rifiutate;
  il testo vuoto.
- `tests/metrics.rs`: le metriche di riga di Inter e JetBrains Mono confrontate con i valori letti
  dai file; i profili (una A maiuscola di Inter sopra la linea di base, cubica, chiusa; JetBrains Mono
  quadratico; uno spazio vuoto; una testa di nota di Bravura centrata sulla linea di base).
- `tests/wrap_cases.rs`: ogni riga della tabella di ADR-0044 TX10, gli a capo obbligatori, gli spazi
  che sporgono, la distanza fra le linee di base.
- `tests/wrap_props.rs`: testi e larghezze casuali contro un oracolo che non riscrive l'algoritmo ma
  controlla ciò che un a capo avido corretto deve soddisfare (le righe coprono il testo, ci stanno o
  contengono un solo cluster, finiscono in un punto di UAX #14 chiesto direttamente a
  `icu_segmenter` oppure in un taglio di emergenza senza punti ammessi al suo interno, e non
  avrebbero potuto prendere il pezzo successivo). Superato con 5 000 casi.
- `tests/no_alloc.rs`: un secondo giro di layout (cinque testi, tre stili, con e senza larghezza) e
  ogni misura non allocano nulla.
- `tests/elide.rs` e il giro di accorciamento di `tests/no_alloc.rs` (passo F2.09f): vedi "Testi
  accorciati con i puntini" sotto `orchestra-ui`, dove la regola (`Shaper::elide`) è spiegata
  insieme ai widget che la usano.

Dodici difetti iniettati apposta: undici presi (due solo dopo aver rinforzato un test: il testo
ebraico ora viene per primo, e l'accento sta su una `q`, che non ha una forma precomposta e quindi
resta un glifo a sé); il dodicesimo, leggere `hhea` prima delle metriche tipografiche, è
equivalente, perché le due tabelle hanno gli stessi valori in tutti e cinque i font.

**Benchmark** (`benches/text.rs`, conteggio di istruzioni): una riga di 40 caratteri ≈ 89 400, un
paragrafo di 400 caratteri spezzato a 300 px ≈ 731 000, i profili di 26 lettere e una chiave di
violino ≈ 359 000 (≈ 13 000 a glifo). Con la regola di 1 istruzione per nanosecondo, una riga costa
circa 0,09 ms e un paragrafo circa 0,7 ms. **Dimensione:** il crate aggiunge 4,64 MB a un binario di
rilascio strippato, di cui 3,03 MB sono i font; compilarlo da zero in rilascio richiede 69 s su
quattro core.

### orchestra-notation-layout

L'incisione (engraving) incrementale in glifi posizionati: pura geometria, nessun disegno, così
si può testare senza display. Modificare una nota reimpagina solo ciò che ne è toccato.
L'architettura è quella di ADR-0056: quattro stadi in cache (celle per rigo e battuta, colonne,
interruzioni di riga, sistemi), guidati dal `ChangeSet` del modello.

#### I metadati SMuFL di Bravura (`smufl`)

Il primo pezzo di codice vero (passo F2.17a). Per mettere a posto un simbolo all'incisore servono
tre cose che le tabelle del font non danno in modo economico: dove sta l'inchiostro del glifo (il
suo riquadro), dove si attaccano le altre cose (un gambo a una testa di nota, una bandierina a un
gambo: gli *ancoraggi*) e quanto devono essere spesse le linee (righi, gambi, stanghette: i
*valori di incisione predefiniti*). Steinberg li pubblica tutti insieme a Bravura, in
`Bravura.json` (stessa release 1.482, stessa licenza OFL), che ora sta accanto al font in
`assets/fonts/bravura/`. Tutto è in **spazi del rigo** (un em di un font SMuFL vale quattro spazi)
e negli assi di SMuFL: x verso destra, **y verso l'alto**.

L'incisore usa qualche decina dei 3 434 glifi, quindi il file JSON **non** si legge all'avvio del
programma (1,26 MB da analizzare e da portare nel binario, e un parser JSON in questo crate). I
suoi numeri per i nostri glifi sono compilati dentro, come una tabella generata in
`src/smufl/table.rs`. Leggerne uno è un solo accesso a un array:

```rust
use orchestra_notation_layout::smufl::{Anchor, ENGRAVING_DEFAULTS, Glyph};

let head = Glyph::NoteheadBlack.metrics();
let stem = head.anchor(Anchor::StemUpSe);       // Some(Point { x: 1.18, y: 0.168 })
let width = head.bbox.ne.x - head.bbox.sw.x;    // staff spaces
let line = ENGRAVING_DEFAULTS.staff_line_thickness; // 0.13
```

`Glyph` elenca i nostri glifi con il nome e il codice SMuFL; una sola macro genera l'enum, i nomi,
i codici e `Glyph::ALL` da un unico elenco, così non possono essere in disaccordo:

```rust
glyphs! {
    GClef = "gClef", '\u{E050}', "G clef (treble clef on line 2).";
    // ...
}
```

I nomi e i codici li scriviamo noi di proposito: il `glyphnames.json` di SMuFL, che li collega, è
pubblicato senza una licenza propria, quindi non lo ridistribuiamo. Due test tengono onesta la
tabella:

- `tests/smufl_table.rs` rigenera la tabella da `Bravura.json` (con `serde_json`, solo come
  dipendenza di sviluppo), la passa a `rustfmt` e la confronta con il file nel repository: un
  Bravura nuovo, un glifo aggiunto all'elenco o una modifica a mano falliscono finché la tabella
  non viene riscritta con `cargo test -p orchestra-notation-layout --test smufl_table -- --ignored`.
- `tests/smufl_font.rs` chiede al font vero (tramite `orchestra-text`, anch'esso solo di sviluppo)
  il contorno a ogni codice e verifica che il suo riquadro coincida, entro 0,01 spazi, con quello
  che i metadati danno per il nome. Scambiare i codici delle bandierine da croma in su e in giù lo
  fa fallire, come deve.

I numeri generati mantengono la grafia del JSON (`3.248026`), quindi il file porta un
`#[expect(clippy::unreadable_literal)]` sulla sua riga `mod`.

#### Gli elementi incisi (`item`) e le primitive (`primitive`)

Passo F2.17b. Tutto ciò che l'incisore produce è un elenco di `Item`: un glifo SMuFL in un punto,
oppure una linea dritta di un tipo noto (linea del rigo, taglio addizionale, gambo, stanghetta
sottile o spessa). Un elemento occupa **16 byte** (lo verifica un test), perché una partitura
pesante ne ha centinaia di migliaia e gli elementi da 40 byte del prototipo portavano le sue cache
a 107 MB (ADR-0056 EG9):

```rust
pub struct Item {
    target: Option<NonZeroU64>, // the model object it stands for, for hit testing (8 bytes)
    x: i16,                     // 1/256 of a staff space, local coordinates
    y: i16,                     // downwards, 0 on the top staff line
    extent: u16,                // the glyph's index, or the line's length
    kind: ItemKind,             // glyph, staff line, stem, barline…
}
```

Le posizioni sono arrotondate a 1/256 di spazio (0,03 px a una dimensione normale): gli interi sono
identici su ogni piattaforma per costruzione (EG8) e si confrontano esattamente. La y cresce
**verso il basso**, come sullo schermo, con le cinque linee del rigo a y = 0…4; la y verso l'alto
di SMuFL si converte solo dove si colloca un glifo. Una linea non ha un campo per lo spessore: lo
decide il suo tipo, dai valori di incisione di Bravura (`ItemKind::thickness`).

`primitive` disegna i pezzi con cui si costruisce ogni battuta; ciascuno aggiunge elementi a partire
da una x e restituisce la larghezza occupata: `staff`, `clef`, `key_signature`, `time_signature`,
`barline`. Gli spazi fra i pezzi li aggiunge chi chiama (la spaziatura di F2.18). `time_signature` prende tutto il
`MeterChange`: per C e C tagliato disegna un solo glifo sulla linea centrale (F2.22b4). Tre regole da
conoscere:

- **Posizioni dell'armatura.** Gli schemi della chiave di violino (diesis fa5 do5 sol5 re5 la4 mi5
  si4, bemolle si4 mi5 la4 re5 sol4 do5 fa4) si spostano secondo la chiave, di
  `(30 − linea più bassa) mod 7` posizioni, provando anche un'ottava sotto; i diesis provano un
  secondo schema che parte in basso, quello della chiave di tenore (fa3 do4 sol3 re4 la3 mi4 si3);
  vince il primo candidato che resta fra lo spazio sotto e lo spazio sopra il rigo. Un test fissa
  violino, basso, contralto e tenore alle posizioni delle guide di incisione; ogni altra chiave
  resta senza tagli addizionali.
- **Tonalità oltre i sette accidenti** (fino a ±14 quinte, ADR-0023): prima gli accidenti semplici
  nell'ordine delle quinte, poi i doppi, come fa LilyPond; sol♯ maggiore è do♯ sol♯ re♯ la♯ mi♯
  si♯ fa𝄪.
- **Indicazioni di metro**: numeratore centrato sulla seconda linea, denominatore sulla quarta,
  righe centrate fra loro; i metri additivi uniti dal segno più (3+2+2 su 8). Nessuna allocazione:
  i gruppi si copiano in un array fisso.

Il crate vieta gli indici che possono andare in panic, come ogni crate di libreria (sesta revisione
del codice): le primitive iterano e usano `get`; l'unico `#[expect]` sta sulla `const fn` che
costruisce la tabella SMuFL durante la compilazione, dove un indice fuori intervallo è un errore di
compilazione, non un panic.

#### La cella: un rigo in una battuta (`cell`)

Passo F2.18a, stadio S1 dell'ADR-0056. `cell::engrave(doc, staff, bar, context, options)` incide
tutto ciò che non dipende dalla larghezza finale della battuta: teste di nota, alterazioni, tagli
addizionali, punti, gambi, bandierine e pause, raggruppati per **colonna ritmica** (ciò che comincia
a un certo punto della battuta). Ogni `Column` tiene il suo punto, la durata più breve che vi
comincia (ciò che serve alle molle di S2), lo spazio di cui ha bisogno a sinistra e a destra della
sua x e l'intervallo dei suoi elementi; le x degli elementi sono relative alla colonna, perché la x
della colonna si sceglie solo in S2 (F2.18b). Una pausa di battuta intera segna la sua colonna come
`centred`.

```rust
let ctx = cell::context(&doc, staff, bar, previous_cell, options)?; // clef, key, length, carried
let cell = cell::engrave(&doc, staff, bar, ctx, options);
```

`context` è ciò che la cella ha letto da prima di lei (chiave, armatura, lunghezza della battuta,
alterazioni portate dalle legature di valore): quando una modifica lo lascia uguale, l'aggiornamento
incrementale smette di proseguire (EG2). Le regole sono le "regole d'incisione v0" dell'ADR-0056:
gambi lontani dalla linea centrale e **in giù su di essa**, lunghi 3,5 spazi e almeno fino alla linea
centrale, accordi e gruppi con travatura decisi dalla nota più lontana; travature per movimento
secondo la suddivisione della battuta (ADR-0019), mezze battute di crome in 4/4; alterazioni secondo
lo stato della battuta (armatura, prima nella battuta, portate dalle legature); seconde dai due lati
del gambo e alterazioni impilate in colonne; pause sulle loro linee, punti negli spazi; altezze
scritte salvo `Options::concert_pitch`. Le decisioni di ritmo e di altezza si prendono su **posizioni
intere** sul rigo (mezzi spazi sopra la linea più bassa), così nessun confronto in virgola mobile
decide una questione musicale. Le travature vere e proprie si disegnano in S4 (F2.18c): la cella
registra ogni `BeamGroup` (i suoi gambi, quante travature ciascuno, la direzione).

`tests/cell.rs` costruisce un documento piccolo per ogni regola e scrive a mano il risultato atteso;
tre cambi di regola introdotti apposta (gambi in su sulla linea centrale, niente riporto delle
legature, niente travature per mezza battuta) fanno fallire ciascuno un test. I test confrontano le
posizioni **esattamente** (`assert_eq!` su `f32`, con un `#[expect(clippy::float_cmp)]` che dice
perché): le coordinate degli elementi sono multipli interi di 1/256 di spazio, quindi una posizione
sbagliata di una sola unità deve fallire, non passare entro una tolleranza.

#### I segni sugli accordi e i cambi dentro la battuta (`cell::marks`)

Passo F2.19a1, con le scelte del proprietario: si disegnano tutti i segni che il modello tiene su
un accordo (articolazioni, ornamenti, corone, tremoli su nota singola, arpeggi), posti con le regole
di Gould (*Behind Bars*), e i cambi di chiave e di armatura dentro una battuta si disegnano dove
avvengono. Le regole sono scritte in ADR-0056, precisazione "Chord marks"; le distanze sono
provvisorie, da tarare a occhio sulla vista continua come quelle della spaziatura.

**Dove va ogni segno.** Il *lato della testa* è quello opposto al gambo.

| Segno | Posto |
|---|---|
| staccato, staccatissimo, spiccato, tenuto, portato | lato della testa, il più vicino alla nota, nel primo **spazio** che la testa lascia libero (uno spazio oltre una nota in uno spazio, uno e mezzo oltre una nota su una linea, il cui spazio adiacente è coperto a metà); fuori dal rigo si impilano oltre il rigo e le teste |
| accento, accento morbido, stress, unstress | lato della testa, fuori dal rigo, dopo i segni vicini |
| marcato, ornamenti (con la piccola alterazione della nota ausiliaria di un trillo: bemolle, bequadro o diesis; una doppia o microtonale non si disegna ancora, i glifi piccoli di Bravura si fermano lì), corona | sempre sopra il rigo, in quest'ordine verso l'esterno: la corona più fuori di tutti |
| tagli del tremolo | attraverso il gambo, fra le teste e la fine del gambo |
| arpeggio | una linea ondulata a sinistra dell'accordo e delle sue alterazioni, con la freccia in alto (verso l'alto) o in basso (verso il basso); il segno di non arpeggio è una parentesi quadra sottile |

La regola dei segni vicini è nata guardando l'immagine: la prima versione metteva uno staccato
nello spazio accanto a una nota su una linea, dove toccava la testa; ora un test fissa un Sol4 e
un Re5 al posto giusto.

```rust
let mut space = if extreme.rem_euclid(2) == 1 {
    extreme + step                // a note in a space: the next space
} else {
    extreme + step + step / 2     // a note on a line: skip the half-covered space
};
```

**Segni sopra una travatura.** Un segno sopra un gambo in su deve scavalcare la travatura, ma
l'altezza della travatura si conosce solo nella fila (S4). La cella lo mette oltre il gambo di
default e lo annota in `BeamGroup::marks` dell'accordo; `line::place` mette da parte quegli
elementi, disegna la travatura (`beam::draw` ora scrive il bordo esterno della travatura a ogni
gambo in un vettore che la fila riusa, solo per un gruppo con segni) e `clear_beam` sposta insieme in alto i segni del gambo se la travatura finisce più
in alto, mai in basso. Un test con Do5 Mi4 Mi4 Do5 (una travatura orizzontale molto sopra i gambi
di default dei Mi4) fallisce se lo spostamento viene spento.

**Arpeggi senza rotazione.** SMuFL disegna i segmenti di un arpeggio in orizzontale, perché chi
incide li ruoti; il nostro livello di disegno non ha rotazioni (ADR-0039). Un nuovo tipo di
elemento, `ItemKind::GlyphUpwards`, dice "questo glifo ruotato di un quarto di giro in senso
antiorario", e `ui::record_items` lo disegna come un tracciato pieno: chiede a `orchestra-text` il
contorno del glifo e ne ruota ogni punto, (x, y) → (origin.x + y, origin.y − x). I segmenti si
concatenano al loro ancoraggio `repeatOffset`, ora presente in `Anchor`. Due tipi di linea
sottile, `BracketHorizontal` e `BracketVertical` (lo spessore delle parentesi dei gruppi irregolari
di Bravura), disegnano la parentesi del non arpeggio e disegneranno le parentesi dei gruppi
irregolari in F2.19a2.

**Cambi dentro la battuta.** Un cambio di chiave a uno scostamento diverso da 0 si disegna a
sinistra della colonna di quello scostamento, con la chiave di cambio più piccola di SMuFL
(`primitive::clef_change`; le chiavi d'ottava restano a grandezza piena, SMuFL non ha per loro una
forma di cambio). Un cambio di armatura lì disegna la nuova armatura, e da quello scostamento le
alterazioni seguono la nuova tonalità, con lo stato della battuta azzerato. `primitive::key_change`
contiene la regola del proprietario, usata ora anche nel prefisso di una battuta: **bequadri solo
quando la nuova armatura non ha alterazioni** (un passaggio a Do maggiore o La minore), altrimenti
solo la nuova armatura. Per il prefisso `line::place` riceve le `Options` delle celle (altezze
scritte o reali), per leggere allo stesso modo l'armatura in vigore prima della battuta.

**Il motore.** La battuta di un cambio di armatura ora si incide di nuovo (può disegnare il cambio
a metà), e dentro la portata di un cambio di armatura le battute che contengono un cambio di
armatura a metà si incidono di nuovo senz'altro: ciò che disegnano dipende dall'armatura prima di
loro, che il contesto della battuta (letto al suo inizio) non mostra. L'oracolo a proprietà ha
trovato subito questo caso, con l'armatura propria di uno strumento che torna a quella della
partitura a metà battuta; ora cambia a caso anche i segni degli eventi (operazione 17).

**Glifi.** 42 glifi in più (articolazioni sopra e sotto, corone, ornamenti, tremoli, le tre chiavi
di cambio, il bemolle, il bequadro e il diesis piccoli di Bravura, i segmenti degli arpeggi). I loro
codici sono stati trovati confrontando il riquadro del contorno di ogni glifo nel font con quello
che `Bravura.json` dà per il nome, come fa `tests/smufl_font.rs`. La tabella generata ora è una
`static` (una sola copia nel binario): con cento glifi un array `const` è abbastanza grande da far
scattare `large_const_arrays` di clippy.

**Test e misure.** `tests/marks.rs` verifica ogni regola su documenti di una battuta (15 test); la
fila golden guadagna una riga (il cambio di chiave a metà battuta del documento fisso ora si
disegna, niente si sposta); la memoria per cella è di 1 226 byte sulla partitura normale e 1 168
sulla pesante (il vettore vuoto `marks` di ogni gruppo di travatura: 24 byte, nessuna allocazione);
`cells` e `full` si misurano anche sulla partitura di riferimento **full**, che ha i segni, e
`tests/engine.rs` incide quella partitura intera in una build di debug e segue una modifica dei
segni di una nota (i dieci test del motore richiedono circa 3 secondi in debug). Sulle partiture plain, che non hanno segni, una cella costa il 2,9% di
istruzioni in più di prima: la prima versione costava il 4,5%, dimezzato da due modifiche, una
lista piatta dei segni dal lato del gambo che resta vuota senza allocare (invece di un vettore
per evento) e un'uscita anticipata da `changes_in_bar` quando la battuta non ha cambi (tre
ricerche che si fermano al primo risultato). La fila di dieci battute all'inizio misurava
+9,3%, oltre il limite del 5% di ADR-0017: il prefisso leggeva l'armatura precedente per ogni
battuta anche quando non mostrava un'armatura, e `beam::draw` restituiva un vettore nuovo di
bordi per ogni gruppo. Ora l'armatura si legge solo quando si mostra, e i bordi finiscono in un
unico vettore riusato dalla fila e riempito solo per un gruppo con segni: +0,3%. Rispetto a
`main` (2026-12-04): celle +2,9%, apertura della partitura pesante +3,3%, aggiornamenti da
−0,1% a +1,7%, la fila +0,3%; la partitura full normale si apre in 21,2 milioni di istruzioni.
Lo screenshot continuo mostra un caso per ogni regola.

#### Più voci sullo stesso rigo (`cell`, F2.20a1)

Fino a F2.20a1 ogni voce disegnata su un rigo veniva incisa come se fosse sola: due voci nella
stessa battuta incrociavano i gambi, impilavano le pause sulla linea centrale e sovrapponevano le
teste. Il passo F2.20a1 applica le scelte V1–V7 del proprietario (ADR-0056 R44–R48, da Gould,
*Behind Bars*, e da LilyPond), e tutto avviene **dentro la cella**: una cella dipende ancora solo
dalla sua battuta, quindi non cambiano né il motore incrementale né il formato del file.

**Quando una cella "ha più voci" (V1, V2).** `shared_voices` guarda gli eventi della cella
(abbellimenti esclusi): se sono tutti della stessa voce, o sono tutti pause di battuta intera,
restituisce una lista vuota senza allocare e non cambia nulla rispetto a prima. Altrimenti
restituisce le voci presenti, nell'ordine dello strumento; la prima ha i gambi in su, la seconda in
giù, la terza in su, la quarta in giù (`voice_up`). La decisione è per battuta, quindi i gambi non
cambiano mai direzione dentro una battuta, e una battuta in cui suona una sola voce torna alla
regola solita. Un gruppo di travatura appartiene sempre a una sola voce, quindi ne prende la
direzione. Un gambo di una cella a più voci tiene la sua lunghezza normale (3,5 spazi) e non si
allunga fino alla linea centrale, che lo porterebbe attraverso l'altra voce.

```rust
// In `engrave`: empty, without allocating, in the usual cell with one voice.
let voices = shared_voices(&events);
let (up, group_of) = directions(&events, &groups, &clef_at, &voices);
```

**Colonna per colonna.** Il ciclo principale di `engrave` ora scorre le **colonne**, non gli
eventi: gli eventi di uno stesso punto sono consecutivi (`gather` li ordina), e una colonna ha più
di un evento solo in una cella a più voci, perché una voce non ha mai due eventi nello stesso
punto. Un evento da solo passa per `Walk::one`, la stessa strada di prima (con le regole delle voci
per pause, legature, punti e segni); una colonna condivisa passa per `Walk::shared`. `Walk` tiene
quelle che prima erano variabili sparse del ciclo (il gambo di ogni evento, i suoi segni dal lato
del gambo, il suo primo elemento per i gruppi irregolari).

**Le teste in una colonna (V4).** `shifts` decide dove sta ogni accordo di una colonna condivisa:
prima gli accordi con il gambo in giù, poi quelli con il gambo in su, ognuno nel posto più a
sinistra (0, o subito a destra di un accordo già messo) in cui non si sovrappone in orizzontale a
nessun accordo con cui `collides`. Due accordi con il gambo nello stesso verso collidono sempre (i
gambi si incontrerebbero), quindi una terza voce si sposta a destra della prima. Gambi opposti
collidono quando la testa più bassa dell'accordo con il gambo in su sta meno di una terza sopra la
più alta di quello con il gambo in giù: una seconda, o voci incrociate. L'eccezione è un unisono
con la stessa testa, gli stessi punti e un gambo (`shares_unison`): le due teste si disegnano una
sopra l'altra, ognuna con il suo bersaglio, così si può selezionare l'una o l'altra nota. Con due
voci è esattamente la regola di Gould: la voce con il gambo in su si sposta a destra di una testa.

**Alterazioni e punti (V5, V6).** Le alterazioni di tutti gli accordi di una colonna condivisa si
impilano insieme, dall'alto in basso, a sinistra della testa più a sinistra (`draw_accidentals` è
la stessa funzione, a cui si danno tutte le teste della colonna). Lo stato delle alterazioni della
battuta è comune a tutte le voci del rigo, quindi un unisono di due Fa♯ mostra un solo diesis. I
punti di tutte le voci stanno in una colonna a destra di tutte le teste (`draw_shared_dots`); una
voce con il gambo in giù mette il punto di una nota sulla linea nello spazio **sotto**
(`dot_positions`).

**Pause (V3).** Una pausa di una cella a più voci si sposta di `REST_VOICE_SHIFT` (2 spazi) verso
il lato della sua voce, poi di spazi interi finché arriva entro `REST_PADDING` da una testa di
un'altra voce nella sua colonna (`rest_shift`): spazi interi, così una pausa resta appesa a una
linea o appoggiata su una linea. Una pausa di semibreve o di minima fuori dal rigo ha un breve
taglio addizionale. Le pause di battuta intera in tutte le voci diventano una sola, centrata; una
pausa di battuta intera accanto alle note di un'altra voce si disegna come pausa di semibreve
all'inizio della battuta, non centrata, perché la sua colonna contiene anche le prime note
dell'altra voce.

**Il lato del gambo (V7).** In una cella a più voci le legature di valore si curvano dal lato del
gambo (`record_ties`), e tutti i segni di un accordo vanno oltre la fine del gambo, fuori dal
rigo: sopra per una voce con il gambo in su, sotto per una con il gambo in giù
(`marks::stem_side_voiced`, con i quattro glifi SMuFL delle *corone sotto* aggiunti alla tabella).
I segni di un accordo con travatura aspettano la travatura: `clear_beam` della fila ora li sposta
oltre una travatura sotto le note oltre che sopra. La pausa di una voce inferiore porta la corona
sotto.

**Trovato dai test.** In 4/4 due gruppi di due crome che riempiono mezza battuta si uniscono in una
sola travatura (F2.18a). `merge_half_bars` confrontava ogni gruppo con l'ultimo gruppo della
lista; con due voci i gruppi si alternano (ordinati per primo evento), quindi l'unione non avveniva
mai. Ora il confronto è con l'ultimo gruppo **della stessa voce**.

**Quanto costa.** Una colonna condivisa da due voci con gambi opposti, di gran lunga la più
comune, si sistema con `place_chords` senza allocare: l'accordo con il gambo in giù resta a 0 e
quello con il gambo in su si sposta subito a destra quando i due collidono; solo tre o quattro
accordi, o due con il gambo nello stesso verso, passano per la strada generale di `shifts`. Gli
ostacoli delle pause si raccolgono solo se la colonna ha una pausa, un accordo senza punti non
raccoglie posizioni di punti e un accordo senza segni li salta. Il ciclo per colonne costa da solo
circa il 7% di una cella (gli aiutanti dell'accordo, ora chiamati da due strade, non sono più
incorporati in `engrave`), quindi il proprietario ha chiesto di cercare risparmi (opzione B): il
profilo riga per riga ha trovato due costi più vecchi di questo passo. `gather` trasponeva ogni
nota alla sua altezza scritta anche per uno strumento che suona come è scritto (una trasposizione
di un unisono, circa il 13% delle celle); ora la salta. `close_column` sommava la fine di ogni
evento in aritmetica esatta per trovare le legature portate nella battuta dopo (circa il 4%); ora
la somma solo per una nota legata in avanti. Misurato contro `main` (istruzioni): celle −11%,
un'incisione completa −7%, gli aggiornamenti da −1% a −7%, righe e colonne invariate.

`tests/voices.rs` ha 23 test, uno o più per regola, con le posizioni calcolate a mano. La schermata
continua mostra una seconda voce del violino nella battuta 6, sotto la pausa di battuta intera
della prima voce (spostata in su, con il suo taglio addizionale), con uno staccato sotto un gambo e
una pausa spostata in giù, e nella battuta 10, dove la minima puntata si sposta a destra del Do♯
della seconda voce, una seconda sotto. **Non fatto:** le collisioni fra le travature di due voci,
gli abbellimenti di una voce inferiore (i loro gambi restano in su), la direzione dei gambi scelta
dall'utente (una scelta di incisione, con la modifica in F2.22).

#### I gruppi irregolari (`cell::tuplets`, `tuplet`)

Passo F2.19a2, con le scelte del proprietario. Cifra e parentesi di un gruppo irregolare
attraversano più colonne, quindi, come una travatura, si disegnano nella fila (S4), dove le x
delle colonne sono definitive; la cella (S1) trova le note di ogni gruppo sul suo rigo nella sua
battuta e annota un `TupletGroup` (gli elementi di ancoraggio della prima e dell'ultima nota,
numeratore e denominatore, cosa dice la cifra, se la parentesi si vede, il lato, la profondità).
Le regole sono la precisazione "Tuplets" di ADR-0056:

| Domanda | Regola |
|---|---|
| Lato | dove punta la maggioranza dei gambi dei suoi accordi (Gould, LilyPond); sopra a parità o con sole pause |
| Parentesi | `Shown` sempre, `Hidden` mai, `Auto` nascosta quando una sola travatura unisce esattamente le sue note |
| Altezza | oltre il rigo e ogni elemento del rigo sopra la larghezza del gruppo (teste, gambi, travature, segni, un gruppo interno), con 0,4 spazi di margine |
| Cifra | le cifre dei gruppi irregolari di Bravura ("3") o il rapporto con i due punti ("3:2"), centrata sul gruppo e sulla linea della parentesi |
| Annidamento | prima il più interno, così uno esterno scavalca quello interno |
| Oltre una stanghetta | la sola cifra in ogni battuta, finché F2.19b non disegna un'unica parentesi oltre la stanghetta (con le legature di portamento, come marcatura estesa) |

La cifra si posiziona con il suo riquadro vero: le cifre di Bravura sono alte 1,5 spazi e scendono
un poco sotto la linea di base, quindi posizionarle con metà della loro altezza le lasciava a 0,37
spazi dalla travatura invece di 0,4 (l'ha trovato un test). Senza cifra la parentesi è un pezzo
solo.

```rust
let line = if group.up {
    // Near edge = the number's bottom = baseline − low; baseline = line + centre.
    let by_number = edge - TUPLET_PADDING + low - centre;
    let by_hooks = edge - TUPLET_PADDING - TUPLET_HOOK;
    // ...
```

`Item::bounds` (nuovo) dà il riquadro dell'inchiostro di qualunque elemento, glifi ruotati e
travature compresi: il gruppo lo usa per scavalcare ciò che è già posato sul suo rigo. La cella
cerca i gruppi solo quando un evento ne fa parte, e solo allora alloca gli ancoraggi: la cella
normale non fa lavoro in più.

**Test.** `tests/tuplets.rs` (6 test: la sola cifra sotto una travatura, la parentesi con una
pausa, i due lati, il rapporto e la cifra nascosta, l'annidamento, un gruppo oltre la stanghetta);
`tests/engine.rs` cambia l'aspetto di un gruppo sulla partitura di riferimento full e verifica il
motore. L'oracolo guadagna quattro operazioni: un gruppo nuovo (a volte annidato), una nota
inserita in un gruppo in un dodicesimo libero (l'ultima battuta del documento di partenza ora è
vuota, così c'è posto), il rapporto o l'aspetto di un gruppo cambiati, un gruppo tolto; i gruppi
che crea li ricava dai `ChangeSet`, perché il modello elenca i gruppi di una voce solo per ID. Con
5 000 casi circa 200 note entrano in un gruppo, e ogni caso passa. Lo screenshot continuo mostra
due terzine nella battuta 5 del violoncello (una sotto una travatura, una con una pausa) e un
"3:2" nella battuta 7 del violino. Memoria per cella: 1 250 byte sulla normale, 1 192 sulla
pesante (il vettore vuoto `tuplets`: 24 byte). Istruzioni rispetto a F2.19a1: celle da +0,1% a
+1,1%, la fila +1,7%, le partiture intere da +0,5% a +0,7%.

#### Gli abbellimenti (`cell::grace`)

Passo F2.19a3, con le scelte del proprietario. Un accordo di abbellimento non ha durata metrica:
sta `Before` (prima) dell'evento che orna o `After` (dopo) quello che segue (il *Nachschlag*). Gli
abbellimenti consecutivi di una voce a uno stesso scostamento e dalla stessa parte formano un
gruppo, disegnato accanto a una colonna, mai come colonna a sé: ogni abbellimento di un gruppo sta
in quella colonna, quindi anche la sua travatura si disegna nella cella (S1), non nella fila. Le
regole sono la precisazione "Grace notes" di ADR-0056:

| Domanda | Regola |
|---|---|
| Grandezza | 70% (`SMALL_SCALE`, quella di LilyPond e MuseScore): teste, alterazioni, bandierine, barretta, travature |
| Gambi | sempre in su con una sola voce (Gould), 3,5 × 0,7 spazi |
| Travatura | un gruppo di due o più abbellimenti con bandierina condivide una travatura piccola (`ItemKind::SmallBeam`, `BeamGroup::small`); un abbellimento solo ha una bandierina piccola |
| Barretta | `graceNoteSlashStemUp` di Bravura, piccola, agli ancoraggi `graceNoteSlash` di una bandierina di croma sul (primo) gambo |
| Alterazioni | secondo lo stato della battuta, che aggiornano (gli abbellimenti sono note nel tempo) |
| Posto | `Before` a sinistra della colonna del suo evento; `After` a sinistra della colonna successiva, o a destra dell'ultima quando chiude la battuta |

Un glifo piccolo è un normale elemento glifo con il byte libero a 1 (`Item::small_glyph`); gli
elementi restano da 16 byte. `ui::record_items` disegna i glifi piccoli in una seconda sequenza di
glifi al 70% della grandezza, e ogni travatura con lo spessore del suo tipo. `Item::bounds` scala
il riquadro di un glifo piccolo.

**Ordine nel tempo.** Gli abbellimenti vengono prima della loro nota nel tempo, quindi le loro
alterazioni devono entrare per prime nello stato della battuta; ma il loro posto dipende dallo
spazio della colonna, noto solo dopo le sue note. La cella quindi disegna ogni gruppo a x = 0
prima degli eventi della colonna (`Extras::prepare`, che applica anche i cambi di armatura fin lì)
e lo sposta al suo posto quando la colonna è completa (`place_left`): i gruppi `Before` più vicini
alle note, quelli `After` oltre, poi i cambi di armatura e di chiave più fuori di tutti (così un
cambio di chiave in quel punto vale anche per gli abbellimenti).

```rust
if !plain && (i == 0 || events.get(i - 1).is_some_and(|p| p.offset != e.offset)) {
    extras.alone_before(&mut cell, e.offset); // changes and graces with no event of their own
    pending = extras.prepare(e.offset);       // this offset's graces, before its notes
}
```

**Costo.** La prima versione costava il 5,9% di istruzioni in più sulle celle senza abbellimenti
(la contabilità girava a ogni colonna), oltre il 5% di ADR-0017: trovato nel profilo di Callgrind
(`place_left`, `prepare`, `alone_before`). Ora una battuta senza cambi né abbellimenti (`plain`) la
salta: +0,2%. La partitura di riferimento full, che ha abbellimenti da disegnare, +1,4%.

**Un errore di F2.19a2 trovato qui.** L'oracolo, che ora inserisce anche abbellimenti, ha colpito
un caso dei gruppi irregolari: la parentesi di una cella dipende dalle battute accanto (un gruppo
oltre la stanghetta mostra solo la cifra), quindi una nota del gruppo inserita nella battuta dopo
deve far incidere di nuovo questa battuta. Ora il motore incide di nuovo le battute vicine quando
la battuta modificata contiene gruppi irregolari, prima o dopo la modifica; la modifica di una nota
normale resta una battuta sola. Un test fisso in `tests/engine.rs` fallisce senza la correzione.

**Test.** `tests/grace.rs` (5 test: l'acciaccatura sola con bandierina, barretta e gambo in su su
una nota alta; la travatura piccola di un gruppo; il posto dei `Before`; il *Nachschlag* a metà
battuta e alla fine; un'alterazione che aggiorna lo stato della battuta, che fallisce se si toglie
l'aggiornamento). L'oracolo guadagna l'operazione 24 (un abbellimento prima o dopo un evento):
circa 1 700 accettati su 5 000 casi. Lo screenshot continuo mostra un'acciaccatura, due
appoggiature sotto travatura e due *Nachschläge*. Non ancora disegnati: segni sugli abbellimenti
(scelta del proprietario), punti e legature sugli abbellimenti, seconde negli accordi di abbellimenti.

#### Le legature di portamento (`slur`) e i gruppi irregolari oltre la stanghetta

Passo F2.19b2, con le scelte del proprietario. Una legatura di portamento unisce due eventi di uno
strumento e passa sopra tutto ciò che sta in mezzo, quindi la disegna la fila (S4) quando le sue
battute sono posate. Le legature si leggono dagli strumenti una volta per fila: le celle non tengono
niente per loro (nessuna memoria per cella).

| Domanda | Regola (ADR-0056, precisazione "Slurs") |
|---|---|
| Lato (`Auto`, Gould) | dal lato delle teste quando tutti i gambi sotto puntano dallo stesso lato (sotto i gambi in su, sopra quelli in giù), sopra quando sono misti; `Above` e `Below` a mano |
| Estremi | al centro della testa dal lato della testa, alla punta del gambo dal lato del gambo, a 0,3 spazi e fuori dai segni della propria nota (staccati e tenuti dentro la legatura) |
| Altezza | almeno la curva di default (`slur_height`, la regola di LilyPond con i suoi valori per le legature di portamento, limit 2,0 e ratio 0,25), alta quanto serve a scavalcare con 0,35 di margine ogni elemento del suo rigo fra gli estremi; oltre 2,5 spazi si spostano invece gli estremi |
| File | due metà, come le legature di valore: fino alla fine della fila, poi dal prefisso della fila dopo |

Una legatura di portamento è **due elementi** (scelta del proprietario): i suoi estremi
(`ItemKind::SlurAbove`/`SlurBelow`, come una legatura di valore) e il suo **picco**
(`ItemKind::SlurPeak`), il centro della sua linea mediana. Il picco è un punto, quindi il riquadro
dell'inchiostro di ogni elemento sta in piedi da solo; `ui` legge l'altezza come la distanza del
picco dalla corda e riempie la stessa mezzaluna di una legatura di valore (`record_curve`, in
comune). La curva è una cubica con i punti di controllo interni a un terzo e due terzi, alzati di
4/3 dell'altezza: la sua linea mediana sta allora esattamente `4·h·u·(1 − u)` sopra la corda alla
frazione `u`, quindi l'altezza che scavalca un ostacolo che sporge di `d` oltre la corda è
`d / (4·u·(1 − u))`:

```rust
.map(|(u, reach)| (reach - lift) / (4.0 * u * (1.0 - u)))
.fold(slur_height(length), f32::max)
```

Trovato a occhio sulla vista continua: i primi estremi cadevano sugli staccati delle note
estreme; ora un estremo scavalca ogni glifo della propria nota dal suo lato.

**Gruppi irregolari oltre la stanghetta** (ADR-0056 R22). La cella annota se un gruppo continua
nella battuta prima o dopo (`TupletGroup::across`); `Auto` allora mostra la parentesi (nessuna
travatura sola può unire tutto il gruppo). La fila unisce i pezzi di un gruppo in una parentesi
sola con una sola cifra, scavalcando il rigo su tutte le battute che attraversa; un gruppo che
continua oltre la fila resta aperto lì (senza gancio) e arriva al bordo della fila, e solo il pezzo
con l'inizio del gruppo mostra la cifra.

**Test e costo.** `tests/slurs.rs` (6 test: l'altezza di default, i tre casi di `Auto`, un estremo
alla punta del gambo, una legatura che scavalca una nota alta, che fallisce se si toglie lo
scavalcamento, due metà fra due file, i due elementi che si spostano insieme); `tests/tuplets.rs`
guadagna la parentesi oltre la stanghetta e la divisione a fine fila. Il benchmark `row` ora gira
anche sulla partitura di riferimento full (3,06 milioni di istruzioni per dieci battute; le
legature di portamento circa il 7%). La memoria per cella non cambia. Non ancora disegnate: una
legatura che attraversa una fila intera, legature fra voci diverse o con abbellimenti.

#### Le dinamiche e le forcelle (`dynamics`)

Passo F2.19c1, con le scelte del proprietario. Una dinamica sta in un punto della partitura (una
battuta e una distanza dal suo inizio), una forcella va da un punto a un altro; entrambe
appartengono a uno strumento e si mostrano sul rigo indicato dal loro `DynamicPlacement`. Come le
legature di portamento, la fila (S4) le legge dagli strumenti una volta per fila e le disegna per
ultime, dopo legature di valore e di portamento: le celle non tengono nulla per loro. Le dinamiche
di una fila si trovano con una ricerca binaria (il modello le tiene in ordine di partitura); le
forcelle sono ordinate solo per inizio, quindi si scorrono quelle cominciate prima della fine della
fila (una cominciata molto prima può arrivare fin qui).

| Domanda | Regola (precisazione "Dinamiche e forcelle" di ADR-0056) |
|---|---|
| Lato | sempre sotto il rigo indicato dal modello (sopra per i righi cantati quando ci saranno le parole, fra i due righi del pianoforte con F2.20) |
| Glifo | ogni dinamica con nome è un solo glifo SMuFL già composto (`dynamicMF`, `dynamicSforzato`…); un testo libero fatto solo delle lettere p m f r s z n si compone lettera per lettera; ogni altro testo (e le forcelle *cresc.*/*dim.*) aspetta un font corsivo |
| Posizione orizzontale | il **centro ottico** del glifo (l'ancoraggio `opticalCenter` di Bravura: la pancia della p, non il centro del riquadro di mp) sulle teste o sulla pausa del suo rigo in quel punto; fra due colonne, in proporzione al tempo |
| Estremi della forcella | 0,5 spazi dopo la dinamica d'inizio (o dalla prima testa); 0,5 prima della stanghetta quando finisce all'inizio di una battuta, anche se lì c'è una dinamica (il `to-barline` di LilyPond), altrimenti 0,5 prima della dinamica o della testa di fine; *niente*: il cerchietto di Bravura all'estremo chiuso |
| Posizione verticale | **catene**: una dinamica e le forcelle che toccano il suo punto stanno su una sola linea, il centro delle forcelle a metà altezza di una *m*; l'inchiostro della catena almeno 1,0 spazi sotto l'ultima linea e 0,5 sotto tutto ciò che il suo rigo ha sopra (teste, tagli, gambi, travature, segni, legature di valore, legature di portamento contate con la loro curva) |
| File | una forcella che attraversa la fine di una fila è aperta a metà alla rottura e riparte aperta a metà dopo il prefisso della fila seguente; una che attraversa una fila intera va da 0,35 a 0,65 della sua apertura |

Le catene si trovano con una piccola union–find sugli oggetti di un rigo: due oggetti che
condividono un punto (una dinamica e l'estremo di una forcella, due forcelle che si toccano) si
uniscono. Poi ogni catena sale più che può:

```rust
let floor = (staff_top + STAFF_BOTTOM + STAFF_GAP).max(reach + PADDING);
let centre = floor - top;
```

dove `reach` è il punto più basso dell'inchiostro del rigo sotto tutta l'estensione della catena e
`top` quanto l'inchiostro della catena stessa sale sopra la sua linea centrale (la lettera più
alta, metà dell'apertura della forcella). L'inchiostro dei righi si raccoglie una volta per fila
per **tutti** i righi in un solo passaggio, ogni elemento al rigo la cui linea centrale è più
vicina (`nearest_staff`, una ricerca binaria): la prima versione lo raccoglieva una volta per ogni
rigo con dinamiche, e sulla partitura completa di riferimento costava più dell'intera fila (7,8
invece di 3,1 milioni di istruzioni nel benchmark `row`). Ora legge solo le battute raggiunte da
qualche dinamica o forcella, tiene solo i righi che ne hanno, distingue gli elementi dal loro tipo
(letto direttamente) invece che dalla forma decodificata, ricorda la fascia dell'ultimo rigo
(`Band`: gli elementi di una battuta arrivano rigo per rigo), e sposta in coordinate di fila il
riquadro di un elemento come semplici numeri invece di spostare l'elemento, che arrotonda due
coordinate.

**Legature di portamento rese più economiche strada facendo.** Il controllo dei benchmark della
CI (ADR-0017, 5%) ha fermato la prima versione a +16%; cercando il costo si è visto che
`staff_items` delle legature spostava in coordinate di fila ogni elemento di ogni rigo delle
battute coperte (due arrotondamenti ciascuno) prima di tenere solo quelli del proprio rigo, e
trovava il rigo di ogni elemento scorrendo tutti i righi. Ora li separa prima, in coordinate di
battuta, con `nearest_staff`, e sposta solo quelli del proprio rigo: le file della partitura
completa sono identiche elemento per elemento (18 392 elementi confrontati, 648 di legature), e
l'intera fila costa meno di prima delle dinamiche.

Una forcella si disegna con un nuovo tipo di elemento, `ItemKind::HairpinLine`: una linea dritta
sottile, salvata e disegnata come una travatura (un parallelogramma, lo spessore delle forcelle di
Bravura, 0,16), quindi `ui` non ha avuto bisogno di codice nuovo. Una forcella è **due linee per
ogni battuta che attraversa**, ciascuna nella sua battuta: la x di un elemento è un `i16` in
1/256 di spazio, quindi un solo elemento per una forcella lunga molte battute potrebbe uscire
dall'intervallo. La linea di ogni battuta comincia esattamente dove finiva la salita salvata
(arrotondata) della precedente:

```rust
upper += Item::stored_rise(-grow);
lower += Item::stored_rise(grow);
```

La tabella SMuFL ha guadagnato i 30 glifi delle dinamiche (code point verificati sul font da
`tests/smufl_font.rs`) e l'ancoraggio `opticalCenter`. Trovato scrivendo i test: un diminuendo
cominciava chiuso (le aperture erano scambiate invece che rovesciate); trovato a occhio sulla vista
continua: una forcella che finiva sulla prima nota di una battuta attraversava la stanghetta per
arrivare alla dinamica.

**Test e costo.** `tests/dynamics.rs` (10 test: il centro ottico e la distanza dal rigo, una nota
grave evitata, una catena su una sola linea fra p e f, la regola della stanghetta con e senza
dinamica, due linee per battuta che si toccano, le aperture fra le file e attraverso una fila
intera, il cerchietto del *niente*, le lettere composte e il testo lasciato fuori, un punto
messo in proporzione al tempo, una legatura sotto evitata seguendo la curva); sei mutazioni delle
regole (margine, curva della legatura, centro ottico, stanghetta, arrotondamento riportato,
apertura alla rottura) vengono colte tutte. Il benchmark `row` sulla partitura completa: da 3,06 a
2,12 milioni di istruzioni (−31%, dinamiche e forcelle comprese, grazie alla correzione delle
legature). Nessuna memoria in più per cella. Lo screenshot continuo mostra
p < f, un diminuendo a mp, un crescendo a cavallo delle due strisce fino a ff, e nel violoncello
mf, fp e un diminuendo al *niente*. Non disegnati in F2.19c1: il testo libero e *cresc.*/*dim.* (sono
arrivati con un font corsivo in F2.19d1, vedi *Le parole nella partitura* più sotto), le dinamiche che allargano la spaziatura (due dinamiche su note vicine possono
toccarsi).

#### Le parole nella partitura (`text`)

Il passo F2.19d1 dà alla partitura le sue prime **parole**: *cresc.* e *dim.* prima dei loro
trattini, e le parole di una dinamica scritta come testo libero ("più f", "subito p", "dolce"), con
le scelte T1–T7 del proprietario e l'**ADR-0057**. Fino a ora tutto ciò che la partitura disegnava
veniva da Bravura.

**Il font.** Le partiture stampano queste parole in un corsivo con grazie. Il programma ora porta
con sé Source Serif 4 Italic (`FaceId::SourceSerifItalic`), che era già nel repository per le guide,
con la licenza verificata: circa 169 KB in più. Academico, il compagno di testo di Bravura, non ha
una fonte pubblica ufficiale; Edwin di MuseScore era l'alternativa (la sua licenza resta da
verificare). Le parole sono notazione, come *pp* o "8va", quindi non si traducono mai e non stanno
in nessun catalogo Fluent (ADR-0057 ST4).

**Composte dal motore di incisione.** `src/text.rs` compone una parola con `orchestra-text`
(crenatura, legature tipografiche) con un corpo di `TEXT_EM` = 2,2 spazi del rigo, così la fila
conosce la larghezza vera di ciò che piazza. Un elemento inciso ha ancora 16 byte e non contiene
stringhe, quindi ogni glifo diventa un elemento di un tipo nuovo, `ItemKind::TextGlyph`: l'ID del
glifo nel campo `extent` (16 bit, esattamente l'intervallo di un font) e il suo avanzamento nel byte
`rise`, in sedicesimi di spazio. Il suo riquadro non ha bisogno del font: l'avanzamento in
larghezza, e ascendente e discendente del font (`TEXT_ASCENT` 0,88 em, `TEXT_DESCENT` 0,25 em, che
`tests/text.rs` verifica su ogni glifo delle parole che la partitura stampa). `ui` disegna questi
elementi come una sola serie di glifi del font di testo (`score::record_text`). `line::place` riceve
quindi un `&mut Words`, il compositore che il chiamante crea una volta e presta a ogni fila, e
raggruppa i righi con le loro altezze, `(&[StaffId], &[f32])`, per restare a sette argomenti; ogni
chiamante è cambiato nello stesso commit. `Words` tiene una **cache** delle parole già composte: la
prima versione creava un compositore per fila, e il controllo dei benchmark l'ha fermata a +21% su
una fila della partitura completa, il cui "dolce" e il cui *cresc.* venivano composti di nuovo a
ogni fila (con i piani di harfrust ricostruiti ogni volta). Ora ogni parola distinta si compone una
volta sola, un ridisegno paga una ricerca per parola, e una fila senza parole non tocca il
compositore (opzione A del proprietario, una precisione di ADR-0057 ST2).

**Dinamiche fatte di parole (T5).** Una dinamica a testo libero si divide in parole: una parola di
lettere dinamiche si compone con le lettere di Bravura come prima, ogni altra parola si compone nel
font di testo, sulla stessa linea di base, a uno spazio del font di distanza. La prima parola di
lettere tiene il suo centro ottico sulle teste ("più **f**": la *f* sta dove starebbe una *f* da
sola); un testo che non ne ha comincia dal bordo sinistro delle teste:

```rust
let x = match letters.and_then(|range| origins.get(range)) {
    Some([(Piece::Symbol(glyph), dx)]) => centre - (dx + anchor),
    Some(word) => centre - f32::midpoint(wl, wr),
    None => left - l,
};
```

**Forcelle fatte di parole (T4).** Una forcella in stile `Text` tiene gli estremi del cuneo, ma
disegna "cresc." o "dim." dove il cuneo comincerebbe, poi i trattini (`ItemKind::HairpinDash`, 0,5
ogni 1,5, lo spessore delle forcelle di Bravura) sulla linea centrale della catena, a 0,4 dalla
parola, fino a dove il cuneo finirebbe. Dove un a capo la interrompe, la fila successiva disegna solo
i trattini. Fa parte della sua catena come un cuneo, quindi ne condivide la linea con le dinamiche.

**Espressioni (F2.19d2).** *dolce*, *espress.*, *sempre*, "p dolce" non sono un oggetto a sé:
sono dinamiche a testo libero (ADR-0024 §15, opzione B del proprietario). Un secondo oggetto per le
stesse parole avrebbe dato due modi di scrivere "dolce", il doppione che il progetto vieta; Dorico
ragiona allo stesso modo, e MusicXML scrive entrambi come `<words>`. Senza livello, un'espressione
lascia il livello in vigore (`tests/loudness_cases.rs`, `expressions_keep_or_set_the_level`:
"dolce" dopo un *p* lo mantiene, "più f" con livello *f* suona *f*); la sua incisione è quella
delle dinamiche (`tests/dynamics.rs`, `expressions_are_free_text_dynamics`). I testi che cambiano
come si suona (*pizz.*, *arco*), sopra il rigo, arrivano con le tecniche esecutive e il loro
playback.

**Test e costo.** `tests/text.rs` (3: i riquadri del font contro le costanti, uno spazio più stretto
di una parola, una parola composta una volta e poi servita dalla cache); `tests/dynamics.rs` ne guadagna tre (parole e lettere sulla stessa linea di base con
il centro ottico della lettera sulla nota, parole sole dal bordo della testa, cresc. e dim. con i
trattini a cavallo di un a capo) al posto del vecchio "il testo aspetta un font"; due mutazioni (il
testo centrato invece che dal bordo della testa, il riquadro della lettera invece del suo centro
ottico) vengono colte. Rispetto a `main`, la `row` della partitura completa costa +10,3% (da 2,12 a
2,34 milioni di istruzioni): le sue dieci battute ora disegnano un "dolce" e un *cresc.* che prima
venivano saltati, due oggetti in più nelle loro catene e due righi in più di cui si legge
l'inchiostro (solo `Item::bounds` da 0,32 a 0,46 milioni); le parole vengono dalla cache. Accettato
dal proprietario con il trailer `Bench-regression: accepted` (ADR-0017 §6); una lettura più veloce
dell'inchiostro delle dinamiche è annotata per F2.23. Tutto il resto resta entro lo 0,6%. Lo
screenshot continuo mostra "dolce" nel violino, "subito p" e un
*cresc.* a cavallo delle strisce nel violoncello. Non fatto: il *niente* nello stile testuale, le
parole che allargano la spaziatura.

#### Le linee d'ottava (`ottava`)

Il passo F2.19c2b disegna le linee d'ottava che F2.19c2a ha messo nel modello (ADR-0024 §14), con
le scelte P1–P9 del proprietario (ADR-0056 R37–R40). Il lavoro ha due metà, e solo la seconda è un
modulo nuovo.

**Le note sotto una linea, nella cella.** Un Do6 sotto un "8va" va disegnato dove starebbe un Do5.
La cella sceglie l'altezza da mostrare in un solo punto, `gather` in `src/cell.rs`: l'altezza
reale, o quella scritta di uno strumento traspositore. Le ottave si tolgono lì, subito dopo quella
scelta, così tutto ciò che viene dopo (gambi, tagli addizionali, travature, punti, abbellimenti, e
lo stato delle alterazioni della battuta, che per la scelta P7 segue le altezze scritte) vede
semplicemente una nota più bassa:

```rust
(n.id().get(), octaves_down(shown, octaves), n.tie())
```

Quale linea vale lo trova il motore di incisione, non il modello (P8). `ottava_stretches` dà le
linee del rigo che arrivano alla battuta, come tratti locali alla battuta `(from, to, octaves)`, ed
è vuota (nessuna allocazione) nella battuta normale. Lo strumento tiene le sue linee ordinate per
inizio, tutti i righi mescolati: una ricerca binaria trova le linee che cominciano entro la
battuta, poi un passo all'indietro si ferma alla prima linea di questo rigo che finisce prima della
battuta, perché le linee di uno stesso rigo non si sovrappongono mai e quindi finiscono nello
stesso ordine in cui cominciano. `ottava_at` risponde poi per ogni evento in base al suo offset.

**La linea, nella fila.** `src/ottava.rs` disegna la linea dopo tutto il resto della fila,
dinamiche comprese, come `dynamics` fa per i suoi oggetti (prende in prestito il `Row` di quel
modulo, che sa dove sta ogni colonna della fila). Per ogni linea che arriva alla fila:

- la **sigla** (P1) è l'8va, 15ma, 22ma di Bravura sopra il rigo, 8vb, 15mb, 22mb sotto; dove una
  linea arriva dalla fila precedente è il numero tra parentesi, "(8)" (P5), dopo il prefisso della
  fila. Comincia dal bordo sinistro della prima testa sotto la linea, abbellimenti compresi: la
  vista continua mostrava la sigla che partiva dalla nota principale, a destra dei suoi
  abbellimenti, quindi ora `Row::heads_with` può contare anche le teste piccole;
- i **trattini** (P6) sono lunghi 0,5 ogni 1,0 spazio, da 0,25 dopo la sigla fino al bordo destro
  dell'ultima testa sotto la linea (`last_head_right`, che risale dalla fine della linea sulle
  colonne del suo rigo), oppure fino a 0,3 prima della fine della fila quando la linea continua;
- il **gancio** (P4), lungo 1,0, si piega verso il rigo alla fine della linea, e solo lì;
- l'**altezza** (P3): sigla e trattini stanno su una sola linea per fila, a metà altezza del
  numero, ad almeno 1,0 dal rigo e 0,5 da tutto ciò che il rigo ha sotto l'estensione della linea
  (`staff_ink` raccoglie il riquadro di ogni elemento, una legatura con il suo colmo).

Il nostro strato di disegno non ha un tratto tratteggiato, quindi ogni trattino è un elemento a
sé, di un tipo nuovo `ItemKind::OttavaDash`, e il gancio è un `ItemKind::OttavaHook`: entrambi sono
linee semplici con lo spessore delle linee d'ottava di Bravura (0,16), quindi `ui` li disegna con
il codice che aveva già. Il disegno resta regolare a cavallo delle stanghette, perché è la fila a
mettere ogni trattino.

Il motore (`engraver.rs`) legge `ChangeSet::ottavas_changed()`: per ogni passaggio (prima e dopo
uno spostamento) incide di nuovo le celle del suo rigo dalla battuta dell'inizio a quella della
fine. La fila la ridisegna chi la impagina, come per le dinamiche.

**Test e costo.** `tests/ottavas.rs` (12 test: ogni tipo che sposta le teste delle sue ottave, una
linea dentro una battuta, gli abbellimenti, lo stato delle alterazioni sulle altezze scritte, sigla,
trattini e gancio dell'8va, i tre tipi "bassa" sotto, le sigle "alta", l'a capo con "(8)", la linea
che evita le note acute, l'8vb fuori da una dinamica, la sigla dagli abbellimenti, niente disegnato
senza linee); quattro mutazioni (nessuno spostamento d'ottava, l'inchiostro ignorato, la linea
disegnata prima delle dinamiche, gli abbellimenti esclusi dall'inizio della sigla) vengono colte
tutte. L'oracolo a proprietà guadagna l'operazione 26 (linee aggiunte, spostate, tolte; 2 000 casi
a mano, 12 264 comandi accettati su 14 036, nessuna differenza), e togliere la gestione del motore
lo fa fallire subito. La tabella SMuFL guadagna gli undici glifi delle ottave. Rispetto a `main` (`cargo xtask bench --compare main`) le partiture senza linee pagano una
ricerca vuota per cella: `cells` +0,44% (normale), +0,42% (pesante), +0,37% (partitura completa);
`row` −2,5% sulla partitura semplice e −0,25% su quella completa; nient'altro si sposta di più
dello 0,5%. Lo screenshot
continuo mostra un 8va sopra il violino a cavallo delle strisce, che continua con "(8)", e un 8vb
sotto il violoncello. Non fatto: le linee che allargano la spaziatura o la distanza fra i righi
(F2.20), e una legatura di valore che entra o esce da una linea unisce due altezze scritte
diverse.

#### Le legature di valore (`tie`)

Passo F2.19b1, con le scelte del proprietario. Una legatura di valore unisce due teste, spesso
oltre una stanghetta, quindi la disegna la fila (S4) quando tutte le sue battute sono posate: la
cella (S1) annota dove parte ogni legatura (`TieStart`: la testa, l'ID della nota d'arrivo, il
lato), e `tie::draw_row` trova la testa d'arrivo fra gli elementi posati della fila per quell'ID
(il bersaglio di ogni elemento testa è la sua nota). Le regole sono la precisazione "Ties" di
ADR-0056:

| Domanda | Regola |
|---|---|
| Lato | una nota singola dal lato opposto al gambo; in un accordo le note sopra il suo centro sopra, quelle sotto sotto, quella centrale dal lato opposto al gambo (Gould, LilyPond) |
| Estremi | subito a destra della prima testa e subito a sinistra della seconda, 0,3 spazi fuori dai loro centri |
| Altezza | non salvata: `item::tie_height(length)`, la regola di LilyPond `limit · 2/π · atan(π/2 · ratio/limit · length)` con limit 1,0 e ratio 0,333 |
| Lascia vibrare | una legatura di 2 spazi verso destra, legata a niente |
| Fine di una fila (Gould) | una legatura la cui nota d'arrivo è in una fila successiva arriva alla fine della fila; la fila con la nota d'arrivo comincia con una mezza legatura dopo il suo prefisso (`PlacedBar::prefix_end`) |

Una legatura è un solo elemento da 16 byte (`ItemKind::TieAbove`/`TieBelow`), salvato come una
travatura: l'inizio, la lunghezza, il dislivello; l'altezza segue dalla lunghezza, quindi non serve
altro. `ui` la riempie come una mezzaluna fra due curve cubiche, con gli spessori delle legature di
Bravura agli estremi (0,1) e al centro (0,22):

```rust
// A cubic's middle reaches 3/4 of its control points' offset.
let controls = |extra: f32| 4.0 / 3.0 * (height + extra);
```

I sistemi arrivano in F2.20; fino ad allora le file sono le strisce della vista continua, e anche
l'indice degli oggetti disegnati di ADR-0056 EG3 passa a F2.20 (scelta del proprietario: oggi S4
non è in cache, quindi non c'è niente da invalidare). Una mezza legatura entrante prende il lato
dalla testa d'arrivo (sopra se sta sulla linea centrale del suo rigo o sopra), una semplificazione
per gli accordi; una legatura da una nota puntata non comincia ancora dopo il punto.

**Test.** `tests/ties.rs` (6 test: la regola dell'altezza, una nota singola da ciascun lato, un
accordo diviso in due, una legatura oltre la stanghetta disegnata nella sua prima battuta, un
lascia vibrare, due mezze legature fra due file). La fila golden guadagna la sua prima legatura.
Lo screenshot continuo mostra la legatura del violino fra le battute 4 e 5, il Sol del violoncello
oltre la fine della prima striscia e i lascia vibrare sul suo ultimo accordo. Memoria per cella
1 173 / 1 121 byte (la sezione vuota `ties`: 16 byte); istruzioni entro ±1,5%.

#### La compattazione della cella (`Cell`, F2.19a2b)

Una cella, una volta incisa, non cresce più: una modifica la incide di nuovo da zero. Quindi tutti
i vettori di una `Cell` (`items`, `columns`, `spans`, `beams`, `tuplets`, `carried_out` e
`Context::carried`) e i tre di ogni `BeamGroup` (`stems`, `beams`, `marks`) ora sono **sezioni
fisse** (`Box<[T]>`: un puntatore e una lunghezza, 16 byte, invece dei 24 di un vettore con la sua
capacità). L'incisione lavora su una bozza privata, `Draft`, con i vettori, e `Draft::finish` li
trasforma in sezioni alla fine, al posto dello `shrink_to_fit` di F2.18c2. Chi legge la cella usava
già sezioni e iteratori, quindi nient'altro è cambiato.

```rust
fn finish(self) -> Cell {
    Cell {
        items: self.items.into_boxed_slice(),
        // ...
    }
}
```

La memoria per cella è passata da 1 250 a **1 157 byte** sulla partitura normale e da 1 192 a 1 105
sulla pesante (circa 33 MB); la struttura della cella da 200 a 144 byte. Il tetto del test ora è
1 250 byte (approvato dal proprietario). La prima versione costava l'1% di istruzioni in più per
cella: i vettori di un gruppo di travatura si raccolgono da un `filter_map`, che cresce a raddoppi,
e la conversione poi riallocava per togliere lo spazio in più, che prima restava. `exact` li
costruisce invece della loro misura nota: resta circa +0,6% per cella, per circa l'8% di memoria in
meno.

#### Le colonne di una battuta (`column`) e una fila di battute (`line`)

Passo F2.18b1, stadio S2 dell'ADR-0056. `BarColumns::build(cells, bar_length)` fonde le celle dei
righi di una battuta in un'unica fila di colonne ritmiche e mette una **molla** dopo ciascuna
(regole R1–R2): la lunghezza naturale di Gourlay `ds / d · space(d)`, dove `ds` è il tempo fino alla
colonna successiva e `d` la **durata più breve che suona** lì su qualunque rigo, note tenute comprese
(ogni cella registra per questo gli intervalli di tempo dei suoi eventi), e
`space(d) = 2,0 · (1 + 0,7 · log₂(d / ⅛))`: una croma 2,0 spazi, una semiminima 3,4, una minima
4,8, una semibreve 6,2. Questi valori li ha tarati il proprietario a occhio sulla vista continua
(F2.18c1), partendo dai 2,4 e 0,6 di LilyPond: note più vicine, e note lunghe più distanziate di
quelle brevi. Le **aste** tengono separate le colonne di ogni rigo con
il loro inchiostro più un margine di 0,45 spazi (0,3 prima della prova a occhio del
proprietario); un rigo che non ha niente in mezzo dà un'asta su
più molle, risolta come descrivono Haken e Blostein: la forza che allunga la catena fino all'asta
dà a ciascuna molla della catena la sua lunghezza minima. Così ogni molla vale
`max(min, forza · inv)`, e la larghezza della battuta in funzione della forza è lineare a tratti:

```rust
let columns = BarColumns::build(&cells_of_the_bar, bar_length, SpacingRule::default());
let width = columns.width(1.0);            // O(log s): sorted thresholds + prefix sums
columns.column_x(1.0, &mut xs);            // the x of every column
```

Il logaritmo è `numeric::log2`, scritto con le sole operazioni di base, così la spaziatura dà gli
stessi bit su ogni piattaforma (ADR-0056 EG8); un test di unità lo confronta con quello di sistema
entro 2·10⁻⁶, ed esattamente sulle potenze di due (`log2(0.125) == -3`), dove conta solo
l'esponente: i rapporti fra le figure e la croma sono quasi sempre potenze di due, quindi la loro
spaziatura è esatta.

`line::place(doc, words, staves, bars, force, gaps, options)` è il seme di S4: dispone battute
consecutive a una forza, con il **prefisso** di ogni battuta (chiave, armatura e metro all'inizio
della riga e dove cambiano dentro la riga, allineati fra i righi), le linee dei righi, gli elementi
delle celle alle loro colonne e la **stanghetta** che deduce (ritornelli dalla forma, finale in fondo,
doppia prima di un cambio di armatura o di metro, semplice altrimenti). Un rigo che ha solo una
pausa di battuta intera la riceve centrata. Ogni `PlacedBar` ha la sua x nella fila e i suoi
elementi in **una lista per rigo**, ciascuna nelle coordinate di quel rigo: x dal bordo sinistro
della battuta, y dalla linea superiore del rigo. Le travature arrivano con F2.18c.

**Perché una lista per rigo (F2.20a2a1).** Fino a F2.20a2a1 gli elementi di una battuta erano una
sola lista, con la y misurata dalla linea superiore del primo rigo, e chi chiamava dava l'altezza
di ogni rigo. Le coordinate degli elementi sono interi a 16 bit in 1/256 di spazio, quindi ±128
spazi (EG9): bastano per una battuta, non per un sistema di trenta righi a circa dieci spazi l'uno
dall'altro, il cui ultimo rigo starebbe 300 spazi più in basso. E per distanziare i righi secondo
l'inchiostro vero (F2.20a2a2) bisogna sapere a quale rigo appartiene ogni elemento, cosa che una
lista mescolata perde: legature di portamento, dinamiche, linee d'ottava e gruppi irregolari oltre
la stanghetta la indovinavano dall'altezza dell'elemento (il rigo con la linea centrale più
vicina). Il proprietario ha scelto l'opzione A: ogni rigo tiene la sua lista nelle sue coordinate,
e chi disegna la fila aggiunge l'altezza del rigo, un numero per rigo:

```rust
pub struct PlacedBar {
    pub bar: BarId,
    pub x: f32,
    pub width: f32,
    pub prefix_end: f32,
    pub staves: Vec<Vec<Item>>,   // one list per staff, each in its staff's coordinates
}
let items = bar.staff(1);         // the second staff's items, its top line at y = 0
```

Ogni fase dopo le battute ora lavora sulla lista di un rigo: `tie::Placed` e `tuplet::Part` portano
l'indice del loro rigo, `slur::staff_items` e `staff_ink` delle dinamiche e delle linee d'ottava
leggono solo gli elementi di quel rigo (quindi `nearest_staff` e la sua `Band` non ci sono più), e
ciascuna disegna in `PlacedBar::staff_mut`. Ogni rigo ha anche la sua stanghetta (`line::close_bar`
la disegna su ogni rigo, poi le linee del rigo), dalla linea superiore a quella inferiore: le linee che uniscono i righi del pianoforte sono arrivate in F2.20a2a2
(più sotto) e quelle di un gruppo di strumenti arrivano in F2.20a2b (scelta D4). La scena della
vista continua aggiunge la linea superiore di ogni rigo quando disegna, da F2.20a2a2 quella
calcolata dalla fila. `PlacedBar::items()` scorre gli elementi di ogni rigo in ordine, per un rigo
solo semplicemente i suoi elementi: il test golden non cambia.

La scena di screenshot `engraving-continuous` (`crates/app/src/specimen.rs`, fuori dalle guide)
costruisce nel programma stesso una dimostrazione di dieci battute per violino, violoncello e pianoforte (da F2.20a2a2; le
partiture di riferimento sono solo per i test, ADR-0031) e la disegna in due strisce alla forza
naturale: è l'immagine su cui si tarano a occhio le distanze provvisorie. `tests/columns.rs`
verifica le molle, la regola delle note tenute, le aste su più molle e che larghezza e posizioni
delle colonne coincidano a ogni forza.

#### La spaziatura verticale di una fila (`vertical`, F2.20a2a2)

Fino a F2.20a2a2 la scena continua metteva i suoi due righi a dodici spazi l'uno dall'altro, un
numero scelto a occhio. Ora è la fila stessa a decidere quanto distano i suoi righi, dal loro
inchiostro, e a unire ciò che va unito. `place` restituisce una `PlacedRow` invece di un
`Vec<PlacedBar>`:

```rust
pub struct PlacedRow {
    pub bars: Vec<PlacedBar>,   // as before: one list of items per staff, in its coordinates
    pub staff_tops: Vec<f32>,   // each staff's top line, from the first staff's (0 for the first)
}
let row = place(&doc, &mut words, &staves, &inputs, 1.0, PrefixGaps::default(), options);
let (ink_top, ink_bottom) = row.ink_extent();   // how far the row's ink reaches, up and down
```

`PlacedRow` si legge come la slice delle sue battute (`Deref<Target = [PlacedBar]>`), quindi i
chiamanti che scrivevano `row[0]` o `for bar in &row` non sono cambiati.

**La distanza tra due righi (scelte D1–D3 del proprietario).** `vertical::gaps` taglia la larghezza
della fila in colonne larghe un quarto di spazio (`STEP`). Per ogni rigo, `vertical::profile` tiene
per colonna il punto più alto del suo inchiostro (mai sotto la linea superiore) e il più basso (mai
sopra la linea inferiore); linee del rigo e stanghette sono saltate, e una legatura di portamento
conta con l'altezza del suo culmine per tutta la sua lunghezza. In ogni colonna, due righi vicini
hanno bisogno dell'inchiostro del rigo sopra sotto la sua linea inferiore, più l'inchiostro del rigo
sotto sopra la sua linea superiore, più `INK_MARGIN` (1,5 spazi); la distanza è il bisogno più
grande tra le colonne, mai meno di `MIN_BETWEEN_INSTRUMENTS` (6) o, tra due righi dello stesso
strumento, di `MIN_INSIDE_INSTRUMENT` (5). Un solo riquadro per rigo allontanerebbe due righi appena
una nota qualsiasi esce dal rigo: il profilo lascia stare le note acute del rigo sotto sotto un
tratto tranquillo di quello sopra (LilyPond chiama questi profili skyline e li tiene come spezzate
esatte; le colonne sono più semplici, e al massimo un quarto di spazio più prudenti in orizzontale).
La distanza vale per tutta la fila (D3), così i righi non ondeggiano da una battuta all'altra.
Costo: un passaggio sugli elementi, uno sulle colonne per ogni coppia di righi, quattro vettori di
colonne per fila qualunque sia il numero dei righi.

**Cosa unisce i righi (D4, E1, E2).** `vertical::join` lavora quando le distanze sono note:

- ogni stanghetta di un rigo il cui rigo successivo appartiene allo stesso strumento prosegue fino
  alla linea superiore di quel rigo (le stanghette del pianoforte attraversano lo spazio tra i suoi
  righi; strumenti diversi tengono stanghette separate a meno che una parentesi non le unisca,
  F2.20a2b2, più sotto);
- nella prima battuta della fila, una linea sottile sul bordo sinistro unisce tutti i righi (E2: la
  "stanghetta di sistema" che ogni incisore disegna);
- uno strumento con più righi riceve una graffa a sinistra di quella linea (E1): il glifo `brace` di
  Bravura (U+E000, aggiunto a `smufl`) scalato sull'altezza dalla linea superiore del primo rigo a
  quella inferiore dell'ultimo. È un nuovo tipo di elemento, `ItemKind::Brace`, il cui `extent`
  contiene quell'altezza; `Item::brace_scale` dà la scala e `orchestra-ui` disegna il contorno a
  quella grandezza.

Ogni linea che attraversa lo spazio tra due righi è memorizzata nella lista del rigo **sopra**,
dalla sua linea superiore fino alla linea superiore del rigo successivo: qualche decina di spazi al
massimo, così anche un sistema di molti righi non ha mai bisogno di un elemento più lungo dei 256
spazi che un elemento può contenere.

**Dinamiche tra i righi del pianoforte (E3).** Le dinamiche e le forcelle scritte su un rigo il cui
strumento ha un altro rigo sotto stanno tra i due. `dynamics::draw_row` non le disegna più: le
restituisce come `Deferred` (il rigo e i suoi oggetti). Quando le distanze sono note,
`dynamics::draw_between` prende, per ogni catena di dinamiche e forcelle, l'inchiostro più basso del
rigo sopra sulle colonne della catena e il più alto di quello sotto; la catena è centrata nella
fascia libera tra i due (`PADDING` dalle note, `STAFF_GAP` dalle linee), e se non ci sta la distanza
cresce finché non ci sta. Ogni oggetto ora registra anche il suo `bottom`, per quella misura. Il
raggruppamento in catene (`dynamics::chains`, la stessa union-find di prima) è condiviso dai due
percorsi. I due profili affacciati su quello spazio sono quelli che `vertical::gaps` ha appena
misurato: `gaps` li conserva per i righi indicati come differiti (`vertical::Between`), e
`draw_between` li legge invece di ricostruirli.

**Quanto costa.** La prima versione raddoppiava le istruzioni per collocare una fila (benchmark
`row`: +126 % sulla partitura di riferimento normale, +67 % su quella completa). Tre modifiche che
lasciano identico il risultato l'hanno ridotto: un elemento che sta tra la linea superiore e quella
inferiore del suo rigo (la maggior parte di teste, gambi e alterazioni) è saltato prima di
calcolarne le colonne, perché non può cambiare il profilo; un elemento che esce dal rigo da un lato
aggiorna solo quel lato; la colonna di una x è una conversione del valore già limitato invece di una
chiamata a `floorf`; e i profili sono misurati una volta sola, condivisi con `draw_between`. Ciò che
resta, +68 % e +26 % (1,49 e 1,76 milioni di istruzioni, circa mezzo millisecondo sul portatile di
riferimento contro il budget di 16 ms di un nuovo layout), è il passaggio stesso: ogni elemento
della fila letto una volta, con il suo riquadro. Celle, colonne, incisione completa e aggiornamenti
non cambiano (entro lo 0,1 %).

**Chi la usa.** La scena continua ora aggiunge un pianoforte (righi in chiave di violino e di basso,
le sue dinamiche sul rigo superiore) sotto violino e violoncello, disegna ogni rigo a
`row.staff_tops[s]`, e fa iniziare la seconda striscia `STRIP_GAP` (4 spazi) sotto l'inchiostro più
basso della prima, letto con `ink_extent` (E4); i `STAFF_TOPS` fissi non ci sono più, e la scena è
alta 700 pixel invece di 430.

**Test.** `tests/vertical.rs` (7 test): righi tranquilli alle loro due distanze minime, un rigo da
solo senza nulla di unito, inchiostro nelle stesse colonne che allontana i righi (e il margine
mantenuto tra i pezzi d'inchiostro più vicini), lo stesso inchiostro in battute diverse che lascia
la distanza minima (il profilo all'opera), le stanghette unite solo nel pianoforte con la linea
d'inizio e una graffa dell'altezza giusta, una dinamica del pianoforte centrata tra i righi, e una
che non ci sta che allarga la distanza e resta a `PADDING` dalle note di entrambi i righi. Ignorare
l'inchiostro in `gaps`, o non allungare le stanghette, fa fallire ciascuno un test.
`tests/staves.rs` ora esclude la linea d'inizio dai controlli che ogni stanghetta resti sul suo
rigo. `tests/smufl_font.rs` concede alla graffa 0,02 spazi tra il riquadro del contorno e quello dei
metadati (0,01 per ogni altro glifo): le sue curve finiscono in punti di controllo 0,012 spazi oltre
l'inchiostro, come misura anche fontTools.

**Un errore del motore trovato per strada.** Una nuova esecuzione dell'oracolo ha trovato un caso
in cui `walk` si fermava troppo presto: togliere una battuta toglie anche una legatura di valore che
vi entra, quindi la battuta prima viene incisa di nuovo; la propagazione partiva allora da lì,
vedeva invariato il contesto successivo e si fermava, prima di arrivare alla battuta dopo quella
tolta, che teneva le alterazioni portate fuori dalla battuta tolta. Ora `walk` non si ferma mai
prima della battuta da cui il piano dice di controllare (`walk_from`), e vi salta quando nessuna
battuta in sospeso viene prima. Il caso è in `oracle.proptest-regressions`, rieseguito a ogni
esecuzione.

#### Gruppi di strumenti disegnati (`vertical`, F2.20a2b2)

I gruppi dell'ADR-0058 (parentesi e sotto-parentesi su tracce consecutive, nel documento da
F2.20a2b1) ora si disegnano quando una fila viene disposta, secondo le scelte del proprietario G5
(opzione A) e H1–H4 prese dopo aver letto il manuale di Dorico e la documentazione di LilyPond
(ADR-0056 R55–R57).

**Come sono legati i righi.** `line::links` sostituisce `joined_staves`: un solo giro sulle tracce
del documento dà la posizione della traccia di ogni rigo (una mappa hash, invece di cercare fra gli
strumenti per ogni rigo della fila), e da lì `vertical::Links`:

```rust
pub(crate) struct Links {
    pub(crate) instrument: Vec<bool>, // staves k and k + 1 belong to one instrument
    pub(crate) barlines: Vec<bool>,   // the barlines of staff k run on down to staff k + 1
    pub(crate) groups: Vec<Span>,     // the groups as ranges of the row's staves
}
let bracket_left = -(BRACKET_GAP + ItemKind::Bracket.thickness());                  // -0.75
let sub_left = bracket_left - SUB_BRACKET_GAP - ItemKind::SubBracket.thickness();   // -1.16
```

Due righi appartengono allo stesso strumento esattamente quando appartengono alla stessa traccia
(una traccia suona uno strumento). Una parentesi con stanghette unite imposta `barlines` attraverso
tutti i suoi righi; con stanghette separate (un coro) si uniscono solo i righi di ciascuno
strumento; una sotto-parentesi segue la sua parentesi; i righi fuori da ogni gruppo tengono le
proprie stanghette. `gaps` e le dinamiche continuano a leggere solo `instrument`, quindi le
distanze non cambiano.

**Le colonne a sinistra dei righi (H1, H2, G5).** Nella prima battuta della fila, da destra verso
sinistra a partire dalla linea d'inizio:

- ogni **parentesi**: una linea spessa (`ItemKind::Bracket`, 0,5 di Bravura) 0,25 a sinistra della
  linea d'inizio (`BRACKET_GAP`), dalla linea superiore del primo rigo a quella inferiore
  dell'ultimo, con i glifi `bracketTop` e `bracketBottom` di Bravura (U+E003, U+E004, aggiunti a
  `smufl`) alle estremità: la loro linea di base sta sull'estremità della linea, e i ganci si
  piegano sopra l'inizio dei righi;
- ogni **sotto-parentesi** 0,25 più a sinistra (`SUB_BRACKET_GAP`): una linea sottile
  (`ItemKind::SubBracket`, 0,16) e due ganci squadrati (`ItemKind::SubBracketHook`) che corrono a
  destra fino alla linea d'inizio, attraversando la parentesi, come li disegna Dorico per
  impostazione predefinita; la linea va oltre i ganci di metà del suo spessore, così gli angoli sono
  netti;
- la **graffa** di uno strumento dentro una parentesi sta `BRACE_GAP` a sinistra della colonna più
  esterna usata dalla fila (quella delle sotto-parentesi se la fila ne ha, altrimenti quella delle
  parentesi): le parentesi restano attaccate ai righi, tutte alla stessa x nel sistema, e la graffa
  si sposta fuori (G5 = A). Uno strumento fuori da ogni parentesi tiene la graffa accanto alla
  linea d'inizio.

Come le stanghette unite, ogni linea è un elemento per rigo, nella lista di quel rigo, così nessun
elemento è mai alto quanto un sistema; i tre nuovi tipi di linea prendono lo spessore da Bravura e
`orchestra-ui` li disegna come ogni altra linea (lì nulla cambia). Si disegnano dopo le distanze,
quindi un gruppo non sposta mai un rigo. Il loro bersaglio è l'ID del gruppo, per la selezione
futura. Un cambio dei gruppi non tocca celle e colonne (lo dice la tabella dell'engraver): la fila
legge i gruppi quando viene disposta.

**Un errore corretto strada facendo.** La linea d'inizio della fila aveva un pezzo per ogni spazio
fra i righi, quindi si fermava alla linea superiore dell'ultimo rigo invece di attraversarlo
(visibile nello screenshot da F2.20a2a2). Ora anche l'ultimo rigo ha il suo pezzo, fino alla
propria linea inferiore.

**Quanto costa.** Benchmark `row` rispetto a `main`: +1,0 % sulla partitura di riferimento normale
(1,51 milioni di istruzioni) e +1,2 % su quella completa (1,77 milioni, con i suoi quattro gruppi),
il resto entro il solito rumore: i gruppi aggiungono pochi elementi per fila, e la mappa hash di
`links` costa circa quanto la ricerca fra gli strumenti che sostituisce.

**Chi lo usa.** La scena continua mette i suoi tre strumenti in una parentesi (stanghette unite) e
violino e violoncello in una sotto-parentesi: la graffa del pianoforte sta a sinistra di entrambe.
Legge gli ID delle tre tracce dal documento costruito (`tracks()`, in ordine di partitura) e
aggiunge i due gruppi con `add_group` del builder, così la scena passa per le stesse regole di un
file caricato.

**Test.** `tests/vertical.rs` guadagna sei test: stanghette, linea e ganci di una parentesi (un
pezzo per rigo, solo nella prima battuta, il gruppo come bersaglio); stanghette separate che uniscono
solo il pianoforte, la cui graffa si sposta a sinistra della parentesi; una sotto-parentesi a
sinistra della sua parentesi, i suoi ganci squadrati, la graffa a sinistra di essa; una graffa fuori
da ogni parentesi che resta accanto alla linea d'inizio; le stesse distanze con e senza gruppi; una
partitura di un solo rigo che mostra comunque la sua parentesi. Non spostare la graffa di uno
strumento raggruppato, o non far passare le stanghette attraverso una parentesi, fa fallire due di
essi ciascuno.

#### L'inchiostro delle colonne di una cella (`cell`, `vertical`, F2.20a3c)

Da F2.20a2a2 la riga misura quanto distano i suoi righi da un profilo del loro inchiostro
(`vertical::profile`, sopra). Fino a F2.20a3c quel profilo leggeva ogni elemento della riga, uno
per uno, con `Item::bounds`: profilato il 2026-12-10, era circa un quinto del costo di disporre una
riga, metà solo in `bounds`. Eppure quasi tutti quegli elementi vengono dalle celle, che S1 incide
una volta e la cache conserva, mentre la riga si dispone di nuovo dopo ogni modifica e per ogni
sistema che la ripartizione prova. Quindi ora la cella riassume il suo inchiostro una volta sola, e
la riga legge i riassunti (scelta A del proprietario in F2.20a3c; ADR-0056 R64).

**Che cosa tiene la cella.** Ogni colonna ritmica (`cell::Column`) ha un campo nuovo
`ink: ColumnInk`: un rettangolo sopra la prima linea e uno sotto l'ultima, ciascuno un `Overhang`
di tre `i16` in unità degli elementi (1/256 di spazio), relativi alla x della colonna:

```rust
pub struct Overhang {
    pub left: i16,   // the box's left edge, from the column's x
    pub right: i16,  // its right edge
    pub reach: i16,  // above: the highest point (negative); below: the lowest (beyond 1 024)
}
pub struct ColumnInk {
    pub above: Overhang,
    pub below: Overhang,
}
```

`ColumnInk::NONE` è una colonna senza niente fuori dal rigo (rettangoli vuoti che arrivano alle
linee del rigo stesso, quindi non cambiano nulla); `ColumnInk::from_boxes` prende i rettangoli degli
elementi di una colonna e segue la regola del profilo: un elemento fra le due linee esterne non
aggiunge nulla, uno che esce dal rigo da una parte allarga solo il rettangolo di quella parte.
`Draft::finish` chiama `sum_up_ink` quando gli elementi della cella sono definitivi.

Riassumere costa a S1 un giro sui suoi elementi con `Item::bounds`, e una cella costa poco (circa
2 600 istruzioni): la prima versione rendeva il benchmark `cells` più caro del 18 %. Tre modifiche,
con lo stesso risultato, l'hanno abbassato (opzione 3 del proprietario): gli estremi si tengono in
`f32` e si arrotondano verso l'esterno una volta per colonna invece che per elemento; gli
arrotondamenti (`units_floor`, `units_ceil`) convertono in intero e correggono di un passo invece
di chiamare `f32::floor` e `f32::ceil`, che sono chiamate alla libreria C; e i gambi con travatura
non hanno bisogno di una lista loro, perché sono gambi (ne serve una solo per i segni dalla parte
del loro gambo, vuota e non allocata per quasi tutte le celle). Un quarto tentativo, arrotondare
`item::to_units` senza `roundf`, non guadagnava nulla ed è stato lasciato fuori. Si è valutato
anche di riassumere l'inchiostro mentre S1 disegna gli elementi: lì S1 tiene solo un'estensione
verticale approssimata, quindi servirebbe comunque il rettangolo completo di ogni elemento, e si
toccherebbero tutte le funzioni di disegno per poco. Una colonna passa da 40 a 48 byte (7 dei 40 erano riempimento): il test
della memoria misura ora 1 215 byte per cella sulla partitura normale e 1 166 su quella pesante,
sotto il tetto di 1 250.

**Che cosa la cella lascia fuori.** Tre tipi di elementi non stanno nei rettangoli, perché li
tratta la riga:

- i segni dalla parte del gambo dei gambi con travatura, che la riga ridisegna quando conosce
  l'inclinazione della travatura (la lista viene da `beam::stem_mark_items`, spostata fuori da
  `line` e ora condivisa da riga e cella, così le due non possono mai divergere); i gambi con
  travatura sono gambi, sotto;
- **gambi e code** (`cell::stands_alone`, con il nuovo `Glyph::is_flag`). Una prima versione li
  metteva nei rettangoli, e sulla partitura di prova "plain" alcuni righi finivano fino a 3 spazi
  più lontani di prima: la punta di un gambo è larga un ottavo di spazio, ma dentro un rettangolo
  la sua profondità si stendeva su tutta la colonna (teste, tagli addizionali, alterazioni, circa
  2 spazi). Ora la riga conta ogni gambo e ogni coda per conto suo mentre li copia, riconoscendoli
  dal tipo: nella cella non si tiene nessun elenco, e il controllo non costa quasi nulla.

**Che cosa fa la riga.** `line::place_row` riempie un `vertical::CellInk` mentre copia le celle:
per ogni colonna copiata, `add_column` sposta i suoi due rettangoli nella x della riga; per ogni
gambo o coda, `add_item` aggiunge il suo rettangolo esatto; e per ogni battuta e rigo,
`set_copied` registra quale parte della lista del rigo contiene gli elementi copiati dalla cella
(tutto quello che la riga aggiunge dopo va in coda, mai in mezzo). `vertical::profile` legge poi,
per ogni rigo, i rettangoli, e uno per uno, come prima, solo gli elementi fuori dagli intervalli
copiati (prefissi, travature, gambi ridisegnati, gruppi irregolari, legature di valore, legature di
portamento con il loro picco, dinamiche, linee d'ottava, testi).

```rust
// In place_row, for every column of every cell:
let base = column_base(cell, column, (columns, &column_x), (start, spacing_width));
cell_ink.add_column(s, x + to_spaces(to_units(base)), &column.ink);
```

Il rettangolo si sposta della x della colonna **arrotondata a un'unità**: `Item::moved` arrotonda
a un'unità la x di ogni elemento, e siccome la x di un elemento è già un numero intero di unità,
ogni elemento della colonna si sposta esattamente di quella quantità. Una prima versione invece
allargava ogni rettangolo di un'unità, per sicurezza, e già questo bastava a scavalcare ogni tanto
il bordo di una colonna del profilo.

**Che cosa cambia sulla pagina.** Un rettangolo è un po' più prudente in orizzontale degli elementi
che riassume, mai meno: un taglio addizionale sporge di circa 0,4 spazi oltre la sua testa, e il
rettangolo porta la profondità della testa fin lì. Misurato sulle partiture di riferimento, divise
in righe di sei battute: sulla partitura "plain" 4 distanze su 153 sono cresciute, da 0,4 a 1,0
spazi; sulla "full" 1, di 0,2; le altre sono cambiate di meno di 0,02 spazi.

**Che cosa costa, che cosa fa risparmiare.** Benchmark contro `main` (istruzioni): `row` −12,7 %
sulla partitura di riferimento normale e −1,9 % su quella completa (dove pesano soprattutto legature
e dinamiche), `pages` −8,1 %; `cells` +11,4 % (normale), +11,2 % (pesante), +8,0 % (completa),
quindi l'incisione completa +6–7,5 % e gli aggiornamenti che incidono di nuovo molte celle (un cambio
di armatura o di metro) +6,5–7 %; l'aggiornamento di una nota +1,2 %; ripartizione, nuova
ripartizione e colonne invariate. Una cella paga circa 16 istruzioni per elemento, il prezzo di
guardare ogni elemento una volta in S1. La modifica di una nota ci guadagna (circa +1 600 istruzioni
sulla sua cella, circa −190 000 per ogni riga disposta di nuovo); l'apertura di una partitura paga
(sulla partitura normale +3 milioni di istruzioni nelle celle, −1,7 milioni nelle pagine). Il
proprietario ha accettato la regressione (`Bench-regression: accepted`).

Per far stare di nuovo `place_row` nelle cento righe di clippy, due suoi pezzi sono diventati
funzioni a sé: `column_base` (dove sta la colonna di una cella nella battuta, con la pausa di
battuta intera centrata) e `draw_beams` (le travature di una cella con i loro gambi e i segni dalla
parte del gambo).

**Test.** `tests/cell_ink.rs` (2 test): su ogni cella delle partiture di prova "plain" e "full", i
rettangoli di ogni colonna contengono l'inchiostro di ogni elemento che riassumono, dalla parte
giusta, e una colonna senza inchiostro fuori dal rigo non ha rettangoli (in ogni partitura più di
mille elementi escono dal rigo, quindi il controllo non è vuoto); e `ColumnInk::from_boxes` ignora
un elemento dentro il rigo e apre solo la parte da cui un elemento esce. Tutti i test di prima passano
senza modifiche, fra cui le distanze di `tests/vertical.rs` e i numeri golden.

#### Le travature (`beam`)

Passo F2.18c1. L'inclinazione di una travatura e la lunghezza di ogni gambo dipendono da dove i
gambi stanno alla fine, quindi le travature si disegnano nella posa di una fila di battute (`line`),
non nella cella: la cella fornisce i gruppi e i gambi predefiniti, `beam::draw` sostituisce quei
gambi con gambi che arrivano alla travatura. Le regole sono ADR-0056 R10–R13: la travatura segue la
direzione dalla prima all'ultima nota con metà dell'intervallo, al massimo uno spazio, e resta
orizzontale per un gruppo concavo; si sposta finché ogni gambo conserva la lunghezza minima di
LilyPond (3,26 / 3,5 / 3,6 spazi); le travature secondarie stanno a 0,75 spazi l'una dall'altra
(spessore e distanza di Bravura); un gambo solo a un livello riceve un moncone rivolto all'indietro,
tranne sul primo gambo del gruppo.

Una travatura è un tipo di `Item` in più, sempre di 16 byte: l'ultimo byte libero dell'elemento
tiene il dislivello in 1/16 di spazio, e i gambi si calcolano da quel dislivello **memorizzato**,
così arrivano esattamente alla travatura disegnata. Ogni gambo
finisce sulla **linea centrale** della travatura principale, dentro la travatura: farlo finire
esattamente sul bordo esterno lasciava un angolino del gambo visibile oltre una travatura inclinata,
una volta arrotondati entrambi ai pixel (il proprietario l'ha visto sulla vista continua). `ui::record_items` la disegna come un
parallelogramma pieno attorno alla sua linea centrale, un tracciato così i bordi inclinati sono
sfumati:

```rust
Shape::Beam { length, rise } => { /* four corners, half the thickness above and below */ }
```

`tests/beams.rs` verifica il dislivello e il suo limite, la regola del gruppo concavo, che ogni
gambo tocchi la travatura e conservi la lunghezza minima, la seconda travatura delle semicrome e il
moncone di un ritmo puntato; due cambi di regola introdotti apposta (senza la regola concava,
monconi rivolti dall'altra parte) fanno fallire ciascuno un test.

#### Il motore incrementale (`engraver`)

Passo F2.18b2a. Un `Engraver` tiene le cache dell'incisione di un documento (ADR-0056 EG1–EG3):
ogni cella legata a (`StaffId`, `BarId`), le colonne di ogni battuta legate a `BarId`, in mappe
hash indicizzate per ID, così inserire una battuta non sposta niente. `Engraver::new` incide tutto
una volta; dopo ogni comando, annullamento o ripetizione, `apply` prende il `ChangeSet`
dell'editor e ricalcola solo ciò che la modifica raggiunge:

```rust
let mut engraver = Engraver::new(editor.document(), Options::default());
let change = editor.execute(&command)?;
let update = engraver.apply(editor.document(), &change);
// update.cells, update.columns: the work done; update.changed_bars: what S4 must draw again;
// update.widths_from: where line breaking must start again (F2.20).
```

Una cella (voce, battuta) modificata ricalcola le celle di quella battuta su ogni rigo dello
strumento della voce, poi le sue colonne. Un cambio di chiave o di armatura procede in avanti dalla
sua battuta e si ferma appena il contesto della cella successiva non è cambiato (l'arresto
anticipato): una chiave alla battuta 10 con un'altra alla battuta 60 ricalcola esattamente 50 celle
di un rigo. Da F2.18b2b l'arresto anticipato vale solo **dopo la portata del cambio** (le battute
fino al cambio successivo dello stesso tipo; il perché è spiegato con l'oracolo, qui sotto), e un
cambio di metro confronta la disposizione dei movimenti tenuta per battuta invece di procedere. Le battute inserite o tolte vengono incise o scartate e i contesti si controllano dopo
di esse. Un cambio di chiave o di armatura rimosso o spostato è nominato nel `ChangeSet` solo per
ID, quindi il motore tiene un **indice di ciò che ha disegnato** (la battuta di ogni cambio di
chiave e di armatura) per trovare il posto di prima; senza, un cambio di armatura rimosso
costringerebbe a ripartire dalla prima battuta. Un cambio dei righi o delle opzioni incide di nuovo
tutto.

Il lavoro è diviso in piccoli passi su un `Plan` (per rigo: le battute da incidere di nuovo e la
prima battuta da controllare): `follow_bars`, `mark_cells`, `mark_marks`, `walk`,
`update_columns`. `update.contexts` conta i contesti confrontati dall'arresto anticipato: i test lo
usano per provare che una propagazione si ferma davvero (una nota: al massimo un confronto, per la
battuta dopo). `tests/engine.rs` esegue attraverso l'editor vero una nota, una propagazione di
chiave, un cambio di armatura e battute inserite e tolte, ciascuno seguito da annulla e ripeti, e
dopo ogni passo confronta le cache con un'incisione da zero, cella per cella; tre errori introdotti
apposta (cambi di chiave ignorati, niente arresto anticipato, indice non usato) fanno fallire
ciascuno un test. Lo screenshot della vista continua ora usa il motore ed è identico, bit per bit,
all'immagine costruita cella per cella.

**Compattazione (scelta E1).** Una `Column` occupa 40 byte (erano 64: la durata più breve si ricava
dagli intervalli, l'intervallo degli elementi è un `Range<u32>`), uno `Span` 24 byte (erano 32:
tiene l'indice della sua colonna invece di ripeterne la posizione). La memoria per cella è scesa da
circa 1 340–1 400 a **1 148–1 203 byte** (circa 34 MB per la partitura pesante), e il tetto del test
della memoria a 1 300 byte.

#### L'oracolo a proprietà (`tests/oracle.rs`)

Passo F2.18b2b (ADR-0056 EG13). Per **qualunque** sequenza di comandi, annullamenti e ripetizioni,
le cache del motore aggiornate dai `ChangeSet` dell'editor devono coincidere con un'incisione da
zero, cella per cella e battuta per battuta. Ogni passo sono tre numeri casuali `(op, a, b)`
trasformati in un comando costruito sul documento così com'è, oppure in un annulla o un ripeti:

| Operazioni | Cosa mettono alla prova |
|---|---|
| inserire, cancellare, altezza, valore, rigo, legatura di valore | le celle di una battuta, le note su un altro rigo, le alterazioni portate dalle legature |
| chiave aggiunta o tolta, la chiave iniziale di un rigo | il percorso di un rigo |
| armatura aggiunta (all'inizio o a metà battuta) o tolta, l'armatura propria di uno strumento, l'armatura iniziale | il percorso di tutti i righi, armature nascoste da un override |
| metro cambiato nelle due modalità (semplice, composto, additivo, una sezione raggruppata diversamente), una battuta raggruppata, battute irregolari (anacrusi allineate a un capo o all'altro, battute più lunghe, battute libere) | la disposizione dei movimenti |
| battute inserite e tolte | le cache che seguono gli ID |

I comandi rifiutati si saltano, e il test fallisce se meno della metà dei comandi è stata
accettata, così un generatore di rifiuti non può passare (ne viene accettato circa l'84%). Il
documento di partenza è piccolo (otto battute, un pianoforte e un clarinetto in Si♭, così
l'armatura scritta è diversa da quella reale) perché il confronto completo dopo ogni passo resti
economico; ogni caso sceglie anche fra altezze scritte e reali. `proptest` esegue 64 casi fino a 19
passi (`PROPTEST_CASES=5000` ne esegue di più a mano: circa 7 secondi in release), riduce un
fallimento e ne salva il seme in `tests/oracle.proptest-regressions`. Un seme ripete lo stesso caso
solo finché il generatore resta uguale, quindi ogni errore trovato è **anche** un test fisso in
fondo a `tests/engine.rs`.

Ha trovato tre errori veri, ognuno ridotto a pochi comandi e corretto con le scelte del
proprietario:

1. **Il metro cambiato da 3/4 a 6/8 in modalità "riscrivi".** La battuta conserva la sua lunghezza,
   quindi nessuna nota si sposta e nessuna cella viene segnalata; ogni contesto (chiave, armatura,
   lunghezza della battuta, alterazioni portate) era uguale, quindi il motore si fermava, ma le
   travature seguono i movimenti, che si erano spostati. La correzione: il motore tiene, **una
   volta per battuta** (il proprietario l'ha preferito a una copia in ogni cella: 72 byte a
   battuta invece di 56 in più per cella), la lunghezza della battuta e il suo `BeatCounting` (una
   nuova lettura della mappa dei metri di `core-time`); dopo una modifica del metro confronta ogni
   battuta da lì in poi e incide di nuovo, su ogni rigo, le battute che differiscono. Ogni
   battuta, senza arresto: il raggruppamento proprio di una battuta può nascondere il cambio di una
   sezione in quella battuta e non nella successiva.
2. **La chiave iniziale di un rigo** (`SetInitial(Clef)`) non era seguita affatto: mancava un caso
   in `mark_marks`.
3. **L'arresto anticipato si fermava troppo presto.** Presumeva che un contesto invariato
   significasse che più avanti non cambia niente. Non è così: uno strumento che mostra una sua
   armatura (un override) nasconde una nuova armatura iniziale finché non torna a seguire quella
   della partitura, e un cambio di armatura a metà battuta lascia invariato il contesto di quella
   battuta (letto al suo inizio) e cambia quello della successiva. La correzione (scelta del
   proprietario, una precisazione di ADR-0056 EG2): ogni cambio di chiave e di armatura ha una
   **portata**, le battute in cui può essere in vigore, fino al cambio successivo dello stesso tipo
   sullo stesso rigo, strumento o partitura (una battuta in più, per un cambio a metà battuta).
   Dentro la portata si confronta ogni contesto; dopo, l'arresto anticipato funziona come prima. Il
   lavoro in più è un confronto per ogni battuta nascosta:

```rust
} else if b + 1 < reach {
    // Inside a change's reach: an unchanged context here proves nothing about the
    // next bar (the change may be hidden here only), so compare that one too.
    b += 1;
} else if b >= last_pending {
    // Early cutoff: the context is unchanged, past every reach, and nothing later
    // is pending.
    break;
}
```

Spegnendo la portata falliscono i due test fissi dell'errore 3 e l'oracolo: la prova che lo
sorvegliano davvero.

Dal passo F2.19c1 l'oracolo aggiunge e toglie anche dinamiche e forcelle (op 25), e il controllo
posa tutte le battute in file di tre da entrambi i motori e confronta le file elemento per
elemento: anche ciò che disegna la fila (travature, legature, gruppi irregolari, dinamiche,
forcelle) è ora coperto. 2 000 casi in release: 12 571 comandi accettati su 14 413, nessuna
differenza.

#### Misure: memoria, numeri sulle tre piattaforme, benchmark

Passo F2.18c2. Tre controlli tengono onesta l'incisione mentre cresce:

- **Memoria per cella** (`tests/memory.rs`): le partiture di riferimento semplici vengono incise da
  zero e si misura il heap vivo che le loro cache occupano, con il contatore di
  `orchestra-test-support`. Misurato: circa **1,4 KB per cella** (1 397 byte sulla partitura
  normale, 1 340 sulla pesante, circa 40 MB per le sue 30 000 celle; il prototipo ne teneva 3,5).
  Gli elementi occupano 352 byte, le colonne 365, gli intervalli degli eventi 221, la cella stessa
  176. `cell::engrave` restituisce lo spazio che i suoi vettori avevano tenuto crescendo
  (`shrink_to_fit`), il che ha risparmiato circa 250 byte per cella. Il test fallisce sopra un
  tetto per cella.
- **Gli stessi numeri ovunque** (`tests/golden.rs`): un documento fisso di quattro battute
  (alterazioni, un accordo con una seconda, una pausa, un ritmo puntato, crome e semicrome
  travate, una legatura, un cambio di chiave) viene inciso attraverso celle, colonne e fila con le
  travature, e ogni elemento viene scritto come una riga di testo, confrontata byte per byte con
  `tests/golden/row.txt`. La CI lo esegue su Linux, Windows e macOS (ADR-0056 EG8). Dopo un cambio
  voluto di una regola il file si riscrive con
  `cargo test -p orchestra-notation-layout --test golden -- --ignored`, e il diff della pull request
  mostra ogni elemento che si è spostato:

```text
bar x 0.0 width 22.678001
  glyph gClef at 0.5 3.0 target 0
  glyph noteheadBlack at 10.7578125 1.5 target 11
  Stem length 3.3320313 at 10.816406 1.6679688 target 10
```

- **Conteggi di istruzioni** (`benches/layout.rs`, Gungraun): dieci battute di celle sulla
  partitura normale e sulla pesante, cento colonne, una fila di dieci battute con le travature,
  l'intera partitura incisa da zero e (F2.18b2b) l'`apply` del motore dopo un comando (`update`:
  una nota, una chiave, un cambio di armatura, un cambio di metro; vedi sotto); `cargo xtask
  bench` li confronta con `main` (ADR-0017). Il
  modulo comune `tests/common/engrave.rs` (incide ogni cella e colonna di un documento) è incluso
  dai test e dal benchmark con `#[path]`. Ogni caso **restituisce i suoi dati in ingresso** insieme
  al risultato, così la loro distruzione avviene fuori dalla regione misurata: un primo giro
  distruggeva lì dentro il documento e le celle dell'intera partitura, ed era il 70% del conteggio
  della partitura pesante (trovato nel suo profilo di Callgrind). Misurato il 2026-12-03 (circa
  un'istruzione per nanosecondo, la regola di F1.16c): una cella 27 000 istruzioni sulla partitura
  normale e 31 000 sulla pesante (≈ 0,03 ms), una colonna 150 000 (≈ 0,15 ms, dominano i confronti
  fra durate esatte), una fila di dieci battute con le travature 0,79 milioni (≈ 0,8 ms), tutta la
  partitura normale 41 milioni (≈ 41 ms contro il budget di apertura di 1 s), tutta la pesante
  1,3 miliardi (≈ 1,3 s, il caso di stress). Reincidere dopo una nota (una cella, una colonna, le
  battute in vista) resta intorno al millisecondo, molto sotto i 16 ms.
  L'`update` del motore, misurato il 2026-12-04: una nota 0,13 milioni di istruzioni sulla
  partitura normale e 0,71 milioni sulla pesante (≈ 0,1–0,7 ms; sulla pesante la colonna della
  battuta tiene 30 righi, e `apply` ricostruisce una mappa delle posizioni delle battute, O(battute));
  una chiave dalla battuta 40 di un rigo 11,4 milioni (60 celle e 60 colonne, ≈ 11 ms); un cambio
  di armatura dieci battute prima della fine 5,9 milioni sulla normale, 12,1 milioni sulla pesante
  (300 celle e 10 colonne di 30 righi); 8/8 dalla battuta 40 fino al cambio di metro successivo
  7,9 milioni (200 celle, 20 colonne). Nelle modifiche più grandi dominano le colonne (≈ 150 000
  istruzioni ciascuna): l'ottimizzazione annotata per F2.23.

#### Sistemi e pagine (`breaking`, `page`, F2.20a3a)

Il passo F2.20a3a porta la **vista a pagine** di ADR-0056 EG10: le battute ripartite in sistemi
(S3), ogni sistema disposto alla sua forza così da essere largo esattamente quanto la riga, i
sistemi impilati sulle pagine. Le decisioni P1–P9 le ha approvate il proprietario il 2026-12-09;
le regole sono ADR-0056 R58–R63.

**Le misure di una battuta.** Un sistema con le battute `i..=j` è largo quanto la somma della
larghezza della spaziatura di ogni battuta alla forza del sistema (`BarColumns::width`, lineare a
tratti) più parti che non dipendono dalla forza. `line::bar_metrics` le misura una volta per
battuta, disegnando in liste di appoggio con le stesse funzioni che usa la riga, così ripartizione e
sistemi disposti coincidono per costruzione:

```rust
pub struct BarMetrics {
    pub line_start: f32, // spacing start when the bar starts a system (full prefix)
    pub inside: f32,     // spacing start inside a system (its own changes, or the lead)
    pub barline: f32,    // width after the spacing inside a system
    pub at_break: f32,   // width after the spacing before a line break (courtesy signs)
}
```

All'inizio la misura era il 97 % della ripartizione della partitura pesante: due scorciatoie (una
battuta senza cambi al suo inizio non ha prefisso dentro un sistema e non annuncia nulla prima di
un a capo; una stanghetta è larga uguale su ogni rigo) hanno portato l'apertura della pesante da 177
a 73 milioni di istruzioni.

**La forza, risolta in modo esatto.** La larghezza di un sistema è convessa e lineare a tratti
nella forza. `breaking::solve` parte dalla soglia più alta delle sue battute, dove ogni molla si
allunga e la larghezza è una retta, e se la radice sta più in basso segue il metodo di Newton
**da destra con la derivata sinistra** (`BarColumns::stretch_below`): la tangente di una funzione
convessa le sta sotto, quindi ogni passo cade sulla radice o alla sua destra, e o raggiunge il
tratto della radice o supera una soglia. Due o tre passi, solo `+ − × ÷` (EG8); la bisezione del
prototipo non c'è più. `solve` e `line::close_at_break` sono private: la documentazione pubblica
le nomina come codice semplice, mai come collegamenti, così `cargo doc` non dà avvisi per loro.

**Le interruzioni migliori (P1, P2, P3).** Ogni sistema costa il quadrato della distanza della sua
forza da 1 (la compressione pesa il doppio) più una penalità di 0,1 per sistema; una sequenza che
non entra alle larghezze minime non è ammessa, salvo se è una battuta sola. L'ultimo sistema si
allarga solo se è pieno più della metà (il predefinito di Dorico). Le interruzioni rendono minimo
il totale, come l'interruttore ottimo di LilyPond: una programmazione dinamica **dalla fine**, ogni
voce il costo minimo da una battuta alla fine e il numero di battute del suo primo sistema:

```rust
let breaker = Breaker::new(&doc, &engraver, BreakSetting { line_width, gaps });
for system in breaker.systems() {
    // system.first, system.bars, system.force, system.ends_at_break
}
```

**Dopo una modifica (EG5).** Una voce dipende solo dalle battute dopo di lei. Quando cambiano le
battute `e₀..=e₁`, ogni voce dopo `e₁` resta giusta e i sistemi prima di quello che contiene `e₀`
restano; quindi `Breaker::apply` risolve di nuovo solo da `e₁` giù fino alla prima battuta di quel
sistema, poi segue le voci tenute, che ritrovano da sole le vecchie interruzioni. Le voci prima di
quella battuta possono essere vecchie: l'interruttore tiene `valid_from` e le calcola solo quando
una modifica successiva ne ha bisogno, oppure in `Breaker::reoptimise`, la riottimizzazione completa
esplicita. Le voci tengono un **numero** di battute, non un indice, così battute inserite prima di
una voce la spostano senza ricalcolarla. Che cosa si misura di nuovo: le battute cambiate e quella
prima di ciascuna (la sua stanghetta e i segni di cortesia leggono la battuta dopo), la sequenza
inserita, ogni battuta da `meter_from`, tutto dopo un cambio della forma, e attorno ai cambi di
chiave e d'armatura toccati, dove stavano e dove stanno. L'`Update` del motore dà le posizioni
(`changed_at`) e le battute le cui colonne sono cambiate davvero (`widths_changed`): un'altezza
cambiata nello stesso ritmo non sposta nessuna interruzione.

**Segni di cortesia e inizio dei sistemi (P4).** `line::place_row` riceve un `RowSetting` il cui
`ends_system` fa della riga un sistema che finisce con un a capo: la stanghetta che mostra un a
capo (un ritornello d'inizio passa al sistema dopo), una chiave di cambio piccola prima di essa,
l'armatura (con i suoi bequadri) e il metro dopo (Gould). Il metro non si ripete più all'inizio di
ogni sistema, solo alla prima battuta e ai cambi; `place` è `place_row` senza a capo, come prima.

**Pagine (P5, P6).** `page::PageGeometry` tiene la pagina in millimetri (predefinita A4, margini di
15 mm, righi di 7 mm) e converte in spazi. `PageView` tiene l'interruttore, ogni sistema disposto e
le pagine: i sistemi riempiono ogni pagina dal margine superiore, a 4 spazi d'inchiostro l'uno
dall'altro; una pagina abbastanza piena (60 %) che non è l'ultima distribuisce lo spazio avanzato
fra i suoi sistemi; un sistema più alto della pagina sta da solo, segnato `overflow`. Dopo una
modifica un sistema disposto si riusa quando le battute, la forza e la fine sono le stesse e la
modifica non lo ha toccato (le sue battute o le vicine, ogni sistema da un cambio di metro in poi;
da F2.20a4 i sistemi che un oggetto di S4 come una legatura copre, letti dall'indice degli oggetti
disegnati qui sotto).

**Test e misure.** `tests/systems.rs` controlla larghezze esatte, ottimalità contro una
programmazione in avanti indipendente, aggiornamenti locali contro una ripartizione fresca, segni
di cortesia e pagine. L'oracolo (`tests/oracle.rs`) tiene una vista a pagine su una pagina stretta e
confronta, dopo ogni passo, misure, voci tenute, sistemi e ogni sistema disposto con quelli freschi:
su 6 000 casi ha trovato tre buchi della prima versione (un'armatura uguale a quella in vigore non
cambia nessuna cella ma la stanghetta prima di lei; un cambio d'armatura cambia i bequadri di ogni
cambio successivo; un cambio di metro tocca i sistemi disposti) e un errore del motore già su
`main` (battute inserite accanto a un gruppo irregolare oltre la stanghetta: il gruppo della vicina
ora si incide di nuovo). Benchmark: ripartizione della partitura normale 2,8 milioni di istruzioni,
della pesante 73 milioni; **una nota ripartita di nuovo 0,05 milioni sulla normale e 0,15 milioni
sulla pesante** (≈ 0,15 ms, l'obiettivo di EG5 è 1 ms); la vista a pagine della normale aperta, ogni
sistema disposto, 23 milioni. Lo screenshot `engraving-pages` mostra il documento dimostrativo
sulla sua prima pagina.

**Interruzioni forzate (F2.20a3b, ADR-0059 BR7).** Un'interruzione forzata del documento prima
della battuta `f` è un punto fisso: nessun sistema contiene sia `f − 1` sia `f`. La programmazione è
la stessa; i tratti provati da una battuta si fermano prima della prima interruzione forzata dopo
di lei (`segment_end`, una ricerca binaria nelle posizioni ordinate che la ripartizione legge dal
documento a ogni aggiornamento). Il sistema prima di un'interruzione forzata è giustificato come
ogni altro; `System::starts_page` segna un sistema dopo un'interruzione di pagina, e la vista a
pagine comincia con lui una pagina nuova. Dopo una modifica, un'interruzione messa, cambiata o
tolta prima di `f` conta come un cambio di larghezza di `f − 1` e `f`, quindi l'aggiornamento parte
dal sistema che contiene `f − 1` e i sistemi prima restano (EG5); un'interruzione non cambia nulla
del disegno dentro un sistema, quindi non rende "toccati" tutti i sistemi disposti.
`tests/systems.rs` controlla che un sistema cominci a ogni interruzione forzata, che le
interruzioni fra di loro restino ottime (la programmazione in avanti salta i tratti che attraversano
un'interruzione forzata; il test di ottimalità sulla partitura "full", che ora ha interruzioni
forzate, fa lo stesso), che i sistemi prima delle interruzioni siano larghi quanto la riga, che le
interruzioni di pagina aprano pagine, e che interruzioni messe, spostate e tolte seguano una
ripartizione fresca; anche l'oracolo estrae comandi di interruzione (`op` 27). Mettere
un'interruzione prima della battuta 500 della partitura pesante costa 32 000 istruzioni
(`rebreaking/break_heavy`, ≈ 0,03 ms). Il documento dimostrativo ha un'interruzione forzata prima
della battuta 9, così `engraving-pages` mostra un sistema che finisce con l'armatura di cortesia di
re maggiore e la chiave di tenore di cortesia del violoncello.

#### L'indice degli oggetti disegnati (`drawn`, F2.20a4)

Passo F2.20a4 (ADR-0056 EG3 e R65). Legature di portamento, dinamiche, forcelle, linee d'ottava e
indicazioni di tempo stanno nel documento, fuori da ogni cella: le disegna S4 quando dispone una
riga. Quando uno di questi oggetti si aggiunge, si cambia o si toglie, la vista a pagine deve
disporre di nuovo i sistemi che lo mostrano, dove era e dove è ora. Ma il `ChangeSet` nomina un
oggetto tolto solo con il suo ID, e il documento non sa più dove fosse. Fino a F2.20a4 la vista a
pagine andava sul sicuro e disponeva di nuovo **tutti** i sistemi: una dinamica costava tutti i 29
sistemi della partitura normale (circa 7 ms) e tutti i 343 di quella pesante (circa un quarto di
secondo).

L'`Engraver` ora possiede un `DrawnIndex` (`src/drawn.rs`), costruito insieme alle cache e tenuto
al passo da `Engraver::apply` (la tabella in testa a `engraver.rs` lo elenca accanto alle altre
voci del `ChangeSet`):

```rust
pub struct DrawnIndex {
    slurs: IdMap<SlurId, SlurPlace>,            // instrument + bars of the two events
    slurs_at: IdMap<BarId, Vec<SlurId>>,        // per bar: the slurs starting or ending there
    dynamics: IdMap<DynamicId, BarId>,
    hairpins: IdMap<HairpinId, (BarId, BarId)>,
    ottavas: IdMap<OttavaId, (BarId, BarId)>,
    tempo_marks: IdMap<TempoMarkId, BarId>,
}
```

Come segue una modifica (`DrawnIndex::apply`):

- una legatura nominata dal `ChangeSet` si cerca nel modello per ID (`Document::slur`) e si
  aggiorna da sola: il posto vecchio viene dall'indice, quello nuovo dal documento;
- un evento inserito o sostituito può essersi **spostato in un'altra battuta tenendo il suo ID**
  (`EventChange::Move`): le legature su di esso cambiano battuta senza essere nominate, quindi si
  controllano anche loro (`Document::slurs_at`, una ricerca in tabella hash per evento);
- dinamiche, forcelle, linee d'ottava e indicazioni di tempo non hanno una ricerca per ID nel
  modello (le loro liste sono ordinate per posizione): un tipo con una modifica si rilegge per
  intero, poche istruzioni per oggetto; un tipo senza modifiche non costa nulla, quindi una nota
  qualunque non paga niente (una piccola struttura `Kinds` annota, mentre il `ChangeSet` si legge
  una volta sola, quali dei quattro tipi sono cambiati).

`apply` restituisce gli intervalli (prima battuta, ultima battuta) di ogni oggetto cambiato, prima
e dopo. L'engraver li trasforma in posizioni nel nuovo ordine delle battute, `Update::drawn_spans`;
una battuta tolta dalla stessa modifica sta alla prima posizione spostata. Nella vista a pagine,
`Touched` dispone di nuovo ogni sistema che si sovrappone a un intervallo, **l'intervallo intero**:
anche una legatura che attraversa un sistema intero ne fa parte. La forma, i gruppi di strumenti e
la chiave iniziale di un rigo toccano ancora tutto (modifiche rare che cambiano l'aspetto
dell'intera partitura).

Lo stesso indice risponde alla domanda di una riga sulle legature (D10 di F2.19c1). `RowSetting`
ha un nuovo campo `drawn: Option<&DrawnIndex>`: la vista a pagine passa `Some(engraver.drawn())`, e
`slur::draw_row` legge solo le legature elencate sotto le battute della riga
(`DrawnIndex::slurs_in`), ciascuna trovata nella lista del suo strumento con una ricerca binaria.
Con `None` (una riga disposta da sola, come fa `line::place`) legge ogni legatura come prima. I due
modi disegnano le stesse legature nello stesso ordine.

**Test.** L'oracolo ha due nuovi tipi di passo: legature (aggiunte da un evento a uno dei sei
successivi della sua voce, tolte, oppure l'evento sotto una di esse spostato in un'altra battuta:
op 28) e indicazioni di tempo (aggiunte o tolte: op 29). Dopo ogni passo controlla che l'indice
tenuto sia uguale a uno costruito da zero, e confronta ogni sistema disposto con una disposizione
nuova che legge **ogni** legatura (`drawn: None`). Tre errori iniettati lo fanno fallire subito:
intervalli ignorati da `Touched`, eventi spostati non seguiti, legature dell'indice tolte dalla
riga. `tests/systems.rs` controlla che aggiungere una dinamica alla battuta 30 della partitura
normale, e poi annullarla, disponga di nuovo esattamente un sistema ogni volta.

**Misure.** Il nuovo benchmark `layout/repaging` aggiunge una dinamica e aggiorna la vista a pagine:
**0,68 milioni di istruzioni sulla partitura normale** (battuta 50) e **2,0 milioni su quella
pesante** (battuta 500), un solo sistema disposto di nuovo ogni volta; prima la stessa modifica
disponeva di nuovo 29 e 343 sistemi (circa 6,9 ms e 253 ms sulla macchina di sviluppo). Nient'altro
si è mosso più dello 0,7 % (`row` +0,7 % e +0,4 %, `pages` +0,5 %: l'`Option` passata in giù e,
nella vista a pagine, le legature cercate per riga).

#### La spaziatura del documento nell'incisione (`column`, `engraver`, F2.20b2)

Il passo F2.20b2 fa leggere all'incisore la spaziatura che F2.20b1 ha messo nel documento
(ADR-0060 e la sua precisazione di SP8, scelte Z1–Z4 del proprietario). I tre valori globali e i
fattori delle battute arrivano alle colonne per due strade diverse, perché fanno cose diverse alle
molle.

**La densità e il fattore di una battuta sono una forza.** Tutti e due moltiplicano la lunghezza
per unità di forza (`inv`) di ogni molla per lo stesso numero `k`, il loro prodotto
(`column::scale_of`: 100 × 100 centesimi danno esattamente 1,0, gli estremi 0,25 e 4,0).
Moltiplicare per `k` ogni `inv` di una battuta non cambia nessuna delle sue lunghezze minime:
un'asta su una sola molla non legge `inv`, e un'asta su una catena si risolve con la forza
`asta / Σ k·inv`, che dà a ogni molla `k·inv · asta / Σ k·inv`, la stessa di prima. Quindi la
battuta scalata sotto la forza F è *esattamente* la battuta non scalata sotto la forza k·F.
`BarColumns` tiene le molle come sono state costruite e un numero in più, la sua `scale`, che ogni
lettura applica alla forza:

```rust
pub fn width(&self, force: f32) -> f32 {
    // The scaled bar under `force` is the unscaled bar under `force · scale`.
    let force = force * self.scale;
    let m = self.thresholds.partition_point(|t| *t <= force);
    // ... lead + force · (inv of the stretched springs) + (min of the others), as before
}
```

`stretch_below` e `stretch_total` moltiplicano la pendenza per la scala, `last_threshold` la
divide, `column_x` scala la forza. `set_scale` non cambia nient'altro e rifiuta una scala che non
sia positiva e finita (le letture ci dividono). L'alternativa (opzione A) era moltiplicare le
molle quando si costruiscono le colonne: le stesse larghezze, ma un passaggio di 300 battute
avrebbe ricostruito 300 colonne dalle celle, e un fattore messo e tolto avrebbe lasciato errori
di arrotondamento. Con la scala un fattore costa O(1) per battuta e non tocca nessuna cella.

**Il contrasto e il margine cambiano la forma.** Il contrasto è la `a` di Gourlay dentro
`space(d)`, il margine sta in ogni asta: nessuno dei due è una forza. Viaggiano in una piccola
`SpacingRule { contrast, padding }`, costruita dalla `Spacing` del documento con
`SpacingRule::of`, e `BarColumns::build` la riceve:

```rust
let rule = SpacingRule::of(doc.spacing());          // 70 → 0.7, 45 → 0.45
let mut columns = BarColumns::build(&cells, bar_length, rule);
let _ = columns.set_scale(scale_of(doc.spacing().density(), factor_of_the_bar));
```

Le costanti `SPACING_A` e `PADDING` non ci sono più: i valori predefiniti stanno in un posto solo,
`Spacing::DEFAULT`. Ogni valore è un numero intero di centesimi diviso per 100, una divisione
arrotondata correttamente fra due numeri esatti, quindi il predefinito dà esattamente i bit dei
vecchi 0,7 e 0,45 su ogni piattaforma, e i numeri di riferimento di F2.18c2 non si sono mossi.

**Cosa ricalcola il motore.** `Engraver` ora tiene la spaziatura che ha visto l'ultima volta e la
sua regola. Dopo ogni modifica `follow_spacing` confronta con questa la spaziatura del documento
(un confronto, nessuna ricerca nel `ChangeSet`) e legge le voci `ObjectRef::BarSpacing(bar)` della
modifica:

| Modifica | Lavoro |
|---|---|
| il fattore di una battuta (una battuta o un passaggio, con annulla e ripeti) | quelle battute riscalate, se ci sono ancora |
| la densità | ogni battuta riscalata |
| il contrasto o il margine | le colonne di ogni battuta ricostruite dalle celle in cache, nessuna cella incisa |

`update_columns` fonde, in ordine, le battute da ricostruire (dalle celle, o tutte dopo una regola
nuova) con quelle da riscalare. Una battuta riscalata la cui scala è cambiata davvero conta nel
nuovo `Update::rescaled` e va in `changed_bars`, `changed_at` e `widths_changed` come una battuta
con le celle cambiate. La ripartizione riparte allora dalla prima di esse, e la vista a pagine
ridispone solo i loro sistemi e quelli che la ripartizione ha spostato: `ObjectRef::Spacing` e
`ObjectRef::BarSpacing` sono usciti dall'elenco delle modifiche che ridisponevano tutti i sistemi.
La forza 1 resta la spaziatura naturale **alla densità scelta** (Z4): il costo della ripartizione
e la spaziatura naturale dell'ultimo sistema leggono le larghezze scalate, quindi una densità più
larga richiede semplicemente più sistemi.

**Test.** `tests/spacing.rs` (6 casi): i predefiniti danno esattamente i vecchi bit; su 24
battute della partitura normale ogni scala da 0,25 a 4 dà la larghezza, le posizioni delle colonne
e le pendenze della battuta non scalata alla forza scalata, e la stessa larghezza minima (una
battuta più stretta non fa mai toccare le note); un fattore su quattro battute riscala esattamente
quelle quattro, non incide celle e non costruisce colonne, e annulla e ripeti fanno lo stesso; la
densità riscala ogni battuta, il contrasto e il margine ricostruiscono le colonne di ogni battuta,
e dopo ogni passo le cache sono uguali a un'incisione da zero; densità da 60 a 200 chiedono un
numero crescente di sistemi; un fattore su due battute della vista a pagine ridispone meno di metà
dei sistemi, ognuno uguale a una disposizione da zero, ogni sistema giustificato largo quanto la
riga. L'oracolo (`tests/oracle.rs`) estrae anche la spaziatura (op 30): la spaziatura globale fra
tre valori per ciascuno, e un fattore o nessuno su un passaggio da una a quattro battute; 15 000
casi passati a mano.

**Misure.** I nuovi casi di `layout/update`, `layout/rebreaking` e `layout/repaging` (istruzioni,
circa una per nanosecondo sul portatile di riferimento):

| Modifica | Motore (`update`) | Ripartizione (`rebreaking`) | Vista a pagine (`repaging`) |
|---|---|---|---|
| fattore 0,60 su 16 battute, partitura normale (battuta 40) | 0,020 milioni | | 3,8 milioni |
| fattore 0,60 su 16 battute, partitura pesante (battuta 500) | 0,080 milioni | 1,2 milioni | 11,7 milioni |
| densità 1,50, partitura pesante | 0,25 milioni | 73 milioni (tutta la partitura ripartita di nuovo) | |
| contrasto 0,90, partitura normale | 15,9 milioni | | |
| contrasto 0,90, partitura pesante | 543 milioni | | |

Il fattore di un passaggio al motore non costa quasi nulla (16 battute riscalate); il tempo va
alla ripartizione, che riparte dal sistema del passaggio, e ai sistemi disposti di nuovo. Una
densità nuova riscala ogni battuta con un quarto di milione di istruzioni, poi ripartisce tutta la
partitura, quanto aprirla (`breaking heavy`, 72 milioni). Il contrasto e il margine ricostruiscono
ogni colonna della partitura: circa mezzo secondo su quella pesante, il prezzo di una modifica
globale e rara (annotato per F2.23). Nessun benchmark esistente si è mosso più dell'1 %
(`breaking normal` +0,5 %: una moltiplicazione in più in ogni larghezza).

#### I sistemi pigri (`page`, `line`, `vertical`, F2.21b)

Il passo F2.21b mette in pratica EG6 di ADR-0056 (regole R66–R69, scelte L1–L7 del proprietario del
2026-12-13): la vista a pagine può **mettere in pagina un sistema solo quando glielo si chiede**.
Finora `PageView` disponeva tutti i sistemi all'apertura e ogni sistema toccato dopo una modifica,
così aprire nella finestra la partitura pesante di riferimento costava quasi due miliardi di
istruzioni, circa un terzo per disporre 343 sistemi che nessuno stava guardando.

**Due costruttori.** `PageView::new` è la vista "impaziente" di F2.20a3a, tenuta per i test, i
benchmark e il campionario. `PageView::new_lazy` divide la partitura in sistemi e impila le pagine
senza disporre nulla: ogni `PlacedSystem` **aspetta**, con `row: None` e un `ink` **stimato**. Una
vista pigra dispone su richiesta:

```rust
let mut view = PageView::new_lazy(&doc, &engraver, &mut words, geometry, gaps);
let placed = view.place(&doc, &engraver, &mut words, 3..7);       // these, if they wait
let more = view.place_pending(&doc, &engraver, &mut words, 5, 300); // near 5, up to 300 cells
assert!(view.systems()[5].is_placed());
```

`place_pending` si allarga a partire dal sistema indicato (5, 6, 4, 7, 3…) e si ferma quando i
sistemi disposti mostrano il numero di celle del budget (battute per righi), almeno un sistema.
Entrambe le chiamate impilano di nuovo le pagine una volta sola, alla fine. Dopo una modifica,
`apply` lascia in attesa ogni sistema toccato (`PageUpdate::waiting`) invece di disporlo; un sistema
toccato con le stesse battute **tiene l'altezza che aveva**, così una modifica fuori vista non
sposta nulla finché il sistema non viene disposto di nuovo (R68).

**La stima (R67).** `line::estimate_row` raccoglie ciò che il profilo verticale della riga vera
legge dalle celle e nient'altro: il rettangolo d'inchiostro sopra e sotto ogni colonna ritmica (il
`ColumnInk` di F2.20a3c) alla sua x con la forza del sistema, e i gambi e le code uno per uno. Le
battute sono messe una dopo l'altra alla loro larghezza di spaziatura: i prefissi restano fuori, ma
tutti i righi di una battuta si spostano insieme, quindi due righi restano affacciati colonna per
colonna. `vertical::estimate` poi distanzia i righi con la stessa regola della riga vera e
restituisce l'estensione:

```rust
let facing = |low: f32, high: f32| (low - STAFF_HEIGHT) - high + INK_MARGIN;
// `need`: the greatest of facing(lowest_previous, 0.0) and, for each box above this staff,
// facing(the lowest ink of the previous staff over the box's columns, the box's reach).
top += STAFF_HEIGHT + need.max(least);
```

La riga vera confronta i due righi colonna per colonna. La stima arriva allo stesso numero dai
rettangoli (da F2.22e3a): la distanza maggiore serve o dove il rigo precedente scende di più, o sotto
uno dei rettangoli di questo rigo, quindi basta un profilo per rigo invece di due e di un confronto
di tutte le colonne. Un test a proprietà in `vertical.rs` la controlla con il confronto per colonne,
fino all'ultimo bit.

Ciò che la riga disegna da sé (travature, legature di portamento e di valore, dinamiche, forcelle,
linee d'ottava, parole, parentesi dei gruppi irregolari) non c'è, quindi la stima è un po' corta in
quasi ogni sistema. Misurato sulle partiture di riferimento: 2–3 % in media sulle semplici, 4–7 %
sulle complete, 15 % al massimo.

**Test e misure.** `tests/lazy.rs`: una vista pigra non dispone nulla e le sue stime restano entro
il 20 % di ogni altezza vera (10 % in media); disposta per intero è uguale alla vista impaziente,
sistemi e pagine; `place` dispone solo i sistemi in attesa che riceve; `place_pending` si allarga e
rispetta il budget; una modifica fuori vista lascia il suo sistema in attesa con l'altezza di prima,
e una volta disposto è uguale a quello della vista impaziente. L'oracolo (`tests/oracle.rs`) ora
segue anche una vista pigra con le stesse modifiche casuali, dispone un sistema dopo ogni passo e
controlla che una copia disposta per intero sia uguale alla vista impaziente (1 500 casi passati a
mano). Il nuovo benchmark `layout/lazy_pages` apre la vista pigra: 7,7 milioni di istruzioni sulla
partitura normale, **215 milioni sulla pesante**, contro i 566 milioni di `pages`, che dispone ogni
sistema (le stime costano circa 144 milioni dei 215, la divisione in sistemi 73). Riservare subito
i vettori dei rettangoli e leggere gli estremi di ogni rigo dai suoi rettangoli ha portato la stima
da 175 a 144 milioni.

#### I nomi degli strumenti (`names`, `page`, `breaking`, F2.22e3a)

`src/names.rs` (passo F2.22e3a, ADR-0068, scelte AC1–AC7 del proprietario del 2026-12-29) stampa i nomi
degli strumenti a sinistra dei sistemi: il **nome intero** prima del primo, l'**abbreviazione** prima
degli altri. Sono tutti e due testi del documento (`Instrument::name()`, `Instrument::abbreviation()`);
nulla è ricavato dal tipo dello strumento, perché cambierebbe con la lingua dell'interfaccia.

```rust
let names = Names::new(doc, engraver.staves(), words, geometry.line_width());
names.first().indent();                       // how far the first system moves right
names.of_system(system.first).draw(&mut row); // adds the letters, moves the bars
```

**Le regole.** Uno strumento solo non mostra il nome. Un gruppo di nomi (gli interi, gli abbreviati) fa
rientrare i suoi sistemi quanto il suo nome più largo più lo stacco (`NAME_GAP`), le parentesi e le
graffe; un gruppo senza testo non fa rientrare niente, e le parentesi sporgono nel margine come prima. Un
nome più largo di un quarto della riga (`NAME_LIMIT`) continua su altre righe, a capo tra le parole; una
parola sola più larga di così si taglia fra due lettere, quindi un testo incollato non può mai spingere
la musica fuori dalla pagina. I nomi sono allineati a destra e centrati sull'altezza dei righi dello strumento.

**Le lettere.** Sono elementi della prima battuta della riga, di un tipo loro (`ItemKind::NameGlyph`):
come le parole della partitura, ma nel carattere tondo, `FaceId::SourceSerifRegular`, che ora il
programma contiene. Quel carattere non ha ♭, ♮ e ♯, e «Clarinetto in Si♭» è un nome normalissimo: quei tre
caratteri si disegnano con le alterazioni piccole di Bravura, appoggiate sulla riga come le lettere.

**Perché si spostano le battute, e nient'altro.** `RowNames::draw` aggiunge il rientro alla `x` di ogni
battuta della riga posata. Tutto ciò che legge una riga (disegno, clic, selezione, cursore) passa già da
quella `x`, quindi non è stato necessario cambiarlo.

**Due larghezze per gli a capo.** `BreakSetting` ha `line_width` e `first_width`. Solo il sistema che
comincia alla battuta 0 è il primo, quindi solo l'ottimo conservato per la battuta 0 dipende da
`first_width`: cambiare un nome intero risolve di nuovo quella sola voce, cambiare l'abbreviazione più
larga le risolve tutte. Una trappola: quando si inseriscono o tolgono battute proprio all'inizio, la voce
della vecchia o della nuova battuta 0 era stata risolta con l'altra larghezza, quindi `follow_bars` la segna come vecchia.

**Dopo una modifica.** `ChangeSet::names_changed()` dice che un nome è cambiato; la vista a pagine rifà
i nomi per questo, per una traccia che arriva o se ne va e per un gruppo (le cui parentesi spingono i
nomi). Poi confronta i gruppi di nomi nuovi con i vecchi: un altro nome intero fa posare di nuovo il primo
sistema, un'altra abbreviazione tutti i sistemi, e solo un'altra larghezza rifà gli a capo. Una graffa
è tanto più larga quanto più è alta, e la sua altezza si sa solo a riga posata: le si tiene 1 spazio, e una
più larga sposta a sinistra della differenza i nomi del suo sistema.

**Quanto costa alle altre modifiche.** All'inizio i nomi rendevano più caro ogni fotogramma e molte
modifiche, per due motivi. `score::record_text` leggeva ogni elemento due volte, una per carattere: ora
un solo passaggio, che guarda soltanto il tipo di ogni elemento, trova quali caratteri ci sono in una
lista, e un carattere senza lettere non costa altro. E un primo sistema più stretto sposta più spesso gli
altri a capo: nella partitura pesante, svuotare due battute vicino all'inizio cambia 29 sistemi invece di 1.
Quegli a capo sono giusti (gli stessi che si hanno rifacendoli da zero), quindi è la stima di un sistema fuori vista a essere diventata più economica (R67 sopra).

**Costo** (`benches/layout.rs`, `renaming`: il caso peggiore, un'abbreviazione più larga che rifà gli a
capo di tutta la partitura, vista pigra, istruzioni, normale / pesante): 4,0 / 108 milioni. Comporre i nomi all'apertura di una partitura
costa circa 0,25 milioni, quasi tutti per il primo uso del carattere; ogni parola si compone una volta sola.

**Test.** `tests/names.rs` (8 casi): quale nome prima di quale sistema, allineamento a destra e margini;
uno strumento, nessun testo; il centro di uno e di due righi; nomi lunghi e una parola senza fine; il
bemolle; la parentesi; che cosa fa posare di nuovo un cambio di nome, e l'annulla come una vista nuova; le
costanti contro il font. Anche l'oracolo cambia nomi (op 32) e dopo ogni passo confronta nomi, larghezze
e sistemi con quelli nuovi.

#### I numeri di battuta (`numbers`, `page`, F2.22b3)

`src/numbers.rs` (ADR-0066 AH13) disegna, sopra il primo rigo all'estremità sinistra di ogni sistema, il numero della
sua prima battuta: quello del documento (`Document::bar_label`), "8a" compreso in una volta con le lettere. Il primo
sistema non ne mostra, a meno che la numerazione ricominci lì; nemmeno un sistema la cui prima battuta non è contata.
Il numero si disegna dopo tutto il resto, sopra ciò che trova: la chiave, la linea di un'ottava, una nota acuta.

**Le battute inserite o eliminate** cambiano i numeri successivi e nient'altro. Posare di nuovo tutti quei sistemi per
una cifra costerebbe quanto aprire la pagina, perciò a un sistema conservato si riscrive solo il numero:

```rust
if touched.numbers && kept.renumber(numbers::of_system(doc, system.first, *bar), words) {
    out.renumbered.push(placed.len()); // recorded again, not placed again
}
```

Un sistema che aspetta di essere posato lascia il posto per un numero sopra una chiave di violino.
`PlacedSystem::fullness` elenca le battute più piene o più corte del loro metro, perché la vista le segni.

**Test.** L'oracolo, `systems.rs` e `spacing.rs` confrontano ogni sistema con uno nuovo, numero e segni compresi.

#### Direzioni dei gambi scelte dall'utente (`cell`, `cell::grace`, `engraver`, F2.22c2b)

La cella legge la scelta del documento per ogni accordo mentre raccoglie i suoi eventi
(`Gathered::forced`, `Some(true)` per in su). `directions()` la applica prima di tutto il resto: un
accordo con una scelta la prende, qualunque cosa dica la sua voce; un **gruppo con travatura**
prende la direzione del suo primo membro con una scelta (`first_forced`), così forzare la prima di
quattro crome gira tutto il gruppo e la sua travatura. Un **gruppo di abbellimenti** fa lo stesso
(il suo primo accordo di abbellimento forzato, altrimenti in su come prima). I gambi in giù degli
abbellimenti sono nuovi: il gambo pende dalla nota più alta all'ancora `stemDownNW`, la coda è
`flag8thDown` a `stemDownSW`, e la barretta dell'acciaccatura è il nuovo glifo
`graceNoteSlashStemDown` (aggiunto alla tabella SMuFL, rigenerata dal test ignorato).

**Che cosa serve a X: la direzione disegnata.** La finestra inverte ciò che l'utente vede, che solo
l'incisore conosce. `Engraver::drawn_stems(doc, events)` risponde per gli accordi (pause ed eventi
sconosciuti esclusi), nell'ordine chiesto, senza doppioni:

```rust
let drawn: Vec<(EventId, StemDirection)> = engraver.drawn_stems(doc, &[chord]);
```

Non tiene le direzioni nelle celle: per ogni `(rigo, battuta)` chiesta chiama
`cell::drawn_stems`, che raccoglie di nuovo gli eventi della cella ed esegue la stessa
`directions()` e la regola degli abbellimenti (O(eventi della cella)). X è rara e le celle sono
tante; memoria in ogni cella per lei sarebbe un cattivo scambio (ADR-0067 ST5).

**Incrementale.** Una modifica di un gambo segna una cella; `page.rs` elenca `ObjectRef::Stem` fra
le altre modifiche che le celle già coprono, così i sistemi non vengono ridisposti da capo.
`tests/stems.rs` (6 casi): un accordo forzato, un gruppo con travatura deciso dal suo primo membro
forzato, la direzione di una voce scavalcata, un gambo di abbellimento in giù con i suoi glifi,
`drawn_stems` con pause, eventi sconosciuti e doppioni, e l'incisore incrementale uguale a uno
nuovo dopo una scelta e il suo annullamento.

#### Che cosa tocca un punto di un sistema (`hit`, F2.21c2a)

**Che cos'è** (ADR-0063 SL1). La vista della notazione trasforma un clic in un punto di una riga
disposta, in spazi di rigo dall'inizio della riga e dalla linea superiore del suo primo rigo, e
chiede a `hit::hit(row, x, y, tolerance)` che cosa c'è. La risposta, `RowHit`, ha tre parti:

- **la battuta**: la prima battuta il cui bordo destro sta a destra del punto, trovata con
  `partition_point` (le battute sono ordinate per x); a sinistra della riga è la prima, a destra
  l'ultima;
- **il rigo**: il più vicino. Il confine dopo un rigo sta a metà fra la sua linea inferiore
  (`top + 4`) e la linea superiore del rigo seguente, così ogni punto del sistema appartiene a un
  solo rigo, compreso lo spazio sopra il primo e sotto l'ultimo;
- **l'oggetto** (`target`): l'ID del modello dell'elemento più vicino al punto, entro `tolerance`.

**Scegliere l'oggetto.** Ogni elemento che porta un ID si misura con il riquadro del suo inchiostro
(`Item::bounds`, spostato nella riga dalla x della sua battuta e dall'alto del suo rigo). La
distanza è quella di Chebyshev dal punto al riquadro, zero all'interno, quindi il riquadro
allargato della tolleranza è esattamente ciò che conta come colpito. Spesso più elementi stanno
alla stessa distanza (una testa dentro il riquadro della legatura sopra di lei), quindi il
confronto prosegue con altre due chiavi:

```rust
let better = best.is_none_or(|(d, k, a, _)| (distance, rank, area) <= (d, k, a));
```

Il **rango** è 0 per un simbolo (un glifo, diritto o girato, o un glifo delle parole della
partitura) e 1 per una linea o una curva: l'utente mira al simbolo, mentre gambi, tagli
addizionali, travature, legature e forcelle attraversano e circondano i simboli. La regola è nata
da un test che falliva: un taglio addizionale è più sottile della sua testa, quindi con la sola area
vinceva al centro della testa. Poi vince l'**area** più piccola (l'oggetto più specifico), poi,
grazie a `<=`, l'elemento disegnato per ultimo. Una legatura di portamento è due elementi, le
estremità e il colmo: il suo riquadro si allunga fino all'altezza del colmo, così si può cliccare
tutto l'arco. Gli elementi senza ID (le linee del rigo, la chiave all'inizio di un sistema, una
graffa) si saltano: un clic lì seleziona la battuta.

**Costo.** Due ricerche binarie per la battuta e il rigo, poi una scansione degli elementi della
riga, un riquadro ciascuno: un clic non è un percorso caldo, e scorrere tutta la riga trova una
legatura o una forcella disegnata nella lista di una battuta precedente là dove sta davvero.

**Test** (`tests/hit.rs`, sulla partitura di riferimento semplice): un punto al centro di ogni
testa dei primi sistemi trova quella nota (o la testa identica di un'altra voce in un unisono, che
si disegna due volte nello stesso punto); un punto al centro di ogni altro elemento con un ID trova
qualcosa; i punti fra due righi vanno al più vicino, quelli oltre la riga alla prima o all'ultima
battuta e al primo o all'ultimo rigo; una riga vuota non colpisce nulla.

#### Gli elementi incisi nella lista di disegno (`record_items`)

`crates/ui/src/score.rs` è l'unico ponte fra incisione e disegno (F2.17b, ADR-0056 EG7): registra
un elenco di `Item` in un segmento della lista di disegno, a un'origine e a una dimensione del
rigo. Ogni linea
diventa un comando di linea con estremi tronchi (lo spessore del suo tipo come larghezza del tratto,
centrato sulla sua coordinata): il renderer arrotonda quella larghezza una volta sola ai pixel del
dispositivo (ADR-0039 D7), così ogni gambo e ogni stanghetta ha lo stesso spessore sullo schermo (i
rettangoli pieni, allineati bordo per bordo, facevano alcuni gambi larghi 1 pixel e altri 2; il
proprietario l'ha visto sulla vista continua); tutti i glifi diventano **un solo** glyph run di Bravura, a quattro spazi del rigo per
em. I limiti del run, che servono alle aree da ridisegnare e allo scarto di ciò che non si vede,
sono l'unione dei **riquadri SMuFL** dei glifi disegnati, non il riquadro del font di Bravura
(2,75 em × 3,9 em). Il colore lo sceglie chi chiama, finché la vista della notazione non porterà i
colori propri della partitura (ADR-0014 §4). Oggi lo usa lo screenshot campionario:

```rust
list.record(SegmentId(1), |rec| {
    rec.fill_rect(bounds, ColorToken::Surface);
    record_items(rec, &context.faces, &items, origin, STAFF_SPACE, ColorToken::Text);
});
```

Da F2.21c2a `record_items` è un involucro sottile: chiama `record_items_where` con un filtro che
tiene ogni elemento (`&|_| true`), così i due non possono mai divergere; la forma filtrata, usata
per disegnare la selezione sopra il resto, è spiegata in *La selezione nella vista della
notazione*.

**Il campionario dell'incisione.** La scena `engraving-specimen` (`crates/app/src/specimen.rs`)
disegna tutte le primitive su un solo foglio: tutte le chiavi, le armature da −7 a +7 in chiave di
violino, basso, contralto e tenore, le tonalità teoriche ±8 e ±14, nove indicazioni di metro e
ogni stanghetta su due righi. `cargo xtask screenshots` la genera con le altre, ma le guide non la
mostrano: serve a controllare l'incisione a occhio, cosa che i numeri non sanno fare.

### orchestra-plugin-host e orchestra-audio-engine

L'host dei plugin espone la nostra interfaccia `PluginHost` sopra CLAP, VST3, LV2 (e AU), con ogni
plugin nel suo processo e uno strato di host scritto da noi per ogni formato (ADR-0011). Il motore audio esegue il grafo in tempo
reale con le regole severe dell'ADR-0007 e offre un backend nullo/offline per i test. Entrambi
possono contenere codice `unsafe`, sempre con un commento `// SAFETY:`.

### orchestra-io, orchestra-ui, orchestra-video, orchestra-app

`io` gestisce il file di progetto versionato con migrazioni (ADR-0010), MIDI e MusicXML. `ui`
disegna le viste e trasforma l'input in comandi (senza toolkit grafico: widget e disegno sono nostri, ADR-0012). `video` è vuoto di
proposito fino all'ultima fase. `app` produce l'eseguibile `orchestra` e si limita a collegare
gli altri; da F2.05 è una libreria più due binari, `orchestra` e lo strumento per sviluppatori
`orchestra-screenshots` (ADR-0041), così entrambi disegnano le stesse viste.

#### Il file di progetto

`crates/io/src/project/` realizza il file di progetto, oggi nella **versione 9** (ADR-0029, con le
scelte I1–I10 del proprietario del 2026-11-06; la versione 2 ha aggiunto le linee d'ottava in
F2.19c2a, la versione 3 i gruppi di strumenti in F2.20a2b1, la versione 4 la sezione `layout` con
le interruzioni forzate in F2.20a3b, la versione 5 la spaziatura in quella sezione in F2.20b1, la versione 6 le direzioni dei gambi lì in F2.22c2b, la versione 7 il tipo degli strumenti in F2.22e1, la versione 8 la loro abbreviazione in F2.22e3a, la versione 9 il segno di un'indicazione metrica in F2.22b4): un solo file JSON UTF-8, `.orchestra`, scritto con
`serde` e `serde_json`, che usa solo questo crate (il modello non ha dipendenze di
serializzazione, S4). L'API pubblica è fatta di quattro funzioni:

```rust
pub fn save(doc: &Document, path: &Path) -> Result<(), SaveError>;   // safe save
pub fn load(path: &Path) -> Result<Document, LoadError>;
pub fn to_bytes(doc: &Document) -> Result<Vec<u8>, SaveError>;
pub fn from_bytes(bytes: &[u8]) -> Result<Document, LoadError>;
```

`to_bytes` restituisce un `Result` anche se un documento valido si codifica sempre: il codice di
libreria non può usare `unwrap`, e `SaveError::Encode` segnala, invece di un panico, il caso
impossibile di un invariante del modello rotto.

**Com'è fatto il file** (un estratto del documento di prova `tests/common/everything.rs`): la
struttura è indentata, e ogni **record** (un evento, una marcatura, una legatura, un gruppo
irregolare…) sta su una riga, così modificare una nota cambia una riga di un diff. Battute, eventi
e note sono citati con i loro ID salvati, anche nella mappa dei metri (I6: inserire una battuta
cambia una riga, non tutte le voci successive). Ciò che compare per nota è una stringa compatta
(I2): razionali `"3/16"`, altezze `"F#5"` e `"E[-1/2]4"`, figure `"4"`, `"8."`, `"breve"`,
ornamenti `"trill[1]"`, `"tremolo[3]"`; tutto ciò che è raro è un oggetto con i nomi interi.

```json
{
  "orchestra_format": 4,
  "written_by": "Orchestra 0.0.0",
  "next_id": 94,
  "document": {
    "meter": {
      "initial": {
        "meter": "4/4"
      },
      "changes": [
        {"bar":9,"meter":"6/8","grouping":"3+3/8"}
      ]
    },
    "bars": [
      2,
      3
    ],
    …
  },
  "tracks": [
    {
      "id": 14,
      "instrument": 15,
      "name": "Piano",
      …
      "voices": [
        {
          "id": 18,
          "home_staff": 16,
          "cells": [
            {
              "bar": 3,
              "events": [
                {"id":47,"at":"0","staff":16,"value":"4","articulations":["accent","staccato"],"arpeggio":"up","notes":[{"id":48,"pitch":"C4"},{"id":49,"pitch":"E4"}]},
                {"id":53,"at":"1/4","staff":16,"value":"4","notes":[{"id":54,"pitch":"E4","tie":"let_ring"}]}
              ]
            }
          ]
        }
      ]
    }
  ],
  "settings": {
    "tolerance": "1/32"
  }
}
```

**I moduli.**
- `codec.rs`: le forme testuali, ognuna un newtype con un lettore rigido (un valore, una grafia),
  e le enumerazioni con nome (`named!`), ogni nome scritto per esteso così che rinominare una
  variante Rust non cambi mai il file.
- `schema.rs`: le struct serde della versione corrente, tutte con `deny_unknown_fields`. Il
  suffisso di un record è la versione in cui sono cambiati per l'ultima volta **i suoi campi**: la
  versione 2 ha aggiunto l'elenco `ottavas` a una traccia, quindi il record della traccia (allora `TrackV2`) e il nuovo
  `OttavaV2` (`{"id", "bar", "at", "end_bar", "end_at", "staff", "kind"}`, il tipo scritto come
  il segno stampato, da `"8va"` a `"22mb"`) portano un 2; la versione 3 ha aggiunto l'elenco
  `groups` al documento, quindi `DocumentV3` e il nuovo `GroupV3` portano un 3 (`{"id", "kind",
  "first", "last", "barlines"}`: `kind` è `"bracket"` o `"sub_bracket"`, `first` e `last` sono ID
  di tracce, `barlines` è `"joined"` o `"separate"`, scritto per ogni parentesi e mai per una
  sotto-parentesi, e `convert.rs` rifiuta entrambi gli errori); la versione 4 ha aggiunto una
  sezione al file, `layout`, fra le tracce e le impostazioni, per le scelte di incisione di EG11,
  quindi `FileV4` e i nuovi `LayoutV4` e `BreakV4` portano un 4 (`"layout": {"breaks": [{"id",
  "bar", "kind"}]}`, `kind` `"system"` o `"page"`, la sezione omessa quando è vuota); la
  versione 5 ha aggiunto la spaziatura a quella sezione (ADR-0060), quindi `LayoutV5` e i nuovi
  `SpacingV5` e `BarSpacingV5` portano un 5 (`"spacing": {"density", "contrast", "padding"}`,
  centesimi interi, tutti e tre obbligatori, omesso quando è il predefinito;
  `"bar_spacing": [{"bar", "factor"}]`, un record per battuta in ordine di partitura, omesso quando
  è vuoto; `FileV4` tiene il suo nome, i suoi campi non sono cambiati). La migrazione `v4 → v5`
  alza solo il numero di versione, e `tests/golden/v5/` contiene `spacing` e l'`everything` di quella versione; la versione 6 ha aggiunto le direzioni dei gambi a quella sezione (ADR-0067), quindi `LayoutV6` e il nuovo `StemV6` portano un 6 (`"stems": [{"event", "stem"}]`, `stem` `"up"` o `"down"`, un record per accordo in ordine di ID dell'evento, omesso quando è vuoto). La migrazione `v5 → v6` alza solo il numero di versione, e `tests/golden/v6/` contiene `stems` e l'`everything` di quella versione; la versione 7 ha
  aggiunto a una traccia che cos'è il suo strumento (ADR-0068), quindi `TrackV2` è diventato
  `TrackV7`, oggi `TrackV8` (`"kind": "violin"`, uno di 30 nomi inglesi, omesso quando non si sa; un altro nome è
  un errore di schema). La migrazione `v6 → v7` alza solo il numero di versione, e
  `tests/golden/v7/` contiene `instrument_kinds`, con uno strumento per tipo, e l'`everything` di
  quella versione; la versione 8 ha aggiunto l'abbreviazione (ADR-0068 AC1: `"abbreviation": "Vl. 1"`, omessa quando è vuota).
  La migrazione `v7 → v8` alza solo il numero di versione, e `tests/golden/v8/` contiene
  `short_names` e l'`everything` di quella versione; la versione 9 ha aggiunto il segno di un'indicazione metrica
  (ADR-0018 §7), quindi `MeterMapV1`, `MeterV1` e `MeterChangeV1` sono diventati `…V9` (`"symbol": "common"` o `"cut"`,
  omesso per i numeri; su un altro metro è un errore). La migrazione `v8 → v9` alza solo il numero di versione, e
  `tests/golden/v9/` contiene `meter_symbols` e l'`everything` di oggi. Ogni altro
  record tiene il suo nome `V1`; le assenze
  strutturali (nessun punto, nessuna legatura, scostamenti a zero, elenchi vuoti) si omettono, le
  impostazioni (la tolleranza, lo stile di numerazione, parentesi e numero di un gruppo
  irregolare, lo stile di una forcella) si scrivono sempre (S6). Il `next_id` del contatore è un
  newtype, così un campo mancante è un errore e `null` vuol dire "esaurito".
- `convert.rs`: fra lo schema e i `DocumentParts` del modello. Il caricamento controlla ciò che
  solo il testo può sbagliare (un ID zero, un ID di battuta che non è una battuta, un evento
  insieme accordo e pausa, due voci della mappa dei metri sulla stessa battuta, articolazioni o
  passaggi fuori ordine, scostamenti scritti a zero); tutto ciò che è musicale lo verifica poi
  `Document::from_parts`. I suoi errori nominano l'oggetto con il suo ID (`event 144: …`): con un
  record per riga, questo trova il punto con la stessa sicurezza di un numero di riga.
  I quattro tipi di segni (segni di tempo, cambi di tonalità, cambi di chiave, eccezioni di
  tonalità) li legge un solo helper, `mark_from_file`, che controlla entrambi gli ID prima di
  convertire il valore.
- `writer.rs`: il formattatore `serde_json` dell'impaginazione. Un oggetto dentro un elenco è un
  record, scritto compatto, a meno che l'elenco sia strutturale (`tracks`, `staves`, `voices`,
  `cells`); tutto il resto è indentato di due spazi. Il formattatore copia ogni chiave mentre la
  scrive, così un elenco conosce il proprio nome.
- `header.rs`: legge `"orchestra_format": N` dai primi byte prima di qualunque lettura (S5); una
  firma zip o gzip è "fatto con un Orchestra più nuovo" (una versione futura potrà comprimere),
  tutto il resto che non comincia come un progetto è "non è un progetto". Lo scanner vero e
  proprio, `migration::leading_version`, è in comune con il file delle impostazioni (F2.12a2).
- `mod.rs`: l'API e gli errori. `LoadError` ha `Io`, `TooLarge` (oltre 1 GiB, controllato sulla
  dimensione del file prima di leggerlo), `NotAProject`, `NewerFormat`, `Syntax` e `Schema` con
  riga e colonna date da `serde_json` (I8; `Schema` non ha riga per gli errori della conversione,
  che nominano invece l'oggetto), `Migration` per un file più vecchio che non si riesce a
  migrare, e `Document` per i rifiuti del modello. `Document` e `Migration` danno la loro causa
  tramite `Error::source`, così la catena delle cause non si interrompe. Le varianti `Io` (qui e in
  `SaveError` e `MidiError`) contengono tutte un solo tipo pubblico, `IoFailure`, che tiene
  l'errore come dati semplici perché questi tipi sono `Clone + Eq` e `io::Error` no: il `kind`, il
  codice del sistema operativo, `os_code` (`errno`, `GetLastError`), e il `path`. Il suo `Display`
  ritrasforma il codice nel messaggio del sistema (`<percorso>: No space left on device (os error
  28)`), ed è la `source()` dell'errore che lo contiene; `safe_write` lo costruisce per ogni
  fallimento di un salvataggio. `load` apre il file **una volta sola**: la
  dimensione viene dal file aperto e la lettura si ferma a un byte oltre il limite
  (`Read::take`), così un file che cresce tra il controllo e la lettura viene comunque rifiutato
  come `TooLarge`.

**File golden e migrazioni** (F1.15c, ADR-0010 §3, ADR-0029 S11–S12). `tests/golden/v1/` contiene
quindici file della versione 1, scritti **una volta sola** e mai rigenerati: un file piccolo per
ogni tipo di oggetto salvato (`minimal`, `meter`, `instruments`, `events`, `tuplets`, `graces`,
`markings`, `ties_and_offsets`, `slurs`, `dynamics`, `tempo_and_keys`, `form`,
`bar_repeats_and_pass_rules`, `settings_and_counter`, quest'ultimo con il contatore esaurito,
`"next_id": null`) e `everything`. `tests/common/golden_docs.rs` costruisce da codice il documento
di ciascuno; `tests/golden.rs` carica ogni file e lo confronta con il suo documento, ID e
contatore compresi, e, per la versione corrente, controlla che salvare il documento dia
esattamente i byte del file. Da F2.19c2a `tests/golden/v2/` ne contiene altri due: `ottavas` (i
sei tipi su un rigo, due linee che si toccano, una linea su ciascun rigo di un pianoforte nello
stesso momento) e l'`everything` di oggi, il cui codice aggiunge tre linee proprio alla fine, così
l'`everything` della versione 1 è lo stesso documento senza di esse e ne condivide ogni ID. Da
F2.20a2b1 `tests/golden/v3/` contiene `groups` (due parentesi, una con stanghette unite e una con
stanghette separate, e due sotto-parentesi, create fuori dall'ordine dall'alto in basso così che il
file mostri l'elenco ordinato per ID) e l'`everything` della versione 3, che finisce con tre
gruppi. Da F2.20a3b `tests/golden/v4/` contiene `breaks` (un'interruzione di sistema e una di
pagina, quella di pagina creata per prima così che il file mostri l'elenco ordinato per ID) e
l'`everything` di oggi, che finisce con due interruzioni. `build(n)` costruisce `everything` come
lo conosceva la versione `n` del formato: `build(1)` senza linee, gruppi e interruzioni, `build(2)`
senza gruppi e interruzioni, `build(3)` senza interruzioni. La tabella `GOLDEN` dà a ogni versione i suoi documenti, e il test le percorre tutte. Controlla anche che ogni file di ogni cartella `vN/` si carichi,
che ogni troncamento di ogni file golden venga rifiutato, e che valori JSON casuali messi in un
punto qualunque del file `everything` non causino mai un panico. I file li scrive un test ignorato
che non sovrascrive mai un file esistente:

```sh
cargo test -p orchestra-io --test golden -- --ignored   # writes only the missing files
```

Un file di una versione più vecchia segue una strada più lenta quando viene caricato: l'albero JSON
generico, la catena delle migrazioni di `src/project/migrate.rs` (`MIGRATIONS[k]` migra dalla
versione `k + 1` alla `k + 2`, ognuna una funzione pura sull'albero; il motore,
`src/migration.rs`, in comune con il file delle impostazioni da F2.12a2, imposta `orchestra_format`
dopo ogni passo), poi lo schema corrente. La catena ha otto passi, da `v1 → v2` a `v8 → v9`, che
non cambiano nulla tranne il numero di versione (ogni versione ha solo aggiunto elenchi o campi
facoltativi, quindi ogni albero è già un albero valido della versione successiva);
ognuno è comunque una funzione, così la lunghezza della catena si
controlla contro `FORMAT_VERSION` e un passo dimenticato è un errore. Perché una versione nuova
per un elenco facoltativo: un lettore della versione 1 rifiuta i campi sconosciuti (S8), quindi un
Orchestra più vecchio direbbe che il file è danneggiato; con il cambio di versione dice invece che
il file è stato fatto con una versione più nuova. Il meccanismo è provato anche con una catena di
due passi solo per i test (un campo
rinominato, uno aggiunto), e un passo che fallisce o che manca dà `LoadError::Migration { from,
reason }`, dove `reason` è un `MigrationError` tipizzato (`MissingStep`, `NotAnObject`,
`MissingField(percorso)`, `WrongType(percorso)`, con percorsi `&'static str` scritti dalla
migrazione), come prescrive l'ADR-0029 S11, così l'interfaccia può associare ogni caso a una
chiave Fluent. Ogni cambio di formato aggiunge la sua funzione alla catena e una cartella
`tests/golden/vN/`; i file delle versioni più vecchie restano come sono e devono continuare a
caricarsi negli stessi documenti, come fanno quelli di `v1/` e `v2/` attraverso la catena.
`tests/project_cases.rs` legge le linee d'ottava in modo rigoroso: un segno sconosciuto o un rigo
mancante è un errore di schema con la sua riga, una linea all'indietro o sovrapposta a un'altra del
suo rigo è un errore del modello, e una linea elencata sotto la traccia sbagliata non è la
descrizione che il modello scriverebbe (`NotCanonical`). Anche i gruppi si leggono in modo rigoroso
(`groups_are_read_strictly`): un nome di livello o di stanghette sconosciuto, un campo mancante,
una parentesi senza `barlines` e una sotto-parentesi che le ha sono errori di schema; un gruppo che
nomina una traccia inesistente è `UnknownTrack`; una sotto-parentesi a cavallo di due parentesi e
una parentesi allargata sopra un'altra sono violazioni della regola 14 del modello.

**Salvare in modo sicuro** (S13; i passi stanno in `src/safe_write.rs`, condiviso con l'esportazione MIDI). `save` scrive un file temporaneo
`.<nome>.<id del processo>.<numero progressivo>.tmp` nella cartella di destinazione, lo sincronizza, lo rinomina sopra il file di destinazione, poi
sincronizza la cartella dove la piattaforma lo richiede; in caso d'errore il file temporaneo viene
tolto e il file precedente resta intatto. La sincronizzazione della cartella è il primo codice
specifico di piattaforma del crate, in `src/platform/` dietro il trait `FileSystem` (CLAUDE.md
§2): su Unix la cartella si apre e si sincronizza, altrove (Windows) non c'è nulla da fare.
Il file temporaneo si apre con `create_new` (mai il file di un altro), quindi il suo nome deve
essere unico: l'id del processo separa i programmi, un numero progressivo atomico comune a tutto
il processo separa i thread di uno stesso programma (un salvataggio automatico accanto a uno
manuale), e un nome già occupato, per esempio un residuo di un processo andato in crash il cui id è
tornato, si salta provando il numero successivo, al massimo 64 volte. Un residuo non si cancella
mai: potrebbe essere il salvataggio in corso di un altro programma.
Un link simbolico si salva **attraverso**: si sostituisce il file a cui punta, nella sua cartella, e
il link resta un link (`resolve_link`; un link che non punta a niente crea il file che nomina). I
bit dei permessi del file sostituito si copiano sul file temporaneo prima della rinomina
(`platform::copy_permissions`: la modalità su Unix; niente su Windows, dove un file nuovo eredita le
regole d'accesso della cartella e copiare l'attributo di sola lettura farebbe solo fallire il
salvataggio successivo), così un progetto reso privato resta privato.

**Test.** `tests/project_cases.rs`: andata e ritorno del documento di prova, della partitura
normale e di quella pesante (stessi byte dopo un secondo salvataggio, stesso contenuto, stessi ID e
contatore); l'impaginazione; BOM e CRLF accettati; ogni tipo di rifiuto con il suo punto; il
salvataggio sopra un file esistente con un nome con spazi e una lettera accentata, senza file
temporanei lasciati (gira su Linux, Windows e macOS in CI). `tests/project_props.rs`: ogni
troncamento del file di prova rifiutato; byte corrotti a caso non causano mai un panico, e ciò che
si carica ancora è valido e fa l'andata e ritorno; comandi casuali sul documento di prova
mantengono esatta l'andata e ritorno dopo ogni comando. Test unitari di ogni forma testuale e
dell'intestazione. Sette bug iniettati sono stati presi, tre solo dopo i casi scritti apposta (un
campo sconosciuto in un evento, celle scritte su una riga, due cambi di metro sulla stessa
battuta).

**Costo** (`benches/project.rs`, senza il disco):

```text
operation                      normal score     heavy score
to_bytes (save, without disk)    42 050 000   1 234 700 000 instructions
from_bytes (load, without disk)  74 260 000   2 203 250 000 instructions
```

In tempo reale sulla macchina di sviluppo (il migliore di cinque): il file della partitura normale
pesa 0,84 MB, si salva in 5,5 ms e si carica in 11 ms; quello della partitura pesante 25,4 MB, 168
ms e 396 ms. Sul portatile di riferimento (2–3 volte più lento) le 100 battute si aprono in qualche
decina di millisecondi, molto sotto il secondo di ADR-0007; la partitura pesante in circa un
secondo, da misurare lì (F2.23).

Il binario release cresce di circa 0,6 MB (dopo `strip`) con il file di progetto: 1,18 MB per un
programma di prova che carica e salva un progetto contro 0,55 MB per uno che usa solo il modello.

#### L'esportazione MIDI

`crates/io/src/midi/` scrive le **note suonate** di ADR-0027 in uno Standard MIDI File 1.0
(ADR-0032, SCALETTA F1.18): il primo modo per *ascoltare* il modello, con qualunque lettore, molto
prima del motore audio. Il MIDI 1.0 compare **solo** qui: le note suonate conservano velocity a 16
bit, microtoni esatti e un profilo di volume per nota, e ogni riduzione a 7 bit o a tasto più bend
avviene in questo codificatore (E1). Nel programma finito il default sarà il MIDI 2.0 (requisito del
proprietario, registrato in SCALETTA F3.01). Per questo `io` ora dipende da `playback` (verso il
basso, senza cicli; `docs/ARCHITECTURE.md`). L'API:

```rust
pub fn export(
    doc: &Document,
    path: &Unrolled,
    performance: &Performance,
    options: &MidiOptions,
) -> Result<MidiExport, MidiError>;                       // bytes + warnings
pub fn save(export: &MidiExport, path: &Path) -> Result<(), MidiError>; // safe save
```

L'esportazione non fallisce mai per un motivo musicale: ciò che il file non può dire esattamente
torna come `MidiWarning` accanto ai byte (un levare iniziale, un canale condiviso, un bend
arrotondato, un tasto fuori estensione, un metro non scrivibile, un tempo limitato), e ogni avviso
nomina la nota, lo strumento o la battuta suonata. `MidiOptions` contiene il programma General MIDI
facoltativo di ogni strumento (E7: il modello non ha ancora impostazioni di suono, arrivano con F3)
e il testo del marcatore del levare, che fornisce chi chiama, perché la libreria non scrive testi
propri in nessuna lingua (CLAUDE.md §7).

**Il file** è di formato 1 a 960 tick per semiminima (E3: valori binari, terzine e quintine cadono
su tick esatti; si arrotondano le posizioni, mai le durate, quindi un settimino non deriva mai). La
traccia 0, il "direttore", contiene tempo, indicazioni di metro e marcatori; poi una traccia per
strumento, in ordine di partitura, con il nome dello strumento.

**I moduli.**
- `smf.rs`: i byte. Quantità a lunghezza variabile, eventi di canale e meta, blocchi di traccia con
  il loro "fine traccia", l'intestazione. Niente running status (E2): ogni evento scrive il suo byte
  di stato, più semplice e letto da tutti. Non sa nulla di musica; i suoi test unitari lo verificano
  sugli esempi della specifica.
- `timing.rs`: dalle posizioni ai tick e il **tempo ricostruito dai secondi** (E4). Il tempo MIDI
  cambia a gradini; il nostro cambia con continuità in un accelerando e salta a un ritornello (lo
  shift di F1.12). Quindi l'esportazione prende dei punti di rottura (i cambi di tempo come vengono
  suonati, gli shift, una griglia di trentaduesimi e gli attacchi delle note dentro i cambi
  graduali), chiede al percorso il loro tempo e dà a ogni tratto il tempo che lo fa durare
  esattamente quanto dura. Contando il tempo in unità di 1/960 µs, un tick a `T` µs per semiminima
  dura esattamente `T` unità, quindi due gradini di tempo per tratto colpiscono il bersaglio
  esattamente:

```text
a stretch of Δ ticks that must last N units (1 unit = 1/960 µs):
  T = N div Δ,  k = N mod Δ
  first Δ − k ticks at T µs per quarter, last k ticks at T + 1
  (Δ − k)·T + k·(T + 1) = N   exactly
```

  Ogni punto di rottura cade così sul suo tempo entro mezza unità, e nulla si accumula (ogni tratto
  si misura da dove il lettore è davvero arrivato). Dentro un lungo tratto costante con un numero
  non intero di microsecondi per semiminima (♩ = 72 vale 833 333,3 µs), una nota tra due punti di
  rottura può scostarsi al massimo di Δ/4 unità: 21 µs su tutto il preset "full", molto sotto
  qualunque soglia udibile. Il modulo tiene anche l'orologio del lettore (`units_at`, `tick_at`) per
  collocare in secondi le curve del CC 11.
- `meters.rs`: un'indicazione di metro per ogni battuta suonata con **la sua lunghezza vera** (E5):
  il metro così com'è scritto per una battuta regolare (6/8 resta 6/8), altrimenti una frazione con
  denominatore potenza di due (un levare di 1/4, una battuta irregolare di 5/8, una battuta libera di
  8/4); scritta solo dove cambia, così le stanghette del sequencer seguono le nostre anche tra
  ritornelli e salti. Una lunghezza che il formato non può scrivere (4/3) prende un marcatore con il
  metro come testo e un avviso.
- `notes.rs`: canali, note e controller (E6–E10). Lo strumento *i* suona sull'*i*-esimo dei 15
  canali senza il 10 della batteria, condiviso oltre i 15 con un avviso; ogni canale si prepara una
  volta (escursione del bend ±2 semitoni via RPN 0, CC 11 a 127, bend al centro). Tasto e bend di
  una nota vengono da `MidiNote::nearest`, la regola stessa del modello (esattamente a metà: il
  tasto **inferiore** piegato in su di mezzo semitono, ADR-0033); il codificatore converte solo il
  bend in 14 bit; la velocity del note-on è `max(v, s) >> 9`,
  **almeno 1** (uno 0 sarebbe un note-off: il *niente* vale 1). **L'ultimo attacco comanda il CC 11
  del canale**: dal suo inizio fino al note-on successivo o alla sua fine scrive `127 × livello /
  max(v, s)` a passi di 10 ms, con il livello che segue il profilo d'attacco (tenuta, poi lineare
  fino al livello di assestamento). Un note-on che non trova nulla in suono imposta il bend che gli
  serve; se trova un altro bend in suono, si suona sul tasto più vicino sotto quel bend, quello
  inferiore a parità (`BendRounded`). Un unisono sullo stesso canale riattacca e solo l'ultima nota sul tasto lo
  spegne, nella traccia che lo tiene, così ogni traccia chiude le proprie note; due attacchi dello
  stesso tasto **nello stesso tick** sono un solo attacco (lì un note-off verrebbe ordinato prima
  del note-on che dovrebbe chiudere).
- `mod.rs`: l'API, le opzioni, gli avvisi, gli errori e il montaggio delle tracce.

**Il salvataggio** passa da `src/safe_write.rs`, lo stesso salvataggio sicuro del file di progetto,
spostato lì da `project` perché lo usino entrambi (vedi "Salvare in modo sicuro" qui sopra).

**Per ascoltare** c'è un esempio, uno strumento per sviluppatori (il comando di prova della tappa
M1 è nella sezione seguente):

```sh
cargo run -p orchestra-io --example export_midi -- full normal out.mid
cargo run -p orchestra-io --example export_midi -- listening listening.mid
```

`full`/`plain` con `normal`/`heavy` esportano una partitura di riferimento, con un programma General
MIDI per ogni strumento ricavato dal suo nome inglese; `listening` scrive il file per tarare a
orecchio i profili d'attacco (E12, ADR-0027 §14): una battuta per segno (nessuno, stress, accento,
marcato, *rf*, *sf*, *sffz*, *fp*, *sfp*, *pf*), ognuno su una nota lunga e una breve, con un insieme
d'archi, a ♩ = 60 e poi a ♩ = 120.

**Test.** `tests/midi_cases.rs`: una semiminima verificata **byte per byte** contro byte scritti a
mano; poi, con ogni file riletto da **`midly`** (solo dipendenza di sviluppo, l'oracolo indipendente
di E2: il nostro codificatore non è mai verificato dal nostro stesso lettore), un accordo ordinato
per tasto e deterministico, un cambio di tempo, un accelerando (a gradini, ogni attacco entro 1 µs),
le indicazioni di metro delle battute irregolari e un marcatore per il 4/3, il bend di un microtono,
bend in conflitto arrotondati, un unisono, la curva discendente del CC 11 di un accento, il *pf* che
sale e il *niente* mai muto, un levare per un'acciaccatura iniziale, diciassette strumenti (canale
10 inutilizzato, due condivisi) e un program change, il salvataggio e il preset "full" (ogni note-on
chiuso, ogni attacco scritto una volta, i tempi rispettati). `tests/midi_props.rs`: partiture
casuali (tempi interi e no, un accelerando o un rallentando facoltativo, due voci, quarti di tono)
mantengono ogni nota chiusa, nessuna velocity 0, gli stessi byte due volte e il tempo di ogni nota
entro il suo limite. Un bug iniettato (tolto il secondo gradino di tempo) è stato preso dal test di
proprietà. Gli aiuti comuni stanno in `tests/common/midi.rs`.

**Costo** (`benches/midi.rs`, preset "full", percorso e note suonate calcolati fuori dalla regione
misurata):

```text
operation                      normal score     heavy score
midi::export (full preset)       18 390 000     442 690 000 instructions
```

Circa 18 ms e 0,44 s con la regola di F1.16c (1 istruzione per nanosecondo sul portatile di
riferimento), dentro i budget proposti da ADR-0032 (100 M e 2 G). Il file della partitura pesante
pesa circa 0,9 MB.

#### Il file delle impostazioni

**Che cos'è** (ADR-0050 DG6–DG7, SCALETTA F2.12a2). Le scelte del programma, quelle che
appartengono all'utente e non a un progetto, stanno in un solo file, `settings.json`: il tema (la
coppia o il tema personalizzato in uso, il modo, i temi personalizzati), la lingua
dell'interfaccia, il lampeggio del cursore, il modificatore della regolazione fine, le scorciatoie
dell'utente e i valori di riproduzione. Come il file di progetto è JSON semplice, indentato di due
spazi e scritto sempre nello stesso ordine, così si può leggere e perfino cambiare a mano; il suo
primo campo è la sua versione del formato, `orchestra_settings`:

```json
{
  "orchestra_settings": 3,
  "theme": {
    "use": "custom:Night desk",
    "mode": "dark",
    "paper": "light",
    "custom": [
      { "name": "Night desk", "base": "slate",
        "light": [ { "color": "accent", "value": "#3366ccff" } ],
        "dark": [ { "density": "compact" } ] }
    ]
  },
  "language": "it",
  "caret_blink": false,
  "fine_modifier": "shift",
  "shortcuts": [ { "action": "file.save", "keys": ["Primary+s", "F2"] } ],
  "playback": { "accent-step": 2 },
  "autosave": { "enabled": true, "minutes": 2 }
}
```

**Due versioni** (F2.14b1). La versione 1 è il file di F2.12a2; la versione 2 aggiunge `autosave`,
l'interruttore e l'intervallo del salvataggio automatico (ADR-0054 AR4: acceso, ogni 2 minuti, da
1 a 60). La voce nuova è una versione nuova, non un campo infilato nella versione 1, per due
motivi: CLAUDE.md §9 chiede una migrazione e i file golden per ogni cambio di formato, e un
Orchestra più vecchio che trova un file di versione 2 lo tratta come più nuovo e **non lo
sovrascrive mai**, mentre un lettore della versione 1 avviserebbe di un campo sconosciuto e
riscriverebbe il file senza, perdendo la scelta dell'utente. La migrazione `v1 → v2` (`migrate.rs`)
scrive i valori predefiniti nell'albero, così la lettura vede sempre un file di versione 2
completo; per il resto un file di versione 1 non cambia significato.

**Versione 3** (F2.21c1, ADR-0062). `theme.paper`, la carta della partitura scelta a parte dalla
modalità: `"light"` (la predefinita), `"dark"` o `"theme"`. La migrazione `v2 → v3` aggiunge
`"light"` all'oggetto del tema (creando l'oggetto quando manca, tenendo una `paper` scritta a mano,
lasciando alla lettura un tema del tipo sbagliato); vedi *La carta della partitura* più avanti.

**Dove sta** (`crates/io/src/platform/config_dir.rs`, DG7). Su Linux in
`$XDG_CONFIG_HOME/orchestra/` (oppure `~/.config/orchestra/` quando la variabile manca, è vuota o
è relativa, come chiede la specifica XDG), su Windows in `%APPDATA%\Orchestra\`, su macOS in
`~/Library/Application Support/Orchestra/`. La cartella si calcola solo dalle variabili
d'ambiente, così `orchestra-io` continua a non avere bisogno di `unsafe` né di un crate nuovo; il
sistema è un valore (`System::Unix`, `Windows`, `MacOs`) e le variabili si leggono attraverso una
funzione passata dall'esterno, così i test su Linux provano tutti e tre i sistemi con ambienti
inventati. Senza nessuna variabile utilizzabile `settings::directory()` risponde `None`, e il
programma funziona con i valori predefiniti senza salvare.

**Il modulo** (`crates/io/src/settings/`, pubblico come `orchestra_io::settings`, come `midi`,
perché il suo `load` e il suo `save` si scontrerebbero nella radice con quelli del file di
progetto):
- `mod.rs`: i tipi semplici (`Settings`, `ThemeSettings`, `ThemeChoice`, `Mode`, `CustomTheme`,
  `ThemeOverride`, `Language`, `FineModifier`, `ShortcutEntry`), gli avvisi e l'API (`load`,
  `save`, `from_bytes`, `to_bytes`, `directory`, `default_path`). I tipi sono fatti di
  identificatori e di testi, mai dei tipi dell'interfaccia: `orchestra-io` e `orchestra-ui` non
  dipendono l'uno dall'altro, e la traduzione la fa l'applicazione (sotto).
- `read.rs`: la lettura **tollerante**. Percorre a mano l'albero `serde_json::Value` invece di
  derivare `Deserialize`, perché una lettura derivata fa fallire tutto il valore al primo campo
  sbagliato, mentre qui ogni campo deve fallire da solo: un tipo sbagliato, una parola
  sconosciuta, un colore malformato o un numero fuori dai limiti danno il valore predefinito di
  quella voce e un `Warning` con il percorso del punto (`theme.custom[0].light[2]`), e il resto si
  tiene. Il percorso si costruisce solo quando nasce un avviso.
- `write.rs`: la scrittura, con strutture `serde` che prendono in prestito da `Settings`: un
  oggetto `Value` ordinerebbe le chiavi e metterebbe `caret_blink` prima della versione.
- `migrate.rs`: la catena delle migrazioni delle impostazioni, oggi un passo (`v1_to_v2`, che
  aggiunge `autosave` con i valori predefiniti e tiene quello scritto a mano); il meccanismo è
  provato anche con una catena di due passi solo per i test.

**Mai un motivo per non partire** (DG6). `load` non fallisce mai. Un file che manca dà i valori
predefiniti. Un file che non è affatto un file di impostazioni (non è JSON, non ha la versione,
supera 1 MiB, una versione vecchia la cui migrazione fallisce) viene rinominato
`settings.json.broken`, sostituendo quello di prima (scelta S6), e si usano i valori predefiniti.
Un file scritto da un Orchestra **più nuovo** si legge per quanto questa versione capisce e
`Loaded::writable` è `false`: non viene mai sovrascritto, così le scelte di una versione più nuova
non si perdono. Neppure un file che non si riesce a leggere (permessi, un errore del disco) viene
sovrascritto durante la sessione. Ogni problema è un `Warning` tipizzato; il programma li scrive
sull'uscita degli errori finché non esiste un log vero (scelta S4).

**Ordine e doppioni.** Le scorciatoie sono un **elenco** di voci `{ "action", "keys" }`, non un
oggetto: `serde_json` legge un oggetto in una mappa ordinata e tiene solo l'ultima di due chiavi
uguali, così la regola di ADR-0048 AM7, "in un conflitto vince la voce successiva", perderebbe il
suo "successiva". Le modifiche di un tema personalizzato sono un elenco per lo stesso motivo (vince
la modifica successiva di un token, ADR-0037 T7); un nome di tema personalizzato ripetuto tiene il
primo. I valori di riproduzione (scelta S2) sono una mappa da un nome a un intero, con i nomi
fissati in F2.12a4: uno sconosciuto si conserva e si riscrive, così la versione 1 non cambia
quando arriveranno.

**In comune con il file di progetto.** Il motore delle migrazioni e lo scanner della versione nei
primi byte ora stanno in `crates/io/src/migration.rs`, usati da entrambi i file con la loro chiave
(`orchestra_format`, `orchestra_settings`); `MigrationError` vive lì e mantiene il suo percorso
pubblico. Il salvataggio passa per lo stesso `safe_write` dei progetti, dopo aver creato la
cartella.

**Nell'applicazione** (`crates/app/src/settings/`). `convert.rs` traduce nei due sensi:
`theme_from_settings` dà la coppia risolta e il modo (un tema personalizzato dalla sua base e
dalle sue modifiche), `language_from_settings` il `Locale` o quello di sistema,
`apply_settings_shortcuts` legge ogni testo con `Shortcut::from_settings_text` e passa gli elenchi
a `load_overrides` del registro delle azioni, e le funzioni `*_to_settings` sono le inverse. Ciò
che l'interfaccia non conosce (una coppia, un token, una lingua, un'azione o un testo di
scorciatoia sconosciuti) è un `SettingsProblem`, con il valore predefinito al suo posto.
`SettingsStore` tiene le impostazioni della sessione: `update` le cambia e, quando sono cambiate
davvero, fa scadere una scrittura mezzo secondo dopo (ripartendo a ogni modifica, così il
trascinamento di un cursore è una sola scrittura); `next_wakeup` e `advance` servono alla sveglia a
tempo della finestra (agganciata quando le Preferenze faranno la prima modifica, F2.12a4); la
scrittura avviene su un **thread tutto suo**, `orchestra-settings`, che riceve copie delle
impostazioni da un canale, scrive solo l'ultima in attesa e rimanda indietro i fallimenti
(`take_failures`), così il thread dell'interfaccia non aspetta mai `fsync`; `close` scrive ciò che
aspetta e attende la fine del thread. `main.rs` apre l'archivio prima della finestra e ne prende la
coppia e il modo del tema.

**Il testo delle impostazioni di una scorciatoia** (`crates/ui/src/action/text.rs`).
`Shortcut::settings_text` scrive `Primary+Shift+z`: i modificatori astratti nell'ordine Primary,
Secondary, Alt, Shift, poi il tasto (un carattere, la cifra della fila dei numeri, `Numpad7`,
`F1`–`F24`, oppure un nome come `Delete`, `ArrowUp`, `Menu`). `Shortcut::from_settings_text` lo
rilegge con i modificatori in qualunque ordine, ognuno una volta sola; una parola di modificatore
conta solo se la segue un `+`, così `Primary++` è il tasto più. Sono metodi che portano il nome
delle impostazioni, non `Display`, perché sullo schermo si vede la grafia di ogni piattaforma (le
etichette di F2.11d2a), mai questa.

**Test e benchmark.** `crates/io/tests/settings_cases.rs`: i file golden di
`tests/golden/settings-v1/` (`defaults.json`, `everything.json`) si leggono, attraverso la
migrazione, nelle loro impostazioni con i valori predefiniti del salvataggio automatico e senza
avvisi; quelli di `tests/golden/settings-v2/` si leggono attraverso la migrazione `v2 → v3` con la carta
chiara; quelli di `tests/golden/settings-v3/` si leggono nelle loro impostazioni e si riscrivono
byte per byte; i campi del salvataggio automatico si leggono con tolleranza uno per uno (un
intervallo di 0 o 61, un numero con la virgola, un interruttore che non è un booleano, un campo
sconosciuto); un test di proprietà dell'andata e ritorno; un campo
sbagliato dopo l'altro che lascia intatti gli altri; temi personalizzati e modifiche controllati
uno per uno; una versione più nuova; file che non sono impostazioni; e, su file veri, un file che
manca, uno rovinato spostato da parte, uno più nuovo lasciato intatto, un salvataggio in cartelle
che non esistono ancora. `crates/app/tests/settings.rs` verifica che la coppia predefinita del
file sia quella dell'interfaccia, che ogni nome di `everything.json` sia noto all'interfaccia, i
problemi e l'andata e ritorno delle scorciatoie attraverso il registro; i test dell'archivio
verificano il ritardo, la scrittura alla chiusura, un file più nuovo conservato e una scrittura
fallita segnalata. La forma testuale ha i suoi test unitari e di proprietà. Il benchmark
`crates/io/benches/settings.rs` codifica e legge cento volte un file di impostazioni grande (dieci
temi personalizzati con 20 modifiche per metà, 60 azioni cambiate, 20 valori di riproduzione):

```text
operation                      large settings (≈ 42 KB)
settings_write (100 ×)          71 659 221 instructions
settings_read  (100 ×)         314 763 376 instructions
```

Circa 0,7 M istruzioni per scrittura e 3,1 M per lettura: con la regola di F1.16c circa 0,7 ms sul
thread di scrittura e 3 ms una volta all'avvio (budget 3 s); i file normali ne costano una piccola
frazione.

#### Cosa condividono i file versionati

Quarta revisione del codice (2026-12-01, punti A5 e A6, approvati dal proprietario), in
`orchestra-io`: `src/versioned.rs` (nuovo), i lettori dei cinque file versionati e
`src/platform/`. Per l'utente e nei file non cambia nulla.

**Leggere con un limite.** Il file di progetto, le impostazioni, i file di scorciatoie e di tema e
la descrizione del recupero aprivano ciascuno il file una volta, ne controllavano la dimensione
sull'handle aperto e leggevano al massimo un byte oltre il loro limite, ognuno con la propria copia
delle stesse righe. Ora chiamano

```rust
pub(crate) fn read_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, ReadFailure>
```

e trasformano `ReadFailure::Io` o `ReadFailure::TooLarge` nel proprio errore pubblico, che resta
esattamente com'era (ADR-0034: gli errori pubblici sono quelli di ciascun file, esaustivi). La
funzione controlla anche quanto è stato letto davvero, così un file cresciuto fra il controllo e la
lettura finisce come `TooLarge` in ogni lettore. La descrizione del recupero leggeva senza
controllare prima la dimensione dell'handle; ora lo fa, e segnala subito come `TooLarge` una
descrizione troppo grande invece che dopo averla letta.

**I piccoli formati JSON.** Il file di scorciatoie, il file di tema e la descrizione del recupero
condividevano ogni passo prima dei propri campi: la dimensione, la versione scritta per prima, una
versione più recente, il BOM, la sintassi JSON, la catena delle migrazioni. Ora un `Format` dà un
nome alle costanti di ciascun file

```rust
const FORMAT: Format = Format {
    key: KEY,
    key_quoted: b"\"orchestra_shortcuts\"",
    version: FORMAT_VERSION,
    max_bytes: MAX_FILE_BYTES,
    migrations: &MIGRATIONS,
};
```

e `versioned::parse(bytes, &FORMAT)` restituisce l'albero JSON della versione corrente, oppure un
`ParseFailure` che nomina il passo che ha rifiutato i byte; ogni file lo converte con
un'implementazione di `From` nel proprio errore (`WrongKind` di `ExchangeFileError` per i file di
scorciatoie e di tema, `NotDescription` per la descrizione, quando il file è di un altro formato). Il file di progetto tiene la sua lettura tipizzata veloce (ADR-0029)
e il file delle impostazioni la sua lettura tollerante (ADR-0050 DG6): dopo la versione leggono in
modo diverso, quindi con loro si condivide solo la lettura con limite.

**Un solo errore per i file importati ed esportati, uno per il salvataggio (quinta revisione del
codice, A1–A2).** I file di scorciatoie e di tema avevano ciascuno il proprio tipo d'errore con le
stesse sette varianti e gli stessi `Display`, `source` e `From<ParseFailure>`; ora condividono il
pubblico `orchestra_io::ExchangeFileError` (`src/exchange.rs`), il cui `WrongKind` sostituisce
`NotShortcuts` e `NotTheme`: l'applicazione sa già quale tipo di file ha chiesto e sceglie la
frase. Allo stesso modo le impostazioni avevano un loro `SaveError`, identico a quello del
progetto: l'unico `orchestra_io::SaveError` ora serve il progetto, le impostazioni e le copie di
recupero (il suo `Display` parla del "contenuto" invece che del "documento"). Entrambi i tipi
restano esaustivi (ADR-0034), così il `match` dell'interfaccia su di essi è controllato dal
compilatore.

**Le due tabelle delle cartelle.** La cartella delle impostazioni (`config_dir`) e quella delle
copie di recupero (`state_dir`) tengono ciascuna la propria tabella, una riga per sistema, così
resta in vista quale variabile legge ogni sistema (il motivo scritto in `state_dir` da F2.14b1).
Ora condividono la regola per una variabile, `absolute_var` (i valori non impostati, vuoti o
relativi sono ignorati), e i loro test condividono gli ambienti inventati
(`config_dir::test_env`).

Test: tre test unitari nuovi in `versioned.rs` (il rifiuto di ogni passo, la versione corrente letta
così com'è e una più vecchia migrata, la lettura con limite al suo limite), e tutti i test esistenti
dei cinque file e dei loro file golden, invariati.

#### Il comando di prova della tappa M1

La tappa M1 della scaletta ("il motore musicale senza interfaccia", F1.17) si verifica a mano con
un solo comando, un altro esempio del crate, uno strumento per sviluppatori:

```sh
cargo run -p orchestra-io --example m1 -- OUT_DIR
cargo run -p orchestra-io --example m1 -- OUT_DIR --heavy --notes
```

Esegue i cinque passi della tappa, nell'ordine, e si ferma con un errore al primo che non riesce:

1. **crea** la partitura di riferimento, il preset "full" di `orchestra-test-scores` (ritornelli,
   volte, salti, cambi di tempo graduali, dinamiche, un'orchestra vera); `--heavy` prende la
   dimensione pesante (1 000 battute, 28 strumenti) invece di quella normale (100 battute, 9
   strumenti);
2. la **salva** come `OUT_DIR/m1.orchestra`, con il salvataggio sicuro del file di progetto;
3. la **riapre** e controlla che sia identica in tre modi, gli stessi dei test di andata e ritorno:
   la stessa musica (`same_content`), la stessa descrizione con ID e contatori (`to_parts`), gli
   stessi byte quando la si salva di nuovo;
4. **stampa l'esecuzione srotolata** del documento *riaperto*, così quello che suona è davvero il
   file: una riga per battuta suonata (numero della battuta suonata e di quella scritta,
   passaggio, esecuzione della sua sezione, inizio in secondi, seguito da `~` dentro un cambio di
   tempo graduale, dove il tempo è un'approssimazione), poi le note suonate per strumento; con
   `--notes` anche ogni nota (battuta, inizio e fine esatti in semibrevi, secondi, altezza reale
   con C4 = 60, velocity a 7 bit);
5. **esporta** `OUT_DIR/m1.mid`, ogni strumento con un programma General MIDI ricavato dal nome, da
   ascoltare con qualunque lettore (FluidSynth con un soundfont General MIDI va bene).

La tabella dei programmi General MIDI è condivisa con `export_midi` in `examples/common/gm.rs`,
inclusa da tutti e due con `#[path]`: Cargo compila come esempio a sé ogni file messo direttamente
in `examples/`, quindi un file condiviso va in una sottocartella.

#### I temi dell'interfaccia

`orchestra-ui` ha il suo primo modulo, `theme` (passo F2.02a, ADR-0014 e ADR-0037). È il sistema
dei temi con cui l'interfaccia disegnerà, e arriva apposta prima del primo widget: se un widget
scrivesse anche una sola volta un colore letterale, trasformarlo in tema dopo vorrebbe dire
andarlo a cercare in tutto il codice. Non c'è ancora una finestra, né una dipendenza, né codice di
piattaforma: solo dati, una formula e i loro test.

**Token, non colori.** Un widget non dice mai "grigio"; dice "testo secondario" o "il bordo di un
controllo", e chiede al tema attivo di che colore è. Questi ruoli sono i *token*: 26 token di
colore (superfici, linee, testo, accento, controlli, selezione e focus, errore/avviso/conferma,
l'ombra, e da F2.21a1 la carta e l'inchiostro della partitura, `paper` e `ink`) e 6 token di forma in pixel logici (raggio degli angoli, spessore delle linee, spessore
dell'anello di focus, sfocatura e spostamento dell'ombra, e da F2.12a3a lo spessore della cornice di
una finestra di dialogo, `dialog-frame`). I token di colore sono elencati **una
volta sola**, in una macro di `token.rs`, che ne ricava l'enum pubblico `ColorToken`, i nomi stabili
(`surface-raised`, `on-accent`…) e una struttura privata con un campo per token. I temi inclusi
riempiono quella struttura con un letterale, quindi un tema che dimentica un token non compila.
Leggere un token è un `match` tradotto in una tabella di salto: O(1), nessuna allocazione, nessun
panic possibile.

```rust
let appearance = ThemeMode::System.resolve(system_preference); // None → dark (ADR-0037 T9)
let theme = BuiltInTheme::Studio.pair().instance(appearance);
let background = theme.color(ColorToken::Surface);
let corners = theme.shape().corner_radius; // logical pixels
```

**I colori.** `Color` sono quattro byte, sRGB con alfa non premoltiplicato, il formato di
`tiny-skia` e `softbuffer` e il `#rrggbbaa` che una persona scrive. `Color::rgb(0x1c1c1e)` si legge
come il `#1c1c1e` del CSS; `Color::over` compone un colore trasparente sopra uno opaco con
l'aritmetica intera, mescolando direttamente i valori sRGB come fanno i renderer, perché la
verifica del contrasto deve giudicare quello che lo schermo mostra davvero.

**Dieci coppie.** Ogni tema è una `ThemePair`, un `Theme` chiaro e uno scuro. Le dieci coppie
incluse (`BuiltInTheme`: `absolute`, `graphite`, `signal`, `parchment`, `slate`, `studio`, `forest`,
`lagoon`, `nocturne`, `snow`) vengono dalla pagina di confronto approvata dal proprietario il
2026-11-10 e vivono come costanti in `builtin.rs`, la loro unica fonte; Studio è quella
predefinita. L'impostazione dell'utente è una coppia più un `ThemeMode` (*Sistema*, il
predefinito, *Chiaro*, *Scuro*); quando il sistema non dice nulla, *Sistema* dà lo scuro, perché
Studio nasce scuro. Gli identificatori sono chiavi stabili per il file delle impostazioni (F2.12),
mai mostrate: i nomi visibili saranno testi Fluent.

**Temi personalizzati.** Un `CustomTheme` è una coppia di partenza più un elenco di `Override` per
ogni metà (un token di colore o di forma con un valore nuovo), applicati in ordine, così vince
l'ultimo. Salvare le differenze invece di una copia significa che i token aggiunti nelle versioni
future arrivano dalla coppia di partenza, senza migrazioni: la stessa idea degli scostamenti di
esecuzione di una nota. `resolve()` restituisce la coppia completa.

**Il contrasto.** `contrast_ratio` è la formula di WCAG 2.x (luminanza relativa dei canali
linearizzati, `(L1 + 0,05) / (L2 + 0,05)`), in `f64` perché è codice d'interfaccia e la potenza 2,4
non ha una forma esatta. `CONTRAST_PAIRS` elenca le 32 coppie che devono contrastare: le coppie di
testo vogliono 4,5:1, quelle grafiche (bordi dei controlli, l'accento come stato, l'anello di
focus) 3:1, e da F2.21a1 l'inchiostro della partitura sulla sua carta 7:1
(`ContrastKind::Notation`, il livello rafforzato di WCAG: le linee del rigo e i simboli piccoli sono
più sottili del testo); `border`, `text-disabled` e `shadow` sono esenti, come WCAG consente.
`Theme::contrast_failures()` restituisce in modo pigro ogni coppia che un'istanza non supera, senza
allocare: i test la usano per i temi inclusi, e l'editor dei temi (F2.12b) la userà per avvisare,
mai per rifiutare, quando un utente scende sotto le soglie.

```rust
for failure in custom.resolve().light.contrast_failures() {
    // e.g. text on surface = 2.31, needs 4.5
    println!("{} on {} = {:.2}", failure.pair.foreground.name(),
             failure.pair.background.name(), failure.ratio);
}
```

**Carta e inchiostro** (F2.21a1, scelta V6 di F2.21a). In ogni metà chiara la carta è bianca
(quella di Pergamena è calda, `#fdfbf6`) e l'inchiostro è il `text` della metà; in ogni metà scura
la carta è il `surface-raised` della metà (nero in Assoluto e Segnale, che non hanno grigi) e
l'inchiostro il suo `text`, come vuole ADR-0014 §4 per il modo scuro. L'editor dei temi le mostra
come ultime due righe, *Carta della partitura* e *Inchiostro della partitura*; i suoi avvisi di
leggibilità raccontano i problemi dell'inchiostro con le frasi del testo, perché fra 4,5:1 e 7:1
l'inchiostro "si legge, ma non abbastanza bene per chi vede poco".

**I test.** `tests/theme.rs`: tutte e venti le istanze superano tutte le 32 coppie (ogni fallimento
stampato in una volta); ogni token sta in una coppia oppure è esente, mai entrambe le cose; le
coppie sono distinte; i colori inclusi sono opachi tranne l'ombra; forme, nomi, identificatori,
predefiniti e risoluzione del modo corrispondono all'ADR; i temi personalizzati si risolvono
correttamente; la verifica è esatta sulla soglia (`#767676` sul bianco passa, `#777777` no); il
rapporto coincide con un oracolo scritto dal testo di WCAG (la soglia 0,03928 di WCAG 2.0, la
composizione in virgola mobile) su colori casuali. `tests/theme_no_alloc.rs` dimostra che leggere i
token, verificare il contrasto e risolvere un tema personalizzato non allocano mai. Sono stati
iniettati otto bug: sette presi, uno solo dopo aver aggiunto il test sulla soglia; l'ottavo (`<=`
invece di `<`) è equivalente, perché nessuna coppia a 8 bit dà esattamente 4,5.

Nessun benchmark: non c'è ancora un percorso caldo. Leggere un token è l'accesso a un campo, e un
tema personalizzato si risolve una volta sola, quando lo si sceglie.

#### I token del testo

Passo F2.07c (ADR-0044 TX11, scelta TD1), in `src/theme/text.rs`. Un'istanza di tema ora ha,
accanto ai colori e alle forme, una **tipografia**: quale famiglia dei font inclusi usa ogni ruolo
di testo, e la scala delle dimensioni. Due tipi di token sono del tema, una scelta è del widget:

- **Famiglie** (`FamilyToken`): `Ui` (Inter), `Numeric` (Inter con cifre tabulari, così contatori e
  numeri di battuta non si spostano), `Code` (JetBrains Mono), `Music` (Bravura). Un tema
  personalizzato può cambiarle, ma solo fra i valori `Family` dei font inclusi (ADR-0006).
- **Dimensioni** (`SizeToken`): caption 11, small 12, body 13, subheading 15, heading 18, title 22
  pixel logici, tenute fra `MIN_TEXT_SIZE` (6) e `MAX_TEXT_SIZE` (96).
- **Pesi** (`Weight`): regular, semibold, bold, scelti dal widget (un titolo è in grassetto con
  qualunque tema). Una famiglia senza quel peso usa il suo regular.

```rust
let style = theme.text_style(FamilyToken::Ui, SizeToken::Heading, Weight::Bold);
shaper.layout(&faces, &title, style, None, &mut layout)?;
```

Le dieci coppie incluse condividono `Typography::DEFAULT`: si distinguono per colori e forme, non
per le lettere. Un tema personalizzato le cambia con `Override::Family` e `Override::TextSize`, i cui
nomi stabili (`family-ui`, `size-body`…) sono quelli che salverà il file delle impostazioni di
F2.12. A differenza di un colore, un token del testo cambia glifi e posizioni, quindi cambiarlo vuol
dire impaginare di nuovo i testi e registrare di nuovo i loro segmenti (ADR-0044 TX9); a programma
aperto non lo fa ancora nessuno, lo farà l'editor dei temi di F2.12b. Test in
`tests/typography.rs`: i valori predefiniti di ogni coppia, i font e le feature di ogni stile, il
ripiego del peso, gli override (vince l'ultimo), l'intervallo delle dimensioni, ogni token nel suo
posto, i nomi stabili.

#### La densità

Passo F2.09a (ADR-0037, scelta WB10), in `src/theme/density.rs`. Un tema ha una `Density`,
**comoda** (la predefinita di ogni tema incluso) o **compatta**, che dà i valori di `Spacing` letti
dal layout e dai widget: il margine dentro un controllo (10 / 6), quattro spaziature (4, 8, 12, 16 /
2, 4, 8, 12) e l'altezza di un controllo (28 / 22), in pixel logici. Un tema personalizzato la cambia
con `Override::Density`. Come i token del testo, cambiarla rifà il layout (`Ui::set_theme`), non
solo il disegno. I valori sono una prima approvazione, da regolare sui pannelli veri.

#### La preferenza chiaro/scuro del sistema

Quando l'utente lascia il modo su *Sistema* (il predefinito), l'interfaccia deve sapere se il
sistema operativo preferisce il chiaro o lo scuro, e seguirlo mentre il programma è aperto
(ADR-0014 §5). Il passo F2.02b l'ha messo nel primo modulo di piattaforma di `orchestra-ui`,
`platform/appearance` (ADR-0038). L'altra metà c'era già nel sistema dei temi: `ThemeMode::resolve`
prende un `Option<Appearance>`, dove `None` vuol dire "il sistema non ha detto niente" e dà lo
scuro. Questo modulo produce quell'`Option` e i suoi cambi.

**Un trait, una funzione.** `SystemAppearanceSource` è l'unica porta; `observe_system()`, privata
del crate, avvia l'implementazione della piattaforma per cui il programma è compilato. L'unico a
chiamarla è il ciclo eventi della finestra (F2.04b): su Windows e macOS la sorgente funziona solo
dentro un ciclo in esecuzione, quindi una funzione pubblica "dammi la sorgente del sistema" lì
risponderebbe sempre "niente". `observe` prende una callback e restituisce un `AppearanceWatch`:

```rust
// In the window's event loop (`window/shell.rs`), the first time it resumes:
let SystemObservation { watch, feed } = observe_system(
    event_loop.system_theme().map(appearance_from_winit), // always None on Linux
    Box::new(move |value| {
        // At each real change, on any thread: hand it to the event loop.
        let _closed = proxy.send_event(ShellEvent::SystemAppearance(value));
    }),
);
self.theme.set_system(watch.current()); // None → dark (ADR-0037 T9)
```

`current()` è l'ultima risposta che il chiamante ha visto; `last_error()` dice perché il sistema
non ha risposto, per la diagnosi (`SystemAppearanceError`: bus irraggiungibile, lettura fallita,
tipo inatteso, numero sconosciuto, osservazione interrotta, tempo scaduto, thread non avviato).
Nessuno di questi errori è mai un guasto per l'utente: ognuno vuol dire solo "nessuna risposta",
quindi scuro.

**Linux: il portale del desktop.** Il portale XDG è un servizio D-Bus sul bus di sessione, anche
dentro Flatpak. Il file `portal.rs` ci parla con `zbus` 5.19, la stessa versione e le stesse
feature di AccessKit, così i due condivideranno una sola copia e un solo stack asincrono
(`async-io`, niente `tokio`). L'ordine conta: prima ci si iscrive al segnale `SettingChanged`, poi
si legge il valore con `ReadOne` (o con il vecchio `Read` sui portali di prima del 2023, che
avvolge il valore in una variante in più). Iscrivendosi prima, un cambio fra i due passi non può
andare perso: al massimo arriva due volte. Il portale risponde con un numero: 1 è scuro, 2 è
chiaro, e **0** ("nessuna preferenza") è **chiaro**, perché GNOME segnala come 0 il suo stile
chiaro predefinito (scelta del proprietario, ADR-0038 S4); ogni altro numero vale come nessuna
risposta. Tutto gira su un solo thread, `orchestra-appearance`, che fra un cambio e l'altro dorme
sul socket D-Bus: niente controlli periodici, niente CPU.

**Windows e macOS: winit, alimentato dal ciclo eventi.** Su quei sistemi `winit` legge già la
preferenza (il registro su Windows, `effectiveAppearance` su macOS) e ne segnala i cambi, senza
dipendenze in più e senza controlli periodici (ADR-0038 S3, passo F2.04b). Però risponde solo
dentro un ciclo eventi in esecuzione, e `winit` vive solo nel modulo `window` (ADR-0040 W1). Così
`fed.rs` contiene una sorgente che da sola non chiede nulla: `FedSource::new(initial)` restituisce
la sorgente e lo stesso `Reporter` che usa il thread del portale, e il ciclo eventi la alimenta:
`system_theme()` come valore iniziale, poi ogni `WindowEvent::ThemeChanged`. Le regole qui sotto
(ripetizioni scartate, niente dopo il rilascio) valgono quindi sulle tre piattaforme con un solo
pezzo di codice. Sugli altri sistemi (i BSD) `winit` dice `None` e non lo cambia mai, quindi la
sorgente alimentata dice semplicemente "nessuna risposta" per tutta la sessione, senza errori. Il
programma non chiama mai `Window::set_theme` con un valore fisso, perché su Windows e macOS
spegnerebbe `ThemeChanged`.

**Le regole, in un posto solo.** Il meccanismo a thread di `mod.rs` (`AppearanceWatch::spawn` e il
`Reporter` che riceve il thread della sorgente) applica quattro regole, così il codice di
piattaforma deve solo tradurre i messaggi del sistema:

1. l'avvio non aspetta mai più di **250 ms** la prima risposta (`FIRST_READ_TIMEOUT`; il budget
   dell'avvio è 3 s, e un portale assente può far aspettare D-Bus 25 s). Una risposta in ritardo
   arriva dopo attraverso la callback, come un cambio;
2. alla callback arrivano solo i **cambi veri**: sul desktop del proprietario il portale ha
   mandato ogni cambio tre volte, e le ripetizioni vengono scartate;
3. un errore diventa "nessuna risposta" e resta in `last_error`;
4. dopo che il watch è stato lasciato andare la callback non viene più chiamata, neanche una
   volta: vive dietro lo stesso lock che il reporter prende per chiamarla. Qui un lock è ammesso,
   perché non è il thread audio.

```rust
pub(crate) fn answer(&self, value: Option<Appearance>) {
    let mut state = self.shared.lock();
    if state.waiting {
        // The first answer, in time: it becomes the watch's initial value.
        state.waiting = false;
        state.delivered = value;
        self.shared.first_answer.notify_all();
    } else if state.delivered != value {
        // A real transition: repeats never reach the callback.
        state.delivered = value;
        if let Some(callback) = state.callback.as_mut() {
            callback(value);
        }
    }
}
```

**Test.** `platform/appearance/tests.rs` verifica le quattro regole su ogni piattaforma con
sorgenti finte *a copione*: il test manda comandi al thread della sorgente su un canale e aspetta
che ognuno sia eseguito, così l'ordine degli eventi è esatto e nessun test dipende dai tempi. Una
prima risposta in tempo, le ripetizioni, una risposta in ritardo, un `None` in ritardo, un errore
prima della prima risposta (che libera subito il chiamante), un errore durante l'osservazione, il
rilascio del watch, una callback che va in panic. Su Linux la decodifica è provata su valori D-Bus
costruiti a mano (i tre numeri, numeri sconosciuti, la variante in più del vecchio `Read`, troppi
livelli, tipi sbagliati). La sorgente alimentata di Windows e macOS è provata ovunque con un
`Reporter` alimentato a mano: il valore iniziale non è una callback, le ripetizioni sono scartate,
una risposta prima di `observe` aggiorna solo il valore, e dopo il rilascio non arriva nulla. Un
ultimo test apre la sorgente vera e controlla che non resti mai bloccata e non vada in panic, e
che ci sia un canale di alimentazione esattamente dove la sorgente è `winit`: nella CI non c'è un
bus di sessione, quindi su Linux la risposta è `None` con il suo motivo. La lettura vera richiede un desktop con il portale: il proprietario l'ha verificata
a mano il 2026-11-10 (valore iniziale e ogni cambio letti correttamente). Nessun benchmark: non c'è
un percorso caldo, solo una lettura all'avvio e un messaggio quando l'utente sposta un interruttore.

#### L'astrazione di disegno

Tutto ciò che l'interfaccia mostrerà, da un pulsante a una pagina di partitura, viene prima
descritto come una lista di **comandi** e solo dopo trasformato in pixel da un **backend** (passo
F2.03, ADR-0039). Il modulo è `draw` di `orchestra-ui`; l'unico file che conosce la libreria di
disegno è `draw/skia.rs`.

**Segmenti.** Una `DisplayList` è una sequenza di segmenti, disegnati in ordine (quelli dopo
sopra). Ogni pezzo dell'interfaccia registra il proprio segmento con un identificativo scelto da
lui (`SegmentId`); quando cambia, registra di nuovo quel segmento, e si danneggia solo l'area che
il segmento occupava prima e occupa ora. Gli altri segmenti non vengono né registrati di nuovo né
ridisegnati fuori dalle aree danneggiate.

```rust
let mut list = DisplayList::new();
list.record(SegmentId(1), |r| {
    let button = RoundedRect::new(Rect::new(10.0, 10.0, 110.0, 40.0), 6.0);
    r.fill_rounded_rect(button, ColorToken::Control);
    r.stroke_rounded_rect(button, StrokeStyle::new(1.0), ColorToken::ControlBorder);
});
let theme = BuiltInTheme::Studio.pair().instance(Appearance::Light);
let faces = orchestra_text::Faces::bundled()?;
let image = CpuRenderer::new(faces).render_to_image(&list, &theme, 120, 50, 1.0)?;
```

**Token, non colori.** Ogni pittura è un token del tema (`ColorToken`), con un'opacità in più
facoltativa. Il backend cerca il colore nel tema al momento di disegnare, quindi la stessa lista
si vede in ogni tema, un cambio di tema richiede solo di ridisegnare, e un colore scritto a mano
non può proprio entrare in un disegno. Gli unici pixel che non vengono dal tema sono le immagini.

**I comandi.** Rettangoli e rettangoli arrotondati, pieni o con il bordo; linee dritte; tracciati
(segmenti, curve di Bézier quadratiche e cubiche) riempiti con la regola non-zero o pari-dispari,
o con il bordo, con estremità e giunzioni; un'**ombra** (un rettangolo arrotondato sfocato);
un'**immagine** dell'archivio della lista, stirata in un rettangolo; ritagli (rettangolo o
rettangolo arrotondato) e trasformazioni (spostamento e scala uniforme), che si aprono e si
chiudono. Il testo arriva in F2.07. Le coordinate sono in pixel logici; il backend moltiplica per
il fattore di scala dello schermo.

**Ingombri e danni.** Il registratore calcola da sé l'ingombro di ogni comando, compreso quanto
sporgono un bordo o un'ombra, dopo le trasformazioni e i ritagli in corso; una forma ritagliata
via del tutto non viene neanche registrata. Il danno (`Damage`) è al massimo otto rettangoli: un
rettangolo che ne tocca un altro si unisce a lui, e quando ne servirebbe un nono si uniscono i due
la cui unione aggiunge meno area. Sta in un array di dimensione fissa, quindi aggiungere un danno
non alloca mai. Ogni segmento tiene i propri vettori, e la lista tiene le pile del registratore,
quindi anche registrare di nuovo un segmento della stessa dimensione non alloca.

**Il backend.** `CpuRenderer` implementa il trait `Renderer` con `tiny-skia`. Per ogni rettangolo
danneggiato (in pixel del dispositivo, arrotondato verso l'esterno, più un pixel per
l'anti-aliasing) disegna in un buffer di appoggio di quella dimensione, lo pulisce con il
`surface` del tema, ripete solo i segmenti e i comandi il cui ingombro lo tocca, e copia il
risultato nell'immagine. Quando il danno copre più di metà del fotogramma, disegna direttamente il
fotogramma intero. Il buffer di appoggio non è solo il rettangolo danneggiato: viene allargato fino
a contenere ogni comando e ritaglio che lo tocca (entro i bordi del fotogramma), e nell'immagine si
ricopia solo il rettangolo danneggiato. Il motivo l'ha trovato il proprietario in F2.04a:
`tiny-skia` sfuma i bordi di un tracciato in modo diverso quando il tracciato è tagliato dal bordo
dell'immagine in cui disegna, quindi una testa di nota tagliata da un buffer piccolo aveva pixel di
bordo sbagliati fino a 28 su 255. Allargato così, ogni tracciato viene disegnato esattamente come
nel fotogramma intero, spostato di pixel interi; un test muove un disco sopra teste di nota, un
ritaglio arrotondato e un pannello grande, e controlla a ogni passo che il ridisegno parziale sia
uguale al disegno completo. Allargano l'area solo i comandi i cui pixel dipendono dall'immagine in
cui si disegna: i tracciati sfumati (rettangoli arrotondati, tracciati, linee oblique o con le
estremità arrotondate), le immagini e i ritagli. Rettangoli e linee allineati, e le ombre, danno
gli stessi pixel in qualunque immagine, e un'ombra calcola solo i pixel che vengono ricopiati. La
prima versione allargava l'area per tutto, e l'ombra del pannello della finestra di prova faceva
costare 68 ms a ogni movimento del puntatore (il proprietario l'ha visto come un puntatore poco
reattivo); ora un movimento costa circa 0,5 ms. I bordi dritti vengono **allineati** ai pixel del dispositivo: una linea del
rigo da 1 px o il bordo di un widget cade su esattamente una fila di pixel, mai su due
semitrasparenti. Tracciati e angoli arrotondati restano con l'anti-aliasing.

**Cache delle ombre (F2.06b, ADR-0043).** Il passo F2.06b ha provato un backend `vello_cpu`
(ADR-0042) e ha scoperto che il confronto dello spike era stato falsato: il nostro renderer
ricalcolava ogni ombra pixel per pixel a ogni fotogramma, e quello era gran parte del costo di un
fotogramma intero (25,8 ms contro 11,1 ms senza ombra a 1080p, 83,5 contro 23,8 ms a 4K). Senza
quel costo `tiny-skia` andava veloce quanto `vello_cpu` con la precisione delle curve voluta dal
proprietario, quindi ADR-0043 tiene `tiny-skia` e mette in cache la **copertura** dell'ombra:
dipende solo da forma, raggio e sfocatura in pixel del dispositivo del fotogramma, quindi
`compute_shadow` la calcola una volta (si tengono fino a 32 ombre, si scarta la meno usata di
recente) e ogni fotogramma la miscela soltanto, riga per riga, con lo stesso unico arrotondamento
di prima. Strada facendo le regole di allineamento ai pixel sono passate in `draw/snap.rs`, pronte
per un eventuale backend futuro. Il codice segue K2 così com'è scritto:
`CachedShadow::coverage` è un `Vec<f32>` senza colore, miscelato nella pixmap (scalato dalla
maschera di ritaglio in vigore) con un solo arrotondamento a byte.

Miscelare ogni pixel dell'area in cache si è rivelato lento: sulla macchina di sviluppo un
fotogramma intero a 1080p con un dialogo di 1400 × 800 richiedeva 31,6 ms contro 3,8 ms senza la
sua ombra. Gran parte di quei pixel è l'**interno** dell'ombra, coperto del tutto e nascosto sotto
il pannello. Così la cache tiene anche `full`, il rettangolo dove la copertura è piena: `full_rect`
prende la forma ristretta di `3σ + raggio` (lì la finestra di ±3σ non esce mai dalla forma e non
tocca un angolo arrotondato) e controlla ogni suo pixel contro `FULL_COVERAGE` (1 − 0,25/255,
quindi trattarlo come 1 sposta un canale al massimo di un quarto di gradino). A copertura piena la
miscela di un canale dipende solo dal vecchio valore del pixel, quindi il fotogramma riempie quel
rettangolo da una tabella di 256 valori per canale (`full_cover_table`, `fill_full_cover`) e
miscela solo la fascia sfumata intorno (`blend_span`):

```rust
for (from, to, full_cover) in [
    (col0, inner0, false),
    (inner0, inner1, true),
    (inner1, col1, false),
] {
```

`blend_over` inoltre arrotonda con `(x + 0.5) as u8` invece di `round()`: sul target x86-64 di
base `round()` è una chiamata di libreria, quattro per pixel, e la conversione saturante fa anche
da limite a 0–255. Misurato dopo: 7,3 ms per il fotogramma col dialogo e 3,8 ms per un menu di
240 × 320 (3,3 ms senza la sua ombra); il benchmark `draw_shadowed_panel_frame` è sceso da 92,3 M a
17,7 M istruzioni. L'alternativa di tenere l'ombra già colorata e farla
comporre a `tiny-skia` (13,0 ms per il dialogo, 1,57 gradini dalla formula perché arrotonda due
volte) è stata scartata. Il test `large_shadows_fill_their_full_part_exactly` confronta con la
formula un'ombra grande e traslucida, con e senza un ritaglio che la attraversa, e verifica che il
rettangolo pieno sia usato davvero; trova sia un rettangolo pieno troppo grande sia una tabella
sbagliata.

**Ombre.** `tiny-skia` non sa sfocare, quindi `draw/shadow.rs` calcola per ogni pixel la copertura
di un rettangolo arrotondato sfocato. In orizzontale l'integrale è esatto (due `erf` sulla riga,
accorciata dal cerchio dell'angolo); in verticale usa dodici campioni su ±3σ, divisi per la parte
della gaussiana dentro ±3σ, così l'interno di un'ombra è coperto del tutto. Un rettangolo senza
angoli arrotondati è esatto nelle due direzioni (un prodotto di due differenze di `erf`), e lo è
ogni punto di un rettangolo arrotondato la cui finestra di ±3σ non arriva a un angolo arrotondato:
si campionano solo quattro quadrati agli angoli, quindi un'ombra grande costa quattro `erf` per
pixel quasi ovunque (il fotogramma 960 × 600 della finestra di prova è passato da circa 65 ms a
16 ms). I dodici campioni sono stati scelti misurando contro un'integrazione a forza bruta: con
quattro gli errori arrivavano a 3,5 gradini di colore a 8 bit vicino agli angoli, con dodici al
massimo 0,84.

**Senza finestra.** `CpuRenderer::render_to_image` disegna una lista in un'immagine RGBA in memoria
(il tipo `Image`, alfa premoltiplicata), senza finestra e senza display. `Image::encode_png` la
trasforma in un file PNG in memoria (F2.05, ADR-0041): il codificatore di `tiny-skia` stesso, con la
feature `png-format`, divide ogni colore per l'alfa (il PNG vuole l'alfa non premoltiplicata) e
comprime le righe. Un'immagine opaca torna identica byte per byte quando la si decodifica; un pixel
semitrasparente può differire di un'unità, cosa che a nessuno screenshot capita (sono tutti
opachi). Un errore è la nuova variante `DrawError::PngEncoding`.

**Test.** `tests/draw.rs` (28 test) controlla i pixel in modo esatto dove il risultato è esatto per
costruzione: rettangoli e linee allineati (spessori pari e dispari, estremità piatte e quadrate),
linee sottilissime che non spariscono mai, il fattore di scala, i token di due temi, l'opacità,
l'ordine dei segmenti, il danno dopo una nuova registrazione e una rimozione, il ridisegno delle
sole aree danneggiate (un pixel segnaposto fuori dal danno sopravvive), la regola di metà
fotogramma, i ritagli annidati, le trasformazioni chiuse da sole, gli ingombri con bordo e ombra,
le ombre (scure dentro, simmetriche, sfumate), le immagini, gli errori, l'andata e ritorno in PNG, una scena fitta ridisegnata in parte e più volte, l'area
delle teste di nota piccole. Un test di unità in `skia.rs` tiene le ombre entro un gradino dalla
formula, calcolate e prese dalla cache. Due controlli non dipendono
dalla logica del codice: l'area di un cerchio con anti-aliasing è π·r² entro lo 0,5 %, e disegnare
una scena con tutti i comandi solo attraverso i suoi danni dà la stessa immagine che disegnarla
intera. `tests/draw_no_alloc.rs` dimostra che registrare di nuovo e calcolare i danni non allocano
mai. Sei errori iniettati sono stati colti (uno solo dopo aver rafforzato il test
sull'allineamento).

**Benchmark** (`benches/draw.rs`, conteggio di istruzioni): la scena di riferimento della Fase 0,
10 righi × 20 battute a 1920 × 1080, un segmento per battuta, con i 2000 simboli come tracciati
riempiti perché i glifi arrivano in F2.07.

| Caso | Istruzioni | Con la regola di F1.16c | Budget |
|---|---|---|---|
| `record_scene` | 2,7 M | ~2,7 ms | — |
| `draw_full_frame` | 84,6 M | ~85 ms | ≤ 33 M (30 fps in software) |
| `edit_one_note` | 0,61 M | ~0,6 ms | una piccola parte di 50 ms |

Modificare costa poco, come vogliono i segmenti. Prima della correzione di F2.04a costava 0,55 M:
allargare il buffer di appoggio alle teste di nota intere che taglia aggiunge circa il 10 %, il
prezzo dei pixel esatti. Un fotogramma intero supera il suo budget: l'86 %
è il riempimento delle 2000 teste di nota come tracciati con anti-aliasing, circa 36 000 istruzioni
l'una. I glifi disegnati da una cache in F2.07 sostituiscono proprio quella parte (lo spike di
ADR-0012 misurava 243 ms senza cache dei glifi e 28,8 ms con la cache), quindi il budget del
fotogramma intero si rimisura lì e in F2.23.

**Da F2.07c** la scena di riferimento ha le teste di nota come glifi di Bravura presi dalla cache
(una sequenza di glifi per battuta, con il riquadro proprio della testa di nota,
`Faces::glyph_box`), i dieci nomi degli strumenti e i numeri di battuta, e i casi si chiamano
`*_glyphs`:

| Caso | Istruzioni | Con la regola di F1.16c | Budget |
|---|---|---|---|
| `record_scene_glyphs` | 1,21 M | ~1,2 ms | — |
| `draw_full_frame_glyphs` | 17,13 M | ~17 ms | ≤ 33 M con la registrazione: 18,3 M |
| `edit_one_note_glyphs` | 0,25 M | ~0,25 ms | una piccola parte di 50 ms |

Il budget di ADR-0039 D10 è rispettato con margine. Con il riquadro del font invece di quello della
testa di nota, una modifica costava 1,77 M: il riquadro di Bravura è largo 2,75 em e alto 3,9 em,
quindi i limiti di ogni battuta coprivano quelle vicine e i righi sopra e sotto.

#### Il testo nella lista di disegno: sequenze di glifi e cache dei glifi

Passo F2.07b, parte 2 (ADR-0044 TX6–TX9, scelte TC1–TC10). Il testo arriva sullo schermo in due
passi: `orchestra-text` ne fa una volta lo shaping in un `TextLayout` (vedi quel crate), e il
registratore copia i glifi del layout nel segmento come **sequenza di glifi** (glyph run), un nuovo
comando della lista. I simboli piazzati uno a uno (le teste di nota di una battuta) fanno la stessa
strada senza shaping:

```rust
list.record(SegmentId(1), |r| {
    r.text(&layout, Point::new(20.0, 30.0), ColorToken::Text);
    r.glyphs(
        FaceId::Bravura,
        32.0,
        faces.bounds(FaceId::Bravura, 32.0)?,
        [(notehead, Point::new(40.0, 90.0))],
        ColorToken::Text,
    );
});
```

**Registrazione** (`draw/list.rs`, `draw/command.rs`). Ogni segmento ha un archivio di glifi
accanto all'archivio dei tracciati: un unico vettore di glifo e posizione per tutte le sue sequenze,
svuotato e riempito a ogni registrazione, così registrare testo non alloca dopo che è cresciuto
(testato). I limiti di una sequenza vengono dal layout (`TextLayout::bounds`: le origini dei glifi
allargate dal riquadro del font) oppure, per `glyphs`, dal riquadro che passa il chiamante, perché il
registratore non ha i font. Un layout vuoto, una dimensione non finita o non positiva, o nessun
glifo non registrano nulla.

**Disegno** (`draw/skia.rs`, `draw/glyph_cache.rs`). Il renderer ora possiede una copia dei font,
`CpuRenderer::new(faces)` (la copia è un contatore di riferimenti), e legge il profilo di un glifo
che non ha ancora visto. Per ogni glifo calcola l'origine in pixel del dispositivo del fotogramma, la
arrotonda al quarto di pixel in orizzontale e al pixel intero in verticale (TX7), e chiede alla cache
la maschera di (font, glifo, dimensione in 1/64 di pixel, quarto). Se manca, il profilo, spostato del
quarto, diventa un tracciato `tiny-skia` riempito con antialiasing in una maschera grande quanto
basta; se c'è, basta una ricerca in una tabella hash con una piccola funzione di hash nostra. La
maschera si fonde poi pixel per pixel con il colore e con il clip in vigore, arrotondando una volta
per canale come per le ombre; i pixel a copertura piena di un colore opaco si copiano direttamente,
con gli stessi byte. L'arrotondamento si fa nelle coordinate del **fotogramma**: una regione parziale
comincia a un pixel intero, quindi un glifo ha gli stessi pixel in un ridisegno parziale e in un
fotogramma intero (testato byte per byte).

La cache contiene al massimo 8 MB. Quando una maschera nuova li supererebbe, se ne vanno in blocco
quelle usate meno di recente, fino a tre quarti del limite, così lo sgombero (un ordinamento) resta
raro. Un glifo la cui maschera supererebbe 256 × 256 pixel del dispositivo (uno zoom forte) non va in
cache ma si riempie come tracciato ogni volta; se succeda dipende dalla scala, sconosciuta quando si
registra, quindi una sequenza di glifi conta sempre come forma da ridisegnare intera in una regione
parziale (`needs_whole_shape`), cosa esatta e, per il testo, poco costosa. `glyph_cache.rs` non sa
nulla di `tiny-skia`: il renderer gli passa la funzione che rasterizza, così `skia.rs` resta l'unico
file che conosce la libreria.

**La finestra** riceve i font attraverso `WindowOptions::faces`: l'applicazione li analizza una
volta e ne tiene una copia per impaginare i suoi testi con gli stessi font.

**Contrasto del testo (TX6).** Una tabella di 256 voci trasforma la copertura di un pixel di glifo
nella copertura usata per la fusione, `c^(1/γ)` con γ = `TEXT_CONTRAST` = 1,45, scelto a occhio dal
proprietario fra tre varianti (1, 1,2, 1,45): un pixel coperto a metà da un tratto si fonde al 62%
invece che al 50%, così il testo piccolo resta deciso sui fondi scuri.

**Test** (`tests/text.rs`, `tests/draw_no_alloc.rs`, i test unitari di `glyph_cache.rs`): inchiostro
solo dentro i limiti della sequenza e il colore del testo nel pixel più scuro; 200 etichette
ridisegnate dalla cache con gli stessi byte di un renderer nuovo; un quarto di pixel in orizzontale
cambia la maschera, mezzo pixel in verticale non sposta la linea di base; ridisegni parziali uguali
ai fotogrammi interi, con glifi dalla cache e con chiavi di violino troppo grandi per essa (un disco
che si muove sopra di loro a scala 4×); clip; un cambio di tema che ricolora la stessa copertura; la
scala della finestra e le trasformazioni di scala; glifi liberi disegnati come il testo;
l'inchiostro di un glifo dove sta il suo profilo; i limiti registrati; nessuna allocazione
registrando di nuovo e disegnando dalla cache calda; il limite della cache e l'ordine dello sgombero.
Dodici difetti iniettati: undici presi subito (tre dopo i test scritti apposta); il dodicesimo,
ignorare la tabella del contrasto, era equivalente finché γ valeva 1 e, ora che γ vale 1,45, lo
prende un test unitario della fusione.

**Benchmark** (`benches/draw.rs`): un fotogramma 1920 × 1080 con 200 etichette (circa 6 600 glifi)
costa ≈ 15,5 M istruzioni con la cache calda e ≈ 20,2 M quando il primo fotogramma la riempie; la
maggior parte è la fusione, circa 25 istruzioni per pixel di glifo. Il budget si verifica sulla scena
di riferimento in F2.07c.

#### Il nucleo dei widget

Passo F2.09a (ADR-0045, scelte WB1–WB11), in `src/widget/`. L'interfaccia è un **albero ritenuto
di widget**: oggetti che vivono fra un fotogramma e l'altro con il loro stato, il loro rettangolo e
il loro segmento della lista di disegno. L'applicazione tiene una `Ui<M>` per finestra, dove `M` è
il suo tipo di messaggio:

```rust
let mut ui = Ui::new(Flex::column(Space::M, Space::L), &theme, faces.clone());
let row = ui.add(ui.root(), Flex::row(Space::S, Space::None), LayoutProps::default())?;
let ok = ui.add(row, my_button, LayoutProps::default().width(Length::Fill(1.0)))?;
ui.layout(window_bounds, &mut list);      // on every size change
ui.input(&event, &mut list);              // for every input event
for message in ui.take_messages() { /* turn it into commands on the model */ }
```

**L'arena** (`tree.rs`). I widget stanno in un vettore di posti: il widget in una `Box`, il genitore
e i figli, le regole di layout, il rettangolo, la cache dell'ultima misura e due segni ("rifammi il
layout", "registrami di nuovo"). Un `WidgetId` viene da un contatore e non si riusa mai, quindi un
ID vecchio non può raggiungere un altro widget; è anche il `SegmentId` del widget. Per misurare un
contenitore, che deve misurare i figli nella stessa arena, l'albero toglie il widget dal suo posto,
lo chiama con un contesto che prende in prestito l'arena e lo rimette a posto: niente contatori di
riferimenti, niente mutabilità interna. Un widget implementa `Widget<M>`: `measure`, `arrange`,
`record`, `event`, `focusable`.

**Layout** (`layout.rs`). Due passate: la misura (i vincoli scendono, le dimensioni salgono) e la
disposizione (i rettangoli scendono). Ogni figlio ha una regola per larghezza e altezza, `Fixed`,
`Content` o `Fill(peso)`, e un allineamento. Contenitori: `Flex` (una riga o una colonna, con
spaziatura e margine interno), `Stack` (figli uno sopra l'altro) e `Grid` (tracce fisse, a
contenuto e a riempimento, ogni figlio nella sua cella). Le spaziature sono valori `Space` che
seguono la densità del tema. Il layout è **incrementale**: una modifica segna il widget e i suoi
antenati; il fotogramma successivo misura di nuovo solo quei percorsi, gli altri rispondono dalla
cache quando i vincoli sono gli stessi (i fratelli successivi in una riga si rimisurano quando
cambia lo spazio rimasto per loro), e la disposizione salta i sottoalberi il cui rettangolo non è
cambiato.

**Instradamento** (`ui.rs`). Gli eventi del puntatore vanno al widget più in alto sotto il
puntatore e **risalgono** ai suoi antenati finché uno li gestisce (precisazione WB7 del
proprietario: il puntatore risale come la tastiera e la rotella). Un widget che gestisce una
pressione **cattura** il puntatore fino al rilascio. Ingresso e uscita si generano quando cambia il
widget sotto il puntatore. La tastiera va al widget con il focus e risale; un Tab non gestito sposta
il focus nell'ordine dell'albero (Maiusc+Tab all'indietro, ricominciando dall'altro capo); una
pressione dà il focus al primo widget che lo accetta, dal bersaglio in su. Uno **strato modale**
(`open_modal`) tiene il focus dentro di sé e blocca il puntatore fuori (precisazione WB9); chiuderlo
restituisce il focus. L'instradamento non alloca. Un fotogramma rifà il layout dove serve e
registra di nuovo, nell'ordine dell'albero, i widget segnati, così un fratello successivo è disegnato
sopra uno precedente.

**Test** (`tests/widgets.rs`, `tests/widgets_no_alloc.rs`): ogni contenitore e regola di dimensione,
il layout incrementale contato misura per misura, segmenti e aree danneggiate, il bersaglio più in
alto, la risalita fino a un genitore che gestisce, la cattura durante un trascinamento, il passaggio
del puntatore, il focus con il clic e con Tab, un Tab gestito, la trappola modale e il focus
restituito, la rimozione di un sottoalbero, la densità, la rotella, l'ordine di disegno, e nessuna
allocazione nell'instradamento. Quattordici difetti iniettati: tutti presi, uno dopo un test scritto
apposta (l'ordine di disegno). **Benchmark** (`benches/widgets.rs`, 200 foglie in 40 righe, disegno
compreso): primo fotogramma 3,4 M istruzioni, un clic **63 000**, una foglia che cresce 116 000, un
cambio di densità che rifà tutto il layout 0,86 M. L'obiettivo di ADR-0045 è 0,5 M per evento.

#### Accessibilità, etichette e pulsanti

Passo F2.09b (ADR-0045 WA5, scelte WC1–WC10), in `src/widget/access.rs`, `label.rs`, `button.rs` e
nella finestra. **AccessKit** (`accesskit` 0.25.2, `accesskit_winit` 0.34.2) entra nel workspace
qui, solo in `orchestra-ui`.

**I widget si descrivono con tipi nostri.** Un widget risponde con un `AccessRole` (gruppo,
etichetta, pulsante, casella, interruttore, cursore) e riempie un `AccessInfo` (nome,
acceso/spento, valore, disabilitato, attivabile); `access.rs` è l'unico file che costruisce i nodi
di AccessKit, come `orchestra-text` tiene `skrifa` fuori dall'interfaccia, così un aggiornamento di
AccessKit tocca un file solo. L'albero ha un nodo finestra (ID 0, con il titolo della finestra come
nome, `Ui::set_title`) il cui figlio è la radice dei widget, poi un nodo per widget con ruolo,
limiti e figli.

**Aggiornamenti incrementali.** `Ui::take_access_update()` dà l'albero intero la prima volta (o
dopo `Ui::reset_access`, quando si collega una tecnologia assistiva), poi solo i nodi dei widget
registrati di nuovo o spostati, e dei genitori i cui figli sono cambiati, sempre con il focus. Le
azioni tornano con `Ui::access_action`: un clic diventa `WidgetEvent::Activate` per il bersaglio, una
richiesta di focus sposta il focus.

**La finestra.** `WindowApp` riceve `access_update(full)` e `access_action(action, list)`, con
valori predefiniti (un albero con la sola finestra, nessuna azione). La shell crea l'adapter nel
punto di preparazione di ADR-0040 W7 (va in panico se la finestra è già stata mostrata), con le sue
richieste che arrivano dal nostro `EventLoopProxy` (`ShellEvent::Access`); gli passa ogni evento
della finestra, manda l'albero intero quando viene chiesto e, dopo ogni evento che danneggia la
lista, manda le modifiche, solo se una tecnologia assistiva è in ascolto. Questa parte non si può
provare nella sandbox (niente schermo): il proprietario la verifica con Orca quando la finestra avrà
widget veri (F2.09c).

**Etichetta.** Testo già tradotto dall'applicazione, nei token del testo del tema (famiglia,
dimensione, peso), `text` o `text-muted`, che può andare a capo alla larghezza del genitore. Si
impagina di nuovo solo quando cambiano il testo, la larghezza di a capo o i token del testo del
tema (un contatore di generazione del testo che `Ui::set_theme` fa avanzare). L'interfaccia possiede
i font e uno shaper (`Ui::new(root, &theme, faces)`), raggiunti dai widget con
`LayoutCx::lay_out_text`.

**Pulsante.** `Button::new(testo, messaggio)`, normale o principale (accento). Altezza
`control-height`, margine `control-padding`, raggio e anello di focus dai token di forma (ora in
`RecordCx`). Una pressione cattura il puntatore e lo mostra premuto; il rilascio lo attiva solo
sopra il pulsante; Invio o Spazio lo attivano quando ha il focus; anche il clic di AccessKit. Se
disabilitato non gestisce nulla, non prende il focus e usa `text-disabled`.

```rust
let ok = ui.add(row, Button::new(localizer.format("dialog-ok", None)?, Msg::Ok)
    .kind(ButtonKind::Primary), LayoutProps::default())?;
```

**Test** (`tests/controls.rs`, 12 casi): dimensione dell'etichetta, a capo, testo nuovo, token del
testo nuovi; dimensione del pulsante, clic, annullamento trascinando fuori, Invio e Spazio,
disabilitato, l'aspetto normale, premuto e principale, l'anello di focus; l'albero accessibile
intero, gli aggiornamenti incrementali (niente, un focus, un pulsante disabilitato, un azzeramento),
i figli in ordine e un'aggiunta che rimanda il genitore, il clic e il focus di AccessKit.
Quattordici difetti iniettati, tutti presi (due dopo il test scritto apposta).

**Benchmark** (`benches/widgets.rs`, gruppo `controls`: 40 righe con un'etichetta e quattro
pulsanti): primo fotogramma con l'albero accessibile intero 63,3 M istruzioni; l'albero intero di
nuovo 0,34 M; un clic su un pulsante (il puntatore che entra, la pressione, il rilascio, tre
ridisegni del pulsante e l'aggiornamento accessibile) **2,7 M**, circa 0,9 M per ridisegno, quasi
tutto in `tiny-skia` che riempie e traccia il rettangolo arrotondato con antialiasing. È sopra
l'obiettivo di 0,5 M per evento di ADR-0045; il proprietario ha scelto di mettere in cache le forme (qui sotto).

**La cache delle forme** (F2.09b2, scelta del proprietario dopo la misura). I rettangoli
arrotondati con antialiasing, riempiti o con bordo, si disegnano da una seconda cache di maschere
(`MaskCache<ShapeKey>`, 4 MB, lo stesso codice della cache dei glifi reso generico sulla chiave):
la chiave è dimensione, raggio e spessore del bordo in pixel del dispositivo, il tipo di giunzione
del bordo e la fase sub-pixel dell'angolo, come bit esatti di `f32`, e la maschera si rasterizza solo
da quei numeri (un bordo trasformato da `tiny-skia` in un contorno da riempire), così due forme con
la stessa chiave hanno sempre gli stessi pixel. Le forme più larghe o più alte di 512 pixel del
dispositivo (un pannello grande a una scala alta) si riempiono ancora come tracciati. Ogni controllo
è un rettangolo arrotondato, e riempirlo come tracciato era la maggior parte di un ridisegno: un clic
su un pulsante vero è passato da 2,7 M a **1,12 M istruzioni** per i suoi tre ridisegni, circa 0,37 M
l'uno, dentro lo 0,5 M di ADR-0045; il fotogramma del pannello con l'ombra è migliorato del 2%.
`tests/draw.rs` confronta le forme dalla cache con `tiny-skia` che le disegna direttamente, in
posizioni frazionarie e a tre scale (entro 3 passi su 255, salvo pochi pixel d'angolo dei bordi
curvi, il cui contorno `tiny-skia` suddivide in modo leggermente diverso con altre coordinate
assolute) e verifica la clip; sette difetti iniettati, tutti presi (uno dopo il test sulla clip
scritto apposta).

#### Cosa condividono i controlli: test di contenimento, bordi interni, clic

Quarta revisione del codice (2026-12-01, punti A1–A4, approvati dal proprietario), in
`orchestra-ui`: `src/draw/geometry.rs`, `src/widget/look.rs`, `src/widget/click.rs` (nuovo) e i
widget che ne avevano copie proprie. Sullo schermo non cambia nulla; quattro pezzi di codice che
ogni controllo ripeteva ora stanno ciascuno in un posto solo.

**Un solo test di contenimento: `Rect::contains`.** Sette widget (pulsante, menu a tendina, pulsanti
della finestra, campo di testo, area scorrevole, divisore, e il test di contenimento
dell'interfaccia stessa in `ui.rs`) avevano una funzione privata con la stessa riga, e
l'interruttore la scriveva in linea. Ora è un metodo del rettangolo: i bordi sinistro e superiore
sono dentro, quelli destro e inferiore fuori, così due rettangoli che si toccano non contengono mai
entrambi un punto. Il selettore di colore tiene di proposito il suo test con tutti i bordi inclusi
(una pressione sull'ultimo pixel del quadrato lo sceglie ancora). I pulsanti campione dell'editor
dei temi usavano i bordi inclusi per i clic; ora seguono la regola di ogni altro pulsante.

**Un solo bordo interno: `look::inner_border`.** Nove controlli e pannelli (pulsanti, campi, menu a
tendina, la cattura delle scorciatoie, campioni, menu, suggerimenti, dialoghi) disegnavano la
cornice con la stessa formula: un rettangolo arrotondato ristretto di metà dello spessore della
linea, con il raggio ristretto anche lui, così il lato esterno della linea cade esattamente sul
bordo. Ognuno ora chiama

```rust
pub(crate) fn inner_border(
    recorder: &mut Recorder<'_>,
    rect: Rect,
    radius: f32,
    width: f32,
    token: ColorToken,
)
```

accanto a `look::focus_ring`, con il proprio spessore (quello della linea, o della cornice dei
dialoghi) e il proprio token.

**Una sola regola del clic: `Clickable`.** Pulsanti, pulsanti della finestra nella barra del
titolo, caselle di spunta e interruttori, e pulsanti campione ripetevano gli stessi rami del
`match`: il passaggio del puntatore entrando e uscendo, la pressione che arma, il rilascio che
clicca solo sul controllo (trascinare fuori annulla). Il nuovo modulo `click.rs` tiene questa
macchina a stati in un piccolo valore, `Clickable` (due flag, nessuna allocazione), che ogni
widget interroga per primo:

```rust
let looks = Looks { hover: true, press: true };
match self.click.pointer(cx, event, looks) {
    Click::Clicked => {
        self.activate(cx);
        return Handled::Yes;
    }
    Click::Handled => return Handled::Yes,
    Click::NotMine => {}
}
```

`Looks` dice quali stati si vedono, così solo quelli chiedono un nuovo disegno: un interruttore
premuto è uguale a uno sotto il puntatore, quindi la sua pressione non registra nulla, come prima;
un campione non mostra né l'uno né l'altro. Cosa fa un clic (mandare un messaggio, chiedere alla
finestra, cambiare l'interruttore) e i tasti restano in ogni widget. Il menu a tendina non è fra
questi: si apre alla pressione, come i menu. Un widget contenitore è stato scartato: aggiungerebbe
un livello all'albero dei widget e a quello dell'accessibilità per ogni pulsante.

**Campioni.** `Swatch` e `SwatchButton` condividono `measure_square` e `draw_square` invece di due
copie della loro misura e del loro disegno.

Test: tutte le suite di `orchestra-ui` e `orchestra-app`, invariate (pixel, clic, tasti,
accessibilità); il controllo dei benchmark della pull request confronta i conteggi di istruzioni
con `main`.

#### Caselle, interruttori e cursori; l'anteprima Riproduzione

Passo F2.09c (scelte WD1–WD8), in `src/widget/toggle.rs`, `slider.rs`, `look.rs` e nel `demo.rs`
dell'applicazione.

**Casella e interruttore** sono un solo tipo, `Toggle` (`Toggle::checkbox`, `Toggle::switch`), con
la loro etichetta dentro il controllo: un clic in qualunque punto lo cambia, un rilascio fuori
annulla, Spazio e il clic di AccessKit lo cambiano quando ha il focus. Ogni cambio manda il messaggio
che l'applicazione costruisce dal nuovo stato (`fn(bool) -> M`); l'impostazione è dell'applicazione,
che può mostrare un altro stato con `set_on`. Una casella è un quadrato di 4/7 dell'altezza del
controllo (`accent` con il segno di spunta `on-accent` quando è accesa); un interruttore è una
pillola larga il doppio con un pomello (acceso: `accent`, pomello a destra). L'anello di focus
(`look.rs`, condiviso con i pulsanti) circonda il quadrato o la traccia.

**Cursore**: un valore da un minimo a un massimo con un passo, sempre sulla griglia e
nell'intervallo. Una pressione porta il valore sotto il puntatore e lo cattura; il trascinamento
segue il puntatore anche fuori dal cursore; le frecce muovono di un passo (del passo grosso da F2.09c2, sotto), Pagina su/giù di dieci,
Inizio/Fine agli estremi; funzionano anche aumenta, diminuisci e imposta valore di AccessKit (nuovi
`WidgetEvent::Increment`, `Decrement`, `SetValue`, e `AccessInfo::range`). Un cursore non ha testo
suo, quindi `labelled(nome)` gli dà il nome dell'etichetta accanto, che il lettore di schermo
annuncia. Ogni cambio manda `fn(f64) -> M`. Due dettagli tengono economico il trascinamento: la
parte colorata della traccia è un'estremità arrotondata fissa più un rettangolo semplice (un
rettangolo arrotondato di larghezza variabile sarebbe una forma nuova per la cache a ogni
movimento), e il pomello si posa sui quarti di pixel (le sue poche posizioni restano in cache): un
movimento di trascinamento costa **0,22 M istruzioni** con il disegno e l'aggiornamento accessibile
(prima 0,55 M).

**L'anteprima Riproduzione.** La finestra dimostrativa ora è fatta di widget veri: il titolo
*Playback*, la casella *Metronome*, l'interruttore *Count-in*, il cursore *Metronome volume* (con il
nome per le tecnologie assistive), i pulsanti *Restore defaults* e *OK*, e il rigo con le teste di
nota di Bravura come widget a sé (`StaffPreview`). Ogni testo viene dai cataloghi (`DemoTexts`): i
sei messaggi nuovi e le loro voci di glossario (riproduzione, metronomo, conteggio iniziale, volume,
ripristina predefiniti, OK) sono stati cercati nei cataloghi dell'interfaccia di MuseScore e Ardour
e nei manuali di Logic e Cubase, e approvati dal proprietario; conteggio iniziale è segnato da far
rivedere a musicisti madrelingua (le fonti non concordano in tedesco e spagnolo). *Restore defaults*
riporta i controlli ai valori iniziali: l'applicazione cambia i widget con `widget_mut` e
`request_record`.

```rust
let volume = ui.add(
    volume_row,
    Slider::new(0.0, 100.0, 1.0, DEFAULT_VOLUME, DemoMessage::Volume).labelled(texts.volume.clone()),
    content.width(Length::Fill(1.0)),
)?;
```

**Test**: `tests/controls.rs` (casella con l'etichetta, Spazio e AccessKit; aspetto
dell'interruttore; disabilitato; annullamento trascinando fuori; trascinamento, griglia e limiti del
cursore; tastiera e azioni di valore di AccessKit; ruoli, nomi, valori e intervalli dei nodi) e
`crates/app/tests/demo.rs` (ogni controllo con un nome nell'albero accessibile; *Restore defaults*).
Quattordici difetti iniettati, tutti presi (uno dopo il test sull'annullamento scritto apposta). La
parte di AccessKit nella finestra la verifica il proprietario con Orca.

#### Convenzioni dei controlli di valore: rotella, doppio clic, regolazione fine

Passo F2.09c2 (ADR-0046, scelte WE1–WE7), chiesto dal proprietario per **ogni** cursore e manopola
del programma: in `src/widget/slider.rs`, `src/widget/ui.rs`, `src/widget/tree.rs` e
`src/window/input.rs`.

- **Rotella** (V2): con il puntatore sopra un cursore, senza bisogno del fuoco, ogni scatto muove
  del *passo grosso*, il 2% dell'intervallo arrotondato a passi interi (almeno uno). I pixel di un
  touchpad valgono 40 per scatto e il resto si conserva; girando nell'altro verso si azzera. Il
  cursore tiene la rotella anche agli estremi, così l'area intorno non scorre mai sotto di lui,
  tranne con **Maiusc**: Maiusc+rotella risale all'area di scorrimento (V5).
- **Regolazione fine** (V3): con il modificatore primario (Ctrl, ⌘ su macOS) uno scatto o una
  freccia muovono di un passo, e il trascinamento va dieci volte più piano senza saltare al
  puntatore alla pressione. Il trascinamento è relativo a un'ancora; premere o rilasciare il
  modificatore a metà lo riancora all'ultima posizione e al valore raggiunto, così il valore non
  salta mai.
- **Doppio clic** (V4): torna al valore predefinito, quello iniziale o quello dato con
  `default_value`. La seconda pressione non avvia un trascinamento.
- **Tastiera** (V6): le frecce ora muovono del passo grosso (di un passo con il modificatore);
  Pagina su/giù dieci passi, Inizio/Fine agli estremi, come prima.

Due pezzi del toolkit lo rendono possibile. La finestra conta i clic con un `ClickCounter` (stesso
pulsante, entro 400 ms e 4 pixel logici) e ogni evento `PointerButton` porta `clicks` (il rilascio
porta il conteggio della sua pressione). L'interfaccia tiene i modificatori premuti, dagli eventi
dei modificatori e dei tasti della finestra, e li passa al contesto di ogni evento, anche a quelli
del puntatore; li dimentica quando la finestra perde il fuoco, così un Ctrl tenuto durante un
Alt+Tab non resta "incastrato":

```rust
WidgetEvent::Wheel { delta, .. } => self.wheel(cx, delta),
// ...
fn wheel(&mut self, cx: &mut EventCx<'_, M>, delta: WheelDelta) -> Handled {
    let modifiers = cx.modifiers();
    if modifiers.shift {
        return Handled::No;
    }
    let notches = self.notches(delta);
    if notches != 0.0 {
        let target = self.value + f64::from(notches) * self.notch(modifiers.primary);
        self.change(cx, target);
    }
    Handled::Yes
}
```

**Test**: `tests/controls.rs` (rotella a scatti e a pixel, resto e inversione, il modificatore,
Maiusc; l'arrotondamento del passo grosso; doppio clic con e senza `default_value`; velocità del
trascinamento fine e riancoraggio nei due versi; modificatori dimenticati alla perdita del fuoco) e
il test unitario del contatore di clic. Venticinque difetti iniettati: ventiquattro presi (tre dopo i test scritti apposta), uno equivalente (una riga superflua, tolta). Il benchmark `slider_wheel_notch` misura uno
scatto: **0,36 M istruzioni** con il disegno e l'aggiornamento accessibile (il cursore ha il fuoco dalla pressione precedente, quindi si ridisegna anche l'anello del fuoco), entro gli 0,5 M dell'ADR-0045; uno spostamento del trascinamento resta a 0,22 M.

#### Il selettore dei colori e le immagini dei widget

**Perché le immagini** (SCALETTA F2.12b3a, precisioni di ADR-0039 D4 e ADR-0045 approvate dal
proprietario il 2026-11-26). Il disegno porta solo token del tema (ADR-0039 D3), quindi nessun widget
può dipingere un colore suo; gli unici altri pixel sono immagini, tenute nel deposito della lista di
disegno. Un selettore di colori deve mostrare qualunque colore, quindi fa le sue sfumature come
immagini. Finora nessun widget poteva consegnare un'immagine alla lista: adesso un widget risponde a
`Widget::take_images` con le sue immagini quando sono cambiate, e chiede di essere registrato di nuovo
quando cambiano:

```rust
fn take_images(&mut self) -> Option<Vec<Image>> {
    if !self.pictures_changed {
        return None;
    }
    self.pictures_changed = false;
    // … the square (reused while the hue is the same), the hue strip, the transparency strip,
    // the swatches: four pictures 64 pixels across
}
```

Appena prima di registrare il widget, l'interfaccia le prende (`ui.rs`, il giro di registrazione e
`store_images`): ognuna va al posto dell'immagine precedente del widget con lo stesso indice con il
nuovo `DisplayList::replace_image` (stesso identificativo, pixel nuovi, così il deposito non cresce
mentre l'utente trascina), oppure come immagine nuova; quelle in più si liberano, e tutte quando il
widget viene tolto. I loro identificativi arrivano a `record` in `RecordCx::images` (al massimo
`MAX_WIDGET_IMAGES`, 4), e il widget le disegna con `Recorder::image`; il renderer le allarga con il
filtro bilineare.

**Il selettore** (`crates/ui/src/widget/color_picker.rs`, `ColorPicker`). Un solo widget, dall'alto
in basso: il quadrato (luminosità verso l'alto, intensità verso destra), la striscia della tinta, la
striscia della trasparenza solo quando l'applicazione la chiede (`with_alpha`), e i due campioni,
prima e adesso. Tiene tinta, saturazione e valore suoi (`Hsv`), non solo il colore, così un grigio non
perde la tinta su cui era l'utente. Le immagini sono larghe 64 pixel: il quadrato (64 × 64) si rifà
solo quando cambia la tinta, le strisce e i campioni sono 64 × 1; la scacchiera dietro la
trasparenza, i contorni e i segni si disegnano con i token. Una pressione salta al puntatore e lo
cattura, un trascinamento lo segue, il modificatore di regolazione fine lo rende dieci volte più
lento (ADR-0046 V3). Da tastiera il widget ha delle parti: Tab e Maiusc+Tab si spostano tra di esse
prima di uscire dal widget; le frecce muovono l'intensità e la luminosità nel quadrato, il valore su
una striscia, del 4% (6° di tinta), dell'1% (1°) con il modificatore fine; Home e Fine vanno agli
estremi. Le tecnologie assistive sentono la parte con il focus come un cursore (nome, valore e
intervallo) con il codice del colore come descrizione. Ogni cambiamento manda il messaggio
dell'applicazione con il colore nuovo.

**Test e misure.** `crates/ui/tests/color_picker.rs` (7): HSV andata e ritorno per una griglia del
cubo dei colori, una pressione e un trascinamento (catturato fuori dal widget, la tinta conservata
attraverso il nero), un trascinamento fine dieci volte più lento, la tastiera e Tab attraverso le
parti e fuori, nessuna striscia della trasparenza se non richiesta, le immagini disegnate (l'angolo
del quadrato davvero rosso), sostituite senza far crescere il deposito e liberate con il widget, ciò
che sentono le tecnologie assistive. Cinque bug inseriti di proposito sono stati presi. I benchmark
`picker_square_drag_move` e `picker_hue_drag_move` (`benches/widgets.rs`) misurano uno spostamento di
un trascinamento, immagini, disegno e accessibilità compresi: circa 8,9 e 10,4 milioni di istruzioni
(la striscia della tinta rifà il quadrato).

#### Aree scorrevoli e divisori

Passo F2.09d (scelte WF1–WF8 e loro precisazioni, in ADR-0045, ADR-0043 e ADR-0046), in
`src/widget/scroll.rs`, `src/widget/splitter.rs`, `src/widget/ui.rs`, `src/widget/tree.rs`,
`src/widget/access.rs`, `src/draw/list.rs`, `src/draw/skia.rs` e nel `demo.rs` dell'applicazione.

**Come scorre un'area scorrevole (WF1).** I rettangoli dei widget restano in pixel logici della
finestra. Una `ScrollArea` (`vertical()`, `horizontal()`, `both()`) ha un solo figlio, il suo
contenuto, e tiene uno *scostamento*; scorrere cambia lo scostamento e chiede di essere **disposta
di nuovo** nel rettangolo che ha già (`EventCx::request_arrange`, nuovo): il contenuto viene messo a
`riquadro − scostamento`, i suoi discendenti ricevono i nuovi rettangoli e vengono registrati di
nuovo. Sopra l'area non si misura niente. L'alternativa (contenuto in coordinate proprie, con uno
spostamento nella lista di disegno) è stata messa da parte: la lista smetterebbe di essere piatta, e
in tutti e due i modi a ogni scatto si ridisegna tutto il riquadro, che è il costo vero.

**Il ritaglio.** Due nuovi agganci del trait `Widget`: `child_clip` (il rettangolo in cui si vedono i
figli di un widget; l'area risponde con il suo riquadro) e `scroll_into_view` (più sotto). Il giro di
registrazione di `Ui::frame` porta con sé il **ritaglio** di ogni widget, l'intersezione dei
`child_clip` dei suoi antenati, e lo conserva nel suo posto:
- un widget il cui rettangolo è tutto dentro il suo ritaglio (anello del fuoco compreso) si registra
  senza ritaglio, a meno che ciò che **ha disegnato** ne esca (`DisplayList::record_inside`, più
  sotto);
- uno che ne attraversa il bordo si registra dentro un comando di ritaglio;
- uno tutto fuori registra un segmento vuoto (i suoi vecchi pixel vengono danneggiati e puliti);
- uno il cui ritaglio è cambiato (per esempio l'area è cresciuta) si registra di nuovo anche se non
  si è mosso;
- la ricerca del widget sotto il puntatore ignora un widget dove non si vede, così il contenuto
  sotto una barra di scorrimento non si raggiunge.

```rust
match clip {
    None => list.record(segment, |recorder| widget.record(&cx, recorder)),
    Some(clip) if encloses(clip, reach) => {
        list.record(segment, |recorder| widget.record(&cx, recorder));
    }
    Some(clip) if !reach.intersects(&clip) => {
        list.record(segment, |_| {});
    }
    Some(clip) => list.record(segment, |recorder| {
        recorder.push_clip_rect(clip);
        widget.record(&cx, recorder);
        recorder.pop_clip();
    }),
}
```

**Disegnare oltre il proprio rettangolo (correzione dopo F2.10b2).** Il rettangolo è solo una stima
di dove un widget disegna: un'etichetta che riceve meno larghezza del suo testo (il pannello delle
opzioni stretto dal divisore) disegna comunque tutto il testo. Decidere solo dal rettangolo lasciava
passare quel testo oltre il divisore, nel pannello del pentagramma, come il proprietario ha visto a
schermo. Così un widget il cui rettangolo è dentro passa da `DisplayList::record_inside`, che lo
registra senza ritaglio, guarda i **confini dei comandi** registrati (esatti, calcolati comunque per
il danno) e, solo se escono dal ritaglio, lo registra di nuovo dentro di esso. Si danneggiano solo la
vecchia area e quella finale: il tentativo senza ritaglio non lascia traccia. Il caso comune costa un
confronto di rettangoli; il raro widget che sborda si registra due volte. `record` e `record_inside` condividono tre piccole funzioni (`slot`,
`bounds_at`, `fill`), marcate `#[inline]` perché dividere `record` non costi nulla alla registrazione
semplice. Il test
`drawing_wider_than_its_rectangle_stays_inside_its_pane` (`tests/scrolling.rs`) controlla i pixel
oltre il pannello e il danno. Un caso resta deciso dal rettangolo: un widget tutto fuori dal suo
ritaglio non registra nulla, anche se il suo disegno rientrerebbe (è stato fatto scorrere via).

```rust
let mut new_bounds = self.fill(index, &draw);
let inside = new_bounds.is_empty()
    || (new_bounds.x0 >= clip.x0
        && new_bounds.y0 >= clip.y0
        && new_bounds.x1 <= clip.x1
        && new_bounds.y1 <= clip.y1);
if !inside {
    new_bounds = self.fill(index, |recorder| {
        recorder.push_clip_rect(clip);
        draw(recorder);
        recorder.pop_clip();
    });
}
```

Nella dimostrazione, inoltre, il pannello delle opzioni resta largo almeno 160 pixel logici
(`OPTIONS_MIN_WIDTH`, `Splitter::minimum_sizes`): con i 48 predefiniti ogni etichetta si riduceva a
poche lettere. Dal passo F2.09f le etichette vengono accorciate con i puntini (vedi "Testi
accorciati con i puntini" più sotto); il minimo resta, per tenere leggibile abbastanza di ogni
etichetta.

**Cosa hanno insegnato le misure (WF2).** La prima versione ritagliava ogni widget dell'area: uno
scatto di rotella su 200 widget veri costava **397 M istruzioni**, contro un budget di 33 M (un
fotogramma a 30 fps in software). La causa: il renderer costruisce una maschera di ritaglio **grande
quanto il fotogramma** per ogni ritaglio che riproduce. Tre modifiche l'hanno portato a **17,7 M**:
1. si ritagliano solo i widget che attraversano il bordo del riquadro (38,3 M);
2. il registratore scarta un ritaglio in cui non si è disegnato niente (un contenitore non registra
   niente);
3. il renderer tiene la maschera dell'ultimo ritaglio rettangolare più esterno della regione che sta
   disegnando e la riusa per il segmento successivo con lo stesso rettangolo (`clip_cache`, una
   precisazione di ADR-0043 scelta dal proprietario): i dieci segmenti a cavallo del bordo
   condividono una maschera sola.

Da F2.21a2 per le forme più semplici la maschera non si legge nemmeno: quando l'unico ritaglio in
vigore è quel rettangolo più esterno, un rettangolo pieno, il contorno di un rettangolo e una linea
dritta si intersecano con esso e si riempiono senza maschera (`fill_device_rect`, `rect_clip`). I
pixel sono gli stessi (la maschera vale 255 dentro il rettangolo allineato, 0 fuori), ma tiny-skia
riempie un rettangolo con maschera attraverso la pipeline generale, pixel per pixel, su tutto il
rettangolo: una pagina della vista della notazione costava così 19 M di istruzioni. I ritagli
annidati e arrotondati tengono la maschera. Il test
`a_single_rectangular_clip_cuts_fills_outlines_and_lines_exactly` (`tests/draw.rs`) controlla i
pixel dentro e fuori da un ritaglio così per un riempimento, un contorno e una linea.

Senza nessuna maschera lo stesso scatto costa 14,4 M: quello che resta è ridisegnare il riquadro.
Portare con sé il ritaglio costa un poco a ogni fotogramma: il clic del benchmark del nucleo (241
widget, nessuna area scorrevole) è passato da 63 500 a 70 100 istruzioni, accettato come prezzo del
ritaglio (il trailer di ADR-0017); alle foglie non si chiede il ritaglio, cosa che costava 18 000.

**Dimensioni e barre (WF4).** L'area misura il contenuto secondo le regole di misura del contenuto
stesso (`Fixed` esatto, `Fill` almeno il riquadro, `Content` libero nelle direzioni che scorrono e
fino al riquadro nelle altre) e mostra una barra solo in una direzione in cui il contenuto è più
grande; una barra toglie spazio al riquadro, e questo può rendere necessaria anche l'altra (il ciclo
di adattamento fa al massimo tre giri, le barre si aggiungono soltanto). Le barre sono classiche e
sempre visibili quando servono, spesse quanto lo spazio medio della densità (12 px comoda, 8
compatta): una corsia `surface-sunken` e un cursore arrotondato `control-border`, `text-muted` sotto
il puntatore o mentre lo si trascina. Un contenuto con controlli a filo dei bordi ha bisogno di un
margine interno largo almeno quanto l'anello del fuoco, che altrimenti il riquadro taglierebbe.

**Input (WF3, WF5).**
- Rotella: uno scatto vale tre righe (una riga è l'altezza dei controlli), i pixel del touchpad si
  usano così come arrivano; con Maiusc il movimento diventa orizzontale **solo in un'area che scorre
  in orizzontale** (in una verticale resta verticale, così Maiusc+rotella sopra un cursore fa sempre
  scorrere il pannello, ADR-0046 V5). Un'area che non può muoversi lascia risalire la rotella: alla
  sua fine scorre l'area che la contiene.
- Barre: si trascina il cursore della barra (in proporzione, con cattura), un clic sulla corsia
  sposta di una pagina.
- Tastiera: frecce (una riga), Pagina su/giù (il riquadro meno una riga), Inizio/Fine. Funzionano
  quando un tasto premuto su un widget interno non viene usato lì e risale, e quando ha il fuoco
  l'area stessa (`focusable()`, per un contenuto senza nulla che prenda il fuoco).
- Fuoco: quando Tab (o l'applicazione, o un lettore di schermo) porta il fuoco su un widget
  nascosto, l'interfaccia chiede alle aree che lo contengono, dalla più interna, di mostrarlo; un
  widget più alto del riquadro si mostra dal suo bordo superiore.

**Accessibilità (WF7).** Un nodo `ScrollView` che ritaglia i figli, con gli scostamenti e i loro
limiti; le azioni per scorrere in su, in giù, a sinistra e a destra (di una riga, o di una pagina
quando lo chiede il lettore di schermo), offerte solo dove c'è spazio per muoversi; ogni widget
accetta "porta in vista".

**Il divisore (WF6).** `Splitter::new(asse, frazione)` con due pannelli come figli: il valore è la
quota di spazio del primo pannello (0–1, annunciata come percentuale), così tutti e due i pannelli
seguono un ridimensionamento; ogni pannello ha un minimo (48 px di base, `minimum_sizes`). Segue le
convenzioni dei controlli di valore: trascinamento con cattura e trascinamento fine con il
modificatore primario, doppio clic al valore predefinito (`default_fraction`), frecce quando ha il
fuoco (2%, 0,5% con il modificatore), Pagina su/giù, Inizio/Fine, aumenta, diminuisci e imposta di
AccessKit; `on_change` manda la nuova quota. Due eccezioni, scritte entrambe nella sua
documentazione: il trascinamento non è agganciato al passo (il divisore resta sotto il puntatore), e
**la rotella non lo muove** (eccezione di ADR-0046 V1: la fascia è larga pochi pixel, il primo scatto
la sposterebbe da sotto il puntatore e il successivo farebbe scorrere il pannello sotto). Nell'ordine
di Tab sta **fra** i suoi pannelli, grazie al nuovo aggancio `tab_after_child`. Aspetto: una linea
`border` al centro di una fascia larga quanto lo spazio piccolo (almeno 6 px); da F2.09e una linea
neutra `control-border` sotto il puntatore e due pixel di `accent` mentre lo si trascina (sezione
seguente).

**L'anteprima Riproduzione (WF8)** ora ha il titolo sopra un divisore: le opzioni a sinistra in
un'area scorrevole verticale, il rigo a destra in un'area che scorre nei due sensi (in una finestra
piccola il rigo è più largo del suo pannello).

**Test**: `tests/scrolling.rs` (barre e dimensioni, rotella, Maiusc, risalita fra aree annidate,
ritaglio del disegno e del puntatore, area che cresce, trascinamento del cursore della barra, pagina
sulla corsia, tasti, un'area che prende il fuoco, Tab e un widget alto portati in vista, un cursore
dentro l'area, il nodo di accessibilità e le sue azioni; quote e minimi del divisore, trascinamento
normale e fine, doppio clic, rotella lasciata all'area, tasti solo con il fuoco, ordine di Tab, nodo
e azioni, aspetto; la cache dei ritagli del renderer), un test unitario delle richieste di
scorrimento di AccessKit, `tests/widgets_no_alloc.rs` (scorrere e spostare il divisore non allocano)
e `crates/app/tests/demo.rs` (i due pannelli). Ventitré difetti iniettati: ventuno presi (sei dopo i
test scritti apposta), due senza effetti visibili (la guardia "le barre si aggiungono soltanto" del
ciclo di adattamento, e la cache dei ritagli in un caso annidato, che costa solo velocità).
Benchmark: `scroll_wheel_notch` **17,7 M** e `splitter_drag_move` **19,1 M** istruzioni (spostare il
divisore sposta tutti i widget del pannello).

**La forma del puntatore** è arrivata nel passo seguente, F2.09e (sezione seguente): sopra la
fascia il puntatore diventa una doppia freccia.

#### La forma del puntatore

Passo F2.09e (una precisazione di ADR-0045 WA3 e di ADR-0040 W1), in `src/window/pointer.rs`
(nuovo), `src/widget/tree.rs`, `src/widget/ui.rs`, `src/widget/splitter.rs`, `src/window/mod.rs`,
`src/window/shell.rs` e nel `demo.rs` dell'applicazione. Prima, il divisore di un pannello diviso
mostrava la freccia normale ed era difficile da trovare.

**Un tipo nostro.** `PointerShape` è un enum nostro, come gli eventi di input e i ruoli di
accessibilità: i widget non vedono mai `winit`, e una sola funzione (`pointer::to_winit`) lo
traduce. Esistono solo le forme in uso: `Default` (la freccia), `ResizeColumn` e `ResizeRow`.
Diventano `ColResize` e `RowResize` di `winit`, i nomi CSS di un divisore fra colonne o fra righe,
che `winit` trasforma ovunque nella forma nativa (le frecce ovest-est e nord-sud su Windows,
`resizeLeftRight` e `resizeUpDown` su macOS, `col-resize` e `row-resize` del tema dei cursori su
X11 e Wayland). La barra del testo arriverà con il campo di testo (F2.10), i bordi e gli angoli
della finestra con la nostra barra del titolo (F2.11b), la forma di attesa `Wait` con il thread di
lavoro dei progetti (F2.14a, vedi *Il thread di lavoro dei progetti*). I pulsanti tengono la
freccia, come su ogni desktop: la mano è dei link (scelta del proprietario).

**Chi decide.** Un nuovo aggancio del trait `Widget`, `pointer_shape(point)`, risponde una forma
oppure `None` ("decide il genitore", il predefinito). La risposta dipende dal punto, perché il
divisore è una fascia dentro il pannello diviso, non un figlio a sé:

```rust
fn pointer_shape(&self, point: Point) -> Option<PointerShape> {
    if self.drag.is_none() && !inside(self.handle, point) {
        return None;
    }
    Some(match self.axis {
        Axis::Horizontal => PointerShape::ResizeColumn,
        Axis::Vertical => PointerShape::ResizeRow,
    })
}
```

`Ui::pointer_shape` chiede sul momento, con i rettangoli attuali:
- durante una cattura (un trascinamento), **solo il widget che ha catturato**, ovunque sia il
  puntatore: trascinando il divisore oltre il suo limite, o fuori dalla finestra, la doppia
  freccia resta fino al rilascio; un widget che ha catturato il puntatore e non risponde nulla dà
  la freccia, anche sopra un divisore, perché il divisore non riceverà il rilascio;
- altrimenti **il widget sotto il puntatore, poi i suoi antenati**, finché uno risponde (la
  risalita degli eventi del puntatore, WB7): vince la risposta più interna, e la risalita si ferma
  alla radice del livello modale aperto, così ciò che sta dietro a un dialogo non ha voce; sopra
  ciò che il dialogo blocca, e fuori dalla finestra, nessun widget è sotto il puntatore: la
  freccia;
- un widget disabilitato risponde `None`: una forma promette un'azione.

**La finestra.** `WindowApp` ha un metodo nuovo, `pointer_shape`, con la freccia come
predefinito; un'app costruita su `Ui` risponde `self.ui.pointer_shape()`. La finestra chiede dopo
ogni evento di input, dopo ogni impaginazione e dopo ogni azione di una tecnologia assistiva, e
chiama `Window::set_cursor` **solo quando la risposta è cambiata**: i movimenti del puntatore
arrivano a centinaia al secondo, e ogni chiamata va al server grafico. Quando il puntatore esce
dalla finestra e rientra non serve nulla di speciale: la forma appartiene alla finestra, e il
sistema la mostra di nuovo al rientro.

**Un divisore più discreto.** Provando il passo, il proprietario ha trovato eccessivi i tre pixel
di `accent` al passaggio del puntatore, ora che cambia già il puntatore stesso. Per sua scelta la
linea resta di un pixel sotto il puntatore e diventa soltanto `control-border` (una tinta neutra un
po' più forte di `border`); l'accento, di due pixel, resta per il trascinamento, l'azione in corso.
Il test dell'aspetto in `tests/scrolling.rs` controlla i tre stati pixel per pixel.

**L'anello di focus dentro la fascia (correzione dopo F2.15).** Verificando la tappa M2A, il
proprietario ha visto l'anello di focus del divisore toccare il contenuto accanto, su Linux e su
Windows. La causa: `record` passava a `look::focus_ring` la fascia ristretta di un pixel, ma quella
funzione traccia l'anello `1 + spessore / 2` pixel *fuori* dal rettangolo che riceve, quindi con
lo spessore di 2 px di tutti i temi predefiniti l'anello cadeva tutto fuori dalla fascia, due pixel
dentro ciascun pannello. La fascia era anche troppo sottile per contenerlo (lo spazio piccolo, 8 px
nella densità comoda). Il proprietario ha scelto di tenere l'anello e allargare la fascia quanto
basta (opzione A; scartate: un segno di focus diverso solo per il divisore, che sembrerebbe il
trascinamento, e un margine dentro i pannelli):

```rust
fn handle_for(gap: f32, focus_width: u8) -> f32 {
    let ring = f32::from(focus_width.max(1));
    let room = 2.0 * (RING_MARGIN + ring + RING_GAP) + LINE_ROOM;
    gap.max(MIN_HANDLE).max(room)
}
```

Su ogni lato della linea: un pixel di margine dal pannello, l'anello, un pixel di respiro; lo
spazio della linea è di due pixel, la larghezza del trascinamento, perché una pressione dà il focus
al divisore e la linea del trascinamento e l'anello si vedono insieme. Con i temi predefiniti fa
10 pixel logici (18 con lo spessore più grande che un tema personalizzato può scegliere, 6).
`ring_rect` restringe la fascia di `1 + 1 + spessore`, così il bordo esterno dell'anello cade un
pixel dentro la fascia, su pixel interi. La fascia è la stessa con e senza focus, quindi prendere
il focus non sposta mai i pannelli.

La larghezza della fascia ora dipende da un token di forma, che finora leggeva solo la
registrazione. Per questo i token di forma sono passati da `Ui` all'albero dei widget (una sola
copia, letta sia dal layout sia dalla registrazione), `LayoutCx::shape()` li dà a `measure` e
`arrange` di un widget, e `Ui::set_theme` rifà tutto il layout quando cambia lo spessore del focus
(ogni altro cambio di forma continua a chiedere solo una nuova registrazione). Test in
`tests/scrolling.rs`: l'anello dentro la fascia pixel per pixel, a riposo e durante il
trascinamento, con i bordi dei pannelli intatti e i pannelli che non si spostano quando il focus
se ne va; uno spessore del focus di 6 px applicato con `set_theme` che allarga subito la fascia a
18 px e ritorno; la stessa regola con i pannelli uno sopra l'altro. I test del divisore,
`tests/pointer.rs` e `crates/app/tests/demo.rs` ora contano una fascia di 10 px. La vecchia posizione e un `set_theme`
che non rifà il layout, iniettati, sono stati presi.

**Test e costo.** `tests/pointer.rs` (sette casi: un'interfaccia nuova mostra la freccia; la
fascia di pannelli affiancati, bordi compresi, e di pannelli uno sopra l'altro; fuori dalla
finestra; un trascinamento che tiene la sua forma oltre i limiti e la perde al rilascio; una
cattura di un pannello sopra la fascia; la risposta più interna che vince su quella di un antenato;
un livello modale come cima della risalita e come blocco per il resto), un test unitario della
traduzione verso `winit`, la domanda fatta dopo ogni evento in `tests/widgets_no_alloc.rs`
(nessuna allocazione), e `crates/app/tests/demo.rs` (percorrendo l'anteprima Riproduzione, danno la
doppia freccia esattamente gli 8 pixel della fascia del divisore; 10 dopo la correzione
dell'anello di focus più sotto). Due difetti iniettati (tolta la regola del trascinamento, risalita che non
si ferma al livello modale), entrambi presi. Il benchmark `pointer_shape_over_a_widget` chiede una
volta con il puntatore sopra un widget del contenuto scorrevole, la risalita più lunga di quella
finestra (sei widget, nessuno risponde): **621 istruzioni**, molto sotto gli 0,5 M di un evento.
Quello che poi disegna il sistema non si può provare senza display: lo verifica a mano il
proprietario.

#### Il nucleo di modifica del campo di testo

Passo F2.10b1 (ADR-0047, il campo di testo), in `orchestra-text` (`src/boundary.rs` nuovo,
`src/layout.rs`, `src/wrap.rs`) e in `orchestra-ui` (`src/widget/edit/` nuovo: `mod.rs`,
`keys.rs`, `history.rs`; `src/window/input.rs`, `src/window/shell.rs`, `src/widget/tree.rs`,
`src/widget/ui.rs`). Qui tutto funziona senza finestra: il widget che lo disegna arriva in F2.10b2.

**Dove può stare il cursore (TF1).** Ogni offset è un offset in byte UTF-8, sempre su un confine di
**grafema**: una `é` scritta come `e` più un accento, o una bandiera fatta di due indicatori
regionali, è un solo passo per le frecce e per Backspace. `orchestra-text` risponde con funzioni
libere sul testo: `next_grapheme`, `prev_grapheme`, `floor_grapheme`, `ceil_grapheme`,
`grapheme_boundaries`, e per le parole `prev_word_start`, `next_word_end`, `next_word_start`,
`word_at`. Usano `icu_segmenter` (già nel workspace) senza dizionari; ognuna percorre il testo
dall'inizio, O(n) e senza allocare, che per un campo di una riga va bene.

**Dove si disegna il cursore.** Il layout ora registra le **fermate del cursore**: per ogni
cluster la posizione della penna al suo inizio, più una alla fine di ogni riga
(`TextLayout::caret_stops`, `Line::carets`). La penna e non la x del glifo, perché lo scostamento
di un segno diacritico sposterebbe il confine. `caret_x(text, offset)` è una ricerca binaria su di
esse (252 istruzioni su una riga di 40 caratteri); dentro una legatura, l'avanzamento del cluster si
divide in parti uguali fra i suoi grafemi. `hit_test(text, x, y)` dà l'offset di un clic: il confine
di grafema più vicino nella riga, trovato in una sola passata sui confini insieme alle fermate
(6 977 istruzioni). La prima versione chiedeva i confini una volta per cluster, O(n²), e costava
225 585: riscritta prima di andare avanti. I candidati sono i confini UAX #29, non le fermate,
perché i cluster dello shaper possono dividere ciò che UAX #29 tiene unito (le metà di una
bandiera). Registrare le fermate costa all'impaginazione del testo l'1,7% in più.

**Il testo digitato (TF5).** Un nuovo evento di input, `InputEvent::Text`, porta ciò che un tasto
ha scritto, preso da `KeyEvent::text` di `winit` (così i tasti morti e le sequenze di composizione
danno il loro risultato), subito dopo l'evento del tasto stesso; `WidgetEvent::Text` lo porta al
widget con il fuoco. La funzione pura `typed_text` scarta i caratteri di controllo (Ctrl+A riporta
U+0001) e il testo dei tasti premuti con il solo modificatore primario (⌘A riporta `"a"` su macOS);
con Alt lo lascia passare, perché su Windows AltGr è Ctrl+Alt.

**I tasti di ogni piattaforma (TF3).** `edit_action(key, modifiers, convention)` trasforma un tasto
in una `EditAction` (sposta, cancella, seleziona tutto, annulla, ripeti, taglia, copia, incolla)
secondo la tabella di `EditConvention::Linux`, `Windows` o `MacOs`. La convenzione è un valore, non
un `cfg`, così la CI su Linux prova tutte e tre le tabelle. Precisazioni emerse scrivendole, dentro
"la convenzione della piattaforma": Ctrl+→ va alla fine della parola su Linux e macOS ma all'inizio
della parola seguente su Windows; ↑ e ↓ vanno agli estremi di un campo a una riga su macOS e altrove
non sono assegnati (risalgono); Maiusc+Backspace cancella come Backspace; i tasti con ⌃ di macOS
(stile Emacs) non sono assegnati.

**L'editor.** `TextEditor` tiene il testo, l'ancora e il fuoco della selezione, la cronologia
dell'undo e la convenzione:

```rust
let mut editor = TextEditor::new("Violin", EditConvention::current());
editor.type_text(" solo");
let key = Key::Named(NamedKey::ArrowLeft);
let primary = Modifiers { primary: true, ..Modifiers::default() };
if let Some(action) = edit_action(&key, primary, editor.convention()) {
    editor.apply(action); // Ctrl+← on Linux: to the start of "solo"
}
editor.apply(EditAction::Undo); // takes back " solo", one word
```

Tiene una sola riga: gli a capo e le tabulazioni incollati diventano spazi, gli altri caratteri di
controllo spariscono. Dopo ogni modifica il cursore va al confine di grafema uguale o successivo
(un indicatore regionale digitato può fare del carattere dopo una bandiera). Senza Maiusc, ← e →
chiudono una selezione sul suo bordo; uno spostamento per parola o per riga prosegue da lì. Le
azioni degli appunti tornano come `EditResponse::Clipboard`: il widget le eseguirà con
`selected_text`, `delete_selection` e `paste` (le azioni degli appunti le esegue il widget, F2.10c1).

**L'undo locale (TF7).** Ogni cambiamento è una modifica (a un byte, un testo tolto sostituito da
un testo inserito, con la selezione prima e dopo) dentro gruppi: la digitazione consecutiva è un
gruppo finché non comincia una parola nuova dopo uno spazio, Backspace e Canc fanno lo specchio, un
incolla, un taglia o una parola cancellata sono un gruppo a sé, qualunque spostamento chiude il
gruppo. Mai per tempo (ADR-0026). I testi di tutte le modifiche stanno in un'unica `String`
"arena" con intervalli che vi puntano, così dopo `TextEditor::reserve` niente alloca.

**Test e costo.** I test unitari dei confini di `orchestra-text` e `tests/caret.rs` (fermate, spazi
finali, accenti, legature, clic, righe a capo, e un test di proprietà: un clic alla x di ogni
cursore cade su un cursore con la stessa x); in `orchestra-ui` `tests/editing.rs` (le tre tabelle,
digitazione, incolla, spostamenti, selezione, cancellazioni, gruppi dell'undo, e un test di
proprietà di sequenze casuali di modifiche nelle tre convenzioni: invarianti, digitazione contro un
modello `String`, undo di tutto fino all'inizio, redo fino alla fine), `tests/editing_no_alloc.rs`
e un test unitario di `typed_text`. Tre difetti iniettati: i gruppi per parola (preso), lo
spostamento del cursore al confine dopo una modifica (preso dopo aver aggiunto un test con una
bandiera), i byte del ramo di redo lasciati nell'arena (nessun effetto visibile: solo memoria).
Benchmark: un tasto digitato 4 175 istruzioni, uno spostamento per parola 12 206.

#### Il campo di testo

Passo F2.10b2 (ADR-0047, con precisazioni di ADR-0040, ADR-0043, ADR-0045 e ADR-0047), in
`orchestra-ui` (`src/widget/field.rs` nuovo; `src/widget/tree.rs`, `src/widget/ui.rs`,
`src/widget/access.rs`, `src/window/mod.rs`, `src/window/shell.rs`, `src/window/pointer.rs`,
`src/draw/skia.rs`, `src/draw/glyph_cache.rs`) e `orchestra-app` (`src/demo.rs`). Il nucleo di
modifica di F2.10b1 diventa un widget su cui si clicca e in cui si scrive: `TextField`.

**Come si usa.** Un campo si costruisce con il suo testo e con il messaggio che manda quando il
testo viene *confermato*; il resto è facoltativo:

```rust
let field = TextField::new("", |text| DemoMessage::TrackName(text.to_owned()))
    .placeholder(texts.track_name_placeholder.clone())
    .labelled(texts.track_name.clone());
```

`placeholder` compare in `text-muted` finché il campo è vuoto, `labelled` gli dà il nome per i
lettori di schermo, `on_change` aggiunge un messaggio a ogni modifica (per una ricerca che filtra
mentre si scrive), e `convention` sceglie i tasti di un'altra piattaforma (solo per i test; di
norma valgono quelli della piattaforma).

**Che cosa fa.** Tab gli dà il fuoco e seleziona tutto, così ciò che si scrive sostituisce il
testo; un clic gli dà il fuoco e mette il cursore dove arriva. I tasti sono quelli della
piattaforma (F2.10b1); il testo scritto arriva dopo il suo tasto, e il campo si tiene i tasti dei
caratteri semplici, così una scorciatoia di un tasto solo non scatta mentre si scrive, mentre
Ctrl+K e simili risalgono all'applicazione. Invio **conferma** (il messaggio `on_commit`, solo se
il testo è cambiato) e poi risale, così una finestra di dialogo può trattarlo come OK; anche
uscire dal campo conferma. Esc riporta il testo che il campo aveva quando ha preso il fuoco, e un
secondo Esc risale (per chiudere un dialogo). Con il puntatore: clic, Maiusc+clic, trascinamento,
doppio clic per una parola (poi il trascinamento va a parole), triplo clic per tutto, e la barra
del testo sopra il campo. Un testo più largo del campo scorre per tenere in vista il cursore con un
margine di circa tre caratteri, e torna indietro quando si cancella in fondo. Disattivato, non
prende il fuoco e mostra la freccia.

**Quando il testo viene impaginato di nuovo.** La dimensione del campo non dipende dal suo testo,
quindi una modifica non chiede un layout (che rimisurerebbe tutti gli antenati) ma un nuovo
**arrange** (`EventCx::request_arrange`): `arrange` riceve un `LayoutCx`, che arriva allo shaper,
quindi lì la riga viene modellata di nuovo e lo scorrimento ricalcolato. Uno spostamento del
cursore chiede lo stesso, solo per lo scorrimento.

**Il lampeggio del cursore, e il tempo.** Il cursore lampeggia 530 ms acceso e 530 ms spento, e si
ferma, visibile, 10 s dopo l'ultimo input. Per questo la finestra deve svegliarsi senza un evento,
cosa che W2 di ADR-0040 non prevedeva: ora `WindowApp` ha `next_wakeup()` e `advance(now, list)`.
La finestra chiama `advance` con l'orologio vero all'inizio di ogni gruppo di eventi
(`new_events`) e, finito il gruppo (`about_to_wait`), dorme fino alla prossima sveglia
(`ControlFlow::WaitUntil`) oppure, se non ce n'è, fino al prossimo evento, come prima. Dentro
l'interfaccia, un widget chiede `cx.request_wakeup(at)` (al massimo una sveglia in sospeso per
widget), riceve `WidgetEvent::WakeUp` e legge l'ora con `cx.now()`: non legge mai l'orologio,
quindi i test fanno lampeggiare il cursore con istanti inventati:

```rust
bench.tab();
assert_eq!(bench.ui.next_wakeup(), Some(bench.start + ms(530)));
bench.at(ms(530));
assert!(!bench.field().caret_on());
```

Le metà si contano dall'ultimo input invece di alternarle, così una sveglia in ritardo mantiene il
ritmo.

**Segmenti sovrapposti: ridisegnare solo il cursore.** Un lampeggio non deve ridisegnare tutto il
campo. Un widget può ora avere un secondo segmento, il suo **segmento sovrapposto**
(`Widget::has_overlay`, `record_overlay`), registrato subito dopo quello principale e registrato
di nuovo da solo con `cx.request_overlay()`. Il suo `SegmentId` è il numero del widget con il bit
più alto acceso (`WidgetId::overlay_segment`), che nessun numero di widget raggiunge mai.
Registrarlo insieme al segmento principale la prima volta lo tiene appena sopra il campo e sotto
tutto ciò che viene registrato dopo, per esempio un dialogo.

**Anche il renderer ha dovuto imparare qualcosa.** Le prime misure erano molto sopra i budget di
ADR-0047 TF13: un tasto 1,24 M istruzioni (budget 0,5 M), un lampeggio 0,59 M (budget 0,1 M). Quasi
tutto era disegno. Un ridisegno parziale allarga la sua area di lavoro a ogni forma antialiasata che
tocca (F2.04a), e quella regola la allargava allo sfondo arrotondato del campo, al bordo, all'anello
del fuoco e al testo, anche se vengono dalle cache delle forme e dei glifi, le cui maschere danno
gli stessi pixel ovunque. Quattro modifiche, una precisazione di ADR-0043:
- i rettangoli arrotondati e le sequenze di glifi delle cache non allargano più l'area (solo quelli
  troppo grandi per la loro cache), e nemmeno i ritagli rettangolari, che sono allineati ai pixel
  interi;
- la maschera del ritaglio rettangolare più esterno si scrive riga per riga invece di riempirla come
  un tracciato;
- ogni maschera in cache tiene, riga per riga, dove c'è inchiostro, il tratto di zeri più lungo e il
  tratto pieno più lungo (`RowRuns`): la fusione salta gli zeri in mezzo a un bordo e copia in un
  blocco la parte piena di uno sfondo, con gli stessi byte di prima; solo le maschere larghe almeno
  48 pixel hanno i tratti (le forme dei controlli): sui glifi, larghi una dozzina di pixel, costavano
  più di quanto facevano risparmiare (un fotogramma di etichette +45% al primo tentativo), quindi i
  glifi tengono il loro ciclo di prima; i tratti si trovano con `chunk_by`, una fetta per tratto,
  più economico di un giro byte per byte (un primo fotogramma di 200 pulsanti è passato da +5% a
  −2%);
- il buffer di lavoro non viene più azzerato prima di riempirlo con `surface`.

Risultato: un tasto 0,43 M, un lampeggio 68 mila istruzioni. Un primo tentativo che fondeva otto
pixel alla volta era più lento ed è stato scartato.

**Nell'anteprima.** L'anteprima di Riproduzione ha un campo *Nome traccia* (`playback-track-name`,
segnaposto `playback-track-name-placeholder`: *Senza nome*, cercati nei cataloghi di Ardour e
aggiunti al glossario come `track_name` e `unnamed`). Il nome confermato viene scritto sopra il
rigo, come una partitura dà il nome al suo strumento; `Demo` passa l'ora e le sveglie al suo `Ui`.

**Test e costo.** `tests/field.rs` (17 test: il fuoco e la sua selezione, la scrittura, i tasti che
risalgono e quelli trattenuti, Invio, l'uscita, Esc, l'annullamento locale, clic e Maiusc+clic,
trascinamento e doppio e triplo clic, la barra del testo, lo scorrimento, il lampeggio e il suo
arresto, il fuoco perso, il piccolo danno di un lampeggio, il disegno di testo, segnaposto, cursore
e selezione, `set_text`, la larghezza data dal genitore, la rimozione di un campo che lampeggia),
`tests/field_no_alloc.rs` (scrivere, muoversi e lampeggiare non allocano), un test di disegno che
ridisegna regioni grandi come il cursore attraverso un campo a scala 1, 1,5 e 2 contro un
fotogramma intero, un test unitario di `RowRuns`, e il test dell'anteprima sul nome confermato.
Cinque errori inseriti apposta: quattro presi (il tratto pieno saltato, il tratto di zeri lungo un
pixel di troppo, una conferma senza modifica, il lampeggio invertito); il quinto (i ritagli
arrotondati che non allargano più l'area) dava gli stessi pixel nelle posizioni provate, e quella
regola è rimasta com'era. Benchmark `field_type_key` e `field_caret_blink` in
`benches/widgets.rs`.

#### L'accessibilità del campo di testo

Passo F2.10b3 (ADR-0047 TF11 e ADR-0045 WI1–WI4, precisazioni approvate dal proprietario il
2026-11-15), in `orchestra-ui` (`src/widget/access.rs`, `src/widget/field.rs`,
`src/widget/tree.rs`, `src/widget/ui.rs`; `tests/field_access.rs` nuovo) e `orchestra-text`
(`src/boundary.rs`). Finora uno screen reader vedeva il campo come "Nome traccia, campo di testo"
e nient'altro. Ora può leggere il testo carattere per carattere e parola per parola, seguire il
cursore e la selezione, e cambiarli.

**Che cosa dice il campo.** Un widget continua a non vedere AccessKit: riempie un `AccessInfo`,
che ha due campi nuovi, `text` (un `TextInfo`) e `placeholder`:

```rust
fn access_info(&self, info: &mut AccessInfo) {
    info.label.clone_from(&self.name);
    info.disabled = !self.enabled;
    info.text = Some(self.text_info());
    if !self.placeholder.is_empty() {
        info.placeholder = Some(self.placeholder.clone());
    }
}
```

`TextInfo` è la riga come serve a uno screen reader: il valore e, per ogni **carattere**, la
lunghezza in byte, dove comincia (dal bordo sinistro della riga) e quanto è largo; i caratteri in
cui comincia una parola; l'àncora e il fuoco della selezione, contati in caratteri; il rettangolo
della riga nella finestra. Un carattere è un grafema (la "é" scritta come "e" più un accento è uno
solo, una bandiera è uno solo), perché è ciò fra cui può stare un cursore. Gli inizi di parola
vengono da `orchestra_text::word_starts`, una funzione nuova che dà in una sola passata tutte le
fermate di `next_word_start`: così "parola successiva" dello screen reader e i tasti di modifica
vanno d'accordo; spazi e punteggiatura appartengono alla parola che li precede, come chiede
AccessKit.

**Due limiti di AccessKit, e come li trattiamo.** AccessKit tiene la lunghezza di un carattere in
un byte. Un grafema più lungo di 255 byte (una lettera sotto una pila di accenti combinanti) viene
quindi dato a pezzi di al massimo 255 byte, tagliati sui punti di codice (`for_each_character` in
`field.rs`): il primo pezzo ha la larghezza del grafema, gli altri nessuna. Tiene in byte anche gli
inizi di parola di un run e legge così l'indice di un carattere, quindi un **run contiene al
massimo 255 caratteri** (`RUN_CHARACTERS`). ADR-0047 diceva "un text run per la riga"; una riga più
lunga ora è fatta di più run, collegati con `next_on_line` e `previous_on_line` così che "fine
riga" resti la fine del testo. `push_text_runs` in `access.rs` taglia il `TextInfo` in run:
ciascuno riceve la sua parte del valore, i suoi caratteri con le posizioni contate dal proprio
bordo sinistro, gli inizi di parola che vi cadono e il proprio rettangolo.

**I nomi dei run.** Un run è un nodo dell'albero di accessibilità che non è un widget, e gli serve
un numero che nessun widget abbia. F2.10b2 aveva riservato il bit alto; con più run per campo il
numero è diventato (`WidgetId::text_run_node`):

```rust
Some(HIGH_BIT | ((run as u64) << RUN_SHIFT) | widget)
```

Il bit 63 dice "non è un widget", i bit 62–48 sono il numero del run e i bit 47–0 quello del
widget: 32 768 run (circa 8,3 milioni di caratteri; un testo più lungo viene troncato solo per gli
screen reader) e numeri di widget sotto 2⁴⁸. `WidgetId::text_run_of` rilegge un numero.

**Geometria.** Un testo scorso è più largo del suo campo: i rettangoli dei run seguono il testo ed
escono dal campo, il cui nodo dichiara che ritaglia i figli. Così un ingranditore di schermo che
segue il cursore riceve il suo posto vero, e nulla fuori dal campo viene offerto come visibile.

**Che cosa può chiedere uno screen reader.** Tre richieste arrivano al campo come eventi, dopo che
`access.rs` ha trasformato le posizioni di AccessKit (run e indice) in caratteri del testo intero
e ha controllato che appartengano ai run del destinatario:
- `WidgetEvent::SetText(text)`: sostituire tutto, come un incolla su una selezione completa (una
  riga, un passo di undo);
- `WidgetEvent::ReplaceSelectedText(text)`: un incolla sulla selezione;
- `WidgetEvent::SetTextSelection { anchor, focus }`: selezionare, in caratteri.

Passano per lo stesso `TextEditor` dei tasti. Con il fuoco sono modifiche come le altre:
l'ascoltatore `on_change` le sente, Ctrl+Z le annulla, Invio o l'uscita dal campo le confermano.
Senza il fuoco non ci sarebbe nulla a confermarle più tardi, quindi un testo cambiato è
**confermato subito** e la cronologia locale svuotata (scelta del proprietario). Un campo
disabilitato tiene leggibile il suo testo e non offre nessuna delle tre. `AccessAction` e
`AccessActionKind` ora possiedono un testo, quindi non sono più `Copy`.

**Test.** I test leggono l'albero come lo legge uno screen reader, con `accesskit_consumer`, la
libreria su cui sono costruiti gli adattatori di AccessKit (solo dipendenza di test, fissata alla
versione già presente nel lock file):

```rust
let node = bench.node();
assert_eq!(node.value().as_deref(), Some("Violin I, solo"));
let mut position = node.document_start();
let mut stops = Vec::new();
while !position.is_document_end() {
    position = position.forward_to_word_start();
    stops.push(position.to_global_usv_index());
}
assert_eq!(stops, vec![7, 10, 14]);
```

`tests/field_access.rs` ha 12 casi (nome, testo, cursore e parole; i rettangoli; un campo vuoto e
il suo segnaposto; accenti e bandiere; un testo di 600 caratteri in tre run, con il cursore sui
confini; un testo che si accorcia; un grafema gigante; un testo scorso; le tre richieste con e
senza il fuoco; un campo disabilitato; che cosa manda una modifica) e un test di proprietà su testi
e selezioni casuali. I test unitari in `access.rs` coprono la traduzione delle richieste e l'andata
e ritorno fra caratteri e posizioni nei run. Il test di proprietà ha trovato che una parola può
cominciare *dentro* un grafema (dopo un joiner): due inizi di parola cadono allora sullo stesso
carattere, che viene elencato una volta sola. Undici bug iniettati, tutti presi.

**Un inizio di parola dentro l'ultimo carattere (F2.15c, 2026-12-01).** Durante le verifiche di
F2.15b, un nuovo caso casuale del test di proprietà è fallito, anche su `main`. Una parola può
cominciare dentro l'**ultimo** grafema: in `"🇹\u{301}🇹🇹\u{200d}"` il segmentatore di parole
accoppia i primi due indicatori regionali attraverso l'accento, quindi il terzo comincia una parola
al byte 10, dentro l'ultimo grafema (byte 6–17, due indicatori regionali e un carattere di unione
a larghezza zero). Nessun carattere comincia lì o dopo. Aveva ragione il widget: elenca solo
indici di caratteri che esistono (un indice uguale al numero dei caratteri non ne indica nessuno).
Sbagliava l'oracolo del test: portava quell'inizio alla fine del testo. Ora l'oracolo scarta questi
inizi (`.filter(|&character| character < graphemes)`), il seme che falliva resta in
`tests/field_access.proptest-regressions`, e un caso fisso,
`a_word_starting_inside_the_last_character_is_not_listed`, controlla quel testo: nessun inizio di
parola né nella descrizione né nel suo run. Senza la correzione dell'oracolo il seme torna a
fallire. Il codice del widget non è cambiato.

**Costo.** La descrizione si costruisce solo quando il nodo del campo viene mandato, cosa che la
finestra fa solo mentre una tecnologia assistiva è in ascolto. `text_info` percorre i grafemi una
volta e chiede al layout un solo `caret_x` per grafema: un carattere comincia dove finisce il
precedente, quindi la seconda ricerca di una prima versione è stata tolta (un tasto è sceso da 481
a 473 mila istruzioni). Il benchmark `field_type_key`, che comprende l'aggiornamento di
accessibilità, è passato da 435 a 473 mila istruzioni (+8,8%), sotto gli 0,5 M di ADR-0047 TF13:
accettato dal proprietario con il trailer `Bench-regression: accepted`. Il lampeggio del cursore
non cambia.

#### Gli appunti

Passo F2.10c1 (ADR-0047 TF12, con una precisazione di ADR-0040; approvato dal proprietario il
2026-11-15), in `orchestra-ui` (`src/platform/clipboard/mod.rs` e `system.rs` nuovi;
`src/widget/field.rs`, `src/widget/tree.rs`, `src/widget/ui.rs`, `src/window/mod.rs`,
`src/window/shell.rs`) e `orchestra-app` (`src/demo.rs`). Taglia, Copia e Incolla in un campo di
testo erano riconosciuti da F2.10b1 e non facevano nulla; ora funzionano, anche con gli altri
programmi.

**Un trait, due appunti.** Tutto passa per un piccolo trait, solo testo:

```rust
pub trait ClipboardSource: fmt::Debug {
    fn read_text(&mut self) -> Result<Option<String>, ClipboardError>;
    fn write_text(&mut self, text: &str) -> Result<(), ClipboardError>;
}
```

`read_text` risponde `None` per appunti vuoti o che non contengono testo (un'immagine), che non è
un errore. Le implementazioni sono due. `MemoryClipboard` tiene il testo dentro il programma: è
ciò con cui parte ogni `Ui`, così i test non hanno bisogno di display, e copiare e incollare
funzionano dentro Orchestra anche dove il sistema non ha appunti. `SystemClipboard` (`system.rs`,
l'unico file che conosce il crate `arboard`) sono gli appunti veri: il pasteboard su macOS, gli
appunti Win32 su Windows, e su Linux il protocollo *data-control* dove il compositor Wayland lo
offre (KDE Plasma, Sway, Hyprland, COSMIC, niri) oppure X11, che su GNOME vuol dire attraverso
XWayland.

**Chi li possiede.** Su Linux il programma che ha copiato serve ogni incolla successivo finché
vive, quindi deve esistere **un solo** oggetto appunti per tutta la sessione. La finestra lo crea
una volta, quando viene creata, e lo consegna all'applicazione prima del primo layout, con un
metodo nuovo di `WindowApp` che un'applicazione costruita su `Ui` passa oltre:

```rust
fn attach_clipboard(&mut self, clipboard: Box<dyn ClipboardSource>) {
    self.ui.set_clipboard(clipboard);
}
```

Se il sistema non ha appunti, il metodo non viene mai chiamato e la `Ui` tiene i suoi in memoria.
I widget raggiungono quelli che ci sono con `cx.clipboard()`, senza sapere quali siano.

**I tre comandi nel campo.** L'editor di F2.10b1 non ha appunti: per Taglia, Copia e Incolla
risponde `EditResponse::Clipboard(action)`, e il campo esegue l'azione:

```rust
EditAction::Copy | EditAction::Cut => {
    let selected = self.editor.selected_text();
    if selected.is_empty() || cx.clipboard().write_text(selected).is_err() {
        return EditResponse::Unchanged;
    }
    if action == EditAction::Cut {
        self.editor.delete_selection()
    } else {
        EditResponse::Unchanged
    }
}
EditAction::Paste => match cx.clipboard().read_text() {
    Ok(Some(text)) => self.editor.paste(&text),
    Ok(None) | Err(_) => EditResponse::Unchanged,
},
```

Copia scrive la selezione e non cambia nulla nel campo. Taglia copia e poi cancella, un passo di
undo; se gli appunti non si sono potuti scrivere **non** cancella, così appunti che falliscono non
fanno mai perdere testo. Incolla passa per `TextEditor::paste`, che fa una riga sola di qualunque
cosa arrivi (a capo e tabulazioni diventano spazi, i caratteri di controllo spariscono) ed è un
passo di undo. Senza selezione, Copia e Taglia non fanno nulla e gli appunti tengono ciò che
avevano. Appunti che falliscono vengono ignorati: per ora all'utente non si mostra nulla. I tasti
sono quelli della piattaforma (Ctrl+X, C, V e Maiusc+Canc, Ctrl+Ins, Maiusc+Ins su Linux e
Windows; ⌘X, C, V su macOS).

**Dipendenze.** `arboard` 3.7.0 senza le funzioni predefinite (niente immagini) e con
`wayland-data-control`. Porta tre copie più vecchie di crate già presenti, elencate in `deny.toml`
con la loro uscita: `hashbrown` 0.15 e `foldhash` 0.1 su Linux, `objc2-app-kit` 0.2 accanto al suo
0.3 su macOS. Non aggiunge nessuna libreria nativa (`docs/native-deps.md`).

**Test.** Sei casi in `tests/field.rs`, con gli appunti in memoria e con appunti che falliscono
sempre: copia, copia e taglia senza selezione, taglia e il suo undo, incolla (una riga, due passi
di undo, la conferma), appunti vuoti, appunti che falliscono. Tre bug iniettati, tutti presi. Il
file di `arboard` non viene esercitato in CI (servono un display e un altro programma): lo prova
a mano il proprietario su Wayland e su X11 attraverso XWayland.

#### I metodi di input

Passo F2.10c2 (ADR-0047 TF5–TF6, con precisazioni di ADR-0040 e ADR-0045; scelte approvate dal
proprietario il 2026-11-17), in `orchestra-ui` (`src/window/input.rs`, `src/window/mod.rs`,
`src/window/shell.rs`, `src/widget/tree.rs`, `src/widget/ui.rs`, `src/widget/field.rs`) e
`orchestra-app` (`src/demo.rs`). Un *metodo di input* (IME) è il programma di sistema che
trasforma i tasti in testo che una tastiera non sa scrivere direttamente: il giapponese scritto
in romaji e trasformato in kana e kanji, il cinese scritto in pinyin, le jamo coreane unite in
sillabe. Su Linux i più usati sono Fcitx5 e IBus. Mentre l'utente compone, il metodo di input
mostra nel programma, al cursore, il testo che sta costruendo (il *preedit*) e apre accanto una
piccola finestra di candidati; quando l'utente ne sceglie uno, *conferma* (commit) il testo finito.

**Un evento di input nuovo.** Gli eventi IME di `winit` diventano nostri, in `window/input.rs`:

```rust
pub enum ImeEvent {
    Enabled,
    Preedit { text: String, cursor: Option<std::ops::Range<usize>> },
    Commit(String),
    Disabled,
}
```

`cursor` è il cursore del metodo di input dentro il preedit, in byte: un intervallo vuoto è un
cursore, uno non vuoto è il segmento in conversione (la parola corrente di Mozc). `winit`
inoltra quello che la piattaforma gli ha dato, quindi `ime_event` mette in ordine la coppia e
sostituisce con `None` un cursore fuori dal testo o dentro un carattere, invece di lasciare che
un metodo di input difettoso ci faccia tagliare una stringa in un punto non valido.

**Acceso solo mentre un campo ha il fuoco.** Un widget dice se accetta testo, e dov'è il suo
cursore, con due hook nuovi di `Widget` (entrambi rispondono dallo stato salvato, senza allocare):

```rust
fn accepts_text(&self) -> bool { false }
fn ime_area(&self) -> Option<Rect> { None }
```

`Ui::text_input()` chiede al widget con il fuoco e risponde `Some(TextInput { area, reset })`
oppure `None`. La finestra lo chiede dopo ogni evento, esattamente come chiede la forma del
puntatore, e chiama il sistema solo quando la risposta è cambiata:

```rust
match (open.ime, wanted) {
    (_, None) => window.set_ime_allowed(false),
    (old, Some(new)) => {
        match old {
            None => window.set_ime_allowed(true),
            Some(old) if old.reset != new.reset => {
                window.set_ime_allowed(false);
                window.set_ime_allowed(true);
            }
            Some(_) => {}
        }
        // ... set_ime_cursor_area(position, size), logical pixels
    }
}
```

Così il metodo di input è acceso esattamente mentre un campo di testo ha il fuoco: altrove una
scorciatoia di un solo tasto tiene il suo tasto, e i candidati si aprono accanto al cursore e lo
seguono quando si sposta. `reset` è un contatore: un widget che vuole chiudere la composizione
chiama `cx.reset_ime()`, il contatore cambia e la finestra spegne e riaccende il metodo di input
(`winit` 0.30 non ha una chiamata che chiuda soltanto una composizione).

**Perché nulla viene scritto due volte.** Il timore di ADR-0047 TF6 era che alcune piattaforme
mandino il testo di un tasto sia come tasto sia come commit. Leggendo i sorgenti di `winit`
0.30.13 si vede che li tiene già separati ovunque: su X11 un tasto che il metodo di input lascia
passare è un evento di tasto con il suo testo, e un testo composto è solo un commit; su macOS un
commit arriva solo dopo un testo in composizione, e l'evento di quel tasto viene allora soppresso;
su Windows il risultato di una composizione è solo un commit; su Wayland ogni tasto passa dal
metodo di input, che lo inoltra oppure lo conferma. Quindi il campo inserisce entrambi, senza
filtro (regola (b)); l'altra regola, solo i commit, avrebbe perso tutti i tasti normali su X11 e
su macOS. Le prove a mano del proprietario con Fcitx5 lo hanno confermato il 2026-11-17.

**La composizione nel campo.** Il campo tiene il preedit separato dal suo testo, più una seconda
stringa, `composed`, con ciò che si vede: il testo prima della selezione, il preedit, il testo
dopo. Si ricostruisce solo quando uno dei due cambia, e mantiene la sua capacità:

```rust
fn compose(&mut self) {
    let text = self.editor.text();
    let selection = self.editor.selection();
    self.composed.clear();
    self.composed
        .push_str(text.get(..selection.start).unwrap_or_default());
    self.composed.push_str(&self.preedit);
    self.composed
        .push_str(text.get(selection.end..).unwrap_or_default());
}
```

Tutto ciò che si disegna e si misura (l'impaginazione, lo scorrimento, il cursore, la
descrizione per le tecnologie assistive) legge `shown()`, che durante la composizione è
`composed` e altrimenti il testo dell'editor; la modifica legge sempre l'editor. Un clic sul testo
mostrato viene riportato a una posizione del testo vero da `to_text_offset` (un clic sulla
composizione cade al suo inizio). Le regole, scelte con il proprietario:
- la composizione si mostra **al posto della selezione**, e il commit sostituisce la selezione
  (un passo di undo, raggruppato come la digitazione, perché passa da `type_text`);
- mentre è visibile, **ogni tasto appartiene al metodo di input**: il campo li inghiotte, così
  Invio non conferma il campo, Tab non sposta il fuoco, Backspace non modifica;
- un **clic** dentro il campo la chiude: il campo butta la sua copia e chiama `cx.reset_ime()`;
  quasi tutti i metodi di input la confermano allora al nuovo cursore;
- la perdita del fuoco, la disattivazione del campo, `Disabled` e un testo impostato
  dall'applicazione la buttano;
- ha sotto una linea di un pixel nel colore del testo, e una di due pixel sotto il segmento in
  conversione, quando il metodo di input lo indica (il cursore è allora nascosto, come in GTK e
  Qt);
- le tecnologie assistive ricevono il testo come si vede, composizione compresa, con il cursore
  dentro.

Giapponese, cinese e coreano per ora si vedono come quadratini: i font inclusi non li coprono e
non c'è ancora un font di riserva (ADR-0044 TX4). La finestra dei candidati, disegnata dal metodo
di input stesso, li mostra correttamente.

**Test e misure.** `tests/ime.rs` (dieci casi: quando serve il metodo di input, i candidati che
seguono il cursore, la composizione che non è il testo, il commit e il suo undo, la selezione, i
tasti normali che scrivono ancora, i tasti inghiottiti, il clic e il suo reset, ciò che butta una
composizione, le linee disegnate, controllate sui pixel); un caso in `tests/field_access.rs` (la
composizione descritta come si vede); uno in `tests/field_no_alloc.rs` (una composizione che
cresce, sposta il segmento e finisce non alloca nulla); test unitari di `ime_event`. Il benchmark
`field_preedit_update` (una lettera di pinyin in più nel pannello di riferimento, disegno e
accessibilità compresi) conta 0,457 M istruzioni, dentro gli 0,5 M di un tasto. Windows e macOS
sono solo compilati e provati dalla CI; il proprietario prova il metodo di input vero a mano con
Fcitx5 su KDE Wayland e su X11 attraverso XWayland.

#### Testi accorciati con i puntini

Passo F2.09f (precisazioni WJ1–WJ7 di ADR-0045 e una di ADR-0044; approvate dal proprietario il
2026-11-15), in `orchestra-text` (`src/elide.rs`, nuovo) e in `orchestra-ui`
(`src/widget/elide.rs`, nuovo; `label.rs`, `button.rs`, `toggle.rs`, `tree.rs`).

**Il problema.** Un controllo *chiede* la larghezza del suo testo intero, ma il genitore può
dargliene meno: un pannello stretto da un divisore, una colonna fissa. Fino a questo passo
disegnava comunque tutto il testo. Dentro un'area scorrevole il testo veniva tagliato al bordo
del pannello, a metà di una lettera (la correzione del ritaglio, qui sopra); altrove finiva sopra
i vicini. Ora una `Label` a una riga, un `Toggle` (casella e interruttore) e un `Button`
disegnano l'inizio del testo seguito dai puntini, "Reverb send le…", e mai nulla fuori dallo
spazio che hanno.

**La regola (`Shaper::elide` in `orchestra-text`).** Il testo si taglia in fondo, su un confine
di grafema (mai dentro una lettera con il suo accento, una sequenza di emoji o una bandiera), gli
spazi rimasti prima del taglio si tolgono, e la parte tenuta è la più lunga che entra. Se prima
dei puntini non entra nemmeno un grafema, restano i soli puntini; se non entrano neppure quelli,
non si disegna nulla. Il segno è il carattere unico U+2026, una costante tipografica uguale nelle
sei lingue (quindi non è una chiave dei cataloghi); un font che non lo ha riceve tre punti. Il
testo accorciato viene **impaginato di nuovo** come un solo run: tagliare i glifi già pronti
costerebbe meno ma sarebbe sbagliato, perché una legatura non si può tagliare a metà e
mancherebbe la crenatura accanto ai puntini.

**Come si trova il taglio.** Il controllo ha già il layout del testo intero (ci ha misurato). Le
sue posizioni del cursore dicono dov'è la penna a ogni confine di grafema, quindi la prima stima
è l'ultimo confine la cui posizione, più l'avanzamento dei puntini, entra ancora: senza
impaginare nulla. La stima viene poi impaginata con i suoi puntini e misurata; se entra, si prova
un grafema in più finché entra anche quello, altrimenti uno in meno finché entra. In pratica
sono due impaginazioni di un testo più corto dell'originale: la stima, e il candidato più lungo
di un grafema che dimostra che è la più lunga. La stringa accorciata e un layout di riserva sono
memoria di lavoro dello `Shaper`, quindi una volta cresciuti non si alloca nulla.

**Nei widget (`ElidedText`).** Un piccolo tipo tiene i due layout, il testo intero e quello
accorciato, per tutti e tre i controlli. `measure` impagina il testo intero e risponde con la sua
dimensione naturale, esattamente come prima: un controllo continua a chiedere lo spazio del suo
testo intero. `arrange`, che conosce il rettangolo davvero ricevuto, chiama `fit` con lo spazio
rimasto per il testo (la larghezza di un'etichetta; quella di un pulsante senza i margini
interni; quella di un interruttore senza l'indicatore e lo spazio, con l'indicatore che non si
restringe mai); `record` disegna `shown()`.

```rust
// In `arrange`, a control tells its text how much room it really got:
let room = rect.width() - 2.0 * cx.spacing().control_padding; // a button
self.layout.fit(cx, &self.text, STYLE, room);
// In `record`, it draws whatever was decided: the whole text, or its start and "…".
recorder.text(self.layout.shown(), origin, color);
```

Un testo che entra costa un confronto. Un adattamento alla stessa larghezza dell'ultima volta
risponde da ciò che è già tenuto (un passaggio di layout in cui è cambiato altro). Un'etichetta
che va a capo va a capo e non viene mai accorciata. Le tecnologie assistive ricevono sempre il
testo intero, perché il nome accessibile viene dalla stringa del controllo; ogni controllo
risponde anche a `is_elided()`, che un futuro suggerimento con il testo intero chiederà
(annotato in SCALETTA).

**Limiti.** Solo da sinistra a destra, come tutto il testo qui. Un testo a una riga che contiene
un a capo obbligato resta com'era. Il segnaposto di un campo di testo non viene accorciato (lo
ritaglia il campo). Il taglio al centro, per i percorsi dei file, arriverà quando servirà.

**Test.** `orchestra-text`, `tests/elide.rs`: undici casi scritti a mano (un testo che entra, un
taglio, lo spazio tolto, grafemi mai divisi, i soli puntini e poi nulla, spazi iniziali, un a
capo obbligato, un font senza i puntini, larghezze e dimensioni rifiutate, uno shaper
riutilizzato), tutte le larghezze di alcune etichette, e un test di proprietà con 600 testi, font
e larghezze casuali. Tutti contro un oracolo che non ha codice in comune con la libreria:
costruisce ogni stringa accorciata possibile, le impagina una per una e tiene la più lunga che
entra; il risultato della libreria deve essere uguale, glifo per glifo, al layout di quella
stringa. `tests/no_alloc.rs`: accorciare di nuovo gli stessi testi non alloca nulla.
`orchestra-ui`, `tests/eliding.rs` (dieci casi): il fotogramma viene disegnato e se ne leggono i
pixel, così "nulla è disegnato oltre il rettangolo" è verificato davvero, per un'etichetta, i due
interruttori e un pulsante (che tiene i margini interni e centra il testo accorciato); il testo
intero torna quando c'è di nuovo spazio; un testo nuovo e nuovi token del testo vengono
riadattati; i nomi accessibili restano interi; un'etichetta che va a capo va a capo.
`tests/widgets_no_alloc.rs`: trascinare un divisore che stringe un'etichetta, un interruttore e
un pulsante non alloca mai. Diciannove difetti iniettati apposta: diciassette presi; gli altri
due sono equivalenti (ammettere la fine del testo fra i candidati della prima stima, già esclusa
dal fatto che il testo è troppo largo, e non ricordare l'ultimo adattamento, che costa solo
tempo).

**Benchmark.** `elide_line` (`orchestra-text`): la riga di 40 caratteri accorciata al 60 % della
sua larghezza ≈ 149 000 istruzioni, circa 0,15 ms con la regola di F1.16c.
`splitter_drag_eliding` (`orchestra-ui`): un movimento di un divisore che stringe 40 etichette e
40 interruttori, tutti già accorciati, ciascuno accorciato di nuovo e il pannello disegnato:
**9,5 M istruzioni**, dentro i 33 M di un fotogramma. È il caso peggiore, un intero pannello di
testi troppo lunghi. I benchmark esistenti non si sono mossi (al massimo +0,13 %): un controllo
il cui testo entra non paga nulla.

#### I popup e il suggerimento

Il passo F2.11c (ADR-0048 AM11 e AM14) dà all'interfaccia ciò che si disegna **sopra** di lei: i
menu (il loro aspetto e i loro tasti arrivano in F2.11d) e il suggerimento. I file nuovi sono
`crates/ui/src/widget/popup.rs` (dove va un popup) e `crates/ui/src/widget/tooltip.rs` (il
riquadro del suggerimento); l'instradamento sta in `Ui` (`crates/ui/src/widget/ui.rs`).

**Strati nella lista di disegno (una precisione di ADR-0039 D1).** Finora i segmenti si
disegnavano nell'ordine della loro prima registrazione. Un popup non ci può convivere: un widget
aggiunto alla finestra mentre un menu è aperto verrebbe registrato per la prima volta *dopo* il
menu, e disegnato sopra di lui. Ogni segmento ora ha uno `layer` (0 per l'interfaccia principale),
fissato alla prima registrazione; la lista tiene i segmenti ordinati per strato, e uno nuovo si
inserisce dopo l'ultimo segmento del suo strato, trovato con una ricerca binaria:

```rust
let index = self
    .segments
    .partition_point(|segment| segment.layer <= layer);
self.segments.insert(index, Segment { id: Some(id), layer, ..Segment::default() });
```

Aggiungere in fondo (il caso normale) costa O(1); inserire sotto un popup sposta i segmenti sopra,
come una rimozione. `Ui` sceglie lo strato mentre registra: 0 per l'albero principale, 1, 2, …
per i menu aperti, `u32::MAX` per il suggerimento.

**I popup sono radici nella stessa arena.** Un menu si apre con `Ui::open_menu(widget, Popup {
anchor, side, owner }, list)`: la sua radice non ha genitore, quindi si dispone da sola, alla sua
misura naturale, e `popup::place` la mette dal lato preferito dell'ancora (sotto, o a destra per
un sottomenu), dall'altro lato quando non c'è spazio, e poi la spinge dentro la finestra (`winit`
0.30 non ha finestre popup su Wayland). Mentre un menu è aperto:
- il puntatore raggiunge solo i menu e il loro `owner` (il titolo di una barra dei menu); una
  pressione altrove li chiude tutti, viene consumata insieme al suo rilascio, e ogni proprietario
  riceve `WidgetEvent::MenuClosed`;
- i tasti vanno alla radice del menu più in alto, Tab non sposta nulla, il widget a fuoco tiene
  il fuoco (così Modifica agirà sul campo), e testo digitato e metodo di input sono spenti
  (`text_input()` risponde `None`);
- la finestra che perde il fuoco chiude tutti i menu. `Ui::close_menu` chiude un menu e i suoi
  sottomenu senza avvisare il proprietario.

Per ora i popup restano fuori dall'albero di accessibilità: il suggerimento non è per le
tecnologie assistive, e i menu si descriveranno da sé in F2.11d.

**Il suggerimento.** Un controllo risponde a `Widget::tooltip()`; etichetta, pulsante e
interruttori rispondono con il testo intero mentre è accorciato con i puntini:

```rust
fn tooltip(&self) -> Option<&str> {
    self.is_elided().then_some(self.text.as_str())
}
```

`Ui` fa partire un timer di 500 ms quando il puntatore arriva su un controllo così (una sveglia
sua, contata da `next_wakeup`), mostra il suggerimento 20 px sotto il puntatore, e mostra subito il
successivo se il puntatore raggiunge un altro controllo entro 500 ms da quando il precedente è
sparito. Un tasto, una pressione o la rotella lo nascondono (il tasto fa comunque il suo lavoro:
Esc chiude anche un dialogo), e il suggerimento di quel controllo non torna finché il puntatore
non ne esce; il puntatore può spostarsi sul suggerimento. Il widget del suggerimento si crea una
volta e resta nascosto, quindi mostrare e nascondere non allocano
(`showing_and_hiding_tooltips_never_allocates`). Disegna `text` in `size-small` su
`surface-overlay`, con un `border`, il raggio degli angoli del tema, largo al massimo 320 px, e
**senza ombra**: con l'ombra dei popup, mostrare un suggerimento costava 15,4 M istruzioni, perché
la cache delle ombre di ADR-0043 ha come chiave la posizione esatta e un suggerimento si apre sotto
il puntatore (scelta B del proprietario; in F2.11d2a l'hanno persa anche i menu). La sua posizione è arrotondata ai
pixel interi, così i glifi arrivano dalla cache dei glifi. Test e scenari degli screenshot leggono ciò che è mostrato con
`Ui::tooltip_text()` e `Ui::tooltip_rect()` (entrambi `None` finché nessun suggerimento è visibile).

**Test e benchmark.** `crates/ui/tests/popups.rs` copre gli strati (un widget aggiunto sotto un
menu aperto si disegna sotto di lui), il posizionamento, la pressione fuori, il proprietario,
tasti e fuoco, i sottomenu, il fuoco della finestra, e tempi, chiusura e passaggio del puntatore
del suggerimento, con orari inventati. I benchmark `tooltip_show`, `tooltip_hide` e
`first_record_under_a_menu` misurano, sul pannello reale: 2,0 M istruzioni per mostrare un
suggerimento in un punto nuovo (glifi e riquadro disegnati lì per la prima volta), 0,23 M nello
stesso punto, 0,14 M per nasconderlo, 0,35 M per registrare un widget sotto un menu aperto. Lo
scenario degli screenshot `demo-tooltip` mostra il suggerimento di un pulsante accorciato nella
finestra dimostrativa stretta a 200 px (`TOOLTIP_SCENE_WIDTH`), verificato da un test di
`crates/app/tests/demo.rs`.

#### Azioni e scorciatoie

Il passo F2.11d1 (ADR-0048 AM1–AM8, AM13) aggiunge le **azioni**: le cose che una voce di menu,
una scorciatoia o un pulsante richiamano per nome (Annulla, Salva, Schermo intero). Non si
chiamano *comandi* perché quella parola è dei cambiamenti del documento (ADR-0026); un'azione che
cambia il documento produrrà un comando, un passo di annullamento. Il meccanismo generico sta nel
nuovo modulo privato `crates/ui/src/action/` di `orchestra-ui`, che non sa nulla di musica;
l'elenco concreto delle azioni del programma sta in `crates/app/src/actions.rs`.

**Che cos'è una scorciatoia** (`action/shortcut.rs`). Una `Shortcut` è fatta dei modificatori
astratti (`Modifiers`: *Primary* è Ctrl o ⌘) più un `ShortcutKey`, sempre normalizzata da
`Shortcut::new`, così due grafie della stessa pressione sono uguali e hanno lo stesso hash:
- una lettera, in qualunque scrittura con maiuscole e minuscole, resta in minuscolo e Shift è un
  modificatore a sé: Ctrl+Maiusc+Z è `Primary+Shift+z` sia che il layout abbia riportato "Z" sia
  "z";
- una cifra ASCII diventa `ShortcutKey::Digit`, la riga dei numeri; il tastierino è
  `ShortcutKey::Numpad`;
- ogni altro carattere (punteggiatura, simboli) resta com'è prodotto e **Shift si toglie** (scelta
  A del proprietario): ⌘? è `Primary+?` e scatta sia che il layout chieda Shift per "?" (US) sia
  di no;
- un tasto con nome (F1, una freccia) è `ShortcutKey::Named`.

```rust
} else if has_case(character) {
    ShortcutKey::Character(lower(character))
} else {
    // The character already says whether Shift was needed (precision A).
    modifiers.shift = false;
    ShortcutKey::Character(character)
}
```

**Il tasto fisico e i due ripieghi.** `InputEvent::Key` porta ora anche `physical`, un
`PhysicalKey` (precisione di ADR-0040 W5): hanno un nome solo le posizioni che servono alle
scorciatoie, le 26 lettere e le dieci cifre dove le ha il layout US, e le cifre del tastierino;
ogni altro tasto è `Other`. `candidates(key, physical, modifiers)` trasforma una pressione in al
massimo due scorciatoie, provate in quest'ordine: quella **logica**, poi un **ripiego per
posizione**:
- la riga dei numeri vale come la sua cifra su ogni layout, così sull'AZERTY francese il tasto che
  scrive "&" (e "1" con Shift) è anche la cifra 1, come servirà all'inserimento passo passo
  (F2.22);
- una lettera fuori dalla scrittura latina (cirillico, greco…) vale anche come la lettera US nella
  stessa posizione, così Ctrl+Z annulla anche con un layout russo. "Latina" è una piccola tabella
  di intervalli Unicode, sufficiente per ogni layout latino, invece di un crate per le scritture
  Unicode.

Viene prima la scorciatoia logica: chi ha assegnato `Primary+/` sul QWERTZ tedesco (dove "/" è
Shift+7) ottiene la sua azione, e solo una pressione che non corrisponde a nulla ripiega sulla
posizione.

**Tasti fissi** (`Shortcut::is_fixed`, scelta B del proprietario). Nessuna azione può prendere
Tab, le frecce, Invio, Esc o Spazio senza modificatori o con il solo Shift (la navigazione dei
widget), F10 e Shift+F10, il tasto Menu (`NamedKey::ContextMenu`, nuovo), su Linux e Windows
Alt+lettera (i mnemonici dei menu, F2.11d2), e su macOS ⌘H, ⌥⌘H e ⌘M, le scorciatoie delle voci di
menu del sistema (F2.11e2: macOS le esegue prima che la finestra veda il tasto, quindi un'azione
che ne ricevesse una non partirebbe mai). Con *Primary* le frecce restano libere (Ctrl+↑ nella
partitura). I tasti di modifica di un campo di testo non vengono rifiutati: dentro un campo vince
comunque il campo.

**Il registro** (`action/registry.rs`). Un solo `Registry` per tutto il programma, fatto per una
`Platform` (scelta per valore, così i test su Linux costruiscono le tabelle di tutte e tre).
Contiene:
- i **contesti**: `Context::GLOBAL` e quelli aggiunti con `add_context("notation")`;
- le **azioni**, registrate con un `ActionSpec` (un identificatore stabile `gruppo.nome`, la
  chiave Fluent del nome, il contesto, i `Defaults` delle tre piattaforme, se un tasto tenuto
  premuto la ripete, e il suo `EditRole` se è un'azione di modifica standard) e ritrovate con un
  `ActionId`, un piccolo indice: mentre si gestiscono i tasti non si confronta né si fa l'hash di
  nessuna stringa;
- lo **stato** di ogni azione (`ActionState`: abilitata, spuntata);
- la **ricerca**, una mappa hash da (contesto, scorciatoia) ad `ActionId`, con l'FxHash della
  cache dei glifi: circa 180 istruzioni per prova (`registry_lookup`, 1 024 prove in 186 382).

`register` rifiuta identificatori malformati o ripetuti, contesti sconosciuti, tasti fissi e due
azioni dello stesso contesto con la stessa scorciatoia: un programma con le proprie tabelle
sbagliate fallisce nei suoi test, mai nelle mani di un utente. Una scorciatoia di contesto che
copre una globale è ammessa. Le scorciatoie dell'utente (AM7) esistono nell'API finché non arriva
il file delle impostazioni (F2.12): `set_shortcuts` (tutto o niente, rifiuta conflitti e tasti
fissi), `restore`, `restore_all`, `overrides` (solo le differenze dalle predefinite, ciò che il
file salverà) e `load_overrides`, che applica le voci di un file facendo **vincere la voce
successiva** in un conflitto, scarta i tasti fissi, tiene le azioni sconosciute per riscriverle e
restituisce dei `LoadWarning` invece di fallire.

**Il percorso di un tasto in `Ui`** (`widget/ui.rs`). L'applicazione consegna il registro e il
messaggio che esegue un'azione:

```rust
ui.set_actions(registry, DemoMessage::Action);
```

Una pressione va ancora al widget a fuoco e risale; solo se nessuno la gestisce (e non è Tab)
viene cercata. I **contesti attivi** si raccolgono dal widget a fuoco fino alla radice
(`Widget::context()`, nuovo, `None` di default; al massimo otto, in un array fisso), dal più
interno, con *Global* per ultimo; in ogni contesto si prova la scorciatoia logica prima del
ripiego. Quando si trova un'azione la pressione è consumata, le sue ripetizioni la rieseguono solo
se è *ripetibile*, e anche il rilascio è consumato (confrontato solo per tasto, perché i
modificatori possono essere rilasciati prima). Un'azione disabilitata non fa nulla; una abilitata
diventa il messaggio dell'applicazione, nella stessa coda dei messaggi dei widget. Con un menu
aperto non si cerca nessuna scorciatoia (i tasti sono del menu).

**Le azioni di Modifica su un campo a fuoco (AM13).** Taglia, Copia, Incolla, Seleziona tutto,
Annulla e Ripristina portano un `EditRole`. Prima di eseguirne una, `Ui` chiede al widget a fuoco
`Widget::edit_state(role)` (nuovo): `None` vuol dire "non è affar mio" e l'azione la esegue
l'applicazione; `Some(true)` vuol dire che la fa il widget, che riceve `WidgetEvent::Edit(role)`
(nuovo); `Some(false)` vuol dire che la prende ma ora non può farla, quindi non parte nulla. Il
campo di testo risponde dal suo editor (Copia e Taglia vogliono una selezione, Annulla e
Ripristina la sua cronologia locale) ed esegue l'azione sullo stesso percorso dei suoi tasti:

```rust
fn edit_state(&self, role: EditRole) -> Option<bool> {
    ...
    Some(match role {
        EditRole::Cut | EditRole::Copy => !self.editor.selection().is_empty(),
        EditRole::Paste | EditRole::SelectAll => true,
        EditRole::Undo => self.editor.can_undo(),
        EditRole::Redo => self.editor.can_redo(),
    })
}
```

Così, con il fuoco in un campo, Annulla non arriva mai al documento, anche dopo che l'utente ha
spostato Annulla su un altro tasto. `Ui::action_state(id)` dà lo stato che un menu mostrerà
(F2.11d2): quello del registro, o quello del campo per queste sei.

**Cosa si chiede alla finestra** (precisione di ADR-0040). `WindowApp::take_window_request`
(nuovo, `None` di default) permette all'app di chiedere alla finestra una `WindowRequest`: `Close`
oppure `ToggleFullScreen` (senza bordi sul monitor corrente). La finestra chiede dopo ogni evento
della finestra, finché l'app non ha più nulla.

**Le azioni del programma** (`crates/app/src/actions.rs`). `registry(platform)` registra le
quattordici azioni di AM6 con le loro predefinite (Ctrl+Z, Ctrl+Maiusc+Z e su Windows anche
Ctrl+Y, Ctrl+X/C/V/A, Ctrl+N/O/S, Ctrl+Maiusc+S, Ctrl+Q tranne che su Windows dove Alt+F4 è del
sistema, Ctrl+, per le Preferenze, F11 o ⌃⌘F per Schermo intero, F1 o ⌘? per l'Aiuto). Per la
scelta E del proprietario, Esci e Schermo intero funzionano nella finestra dimostrativa; Nuovo,
Apri, Salva, Salva come, Preferenze e Aiuto sono registrate ma disabilitate finché non esiste ciò
che fanno; le azioni di modifica agiscono sul campo Nome traccia e fuori sono disabilitate. Il
nome di ogni azione è la chiave Fluent della sua voce di menu (`menu-edit-undo`,
`menu-file-save-as`, …), tradotta nei sei cataloghi dopo la ricerca nei cataloghi distribuiti di
MuseScore e di Ardour, registrata nel glossario (dodici termini nuovi; *Salva come*, *Nuevo* in
spagnolo e *Vollbild* in tedesco sono segnati per la revisione dei madrelingua).

**Test e benchmark.** `crates/ui/src/action/tests.rs` copre la normalizzazione, i candidati con
pressioni inventate di AZERTY, russo, greco e QWERTZ, il tastierino, i tasti fissi sulle tre
piattaforme, la registrazione, le scorciatoie dell'utente e le regole di caricamento.
`crates/ui/tests/actions.rs` fa passare le azioni da `Ui`: un tasto che nessun widget gestisce, un
rilascio consumato, le ripetizioni, il contesto di una vista che copre una scorciatoia globale,
un'azione disabilitata, i ripieghi, e Annulla e Copia su un campo a fuoco (anche dopo aver
spostato Annulla su Ctrl+U). `widgets_no_alloc.rs` verifica che eseguire azioni dalla tastiera non
allochi; `crates/app/tests/actions.rs` costruisce il registro del programma sulle tre
piattaforme, trova ogni nome nelle sei lingue e verifica che F11 e Ctrl+Q arrivino alla finestra.
Il benchmark `shortcut_press` misura un Ctrl+S intero (pressione, risalita, contesti, ricerca,
messaggio, rilascio consumato) sul pannello di 200 widget: 26 174 istruzioni.
Le scorciatoie dell'utente si scrivono nel file delle impostazioni con `Shortcut::settings_text`
e si rileggono con `Shortcut::from_settings_text` (vedi "Il file delle impostazioni").

#### Menu e menu contestuali

Il passo F2.11d2a (ADR-0048 AM9, AM11–AM13) disegna i primi menu veri: i **menu contestuali**, con
la tastiera, il puntatore, i sottomenu e l'accessibilità, costruiti da **un modello unico dei
menu** che la barra dei menu (F2.11d2b) e `muda` su macOS (F2.11e) condivideranno. I file nuovi sono
`crates/ui/src/action/label.rs` (una scorciatoia scritta per le persone),
`crates/ui/src/widget/menu.rs` (il modello e i due widget di un menu disegnato) e
`crates/ui/src/widget/ui/menus.rs` (che cosa fa un menu, un modulo figlio di `Ui`).

**Una scorciatoia scritta per le persone** (scelta S1). `Shortcut::write_label(platform, names,
out)` scrive una scorciatoia nello stile della piattaforma. Su Linux e Windows i nomi dei tasti
sono **tradotti** e uniti da "+", con i modificatori in un ordine fisso (Ctrl, Alt, Maiusc, poi il
tasto col logo: Super su Linux, Win su Windows) e la lettera in maiuscolo: "Ctrl+Shift+S",
"Strg+Umschalt+S", "Ctrl+Maiusc+S". Su macOS i simboli di Apple nell'ordine di Apple, senza
separatore: "⇧⌘S", "⌃⌘F". I nomi vengono dai cataloghi attraverso `KeyNames`, chiesti una volta
sola per ogni tasto:

```rust
let keys = KeyNames::new(|key| {
    key_name(localizer, key).unwrap_or_else(|failure| {
        error.get_or_insert(failure);
        String::new()
    })
});
```

Ogni nome è stato cercato nelle traduzioni di GTK e di Qt e nell'elenco localizzato delle
scorciatoie di Windows di Microsoft, e registrato nel glossario (da `key_ctrl` a `key_numpad`, 23
voci). I messaggi `key-function` (F1–F24) e `key-numpad` ricevono il numero come argomento di
Fluent; l'app toglie i segni invisibili di isolamento che Fluent mette attorno all'argomento,
perché il nome di un tasto finisce nell'albero dell'accessibilità.

**I testi nel registro e ciò che è cambiato** (scelte S1, S3). `Registry::set_texts(keys, name)`
conserva il nome di ogni azione e il testo della sua **prima** scorciatoia (`name_text`,
`shortcut_text`), riscritti solo quando cambiano la lingua o le scorciatoie di quell'azione: un
menu che si apre li copia e non formatta nulla. Ogni cambio di stato, di scorciatoie o di testi
accende il bit dell'azione in un insieme di bit dimensionato alla registrazione;
`Registry::drain_changed` consegna le azioni segnate e cancella i segni. L'interfaccia lo svuota
all'inizio di ogni frame e aggiorna le voci dei menu aperti; `muda` leggerà gli stessi segni.

**Il modello dei menu** (AM9). Un `MenuModel` è un elenco di `MenuItem`: un'azione (nome,
scorciatoia, stato e spunta sono del registro), un sottomenu (un nome, già tradotto, e le sue voci)
o un separatore, ciascuno con un `MenuRole` facoltativo che userà solo macOS. Si costruisce con
poche chiamate:

```rust
pub fn field_menu(ids: &ActionIds) -> MenuModel {
    MenuModel::new()
        .action(ids.undo)
        .action(ids.redo)
        .separator()
        .action(ids.cut)
        .action(ids.copy)
        .action(ids.paste)
        .separator()
        .action(ids.select_all)
}
```

**I widget** (`widget/menu.rs`). `Ui::open_menu_model(model, popup, from_keyboard, list)` apre uno
strato di menu (lo strato dei popup di F2.11c) la cui radice è un `MenuPanel` (il riquadro:
`surface-overlay`, un `border` e gli angoli del tema, **senza ombra**: la scelta B del
proprietario, vedi sotto) con un `MenuEntry` per voce. **Ogni voce è un widget a sé**, così spostare l'evidenziazione registra di nuovo due voci. Le
voci non gestiscono eventi: che cosa fa un menu lo decide l'interfaccia, come per il suggerimento,
e dice a ogni voce come apparire. Una voce è alta `control-height`, con il nome a sinistra e la
scorciatoia a destra in `text-muted` (in `text` quando è evidenziata: `text-muted` su
`control-hover` non è una coppia di contrasto controllata), una freccia per un sottomenu, un segno
di spunta in una colonna quando il menu ha un interruttore; una voce disabilitata si disegna in
`text-disabled`.

**La tastiera** (AM12). Con in cima un menu costruito da un modello, i tasti sono suoi: Su e Giù
spostano l'evidenziazione, ricominciando dall'altra parte e saltando separatori e voci
disabilitate; Home e Fine; Invio o Spazio scelgono; Destra apre un sottomenu con la prima voce
evidenziata, Sinistra ed Esc lo chiudono; Esc chiude il primo menu. Ogni altro tasto è consumato.
Un menu aperto dalla tastiera parte con la prima voce abilitata evidenziata, uno aperto dal
puntatore senza nessuna.

**Il puntatore** (AM12). Passare su una voce la evidenzia. Fermarsi su una voce di sottomenu per
`SUBMENU_DELAY` (250 ms, una sveglia dell'interfaccia) apre il suo sottomenu; spostarsi su un'altra
voce chiude un sottomenu aperto dopo lo stesso ritardo, così attraversare una voce vicina andando
verso il sottomenu non lo fa perdere. Una pressione su una voce di sottomenu lo apre subito. La
scelta avviene al **rilascio**, così funziona premi-trascina-rilascia, ma solo quando la catena di
menu è **armata** (una pressione al suo interno, o un movimento del puntatore da quando si è
aperta): altrimenti un menu contestuale che si apre alla pressione, sotto il puntatore,
sceglierebbe una voce al rilascio della stessa pressione che l'ha aperto.

**La scelta** (AM13). Si chiudono tutti i menu della catena e l'azione parte sulla strada della
scorciatoia (`Ui::invoke`): un'azione di modifica va al widget con il fuoco, che l'ha tenuto, così
Copia nel menu di un campo di testo copia la selezione del campo.

**I menu contestuali.** Un widget risponde `Widget::context_menu()` (nuovo, `None` di
predefinito). L'interfaccia lo apre con il tasto secondario quando nessun widget l'ha gestito,
**alla pressione su Linux e macOS, al rilascio su Windows**; con il tasto Menu o Maiusc+F10, al
widget (al cursore per un campo di testo); e per lo `ShowContextMenu` di AccessKit. Un clic lo apre
sotto il puntatore, arrotondato ai pixel logici interi. Il campo di testo riceve un menu con
`with_context_menu(model)`; una pressione secondaria gli dà il fuoco, lascia la selezione se cade
al suo interno e altrimenti sposta lì il cursore, e resta non gestita perché il menu si apra.
Nella finestra di prova il campo Nome traccia ha il menu di modifica del programma
(`actions::field_menu`).

**Accessibilità** (AM12). I menu aperti sono figli del nodo della finestra, dopo la radice; il
nodo della finestra si manda di nuovo ogni volta che un menu si apre o si chiude. Un pannello è un
`Menu`, una voce un `MenuItem` o un `MenuItemCheckBox`, con la scorciatoia in `keyboard_shortcut`,
il posto fra le voci (`position_in_set`, `size_of_set`) e, per un sottomenu, `has_popup` ed
`expanded`; un separatore è un nodo nascosto. Mentre un menu è aperto il fuoco dell'accessibilità
è la sua voce evidenziata, anche se il fuoco della tastiera dell'interfaccia resta sul campo. Il
clic di AccessKit su una voce la sceglie.

**Puntini e voce della guida** (scelta S2). Le voci che aprono una finestra finiscono con i puntini
nei cataloghi ("Apri…", "Salva come…", "Preferenze…", U+2026, senza spazio prima in nessuna
lingua). La voce di Aiuto che apre la guida ora si chiama "Guida per l'utente" ("User guide"),
come i sottotitoli delle guide stesse.

**Test e benchmark.** `crates/ui/tests/menus.rs` (16 test) scrive scorciatoie sulle tre
piattaforme in due lingue, controlla i testi e i segni del registro e guida il menu contestuale di
un campo: aperto alla pressione su Linux e al rilascio su Windows, dal tasto Menu, da Maiusc+F10 e
da una tecnologia assistiva; il cammino della tastiera; i sottomenu con i tasti e con il puntatore,
con tempi inventati (anche il movimento in diagonale); un rilascio sotto un menu appena aperto che
non sceglie nulla finché il puntatore non si muove; le voci disabilitate; uno stato cambiato a menu
aperto; l'albero dell'accessibilità. `widgets_no_alloc.rs` controlla che muoversi dentro un menu
aperto non allochi; `crates/app/tests/actions.rs` controlla le scorciatoie nelle sei lingue, i
puntini e il menu del campo. La scena degli screenshot `demo-context-menu` mostra il menu del campo
Nome traccia con Copia evidenziato. I benchmark `context_menu_open` e `menu_highlight_move`
misurano, sul pannello vero: 4,6 M istruzioni per aprire il menu dove non ne era mai stato
disegnato uno, 0,71 M dove sì, 0,17 M per spostare l'evidenziazione. Con l'ombra dei popup erano
27,1 M, 4,0 M e 0,82 M: l'ombra si ricalcolava a ogni posto nuovo (la sua cache usa la posizione
esatta) e si ridisegnava sotto il pannello opaco a ogni ridisegno. Dopo le misure e gli screenshot
dei due aspetti (un effetto leggero nel chiaro, quasi nulla nello scuro) il proprietario ha scelto
**B: niente ombra sui menu**, come sul suggerimento.

#### La barra dei menu e i mnemonici

Il passo F2.11d2b (ADR-0048 AM9, AM10, AM12) disegna la **barra dei menu** di Linux e Windows e dà a
ogni titolo e voce un **mnemonico**. Il file nuovo è `crates/ui/src/widget/ui/bar.rs` (che cosa fa
la barra, un altro modulo figlio di `Ui`); i widget della barra, `MenuBar` e `BarTitle`, stanno in
`crates/ui/src/widget/menu.rs`.

**Aggiungere una barra.** `Ui::add_menu_bar(parent, model, props)` aggiunge una `MenuBar` con un
`BarTitle` per ogni sottomenu di un `MenuModel`; ogni sottomenu ora ha anche un mnemonico
(`MenuModel::submenu(name, mnemonic, items)`). I menu della barra sono normali menu del modello,
aperti sotto il loro titolo con la barra come proprietaria, così il puntatore raggiunge ancora i
titoli mentre uno è aperto. Nella finestra di prova sta in cima, da bordo a bordo, su Linux e
Windows:

```rust
let model = actions::menu_bar(actions?, texts);
let root = ui.root();
ui.add_menu_bar(
    root,
    &model,
    LayoutProps::default().width(Length::Fill(1.0)),
)
.ok()
```

`actions::menu_bar` costruisce File (Nuovo, Apri…, Salva, Salva come…, Esci), Modifica (Annulla,
Ripristina, Taglia, Copia, Incolla, Seleziona tutto, Preferenze…), Vista (Schermo intero) e Aiuto
(Guida per l'utente), con Formato prima di Aiuto da F2.22d1 e Aggiungi prima di Formato da F2.22d2a; le azioni che ancora non esistono sono mostrate disabilitate. Su macOS la
finestra di prova non ha la barra finché non arriva `muda` (F2.11e).

**La tastiera.** F10, oppure **Alt premuto e rilasciato da solo**, porta la tastiera sul primo
titolo (la barra è *attiva*); Sinistra e Destra si spostano fra i titoli, Giù, Su, Invio o Spazio
aprono il menu del titolo con la prima voce abilitata evidenziata, la lettera di un titolo lo apre,
Esc, F10, Tab o Alt la lasciano. "Da solo" vuol dire senza nulla in mezzo: `NamedKey::Alt` (nuovo)
arma il rilascio solo se prima non arrivano altri tasti, pressioni o rotelle, così Alt+Tab e
Alt+trascinamento non aprono mai la barra. In un menu della barra Sinistra e Destra passano al menu
del titolo vicino (Destra apre prima un sottomenu, se la voce ne ha uno), Esc torna al titolo, un
secondo Esc esce.

**Alt+lettera prima del widget con il fuoco** (una precisione di AM4 e AM8). Alt+lettera, senza Ctrl
né Super, si cerca fra i titoli **prima** che il widget con il fuoco riceva il tasto: altrimenti un
campo di testo prenderebbe Alt+E come testo. `AltGr` continua a scrivere, perché non è Alt (Ctrl+Alt
su Windows, un tasto a sé su Linux).

**I mnemonici** (AM10). Ogni messaggio dei menu ha un attributo `.mnemonic` nei cataloghi:

```
menu-edit = Modifica
    .mnemonic = m
```

Il nuovo `Localizer::format_attribute(id, attribute, args)` lo legge; `Registry::set_mnemonics`
conserva la lettera di ogni azione (in minuscolo) accanto al nome. Dentro un menu aperto la lettera
da sola (o con Alt) sceglie la sua voce; sulla barra apre il suo titolo. Le lettere sono
**sottolineate solo mentre Alt è premuto o mentre la barra si usa dalla tastiera**
(`Ui::mnemonics_underlined`), mai su macOS, e la sottolineatura va sotto la prima occorrenza della
lettera **all'inizio di una parola**, altrimenti sotto la prima in assoluto ("Salva **c**ome…",
"Speichern **u**nter…"). Le tecnologie assistive ricevono la lettera come `access_key`. Le lettere
sono state scelte dai cataloghi di MuseScore dove le nostre parole sono le stesse e registrate nel
glossario (`menu_mnemonics`); un test controlla, nelle sei lingue, che ognuna sia una lettera del
suo nome e unica fra le voci vicine.

**Il puntatore.** Una pressione su un titolo apre il suo menu, una seconda pressione sul titolo
aperto lo chiude, e mentre un menu della barra è aperto passare su un altro titolo apre quello.
Premi-trascina-rilascia da un titolo funziona come in ogni menu. Scegliere una voce, o premere
fuori, lascia la barra.

**Accessibilità.** La barra è un nodo `MenuBar`; i suoi titoli sono `MenuItem` con `has_popup`,
`expanded` e la loro `access_key`. Mentre la barra è attiva il fuoco dell'accessibilità è il suo
titolo; il clic di AccessKit su un titolo apre il suo menu.

**Test e benchmark.** `crates/ui/tests/menu_bar.rs` (8 test): il puntatore sui titoli, F10 e le
frecce, le lettere sulla barra e in un menu, Alt da solo (e non con un tasto, una pressione o Ctrl
in mezzo), Alt+lettera prima di un campo con il fuoco lasciando stare `AltGr`, le sottolineature,
macOS senza barra, l'albero dell'accessibilità. Due bug iniettati (Alt+lettera dopo il campo, una
pressione che non disarma Alt) sono stati colti. `crates/app/tests/actions.rs` controlla i
mnemonici nelle sei lingue e la barra della finestra di prova dalla tastiera. La scena
`demo-menu-bar` mostra il menu File aperto dalla tastiera con le lettere sottolineate. Il benchmark
`bar_menu_switch` misura lo spostamento del puntatore da File a Modifica con il menu File aperto
(un menu chiuso, l'altro aperto dove non ne era mai stato disegnato uno): 6,7 M istruzioni.

#### La barra dei menu di sistema (macOS)

Il passo F2.11e1 (ADR-0048 AM9, ADR-0036 B5) dà a macOS la sua barra dei menu, in cima allo
schermo, costruita da `muda` con lo stesso modello dei menu della barra disegnata di Linux e
Windows. I file nuovi sono `crates/ui/src/platform/menu/mod.rs` (una descrizione dei menu, su ogni
piattaforma), `crates/ui/src/platform/menu/muda.rs` (solo macOS) e
`crates/ui/src/widget/ui/system.rs` (la parte dell'interfaccia).

**Prima una descrizione.** `Ui::system_menu(model, app_name, texts)` trasforma il modello in un
`SystemMenu`: nome, prima scorciatoia e stato di ogni azione presi dal registro.
`SystemMenu::for_macos` poi sposta le voci con ruolo Informazioni, Preferenze o Esci nel **menu
dell'applicazione**, il primo, col nome del programma, e riordina i menu che hanno lasciato (nessun
separatore a un'estremità, mai due di fila, nessun sottomenu vuoto). I ruoli stanno nel modello
stesso:

```rust
.action(ids.quit)
.role(MenuRole::Quit);
```

La descrizione è fatta di dati semplici, così la CI di Linux controlla che cosa mostrerà il Mac.

**Le voci del sistema** (F2.11e2). Ogni programma per Mac ha le stesse voci intorno alle nostre, e
`for_macos` le aggiunge nell'ordine di Apple:

```text
Settings…            ⌘,    (our Preferences action, named the macOS way)
───────────────
Services             ▸
───────────────
Hide Orchestra       ⌘H
Hide Others         ⌥⌘H
Show All
───────────────
Quit Orchestra       ⌘Q    (our Quit action, with the program's name)
```

e un menu **Finestra** prima di Aiuto (Contrai ⌘M, Ridimensiona, una linea, Porta tutto in primo
piano), a cui macOS aggiunge l'elenco delle finestre; se un giorno il modello avrà un suo
sottomenu con il ruolo Finestra, le voci del sistema andranno all'inizio di quello. Sono
`SystemItem::System { command, name }`: le esegue il sistema, nessuna nostra azione parte, e
`muda` le costruisce con le sue voci predefinite (`PredefinedMenuItem::hide`, `minimize`,
`bring_all_to_front`…), che portano le scorciatoie di macOS. Non c'è ancora la voce Informazioni:
arriva come azione vera con la sua finestra (F2.12).

I nomi sono nostri, perché macOS non traduce le voci che un programma costruisce da sé e quelli
predefiniti di `muda` sono in inglese. L'app li legge dai cataloghi in un `SystemTexts`
(`orchestra_app::system_texts`); i messaggi nominano il programma con `{ app-name }`, così ogni
lingua lo mette dove vuole:

```fluent
menu-mac-quit = Esci da { app-name }
```

(`{ app-name } beenden` in tedesco). I segni di isolamento di Fluent intorno al riferimento si
tolgono. Le parole sono quelle di Apple in ogni lingua (i menu di macOS di Firefox e le guide di
Apple, voci del glossario `mac_*`), comprese le maiuscole dei nomi inglesi ("Hide Others"), così
coincidono con quelle di ogni altro programma per Mac.

**`muda`.** Su macOS la finestra installa la descrizione una volta, quando il ciclo degli eventi
gira: sottomenu, voci (voci con spunta per gli interruttori) e separatori, ogni voce d'azione con
il suo stato e la sua scorciatoia come `KeyAccelerator`, cioè il tasto **logico**, così ⌘? è il
carattere "?" e funziona su ogni disposizione di tastiera. Il menu Aiuto è affidato al sistema. Il
menu predefinito di `winit` è spento (`with_default_menu(false)`), altrimenti i due si
contenderebbero la barra. Altrove `install` risponde `None`.

**Scegliere una voce.** `muda` richiama sul thread principale; la finestra manda
`ShellEvent::MenuAction` attraverso il suo proxy (ADR-0040 W3) e l'app la esegue con
`Ui::run_action`, sulla strada delle scorciatoie: Copia va al campo con il fuoco (AM13), Esci
diventa il messaggio dell'applicazione.

**Gli stati** (scelta 3a). I segni delle azioni cambiate nel registro restano con un solo lettore,
l'interfaccia, che li svuota a ogni frame; quando esiste un menu di sistema li conserva anche per la
finestra, che li ritira dopo ogni gruppo di eventi (`Ui::take_menu_updates`) e li comunica a
`muda`. Le sei azioni di modifica cambiano con il campo che ha il fuoco senza che il registro lo
sappia, quindi nello stesso momento i loro stati si confrontano con quelli che il menu ha ricevuto
l'ultima volta.

**Test.** `crates/ui/src/platform/menu/tests.rs` controlla il menu dell'applicazione con le voci
del sistema e le voci con ruolo rinominate, il menu Finestra (prima di Aiuto, in fondo senza Aiuto,
o unito a quello del modello), il riordino, e le scorciatoie tradotte nei modificatori e nei tasti logici di macOS;
`crates/ui/tests/system_menu.rs` la descrizione costruita dall'interfaccia, gli stati consegnati
una volta sola (anche Copia che segue la selezione del campo) e un'azione eseguita dal menu di
sistema. `crates/ui/tests/system_menu_macos.rs` costruisce davvero il menu con `muda` nella CI di
macOS: ha un `main` suo, perché i menu di AppKit si creano sul thread principale, e risponde al
`--list` di `nextest`, così gira dentro `cargo xtask check`.
`crates/app/tests/actions.rs` controlla i nomi nei sei cataloghi (il nome del programma in Nascondi
ed Esci, nessun segno di isolamento, i puntini di Impostazioni) e che nessuna azione abbia ⌘H, ⌥⌘H
o ⌘M.

**Un errore tipizzato (settima revisione del codice, R2.1).** `build_system_menu` e il modulo che
costruisce il menu con `muda` restituivano una semplice `String` quando `muda` rifiutava una voce.
Ora restituiscono `SystemMenuError`, un enum esaustivo (ADR-0034): `Shortcut { item, message }`
quando la scorciatoia di una voce è rifiutata, `Append { item, message }` quando non si può
aggiungere una voce, un sottomenu o un separatore, con il nome della voce e il messaggio di `muda`.
Esiste solo su macOS, come il codice che lo produce.

#### La nostra barra del titolo (Wayland senza la cornice del compositore)

Il passo F2.11b2 (ADR-0049) disegna la nostra barra del titolo **solo dove il sistema non disegna
la cornice**: su Wayland quando il compositore non dà decorazioni (GNOME); X11, KDE e sway su
Wayland, Windows e macOS tengono la cornice del sistema. I file nuovi sono
`crates/ui/src/platform/decorations/` (la decisione e la sonda Wayland),
`crates/ui/src/widget/titlebar.rs` (la barra e i suoi pulsanti) e `crates/ui/src/widget/ui/title.rs`
(la parte dell'interfaccia).

**Chi disegna la cornice.** `winit` non dice se il compositore ha accettato di disegnare la
cornice, quindi prima che la finestra esista `orchestra_ui::decorations()` lo chiede: una seconda
connessione breve (`wayland-client`, `wayland-protocols`, già nell'albero tramite `winit`) crea una
finestra che non riceve mai un buffer, chiede le decorazioni del server e legge la modalità che il
compositore risponde. Lato server, o niente Wayland (X11): `Decorations::System`. Lato client,
niente protocollo, nessuna risposta o qualunque errore: `Decorations::Own`, perché una finestra
senza cornice non si potrebbe spostare né chiudere. La decisione è una piccola funzione provata con
risposte finte:

```rust
match probe() {
    ProbeAnswer::NotWayland | ProbeAnswer::ServerSide => Decorations::System,
    ProbeAnswer::ClientSide
    | ProbeAnswer::NoManager
    | ProbeAnswer::NoAnswer
    | ProbeAnswer::Failed => Decorations::Own,
}
```

`ORCHESTRA_DECORATIONS=own` (o `=system`) salta la domanda: è così che la nostra barra si vede su
KDE. `cargo run -p orchestra-ui --example decorations_probe` stampa la risposta e quanto ci ha
messo: su KDE Plasma (Wayland), "lato server" in 1,5–3,1 ms per domanda (compilazione di debug). Il programma passa la risposta sia alla finestra (`WindowOptions::decorations`, la finestra
si crea allora con `with_decorations(false)`) sia all'interfaccia che costruisce, così le due vanno
d'accordo. Le decorazioni Wayland di `winit` (`sctk-adwaita`) non ci sono più, e con loro il
secondo `tiny-skia`.

**La barra.** `Ui::add_title_bar(parent, model, spec)` aggiunge una `TitleBar` i cui figli sono i
pulsanti della finestra in testa, la barra dei menu di ADR-0048 in forma **compatta** (larga quanto
i suoi titoli, senza uno sfondo suo), poi i pulsanti in coda; il titolo va nello spazio libero,
centrato sulla finestra quando ci sta. `TitleBarSpec::gnome_default` ha solo Chiudi, come GNOME
per impostazione predefinita; la disposizione dell'utente letta dal sistema arriva con F2.11b3.

**Che cosa chiede alla finestra.** Un widget ora può chiedere qualcosa alla finestra attraverso il
suo contesto degli eventi (`EventCx::request_window`); l'interfaccia la mette in coda e
l'applicazione la passa avanti (`Ui::take_window_request`, prima dei suoi Esci e Schermo intero).
Quattro `WindowRequest` nuove: `Drag` (una pressione sullo spazio libero e uno spostamento di più
di 4 pixel logici, così il doppio clic resta possibile), `ToggleMaximized` (il doppio clic, il
pulsante Ingrandisci), `Minimize`, e `ShowWindowMenu { at }` (un clic secondario). Chiudi è la
`WindowRequest::Close` che c'era già, la stessa strada del pulsante di chiusura del sistema. La
finestra le esegue subito dopo l'evento.

**Lo stato della finestra.** Un nuovo evento d'ingresso, `InputEvent::WindowState { maximized,
fullscreen }`, mandato quando la finestra si apre e dopo ogni ridimensionamento che lo cambia:
Ingrandisci diventa Ripristina (anche per le tecnologie assistive), e a schermo intero il titolo e
i pulsanti spariscono mentre i menu restano. Il fuoco della finestra attenua il titolo e i simboli
(`text-muted`).

**Accessibilità.** La barra è un nodo `TitleBar` col nome della finestra; i pulsanti sono nodi
`Button` con i nomi dei cataloghi (`window-close`, `window-maximize`, `window-restore`,
`window-minimize`, le parole di GTK, voci del glossario `window_*`), fuori dal giro del Tab.

**I bordi** (F2.11b3, ADR-0049 TB7). `softbuffer` ancora non disegna fuori dalla finestra, quindi
la fascia di ridimensionamento sta **dentro**: 6 pixel logici lungo i bordi sinistro, destro e
inferiore, che il contenuto lascia liberi (`Ui::content_bounds`), e lungo quello superiore, dove
si sovrappone ai pixel più alti della barra del titolo invece di starle sopra (scelta del
proprietario). Entro 16 pixel da un angolo vince l'angolo. `band_edge` risponde su quale bordo sta
un punto; l'interfaccia lo chiede prima che un widget veda il puntatore: sulla fascia il puntatore
prende la forma del bordo (quattro `PointerShape` nuove, `ew-resize`, `ns-resize`, `nwse-resize`,
`nesw-resize` del tema dei cursori), e una pressione chiede alla finestra
`WindowRequest::Resize(edge)`, che chiama `drag_resize_window` di `winit`. Un menu aperto si prende
invece la pressione (e si chiude). Una linea `border` di un pixel intorno alla finestra la disegna
`WindowFrame`, una radice a sé nell'arena dei widget registrata dopo l'interfaccia sul suo livello:
sopra il contenuto, sotto ogni menu. Ingrandita o a schermo intero, fascia e linea spariscono e il
contenuto si riprende tutta la finestra.

**La disposizione dei pulsanti** (TB4). `orchestra_ui::button_layout()` legge una volta
l'impostazione di GNOME `org.gnome.desktop.wm.preferences button-layout` attraverso il portale del
desktop (`ReadOne`, poi il più vecchio `Read`), su un thread suo, aspettato al massimo 250 ms;
`TitleBarSpec::from_setting` trasforma il testo nei due elenchi di pulsanti:

```rust
assert_eq!(parse("appmenu:minimize,maximize,close"), (vec![], vec![Minimize, Maximize, Close]));
```

I nomi che la nostra barra non ha (`appmenu`, `icon`, `spacer`) si saltano, un pulsante nominato
due volte compare una volta, senza i due punti va tutto in testa. Il programma la legge in `main`
solo quando la barra è nostra e la passa a `Demo::with_decorations`, così i test e gli screenshot
non dipendono mai dal desktop su cui girano.

**Misurato.** `title_bar_focus_change` (in `benches/widgets.rs`): il pannello vero di 200 widget
sotto la nostra barra con tre pulsanti, la finestra che perde il fuoco: 0,39 M istruzioni, sotto
gli 0,5 M di un evento. La striscia `title-bar.png` delle guide la disegna la scena `title-bar` di
`cargo xtask screenshots` (i menu del programma, tre pulsanti, 640 × 36 pixel logici).

**Test.** `crates/ui/src/platform/decorations/tests.rs` (la decisione, la variabile e la
disposizione dei pulsanti), quelli di `titlebar.rs` (i bordi e gli angoli della fascia),
`crates/ui/tests/title_bar.rs` (13 test: disposizione con i pulsanti ai due lati, trascinamento
solo dopo uno spostamento, doppio clic, menu della finestra, pulsanti al rilascio, i menu che si
aprono ancora, schermo intero, l'albero dell'accessibilità, il Tab; da F2.11b3 la fascia da ogni
bordo e angolo, la sua parte alta sopra la barra, niente fascia da ingrandita o a schermo intero,
un menu aperto che si prende la pressione), un test senza allocazioni in `widgets_no_alloc.rs`, e
in `crates/app/tests/demo.rs` la finestra di prova con `Decorations::Own`. Tre errori iniettati
(nessuna soglia di trascinamento, Chiudi che chiede di ridurre a icona, la fascia che ridimensiona
sotto un menu aperto) sono stati colti. La sonda vera ha bisogno di un compositore: si prova a mano.

**Un solo giro sui pulsanti della finestra (quinta revisione del codice, A3).** Rinominare i
pulsanti della finestra (un cambio di lingua) e dar loro lo stato della finestra (ingrandita, attiva,
a schermo intero) percorrevano ciascuno i pulsanti della barra del titolo con la stessa catena di
ricerche; `Ui::window_button_mut(place)` ora restituisce il pulsante e il suo slot a entrambi.

**Indicatori con un nome invece di booleani anonimi (sesta revisione del codice, P2.1).** La barra
del titolo diceva all'interfaccia che cosa rifare con tuple di `bool` (`(record, layout, access)`),
e l'interfaccia segnava un widget con chiamate come `mark(slot, false, false, true)`, che nel punto
della chiamata non dicevano nulla. `Refresh` (in `widget/tree.rs`) dà un nome alle tre esigenze,
con le costanti `NOTHING`, `RECORD`, `ACCESS` e `EVERYTHING`; i pulsanti della finestra e la barra
ricevono lo stato della finestra come il `WindowState` che già è, invece di due `bool` sciolti; e
un titolo della barra dei menu riceve un `TitleState { highlighted, open, mnemonic_shown }`.
`ScrollArea::new(bool, bool)` resta privato dietro i suoi costruttori con un nome (`vertical`,
`horizontal`, `both`), che dicono già cosa significano. I metodi predefiniti dei trait `Widget` e
`WindowApp` tengono `let _ = (cx, rect);` per i parametri che ignorano: chiamarli `_cx` metterebbe i
trattini bassi nella documentazione dei trait e in ciò che un editor propone a chi li implementa
(P2.2, tolto dal proprietario per questo motivo).

#### Le finestre di dialogo

**Il pulsante secondario dentro un dialogo** (F2.21a1). La radice invisibile del livello di un
dialogo consuma gli eventi del puntatore perché nulla arrivi alla finestra dietro, ma lascia non
gestito il pulsante secondario: un campo di testo dentro un dialogo apre allora il suo menu
contestuale sotto il puntatore, come nella finestra (vedi "La finestra principale"). Un evento non
gestito non esce mai dal livello modale.

**Che cos'è una finestra di dialogo** (ADR-0050 DG1–DG3, SCALETTA F2.12a3a). Una domanda che il
programma fa ("Salvare le modifiche?") o un errore che segnala, disegnati da noi dentro la finestra
principale: al centro, un riquadro con una cornice spessa nel colore d'accento, un titolo, un
messaggio, un dettaglio facoltativo e una fila di pulsanti. L'applicazione la descrive e
l'interfaccia la costruisce:

```rust
let spec = DialogSpec::new(DialogKind::Question, title, message)
    .detail(file_name)
    .button(cancel, ButtonRole::Cancel, Msg::Cancel)
    .button(dont_save, ButtonRole::Destructive, Msg::Discard)
    .button(save, ButtonRole::Affirmative, Msg::Save);
let panel = ui.open_dialog(spec, &mut list)?;
```

**I pezzi** (`crates/ui/src/widget/dialog.rs`). `DialogSpec` contiene il tipo (`Question`, oppure
`Error`, un *avviso* per le tecnologie assistive), i testi già tradotti e i pulsanti, ognuno con un
`ButtonRole`: *conferma* (il primo è il predefinito, disegnato nel colore d'accento),
*distruttivo* (mai il predefinito), *annulla* (il primo risponde a Esc; un pulsante da solo gli
risponde qualunque sia il suo ruolo) e *altro*. La disegnano due widget privati: `DialogRoot`, la
radice, che occupa tutta la finestra ma non disegna nulla, centra il riquadro su pixel interi e
consuma ogni evento del puntatore che gli arriva; e `DialogPanel`, il riquadro in
`surface-overlay` con l'angolo dei menu, una cornice in `accent` larga quanto il nuovo token di
forma `dialog-frame` (3 pixel logici in ogni coppia) e senza ombra (come i menu), che dispone i testi in un'area scorrevole verticale (in
una finestra bassa scorrono e i pulsanti restano) e i pulsanti allineati a destra in basso, largo
fra 320 e 480 pixel logici. Quando nessun figlio ha gestito Invio o Esc, il riquadro manda il
messaggio del pulsante predefinito o di quello di annullamento e chiude la finestra di dialogo.

**L'ordine dei pulsanti** (`crates/ui/src/platform/dialog.rs`). Windows e KDE Plasma mettono per
primo il pulsante di conferma (*Salva, Non salvare, Annulla*), macOS, GNOME e gli altri desktop
Linux per ultimo (*Non salvare, Annulla, Salva*). Su Linux il desktop si legge da
`XDG_CURRENT_DESKTOP`, un elenco separato da due punti in cui un `KDE` (maiuscolo o minuscolo)
significa Plasma; `system_button_order()` lo legge una volta e l'applicazione passa la risposta a
`Ui::set_button_order`. La decisione vera e propria, `button_order(platform, desktop)`, riceve
entrambi come argomenti, così i test provano ogni sistema ovunque.

**Nell'interfaccia** (`crates/ui/src/widget/ui/dialogs.rs`). Una finestra di dialogo è un livello
della stessa pila dei menu: ha una radice tutta sua con il numero di livello successivo,
così un menu aperto dal suo interno le va sopra, e una finestra di dialogo aperta da un'altra va
sopra la prima; quando si chiude l'ultimo menu, il livello del menu successivo torna appena sopra
la finestra di dialogo più in alto. La radice è anche un livello modale (WA4, WB9): Tab gira al suo
interno, i tasti vanno al suo pulsante con il fuoco e risalgono fino al riquadro, e il puntatore
non raggiunge nulla dietro. All'apertura i menu aperti si chiudono, il suggerimento sparisce e il
fuoco va sul pulsante predefinito (o su quello di annullamento, o sul primo); alla chiusura torna
dov'era. I tasti della barra dei menu (Alt, F10, i mnemonici) e le scorciatoie delle azioni sono
spenti mentre una finestra di dialogo è aperta, tranne le azioni standard di modifica su un campo
con il fuoco: Ctrl+S non deve salvare dietro una domanda. I pulsanti di una finestra di dialogo
sono normali `Button` costruiti con `closing_dialog()`: attivati, mandano il loro messaggio e
chiedono, tramite `EventCx::close_dialog`, che la loro finestra di dialogo si chiuda al fotogramma
successivo, così il messaggio è già in coda quando la finestra se ne va. `Ui::close_dialog` ne
chiude una dal programma, `Ui::dialogs` elenca quelle aperte, e `Ui::open_dialog_with` apre un
riquadro fornito dal chiamante per le Preferenze (F2.12a4). Per le tecnologie assistive il
riquadro è un `Dialog` modale (o `AlertDialog`), con il titolo come nome e il messaggio come
descrizione (due campi nuovi di `AccessInfo`, `description` e `modal`), e le radici delle finestre
di dialogo sono figlie del nodo della finestra, dopo la radice principale e prima dei menu.

**Perché una cornice e niente velo** (scelta del proprietario, una modifica di ADR-0050 DG2). La
prima versione oscurava tutta la finestra sotto una finestra di dialogo con un velo semitrasparente
(un token di colore `scrim`). Il benchmark ha misurato circa 47 M istruzioni per aprire una finestra
di dialogo in una finestra di 1000 × 1000, quasi tutte spese da `tiny-skia` per fondere il velo su
ogni pixel (circa 43 istruzioni per pixel; circa 90 M in 1080p), oltre il budget del fotogramma di
33 M. Dopo aver visto gli screenshot con il velo e con la cornice, il proprietario ha scelto la
cornice: si disegna solo il rettangolo del riquadro, così aprire costa lo stesso in qualunque
finestra. La finestra dietro non viene oscurata; la cornice, il pulsante predefinito e il fuoco
dicono dove guardare.

**Cosa vede l'utente, e cosa non ancora.** In questo passo nulla nel programma apre una finestra di
dialogo: la prima che l'utente potrà aprire è *Informazioni su Orchestra* (F2.12a3b), che porta lo
screenshot e il capitolo delle guide (scelta C8 del proprietario). Le parole dei pulsanti *OK*,
*Annulla* e *Chiudi* sono nei sei cataloghi (`dialog-ok`, `dialog-cancel`, `dialog-close`),
verificate nei cataloghi di Qt dei pulsanti standard (glossario: `ok`, `cancel`, `dialog_close`).

**Test e benchmark.** `crates/ui/tests/dialogs.rs`: l'ordine nelle due convenzioni e il fuoco sul
pulsante predefinito; Invio, Esc (anche con il fuoco su un altro pulsante), Tab che gira dentro;
un pulsante con il fuoco premuto con Invio, un clic fuori che non fa nulla e un clic su un
pulsante; un errore sopra una domanda, chiuso da solo con Esc, con il fuoco che torna sulla
domanda; un menu sopra una finestra di dialogo; Ctrl+S e F10 che non fanno nulla dietro una
finestra di dialogo; la misura e la posizione del riquadro in una finestra grande e in una
piccola; lo spessore della cornice in ogni coppia e il ridisegno di un'apertura limitato al
riquadro (e all'anello del fuoco del campo dietro); i nodi per l'accessibilità. Un errore inserito apposta
(scorciatoie che funzionano dietro una finestra di dialogo) è stato preso. `widgets_no_alloc.rs`
verifica che Tab, i tasti, il puntatore e un clic fuori dal riquadro di una finestra di dialogo
aperta non allochino nulla. I benchmark di `benches/widgets.rs` (gruppo `dialogs`), sul pannello di 200
widget in una finestra di 1000 × 1000:

```text
benchmark                       instructions
dialog_open (open + draw)         13 219 421
dialog_tab  (Tab + draw)             582 300
```

Costruire la finestra di dialogo costa circa 2 M istruzioni, il resto è il disegno del riquadro: la
cornice, i pulsanti e i testi, i cui glifi sono nuovi per la cache. Dentro il budget del fotogramma
di 33 M (F2.07c), e indipendente dalle dimensioni della finestra.

#### Informazioni su Orchestra

**Cosa vede l'utente** (ADR-0050 DG10, SCALETTA F2.12a3b). *Aiuto → Informazioni su Orchestra* (su
macOS la prima voce del menu dell'applicazione, grazie al ruolo *About* di ADR-0048 AM9) apre la
nostra prima finestra di dialogo vera: il logo nel colore del testo del tema, il titolo, la
versione e, nel colore attenuato, la licenza (GNU GPL 3.0 o successiva), la nota che il logo non
ne fa parte (tutti i diritti riservati), l'indirizzo del repository dei sorgenti e i caratteri
inclusi con la loro licenza. Un solo pulsante, *Chiudi*, che ha il fuoco e che si preme anche con
Esc. L'azione è la quindicesima del registro, `help.about`, abilitata, senza scorciatoia su
nessuna piattaforma (nessuna ne dà una a Informazioni su).

**Il logo, convertito dal nostro codice** (scelta 1 del proprietario). DG10 vieta un motore SVG
come dipendenza per un'immagine sola. Il file del logo è stato prodotto da `pdftocairo` e usa una
parte minuscola di SVG: un `viewBox` quadrato, un tracciato per il disegno, un tracciato per
lettera in `<defs>` posizionato con `<use x y>`, solo i comandi assoluti `M`, `L`, `C`, `Z`, un
colore, la regola non-zero. `crates/ui/build/logo_svg.rs` legge esattamente questo e rifiuta tutto
il resto con un errore tipizzato (un `transform`, un altro elemento, un comando relativo, la regola
pari-dispari), così una modifica futura del logo che ne chiedesse di più fa fallire la compilazione
invece di disegnare un'altra forma. Gira **in compilazione**: `crates/ui/build.rs` converte il logo
e scrive i tracciati in `OUT_DIR/logo_paths.rs`, mai committato, perché il logo non è GPL e non
deve stare in un file sorgente con l'intestazione della GPL. Lo script controlla anche che il logo
resti dentro la sua tela, misurando l'estensione vera di ogni curva (i suoi estremi) e non i punti
di controllo: un punto di controllo del disegno sta a x ≈ 2642 su una tela di 2384, mentre la curva
arriva solo a x ≈ 2228.

```rust
// crates/ui/src/widget/logo.rs: the generated table, included once.
mod generated {
    use super::LogoElement;
    include!(concat!(env!("OUT_DIR"), "/logo_paths.rs"));
}
```

**Il widget** (`crates/ui/src/widget/logo.rs`). `Logo::new(side, label)` chiede un quadrato di
`side` pixel logici e disegna le dieci forme (il disegno e nove lettere, la R due volte) con una
sola scala uniforme nel quadrato centrato più grande del suo rettangolo, ognuna riempita da sola
con la regola non-zero in `ColorToken::Text`: ricolorato, mai rimodellato
(`assets/logo/README.md`). Per le tecnologie assistive è un'immagine (`AccessRole::Image`, nuovo)
con il nome `label`.

**Cosa hanno guadagnato le finestre di dialogo** (`crates/ui/src/widget/dialog.rs`).
`DialogKind::Information` (una finestra che non chiede nulla, un `Dialog` semplice per le
tecnologie assistive); `DialogSpec::logo(label)`, il logo sopra il titolo a `DIALOG_LOGO_SIDE`
(128 pixel logici), centrato; e un numero qualunque di dettagli, `DialogSpec::details` al posto
del singolo `detail` (il metodo `.detail(…)` ora ne aggiunge uno). La finestra Informazioni su è
costruita da `crates/app/src/about.rs`: `AboutTexts` legge i suoi testi, `about_dialog(texts,
close)` fa la `DialogSpec`. La versione è `CARGO_PKG_VERSION` e l'indirizzo `CARGO_PKG_REPOSITORY`,
scritto come testo semplice (scelte 2 e 3 del proprietario: per ora niente link cliccabile e niente
hash del commit). Il programma ora dà all'interfaccia l'ordine dei pulsanti del sistema all'avvio
(`Ui::set_button_order(system_button_order())` in `main.rs`).

**Testi.** Sette messaggi nuovi nei sei cataloghi (`menu-help-about` con il suo mnemonico, gli
`about-*` della finestra), dopo la ricerca nei cataloghi distribuiti di Firefox e di GTK; sette
termini nuovi nel glossario (`about`, `version`, `license`, `source_code`, `bundled_fonts`,
`all_rights_reserved`, `logo`). Il francese elide davanti al nome del programma (*À propos
d'Orchestra*); `about` e `bundled_fonts` (lo spagnolo *fuentes*) sono segnati da rivedere.

**Test e benchmark.** In `logo.rs`: la tabella generata è esattamente ciò che il convertitore fa
del logo di oggi, dieci forme dentro la tela; glifi posizionati due volte, ripetizioni implicite, e
dodici tipi di ingresso non supportato o malformato rifiutati. In `crates/app/tests/actions.rs`:
Informazioni su è abilitata e senza scorciatoia, apre una finestra con i testi del catalogo
completati, ed Esc la chiude. La scena `about-dialog` la mostra nelle guide. Il benchmark
`about_open` (gruppo `dialogs`, riquadro di 200 widget, finestra di 1000 × 1000):

```text
benchmark                       instructions
about_open (open + draw)          24 068 635
```

Circa 11 M più di una domanda, quasi tutti per `tiny-skia` che riempie i tracciati del logo: una
volta per apertura, dentro il budget del fotogramma di 33 M.

#### Le Preferenze

**Cosa vede l'utente** (ADR-0050 DG8–DG9, SCALETTA F2.12a4a). *Modifica → Preferenze…* (Ctrl+,,
oppure *Impostazioni…* ⌘, nel menu dell'applicazione su macOS) apre una finestra di dialogo
grande: l'elenco delle sezioni a sinistra, la sezione scelta a destra, un solo pulsante *Chiudi*.
Oggi c'è una sezione sola, **Aspetto** (scelta 7 del proprietario; Lingua, Riproduzione e Tastiera
arrivano con F2.12a4b): il **Tema** (un menu a tendina con le dieci coppie con i loro nomi
tradotti, più il tema personalizzato in uso se le impostazioni ne avevano scelto uno), la
**Modalità** (*Sistema / Chiaro / Scuro*, un gruppo di opzioni) e **Cursore lampeggiante** (una
casella di spunta). Ogni modifica si applica subito e si salva mezzo secondo dopo; non c'è OK né
Annulla (DG8). Esc, *Chiudi* e di nuovo Ctrl+, chiudono la finestra.

**Cambiare il tema mentre il programma gira** (scelta 1 del proprietario). La finestra riceveva
coppia e modo una volta sola, all'apertura. Ora l'app può chiedere `WindowRequest::SetTheme { pair,
mode }`: lo `ThemeState` della finestra prende la scelta nuova (`set_choice`, che ricorda anche
l'ultima risposta del sistema, così tornando a *Sistema* compare subito la metà giusta), ridisegna
tutto quando ciò che mostra è cambiato e dice a `winit` la metà forzata (`set_theme(Some(…))` per
Chiaro e Scuro, `None` per Sistema, così la barra del titolo di Windows e macOS si accorda;
tornando a Sistema il tema della finestra viene passato al reporter, perché il sistema non
segnalava nulla mentre una metà era forzata). Un modo scelto a mano nelle impostazioni si applica
allo stesso modo all'apertura della finestra. Densità, testi e forme della coppia l'app li applica
da sé con `Ui::set_theme`.

**Le impostazioni dentro la dimostrazione** (scelta 2 del proprietario). `orchestra_ui::run` ora
prende `&mut app` (anche un `&mut A` è un `WindowApp`, grazie a un'implementazione che inoltra), così
`main.rs` tiene la dimostrazione e riprende le impostazioni dopo il ciclo:

```rust
demo.attach_settings(store);
let result = orchestra_ui::run(&mut demo, options);
let store = demo.take_settings();
for failure in store.close() {
    eprintln!("orchestra: settings: {failure}");
}
```

Il `next_wakeup` della dimostrazione è il più vicino tra quello dell'interfaccia e quello
dell'archivio, e il suo `advance` passa l'ora all'archivio, così una modifica viene scritta mezzo
secondo dopo l'ultima.

**Tre widget nuovi** (`crates/ui/src/widget/choice.rs`, scelta 3 del proprietario). `DropDown` ha
l'aspetto di un pulsante con il valore scelto e una freccia, largo quanto il suo valore più largo;
un clic, Invio, Spazio o Giù aprono il suo elenco sotto di lui, un menu dell'interfaccia fatto di
voci `MenuItem::Choice` (nuove): il valore in uso ha il segno di spunta ed è evidenziato quando
l'elenco si apre dalla tastiera, e la scelta chiude l'elenco e torna al menu a tendina come
`WidgetEvent::Chosen(index)` (nuovo), che manda all'applicazione il suo messaggio. Il widget chiede
l'elenco con `EventCx::open_choices` (o lo chiude con `close_choices`); l'interfaccia lo apre al
fotogramma successivo (`Ui::open_requested_choices`). `RadioGroup` disegna i valori come segmenti
in un riquadro unico, quello scelto nel colore d'accento; è una sola fermata di Tab, le frecce, Home
e Fine scelgono subito. `ListBox` è una colonna di righe, quella selezionata nel colore d'accento,
mossa dalle frecce. Tutti e tre sono un solo nodo per l'accessibilità (`ComboBox`, `RadioGroup`,
`ListBox`, ruoli nuovi, con il valore scelto nel nuovo `AccessInfo::value_text`); i valori
dell'elenco sono voci `MenuItemRadio`.

**La finestra di dialogo grande** (scelta 6 del proprietario). `Ui::open_large_dialog(LargeDialog
{ title, close_text, close_message, closed_by }, list)` apre un riquadro di 720 × 520 pixel logici
(`DIALOG_LARGE_SIZE`) dentro la finestra, mai sotto 480 × 320 finché la finestra lo consente, con
il titolo, una colonna di contenuto vuota che riempie lo spazio (il suo ID viene restituito, l'app
vi aggiunge i suoi widget) e *Chiudi*. L'azione `closed_by` (Preferenze) è l'unica eccezione a
"nessuna scorciatoia dietro una finestra di dialogo": finché quella finestra è in cima, la sua
scorciatoia preme l'Esc del riquadro (DG8).

**Il lampeggio del cursore** (scelta 5 del proprietario). `Ui::set_caret_blink(false)` tiene fisso
il cursore di un campo e ne ferma i risvegli (`EventCx::caret_blink`, letto dal campo); un
risveglio già in attesa arriva ancora una volta e mostra il cursore.

**Le Preferenze vere e proprie** (`crates/app/src/preferences.rs`). `PreferencesTexts` legge i
testi, `open_preferences` costruisce il contenuto della finestra sulle impostazioni correnti e
`apply` scrive una modifica nelle impostazioni e restituisce il suo `Effect` (una coppia e un modo
da disegnare, oppure il lampeggio), che la dimostrazione passa alla finestra e all'interfaccia.
`edit.preferences` ora è abilitata.

**Testi.** Nove messaggi per le Preferenze e i nomi delle dieci coppie nei sei cataloghi, dopo la
ricerca nei cataloghi di GNOME Impostazioni, di Firefox e di MuseScore; i nomi sono stati approvati
dal proprietario (scelta 8: tradotti dove sono parole comuni, *Studio* invariato, *Nocturne*
invariato in francese e in tedesco). Nove termini nel glossario; il tedesco *Darstellung* per il
tema è segnato da rivedere.

**Test e benchmark.** `crates/ui/tests/choices.rs` (8 test: il menu a tendina con il clic e con la
tastiera, Esc e un secondo clic che chiudono l'elenco, il gruppo e l'elenco con tasti e clic, la
dimensione e l'area di contenuto della finestra grande, i suoi tre modi di chiudersi, il cursore
senza risvegli); un test di `ThemeState::set_choice`; i test di `preferences.rs`; in
`crates/app/tests/actions.rs` il giro completo: Ctrl+, apre, Tab e Fine scelgono Scuro (una
richiesta `SetTheme` e le impostazioni cambiate), Spazio spegne il lampeggio, Ctrl+, chiude. La
scena `preferences-dialog` degli screenshot. I benchmark (gruppo `dialogs`, riquadro di 200
widget, finestra di 1000 × 1000):

```text
benchmark                          instructions
preferences_open (open + draw)       10 432 946
drop_down_open   (Enter + draw)      10 276 661
```

Entrambi una volta per azione dell'utente, dentro il budget del fotogramma di 33 M.

**Lingua e Tastiera** (F2.12a4b1, scelte 1–6 del proprietario). L'elenco delle sezioni ora ne
ha tre: sceglierne una sostituisce il riquadro a destra (`preferences::show_section`, che toglie i
widget del riquadro e costruisce la griglia della sezione; l'elenco tiene il fuoco).
- **Lingua**: un menu a tendina con *Lingua del sistema* e le sei lingue, ognuna scritta nella
  propria lingua e uguale in tutti i cataloghi ("English (US)", "Italiano"…): `main.rs` crea il
  `Localizer` nella lingua delle impostazioni. Da F2.13 la nota attenuata "Vale dal prossimo avvio
  di Orchestra." non c'è più, la lingua cambia subito e *Lingua del sistema* nomina quella del
  sistema (vedi *Cambiare la lingua a programma aperto* più sotto).
- **Tastiera**: il modificatore della **regolazione fine** (ADR-0046 V3), un gruppo di tre opzioni
  con i nomi che la piattaforma dà ai tasti (`modifier_label`: "Ctrl", "Maiusc", "Alt" con le
  parole del catalogo, ⌘ ⇧ ⌥ su macOS). L'interfaccia ha un nuovo `FineModifier`
  (`Ui::set_fine_modifier`, `EventCx::fine()`, `Modifiers::holds`), che il cursore e il divisore
  leggono al posto del modificatore primario. Con **Maiusc** scelto, Maiusc+rotella su un cursore
  regola fine invece di far scorrere l'area intorno (precisione di ADR-0046 V5, scelta 3).
- **All'avvio** `Demo::attach_settings` applica ciò che le impostazioni contengono oltre al tema:
  il lampeggio, il modificatore fine e le **scorciatoie** dell'utente (`apply_settings_shortcuts`
  sul registro, i cui testi delle scorciatoie, e quindi i menu, seguono); ciò che non si può usare
  torna come `SettingsProblem`, che `main.rs` scrive sull'uscita degli errori.

```rust
for problem in demo.attach_settings(store) {
    eprintln!("orchestra: settings: {problem}");
}
```

Test: il modificatore fine scelto in `crates/ui/tests/controls.rs`; in `preferences.rs` la lingua
e il modificatore scritti nelle impostazioni; in `crates/app/tests/actions.rs` le impostazioni
salvate applicate (Esci spostato su Ctrl+Maiusc+Q, il modificatore, il lampeggio, una scorciatoia
illeggibile segnalata) e le sezioni che cambiano il riquadro (Lingua scelta e salvata). Scene degli
screenshot `preferences-language` e `preferences-keyboard`.

**Riproduzione** (F2.12a4b2, scelte 1–6 del proprietario). I valori di ADR-0027 §14–§15 tarati a
orecchio non sono più costanti del motore: `orchestra-playback` ha una `Tuning`
(`crates/playback/src/tuning.rs`) di diciotto valori, ognuno indicato da un `TuningValue` con il suo
nome stabile nel file delle impostazioni (`"accent.step"`, `"fp.hold-ms"`), la sua unità (un
gradino della scala 0–127, oppure millisecondi interi), il suo intervallo (gradini 0–40,
l'unstress −40–0, tempi 0–2000 ms) e il suo predefinito (secondo giro di §15). I livelli che i
segni raggiungono (*rf* un livello sopra, *fp* da *f* a *p*) restano regole di H3–H4.

```rust
let mut tuning = Tuning::default();
tuning.set(TuningValue::AccentStep, 30); // clamped to its range; `true` if it was outside
let performance = Performance::with_tuning(&doc, &path, &tuning)?;
```

`Performance::new` usa il predefinito; `with_tuning` e `set_tuning` (un ricalcolo completo, solo se
la configurazione è cambiata) prendono quella dell'utente. All'interno la configurazione viaggia con
la linea del volume di ogni voce, che `mark_effect`, `articulation_step` e `profile` leggono; i
tempi diventano secondi esatti (`ms/1000`), così i predefiniti danno esattamente i razionali delle
costanti di prima e tutti i test precedenti passano invariati.

Nelle impostazioni i valori diversi dai predefiniti vanno nella mappa `playback` per nome
(`tuning_to_settings`; un valore tornato al predefinito esce dalla mappa, i nomi sconosciuti
restano, S2); `tuning_from_settings` li rilegge, riportando al limite e segnalando un valore fuori
dall'intervallo.

La sezione (`crates/app/src/preferences/playback.rs`) scorre: una frase che dice che i valori sono
personali, poi tre gruppi (*Accenti di articolazione*, *Accenti dinamici*, *Cambi di livello*),
ognuno una griglia di righe con un cursore e il suo valore scritto accanto ("+22", "−7" con il vero
segno meno, "250 ms" con uno spazio indivisibile), e *Ripristina predefiniti*. Un cursore manda un
semplice puntatore a funzione, così una tabella di diciotto funzioni (`MESSAGES`, una funzione
generica per indice) dice quale valore si è mosso. Il testo del valore si forma dal messaggio del
catalogo diviso una volta intorno al suo numero (`Around`), così è la lingua a decidere dove vanno
il numero e l'unità. Per ora nessuno ascolta (l'audio arriva con F3): la dimostrazione tiene le
impostazioni e risponde `Demo::tuning()`.

Test: `tuning.rs` (la tabella, i limiti, le differenze), `loudness_cases.rs` (una configurazione
nuova cambia l'accento e il *fp*, `set_tuning` ricalcola solo se qualcosa cambia),
`preferences.rs` (i valori scritti per nome, *Ripristina predefiniti* che tiene i nomi
sconosciuti), `playback.rs` (i testi dei valori, i messaggi), e in `crates/app/tests/actions.rs` il
cursore mosso da una freccia, la sua etichetta e le impostazioni, poi *Ripristina predefiniti*.
Scena degli screenshot `preferences-playback`.

#### L'editor delle scorciatoie

**Che cosa vede l'utente** (ADR-0048 AM7, SCALETTA F2.12c1). La sezione Tastiera delle Preferenze
mostra, sotto il modificatore fine, tutti i comandi con le loro scorciatoie (scritte come le
scrive la piattaforma), un campo di ricerca e, per il comando selezionato, le sue scorciatoie con
*Aggiungi…*, *Rimuovi* e *Ripristina predefiniti*; *Ripristina tutte le scorciatoie* chiude la
sezione. *Aggiungi…* mostra un riquadro, "Premi la scorciatoia, oppure Esc per annullare": la
combinazione premuta viene aggiunta. Un tasto fisso (AM8) fa comparire accanto al riquadro una
riga attenuata che dice perché, e il riquadro continua ad aspettare. Una scorciatoia che ha già
un altro comando apre una domanda sopra le Preferenze, *«Ctrl+N è già assegnata a "Nuovo"»*, con
*Riassegna* (il predefinito) e *Annulla*; *Ripristina predefiniti* chiede lo stesso quando alcune
predefinite ora appartengono ad altri, elencandole. Ogni cambiamento vale subito (i menu lo
seguono) e viene salvato.

**Il riquadro di cattura** (`crates/ui/src/widget/capture.rs`, `ShortcutCapture`). Un widget di
`orchestra-ui` che sembra un campo di testo e legge i tasti:

```rust
match key {
    Key::Named(NamedKey::Escape) => self.finish(cx, (self.on_cancel)()),
    // A modifier alone: the user is still building the combination.
    Key::Named(NamedKey::Alt) | Key::Unknown => {}
    _ => {
        let [logical, fallback] = candidates(key, physical, modifiers);
        // … a fixed key → on_refused (and keep waiting); anything else → on_capture
    }
}
```

Legge il tasto esattamente come lo legge la ricerca delle azioni (`candidates`), così ciò che
registra è ciò che poi corrisponderà; per questo `WidgetEvent::Key` porta ora anche il tasto
fisico (`physical`: le cifre del tastierino restano distinte). Poiché il widget con il focus vede
un tasto prima delle azioni (AM4), viene catturato perfino Ctrl+, (che chiuderebbe le Preferenze).
Tab non viene gestito, così il focus passa oltre, e il focus che esce annulla; parte al massimo un
messaggio.

**Il registro** (`crates/ui/src/action/registry.rs`). Nuovi: `ids()` (tutte le azioni in ordine
di registrazione), `shortcut_label(shortcut)` (una scorciatoia qualsiasi scritta per le persone,
non solo la prima), `owner_of(id, shortcut)` (chi altro ce l'ha), `reassign(id, shortcut)` (la
aggiunge togliendola al proprietario, tutto o niente; restituisce chi l'ha persa),
`restore_conflicts(id)` e `restore_reassigning(id)` (le predefinite che altri hanno ora, e il
ripristino che se le riprende).

**L'elenco con i dettagli** (`crates/ui/src/widget/choice.rs`). `ListBox` acquista una seconda
colonna attenuata a destra di ogni riga (`details`), `set_items` e `set_selected` (la ricerca
sostituisce le voci), può essere vuota, e le tecnologie assistive la leggono come "voce,
dettaglio". Quando la selezione si sposta da tastiera chiede alle aree di scorrimento attorno di
mostrare la riga selezionata con il nuovo `EventCx::request_reveal`. E una `Label` con il testo
vuoto ora misura zero, così una riga mostrata solo a volte non lascia una riga vuota.

**L'editor** (`crates/app/src/preferences/keyboard.rs`). `ShortcutEditor` conserva gli ID dei
widget, la ricerca, i comandi mostrati, la selezione e la domanda in sospeso; `handle(message)`
cambia il registro e i widget e risponde con un `KeyboardOutcome`: niente, `Changed` (la
dimostrazione scrive `shortcuts_to_settings(registry)` nelle impostazioni: solo le differenze
dalle predefinite, AM7) oppure `Ask(dialog)`. La ricerca (`matches`) guarda nel nome e nel testo
delle scorciatoie, senza distinguere maiuscole e minuscole. I testi con valori (`$command`,
`$owner`, `$shortcut`, `$search`) sono `Template` (`crates/app/src/template.rs`), la
generalizzazione a più variabili del `NameTemplate` di F2.12a5b: un segnaposto dell'area d'uso
privato per variabile (U+E000, U+E001…), così è sempre Fluent a decidere il loro ordine in ogni
lingua.

**Testi.** 17 messaggi nuovi nei sei cataloghi; il glossario acquista *shortcut*, *command*,
*reassign*, *add*, *remove* e *search* (cataloghi di MuseScore Studio e di GTK 4, e la guida di
Logic Pro).

**Limite annotato.** AM7 chiede di mostrare una scorciatoia di un contesto che ne copre una
globale. Da F2.21c2b1 il contesto `notation` ha otto azioni, elencate dopo quelle dei menu, ma
nessuna delle loro scorciatoie predefinite è anche di un'azione globale, quindi in modo predefinito
non c'è ancora niente da mostrare; la visualizzazione arriverà quando le scelte dell'utente o le
scorciatoie predefinite di una vista successiva potranno creare una copertura del genere.

**Test.** `crates/ui/tests/capture.rs` (7): una combinazione con i suoi modificatori, un
modificatore da solo atteso oltre, il tastierino, i tasti fissi rifiutati, Esc e Tab che annullano,
Ctrl+, catturato dentro una finestra grande, i dettagli dell'elenco, le voci nuove e un elenco
vuoto. `crates/ui/src/action/tests.rs`: riassegnare e ripristinare riprendendosi le scorciatoie.
`crates/app/tests/keyboard.rs` (8): tutti i comandi elencati, la ricerca per nome e per
scorciatoia, una scorciatoia aggiunta e salvata, un tasto fisso rifiutato, Esc, un conflitto
riassegnato, una predefinita ripresa, *Rimuovi* e *Ripristina tutte*, la scorciatoia nuova che
esegue il suo comando, i testi nelle sei lingue. Ogni testo di scorciatoia atteso è costruito con
`shortcut_label` del registro stesso, così i test valgono sulle tre piattaforme (macOS scrive Invio
come "↩": una prima versione che si aspettava "Enter" lì è fallita in CI). Gli screenshot
`preferences-keyboard` e `shortcut-conflict` mostrano la sezione e la domanda.

#### I file di scorciatoie

**Che cosa vede l'utente** (ADR-0051, SCALETTA F2.12c2). *Importa…* ed *Esporta…* accanto a
*Ripristina tutte le scorciatoie*. *Esporta…* apre la finestra di scelta del sistema (*Esporta
scorciatoie*, il filtro *Scorciatoie di Orchestra* su `*.orchestra-shortcuts`, il nome proposto
*Scorciatoie*) e scrive l'intera tastiera. *Importa…* legge un file e mette le sue scorciatoie al
posto di quelle attuali, chiedendo prima se l'utente ne aveva cambiate; dopo dice quante voci non
ha potuto usare, quando ce ne sono. Un file che non è di scorciatoie, è danneggiato, troppo grande
o più recente dà un errore tradotto che lo nomina, e non cambia nulla.

**Il file** (`crates/io/src/shortcuts.rs`, `orchestra_io::shortcuts`). JSON con la versione per
prima e le stesse voci del file delle impostazioni, con i modificatori astratti:

```json
{
  "orchestra_shortcuts": 1,
  "shortcuts": [
    { "action": "file.new", "keys": ["Primary+n"] },
    { "action": "help.contents", "keys": [] }
  ]
}
```

`from_bytes` e `load` lo leggono in modo tollerante voce per voce (il lettore delle voci del file
delle impostazioni, `settings::read_shortcut_entries`, in comune) e contano ciò che scartano
(`ShortcutFile::dropped`); il file intero fallisce con un `ExchangeFileError` quando è
illeggibile, più grande di 1 MiB, non è JSON, non ha `orchestra_shortcuts` o è più recente della
versione 1. `to_bytes` e `save` scrivono in modo sicuro (un file temporaneo rinominato sopra il
bersaglio). La catena delle migrazioni è vuota (la versione 1 è la prima) e usa il motore in
comune con il file di progetto e quello delle impostazioni; un file golden della versione 1,
`tests/golden/shortcuts-v1/keyboard.orchestra-shortcuts`, viene letto e riscritto identico byte
per byte.

**Che cosa si esporta** (SF2). `Registry::layout()` elenca ogni azione con la sua lista completa,
predefinite comprese, poi le voci conservate delle azioni sconosciute; `layout_to_entries` la
trasforma nelle voci del file. Così il file vuol dire la stessa cosa qualunque siano le
predefinite della versione che lo legge, mentre il file delle impostazioni continua a tenere solo
le differenze.

**L'importazione** (SF3). Il file viene letto per primo (un errore non cambia nulla). Se il
registro ha differenze dalle predefinite (`overrides()` non è vuoto) arriva la domanda *Sostituire
le tue scorciatoie con quelle di «File»?*, con *Sostituisci* (distruttivo) e *Annulla*. Poi
`apply_settings_shortcuts` parte dalle predefinite e applica le voci con le regole di AM7, e le
impostazioni vengono scritte. Il resoconto conta le voci scartate dal file e i problemi del
registro (tasti che non sono scorciatoie, tasti fissi, conflitti persi), non le azioni
sconosciute, che si conservano.

**L'esportazione** (SF5). L'estensione si aggiunge a un nome scritto che non ce l'ha
(`with_extension_added`, la generalizzazione di `with_project_extension` del progetto), e un file
che la finestra di scelta non ha confermato fa partire la domanda, come *Salva come*.

**Chi riceve la risposta della finestra di scelta** (SF6). La dimostrazione tiene
`chooser: Option<ChooserOwner>` (`Project` o `Shortcuts`), impostato quando apre una finestra di
scelta, così la risposta va al progetto aperto o all'editor delle scorciatoie
(`ShortcutEditor::file_chosen`). L'editor risponde `KeyboardOutcome::Choose(request)` per
chiederne una, e `Changed { report }` dopo un'importazione.

**Testi.** 15 messaggi nuovi nei sei cataloghi (i motivi del sistema riusano i testi di errore
del progetto); il glossario acquista *import* ed *export* (*Import shortcuts* ed *Export
shortcuts* di MuseScore Studio).

**Test.** `crates/io/tests/shortcuts_cases.rs` (4): il file golden, la tolleranza, i file
rifiutati, il salvataggio e la rilettura con il percorso che fallisce.
`crates/ui/src/action/tests.rs`: la tastiera intera elenca ogni azione e si ricarica uguale.
`crates/app/tests/keyboard.rs` (altri 4): la richiesta dell'esportazione e l'intera tastiera
scritta, la domanda di sostituzione, l'importazione con il resoconto e le differenze salvate, la
domanda prima di sostituire le scorciatoie proprie, un file che non si può importare. Lo
screenshot `preferences-keyboard` mostra i due pulsanti.

#### L'editor dei temi

**Che cosa vede l'utente** (ADR-0037 T7–T8, SCALETTA F2.12b1, scelte 1–8 del proprietario del
2026-11-25). Sotto *Tema*, *Modalità* e *Cursore lampeggiante*, la sezione Aspetto (che adesso
scorre) mostra *Duplica* ed *Elimina*. Con una coppia integrata scelta, una riga attenuata dice che
non si può cambiare ed *Elimina* è disattivato. *Duplica* fa un tema personalizzato da quello
scelto, chiamato "Studio (copia)" (con un numero aggiunto quando il nome è già preso), e lo sceglie;
il menu a tendina del tema elenca le dieci coppie, poi ogni tema personalizzato. Un tema
personalizzato mostra il suo **Nome** (un campo, confermato con Invio o quando lo si lascia), poi
**Leggibilità** (sotto), poi il titolo **Colori** con una riga che dice quale metà è mostrata, e una
riga per ogni token di colore (un pallino di avviso, il nome, un campione, il valore,
*Ripristina*). *Elimina* chiede *Eliminare il tema «Nome»?* e torna alla base del tema.

**I valori** (`crates/app/src/preferences/theme.rs`). Un valore è letto da `parse_color`:
`#rrggbb` o `#rrggbbaa`, il `#` facoltativo, maiuscole o minuscole, spazi ignorati; qualunque altra
cosa è `None` e non cambia nulla (il testo resta nel campo). `color_text` lo riscrive (`#rrggbb`
quando è opaco).

**Le impostazioni sono il tema.** Ogni azione è una funzione su `Settings`: `duplicate`,
`rename_chosen` (spazi tolti, reso unico da `unique_name`, vuoto o invariato non fa nulla),
`delete_chosen` (torna alla base), `choose` (l'indice del menu a tendina), `set_color(settings,
half, token, color)`. `set_color` tiene solo le differenze (T7): le sostituzioni precedenti del
token in quella metà se ne vanno, e un valore uguale a quello della base non ne aggiunge nessuna,
quindi *Ripristina* è semplicemente `set_color(…, None)`:

```rust
overrides.retain(
    |item| !matches!(item, ThemeOverride::Color { token: name, .. } if name == token.name()),
);
if let Some(color) = color.filter(|color| *color != base) {
    overrides.push(ThemeOverride::Color { token: token.name().to_owned(), rgba: /* … */ });
}
```

Il tema della finestra si ricava poi di nuovo dalle impostazioni (`theme_from_settings`), così la
fonte di verità è una sola: ciò che è salvato è ciò che si disegna. `theme_values` elenca i valori
del menu a tendina; una scelta personalizzata il cui tema manca mostra Studio, come lo disegna la
finestra.

**La metà modificata** (scelta 2). L'editor mostra e modifica la metà che la finestra disegna. La
finestra la comunica all'interfaccia con il nuovo `InputEvent::Appearance(half)`, mandato appena la
finestra esiste e ogni volta che la metà cambia (il sistema è passato all'altra, o l'utente ha
scelto una modalità); `Ui::appearance()` la ricorda. La finestra di prova la passa a
`ThemeEditor::show_half`, che riscrive i campi, la nota, i segni e le righe di contrasto senza
ricostruire nulla (il focus resta dov'è).

**I widget.** `ThemeEditor` tiene gli ID del menu a tendina, di *Duplica*, di *Elimina*, dell'area
ricostruita quando si sceglie un altro tema, del campo del nome, della nota, delle righe e della
colonna del contrasto. `handle(message)` cambia le impostazioni e i widget e risponde un
`ThemeOutcome`: nulla, `Theme` (la finestra di prova applica il tema delle impostazioni alla
finestra e all'interfaccia: tutta la finestra è l'anteprima) oppure `Ask(dialog)`. Ogni campo di
colore manda il suo messaggio con una funzione semplice, una per token (`color_message::<I>`,
ADR-0045 WA7), a ogni modifica, così un valore si applica appena è un colore. Aiutano due widget
nuovi: `Swatch` (`crates/ui/src/widget/swatch.rs`) disegna un quadratino pieno di un token di
colore, quindi segue da solo ogni cambiamento, e `DropDown::set_values` sostituisce i valori e la
scelta di un menu a tendina (i temi personalizzati vanno e vengono).

**La leggibilità** (scelta 5, T8, richieste del proprietario del 2026-11-26;
`crates/app/src/preferences/theme/readability.rs`). In cima a un tema personalizzato, così si
vede senza scorrere, e **con parole semplici, senza numeri**: il proprietario ha trovato i rapporti
("1,9:1, almeno 4,5:1") incomprensibili per la maggior parte delle persone. Una prima versione
consigliava "allontana il colore da quello che ha dietro", e diceva al testo nero su sfondo scuro di
diventare più scuro, cosa impossibile (segnalazione del proprietario). Adesso gli avvisi seguono tre
regole.

*Il colore da correggere.* Per ogni coppia che non passa di `Theme::contrast_failures`, il
"colpevole" è il colore che l'utente ha modificato per ultimo in questa sessione (`ThemeEditor` lo
ricorda, e lo dimentica quando si mostra un altro tema o un'altra metà o quando il colore è
ripristinato), altrimenti quello dei due che differisce dalla base del tema, altrimenti quello
davanti. Le coppie si raggruppano per colpevole, così uno sfondo della finestra bianco in un tema
scuro dà un avviso sullo sfondo, non nove sui testi che ci stanno sopra.

*Un consiglio che funziona.* Il colpevole viene spostato passo passo verso il bianco, poi verso il
nero, mantenendo la sua trasparenza; una direzione si consiglia solo se un colore su quel percorso
fa passare **tutte** le coppie di cui il colpevole fa parte (quelle che non passano e quelle che
passano adesso):

```rust
fn all_pass(theme: &Theme, token: ColorToken, color: Color) -> bool {
    let theme = theme.with_color(token, color);
    pairs_of(token).all(|pair| {
        contrast_ratio(theme.color(pair.foreground), theme.color(pair.background))
            >= pair.kind.minimum()
    })
}
```

Il percorso si fa in 64 passi, poi il primo passo che passa viene rifinito con 16 bisezioni: una
bisezione semplice non basterebbe, perché una coppia che passa adesso può non passare a metà strada
(il colore attraversa la luminosità del suo compagno) e passare di nuovo più avanti. Se funzionano
tutte e due le direzioni vince il cambiamento più piccolo (`best_fix`); se non ne funziona nessuna,
il consiglio è *Ripristina*. Quando l'avviso riguarda una sola coppia si aggiunge anche la via
d'uscita dell'altro colore (scelta c): con più coppie, cambiare tutti gli sfondi romperebbe il tema.

*Parole semplici.* Quanto è grave, dalla coppia peggiore: sotto 2:1 *quasi invisibile*, sotto 3:1
*si legge a fatica* (*si distingue a fatica* per la grafica, la cui soglia è 3:1), fino a 4,5:1 *si
legge, ma non abbastanza bene per chi vede poco*. Un avviso è fatto di al massimo tre frasi intere,
ognuna un messaggio Fluent suo: `prefs-theme-readability-problem` (tipo e gravità; i due colori),
`prefs-theme-readability-same` (un plurale sul numero delle altre coppie; il colpevole) e
`prefs-theme-readability-advice` (*change*, *either* o *restore*, con le direzioni; il colpevole e
l'altro colore). Scelgono in base a dei valori, quindi `Template::with_values` formatta ciascuno una
volta per combinazione (5 + 8 + 7 formattazioni quando si sceglie la lingua), lasciando come
segnaposto solo i nomi dei colori; `issue_line` unisce le frasi con uno spazio, che non è
concatenazione: nessuna parola di una dipende da un'altra. Ogni avviso ha lo stesso pallino delle
righe; se non ce n'è nessuno, una riga attenuata dice che tutti i testi e i controlli si leggono
bene. Mai un blocco.

**Testo, linee e densità** (SCALETTA F2.12b2a, scelte del proprietario del 2026-11-26;
`crates/app/src/preferences/theme/shared.rs`). Tra gli avvisi di leggibilità e i colori, ogni
impostazione è un blocco con il nome su una riga sua e, sotto, il controllo (che prende lo spazio
rimasto), il valore (larghezza fissa) e *Ripristina*, così i valori e i pulsanti restano allineati sul
bordo destro. Una prima versione metteva i nomi in una colonna di una griglia: in italiano, e con il
testo al 150%, la griglia era più larga della sezione e *Ripristina* veniva tagliato al bordo della
finestra (segnalazione del proprietario); con il nome sopra niente può uscire, e un menu a tendina
troppo stretto accorcia il testo con i puntini. I blocchi sono: **Testo**, un
cursore per la dimensione di tutto il testo, 85–150% di quella della base a passi di 5, e menu a
tendina per i caratteri dell'interfaccia, dei numeri e dei percorsi dei file tra i caratteri di
testo inclusi (quello musicale, Bravura, non si offre: disegnerebbe simboli al posto delle lettere);
**Linee, angoli e ombre**, sei cursori con limiti sicuri (angoli 0–16 px, linee 1–4, la decorazione
del focus 2–6 come chiedono le WCAG 2.4.13, la sfocatura dell'ombra 0–32 e la distanza 0–16, la
cornice dei dialoghi 1–8); **Densità**, *Comoda* o *Compatta*. Ogni valore ha il suo *Ripristina*;
anche il doppio clic su un cursore dà il valore della base (ADR-0046).

Questi valori sono **uguali nelle due metà** (scelta del proprietario): `set_shared` scrive la
sostituzione in tutte e due le liste del tema personalizzato, e si leggono dalla metà chiara, quella
da cui li prende l'interfaccia. Come per i colori, un valore uguale a quello della base toglie la
sostituzione. Una sola percentuale rappresenta le sei dimensioni del testo, ognuna scalata con
l'aritmetica intera:

```rust
pub(crate) fn scaled(size: u8, percent: u16) -> u8 {
    let pixels = (u32::from(size) * u32::from(percent) + 50) / 100;
    u8::try_from(pixels)
        .unwrap_or(MAX_TEXT_SIZE)
        .clamp(MIN_TEXT_SIZE, MAX_TEXT_SIZE)
}
```

`text_scale` rilegge la percentuale come il passo le cui sei dimensioni scalate sono esattamente
quelle salvate (i test controllano ogni passo di ogni coppia integrata), così il cursore non salta
quando le Preferenze si riaprono. Un cambiamento si applica subito: `Ui::set_theme` reimpagina tutta
la finestra quando cambia il testo (ADR-0044 TX9); un passo del cursore del testo costa circa 0,7 ms
in nativo sulla macchina di sviluppo, molto dentro i 16 ms di una reimpaginazione. I testi sono 20
messaggi nuovi nei sei cataloghi, con parole semplici ("Angoli arrotondati", "Inter, cifre della
stessa larghezza"), con cinque voci del glossario; la scena `theme-text-lines` mostra il testo al
110% e gli angoli a 12 px. Test: quattro in `shared.rs` (la scala, ogni passo riletto, le due metà e
solo le differenze con i limiti, i colori intatti) e tre test d'integrazione (le righe prima dei
colori, la dimensione del testo nelle due metà e ripristinata con il suo cursore, forme, densità e
un carattere salvati, mandati alla finestra e ognuno ripristinato, e ogni controllo di ogni sezione delle Preferenze dentro
il pannello nelle sei lingue con il testo al 150%, che ha fatto dividere la larghezza anche ai nomi
dei colori e alle colonne della sezione Riproduzione invece di prendere quella del loro
contenuto); cinque bug inseriti di
proposito sono stati presi, uno solo dopo che il test ha controllato ogni controllo subito dopo il
suo *Ripristina* (un *Ripristina* successivo, che riporta indietro tutti i controlli, lo
nascondeva).

**Il selettore dei colori nell'editor** (SCALETTA F2.12b3b, scelte 1–7 e variante B del proprietario
del 2026-11-26). Il campione di ogni colore è adesso un `SwatchButton` (`orchestra-ui`: disegnato
come un campione, si comporta come un pulsante, chiamato "Scegli il colore «Colore d'accento»" per i
lettori di schermo). Un clic apre un `ColorPicker` **dentro l'elenco, sotto la sua riga** (variante B:
nessun livello sopra la finestra): la riga di ogni colore sta adesso in un blocco suo, e il selettore
si aggiunge a quel blocco, così le righe sotto scendono. Le righe restano allineate senza una
griglia: ognuna ha le stesse parti con le stesse larghezze (il segno di avviso 18 px fissi, il nome e
il campo che si dividono il resto). Il selettore viene impaginato prima di prendere il focus, così il
focus lo porta in vista per intero (una prima versione gli dava il focus prima dell'impaginazione e
restava sotto la parte visibile, come ha mostrato lo screenshot). Ogni movimento del selettore
(`ThemeMessage::Picked`) imposta subito il colore (tutta la finestra è l'anteprima), scrive il suo
codice nel campo e aggiorna la leggibilità; un codice scritto nel campo, o *Ripristina*, muove il
selettore aperto (`follow_in_picker`). *Invio* (il nuovo `on_done` del selettore) o un nuovo clic sul
campione tengono il colore e chiudono; *Esc* ridà il colore con cui si era aperto e chiude, senza
chiudere le Preferenze (il selettore riceve il tasto per primo); aprire il selettore di un'altra riga
chiude il primo, tenendone il colore; la striscia della trasparenza compare solo per un colore
trasparente nella base del tema (l'ombra). Un passo del selettore, con la finestra ridisegnata intera
a 1920 × 1200, richiede circa 7,4 ms in nativo sulla macchina di sviluppo (16 ms al massimo). Test
(3 in più in `crates/app/tests/theme.rs`): il selettore si apre sotto la sua riga, in vista e con il
focus, le frecce impostano il colore, Invio lo tiene; Esc annulla e lascia aperte le Preferenze, il
campo muove il selettore, un'altra riga chiude il primo; trasparenza solo per l'ombra. Cinque bug
inseriti di proposito sono stati presi.

**Il trascinamento del selettore, veloce e fermo** (segnalazioni del proprietario del 2026-11-26).
Trascinare era molto lento provando il programma con `cargo run`: misurato, la versione di sviluppo
spendeva circa 18 ms di lavoro e 282 ms per ridisegnare tutta la finestra a ogni passo (la versione
di rilascio: 1 ms e 11 ms). Il profilo di sviluppo adesso ottimizza le dipendenze e i nostri due
crate di disegno (`Cargo.toml`, una precisione di ADR-0035): 2,8 ms e 15,6 ms. E trascinando su e
giù nel quadrato sembrava che la sezione scorresse: gli avvisi di leggibilità sopra il selettore
compaiono e scompaiono mentre il colore cambia, spostando di una riga tutto ciò che sta sotto mentre
lo scorrimento restava fermo. `ThemeEditor::keep_picker_still` adesso sposta lo scorrimento della
stessa quantità dopo ogni aggiornamento (come l'ancoraggio dello scorrimento dei browser), così il
selettore resta sotto il puntatore; l'editor conosce la sua area che scorre dalla sezione Aspetto
(`set_scroll_area`). Un test controlla che il selettore non si sposti mentre sopra compaiono avvisi.

**Gli anelli del fuoco nelle aree che scorrono.** `ScrollArea` taglia tutto al suo riquadro
visibile, e l'anello del fuoco si disegna 3 px fuori dal suo controllo (1 px + `focus-width`): la
sua documentazione chiede al contenuto di lasciare un margine. Le colonne delle sezioni Aspetto e
Riproduzione non ne avevano, e l'elenco dei comandi della sezione Tastiera riempiva tutto il
riquadro, quindi gli anelli dei controlli ai bordi venivano tagliati (il proprietario ha visto
quello di *Duplica*). Adesso le due colonne hanno il margine piccolo (`Space::S`, 8 px, 4 px in
compatto) e l'elenco sta in una colonna che ce l'ha.

**Testi.** I 24 nomi dei colori (`theme-color-*`) e i testi dell'editor nei sei cataloghi;
`number-decimal-separator` se n'è andato insieme ai numeri. Il glossario si arricchisce dei nomi
dei colori, delle parole dell'editor e di *leggibilità* (en *readability*, fr *lisibilité*, de
*Lesbarkeit*, es *legibilidad*; cataloghi degli schemi di colore di KDE, quelli di MuseScore
Studio, la pagina Understanding delle WCAG, web.dev in spagnolo, una mappa tedesca delle WCAG 2.2).

**Test.** In `theme.rs` (4): colori letti e scritti, nomi unici, duplica, scelta, rinomina ed
elimina, solo le differenze conservate. In `readability.rs` (7): le soglie; il caso del
proprietario (testo secondario nero sulla metà scura: un avviso, *più chiaro*); uno sfondo bianco
(un avviso sullo sfondo, *più scuro*); una coppia singola che offre tutti e due i colori; la via più
vicina che vince; il colore modificato per ultimo come colpevole; e **ogni caso che un utente può
creare con un colore**: ogni coppia integrata, tutte e due le metà, ogni colore messo a nero, bianco
o un grigio medio, con e senza l'ultima modifica ricordata. Per ogni avviso il test controlla, con il
`contrast_failures` del tema stesso (indipendente dal codice provato), che fare ciò che dice
funzioni, che la direzione consigliata sia giusta, che il colore consigliato sia il più vicino, che
venga scelta la via più breve, e che *Ripristina* arrivi solo quando nient'altro funziona.
`crates/app/tests/theme.rs` (8), attraverso la finestra di prova e la tastiera: una coppia
duplicata, un colore scritto e ripristinato, un valore che non è un colore, i campi che seguono la
metà, un colore che si legge male spiegato in cima, il nome confermato e reso unico, *Elimina*
chiesto e risposto, i testi nelle sei lingue (i segnaposto di ogni frase), e gli anelli del fuoco di
ogni controllo di Aspetto, Riproduzione e Tastiera dentro la loro area che scorre. Otto bug
inseriti di proposito sono stati presi (cinque nei consigli, tre margini tolti); una modifica
inserita era equivalente. Gli screenshot
`theme-editor` e `theme-contrast` mostrano un tema con l'accento cambiato e un avviso di
leggibilità; `preferences-dialog` adesso mostra *Duplica* ed *Elimina*.

#### I file dei temi

**Che cosa vede l'utente** (ADR-0052, SCALETTA F2.12b2b). *Importa…* ed *Esporta…* accanto a
*Duplica* ed *Elimina*. *Esporta…* (disattivato per una coppia integrata: dentro non c'è niente
dell'utente) apre la finestra di scelta del sistema con il filtro *Temi di Orchestra*, proponendo il
nome del tema (`Night.orchestra-theme`), e scrive il tema personalizzato scelto. *Importa…* legge un
file e **aggiunge** il suo tema a quelli personalizzati, senza mai sostituirne uno: un nome già usato
riceve un numero ("Night (2)"), e il tema importato viene scelto subito. Quando alcune voci non si
possono usare un breve resoconto dice quante; un file che non è un file di tema, è danneggiato,
troppo grande o più recente dà un errore tradotto che lo nomina, e non cambia nulla.

**Il file** (`crates/io/src/theme_file.rs`, `orchestra_io::theme_file`). JSON con la versione per
prima e un tema personalizzato, esattamente come lo tiene il file delle impostazioni:

```json
{
  "orchestra_theme": 1,
  "theme": {
    "name": "Night",
    "base": "studio",
    "light": [{ "color": "accent", "value": "#3366ccff" }],
    "dark": [{ "color": "accent", "value": "#5b9bf0ff" }]
  }
}
```

Il lettore e lo scrittore di un tema personalizzato del file delle impostazioni sono condivisi
(`read_custom_theme`, `written_custom_theme`), così un tema vuol dire la stessa cosa nei due file.
`from_bytes` e `load` lo leggono in modo tollerante una sostituzione alla volta e contano ciò che
scartano o ignorano (`ThemeFile::dropped`); il file intero fallisce con un `ExchangeFileError` quando è
illeggibile, più grande di 1 MiB, non è JSON, non ha `orchestra_theme` o un oggetto `theme`, o è più
recente della versione 1. `to_bytes` e `save` scrivono in modo sicuro. La catena delle migrazioni è
vuota e usa il motore condiviso; il file golden `tests/golden/theme-v1/Night.orchestra-theme` (colori
nelle due metà, uno trasparente, testo, linee e densità, un token del futuro) si legge e si riscrive
identico byte per byte.

**L'importazione** (`crates/app/src/preferences/theme/files.rs`, `import`). Il nome è quello del
file, o il nome del file senza estensione, reso unico; una base che questo Orchestra non conosce
diventa Studio; testo, linee e densità si rendono uguali nelle due metà, vince la metà chiara; le
sostituzioni di token sconosciuti si conservano (un Orchestra più recente le ritrova). Il conteggio
del resoconto somma le voci scartate dal lettore, una base sostituita, testo, linee e densità propri
della metà scura, e ciò che la conversione della finestra (`custom_theme_from_settings`) non sa
usare. **L'esportazione** aggiunge l'estensione a un nome scritto senza e chiede prima di sostituire
un file che la finestra di scelta non ha confermato, come *Salva con nome*. La finestra di scelta
della demo ha adesso tre possibili richiedenti (`ChooserOwner`: il progetto, l'editor delle
scorciatoie, l'editor dei temi), e `ThemeOutcome` guadagna `Choose(request)` e
`ThemeAndReport(dialog)` (il tema applicato, poi il resoconto).

**Testi.** 12 messaggi nuovi nei sei cataloghi (i motivi del sistema riusano i testi di errore del
progetto, come per i file delle scorciatoie). **Test.** `crates/io/tests/theme_file_cases.rs` (4): il
file golden, la tolleranza, i file rifiutati, il salvataggio e la rilettura con il percorso che
fallisce. In `files.rs` (2): un'importazione aggiunta, scelta, chiamata come il file e resa unica; le
voci sconosciute e discordanti contate. `crates/app/tests/theme.rs` (3 in più): l'esportazione
disattivata per una coppia integrata, la sua richiesta e il tema scritto, la domanda di
sostituzione; l'importazione scelta e mostrata, una seconda numerata; il resoconto, e un file che non
è un tema rifiutato. Quattro bug inseriti di proposito sono stati presi.

#### Cambiare la lingua a programma aperto

**Cosa vede l'utente** (SCALETTA F2.13, ADR-0053). In *Preferenze → Lingua* la prima voce ora
nomina la lingua che dà il sistema, *Lingua del sistema (Deutsch)*, e la nota "vale dal prossimo
avvio di Orchestra" non c'è più: scegliere una lingua mostra **subito tutta la finestra in quella
lingua** (menu, barra del titolo, contenuto, le Preferenze stesse, che si riaprono su Lingua con il
fuoco sul menu a tendina). Scegliere *Lingua del sistema* prima rilegge le lingue del sistema.

**Da dove arrivano le lingue del sistema** (`crates/ui/src/platform/language.rs`). Un piccolo
trait, come per gli appunti:

```rust
pub trait LanguageSource: fmt::Debug {
    fn preferred_languages(&self) -> Vec<String>;
    fn locale(&self) -> Locale {
        let languages = self.preferred_languages();
        Locale::negotiate(languages.iter().map(String::as_str)).unwrap_or(Locale::EnUs)
    }
}
```

`SystemLanguages` chiede a `sys-locale` (su Linux l'ambiente, `LANGUAGE` poi `LC_ALL`,
`LC_MESSAGES`, `LANG`; su Windows e macOS l'elenco ordinato del sistema), `FixedLanguages`
risponde con un elenco dato in anticipo: la dimostrazione ne tiene uno vuoto finché `main.rs` non
le passa quello del sistema con `Demo::set_language_source`, così test e screenshot non dipendono
mai dalla macchina. All'avvio `main.rs` usa `SystemLanguages.locale()` quando le impostazioni
dicono *Lingua del sistema*.

**Come la finestra viene mostrata di nuovo** (`Demo::set_language`). La strada è **ricostruire le
viste dal modello e dalle impostazioni**, non insegnare a ogni widget la chiave del suo messaggio:

1. `Localizer::new(locale)` e `DemoTexts::new` preparano tutti i testi nella nuova lingua;
2. le Preferenze, se aperte, si chiudono (la loro sezione viene ricordata);
3. quello che non è una vista viene rinominato sul posto: il registro (`ActionTexts::apply`: nomi,
   mnemonici, nomi dei tasti; le scorciatoie dell'utente e gli stati delle azioni restano), la
   barra dei menu disegnata (`Ui::set_menu_bar_model`, che sostituisce i titoli della barra ma
   tiene il widget della barra, importante dentro la nostra barra del titolo, che possiede anche
   la cornice della finestra), i pulsanti della nostra barra del titolo
   (`Ui::set_window_button_names`); su macOS `WindowRequest::RebuildSystemMenu` fa ricostruire
   alla finestra la barra di `muda`;
4. la colonna del contenuto sotto la barra viene tolta e ricostruita da `build_content`, la stessa
   funzione che l'ha costruita la prima volta, con un `ContentState` letto dai widget vecchi (il
   metronomo, il conteggio, il volume, il testo del campo, il nome sopra il rigo, il divisore):
   quelle opzioni non appartengono ancora a nessun modello, quindi i loro widget sono l'unico
   posto in cui vivono;
5. le Preferenze si riaprono sulla loro sezione (`open_preferences` ora riceve la sezione).

Il progetto aperto con la sua cronologia di annullamento, le impostazioni e il tema non vengono
mai toccati. Il cambio viene rifiutato (`Ok(false)`) quando la lingua è già quella mostrata, o
quando è aperta un'altra finestra di dialogo o una scelta dei file, così una domanda che aspetta
la sua risposta non si perde mai.

**Test e costo.** `crates/app/tests/language.rs` verifica, per ogni lingua e con i due tipi di
cornice, che dopo il cambio l'albero dell'accessibilità e i testi del registro siano **esattamente**
quelli di una finestra costruita da subito in quella lingua (nessun testo rimasto indietro), che
quello che l'utente aveva cambiato sopravviva, che le Preferenze tornino su Lingua con il fuoco,
che *Lingua del sistema* rilegga il sistema, e che una finestra di dialogo faccia aspettare il
cambio; cinque errori inseriti apposta sono stati tutti scoperti. `crates/app/benches/language.rs`
misura tutto il cambio con il fotogramma disegnato: 17,2 M istruzioni, circa 10 ms sul portatile
di riferimento (budget: 50 ms dall'input al fotogramma).

#### Cosa condividono file, sezioni e azioni dell'applicazione

Quarta revisione del codice (2026-12-01, punti A7–A9, approvati dal proprietario), in
`orchestra-app`: `src/file_failure.rs` (nuovo), `src/actions.rs`, `src/preferences.rs` e i punti
che ne avevano copie proprie. Sullo schermo e nei cataloghi non cambia nulla.

**Una sola regola per i motivi del sistema (A7).** Quando un file non si può leggere o scrivere,
l'utente può intervenire su pochi motivi (il file non c'è, un permesso è negato, il disco è
pieno); ogni altro è "non si è potuto leggere" o "non si è potuto scrivere". *Apri* e *Salva*, il
recupero di una copia, e l'importazione e l'esportazione dei file di scorciatoie e di tema
sceglievano ciascuno con il proprio `match` sul tipo di errore. Ora chiedono

```rust
pub(crate) const fn io_reason(kind: ErrorKind, writing: bool) -> IoReason
```

e scelgono solo le proprie parole; `IoReason::key` dà la chiave di catalogo del progetto, che la
finestra del recupero formatta da sé. Il salvataggio automatico tiene il suo breve elenco
(`autosave_dialogs`): nomina solo i motivi che lo fanno fermare.

I file di scorciatoie (`KeyboardTexts`) e i file di tema (`FileTexts`) caricavano ciascuno gli
stessi 11 testi (le frasi del progetto per quei motivi, la nota "lasciato com'era" dopo una
scrittura fallita, e la domanda prima di sostituire un file). Ora tengono ciascuno un
`FileFailureTexts`, in un campo chiamato `files`, il cui `io_message(kind, writing)` sceglie la
frase; il modello con un valore è ancora controllato nelle sei lingue attraverso i `templates()` di
ogni sezione.

La quinta revisione (A1) ha fatto un passo in più: con un solo tipo d'errore per i due tipi di
file, le due finestre d'errore delle sezioni sono diventate una, `file_failure::exchange_error_dialog`,
che ogni sezione chiama con le sue tre frasi (`ExchangeTexts`: un file di un altro tipo, un formato
più recente, un file danneggiato) e il messaggio che la chiude.

**Un solo `set_label` (A8).** Dare a un'etichetta un testo nuovo e rifarne il layout solo quando
cambia era scritto due volte (le sezioni Tastiera e Tema); la sezione Salvataggio e i valori della
Riproduzione rifacevano sempre il layout dell'etichetta. `preferences::set_label` è ora l'unico
aiuto, usato da tutti e quattro, così un aggiornamento che dà a un'etichetta il testo che ha già
non costa nessun layout.

**Una sola tabella delle azioni (A9).** Le quindici azioni erano nominate in cinque punti (la
struttura `ActionIds`, `all()`, le tabelle delle specifiche, la registrazione, la costruzione degli
indici). Una macro locale, `action_table!`, ora prende ogni azione una volta sola, con la sua
documentazione e la sua specifica:

```rust
action_table! {
    /// `file.new`.
    new => global("file.new", "menu-file-new", everywhere(ch(PRIMARY, 'n')?), None),
    // …
}
```

e scrive `ActionIds` con i suoi campi con nome (così `ids.preferences` si legge come prima),
`all()`, `from_registered`, il numero delle azioni e `specs()`, tutti nello stesso ordine per
costruzione. I passi della Fase 2B aggiungeranno molte azioni (solo l'inserimento delle note); ognuna
sarà una voce.

Test: un test unitario di `io_reason` (motivi di lettura e di scrittura, un file mancante mentre si
scrive è un fallimento di scrittura); tutti i test esistenti dell'applicazione (finestre dei file di
scorciatoie e di tema, *Apri* e *Salva*, recupero, il registro sulle tre piattaforme) invariati.

**I testi dati al registro in ordine (quinta revisione del codice, D1).** `ActionTexts::apply`
dava al registro il nome e il mnemonico di ogni azione cercandoli ogni volta nel suo elenco: O(azioni²)
in tutto, innocuo con quindici azioni, meno con le decine della Fase 2B. Il registro chiede
nell'ordine di registrazione, che è l'ordine dell'elenco (entrambi vengono da `specs`), quindi
`entry_in_order` risponde a ogni domanda con la voce successiva e ricorre a una ricerca solo per una
domanda fuori ordine: O(azioni).

**Errori che non possono capitare, e un solo orologio (sesta revisione del codice, P1.1 e
P1.4).** Gli errori dell'interfaccia (`UiError`: un widget sconosciuto, la radice rimossa) sono
nostri bug, eppure una trentina di chiamate della dimostrazione e delle Preferenze (aprire un
dialogo, aggiungere, togliere o dare il fuoco a un widget) li scartavano con `let _ =`, e la
costruzione della dimostrazione appendeva un widget alla radice senza dire nulla quando mancava il
suo genitore. Ora passano da `orchestra_invariant::ok_or_bug`, e la costruzione da
`root_after_bug`: le build di rilascio proseguono come prima, quelle di debug (ogni test) si
fermano sulla riga che ha fallito. I pochi scarti legittimi tengono `let _ =` con un commento
(l'azione di una tecnologia assistiva su un widget tolto nel frattempo, uno strato di attesa già
presente, una lingua il cui catalogo era già caricato).

La dimostrazione leggeva anche gli orologi da sola in cinque punti: `Instant::now()` per il timer
del salvataggio automatico e i risvegli, `SystemTime::now()` per gli orari delle copie di recupero.
Il tempo monotono ora viene sempre dall'interfaccia (`Ui::now`, spostato da `advance`, che i test
guidano), e la data da `Demo::wall_clock`, quella del sistema nel programma e impostabile con
`Demo::set_wall_clock` per i test e gli screenshot. Un test non può più dipendere, per quelle
strade, dalla velocità della macchina che lo esegue.

**La risposta del thread di lavoro, sempre in un passaggio successivo (ADR-0054 AT1).** Il
fallimento intermittente dei test di recupero (circa una volta su trenta, su macOS nella CI e in
locale) aveva un'altra causa, trovata facendo quanto sopra: subito dopo aver mandato un lavoro, la
dimostrazione prendeva tutte le risposte già arrivate, quindi su una macchina veloce la risposta
del thread veniva gestita nello stesso passaggio, lo stato occupato non durava nessun passaggio, e
un test che poi aspettava il lavoro (`wait_for_project`) o guardava lo stato occupato falliva. Ora
si prendono subito solo le risposte dei lavori eseguiti sul thread dell'interfaccia
(`ProjectWorker::take_ran_here`); quella del thread arriva nel passaggio successivo, che il suo
risveglio fa partire subito. Per l'utente non cambia nulla, e i test sono deterministici: 60
esecuzioni di fila delle sei suite interessate, senza un fallimento.

#### Le finestre di scelta dei file

**Che cosa vede l'utente** (ADR-0050 DG4, SCALETTA F2.12a5a). *File → Apri…* (Ctrl+O, ⌘O) e *File
→ Salva come…* (Ctrl+Maiusc+S, ⇧⌘S) aprono la finestra **del sistema** per scegliere un file: i
dialoghi nativi su Windows e macOS (lì un foglio attaccato alla finestra), quella del portale XDG
del desktop su Linux (la finestra di scelta di KDE o di GNOME, quella che il desktop fornisce). Il
titolo è *Apri progetto* o *Salva progetto come*, mostra i file `*.orchestra` sotto il filtro
*Progetto Orchestra*, e *Salva come* propone `Senza titolo.orchestra` (o il nome del progetto, quando
ne ha uno). Che cosa succede al percorso scelto è materia della sezione seguente (F2.12a5b). Mentre la scelta
è aperta la nostra finestra continua a ridisegnarsi, ma niente al suo interno reagisce e non la si
può chiudere. Su un Linux senza alcuna finestra di scelta, l'utente riceve un errore, *Impossibile
scegliere i file*, che dice di installare `xdg-desktop-portal` e il pacchetto del desktop.

**I pezzi** (`crates/ui/src/platform/file_chooser/`). `FileRequest` è ciò che l'applicazione chiede:
aprire o salvare, il titolo, il nome del filtro e le estensioni, il nome proposto quando si salva,
la cartella di partenza (per ora nessuna: il sistema apre allora l'ultima usata). `FileChoice` è la
risposta: `Chosen(path)`, `Cancelled` o `Unavailable`. La finestra avvia la scelta attraverso il
trait privato del crate `FileChooser`, la cui unica implementazione, `system.rs`, è l'unico file
che nomina `rfd` (0.18.0, con le funzionalità `xdg-portal` e `wayland`: la seconda è quella che dà
al portale la nostra finestra come genitore su Wayland). Il percorso:

1. l'applicazione chiama `Ui::choose_file(request, list)`, che mette sopra la finestra un livello
   modale vuoto e conserva la richiesta;
2. dopo ogni gruppo di eventi la finestra chiede `WindowApp::take_file_request()` e, se ce n'è una,
   avvia la scelta con la nostra finestra come genitore (`set_parent`, letto sul thread principale
   mentre la finestra esiste di sicuro);
3. un thread di lavoro, `orchestra-file-chooser`, aspetta la risposta, così il thread
   dell'interfaccia resta libero;
4. la risposta torna attraverso il proxy del ciclo degli eventi come `ShellEvent::FileChosen` e
   arriva a `WindowApp::file_chosen`, dove l'applicazione toglie il livello (`Ui::file_chosen`) e
   agisce:

```rust
// The application asks (an action's handler, `crates/app/src/demo.rs`):
let _ = self.ui.choose_file(open_request(&self.files), list);

// The window answers later, through the proxy (`WindowApp::file_chosen`):
fn file_chosen(&mut self, choice: FileChoice, list: &mut DisplayList) {
    self.ui.file_chosen(list); // the blocking layer goes
    match choice {
        FileChoice::Chosen(path) => { /* the open project opens or saves it (F2.12a5b) */ }
        FileChoice::Cancelled => {}
        FileChoice::Unavailable => { /* the error dialog */ }
    }
}
```

**Dove nasce la finestra di scelta.** Le finestre di `rfd` fanno il loro lavoro quando il loro future
viene *creato*, non quando viene interrogato la prima volta. Su macOS questo vuol dire chiamare
`AppKit`, cosa che va fatta sul thread principale: il future si crea in `SystemChooser::start`,
chiamato dal ciclo degli eventi, e il foglio non blocca. Su Windows la creazione avvia il thread di
`rfd` con la finestra del sistema, di proprietà della nostra. Su Linux la creazione chiama subito il
portale, quindi lì avviene sul thread di lavoro, dopo la sonda descritta sotto. Il thread di lavoro
aspetta con `block_on`, una dozzina di righe nostre su `std::task::Wake` (il waker risveglia il
thread, che dorme tra un'interrogazione e l'altra): qui `futures-lite` e `zbus` sono dipendenze
solo di Linux e `pollster` arriva solo con la funzionalità Linux di `rfd`, quindi un crate nuovo
per Windows e macOS non valeva la pena. Se il sistema rifiuta il thread di lavoro, la risposta è
`Unavailable`, mai il silenzio.

**Annullato o fallito?** (`portal.rs`, Linux). `rfd` risponde `None` sia quando l'utente annulla
sia quando non si è potuto aprire nulla (nessun portale FileChooser, poi nessun `zenity` come
ripiego). Perciò, prima di mostrare qualcosa, il thread di lavoro legge la proprietà `version` di
`org.freedesktop.portal.FileChooser` con `org.freedesktop.DBus.Properties.Get`, su una connessione
`zbus` tutta sua con le chiamate limitate a 5 s: la chiamata riesce esattamente quando un back end
del portale implementa la scelta dei file. Se fallisce, `program_in_path` cerca `zenity` nelle
cartelle del `PATH`. Senza nessuno dei due, la risposta è subito `Unavailable`; altrimenti `rfd`
parte e il suo `None` vuol dire `Cancelled`. La decisione vera e propria, `decide(available,
show)`, riceve le due parti del sistema come chiusure, così i test provano ogni caso. Un caso
resta silenzioso ed è annotato (ADR-0050, `docs/native-deps.md`): un portale che risponde su un
sistema senza libdbus-1 e senza `zenity`.

**Il livello che blocca** (`crates/ui/src/widget/ui/files.rs`). Un livello della pila dei dialoghi
il cui pannello è `Blocker`, un widget senza dimensioni che non disegna nulla: la finestra resta
com'era, ma la radice del livello consuma il puntatore, nessun widget al suo interno può prendere il
fuoco (quindi tasti, testo digitato e Tab non raggiungono nulla), e la barra dei menu e le
scorciatoie sono spente come sotto qualunque dialogo: un secondo Ctrl+O non può aprire una seconda
scelta. Non è uno dei `Ui::dialogs`, e il nodo della finestra non lo elenca per le tecnologie
assistive, che devono leggere invece la finestra di scelta del sistema. `Ui::choose_file` risponde
`false` finché una scelta è in attesa, `Ui::choosing_file` dice se ce n'è una, e la shell
(`crates/ui/src/window/shell.rs`) tiene un suo indicatore `choosing`: finché è acceso non avvia
altre scelte e ignora le richieste di chiusura (il pulsante del sistema, Alt+F4, Esci), come fanno
Windows e macOS con il genitore di un dialogo modale.

**Nell'applicazione** (`crates/app/src/files.rs`). `FileTexts` legge le sei chiavi nuove dei
cataloghi (`file-untitled`, `file-filter-project`, `file-open-title`, `file-save-title`,
`file-chooser-unavailable-title`, `file-chooser-unavailable-message`), togliendo i segni di
isolamento che Fluent mette intorno al nome del programma. `open_request` e `save_request`
costruiscono le due richieste con l'estensione `orchestra_io::PROJECT_EXTENSION` (una costante nuova
di `io`, ADR-0029 S14, così il programma la scrive in un posto solo), e `unavailable_dialog`
l'errore con il suo pulsante *OK*. Le azioni `file.open` e `file.save-as` adesso sono attive;
`file.new` e `file.save` sono arrivati con F2.12a5b. Il glossario ha due termini nuovi, *project* e
*untitled*, cercati nei cataloghi di MuseScore Studio e nei manuali tradotti di Logic Pro e Cubase.

**Quanto costa.** Su Linux il binario release dopo lo `strip` cresce di 181 248 byte (+1,4%,
compresi il codice e i testi di questo passo) e `rfd` aggiunge circa 7 s di lavoro a una
compilazione release da zero; crate nuovi: `rfd` e `pollster` su Linux, `rfd` su Windows, `rfd`,
`block2` 0.6, `dispatch2` e `objc2-uniform-type-identifiers` su macOS (`block2` 0.6 è elencato in
`deny.toml` accanto allo 0.5 di winit). La sonda costa una connessione e una chiamata per ogni
scelta, sul thread di lavoro.

**Test.** `platform/file_chooser/tests.rs`: la decisione nei suoi tre casi (la finestra di scelta
mai mostrata quando nulla può comparire), la ricerca nel `PATH`, le due richieste, `block_on` con un
future già pronto e con uno risvegliato da un altro thread (`program_in_path` si compila su ogni sistema, anche se solo Linux la chiama, così i suoi test girano su tutti e tre). `crates/ui/tests/file_chooser.rs`: una
richiesta alla volta, il livello che blocca la digitazione, Tab, un clic, le scorciatoie e F10, il
fuoco che torna dopo la risposta, una scelta sopra un dialogo, nessun dialogo per le tecnologie
assistive. `widgets_no_alloc.rs`: l'input dietro il livello non alloca nulla.
`crates/app/tests/files.rs`: Ctrl+O e Ctrl+Maiusc+S con i loro testi e il filtro, un secondo Ctrl+O
rifiutato, un file mancante scelto e segnalato (F2.12a5b), *Cancelled*, la finestra di errore per *Unavailable*, i
testi nelle sei lingue. Una finestra di scelta vera ha bisogno di un desktop: si prova a mano.

#### Il progetto aperto

**Che cosa vede l'utente** (ADR-0050 DG5, SCALETTA F2.12a5b). La finestra porta il nome del
progetto: *Senza titolo — Orchestra* per un progetto mai salvato, *Brano — Orchestra* per
`Brano.orchestra`, con un pallino davanti (*• Brano — Orchestra*) finché ha modifiche non salvate;
la nostra barra del titolo mostra lo stesso testo. *File → Nuovo* (Ctrl+N) crea un progetto nuovo,
*Apri…* ne legge uno, *Salva* (Ctrl+S) scrive sopra il file del progetto (o ne chiede uno la prima
volta), *Salva come…* scrive un file nuovo, che da quel momento è quello del progetto. Prima di
*Nuovo*, prima di *Apri* e prima che la finestra si chiuda (Esci, il pulsante di chiusura del
sistema, Alt+F4, il pulsante di chiusura della nostra barra) un progetto con modifiche non salvate
chiede *Salvare le modifiche a «Brano»?* con *Salva*, *Non salvare* e *Annulla*. Un nome scritto
senza `.orchestra` la riceve; se un file con il nome così ottenuto esiste già, il programma chiede
*Esiste già un file con nome «Brano.orchestra». Sostituirlo?* (il focus su *Annulla*, così Invio ed
Esc conservano entrambi il file). Ogni fallimento è un errore tradotto che nomina il file, con il
percorso sotto il messaggio.

**La logica** (`crates/app/src/project/mod.rs`), senza widget, così i test percorrono ogni strada:

- `new_document()`: ciò che crea *Nuovo*. Il modello non ha valori predefiniti di proposito
  (`DocumentBuilder::new` li riceve), quindi finché non esiste la finestra "nuova partitura" sono
  costanti qui: 4/4, ♩ = 120 non stampato, Do maggiore, **una battuta vuota**, nessuna traccia. Una
  battuta perché il modello ne tiene almeno una ovunque (cancellare battute ne lascia sempre una).
- `OpenProject`: l'`Editor` (l'unica cronologia, ADR-0026), il percorso del file (`None` per
  *Senza titolo*) e lo **stato della cronologia** dell'editor quando è stato aperto o salvato
  l'ultima volta. `is_modified()` lo confronta con lo stato attuale, oppure risponde `true` finché
  un gesto (un trascinamento) è aperto; da F2.22c1 annullare fino al punto salvato non è più una
  modifica e ripristinare lo è di nuovo (precisazione L6 dell'ADR-0066, che completa DG5).
  `save_job(path)` crea il lavoro che scrive una fotografia del documento, e
  `saved_at(path, state)` adotta il percorso e lo stato quando quel lavoro è riuscito (F2.14a, vedi
  *Il thread di lavoro dei progetti*).
- `ProjectFlow`: il progetto e il passo (`Step`) in cui si trova, `Idle`, `Asking(Then)`,
  `Saving(Option<Then>)`, `Replacing { path, then }`, `Opening`, oppure (da F2.14a)
  `Writing(Option<Then>)` e `Reading`, dove `Then` è ciò che aspetta
  che il progetto sia messo al sicuro (`New`, `Open`, `Close`). Ogni ingresso (`new_project`,
  `open`, `save`, `save_as`, `close`, `save_answer`, `chosen`, `replace_answer`, e `finished` per la
  risposta di un lavoro) risponde con un `ProjectEffect` facoltativo: chiedere di salvare, aprire
  una finestra di scelta, confermare una sostituzione, consegnare un lavoro al thread di lavoro,
  segnalare un fallimento, oppure chiudere. Un comando mentre un passo è aperto viene
  ignorato; ciò che aspetta parte solo se il progetto è stato davvero messo al sicuro (*Non
  salvare*, o un salvataggio riuscito).
- `with_project_extension(path)`: aggiunge `.orchestra` a meno che l'estensione non sia già quella
  (maiuscola o minuscola), lavorando sull'`OsStr` e mai su una stringa con perdite: `Brano.txt`
  diventa `Brano.txt.orchestra`, `Brano.` diventa `Brano.orchestra`.

```rust
// Quit with unsaved changes, a project never saved:
let mut flow = ProjectFlow::new(OpenProject::new()?);
// … the document changes through flow.project_mut().editor_mut() …
assert_eq!(flow.close(), Some(ProjectEffect::AskToSave { name: None }));
assert_eq!(flow.save_answer(SaveAnswer::Save), Some(ProjectEffect::ChooseSave { name: None }));
// The chooser answers "…/Song": the flow hands out the job that writes "…/Song.orchestra".
let Some(ProjectEffect::Run(job)) = flow.chosen(Some(folder.join("Song"))) else { return };
// The worker thread runs it (F2.14a); its answer lets the window close.
assert_eq!(flow.finished(job.run()), Some(ProjectEffect::Close));
```

Fino a F2.14a lettura e scrittura avvenivano sul thread dell'interfaccia: i benchmark di
`orchestra-io` danno circa 5,5 ms per salvare e 11 ms per caricare la partitura di riferimento
normale, e quella pesante (168 / 396 ms) era una pausa visibile. Ora avvengono su un thread di
lavoro: vedi *Il thread di lavoro dei progetti*.

**I testi** (`crates/app/src/files.rs`). `ProjectTexts` contiene 25 messaggi nuovi dei cataloghi: i
due titoli della finestra, le due domande, i pulsanti *Salva*, *Non salvare*, *Sostituisci*, e un
titolo per ogni operazione fallita con un messaggio per ogni motivo su cui l'utente può agire (file
mancante, permesso negato, illeggibile, troppo grande, non è un progetto, formato più recente,
danneggiato; permesso, disco pieno, errore di scrittura, errore interno; e "il file che c'era è
rimasto com'era" sotto ogni salvataggio fallito). I testi che contengono un nome sono formattati
una volta con un segnaposto, U+E000, al posto del nome (`NameTemplate`), perché la dimostrazione
conserva testi già formattati e non il localizzatore; è sempre Fluent a decidere dove va il nome, e
un test controlla che ogni lingua abbia esattamente un segnaposto. `window_title`,
`save_changes_dialog`, `replace_dialog` e `project_error_dialog` costruiscono il titolo e le
finestre. Il glossario ha due termini nuovi, *don't save* e *replace*, presi dai cataloghi di
MuseScore Studio e della finestra di scelta dei file di GTK 4 (scaricati e consultati il
2026-11-25).

**Nella dimostrazione** (`crates/app/src/demo.rs`). La `Demo` tiene il `ProjectFlow` ed esegue un
passo per Nuovo, Apri, Salva, Salva come ed Esci (ora tutti attivi), per le risposte alle due
domande e per la risposta di una finestra di scelta; `show_effect` trasforma un `ProjectEffect` in
una finestra di dialogo, una scelta del file o `WindowRequest::Close`, e `refresh_title` dà
all'interfaccia il titolo dopo ogni passo.

**In `orchestra-ui`** (una precisione di ADR-0040). Due metodi nuovi di `WindowApp`:
`close_requested(list) -> bool` (la finestra chiede prima di chiudersi: `false` la tiene aperta,
l'app mostra la sua domanda e chiude più tardi con `WindowRequest::Close`) e
`title() -> Option<&str>` (chiesto dopo ogni gruppo di eventi; la finestra chiama `set_title` solo
quando è cambiato, e si apre già con quello). `Ui::set_title` ora aggiorna anche la nostra barra del
titolo (ADR-0049), e `Ui::title` lo legge. Il pulsante di chiusura della nostra barra manda il nuovo
`WindowRequest::RequestClose`, che la finestra tratta come il pulsante di chiusura del sistema,
quindi chiede anche lui all'app.

**Un bug trovato strada facendo** (`crates/core-model/src/edit.rs`). Inserire battute all'inizio di
un documento **senza battute** lasciava il metro iniziale spostato oltre l'ultima battuta nuova,
cosa che la regola 13 della validazione vieta e che il file di progetto non può scrivere
(`SaveError::Encode`). Ora un inserimento in un documento senza battute prende le voci dello span e
il metro iniziale, scartando la copia spostata, e togliere tutte le battute (lo fa solo l'annulla)
aggiunge in fondo una copia del metro della prima battuta che scivola all'inizio; uno span la cui
prima battuta ha un altro metro viene rifiutato, così l'annulla resta esatto. Test:
`bars_inserted_into_a_document_without_bars_keep_it_valid`.

**Test.** `crates/app/tests/project.rs` (14 test): il documento nuovo valido, salvato e riletto,
l'estensione, Salva di un progetto senza titolo, Salva sopra il proprio file, Salva come, la
domanda di sostituzione, la domanda prima di Nuovo, Apri e della chiusura con ogni risposta, un
salvataggio fallito che tiene aperta la finestra, i tre tipi di file che non si possono aprire con i
loro messaggi, il messaggio di ogni errore, i testi nelle sei lingue, e la dimostrazione: il titolo
che segue il progetto, la chiusura con modifiche (Esc, poi Invio, la scelta del file, il
salvataggio, la chiusura), Invio ed Esc che non sostituiscono mai un file. `files.rs`, `demo.rs` e
`actions.rs` seguono il cambiamento (Nuovo e Salva attivi, il Chiudi della nostra barra che chiede,
il nodo della finestra chiamato *Untitled — Orchestra*). Lo screenshot `save-changes-dialog` mostra
la domanda. La chiusura e il titolo di una finestra vera si verificano a mano.

#### Il thread di lavoro dei progetti

**Che cosa vede l'utente** (ADR-0054 AR1, SCALETTA F2.14a). Aprire e salvare un progetto non
bloccano più la finestra. Mentre un progetto viene letto o scritto la finestra continua a
ridisegnarsi e a rispondere al sistema, il puntatore prende la forma di **attesa** del sistema, e
non si può cliccare né scrivere finché il lavoro non è finito: un attimo per una partitura normale
(circa 5 ms per salvare e 11 ms per aprire la partitura di riferimento normale), di più per una
molto grande (168 ms e 396 ms per quella pesante), ma mai una finestra che il sistema segnala come
"non risponde". Premere il pulsante di chiusura durante un salvataggio non viene rifiutato: la
finestra si chiude appena il salvataggio è finito (o chiede delle modifiche, se nel frattempo il
progetto è cambiato).

**Il flusso consegna lavori** (`crates/app/src/project/mod.rs`). Il flusso del *Progetto aperto*
non legge e non scrive più da sé: dove chiamava `orchestra_io`, ora risponde
`ProjectEffect::Run(Job)` e aspetta in uno di due passi nuovi, `Step::Writing(Option<Then>)` o
`Step::Reading`, la chiamata `ProjectFlow::finished(JobAnswer)`.

- `Job::Write { path, state, document }` porta una **fotografia**: `OpenProject::save_job` copia
  il documento (`Document::clone`) con lo stato della cronologia dell'editor. La copia è ciò che paga il thread
  dell'interfaccia; la codifica e la scrittura sono del thread di lavoro. Il documento vero non è
  mai condiviso con il thread di lavoro, così nessuna modifica aspetta mai un lucchetto.
- Quando la risposta dice che il salvataggio è riuscito, `OpenProject::saved_at(path, state)`
  registra come salvato lo stato **della fotografia**: ciò che è cambiato mentre il lavoro era
  fuori conta ancora come modificato.
- `Job::Read { path }` è tutto del thread di lavoro: lettura, analisi e validazione completa di
  ADR-0029 costruiscono lì il documento; il flusso si limita a sostituirlo.
- `Job::run` è una funzione qualunque, così i test eseguono un lavoro dove si trovano, e il thread
  di lavoro usa la stessa funzione.
- Una chiusura chiesta mentre un lavoro è fuori (`ProjectFlow::close`) viene **tenuta**
  (`close_waiting`) e parte dopo la risposta, se niente è fallito e il flusso è inattivo; dopo un
  fallimento si mostra l'errore e la chiusura viene lasciata cadere, così l'utente decide di nuovo.
- Una risposta che non è quella del lavoro (di un altro tipo, o senza lavoro fuori) non cambia
  nulla.

```rust
// Ctrl+S on a project with a file: the snapshot goes to the worker.
let Some(ProjectEffect::Run(job)) = flow.save() else { return };
assert_eq!(flow.step(), &Step::Writing(None));
// … the user keeps editing; on the worker thread:
let answer = job.run();
// Back on the interface's thread: saved at the snapshot's state, still modified.
assert_eq!(flow.finished(answer), None);
assert!(flow.project().is_modified());
```

**Il thread di lavoro** (`crates/app/src/project/worker.rs`). `ProjectWorker` possiede un thread,
`orchestra-projects`, avviato al primo lavoro, con due canali standard: i lavori entrano e girano
**uno alla volta, nell'ordine di invio** (due salvataggi dello stesso file non si incrociano mai,
una lettura dopo un salvataggio vede ciò che il salvataggio ha scritto), le risposte escono nello
stesso ordine. Dopo ogni risposta il thread chiama il **risvegliatore** dato con `set_waker`: nel
programma, il `WindowWaker` della finestra, così il ciclo degli eventi inizia un gruppo e l'app
prende la risposta nel suo `advance` (`try_take`, che non blocca mai). Se il sistema rifiuta un
thread, il lavoro gira subito sul thread chiamante, come prima di F2.14a
(`ProjectWorker::on_this_thread` rende verificabile quella strada). Se un lavoro va in panico (un
bug), il thread lo intercetta e risponde `JobAnswer::Stopped`, che il flusso segnala come
`ProjectError::Stopped`: il titolo solito dell'operazione (*Impossibile salvare «Brano.orchestra»*)
e il messaggio che dice già "È un errore di Orchestra: segnalalo.", quindi non è servito nessun
testo nuovo, e la finestra non resta mai bloccata. Lasciare cadere il thread di lavoro aspetta la
fine dei lavori già inviati: un salvataggio in corso all'uscita viene finito, mai interrotto.
`wait` blocca fino alla risposta successiva e serve solo ai test e agli screenshot, che non hanno
un ciclo degli eventi.

**In `orchestra-ui`** (precisioni di ADR-0040 W3 e di ADR-0045, F2.14a).

- `WindowWaker` (`src/window/mod.rs`): un riferimento `Clone + Send` al proxy del ciclo degli
  eventi, dato all'app una volta con il nuovo `WindowApp::attach_waker`. `wake()` manda un evento
  vuoto (`ShellEvent::Wake`); il gruppo che avvia chiama prima `advance`, poi la finestra prende
  le richieste dell'app, la forma del puntatore e i danni, come dopo ogni evento dell'app. Le
  risposte restano dell'app: portarle nel tipo di evento della finestra farebbe conoscere a
  `orchestra-ui` i tipi dell'app.
- Lo **strato occupato** (`src/widget/ui/busy.rs`): `Ui::begin_busy` mette lo stesso strato modale
  vuoto della finestra di scelta dei file (non disegna nulla, il puntatore e i tasti non arrivano a
  niente sotto, barra dei menu e scorciatoie spente), `Ui::end_busy` lo toglie e restituisce il
  focus, `Ui::is_busy` dice se c'è. Finché c'è, `Ui::pointer_shape` risponde il nuovo
  `PointerShape::Wait` su tutta la finestra, e il nodo di accessibilità della finestra è segnato
  **occupato** (`busy` di AccessKit, `aria-busy` di ARIA), così un lettore di schermo può dire
  perché niente risponde; lo strato non compare come finestra di dialogo. `end_busy` ritrova anche
  ciò che sta sotto il puntatore: senza, la barra del testo del campo tornava solo quando il
  puntatore si muoveva (trovato dai test).
- `PointerShape::Wait` (`src/window/pointer.rs`) diventa `CursorIcon::Wait` di `winit`: `IDC_WAIT`
  su Windows, `wait` del tema dei cursori su X11 e Wayland, e su macOS, dove non esiste un cursore
  di attesa pubblico, il cursore "occupato ma cliccabile" di AppKit (letto nei sorgenti di `winit`
  0.30.13).

**Nella dimostrazione** (`crates/app/src/demo.rs`). `show_effect` trasforma `ProjectEffect::Run` in
`Ui::begin_busy` e `ProjectWorker::submit`; `advance` prende le risposte pronte
(`take_project_answers`), e ognuna toglie prima lo strato occupato, così una domanda o un errore
che porta si aprono sopra l'interfaccia. `attach_waker` passa il risvegliatore della finestra al
thread di lavoro. `Demo::wait_for_project` (test, screenshot) e `Demo::set_project_worker` (solo
quando nessun lavoro è fuori) servono ai test.

**Test.** `crates/ui/tests/busy.rs` (6): uno strato alla volta, tutto bloccato (scrittura, Tab,
clic, la scorciatoia, F10), il puntatore di attesa su tutta la finestra e la barra del testo subito
dopo, l'interfaccia restituita, lo strato sopra una finestra di dialogo, la finestra occupata per
le tecnologie assistive. `widgets_no_alloc.rs`: l'input mentre è occupata non alloca nulla.
`crates/app/tests/project_worker.rs` (12): la fotografia scritta e le modifiche successive ancora
segnate, i comandi ignorati mentre un lavoro è fuori, una chiusura che aspetta un salvataggio e
un'apertura (che chiude, chiede, o cade dopo un fallimento), una risposta che non è del lavoro, la
finestra di un lavoro interrotto, l'ordine e il risvegliatore del thread, la strada senza thread,
il thread di lavoro lasciato cadere che finisce i suoi lavori, e la dimostrazione occupata mentre
un progetto si apre con la chiusura che aspetta. `project.rs` e `files.rs` eseguono i lavori che
causano (`settle`, `wait_for_project`). Tre bug inseriti apposta sono stati presi: la revisione
attuale registrata al posto di quella della fotografia, la chiusura in attesa dimenticata, e una
risposta di lavoro interrotto del tipo sbagliato accettata.

**Misurato** (`crates/core-model/benches/parts.rs`, `snapshot`): una copia costa circa **0,51 M istruzioni** per la partitura normale e **2,24 M** per quella
pesante, molto meno di un fotogramma. Costa così poco perché il contenuto delle voci sta in blocchi
condivisi con copia su scrittura (`Arc`, ADR-0022 §7, pensati proprio per fotografie come questa):
la copia li condivide e duplica solo gli indici e le strutture piccole, e una modifica fatta dopo
copia solo il blocco che tocca. ADR-0054 l'aveva stimata da `to_parts`, una copia completa (36 M
per la partitura pesante); la sua precisione registra la misura.

#### Salvataggio automatico e copie di recupero

**Che cos'è** (ADR-0054 AR2–AR5, AR7; SCALETTA F2.14b1). Mentre l'utente lavora, Orchestra copia
il progetto aperto ogni 2 minuti (da 1 a 60 nelle impostazioni) in una **copia di recupero** in una
cartella tutta sua, mai sopra il file dell'utente. Se il programma si blocca, o viene ucciso, alla
partenza successiva la copia c'è ancora. Il passo F2.14b1 ha costruito il motore; la domanda
all'avvio (*Recupera / Scarta / Più tardi*) è arrivata con F2.14b2a (sezione successiva), la
finestra del fallimento e la sezione delle Preferenze con F2.14b2b (la sezione dopo; dalla finestra
non si modifica ancora nessun documento, F2.21).

**Dove stanno le copie** (`crates/io/src/platform/state_dir.rs`, AR2). Su Linux in
`$XDG_STATE_HOME/orchestra/recovery/` (o `~/.local/state/orchestra/recovery/`), su Windows in
`%LOCALAPPDATA%\Orchestra\Recovery\`, su macOS in `~/Library/Application Support/Orchestra/Recovery/`.
Le regole sono quelle della cartella delle impostazioni: solo variabili d'ambiente, il sistema
scelto per valore così che i test su Linux controllino tutti e tre, valori vuoti o relativi
ignorati, `None` quando non c'è niente di usabile (`orchestra_io::recovery::directory()`). La
cartella di *stato* di XDG è il posto che la specifica dà ai "dati di stato che devono restare tra
un riavvio e l'altro dell'applicazione"; su Windows i dati applicativi **locali**, non quelli
itineranti, perché una copia di recupero appartiene a questo computer.

**Una sessione per processo** (`crates/io/src/recovery/session.rs`, AR3, AR5). All'avvio
`Session::start` crea `recovery/<ora di avvio>-<id del processo>/` (per esempio
`20261129T101500Z-4242`, in UTC, leggibile da chi guarda la cartella) e ci crea `session.lock`,
bloccato con `File::try_lock` della libreria standard per tutta la vita del processo. Nella stessa
cartella il salvataggio automatico scrive `project.orchestra` (il file di progetto v1, il documento
intero) e poi `recovery.json`, la sua descrizione, entrambi con la scrittura sicura di ADR-0029 S13,
la descrizione **dopo** la copia così che una descrizione nomini sempre una copia completa
(`write_copy`); `remove_copy` li toglie nell'ordine opposto. Un'uscita normale chiama
`Session::close`, che toglie la cartella.

**Come si riconosce un crash.** Il lucchetto appartiene al file aperto, e il sistema operativo lo
toglie quando il processo finisce, in qualunque modo finisca. Quindi `scan`, all'avvio, prova il
lucchetto di ogni altra sessione: occupato vuol dire che quell'Orchestra sta girando (lasciata
stare); ottenuto vuol dire che è finita senza fare pulizia, si è bloccata. Una sessione bloccata
con una copia completa torna come `Found`, **ancora bloccata** così che un secondo Orchestra che
parte nello stesso momento non possa offrirla anche lui, la copia più recente per prima, quelle
con la descrizione illeggibile in fondo; una senza copia viene tolta. Poi `Found::adopt` sposta la
copia e la sua descrizione nella sessione di questo processo (*Recupera*: due rinomine nella stessa
cartella, O(1) qualunque sia la dimensione), `Found::discard` la toglie (*Scarta*), e lasciarla
cadere rilascia il lucchetto (*Più tardi*).

```rust
let session = Session::start(&root, SystemTime::now(), std::process::id())?;
let found = recovery::scan(&root, Some(session.directory()), SystemTime::now());
if let Some(newest) = found.into_iter().next() {
    newest.adopt(&session)?; // the copy is now ours, opened like any project file
}
```

Perché un lucchetto e non un file con l'id del processo: gli id dei processi si riusano, e chiedere
se un processo è vivo richiede `unsafe` o un crate; il lucchetto risponde a "il proprietario c'è
ancora?" con la sola libreria standard sui tre sistemi. Due dettagli chiudono i buchi di un
lucchetto preso in due passi (creare, poi bloccare; precisione AQ3): una scansione non toglie mai
una sessione senza copia il cui file di lucchetto ha meno di un minuto (può essere di un processo
che sta partendo proprio adesso), e una sessione che parte e trova occupato il proprio lucchetto
nuovo riprova, al massimo 20 volte da 5 ms. Su Windows ogni rimozione chiude prima il file del
lucchetto, perché una cartella con dentro un file aperto non si può togliere. Il nome della
cartella richiede una data dai secondi dal 1970, che la libreria standard non dà:
`civil_from_days` è l'algoritmo di pubblico dominio di Howard Hinnant, poche righe verificate su
date note, invece di un crate di calendario per un nome.

**La descrizione** (`crates/io/src/recovery/description.rs`, un quarto formato di file):

```json
{
  "orchestra_recovery": 1,
  "original": "/home/user/Scores/Song.orchestra",
  "name": "Song",
  "copied_at": 1764412345,
  "written_by": "Orchestra 0.0.0"
}
```

`original` e `name` sono `null` per un progetto mai salvato; `copied_at` è in secondi interi
dall'epoca Unix, in UTC, così non c'è nessun fuso orario da sbagliare (la domanda di F2.14b2 mostra
un'età, "5 minuti fa"). La lettura è **rigida**: nessuno scrive questi file a mano, quindi un campo
sconosciuto o mancante, un tipo sbagliato o una versione più nuova sono un errore
(`DescriptionError`), e la copia viene offerta come una che non si può leggere. Versione,
migrazioni con il meccanismo comune (una catena vuota per ora), file golden della versione 1
(`tests/golden/recovery-v1/`). Un percorso che non è Unicode valido (possibile su Unix) non si può
scrivere in JSON: non viene registrato, e un progetto così torna come *Senza titolo* con il
contenuto intatto (precisione AQ5).

**Quando si fa la copia** (`crates/app/src/project/autosave.rs`, AR4). `Autosave` è il timer,
logica semplice senza un orologio suo: l'istante glielo dà la finestra. Le sue regole:
- il timer **parte alla prima modifica** dopo l'ultima copia o l'ultimo salvataggio (la revisione
  del documento è diversa da quella della copia), e la copia è dovuta un intervallo dopo;
- quando è dovuta, `tick` risponde `Tick::Copy`: la dimostrazione fa una fotografia
  (`OpenProject::copy_job`, lo stesso `Document::clone` economico di un salvataggio manuale) e
  manda un `Job::Copy` al thread di lavoro dei progetti; **la modifica non si ferma mai**, non si
  mostra niente;
- mentre è aperto un **gesto** (un trascinamento a metà non è uno stato da tenere), mentre è in
  corso un salvataggio manuale o un'apertura, o mentre la copia precedente si sta ancora scrivendo,
  la copia è **rimandata** di un secondo (`AUTOSAVE_RETRY`), così un trascinamento lungo sveglia la
  finestra una volta al secondo, non a ogni fotogramma;
- un salvataggio manuale riuscito, o un altro progetto che prende il posto di questo, **mette via
  la copia**: il flusso lo dice con `ProjectFlow::take_put_away`, e la dimostrazione manda un
  `Job::RemoveCopy`;
- `Autosave::written` restituisce l'errore da mostrare solo per il **primo** fallimento dopo un
  successo (AR7): una finestra ogni due minuti sarebbe peggio del fallimento.

**Un solo thread di lavoro, in ordine** (precisione AQ1). Le copie e la loro rimozione vanno allo
stesso `ProjectWorker` dei salvataggi e delle aperture dell'utente. I lavori girano nell'ordine in
cui sono mandati, quindi una rimozione mandata dopo un salvataggio manuale non può mai essere
superata da una copia ancora in scrittura, che lascerebbe, e offrirebbe dopo un crash, la copia di
un progetto che è stato salvato. Le risposte (`JobAnswer::Copied`, `JobAnswer::CopyRemoved`,
riconosciute da `JobAnswer::is_recovery`) vanno al timer, mai al flusso, e non bloccano mai
l'interfaccia; una copia che va in panico risponde `CopyError::Stopped`. Se il progetto viene messo
via mentre una copia si sta scrivendo, quella copia è segnata come vecchia e la sua risposta non
conta come copia sul disco.

**Nella dimostrazione e nel programma.** `Demo::attach_recovery` consegna la sessione; `advance`
prende le risposte e poi dà il turno al timer; `next_wakeup` aggiunge l'istante del timer, e chiede
di svegliarsi subito per una modifica fatta dopo l'`advance` di questo giro (`Autosave::needs_tick`),
perché `next_wakeup` non può cambiare il timer. `attach_settings` prende l'intervallo da `autosave`
nelle impostazioni. `finish_recovery` aspetta i lavori del thread e restituisce la sessione;
`main.rs` avvia la sessione prima della finestra e, all'uscita, la chiude, così un'uscita normale
non lascia niente da recuperare. Senza una cartella di recupero, o se la sessione non parte, il
programma gira senza salvataggio automatico, lo dice sull'uscita degli errori e lo dice alla
dimostrazione, che mostra un avviso (F2.14b2b).

**Test.** `crates/io/tests/recovery_cases.rs` (8), su file veri: le descrizioni golden, una
sessione in corso lasciata stare e tolta alla chiusura, due nomi nello stesso secondo, sessioni
bloccate (fatte a mano: una cartella il cui lucchetto non è tenuto da nessuno) trovate dalla più
recente con quella rovinata in fondo e mai offerte due volte, *Più tardi*, *Scarta* e *Recupera*,
sessioni senza copia tolte tranne quelle giovani, quello che non è una sessione, la copia scritta,
sostituita e tolta e mai scritta in una sessione che non c'è più; test di unità per la cartella di
ogni sistema, il calendario, i danni e i troncamenti della descrizione.
`crates/app/tests/autosave.rs` (7): la copia dopo l'intervallo e identica al documento, un gesto
che la rimanda, un salvataggio manuale che la toglie, spento vuol dire mai, un fallimento detto una
volta sola, un'uscita normale che toglie la sessione, niente senza sessione; il timer ha i suoi test
di unità. **Un crash vero**: `crates/app/tests/recovery_crash.rs` avvia di nuovo il binario dei test
come figlio che crea una sessione e una copia, verifica che la sua sessione sia lasciata stare
mentre gira, lo **uccide** (`SIGKILL`, `TerminateProcess`) e trova la sua copia offerta: la prova,
sui tre sistemi della CI, che il sistema operativo toglie il lucchetto. Sei bug inseriti apposta
sono stati presi: il lucchetto ignorato dalla scansione, il gesto ignorato, una copia vecchia
contata, la copia non tolta dopo un salvataggio, ogni fallimento detto, e una sessione che lascia
andare il suo lucchetto.

**Misurato** (`crates/app/benches/autosave.rs`, `autosave_turn`): la parte di un salvataggio
automatico che tocca al thread dell'interfaccia, il turno del timer più la fotografia e la
descrizione, costa **0,51 M istruzioni** per la partitura normale e **2,24 M** per quella pesante:
quanto la sola fotografia, molto sotto il budget di un fotogramma (16 ms, circa 24 M).

#### La domanda all'avvio dopo un crash

**Che cos'è** (ADR-0054 AR6, precisione AQ7; SCALETTA F2.14b2a). Quando Orchestra parte e trova la
copia di una sessione finita in crash, chiede, prima di ogni altra cosa: *Recuperare le modifiche
non salvate?* Il messaggio nomina il progetto ("Vuoi recuperare le modifiche non salvate a
«Sonata»?"), e il dettaglio dice quanto tempo fa è stata fatta la copia ("Salvate automaticamente 5
minuti fa.") e, se il file dell'utente è stato salvato dopo la copia, che lo è stato. Tre risposte:
**Recupera** (quella predefinita, Invio), **Scarta** (distruttiva, mai predefinita), **Più tardi**
(Esc: la copia resta per il prossimo avvio).

**Chi trova la copia.** `main.rs` (`start_recovery`) avvia la sessione di questo processo, poi
chiama `recovery::scan` sulla cartella di recupero, saltando la propria sessione. Viene offerta
solo la copia **più recente**, con `Demo::offer_recovery`: una finestra tiene un progetto. Le altre
vengono lasciate andare, il che rilascia i loro lucchetti, così aspettano il prossimo avvio.

```rust
let mut found = orchestra_io::recovery::scan(&root, Some(session.directory()), now).into_iter();
if let Some(first) = found.next() {
    demo.offer_recovery(first);
}
drop(found);
demo.attach_recovery(session);
```

**Quando si apre la domanda.** Non in `offer_recovery`: lì la finestra non c'è ancora. L'offerta
aspetta nella dimostrazione (`OfferStep::Waiting`) e `next_wakeup` chiede di svegliare subito la
finestra; il primo `advance` chiama `show_offer`, che apre la domanda se la descrizione della copia
si è potuta leggere, altrimenti l'errore di una copia illeggibile. Così la domanda arriva "dopo che
si è aperta la finestra principale e prima di ogni altra cosa", come dice AR6.

**I testi** (`crates/app/src/recovery.rs`). Logica semplice e descrizioni di finestre, niente widget
e niente file: i fatti entrano come valori, così i test controllano ogni caso senza disco e senza
orologio.
- `CopyAge::between(copied_at, now)` trasforma due istanti in secondi nell'età: meno di un minuto,
  minuti interi, ore intere, giorni interi, sempre **arrotondati per difetto** (così "5 minuti fa"
  non esagera mai il lavoro contenuto nella copia). Un orologio portato indietro dopo il crash (una
  copia "dal futuro") conta come meno di un minuto.
- `RecoveryOffer::new` raccoglie il nome, il file originale, l'età e se l'originale è cambiato dopo
  la copia. Il confronto è in secondi interi (l'unità della descrizione), e un file salvato nello
  **stesso** secondo della copia conta come non cambiato: la copia è stata fatta dopo quel
  salvataggio. L'unica lettura dal file system (`modified_seconds`, uno `stat` dell'originale) la
  fa la dimostrazione, una volta.
- Perché AQ7 ha sostituito la data con l'età: la libreria standard non ha i fusi orari, e scrivere
  una data locale richiederebbe un crate.

Queste finestre non sono formattate una volta per lingua come le altre. L'età **sceglie** una forma
plurale in base al suo numero ("1 minuto", "5 minuti"; altre regole in altre lingue), e i segnaposto
di `Template` non possono scegliere. Così `question_dialog`, `unreadable_dialog` e
`discard_error_dialog` ricevono un `Localizer` e formattano con i valori veri. La dimostrazione ne
crea uno per la sua lingua quando le mostra: pochi cataloghi letti, al massimo qualche volta per
esecuzione.

```rust
let mut args = FluentArgs::new();
args.set("count", FluentValue::from(count));
text(localizer, "recovery-age-minutes", Some(&args))
// en-US: "Saved automatically 5 minutes ago."  it: "Salvate automaticamente 5 minuti fa."
```

**Recupera, passo per passo.** La risposta va al flusso del progetto: `ProjectFlow::recover(copy,
original)` entra nel nuovo passo `Step::Recovering` e consegna un normale `Job::Read` della copia
(l'interfaccia è bloccata con il puntatore di attesa, come per un'apertura). Quando arriva il
documento, diventa il progetto tramite `OpenProject::recovered`:
- appartiene al file **originale** dell'utente, così *Salva* scrive lì, senza selettore; un
  progetto mai salvato torna come *Senza titolo*;
- è **modificato** finché non si salva. Lo stato salvato è un `Option<u64>`, e un progetto
  recuperato ha `None`, che nessuno stato eguaglia: il titolo mostra il pallino anche subito
  dopo il recupero, perché il file su disco non ha le modifiche. Il file dell'utente si scrive solo
  con un *Salva* esplicito.

Poi il flusso alza `take_recovered`, e solo **adesso**, con la copia letta, la dimostrazione la
sposta sotto la propria sessione (`Found::adopt`, due rinomine). Così un secondo crash prima di
salvare non fa perdere nulla. L'ordine conta (scelta B del proprietario): spostare prima la copia
metterebbe una copia che poi si rivela illeggibile dentro questa sessione, la cui cartella viene
tolta da un'uscita normale, e così andrebbe persa senza la risposta dell'utente. Recuperare non è
"mettere via": nessuna copia viene tolta, e il salvataggio automatico poi copia il progetto
recuperato in questa sessione come al solito. Se lo spostamento fallisce (raro: la cartella di
recupero è diventata di sola lettura nel frattempo), il progetto resta recuperato e la copia resta
dov'era, riproposta al prossimo avvio; il fallimento viene scritto sull'errore standard all'uscita
(`Demo::take_recovery_problems`, ancora nessun registro: scelta C del proprietario).

**Quando la copia non si legge.** Una descrizione danneggiata, un formato più recente, o un file
del progetto che non si apre (`ProjectEffect::RecoveryFailed`) portano alla stessa finestra
d'errore: *Non è possibile recuperare le modifiche non salvate*, con il motivo (danneggiata,
versione più recente, mancante, permesso negato, illeggibile, oppure "un errore di Orchestra" se la
lettura si è fermata), la riga "Scarta la copia, oppure scegli Più tardi…" e la cartella della
sessione come dettaglio. Due pulsanti, *Scarta* e *Più tardi*, e nessun predefinito: il fuoco parte
da *Più tardi*, così Invio ed Esc conservano entrambi la copia.

**Quando Scarta fallisce** (scelta D del proprietario). `Found::discard` può fallire (permessi):
una finestra d'errore dice perché e che la domanda tornerà al prossimo avvio. Senza, la copia
ricomparirebbe senza spiegazioni.

**Test.** `crates/app/tests/recovery.rs` (11), su file veri in una cartella di recupero di prova:
una sessione in crash viene costruita a mano (una sessione avviata, una copia scritta, la sessione
lasciata andare senza `close`), trovata da `scan` come fa il programma, offerta e risposta. Niente
domanda senza una sessione così; i testi della domanda (nome, età, nessuna riga sull'originale se
non esiste); *Recupera* (il progetto modificato, per il file originale, con le battute della copia;
la copia spostata qui, la sessione in crash sparita, il file dell'utente intatto); il salvataggio
del progetto recuperato sopra l'originale e la copia che se ne va; un progetto mai salvato che
torna come *Senza titolo*; *Scarta*; *Più tardi* (la copia ritrovata dalla scansione successiva);
solo la copia più recente offerta; una descrizione danneggiata; una copia illeggibile **non**
spostata in questa sessione; le finestre formattate nelle sei lingue con i numeri 1, 2, 5, 11, 21.
Test di unità in `recovery.rs`: i confini dell'età e l'orologio portato indietro; "cambiato" solo
se strettamente dopo. Tre bug inseriti apposta sono stati presi: un progetto recuperato non
segnato come modificato, *Più tardi* che toglie la copia, e la copia non spostata dopo il recupero.

**La prova a mano: `cargo run -p orchestra-app --example crash`** (`crates/app/examples/crash.rs`).
Esegue il codice stesso del programma senza finestra: la dimostrazione con una sessione nella
cartella di recupero **vera**, il progetto dato sulla riga di comando aperto con il vero percorso
di *Apri* (oppure uno nuovo), tre battute inserite, il timer portato alla scadenza con un istante
inventato, la copia scritta dal lavoro vero, e poi `std::process::abort()`: nessun distruttore
gira, il sistema toglie il lucchetto, esattamente ciò che lascia un crash. Il successivo
`cargo run -p orchestra-app` fa la domanda. Un esempio e non un'opzione del programma, così il
programma non porta mai con sé un interruttore "fai crash adesso".

**Screenshot.** La scena `recovery-question` crea una sessione in crash in una cartella di prova
della cartella temporanea del sistema (una copia di "Sonata" fatta cinque minuti prima), la offre
ed esegue un turno; poi la cartella viene tolta.

**I cataloghi tenuti per le finestre (quarta revisione del codice, D1).** Le finestre di questa
sezione e gli avvisi del salvataggio automatico si formattano quando si mostrano, quindi a quel
punto `Demo` ha bisogno dei cataloghi della lingua dell'interfaccia. Li ricostruiva
(`Localizer::new`) per ognuna di queste finestre: circa 0,23 ms in italiano in una build di
rilascio, misurati il 2026-12-01, su un percorso che gira al massimo poche volte per sessione. Ora
vengono costruiti una volta sola, tenuti in `Demo::localizer` come `Rc<Localizer>` (così chi li
usa può tenerli mentre cambia la dimostrazione), e sostituiti da quelli che il cambio di lingua
costruisce comunque (`set_language`).

#### Le finestre del salvataggio automatico e la sezione Salvataggio

**Che cos'è** (ADR-0054 AR2, AR4, AR7, precisione AQ7; SCALETTA F2.14b2b). L'ultima parte del
salvataggio automatico che l'utente vede: l'**errore del primo fallimento**, l'**avviso** all'avvio
quando il salvataggio automatico non è disponibile, e la sezione **Salvataggio** delle Preferenze.
Il motore (F2.14b1) sapeva già segnalare un fallimento una volta sola (`Autosave::written`
risponde il primo fallimento e poi niente finché una copia riesce); ora la dimostrazione lo mostra.

**Le finestre** (`crates/app/src/autosave_dialogs.rs`). Due descrizioni di finestre costruite da
valori semplici, così i test non hanno bisogno né di un disco né di una finestra:

```rust
pub enum Unavailable {
    NoDirectory,
    Unusable { directory: PathBuf, failure: IoFailure },
}

pub fn autosave_unavailable_dialog<M>(localizer: &Localizer, reason: &Unavailable, ok: M)
    -> Result<DialogSpec<M>, I18nError>;
pub fn autosave_error_dialog<M>(localizer: &Localizer, error: &CopyError, directory: &Path, ok: M)
    -> Result<DialogSpec<M>, I18nError>;
```

Il motivo detto è uno su cui l'utente può agire: un permesso negato o un disco in sola lettura dà
*Orchestra non ha il permesso di scrivere nella cartella delle copie di recupero* (la frase del
salvataggio parla di "questo file o la sua cartella", e l'utente questa cartella non l'ha mai
scelta); un disco pieno riusa `project-save-error-full` del salvataggio; tutto il resto ha una frase
sua ("non è riuscito a usare la cartella", "non è stato possibile scrivere la copia di recupero");
una copia che non si è potuta codificare o un lavoro fermato da un errore del programma riusa
`project-save-error-internal`. L'errore aggiunge *Il tuo lavoro non è perso: puoi ancora salvarlo
con Salva. Questo messaggio non comparirà più finché il salvataggio automatico non tornerà a
funzionare.* e la cartella della sessione; l'avviso aggiunge che cosa significa (dopo un crash le
modifiche non salvate non si possono recuperare) e la cartella quando c'è. Entrambe hanno un solo
*OK*.

**Quando si aprono** (scelta B del proprietario). Le finestre sono strati di una pila, e chiuderne
una chiude quelle sopra: un errore aperto sopra *Salvare le modifiche?* sparirebbe con la risposta,
senza essere letto, e uno aperto durante un trascinamento lo interromperebbe. Così la dimostrazione
tiene l'avviso in attesa (`autosave_failure`, `unavailable_notice`) e `show_notices`, alla fine di
ogni `advance`, lo apre solo quando niente trattiene l'utente:

```rust
fn calm(&self) -> bool {
    self.ui.dialogs().next().is_none()
        && !self.ui.choosing_file()
        && !self.ui.is_busy()
        && self.ui.menus().next().is_none()
        && !self.ui.pointer_captured()
        && self.project_state().is_none_or(|state| !state.in_gesture)
}
```

Le Preferenze contano come una finestra: l'errore aspetta che si chiudano. `next_wakeup` chiede di
svegliarsi subito quando un avviso aspetta e niente trattiene l'utente; finché qualcosa lo
trattiene, è l'input che lo fa finire (un clic, un tasto, un rilascio) a far partire il giro che lo
mostra. `Ui::pointer_captured` è nuovo in `orchestra-ui` per questo: un puntatore catturato è una
pressione non ancora rilasciata.

**Non disponibile** (scelta C del proprietario). `start_recovery` di `main.rs` chiama
`Demo::autosave_unavailable` quando il sistema non indica nessuna cartella
(`Unavailable::NoDirectory`) o quando `Session::start` fallisce (`Unavailable::Unusable`, con la
cartella e il fallimento); l'avviso si apre nel primo giro, una volta per avvio. Le sessioni bloccate
allora non si guardano: senza una sessione sua il programma non potrebbe prendere in carico una
copia recuperata, e aspettano sul disco un avvio che possa farlo.

**La sezione Salvataggio** (`crates/app/src/preferences/saving.rs`). Dopo *Lingua* nell'elenco
(`SECTIONS` ora ne ha cinque), in un'area che scorre in verticale: un'introduzione attenuata,
l'interruttore *Salva automaticamente*, la frase *Salva una copia ogni 2 minuti* sopra un cursore da
1 a 60 (passo 1, Pagina su e Pagina giù di 10, il predefinito 2 per il suo doppio clic), e la
cartella delle copie nel carattere del codice, che `Demo::attach_recovery` prende dalla sessione (la
sua cartella madre). Il cursore è disattivato finché l'interruttore è spento. Con il salvataggio
automatico non disponibile, il titolo e il motivo prendono il posto della cartella e i due controlli
sono disattivati. Niente *Ripristina predefiniti*: due controlli, il predefinito nelle guide (scelta
D del proprietario).

La frase sceglie una forma plurale sul suo numero, il che richiede il localizzatore; i cambiamenti
del cursore non ne hanno uno a portata di mano, così `SavingTexts` formatta le sessanta frasi una
volta per lingua e `every(m)` ne prende una in O(1). I messaggi `PreferencesMessage::Autosave(bool)`
e `AutosaveMinutes(u8)` passano da `apply` in `settings.autosave` e tornano come `Effect::Autosave`,
che la dimostrazione dà al timer (`Autosave::set` con l'istante dell'interfaccia: un intervallo
nuovo fa ripartire da adesso un timer in corso, AQ4) e alla sezione (`refresh_saving`: la frase, lo
stato del cursore). `Toggle::is_enabled` e `Slider::is_enabled` sono nuovi, per i test.

**Test.** `crates/app/tests/autosave_interface.rs` (6), su file veri in cartelle temporanee:
l'errore detto una volta, con i suoi testi e la cartella, e detto di nuovo dopo una copia riuscita;
l'errore che aspetta la chiusura di *Informazioni*, un puntatore catturato (una pressione su
*Ripristina predefiniti*) e un gesto del progetto cominciato mentre la copia era in viaggio;
l'avviso per nessuna cartella e per una cartella dove c'è un file, una volta per avvio, e la sezione
Salvataggio con il motivo e i due controlli disattivati; la sezione che scrive le impostazioni
(l'interruttore, Destra, Pagina su, Inizio) e il timer che prende il nuovo intervallo, la frase che
segue al singolare e al plurale; i testi nelle sei lingue. Test unitari: i motivi di ogni tipo di
fallimento, i testi delle finestre, i plurali delle frasi, i minuti interi del cursore (NaN
compreso), le impostazioni scritte da `apply`. Gli altri test seguono il nuovo ordine delle sezioni
(Riproduzione ora è a tre frecce in giù, e si controllano anche gli anelli di fuoco della sezione
Salvataggio). Sei bug inseriti apposta sono stati trovati: un avviso aperto sopra una finestra,
durante un puntatore catturato, durante un gesto; il timer non avvisato del nuovo intervallo; il
cursore mai disattivato; l'avviso mostrato a ogni giro.

**Screenshot.** `preferences-saving` (la sezione, con la cartella indicata come quella predefinita
di Linux per un utente "you", `Demo::show_recovery_folder`, così l'immagine non mostra mai i
percorsi della macchina), `autosave-error` (un fallimento vero, una copia scritta in una cartella
che non c'è più, con la finestra aperta su una cartella di sessione sotto lo stesso percorso
inventato) e `autosave-unavailable` (nessuna cartella).

#### La finestra e il ciclo degli eventi

Il passo F2.04a (ADR-0040) mette il disegno di ADR-0039 in una finestra vera. Il modulo `window` di
`orchestra-ui` è l'unico posto che conosce `winit` (finestre, ciclo degli eventi, input) e
`softbuffer` (portare i pixel calcolati dalla CPU sullo schermo); tutto il resto vede i nostri
tipi, quindi un aggiornamento di `winit` tocca solo questo modulo.

**Come lo usa un programma.** Ciò che una finestra mostra implementa `WindowApp`: `layout` registra
tutta l'interfaccia nella lista quando la finestra ha una dimensione (e dopo ogni ridimensionamento
o cambio di scala), e `input` registra di nuovo i segmenti che un evento cambia. `run` apre la
finestra e fa girare il ciclo finché la finestra non viene chiusa:

```rust
let options = WindowOptions {
    title,
    pair: *BuiltInTheme::Studio.pair(),
    mode: ThemeMode::System,
    width: 960.0,
    height: 600.0,
    faces,
};
let demo = Demo::new(&options.faces, &theme, &options.title, &texts);
orchestra_ui::run(demo, options)?;
```

**Fotogrammi su richiesta.** Il ciclo dorme finché non arriva un evento. Si disegna un fotogramma
solo quando la lista ha aree danneggiate, o sono cambiate la dimensione o la scala della finestra,
quindi un Orchestra fermo non usa la CPU. Disegnare vuol dire ridisegnare solo le aree danneggiate
nel fotogramma completo dell'interfaccia (un'`Image` in pixel del dispositivo), poi copiarlo nel
buffer di `softbuffer` come `0RGB`. Se quel buffer contiene esattamente il fotogramma precedente (la
sua *età* è 1), si copiano solo i rettangoli danneggiati e li si presenta con `present_with_damage`;
altrimenti (età 0 dopo un ridimensionamento, o buffer più vecchi quando il sistema ne alterna due o
tre) si copia il fotogramma intero. Anche un fotogramma chiesto dal *sistema* senza alcuna area
danneggiata è una copia intera: su X11 una finestra riaperta dopo essere stata minimizzata ha perso
i suoi pixel sullo schermo anche se il buffer dice ancora età 1, e presentare zero rettangoli la
lasciava nera finché il puntatore non la ridipingeva pezzo per pezzo (trovato dal proprietario). E
quando la finestra torna visibile (`Occluded(false)`) il fotogramma successivo è sempre una copia
intera: su KDE Plasma con X11, riaprire una finestra minimizzata manda quell'evento insieme a un
movimento del puntatore, quindi il fotogramma aveva una piccola area danneggiata *e* pixel persi, e
copiare solo l'area danneggiata lasciava comunque nero il resto (trovato con una versione
diagnostica che stampava gli eventi della finestra). Tenere il nostro fotogramma è ciò che rende corretto il disegno
parziale qualunque cosa il sistema faccia con i suoi buffer. Le aree danneggiate in pixel del
dispositivo vengono da un'unica funzione (`draw/device.rs`) condivisa dal renderer e dalla
finestra, così ciò che si ridisegna è esattamente ciò che si presenta.

**Input.** Gli eventi di `winit` diventano i nostri, in pixel logici: il puntatore (mosso, pulsanti,
uscito dalla finestra), la rotellina (righe, o pixel da un touchpad), i tasti come li chiama la
disposizione della tastiera (un carattere, o un tasto con un nome come Invio o una freccia, con le
ripetizioni), il focus, e i modificatori. I modificatori hanno un **primario** astratto (Ctrl su
Linux e Windows, Cmd su macOS) e un **secondario** (l'altro), più Shift e Alt; le scorciatoie si
scriveranno con `primary`, così una sola tabella vale ovunque. L'inserimento di testo e i metodi di
input arrivano con il campo di testo in F2.10.

**Seguire il tema di sistema** (F2.04b). La finestra riceve il tema come **coppia e modo**
(`WindowOptions::pair`, `WindowOptions::mode`), non come metà già scelta, così può cambiare metà da
sola. La prima volta che il ciclo riparte, prima che la finestra esista, comincia a osservare la
preferenza del sistema (la sezione precedente) e ne prende la prima risposta, così il primo
fotogramma è già giusto. Ogni cambio poi raggiunge la finestra per **una sola strada su ogni
piattaforma**: il thread del portale su Linux, oppure `ThemeChanged` passato al `Reporter` su
Windows e macOS, chiama la callback, che manda il nostro evento `ShellEvent::SystemAppearance`
attraverso l'`EventLoopProxy` di `winit` (ADR-0040 W3); `user_event` lo passa a
`ThemeState::set_system`. Quella funzione risponde se la metà con cui disegnare è cambiata: in quel
caso si danneggia tutto e si disegna un fotogramma; il layout non dipende dai colori, quindi non si
registra di nuovo nulla. Con il modo *Chiaro* o *Scuro*, o con la stessa metà di prima, non si
ridisegna nulla. Su Windows e macOS, subito dopo aver creato la finestra, si passa ancora una volta
il suo tema, per chiudere il buco fra la lettura di `system_theme()` e la nascita della finestra
(una ripetizione viene scartata). Lì `ThemeChanged` arriva già sul thread del ciclo, e fa la
deviazione attraverso il proxy apposta: una sola regola per le ripetizioni e un solo posto che
applica un cambio, al costo di un risveglio in più a ogni cambio di tema.

**Creare la finestra.** La finestra viene creata invisibile, preparata (oggi la superficie e la
prima dimensione; l'adapter di AccessKit con i primi widget, che va in panic se arriva dopo che la
finestra è stata mostrata), e solo allora mostrata. `window/order.rs` lo fa in una funzione
generica sul tipo di finestra, così un test verifica l'ordine con una finestra finta.

**La finestra di prova.** `cargo run -p orchestra-app` apre `crates/app/src/demo.rs` (nella libreria
del crate da F2.05, così gli screenshot disegnano proprio la stessa vista): un pannello
in rilievo con la sua ombra e tre controlli, un rigo di cinque linee da 1 px con delle teste di
nota (che devono restare nitide a ogni scala), quattro quadrati che si accendono con il
modificatore primario e il secondario, Shift e Alt, e un disco che segue il puntatore (colore
d'accento mentre un pulsante è premuto). Muovere il puntatore registra di nuovo solo il segmento
del disco, quindi si ridisegnano solo il suo posto vecchio e quello nuovo. Il titolo è `app-name`
tradotto; il tema è Studio nel modo *Sistema*, e passando il desktop da chiaro a scuro (o
viceversa) con la finestra aperta la si vede ridisegnata nell'altra metà (verificato a mano dal
proprietario su Linux, Wayland e X11). Senza display il programma si ferma con un messaggio chiaro ("Could not find wayland
compositor") invece di andare in panic.

**Dipendenze.** `winit` 0.30.13 e `softbuffer` 0.4.8, con le feature di ADR-0036 (X11 e Wayland
caricati a runtime; da F2.11b2 niente decorazioni di Wayland di `winit`, ADR-0049 TB3). Portano
copie più vecchie di alcuni crate (`rustix`, `windows-sys`, `objc2`, `bitflags`, `thiserror`),
elencate in `deny.toml` con la loro uscita, `winit` 0.31 (il `getrandom` più vecchio non c'era più
dopo gli aggiornamenti delle dipendenze della quarta revisione del codice, e la sua voce è stata
tolta dalla quinta); il `tiny-skia` 0.11 delle decorazioni di `winit` se n'è andato con la nostra
barra del titolo. Il binario di rilascio
della finestra di prova pesa 7,0 MB.

**Test.** `window/tests.rs` (13 test) gira sulle tre piattaforme senza display: il modificatore
primario su macOS e altrove, tasti, pulsanti e rotellina, la conversione in `0RGB`, la copia di
un'area che tocca solo quell'area, la scelta fra copia parziale e intera secondo l'età del buffer,
i rettangoli presentati in pixel del dispositivo, l'ordine di creazione della finestra (anche
quando la creazione fallisce), i temi di `winit` tradotti nei nostri, e `ThemeState` (il modo
*Sistema* segue ogni risposta e chiede un ridisegno solo quando la metà cambia; *Chiaro* e *Scuro*
ignorano il sistema). La finestra vera la verifica a mano il proprietario su Linux; su Windows e
macOS il codice del tema è compilato e provato dalla CI ma nessuno lo guarda (ADR-0040 W9).

#### La finestra principale (`window`, F2.21a1)

Fino a F2.21a1 il programma apriva una *finestra dimostrativa* (`demo.rs`, circa 2.300 righe):
un'anteprima delle opzioni di Riproduzione, un campo *Nome della traccia* e un rigo disegnato a
mano, costruiti in F2.09c per provare i widget. Il passo F2.21a1 (scelte V1 e V2 di F2.21a) toglie
quel contenuto e divide il file in un modulo, `crates/app/src/window/`, il cui tipo è `MainWindow`.
La finestra adesso è la barra dei menu (o la nostra barra del titolo su GNOME, ADR-0049) e, sotto,
l'**area della partitura**, dove arriva la vista di notazione in F2.21a2.

`MainWindow` è solo il **collegamento** fra le parti del programma: possiede l'interfaccia (`Ui`),
il progetto aperto con il suo thread di lavoro, la sessione di recupero e le Preferenze mentre sono
aperte, e trasforma i messaggi dei widget in chiamate su di loro. Non contiene logica di dominio.
Ogni responsabilità ha il suo sottomodulo:

| Modulo | Che cosa |
|---|---|
| `window/mod.rs` | `MainWindow`, i suoi costruttori, la lingua, l'apertura delle Preferenze, il ciclo dei messaggi |
| `window/texts.rs` | `WindowMessage` e `WindowTexts`: i messaggi e i testi della finestra in una lingua |
| `window/frame.rs` | la barra dei menu o la nostra barra del titolo, le azioni, l'area della partitura |
| `window/flow.rs` | il progetto aperto: i suoi passi, le risposte del thread, il salvataggio automatico, il recupero |
| `window/prefs.rs` | le Preferenze: le loro modifiche, il tema, le scorciatoie, i selettori di file |
| `window/app.rs` | `impl WindowApp for MainWindow`: ciò che chiama il ciclo degli eventi |

```rust
pub struct MainWindow {
    ui: Ui<WindowMessage>,
    // … the project flow, the worker, the recovery session, the settings …
    score_area: WidgetId, // F2.21a1: where the notation view goes (F2.21a2)
}
```

L'area della partitura è un widget a sé, `ScoreArea` (`crates/app/src/notation.rs`, da F2.21a2
`notation/mod.rs`, dove contiene la vista della notazione: vedi la sezione seguente): prende tutto
lo spazio che la barra lascia (`Length::Fill` in entrambe le direzioni), non chiede dimensioni e
dipinge `surface-sunken`, lo sfondo su cui staranno le pagine (V5). Non ha ancora un nodo di
accessibilità: lo porta la vista di notazione ("Partitura, N pagine", V7).

```rust
impl<M: 'static> Widget<M> for ScoreArea {
    fn measure(&mut self, _cx: &mut LayoutCx<'_, M>, constraints: Constraints) -> Size {
        constraints.constrain(Size::new(0.0, 0.0))
    }
    fn record(&self, cx: &RecordCx, recorder: &mut Recorder<'_>) {
        recorder.fill_rect(cx.rect, ColorToken::SurfaceSunken);
    }
}
```

**Che cosa se n'è andato con la dimostrazione.** I messaggi `Metronome`, `CountIn`, `Volume`,
`TrackName`, `RestoreDefaults` e `Ok`, il widget `StaffPreview`, il divisore fra opzioni e rigo, e
sei chiavi dei cataloghi (`playback-title`, `playback-metronome`, `playback-count-in`,
`playback-metronome-volume`, `playback-track-name`, `playback-track-name-placeholder`) nelle sei
lingue. Le stesse opzioni di Riproduzione stanno nelle Preferenze da F2.12a4b2, quindi l'utente non
perde nulla.

**Il menu contestuale passa alle Preferenze.** Il *Nome della traccia* della dimostrazione era
l'unico campo di testo con il menu contestuale di modifica (Annulla, Ripeti, Taglia, Copia,
Incolla, Seleziona tutto; ADR-0048 AM13). Adesso ce l'ha ogni campo di testo delle Preferenze: la
ricerca delle scorciatoie, il nome e i valori dei colori nell'editor dei temi. Il menu viaggia con i
testi da cui si costruiscono le sezioni (`KeyboardTexts::field_menu`, `ThemeTexts::field_menu`); la
finestra lo imposta dalle sue azioni quando nasce e di nuovo dopo un cambio di lingua, e le sezioni
costruiscono i campi con `preferences::with_menu`, così nessuno può dimenticarlo.

```rust
pub fn set_field_menu(&mut self, menu: Option<MenuModel>) {
    self.keyboard.field_menu.clone_from(&menu);
    self.theme_editor.field_menu = menu;
}
```

Farlo ha mostrato un difetto di `orchestra-ui`: la radice del livello di un dialogo consumava
**ogni** pulsante del puntatore, così un clic secondario su un campo dentro un dialogo non apriva
mai il suo menu (il tasto Menu sì). Adesso la radice lascia il pulsante secondario non gestito;
l'interfaccia apre allora il menu del widget sotto il puntatore o del suo antenato più vicino che
ne ha uno, e nulla esce dal livello modale (vedi "Le finestre di dialogo").

**I test.** `tests/window.rs` (era `tests/demo.rs`): la finestra ha il suo nome e non contiene
nulla della dimostrazione; l'area della partitura riempie la finestra sotto la barra (tutta la
finestra su macOS, i cui menu sono del sistema); la nostra barra del titolo e il suo Chiudi.
`tests/keyboard.rs`: il campo di ricerca apre il suo menu contestuale con il tasto Menu.
`tests/language.rs`: l'area della partitura e le modifiche dell'utente sopravvivono a un cambio di
lingua, e i campi tengono il loro menu nella nuova lingua. `tests/screenshots.rs`: la scena
`main-window` mostra `surface-sunken` al centro dell'area. In `orchestra-ui`, `tests/menus.rs`: un
campo in un dialogo apre il suo menu con il pulsante secondario, e un clic secondario fuori dal
pannello non apre nulla.

#### La vista della notazione (`notation`, F2.21a2)

Il passo F2.21a2 riempie l'area della partitura con la musica del progetto aperto, su pagine
(ADR-0061). La vista è un piccolo albero di widget persistenti dentro l'area della partitura (NV1):

```text
ScoreArea                       the area under the menu bar (F2.21a1): `surface-sunken`
└─ ScrollArea (both, focusable) scrolling (NV5)
   └─ PageColumn                the pages, stacked and centred; the Document node (NV6)
      ├─ PageWidget             one sheet of paper (NV2)
      │  ├─ SystemWidget        one placed system: one display-list segment (ADR-0056 EG7)
      │  └─ …
      └─ …
```

Il modulo è diventato una cartella, `crates/app/src/notation/`:

| File | Cosa |
|---|---|
| `notation/mod.rs` | `ScoreArea` (ora un contenitore per la vista), `NotationView` (ciò che la finestra chiama), `ZoomRequest` |
| `notation/score.rs` | lo stato condiviso (`Score`, `ScoreState`), i passi dello zoom, `ColumnLayout` (dove stanno le pagine) |
| `notation/widgets.rs` | `PageColumn`, `PageWidget`, `SystemWidget` |

**Una sola copia della musica.** I sistemi disposti vivono solo nella `PageView` di
`orchestra-notation-layout` (ADR-0056 EG9). I widget condividono un unico `Rc<Score>` e tengono solo
l'indice della pagina o del sistema che mostrano; prendono in prestito lo stato quando si misurano,
si dispongono o si registrano. L'interfaccia ha un solo thread, quindi basta un `RefCell`, e ogni
prestito finisce prima che la funzione che l'ha preso ritorni.

```rust
pub(super) struct Score {
    faces: Faces,                 // Bravura and the score's text face, for record_items
    state: RefCell<ScoreState>,   // engraver, words, page view, zoom, accessibility texts
}
```

**Un sistema si disegna da sé.** `SystemWidget::record` legge il suo sistema dalla vista a pagine e
passa gli elementi di ogni battuta, rigo per rigo, a `ui::record_items` nel colore `ink`, al numero
attuale di pixel logici per spazio. Il suo rettangolo copre tutta la larghezza della pagina (una
graffa o una parentesi stanno a sinistra dei righi) e esattamente l'inchiostro del sistema, così la
linea superiore del rigo si ricava dalla cima dell'inchiostro:

```rust
let left = cx.rect.x0 + geometry.margins.left * state.pixels_per_mm();
let line = cx.rect.y0 - system.ink.0 * space;
let Some(row) = system.row.as_ref() else { return }; // waiting (F2.21b): nothing to draw
for bar in row {
    for (items, staff_top) in bar.staves.iter().zip(&row.staff_tops) {
        let origin = Point::new(left + bar.x * space, line + staff_top * space);
        record_items(recorder, self.score.faces(), items, origin, space, ColorToken::Ink);
    }
}
```

Una pagina è un rettangolo `paper` con un bordo `border` di un pixel; dispone i suoi sistemi al
margine superiore più `Page::tops` (NV2). Una partitura vuota (un progetto nuovo non ha strumenti)
mostra una pagina bianca.

**Lo zoom (NV3, NV4).** Al 100 % un millimetro vale `96 / 25.4` pixel logici: la convenzione CSS per
la "dimensione reale", con sopra il fattore di scala del sistema come per tutta l'interfaccia. Lo
zoom va a scatti fissi dal 25 al 400 % (`ZOOM_STEPS`) e non incide mai di nuovo: cambiano solo i
pixel per spazio. Tre azioni nuove nel menu Vista: *Zoom avanti* (Primario+= e Primario++,
ripetibile), *Zoom indietro* (Primario+-, ripetibile) e *Dimensioni effettive* (Primario+0);
Primario+rotella sopra la partitura ingrandisce di un passo per scatto (i pixel di un touchpad si
raccolgono in scatti da 50 pixel).

**Il punto fermo.** Uno zoom deve lasciare dov'è la carta sotto il puntatore (o sotto il centro
della vista, per il menu). `NotationView::zoom_to` trasforma il punto in una pagina e in un punto
della sua carta in millimetri con la disposizione dello zoom vecchio, poi di nuovo nelle coordinate
della colonna con quella del nuovo, e sceglie lo scorrimento che lo riporta sotto il punto fermo.
Entrambe le direzioni usano lo stesso `ColumnLayout`, quello con cui la colonna si dispone, così il
punto tiene al pixel; vicino a un bordo l'area di scorrimento limita lo scorrimento e il punto può
spostarsi.

```rust
let (page, paper) = before.paper_of(Point::new(offset.x + local.x, offset.y + local.y),
                                    width_before, old_scale);
let target = after.point_of(page, paper, width_after, new_scale);
area.set_offset(Point::new((target.x - local.x).max(0.0), (target.y - local.y).max(0.0)));
```

**Seguire il documento.** Il flusso del progetto ha un segnale nuovo, da leggere una volta,
`ProjectFlow::take_replaced`: dopo *Nuovo*, un'apertura o un recupero la finestra chiama
`NotationView::replace`, che ricostruisce lo stato al 100 % e dall'inizio (NV7) e rifà i widget delle
pagine. Una modifica passa da `MainWindow::execute` (la strada che prenderà l'inserimento di F2.22):
l'editor esegue il comando, la vista lo segue con `NotationView::apply`. Per sapere quali widget
registrare di nuovo, `PageUpdate` di `orchestra-notation-layout` ora elenca i sistemi che ha rimesso
in pagina (`placed_systems`); se ogni pagina tiene gli stessi sistemi i widget restano e si
registrano di nuovo solo quelli (EG7), altrimenti i widget delle pagine si rifanno.

**Accessibilità (NV6).** `orchestra-ui` acquista il ruolo `AccessRole::Document` (il `Document` di
AccessKit). La colonna è quel nodo, chiamato *Partitura* (`score-view`) con il numero di pagine come
descrizione (`score-view-pages`, un plurale Fluent), formattata di nuovo quando cambia la lingua. I testi nuovi
chiedono solo di registrare di nuovo la colonna (`request_record`), che rimanda il suo nodo: non
cambiano alcuna misura, e una richiesta di layout rifarebbe il layout di ogni antenato, tutta la finestra.

**Test e misure.** `tests/notation.rs`: l'unica pagina bianca di un progetto nuovo, al 100 % e
centrata; un widget per pagina e per sistema, in ordine, i sistemi dentro la loro pagina; i passi e
i limiti dello zoom attraverso le azioni; Primario+rotella tiene la carta sotto il puntatore entro un
pixel e la rotella sola scorre; il nodo Document in inglese e in italiano; *Nuovo* riporta il 100 % e
l'inizio; una modifica che lascia le pagine lascia i widget e rimette in pagina uno o due sistemi;
una modifica che aggiunge pagine ne rifà i widget. I test di unità in `score.rs` controllano i
limiti dei passi e che un punto della carta torni dov'era. Il benchmark
`crates/app/benches/notation_view.rs` (Gungraun) misura l'apertura di una partitura, un passo di
scorrimento e un passo di zoom, sulle partiture semplici normale e pesante in una finestra di
1280 × 800:

| Caso | Normale (100 battute × 10 righi) | Pesante |
|---|---|---|
| `open` | 63,9 M istruzioni | 1946 M |
| `scroll_step` | 0,68 M | 1,82 M |
| `zoom_step` | 0,75 M | 2,70 M |

Aprire la partitura pesante incide e mette in pagina tutti i suoi sistemi: F2.21b inciderà solo
quelli in vista (EG6). Lo screenshot `score-window` (in entrambe le guide) mostra la partitura
dimostrativa delle scene di incisione aperta come progetto, al 75 %.

#### I sistemi disposti quando entrano in vista (`notation`, F2.21b)

Il passo F2.21b rende pigra la vista della notazione (ADR-0056 R69, ADR-0061 NV10–NV12).
`ScoreState` costruisce `PageView::new_lazy`, quindi aprire una partitura incide ogni cella e ogni
colonna e divide le righe, ma non dispone nessun sistema; il widget di un sistema in attesa non
registra nulla.

**Ciò che è in vista si dispone prima del fotogramma (L3).** `NotationView::follow` trova i sistemi
il cui inchiostro tocca la finestra di visualizzazione allargata di un'altezza della finestra sopra e
sotto (`MARGIN_VIEWPORTS`), aggiunge un sistema per parte, dispone quelli in attesa, e impagina e
registra subito l'interfaccia. La finestra principale la chiama dopo ogni impaginazione, evento di
input, azione delle tecnologie assistive, azione del menu di sistema, modifica e risveglio
(`MainWindow::follow_view`), così un fotogramma non mostra mai un sistema in attesa in vista. Trovare
la fascia costa due ricerche binarie sui sistemi, che stanno in ordine lungo la colonna;
`ScoreState::system_span` dà il posto di un sistema con la stessa aritmetica del rettangolo del suo
widget:

```rust
let paper = self.column(gap).page_rect(page, Rect::new(0.0, 0.0, 0.0, 0.0));
let line = paper.y0 + self.view.geometry().margins.top * mm + top * space;
Some((line + system.ink.0 * space, line + system.ink.1 * space))
```

**Ciò che l'utente guarda resta fermo (L2).** L'altezza vera di un sistema disposto prende il posto
della stima, e ciò che sta sotto si sposta, magari su un'altra pagina. Prima di disporre, la vista
annota il primo sistema in vista e dove comincia il suo inchiostro nella colonna; dopo, scorre di
quanto quel sistema si è spostato:

```rust
let moved = after - before;
if moved != 0.0
    && let Some(area) = ui.widget_mut::<ScrollArea>(self.scroll)
{
    let offset = area.offset();
    area.set_offset(Point::new(offset.x, (offset.y + moved).max(0.0)));
    ui.request_layout(self.scroll);
}
```

**Il lavoro nei momenti liberi (L4).** Finché ci sono sistemi in attesa, `MainWindow::next_wakeup`
chiede di essere svegliata subito e ogni `advance` chiama `NotationView::work`: fino a `IDLE_BUDGET`
celle (300, circa 6 milioni di istruzioni, circa 4 ms sul portatile di riferimento) disposte, prima
le più vicine al primo sistema in vista. Gli eventi di input di un gruppo arrivano dopo, quindi
l'utente non aspetta mai più di una chiamata; quando nulla aspetta più, la finestra smette di
svegliarsi. `MainWindow::finish_view` dispone tutto subito, per lo screenshot `score-window` (la sua
immagine non dipende mai da quanto lavoro era già stato fatto) e per i test. Una modifica risponde
quanti sistemi ha disposto **in vista**: i sistemi toccati fuori vista aspettano, con l'altezza che
avevano.

**Test e misure.** `tests/notation.rs` aggiunge: l'apertura dispone solo i sistemi in vista e pochi
attorno; una modifica in vista si dispone subito, una fuori vista aspetta e tiene i widget; la
finestra si sveglia da sola finché ogni sistema è disposto, poi smette; disporre i sistemi in attesa
sopra la vista tiene il primo sistema in vista entro un pixel da dov'era mentre la colonna si sposta
sotto di lui. Il benchmark `notation_view` (finestra 1280 × 800) ora dice:

| Caso | Normale (100 battute × 10 righi) | Pesante |
|---|---|---|
| `open` | 54,3 M istruzioni (erano 63,9 M) | 1.603 M (erano 1.946 M) |
| `idle_work` | 5,3 M | 6,5 M |
| `scroll_step` | 0,68 M | 1,83 M |
| `zoom_step` | 0,75 M | 2,71 M |

`scroll_step` e `zoom_step` ora partono da una vista con ogni sistema disposto; sono cresciuti dello
0,3–0,6 % (la ricerca dei sistemi in vista). Aprire la partitura pesante costa ancora circa 1,07 s
sul portatile di riferimento: ciò che resta è l'incisione di ogni cella e colonna (S1, S2), che EG6
tiene immediata; renderla pigra a sua volta sarebbe una decisione a sé (annotata per F2.23).

#### La carta della partitura (`orchestra-ui` `theme`, `preferences`, F2.21c1)

**Che cos'è** (ADR-0062). La pagina su cui è incisa la partitura ha due colori del tema, `paper` e
`ink` (F2.21a1). Fino a questo passo venivano dalla metà che l'interfaccia mostrava, quindi la
modalità scura disegnava una pagina scura. Ora la carta è una scelta a sé, **Carta della
partitura** nella sezione Aspetto delle Preferenze, con tre valori: *Chiara* (la predefinita),
*Scura* e *Come il tema*. Con *Chiara* la musica sta su una pagina chiara anche nella finestra
scura; con *Scura* sta su una pagina scura anche nella finestra chiara; *Come il tema* è il
comportamento di prima.

**Una metà dà entrambi i colori.** `ScorePaper` (`crates/ui/src/theme/mode.rs`) dice quale metà
della coppia dà la pagina, data la metà che l'interfaccia mostra:

```rust
pub const fn resolve(self, shown: Appearance) -> Appearance {
    match self {
        Self::Light => Appearance::Light,
        Self::Dark => Appearance::Dark,
        Self::FollowTheme => shown,
    }
}
```

`ThemePair::drawn` (`pair.rs`) costruisce l'istanza con cui disegna la finestra: la metà mostrata,
copiata, con soltanto `paper` e `ink` sostituiti da quelli della metà della carta. Carta e
inchiostro viaggiano sempre insieme dalla **stessa** metà, così il controllo di F2.21a1 (inchiostro
su carta a 7:1 in ogni metà predefinita) copre ogni combinazione senza un nuovo test di contrasto, e
una coppia tiene la sua carta (il bianco caldo di Parchment, i colori di un tema personalizzato)
invece di un bianco fisso.

**Calcolata quando cambia la scelta, non a ogni fotogramma.** Lo `ThemeState` della finestra
(`crates/ui/src/window/appearance.rs`) ora tiene la carta e l'istanza disegnata (circa 112 byte).
`set_choice(pair, mode, paper)` la ricalcola e risponde `true` solo quando è diversa da quella
tenuta, così scegliere una carta uguale a quella già disegnata non ridisegna nulla; `set_system` la
ricalcola quando cambia la metà mostrata. `theme()` presta al renderer l'istanza tenuta come prima
prestava la metà della coppia, quindi un fotogramma costa esattamente quanto prima.

**Il percorso di una scelta.** `PreferencesMessage::Paper(index)` (un indice in `PAPERS`) scrive
`theme.paper` nelle impostazioni e risponde `Effect::Theme(pair, mode, paper)`; la finestra
principale manda `WindowRequest::SetTheme { pair, mode, paper }` (`window/prefs.rs`), e all'avvio
`main.rs` mette la carta salvata in `WindowOptions::paper`. `theme_from_settings` ora restituisce
la terna, e `paper_to_settings` ne è l'inverso per la carta.

**Il file delle impostazioni, versione 3.** `orchestra-io` aggiunge `Paper` (`"light"`, `"dark"`,
`"theme"`) in `ThemeSettings`, letto con tolleranza (una parola sconosciuta: il valore predefinito e
un avviso) e scritto dopo `mode`. La migrazione `v2 → v3` scrive `"light"`, il valore predefinito
scelto dal proprietario, invece di `"theme"`, il comportamento di prima: nessuna versione
pubblicata ha mai avuto quel comportamento, quindi nessuno perde un'abitudine (ADR-0062 SP3).

**Screenshot.** `screenshots::theme()` è la metà scura di Studio con la carta predefinita, così
`score-window` e le scene dell'incisione mostrano una pagina chiara nella finestra scura; la nuova
`score-window-dark-paper` (una scena `Themed`) mostra la stessa finestra sulla carta scura. Le altre
scene non disegnano né carta né inchiostro e non sono cambiate.

**Testi.** `prefs-paper` (*Carta della partitura*, `score_paper_ink` del glossario) e i suoi tre
valori `prefs-paper-light`, `-dark`, `-theme` nelle sei lingue; la nuova voce del glossario
`score_paper_choice` spiega l'accordo con il genere di "carta" (it *Chiara*, *Scura*; fr *Clair*,
*Sombre*; es *Claro*, *Oscuro*) e perché il terzo valore nomina il tema invece di dire
"Automatico", come fa la scelta simile di Firefox.

**Test.** `ScorePaper::resolve` e `ThemePair::drawn` in ogni coppia predefinita e in ogni
combinazione (`orchestra-ui`); `ThemeState` con la carta (`the_paper_changes_only_the_page`: cambia
solo la pagina, si ridisegna solo quando cambia qualcosa di visibile, la carta resta mentre il
sistema cambia l'interfaccia); i quattro casi della migrazione; i file golden della versione 3 letti
e riscritti byte per byte, quelli della versione 2 letti attraverso la migrazione con la carta
chiara; il test di proprietà dell'andata e ritorno con la carta; nell'app, il test unitario delle
Preferenze (ogni valore scritto e applicato, un indice fuori dal gruppo ignorato) e il giro da
tastiera di `tests/actions.rs` (Tab fino al gruppo, Fine sceglie *Come il tema*, una richiesta
`SetTheme` con quella carta).

#### La selezione nella vista della notazione (`notation`, `orchestra-ui`, F2.21c2a)

**Che cosa vede l'utente** (ADR-0063 SL2). Un clic su una testa seleziona quella nota, un clic su
un gambo, una pausa o un'articolazione seleziona l'accordo o la pausa, un clic su una legatura,
una dinamica, una forcella o un cambio di chiave seleziona quell'oggetto; Ctrl (⌘ su macOS)
aggiunge o toglie un oggetto; un clic sulla parte vuota di una battuta seleziona quella battuta su
quel rigo, e Maiusc+clic la estende a un rettangolo di battute su più righi; un clic sulla carta
lontano dalla musica, o Esc, toglie la selezione. Ciò che è selezionato si disegna in blu; un
intervallo è una tinta azzurra tenue sotto la musica.

**Dalla pressione alla selezione.** I widget non hanno il documento, quindi dicono solo che cosa è
stato colpito. `SystemWidget::event` trasforma una pressione del tasto principale in un punto della
sua riga, con gli stessi calcoli che `record` usa per collocare la riga (il margine sinistro, la
linea superiore del primo rigo), e interroga lo stato condiviso:

```rust
let at = Point::new((position.x - left) / space, (position.y - line) / space);
state.click(self.index, at, CLICK_TOLERANCE / space)
```

`ScoreState::click` chiama `hit::hit` e dà un nome a ciò che ha trovato: la battuta sul rigo come
`BarCell` (i righi dell'incisore danno lo `StaffId`), e l'oggetto, a meno che il suo ID sia una delle
battute del sistema (una stanghetta sta per la sua battuta). Il widget manda
`WindowMessage::ScoreClick` con quel `ScoreHit` e i modificatori premuti (`toggle` per Primario,
`extend` per Maiusc). Una pressione che nessun sistema ha preso arriva a `PageColumn`, che manda un
clic sul nulla; Esc, che risale dall'area di scorrimento con il fuoco, arriva a `ScoreArea`, che ne
manda uno anche lei. `MainWindow::score_click` applica la tabella di SL2 con il documento in mano
(`Document::selectable` distingue una nota da un evento da qualunque altra cosa), mostra il
risultato. Da F2.21c2b1 non sposta più il fuoco da sé: la pressione che ha fatto il clic l'ha già
dato alla colonna delle pagine, senza anello visibile (vedi *La tastiera nella partitura*).

**Che cosa si disegna come selezionato.** `NotationView::show_selection` chiede allo stato di
ricavare dalla selezione un `Highlight`: gli ID grezzi da disegnare in `ink-selected` (gli oggetti
selezionati, più le note di ogni accordo selezionato, perché le sue teste portano gli ID delle
note), l'intervallo come indici di righi e battute, e il numero di oggetti per il lettore di
schermo. Solo quando è cambiato si registrano di nuovo i sistemi **in vista** e si reimpostano i
testi di accessibilità: un sistema fuori vista registra un segmento vuoto e si registra di nuovo
quando entra in vista, quindi mostrerà la selezione di quel momento (ADR-0063 SL6, una regola più
semplice dell'indice di F2.20a4 che l'analisi aveva proposto, e che copre anche i cambi di chiave e
d'armatura).

**La registrazione di un sistema.** Prima un intervallo selezionato: un rettangolo
`selection-fill` per ogni battuta dell'intervallo nel sistema, da uno spazio sopra il primo rigo a
uno sotto l'ultimo. Poi gli elementi: senza oggetti selezionati, esattamente come prima; altrimenti
ogni lista si registra due volte con il nuovo `ui::record_items_where`, gli elementi non
selezionati in `ink`, poi quelli selezionati in `ink-selected` sopra:

```rust
let selected = |item: &orchestra_notation_layout::item::Item| {
    highlight.contains(item.target())
};
```

`record_items_where` è `record_items` con un filtro interrogato a ogni passata sulla lista (linee,
travature, curve, glifi girati, graffe, le due serie di glifi, le parole); una legatura si tiene o
si scarta tutta intera attraverso l'elemento delle sue estremità. Non si costruisce mai una lista
degli elementi selezionati, quindi la registrazione continua a non allocare nulla oltre alle arene
della lista di disegno; `record_items` stesso è il filtro che tiene tutto.

Il filtro è una chiusura **generica** (`keep: &impl Fn(&Item) -> bool`), non un `&dyn Fn`: la
prima versione prendeva un `&dyn Fn`, e i benchmark della CI hanno trovato `scroll_step` e
`zoom_step` più cari del 6–12 % anche senza nulla di selezionato, una chiamata indiretta per
elemento e passata. Generico, ogni chiamante ha la sua copia con il filtro incorporato, e il
`|_| true` di `record_items` sparisce: i due benchmark sono tornati ai valori di `main` (±0,1 %).

**Due token della pagina** (`crates/ui/src/theme/token.rs`, ADR-0063 SL4). `ink-selected` e
`selection-fill` si aggiungono a `paper` e `ink` (28 token di colore). Come loro vengono dalla metà
che sceglie la carta della partitura: `ThemePair::drawn` ora copia i quattro `PAGE_TOKENS`, così la
selezione è sempre verificata contro la carta su cui si disegna. La tabella dei contrasti guadagna
due coppie (34): `ink-selected` su `paper` a 4,5:1, `ink` su `selection-fill` a 7:1; un test di
`tests/theme.rs` vuole anche una differenza di colore ΔE\*ab di almeno 40 fra `ink-selected` e
`ink` in ogni istanza predefinita, così una nota selezionata non passa mai per una non selezionata
dove entrambe sono scure. Ogni coppia usa lo stesso blu: `#1a5fd0` su una tinta `#dce8fc` nelle
metà chiare, `#6fa6ff` su `#1f3554` in quelle scure. L'editor dei temi li chiama *Selezione nella
partitura* e *Sfondo delle selezioni nella partitura*. Un `ThemePair` ora è di 258 byte, oltre il
limite di clippy per il passaggio per valore, quindi `ThemeState::new`, `ThemeState::set_choice`,
il `set_theme` della shell e l'`apply_theme` della finestra lo prendono per riferimento.

**Che cosa sente un lettore di schermo** (SL5). La descrizione del nodo della vista aggiunge la
selezione dopo le pagine, con un messaggio per tipo così ogni lingua costruisce la propria frase:
`score-view-pages-objects` (*3 pagine, 2 elementi selezionati*) e `score-view-pages-range` (*3
pagine, 4 battute selezionate su 2 righi*; en-US *3 pages, 4 measures selected on 2 staves*). Nuove
voci del glossario: `score_selection_colors` e `selected_items`.

**Dopo una modifica e un documento nuovo.** `MainWindow::execute` pota la selezione con l'insieme
delle modifiche e la mostra di nuovo anche quando non ha tolto nulla (un accordo modificato può
avere altre note). Un documento sostituito (nuovo, aperto, recuperato) la svuota.

**Screenshot.** Due scene proseguono da `score-window`: `score-window-selection` seleziona gli
accordi della prima voce della seconda battuta (un clic, poi Primario+clic) e `score-window-range`
un intervallo di due battute su tutti i righi (un clic su una battuta, poi Maiusc su un'altra).
I loro clic sono `ScoreClick` dati alla finestra, senza pressione, quindi nulla prende il fuoco e
nessun anello si vede (la prima versione dava il fuoco all'area di scorrimento, il cui anello, su
macOS, cadeva sul pixel d'angolo che `screenshots_use_studio_dark` controlla: un errore trovato
dalla CI). La sezione *Selezionare* delle guide le mostra.

**Misure** (`benches/notation_view.rs`): `click_note` (un clic su una testa del primo sistema: la
ricerca del punto, la selezione, i sistemi in vista registrati di nuovo, l'impaginazione) e
`select_range` (i due clic di un intervallo, poi l'impaginazione), sulle partiture di riferimento
normale e pesante.

**Test** (`tests/notation.rs`): un clic su una testa seleziona la sua nota, la disegna come
selezionata, dà il fuoco alla vista e cambia la descrizione; Esc toglie la selezione; Primario
aggiunge e toglie, un clic semplice sostituisce, un clic sul margine della pagina toglie; una
battuta e poi Maiusc danno un intervallo descritto in inglese e in italiano; cancellare un accordo
selezionato svuota la selezione; *Nuovo* la svuota.

#### La tastiera nella partitura (`notation`, `orchestra-ui`, F2.21c2b1)

**Che cosa fa l'utente** (ADR-0064). Tab raggiunge la partitura, e un anello dentro la vista lo
segnala. ← e → selezionano la nota o la pausa precedente o seguente (senza nulla di selezionato, la
prima in vista), con Maiusc aggiungono alla selezione, Maiusc+↑/↓ seleziona un intervallo sui righi
sopra o sotto, Ctrl+←/→ (⌘ su macOS) va per battute, Alt+↑/↓ percorre le note di un accordo e poi i
righi, Ctrl+Inizio/Fine va alla prima o all'ultima nota. ↑, ↓, Pagina su/giù, Inizio e Fine
continuano a scorrere. La vista scorre da sola per tenere in vista la selezione.

**Chi prende i tasti.** I tasti vanno al widget con il fuoco e risalgono verso la radice (ADR-0045
WB7); solo un tasto che nessun widget ha preso si cerca fra le azioni, nei contesti incontrati
lungo la strada (ADR-0048 AM3–AM4). Per questo i widget della vista hanno cambiato ruolo:

```text
ScoreArea      opens the shortcuts' context `notation`; takes Escape
└─ ScrollArea  not focusable any more; scrolls for ↑ ↓ Page Up/Down Home End;
   │           draws the column's ring when the focus came from the keyboard
   └─ PageColumn  focusable: takes ← →, Shift+← →, Shift+↑ ↓ (fixed keys)
```

Le frecce semplici e Maiusc+frecce sono **tasti fissi** (ADR-0048 AM8: mai azioni), quindi la
colonna li gestisce da sé e manda `WindowMessage::ScoreMove(Move)`; `score_move` (in `widgets.rs`)
trasforma un tasto e i suoi modificatori in un `Move`, e lascia Maiusc+↑/↓ all'area di scorrimento
quando nulla è selezionato. Le combinazioni con Primario o Alt sono **azioni** del nuovo contesto
`notation`, otto in `crate::actions` (`previous_bar`, `next_bar`, `extend_previous_bar`,
`extend_next_bar`, `note_up`, `note_down`, `first_event`, `last_event`), ripetibili, in nessun
menu, così l'utente può cambiarle nell'editor delle scorciatoie delle Preferenze. Il registro crea
il contesto prima delle azioni (`Registry::add_context`), e `action_table!` ora lo riceve come
parametro di `specs`, perché un `Context` non si può scrivere come costante. L'area della partitura
lo restituisce da `Widget::context`.

Perché le azioni arrivassero al registro, l'area di scorrimento doveva smettere di mangiarle: ora
ignora un tasto premuto con Primario, Secondario o Alt (una scorciatoia, non uno scorrimento).

**Dal tasto alla vista.** `MainWindow::score_move` dà a `navigate` la prima battuta in vista
(`NotationView::first_bar_in_sight`), mostra la nuova selezione (`show_selection`, come fa un clic),
poi chiama `NotationView::reveal_bar` con la battuta dell'estremità della selezione che si è
mossa. Quel metodo costruisce il rettangolo della battuta nel suo sistema (tutto il sistema mentre
aspetta di essere disposto) e chiede all'area di scorrimento di portarlo in vista
(`scroll_into_view`), con lo scorrimento più piccolo che lo mostra; l'impaginazione che segue
dispone e registra ciò che è entrato in vista, e `follow` dispone ciò che aspettava.

**L'anello, solo da tastiera.** `orchestra-ui` ora ricorda come è arrivato il fuoco (KS6):
`Ui::focus_visible` è `false` dopo una pressione del puntatore e `true` dopo Tab, una tecnologia
assistiva o l'applicazione. `RecordCx` guadagna `focus_visible` e `holds_focus` (il widget o un
widget al suo interno ha il fuoco). La colonna delle pagine è alta molte schermate e non può
disegnare il proprio anello, quindi l'area di scorrimento, costruita con
`ScrollArea::ring_for_content()`, lo disegna dentro la sua finestra quando
`holds_focus && focus_visible`. Un'area di scorrimento ora ha uno di tre modi di stare con il fuoco:

```rust
enum AreaFocus {
    Children, // never focused; what is inside draws its own rings (the default)
    Itself,   // focusable(): takes the focus, for content with nothing focusable
    Content,  // ring_for_content(): draws the ring of a focused content
}
```

Quando il fuoco si sposta o diventa visibile, l'interfaccia registra di nuovo il widget e solo gli
antenati che rispondono `Widget::rings_focus_within` (la prima versione segnava tutti gli antenati,
e un test di `orchestra-ui` ha scoperto che i loro nodi di accessibilità venivano rimandati per
niente).

**Si registra di nuovo solo chi legge il segnale.** La prima versione rendeva visibile il fuoco in
`set_focus_slot` e poi lo nascondeva in `focus_on_press`: un clic destro su un campo di testo che
aveva già un fuoco nascosto cambiava il segnale due volte e registrava due volte il campo, che veniva
ridipinto e rimandava il suo nodo di accessibilità, anche se nulla di ciò che disegna era cambiato. I
benchmark `context_menu_open` l'hanno scoperto (+6 % e +39 % nella CI). Ora il segnale viaggia con
il fuoco, come indicatore con un nome, e si imposta una volta sola:

```rust
enum FocusCue {
    Shown,  // Tab, an assistive technology, the application, a modal layer
    Hidden, // a press of the pointer
}

fn set_focus_slot(&mut self, target: Option<usize>, cue: FocusCue) {
    if target == self.focused {
        // The same widget: only the cue may change, and only the widgets that read it are
        // recorded again.
        self.set_focus_visible(cue == FocusCue::Shown);
        return;
    }
    // ...
}
```

Quando il segnale cambia sullo stesso widget, `set_focus_visible` registra il widget con il fuoco
solo se risponde `Widget::reads_focus_visible` (nessun widget lo fa ancora; deve farlo chi disegna il
proprio anello con la regola dei browser), più gli antenati che rispondono `rings_focus_within`. Il
test `a_click_records_again_only_the_widgets_that_read_the_seen_focus` conta le registrazioni di due
sonde, una normale e una che legge il segnale.

**Tab su un widget altissimo.** Quando il fuoco si sposta, l'interfaccia chiede alle aree di
scorrimento intorno al widget di portarlo in vista; per un bersaglio più lungo della finestra l'area
andava al suo inizio, quindi Tab sulla colonna saltava alla prima pagina. `reveal_shift` ora lascia
dov'è un bersaglio che copre già la finestra.

**Testi.** I nomi delle azioni nelle sei lingue (`action-notation-…`), modellati sui cataloghi
distribuiti con MuseScore Studio (voce del glossario `score_navigation_actions`, `review = true`).
I loro messaggi non hanno `.mnemonic`: `action_texts` lo chiede solo alle chiavi `menu-…`.

**Misure.** Il benchmark `arrow_step` (`notation_view`): una pressione di → nella partitura con il
fuoco, sulle partiture normale e pesante.

**Test.** `orchestra-ui` (`tests/scrolling.rs`, tre test:
`keys_with_primary_or_alt_are_shortcuts_not_scrolls`,
`a_content_ring_shows_only_for_a_focus_from_the_keyboard`,
`a_target_that_already_covers_the_viewport_is_left_where_it_is`): i tasti con Primario o Alt non
scorrono, Maiusc sì; l'anello del contenuto solo dopo Tab, non dopo un clic; un bersaglio che copre
la finestra resta dov'è. L'app (`tests/notation.rs`): Tab dà il fuoco alla colonna con un fuoco visibile, → percorre
il primo rigo, ← torna indietro, ↓ continua a scorrere; un clic non mostra l'anello, Primario+Fine
raggiunge l'ultima battuta e la vista la segue, Primario+Inizio torna in cima, Primario+→ va alla
battuta 2; Maiusc+→ e Maiusc+↓ estendono e la descrizione per il lettore di schermo segue.
`tests/actions.rs` e `tests/keyboard.rs` contano le 26 azioni.

#### Che cosa sente il lettore di schermo (`notation`, `orchestra-ui`, F2.21c2b2a)

**Che cosa sente l'utente** (ADR-0065). Ogni volta che la selezione cambia, col mouse o con la
tastiera, il lettore di schermo dice che cosa è selezionato, nella lingua dell'interfaccia, dopo
quello che sta dicendo: *Fa diesis 4, croma col punto, legata, voce 1, battuta 1, movimento 2,
Piano, rigo 1*. Tornare nella partitura con Tab ripete la selezione. Prima di questo passo si
sentiva solo "1 elemento selezionato".

**Un nodo "live".** Un lettore di schermo legge la descrizione di un nodo quando ci arriva il
focus, non quando cambia, quindi il nodo `Document` della colonna non poteva parlare a ogni
freccia. Le **live region** di AccessKit sì: un nodo marcato `Live::Polite` il cui nome cambia
viene annunciato sulle tre piattaforme. `orchestra-ui` ottiene il ruolo `AccessRole::Status` (lo
`Status` di AccessKit), sempre "polite", e la vista un nuovo figlio, il **lettore**:

```text
ScoreArea          context `notation`; Escape
├─ ScrollArea      scrolls; draws the column's ring from the keyboard
│  └─ PageColumn   focusable: the score's fixed keys; FocusGained → ScoreFocused
└─ ScoreReader     zero size, draws nothing; role Status; name = the sentence
```

Il lettore non conserva niente: il suo nome viene dallo `Score` della vista, che tiene la frase
inviata (`now`) e una in attesa (`next`). È derivata dalla selezione, come l'evidenziazione, e mai
salvata nel documento.

**La stessa frase due volte.** Un nodo live viene annunciato quando il suo testo *cambia*: tornare
con Tab sulla stessa nota non direbbe niente. Così `NotationView::announce` svuota il nodo per un
aggiornamento e tiene la frase in attesa; la finestra chiede di essere risvegliata subito
(`reading_waiting` in `view_waiting`, come per i sistemi pigri) e `say_waiting` la invia al
fotogramma successivo:

```rust
pub fn announce(&mut self, ui: &mut Ui<WindowMessage>, text: Option<String>) {
    let Some(mut reading) = self.score.reading() else {
        return;
    };
    if text.is_some() && text == reading.now {
        reading.now = None;
        reading.next = text;
    } else {
        reading.now = text;
        reading.next = None;
    }
    drop(reading);
    ui.request_record(self.reader);
}
```

**Quando.** `show_selection` (chiamata da un clic, da un tasto, da una modifica) annuncia la nuova
frase quando l'evidenziazione è cambiata. La colonna emette `WindowMessage::ScoreFocused` quando
riceve il focus; il `select_and_say` della finestra chiama allora `announce_again`, ma solo se il
focus è visibile (Tab, non un clic) e nello stesso giro non sono arrivati clic o spostamenti:
quelli hanno appena detto la loro frase, e dirla "di nuovo" sopra la farebbe passare per
l'aggiornamento vuoto senza motivo. Un test ha trovato questo caso: un focus dato dal programma,
poi una freccia, elaborati insieme.

**La frase** (`notation/reading.rs`, nuovo). `describe(doc, selection, concert_pitch, localizer)`
costruisce una lista di **segmenti**, ognuno un messaggio Fluent intero, uniti da
`score-reading-separator`: prima che cosa è e il suo valore, poi i fatti che valgono (legatura,
abbellimento, voce quando il rigo ne ha più d'una, gruppo irregolare), per ultimo dove si trova
(battuta, movimento, rigo). Un accordo dice *accordo di 3 note* e le altezze dalla più grave; una
testa di un accordo aggiunge *nota 2 di 3*; più oggetti dicono quanti sono, poi l'ultimo scelto (il
cursore dell'ADR-0064); un intervallo dice le sue battute e i suoi righi. Ogni lingua scrive
segmenti interi, perché le loro parole si accordano tra loro: in francese la pausa di semiminima è
un *soupir* e vuole *pointé*, quella di minima è una *demi-pause* e vuole *pointée*; il tedesco dice
*punktierte Achtelnote* e nomina un'altezza con una parola sola (*Fis*, *Es*, *B*, *H*).

**Altezza e movimento.** L'altezza letta è quella **scritta**, ciò che mostra la pagina. La
trasposizione dell'incisore è passata in `core-model` come `Instrument::written_pitch`, così disegno
e lettura la condividono; in suoni reali non si traspone. Il movimento è quello del metro, da 1;
quando l'evento non inizia su un movimento segue la frazione del movimento (*movimento 2 e 3/4*),
calcolata con `MeterMap::beat_length` (nuova in `core-time`: la durata di un movimento di una
battuta, `None` in una battuta libera). La battuta è il numero stampato sopra, *8a* in una volta
con lettera.

**Testi.** Una ventina di messaggi (`score-reading-…`, `score-pitch`, `score-pitch-microtonal`,
`score-duration`, `score-rest`, `score-rest-whole-bar`) nelle sei lingue, con nuove voci del
glossario (`pitch_names`, `note_value_names`, `dotted_note`, `rest_names`, `whole_bar_rest`, `beat`,
`chord`, `triplet`, `score_reading`) ricercate nei cataloghi distribuiti di MuseScore Studio e su
Wikipedia; diverse sono marcate da rivedere da un musicista madrelingua (l'italiano *movimento* per
il beat, i nomi dei valori più brevi).

**Test.** `reading.rs` ha cinque test unitari su un piccolo documento di contenuto noto (un
accordo, un Fa♯ col punto legato a una semicroma, una pausa di semiminima, una terzina, una pausa
di battuta intera, una seconda voce, un clarinetto in Si♭): le frasi in en-US, en-GB, it, fr, de,
es, più oggetti, un intervallo. `tests/notation.rs` controlla il nome del nodo live dopo ogni →, e
Tab che torna nella partitura: prima nessun nome, poi la frase dopo il risveglio.
`tests/controls.rs` di `orchestra-ui` controlla il ruolo e che un testo cambiato venga rinviato.
`core-time` prova `beat_length` (battute uniformi, additive e libere), `core-model` il Do4 scritto
del clarinetto.

#### Gli altri oggetti, letti ad alta voce (`notation`, `core-model`, F2.21c2b2b)

**Che cosa sente l'utente** (ADR-0065 RD9). Un clic su un cambio di chiave, un cambio di
armatura, una dinamica, una forcella, una legatura di portamento, una linea d'ottava, la
parentesi di un gruppo o una stanghetta ora dice che cos'è, dove si trova e di chi è: *chiave di
contralto, battuta 2, movimento 3, Piano, rigo 2*; *forcella crescendo dal niente, battuta 1, dal
movimento 1, al movimento 4, Piano*; *doppia stanghetta, fine della battuta 2*. Prima di questo
passo il lettore di schermo diceva solo "1 elemento selezionato". Gli oggetti che l'incisore non
disegna ancora come bersagli (indicazioni di tempo, volte, segni di ripetizione, salti) dicono
ancora così.

**Da un ID grezzo a un oggetto.** Un clic conserva solo l'ID grezzo dell'elemento colpito
(`Selected::Object(NonZeroU64)`): la vista non ne conosce il tipo. `core-model` ottiene
`Document::object`, che interroga un tipo dopo l'altro. Ogni ID viene dall'unico contatore del
documento, quindi al massimo un tipo può contenere un valore:

```rust
pub fn object(&self, raw: NonZeroU64) -> Option<ObjectRef> {
    let candidates = [
        ObjectRef::Bar(BarId::from_counter(raw)),
        ObjectRef::Event(EventId::from_counter(raw)),
        ObjectRef::ClefChange(ClefId::from_counter(raw)),
        // ... one per kind
    ];
    if let Some(found) = candidates.into_iter().find(|name| self.contains(*name)) {
        return Some(found);
    }
    // ...
}
```

Riusa `contains`, il controllo che i comandi fanno già. Le liste di dinamiche, forcelle e cambi
di chiave sono ordinate per posizione nella partitura, non per ID, quindi ogni controllo è una
scansione: O(oggetti del documento), circa 15 600 istruzioni per clic su una partitura con 4 000
dinamiche e forcelle (benchmark `object_lookup` in `benches/dynamic.rs`). I cambi di armatura e le
armature proprie di uno strumento condividono il tipo di ID, quindi si distinguono interrogando
direttamente le loro liste.

**Le frasi** (`notation/reading/objects.rs`, nuovo). `Reader::other` riconosce il tipo e chiama
un metodo per tipo (`clef_change`, `key_change`, `key_override`, `dynamic_object`, `hairpin`,
`slur`, `ottava`, `group`, `barline`). `place` (battuta e movimento, separato da `position`) dice
dove sta un punto; `span` dice da dove a dove, e dice la battuta una volta sola quando entrambi
gli estremi ci cadono dentro. Il tipo di una stanghetta viene da `line::barline_after`
dell'incisore, ora pubblica, così disegno e lettura non possono discordare. Le dinamiche si dicono
a parole (*mezzo forte*, *sforzando*): le lettere verrebbero compitate.

**Concordanza.** Italiano, francese e spagnolo scelgono l'articolo della preposizione in base alla
parola che segue (*dalla battuta*, *dal movimento*; *de la mesure*, *du temps*), quindi
`score-reading-from` e `score-reading-to` ricevono `$what` (`bar` o `beat`) oltre al luogo. Il
tedesco scrive la tonica di una tonalità minore in minuscolo (*h-Moll*), quindi `score-key` elenca
due volte i nomi tedeschi.

**Testi.** 17 messaggi nelle sei lingue (`score-reading-barline`, `-clef`, `-key-…`,
`score-key`, `-dynamic`, `-hairpin`, `-slur`, `-ottava`, `-group`, `-from`, `-to`…), con le voci
del glossario `clef_names`, `key_names`, `barline_kinds`, `dynamic_words`, `ottava_lines`,
`group_brackets`, ricercate nei cataloghi di MuseScore Studio, tutte da rivedere.

**Test.** `objects.rs` ha quattro test su un documento con un oggetto di ogni tipo: ogni frase in
en-US e in italiano, i nomi delle altre lingue, le tonalità minori in tedesco, e un'indicazione di
tempo ancora letta come "1 elemento selezionato". `a_raw_id_names_its_object` di `core-model`
controlla ogni tipo, una testa di nota e un ID sconosciuto.

#### L'inserimento note nella finestra (`notation`, `window`, F2.22a2a)

**Cosa vede l'utente** (ADR-0066 SI4, precisazioni J1–J12). Con il focus nella partitura, **N**
attiva l'inserimento note. Compare una linea blu attraverso il rigo, subito prima dell'evento che
la nota successiva sostituirà, con sopra, in piccolo, la durata corrente (all'inizio una
semiminima). **1–9** scelgono la durata (1 = semibiscroma … 5 = semiminima … 9 = lunga), il
**punto** aggiunge o toglie il punto di valore, **A–G** scrivono quella nota e **0** scrive una
pausa. Ogni inserimento sostituisce quello che c'era, riempie il resto della battuta con pause
raggruppate come si deve, sposta avanti la linea e seleziona la nuova nota, così il lettore di
schermo la legge. **←/→** spostano la linea da una fermata all'altra. **Esc** esce
dall'inserimento note e lascia la selezione; un secondo Esc la cancella. **Ctrl+Z** e
**Ctrl+Maiusc+Z** (⌘ su macOS) ora annullano e ripristinano, un inserimento alla volta.

**Dove sta lo stato** (`window/note_input.rs`, nuovo). La finestra tiene due campi accanto alla
selezione: `caret: Option<Caret>` (`Some` finché l'inserimento note è attivo) e `input_value`, la
durata del prossimo inserimento. Sono entrambi stato della vista: mai nel documento, mai nella
cronologia, mai salvati.

```rust
pub(super) struct InputValue {
    base: BaseValue,
    dotted: bool,
}
```

Una cifra imposta `base` e toglie il punto, come fa MuseScore; il punto inverte `dotted`.

**Da un tasto a un inserimento.** Le diciannove azioni stanno nel contesto della vista notazione
(`actions.rs`: `note_input`, `duration_64th` … `duration_longa`, `dot`, `enter_a` … `enter_g`,
`enter_rest`). Gli interruttori e le durate sono costruiti con `in_score_once`, così tenere premuto
il tasto non li ripete; le lettere si ripetono, come quando si scrive. `input_step` traduce
un'azione in un `InputStep`; la finestra lo mette in coda con i clic, gli spostamenti ed Esc in
**una sola** lista, `ScoreInput`, così un rapido "C, →, D" viene eseguito nell'ordine in cui è stato
digitato. Una lettera poi fa:

```rust
let pitch = caret.letter(document, letter).ok()?;      // SI5: octave and key
let command = Command::Overwrite(NewEvent { at: caret.placement(), body });
self.run_edit(&command, list)?;                         // one transaction, one undo step
self.selection.select_only(Selected::Event(caret.event(document)?));
self.caret = Some(caret.after(document, value)?);       // SI1: after the entry
```

`Caret::event` (nuovo in `core-model`) nomina l'evento che comincia in un punto del cursore;
chiamato con il cursore da cui è partito l'inserimento, sul documento dopo l'inserimento, trova
l'evento inserito anche quando l'inserimento ha aggiunto battute alla fine della partitura.

**Una sola strada per ogni modifica.** `run_edit` e `undo_or_redo` finiscono entrambi in
`follow_edit`: la selezione ripulita, il re-layout incrementale della vista, la selezione mostrata
di nuovo, il titolo, e `sync_edit_actions`, che attiva durate, punto, lettere e pausa solo mentre
l'inserimento note è attivo (J2), spunta N, e attiva Annulla e Ripristina solo quando l'editor ha
un passo (`undo_steps`, `redo_steps`). Anche `MainWindow::execute`, usato da test e screenshot,
ora passa da `run_edit`.

**Esc.** L'area della partitura mandava un clic sul nulla; ora manda `ScoreEscape`, e la finestra
decide: fuori dall'inserimento note, oppure selezione cancellata.

**Il disegno del cursore** (`notation/caret.rs`, nuovo). La finestra passa alla vista il cursore e
la durata (`NotationView::show_caret`); `ScoreState::set_caret` li trasforma in un `CaretMark`: la
battuta, il rigo, gli ID dell'evento sotto il cursore e delle sue note, e la frazione di battuta
del cursore. La x non viene memorizzata: `SystemWidget::record` la trova tra gli elementi di quella
battuta e di quel rigo, prima del glifo più a sinistra che porta uno di quegli ID, così la linea
segue ogni re-layout e ogni zoom. Senza un evento (una battuta vuota, la fine della partitura) sta
alla frazione del cursore nella larghezza libera della battuta. La durata è composta dai glifi di
Bravura in formato piccolo (testa, gambo, cediglia, punti), tutti in `ink-selected` (J7: verificato
per il contrasto su entrambe le carte, a differenza dell'accento dell'interfaccia). Vengono
registrati di nuovo solo i sistemi delle battute che il cursore lascia e in cui entra, e la vista
scorre per tenere in vista la battuta del cursore.

**La lettura** (`notation/reading.rs`). `reading::note_input` dice "Inserimento note, semiminima",
"Inserimento note disattivato", oppure la sola durata quando cambia, con le parole di
`score-duration`.

**Testi.** 21 messaggi in sei lingue: i nomi delle azioni (`action-notation-note-input`,
`-duration-…`, `-dot`, `-enter-…`) e `score-note-input-on`/`-off`, sul modello dei cataloghi di
MuseScore Studio (voci di glossario `note_input` e `note_input_actions`; in tedesco la nota del
tasto B si chiama H).

**La prova a mano.** *Nuovo*, I per aggiungere un pianoforte (F2.22e2; prima un esempio, ora tolto,
scriveva un progetto con un pianoforte vuoto), poi N.

**Costo.** Il benchmark `note_entry` (`benches/notation_view.rs`) misura una lettera digitata, dal
tasto al fotogramma registrato: circa 3,2 milioni di istruzioni sulla partitura normale e 8,3
milioni su quella pesante, circa 2 e 5,5 ms sul portatile di riferimento, dentro i 16 ms di un
re-layout.

**Screenshot.** `score-window-note-input` prosegue da `score-window`: un clic sul primo accordo
della seconda battuta, poi N, 4, D, E, F digitati nella partitura con il focus; poi il focus viene
tolto, così non si vede l'anello del focus (il cursore è stato della finestra e resta disegnato).
Lo mostra la sezione *Scrivere le note* delle guide.

**Test.** `tests/note_input.rs` guida la finestra con pressioni di tasti vere sul pianoforte vuoto:
N ed Esc con quello che dice il lettore, gli inserimenti con le pause che scrivono, le durate e il
punto, i tasti disattivati fuori dalla modalità, le fermate delle frecce, Annulla e Ripristina con
i loro stati, e un documento nuovo che chiude l'inserimento note. `caret.rs` verifica i glifi e la
posizione della linea; `core-model` verifica `Caret::event`.

#### Accordi e altezza nella finestra (`notation`, `window`, F2.22a2b)

**Cosa vede l'utente** (ADR-0066 SI4, precisazioni K1–K8). Nell'inserimento note **Maiusc+A–G**
aggiungono quella nota sopra l'accordo appena scritto (la più vicina sopra la sua nota più acuta) e
**Alt+2–9** aggiungono un intervallo sopra la sua nota più acuta, dalla seconda alla nona, con la
grafia dell'armatura. La nota aggiunta resta selezionata da sola, così la successiva va sopra di
essa, e il cursore non si muove: la lettera seguente comincia un accordo nuovo. **↑/↓** spostano le
note selezionate di un semitono e **Primario+↑/↓** di un'ottava, dentro e fuori dall'inserimento
note, su una nota, un accordo o tutte le note di un intervallo di battute. Senza note selezionate ↑
e ↓ fanno scorrere, come prima. Ogni modifica è un passo di annullamento, e il lettore di schermo
legge di nuovo la selezione.

**Diciassette azioni** (`actions.rs`): `add_a` … `add_g` (Maiusc+lettera), `interval_2` …
`interval_9` (Alt+cifra: nessun menu usa Alt+cifra, le sue lettere sottolineate sono Alt+lettera)
e `octave_up`, `octave_down` (Primario+↑/↓). Si ripetono tutte tenendo premuto il tasto (K6). Le
ottave sono abilitate fin dall'inizio, come gli spostamenti della selezione; i tasti degli accordi
solo nell'inserimento note, come le lettere (J2), grazie a `sync_edit_actions`. ↑ e ↓ da sole non
sono azioni: sono tasti fissi (ADR-0048 AM8), presi dalla colonna della partitura solo quando la
selezione nomina delle note. L'evidenziazione di `ScoreState` tiene un indicatore `pitched`,
calcolato con `Selection::has_notes` ogni volta che la selezione viene mostrata, e la colonna lo
legge:

```rust
if pitched && modifiers == Modifiers::default() {
    let shift = match *key {
        NamedKey::ArrowUp => Some(PitchShift::SemitoneUp),
        NamedKey::ArrowDown => Some(PitchShift::SemitoneDown),
        _ => None,
    };
    // … cx.emit(WindowMessage::ScorePitch(shift)) and the key is handled.
}
```

La finestra mette `ScorePitch` in coda come `InputStep::Shift`, insieme agli altri input,
nell'ordine di battitura.

**Aggiungere a un accordo** (`window/note_input.rs`, `add_to_chord`). L'accordo è il cursore della
selezione: il suo ultimo oggetto, un evento o una sua nota (K3); una pausa, niente o un altro
oggetto lasciano il tasto senza effetto. L'altezza viene da `note_above` o `interval_above` del
modello, poi un `Command::ChangeEvent` con `EventChange::AddNote` passa per `run_edit`; la nota di
quell'altezza viene poi cercata nell'accordo e selezionata da sola (K4).

**Spostare l'altezza** (`shift_pitch`). `Selection::notes` elenca le note, e un solo
`Command::ShiftPitch` le sposta tutte (il modello le scrive secondo l'armatura e tiene intere le
catene di legature). Un'altezza fuori estensione viene rifiutata e non cambia niente.

**Leggere di nuovo** (K5). Dopo ↑ la selezione è la stessa, quindi `show_selection` non segnala
cambiamenti e il lettore restava zitto. Ora `follow_edit` chiama la nuova
`NotationView::read_selection` quando non è cambiato niente, così la nuova altezza si sente dopo
ogni modifica.

**Testi.** 17 nomi in sei lingue, sul modello dei cataloghi di MuseScore Studio: "Aggiungi la nota
La all'accordo", "Inserisci intervallo: terza superiore", "Alza di un'ottava" (voce del glossario
`chord_pitch_actions`; il tedesco chiama H la nota del tasto B).

**Costo.** Il benchmark `pitch_step` misura un ↑ sul primo accordo selezionato, dal tasto al
fotogramma registrato: circa 2,1 milioni di istruzioni sulla partitura normale e 6,1 milioni su
quella pesante, circa 1,4 e 4 ms sul portatile di riferimento, entro i 16 ms di un re-layout. Gli
altri benchmark non si sono mossi (meno dello 0,4 %).

**Screenshot.** `score-window-chord`: N, 5, C, Maiusc+E, Alt+3 battuti dopo un clic, la triade di
Do maggiore con il Sol selezionato. Le scene dell'inserimento note ora condividono `record_typed`,
che preme un elenco di caratteri con i loro modificatori. La sezione *Accordi e altezza* delle guide
lo mostra.

**Test.** `tests/note_input.rs` ne aggiunge tre: un accordo costruito con Maiusc+lettera e
Alt+cifra, la nota aggiunta selezionata e letta, un solo passo di annullamento, niente su una pausa;
↑, ↓ e Primario+↑/↓ dentro e fuori dall'inserimento note con la lettura e la grafia
dell'armatura, e ↑ che fa scorrere senza niente di selezionato; ↑ su un intervallo di battute che
sposta tutte le sue note. I test di `navigate` coprono `Selection::notes`.

#### Modificare la selezione nella finestra (`window`, `notation`, F2.22c1)

**Cosa vede l'utente** (precisazioni L1–L8 dell'ADR-0066). **Canc** (su macOS anche Backspace),
anche da *Modifica → Elimina*, trasforma le note e gli accordi selezionati in pause del loro
valore; una nota selezionata da sola in un accordo esce dall'accordo. Fuori dall'inserimento note
le **cifre** e il **punto** cambiano la durata e il punto degli eventi selezionati. **Attiva/
disattiva doppio punto** all'inizio non ha tasto. **`+`** lega: nell'inserimento note riscrive al
cursore l'accordo selezionato, legato a esso; fuori, lega le note selezionate alla stessa altezza
dopo di loro, o le slega. Dopo **Annulla** o **Ripristina** ciò che il passo ha toccato viene
selezionato e letto, e un annullamento nell'inserimento note riporta il cursore dove cominciava la
modifica annullata. Il segno delle modifiche non salvate nel titolo sparisce quando l'utente
annulla fino al punto salvato. Una modifica rifiutata viene detta dal lettore di schermo.

**Tre azioni** (`actions.rs`): `delete` (`edit.delete`, nel contesto della notazione così un campo
di testo tiene i suoi tasti, e nel menu Modifica dopo Incolla), `double_dot` (senza tasto
predefinito, come MuseScore Studio 4), `tie` (`+`, riconosciuto dal carattere). I loro stati
seguono la selezione: `sync_edit_actions` abilita Elimina quando la selezione nomina eventi, le
durate e i punti nell'inserimento note **o** con eventi selezionati (J2 ristretta da L2), `+`
nell'inserimento note o con note selezionate; `score_inputs` la chiama dopo ogni gruppo di input,
perché un clic o una freccia cambiano ciò che è selezionato.

**Una transazione per più comandi.** `run_transaction` esegue una chiusura con `Editor::transact`:
un passo di annullamento, la finestra che lo segue come dopo `run_edit`, un rifiuto detto. Elimina
la usa per le sue coppie `DeleteEvent` + `EnterEvent` (una pausa del valore dell'accordo al suo
posto, nel suo gruppo irregolare se c'è) e i suoi `RemoveNote`; le durate per un `ChangeDuration`
per ogni evento selezionato, saltando quelli che uno più lungo ha già sovrascritto; `+`
nell'inserimento note per `Overwrite` e poi `TieForward`.

```rust
let ran = self.run_transaction(list, |tx| {
    tx.execute(&entry)?; // the chord of the selected chord's pitches at the caret
    tx.execute(&tie)     // the selected chord tied to it
});
```

**Il valore di inserimento ha dei punti.** `InputValue { base, dots }` sostituisce il booleano: il
punto attiva o toglie un punto, il doppio punto due (`toggled`), una cifra li toglie.

**Annulla e ripristina.** `undo_or_redo` raccoglie gli eventi che il passo ha inserito o
sostituito, li ordina per battuta e posizione e ne fa la selezione; nell'inserimento note un
annullamento mette il cursore sul primo di essi (`Caret::start` su quell'evento da solo). Il segno
di modifica del progetto ora segue lo stato della cronologia dell'editor (vedi *Il progetto
aperto*).

**Rifiuti** (`reading::refusal`): `score-refused-tuplet`, `score-refused-tie` o `score-refused`,
annunciati da `say_refusal` in `run_edit` e `run_transaction`.

**Testi.** `menu-edit-delete` con la sua lettera, `action-notation-double-dot`,
`action-notation-tie`, i tre rifiuti, in sei lingue (voce del glossario `editing_actions`).

**Costo.** I benchmark `delete_step` e `duration_step` (`notation_view`), un tasto sul primo accordo
selezionato, dal tasto al fotogramma registrato: Canc circa 3,2 milioni di istruzioni sulla partitura normale e
8,3 milioni su quella pesante, una cifra 2,1 e 6,1 milioni (circa 2 e 5,3 ms, 1,4 e 3,9 ms sul
portatile di riferimento), entro i 16 ms di un re-layout. Gli altri benchmark si sono mossi meno
dello 0,5 %.

**Screenshot.** `score-window-tie`: N, 5, G, `+` dopo un clic, due Sol legati. La sezione
*Modificare ciò che hai scritto* delle guide lo mostra.

**Test.** `tests/note_input.rs` ne aggiunge quattro: Elimina (un accordo, una nota di un accordo, la
pausa letta, l'annullamento che seleziona ciò che è tornato), cifre e punti fuori dall'inserimento
note con il doppio punto dalla sua azione, `+` dentro e fuori dall'inserimento note con il rifiuto
letto, e il segno di modifica dopo annulla e ripristina. Il test dell'annullamento ora controlla il
nuovo posto del cursore.

#### Le voci nella finestra (`window`, `notation`, F2.22c2a)

**Che cosa vede l'utente** (precisazioni M1–M7 dell'ADR-0066). Nell'inserimento note
**Ctrl+Alt+1** … **Ctrl+Alt+4** (⌘⌥ su macOS, i tasti di MuseScore) scelgono la voce in cui si
scrive, e il lettore di schermo dice «Voce 2». Il punto d'inserimento tiene il suo posto nella
musica. Una voce che il rigo non ha ancora viene creata dalla prima nota scritta: le pause
riempiono i movimenti prima e il resto della battuta, i gambi della nuova voce vanno in giù. Una
piccola cifra dopo la durata sul punto d'inserimento mostra la voce quando non è la prima. **Canc**
su una pausa delle voci 2–4 la toglie e lascia un vuoto.

**Quattro azioni** (`actions.rs`): `voice_1` … `voice_4` (`notation.voice-1` …), Primario+Alt e la
cifra, nel contesto della notazione, attive solo nell'inserimento note, non ripetibili. La cifra è
riconosciuta dal suo tasto nella fila dei numeri, così Alt Gr+2 (Windows legge Ctrl+Alt come il tasto Alt Gr), che su una
tastiera tedesca scrive «²», sceglie comunque la voce 2: il test
`altgr_digits_still_choose_the_voice` preme proprio quello.

**Una voce ancora da creare** (`note_input.rs`). `PendingVoice { staff, rank }` è stato della
vista come il punto d'inserimento. `choose_voice` sposta il punto d'inserimento in una voce che il
rigo ha (`Caret::in_voice`), oppure lo lascia dov'è e ricorda la scelta. Ogni inserimento, lettere,
pause e `+`, ora gira come una sola transazione attraverso `entry_caret`, che crea la voce quando
ce n'è una in attesa e restituisce il punto d'inserimento dentro di essa:

```rust
let ran = self.run_transaction(list, |tx| {
    entered = entry_caret(tx, caret, pending)?;
    tx.execute(&Command::Overwrite(NewEvent {
        at: entered.placement(),
        body,
    }))
});
```

`after_entry` poi seleziona l'evento inserito e sposta il punto d'inserimento dopo di esso, nella
nuova voce. La scelta viene lasciata cadere ogni volta che il punto d'inserimento riparte
(inserimento note attivato, un clic, un annulla che ha tolto la sua voce, un nuovo documento).

**Che cosa si disegna e si dice.** `CaretMark` guadagna `voice`, il numero disegnato dopo la durata
con una cifra dei gruppi irregolari di Bravura quando non è 1. Senza un evento della sua voce al
punto d'inserimento (una voce inserita a metà battuta), la linea ora sta prima degli eventi delle
altre voci del rigo che cominciano lì (`staff_events_at`), invece che a una frazione della
battuta. Anche `reading::note_input` riceve la voce: `InputNews::Voice` dice «Voce 2», e attivare
l'inserimento note in una voce diversa dalla prima dice «Inserimento note, voce 2, semiminima».

**Canc** lascia una pausa della voce 1, e di un gruppo irregolare, ma toglie una pausa delle voci
2–4 (`voice_rank` > 0) con un semplice `DeleteEvent`.

**Testi.** `action-notation-voice-1` … `4`, `score-note-input-on-voice`, `score-note-input-voice`
nelle sei lingue (glossario `voice_actions`, sul modello di «Use voice 1» di MuseScore).

**Costo.** Benchmark `voice_entry` (`notation_view`): la prima lettera scritta nella prima voce
che il primo rigo non ha ancora (la 2 o la 3 dei punteggi di riferimento), dal tasto al fotogramma registrato, con la voce creata nella stessa transazione: circa 3,3 milioni di
istruzioni sulla partitura normale e 8,4 milioni su quella pesante (circa 2,1 e 5,3 ms sul portatile di
riferimento), il 2 % in più di una lettera in una voce esistente (`note_entry`), dentro i 16 ms di un
nuovo layout. Gli altri benchmark si sono mossi meno dell'1 %.

**Screenshot.** `score-window-voices`: N, 6, Ctrl+Alt+2, B, G dopo un clic (minime sotto le crome della prima
voce: semiminime vicine all'accordo cliccato finivano in mezzo a esse), una seconda voce con i
gambi in giù e il piccolo 2 sul punto d'inserimento. La sezione *Scrivere a più voci* delle guide
lo mostra.

**Test.** `tests/note_input.rs` ne aggiunge tre: la scelta della voce 2, la sua creazione con la
prima lettera e un solo annulla, il ritorno alla voce 1 nello stesso punto; Canc su una pausa della
voce 2; AltGr+2. I test della tastiera contano 69 azioni. `caret.rs` controlla la cifra dopo la
durata.

#### Le direzioni dei gambi nella finestra (`window`, `notation`, F2.22c2b)

Due azioni del menu Formato (`actions.rs`; il menu Modifica fino a F2.22d1): **X**, `notation.flip-stem` (*Inverti direzione*), e `notation.auto-stem` (*Direzione automatica dei gambi*, senza tasto predefinito).
Entrambe sono attive solo quando la selezione ha note (`has_notes`: una pausa non ne ha), ed
entrambe funzionano dentro e fuori dall'inserimento note, dove la selezione è l'accordo appena
scritto.

`note_input.rs` le trasforma in `InputStep::FlipStem` e `InputStep::AutoStem`.
`selected_chords` raccoglie l'accordo di ogni nota selezionata, una volta sola (un intervallo dà
tutti i suoi accordi). `flip_stems` chiede alla vista della notazione `drawn_stems`, poi divide gli
accordi fra quelli disegnati in su (forzati in giù) e quelli disegnati in giù (forzati in su): al
più due `SetStem` in un solo `run_transaction`, quindi un solo passo di annullamento.
`automatic_stems` è un solo `SetStem` con `None`.

**Che cosa sente il lettore di schermo.** Dopo la modifica la finestra dice una frase breve,
`reading::stems(StemNews, …)`: «Gambo in su» / «Gambi in giù» (plurale secondo il numero), «Gambi
invertiti» quando alcuni sono andati da una parte e alcuni dall'altra, «Gambi automatici».
Sostituisce la lettura della selezione, che sembrerebbe dire che non è successo nulla; la lettura
della nota non nomina il suo gambo (scelta N5).

**Costo.** Benchmark `stem_flip` (`notation_view`): una X sul primo accordo selezionato, la
direzione disegnata chiesta (una cella ricalcolata), il comando, la cella reincisa, la frase, il
layout: circa 2,2 M istruzioni sulla partitura di riferimento normale, 6,1 M su quella pesante (il
budget di un fotogramma è circa 24 M). Test
`x_flips_the_stems_and_the_automatic_direction_removes_the_choice` (`tests/note_input.rs`): X
nell'inserimento note, ancora X, annulla, una selezione mista, la direzione automatica dal menu,
le azioni disattivate su una pausa. Screenshot `score-window-stems`.

#### I gruppi irregolari nella finestra (`window`, `notation`, F2.22c2c2)

Otto azioni (`actions.rs`), da `notation.tuplet-2` a `notation.tuplet-9`, su **Primario+2…9**
(Ctrl, ⌘ su macOS), i tasti e i rapporti di MuseScore (2:3, 3:2, 4:3, 5:4, 6:4, 7:4, 8:6, 9:8,
`tuplet_normal`). Come per le voci, la cifra si riconosce dal suo tasto della fila dei numeri,
quindi funziona anche con AZERTY. Non si ripetono tenendo premuto, nessuna voce di menu fino a F2.22d2a (ADR-0066
P10): le elenca l'editor delle scorciatoie. Attive nell'inserimento note, con eventi selezionati o
con un intervallo.

`note_input.rs` le trasforma in `InputStep::Tuplet(n)`:

- **Nell'inserimento note** (`tuplet_at_caret`, P4): un `OverwriteTuplet` della durata corrente al
  cursore, in una sola transazione con una voce ancora da creare; poi la prima pausa del gruppo è
  selezionata e il cursore la segue, così la lettera successiva scrive la prima nota.
- **Fuori dall'inserimento note** (`tuplets_on_selection`, P5, T1–T5): gli accordi e le pause
  selezionati più `Selection::range_events` per un intervallo, ordinati per posizione; un
  `OverwriteTuplet` con `keep` per evento, tutti in una sola transazione. Un comando rifiutato è
  atomico e viene saltato; un evento che un gruppo precedente ha sovrascritto non c'è più e viene
  saltato; solo quando non si è creato nulla si rifiuta il tutto, dicendo il primo motivo. Dopo, il
  primo membro del primo gruppo è selezionato e la durata dell'inserimento note diventa la sua
  unità.

```rust
// One transaction: each target its own atomic command; the refused ones are skipped.
match tx.execute(&Command::OverwriteTuplet { at, tuplet, keep: Some(id) }) {
    Ok(()) => first = first.or(Some((id, unit))),
    Err(error) => refusal = refusal.or(Some(error)),
}
```

**Canc** (T6): una pausa selezionata di un gruppo per cui `holds_only_rests` risponde sì (chiesto
prima delle modifiche) manda `ClearTuplet` per il suo gruppo, una volta; il primo Canc trasforma gli
accordi in pause, il secondo toglie il gruppo. Dopo, l'evento che ora copre quel punto è selezionato
e letto.

**Che cosa sente il lettore di schermo.** La nuova selezione, che dice già «terzina»; due rifiuti
nuovi, `score-refused-tuplet-barline` («Un gruppo irregolare non può attraversare la stanghetta») e
`score-refused-tuplet-depth` («Non si possono annidare altri gruppi irregolari»); una pausa di
battuta intera riceve «Non è possibile qui». Nomi e rifiuti nelle sei lingue (glossario
`tuplet_names`, dai cataloghi di MuseScore; l'italiano *Ottina*, *Novina* e il francese *Nonolet*
scelti dal proprietario).

**Costo.** Benchmark (`notation_view`): `tuplet_step`, Primario+3 nell'inserimento note, circa 3,5 M
istruzioni sulla partitura normale e 9,1 M su quella pesante; `clear_tuplet_step`, Canc su una
terzina di pause, circa 3,4 M e 9,4 M (il budget di un fotogramma è circa 24 M).

**Test.** `tests/note_input.rs` ne aggiunge cinque: una terzina al cursore riempita da tre lettere e
annullata, il rifiuto alla stanghetta; un Re selezionato tenuto come primo membro, poi i due Canc;
un intervallo (un gruppo creato, gli altri saltati, un solo passo di annullamento); una pausa di
battuta intera rifiutata; AZERTY. Screenshot `score-window-tuplet`.

#### Voci, battute vuote e interruzioni nella finestra (`window`, `notation`, F2.22d1)

Il lato finestra di F2.22d1 (ADR-0066 U1–U10), in `note_input.rs`:

- **`move_to_voice`**: Primario+Alt+1–4 fuori dall'inserimento note. Un `MoveToVoice` per unità in
  una sola transazione; quelle rifiutate restano dove sono. `select_moved` tiene la selezione,
  sostituendo un accordo che si è unito a un altro con quell'altro.
- **`clear_range`**: Canc con un intervallo selezionato manda `ClearBars`; l'intervallo resta
  selezionato.
- **`toggle_break`**: un'interruzione di sistema o di pagina dopo la selezione. Se ogni posto ha già
  un'interruzione di quel tipo si tolgono, altrimenti la ricevono tutti:

```rust
let present = bars.iter().all(|&bar| {
    document.breaks().iter().any(|b| b.bar() == bar && b.kind() == kind)
});
let wanted = (!present).then_some(kind);
```

**Invio è un tasto fisso** (ADR-0048 AM8): il registro lo rifiuta come scorciatoia. Perciò lo prende
la colonna delle pagine, come prende ↑ e ↓ (`notation/widgets.rs`), solo con qualcosa di selezionato,
e manda `WindowMessage::ScoreBreak`; un tasto tenuto premuto viene assorbito, altrimenti metterebbe e
toglierebbe l'interruzione di continuo. L'azione `notation.system-break` fa lo stesso dal menu, senza
tasto predefinito; `notation.page-break` ha Primario+Invio, che è una scorciatoia normale.

**Il menu Formato** (`actions::menu_bar`, U9) sta fra Vista e Aiuto con le due interruzioni e le due
azioni dei gambi, spostate da Modifica. I loro identificatori non cambiano, quindi le scorciatoie
salvate restano valide. In tutto 81 azioni.

**Che cosa sente il lettore di schermo** (`reading.rs`): «Spostato nella voce 2», con «2 note non
avevano spazio» quando alcune sono rimaste; «In quella voce c'è già un'altra nota»; «Battute
svuotate»; «Interruzione di sistema aggiunta», «Interruzione di pagina aggiunta», «Interruzione
rimossa». Sulla partitura non c'è ancora un segno (U10), quindi la frase conta. Sei lingue, glossario
`menu_format`, `layout_breaks`, `clear_measures`.

**Costo.** Benchmark (`notation_view`), istruzioni sulla partitura normale e su quella pesante:
`move_voice_step` 2,21 M / 6,60 M, `clear_range_step` 5,31 M / 7,68 M, `break_step` 3,69 M / 12,28 M (il budget di un fotogramma è
circa 24 M). `move_voice_step` preme Primario+Alt+3, non 2: nella partitura pesante la voce 2 è già
occupata in quel punto, quindi la prima versione misurava un rifiuto. La sua preparazione ora prova
lo spostamento su una seconda finestra e controlla che sia stato registrato un passo di annullamento.

**Un costo quadratico trovato da `break_step`.** All'inizio costava 83 M sulla partitura pesante,
oltre il budget: l'85 % era `DisplayList::remove`. Quando le pagine cambiano,
`NotationView::remove_pages` toglie tutti i widget, e ogni rimozione spostava di un posto tutti i
segmenti successivi. Ora `remove_pages` e `Ui::remove_slot` vanno dall'ultimo al primo, così dopo non
resta quasi nulla da spostare; ci guadagna ogni modifica che cambia le pagine.

**Test.** `tests/note_input.rs` ne aggiunge cinque con tasti veri: una nota alla voce 2 e ritorno, le
note senza spazio contate, un accordo che si unisce a un altro, un intervallo svuotato, Invio e
Primario+Invio. Screenshot `score-window-moved` e `score-window-break`.

#### Il menu Aggiungi, le linee di ottava e Canc sugli oggetti (`window`, `actions`, F2.22d2a)

Il lato finestra di F2.22d2a (ADR-0066 V1–V8).

**Il menu Aggiungi** (`actions::menu_bar`, V1) sta fra Vista e Formato, con due sottomenu: *Gruppi
irregolari* (le otto azioni di Primario+2…9, poi *Trasforma in note normali*) e *Linee di ottava* (8va
alta, 8va bassa, 15ma alta, 15ma bassa). I nomi dei sottomenu sono gli ultimi due di `TITLES`, dopo i
sei titoli della barra. Le cinque azioni nuove non hanno un tasto predefinito; in tutto le azioni sono
86. `action_texts` legge anche le lettere dei gruppi irregolari, ora che sono voci di menu, e il test
delle lettere controlla i sottomenu.

In `note_input.rs`:

- **`add_ottava`** prepara le linee con `ottava_spans` e `add_ottava_commands` del modello, poi le
  esegue in una transazione: un solo passo di annulla, e una sola sovrapposizione le rifiuta tutte.
- **`plain_values`** manda un `PlainValues` per serie; una serie rifiutata resta mentre le altre cambiano.
- **`delete`** toglie anche gli oggetti disegnati selezionati (`delete_object`), prima delle note, così
  una legatura c'è ancora quando arriva il suo turno:

```rust
match document.object(raw) {
    Some(ObjectRef::Ottava(id)) => commands.extend(remove_ottava_commands(document, id)?),
    Some(name) if removable(name) => commands.push(Command::RemoveMark(name)),
    _ => {}
}
```

`removable` elenca i tipi: linee di ottava, legature di portamento, dinamiche, forcelle, cambi di
chiave e di armatura, armature proprie di uno strumento. Una stanghetta o una parentesi resta, e su di
essa Canc è disabilitato.

**Cosa sente il lettore di schermo**: «Linea di ottava aggiunta», «Gruppo irregolare trasformato in note
normali», «Oggetto eliminato»; i rifiuti «Qui c'è già una linea di ottava» e «Una nota legata uscirebbe
dalla linea di ottava». Sei lingue, glossario `menu_add`, `plain_values`, `ottava_actions`,
`objects_deleted`.

**Costo.** Benchmark (`notation_view`), istruzioni sulla partitura normale e su quella pesante:
`ottava_step` 4,34 M e 15,67 M (un intervallo di due battute su ogni rigo), `plain_values_step` 2,45 M e
7,42 M; la chiusura del menu è compresa.

**Test.** `tests/note_input.rs` ne aggiunge tre, dal menu con tasti veri: una linea aggiunta, rifiutata
la seconda volta e cancellata; una terzina creata e trasformata in note normali; Canc su una legatura,
una dinamica, un cambio di armatura e uno di chiave, non su una stanghetta. Su macOS,
dove i menu sono del sistema, eseguono l'azione della voce invece delle sue lettere. `tests/window.rs` conta i
sei titoli della barra dentro la nostra barra del titolo. Screenshot `score-window-ottava`.

#### La finestra dell'armatura e la ritrascrittura (`key_dialog`, `window`, F2.22d2b)

Il lato finestra di F2.22d2b (ADR-0066 Q1–Q9).

**Una domanda con dei controlli.** Finora le finestre di dialogo erano domande con soli pulsanti, oppure le
grandi Preferenze senza *OK*. `Ui::open_form` (`ui/dialogs.rs`) apre una domanda con una colonna vuota fra i
testi e i pulsanti, che l'applicazione riempie; condivide tutto il codice con `open_dialog`
(`open_question`). Invio in un controllo che non lo usa preme *OK*, Esc annulla.

```rust
let (panel, content) = ui.open_form(spec, list)?;
let keys = ui.add(content, ListBox::new(names, row, message).details(accidentals), props)?;
ui.set_focus(Some(keys), list)?;
```

**`src/key_dialog.rs`.** `KeyDialog` tiene la battuta, la scelta con cui si è aperta e la scelta di adesso. Il
modo è un `RadioGroup`, le quindici tonalità una `ListBox` con il numero di alterazioni come dettaglio di
ogni riga; i nomi vengono dagli stessi messaggi che il lettore di schermo usa per un'armatura sulla
partitura (`key_name` e `key_accidentals` in `reading.rs`, tolti da `objects.rs`). Cambiare il modo rinomina
le righe e tiene quella scelta. `answer` è `None` quando la scelta è quella con cui si è aperta, così un *OK*
premuto subito non trasforma mai una tonalità dorica in maggiore (Q3).

**In `note_input.rs`**, `open_key_dialog`, `key_message` e `respell`; `run_commands` esegue un elenco preparato
in una transazione, anche per le linee di ottava. Le due azioni, `notation.key-signature` nel menu Aggiungi
e `notation.respell` nel menu Modifica, non hanno un tasto predefinito; in tutto le azioni sono 88.
`input_step` è stata divisa (`single_step`).

**Cosa sente il lettore di schermo**: «armatura di chiave, Re maggiore, 2 diesis» dopo *OK*; «3 note
riscritte», oppure «Le note sono già scritte secondo l'armatura», e allora nessun passo di annulla. Sei
lingue, glossario `respell`, `key_dialog`.

**Costo.** Benchmark (`notation_view`), istruzioni sulla partitura normale e su quella pesante: `key_step`
57,12 M e 1737 M (la tonalità di tutta la partitura: ogni battuta è incisa di nuovo), `respell_step`
2,83 M e 17,09 M. Il primo cresce con la partitura, circa 58.000 istruzioni per battuta e rigo: la partitura di
riferimento (100 battute × 10 righi) resta nel budget di 50 ms, circa 75 M; quella pesante (1.000 battute
× 30 righi, trenta volte le celle) richiede circa un secondo. Il profilo non mostra sprechi, solo
incisione; farla in secondo piano, o solo per i sistemi in vista, sarebbe una decisione di progetto ancora
da prendere.

**Test.** `tests/note_input.rs` ne aggiunge due: la finestra con tasti veri (*OK* subito, Esc, una tonalità
aggiunta, rinominata in minore, tolta, quella iniziale), la ritrascrittura e le sue due frasi;
`tests/dialogs.rs` di `ui` ne aggiunge uno per la domanda con controlli. Screenshot `key-dialog`.

#### Ripeti la battuta precedente, disegnata e letta (`cell`, `engraver`, `window`, F2.22d3)

**Il disegno.** Una cella senza eventi chiede se è sotto un segno di una battuta; la cella normale non paga
niente.

```rust
if events.is_empty() && under_one_bar_repeat(doc, staff, bar) {
    engrave_bar_repeat(&mut cell);
}
```

Il segno (`repeat1Bar` di Bravura) è centrato nella battuta come una pausa di battuta intera. Il suo elemento
non ha un bersaglio, quindi un clic trova la battuta sul suo rigo, ed è così che un segno si seleziona. I
segni di due e quattro battute sono arrivati con F2.22g (sotto).

**L'aggiornamento.** Una serie che solo cresce o si accorcia non cambia eventi, quindi le celle cambiate non
dicono quali battute hanno preso o perso il segno. L'`Engraver` ricorda dov'era ogni serie (`repeat_index`) e
incide di nuovo le sue battute di prima e di adesso. Modificare la battuta ripetuta incide solo quella: i
segni restano uguali.

**Nella finestra**, `repeat_bars` (`note_input.rs`) esegue un `RepeatBars` per ogni gruppo di battute
selezionate in una transazione, poi seleziona le battute che hanno ricevuto il segno, perché le note
selezionate prima non ci sono più. L'azione è `notation.repeat-bar`, nel menu Aggiungi, senza tasto
predefinito; in tutto le azioni sono 89.

**Cosa sente il lettore di schermo**: su un segno, «ripetizione di battuta, ripete la battuta 1, battuta 2,
Pianoforte»; dopo più segni, «3 ripetizioni di battuta aggiunte»; dopo Canc, «2 ripetizioni di battuta
tolte»; e una frase per ogni rifiuto. Sei lingue, glossario `bar_repeat`.

**Costo.** Benchmark `repeat_bar_step` (`notation_view`): 7,88 M di istruzioni sulla partitura normale e 82,60 M
su quella pesante.

**Test.** L'oracolo dell'incisione mette e svuota segni a caso e confronta la pagina aggiornata con una nuova;
`tests/note_input.rs` ne aggiunge uno con tasti veri. Screenshot `score-window-repeat`.

#### I segni di due e quattro battute, disegnati e letti (`repeat_sign`, `breaking`, `window`, F2.22g)

**Il disegno.** Questi segni stanno sulla stanghetta centrale delle loro battute, fra due celle. Una cella
quindi non disegna niente e dice solo quale battuta di quale segno è; la riga, che sa dove sono le stanghette,
disegna il segno e il suo numero (`repeat_sign::draw_row`).

```rust
pub struct RepeatPart {
    pub span: BarRepeatSpan, // two or four bars
    pub part: u8,            // the bar's place in the sign, from 0
}
```

Dove su quella stanghetta cambia una chiave, un'armatura o un metro, il segno sta alla sua sinistra. Se
un'interruzione di un file taglia il segno, è disegnato intero prima della fine del primo sistema. Due glifi di
Bravura in più: `repeat2Bars` e `repeat4Bars`.

**Un solo sistema.** In `breaking.rs`, `held` elenca le battute che devono restare con quella prima, e un
sistema che finisce lì costa `SPLIT_COST` (5 000) in più: meno di una battuta più larga della riga, così una
pagina stretta ha comunque le sue interruzioni. Quando un segno arriva o se ne va, `follow_held` confronta la
lista vecchia e la nuova, e solo le battute diverse spostano le interruzioni.

**Nella finestra**, il sottomenu *Aggiungi → Ripetizioni di battuta* contiene i tre comandi:
`notation.repeat-bar`, `notation.repeat-two-bars` e `notation.repeat-four-bars`, senza tasti predefiniti; in
tutto le azioni sono 109. `InputStep::RepeatBars` porta con sé lo `span`. I rifiuti dicono quante battute occupa
il segno, che un altro segno è di mezzo, o che un'interruzione non può stare dentro un segno.

**Cosa sente il lettore di schermo**: «ripetizione di due battute, ripete le battute 1 e 2, battute 3 e 4,
Pianoforte» (`score-reading-bars` per le coppie e i gruppi di quattro). Sei lingue, glossario `bar_repeat`.

**Costo.** Benchmark `repeat_two_bars_step` (`notation_view`): 7,68 M di istruzioni sulla partitura normale e 98,33 M
su quella pesante.

**Test.** L'oracolo dell'incisione mette segni dei tre tipi; `tests/systems.rs` (+4) controlla il posto del
segno, che nessun sistema lo tagli, che dopo una modifica le interruzioni siano quelle di una divisione nuova,
e un file con un'interruzione dentro; il test di ottimalità conta il nuovo costo; `tests/note_input.rs` (+1)
usa tasti veri. Screenshot `score-window-repeat-two`.

#### Battute inserite ed eliminate dalla finestra (`bars_dialog`, `window`, F2.22b1)

Quattro azioni, tutte del contesto della partitura: `notation.insert-bar` (Ins), `notation.insert-bars`
(Primario+Ins), `notation.append-bar` (Primario+B) e `notation.delete-bars` (Primario+Canc e Primario+Backspace).
In tutto le azioni erano allora 113. Le prime tre stanno nel sottomenu *Aggiungi → Battute*, l'ultima in *Modifica*.

**`src/bars_dialog.rs`** chiede quante battute e dove. Si apre su 1, selezionato. «Prima» e «dopo la selezione»
ci sono solo se c'è una selezione. I posti sono un elenco (`ListBox`) e non una riga di pulsanti, perché quattro
frasi non ci stanno affiancate. Il dialogo è `checked`: con un numero che non va da 1 a 999 resta aperto e dice
perché.

**In `note_input.rs`**, `add_bars` esegue un `AddBars` e lascia la selezione dov'era: un secondo Ins aggiunge
un'altra battuta nello stesso posto. `delete_bars` elimina su tutti i righi e poi seleziona la battuta che ha preso
il posto della prima, o l'ultima rimasta:

```rust
if let Some(bar) = bars.id_at(first).or_else(|| bars.ids().last().copied()) {
    self.selection.select_bar(BarCell { staff, bar });
}
```

Così la tastiera è sempre da qualche parte, e l'inserimento note continua lì. Il numero di battute è detto e
mostrato (`say_and_show`): quelle all'inizio o alla fine possono essere fuori vista. Nell'inserimento note senza
niente di selezionato vale la battuta della linea blu (`bars_selection`).

**Costo.** Benchmark `insert_bar_step` e `delete_bars_step` (`notation_view`): 6,33 e 7,29 M di istruzioni
sulla partitura normale, 83,15 e 95,07 M su quella pesante.

**La pagina bianca** (prova a mano del proprietario). Dopo un'eliminazione la vista restava vuota fino
all'annullamento. L'errore era in `breaking.rs` (`notation-layout`): `follow_bars` scarta i sistemi dal punto in
cui le battute cambiano, e `apply` li rifaceva solo se una battuta vicina aveva cambiato misura. Fra battute tutte
uguali non succede. Ora la battuta in quel punto e quella prima contano sempre come cambiate. `tests/systems.rs`
controlla che ogni battuta stia su un sistema, cosa che prima non faceva, e toglie battute da una partitura
uniforme.

**Test.** `tests/note_input.rs` (+8, con le battute disegnate dopo ogni eliminazione) con tasti veri: Ins, Primario+B, il dialogo con un numero sbagliato e uno
giusto, l'eliminazione, le ultime battute e tutte le battute, l'inserimento note dopo un'eliminazione, il rifiuto
nella ripetizione. Screenshot `bars-dialog` e `score-window-bars`. Sei lingue, glossario `insert_bars`.

#### L'indicazione metrica e i movimenti (`meter_dialog`, `window::meter`, F2.22b2)

Due azioni nel menu *Aggiungi*: `notation.time-signature` (Maiusc+M) e `notation.group-beats` (senza tasto). In
tutto le azioni sono 115.

**`src/meter_dialog.rs`** contiene le due finestre. *Indicazione metrica…* ha a sinistra i metri comuni; a destra un
campo per il metro, un campo e un elenco per il raggruppamento, e *Mantieni il contenuto delle battute*. *Raggruppa i
movimenti…* ha solo il raggruppamento. I campi contengono la risposta e gli elenchi ci scrivono dentro, quindi ciò
che succederà si legge sempre come testo. Un testo che nessuna riga dice riceve una riga sua, portata in vista.

**Per un metro misto bisogna chiedere** (AH6). Per 7/8 la prima riga dice *Scegli un raggruppamento* e *OK* è spento,
con una riga che dice che cosa manca. `ui` non sapeva farlo, e ora c'è un modo:

```rust
self.ui.set_default_enabled(panel, answer.is_some())?; // the button and Enter together
```

Esc e *Annulla* funzionano sempre.

**C e C tagliato** (F2.22b4, AI3). Le loro righe dicono "4/4, tempo ordinario" e "2/2, tempo tagliato", perché il segno da
solo non direbbe nulla a un lettore di schermo; il campo contiene `C` o `C|`. Da 4/4 a C il raggruppamento resta nel suo
campo: è lo stesso metro. La finestra ricorda di quale metro è il raggruppamento (`counted`, l'ultimo testo che era un
metro), quindi svuotare il campo e scrivere C, o di nuovo gli stessi numeri, non lo fa perdere. Il lettore poi dice "indicazione metrica tempo ordinario, 4/4", il nome e i numeri.

**`src/window/meter.rs`** apre le finestre ed esegue i comandi. Dopo una riscrittura le battute selezionate possono non
esserci più: allora si seleziona la battuta del cambio, e l'inserimento note prosegue lì. Il nuovo metro viene letto; il
numero di battute raggruppate viene anche mostrato, perché senza note brevi sulla pagina non cambia niente.

**Sulla pagina** (AH9). Un clic seleziona un'indicazione metrica e il lettore di schermo dice "indicazione metrica 3/4,
battuta 5". Un doppio clic manda `WindowMessage::OpenObject` dopo il clic: la vista non sa che cosa sia l'oggetto, la
finestra sì. Canc toglie quelle selezionate dall'ultima alla prima, così nessuna battuta viene scritta due volte. La
prima resta, e il motivo viene detto e mostrato.

**Costo.** Benchmark `meter_step` (`notation_view`): 72,55 M di istruzioni sulla partitura normale, 285,07 M su quella
pesante. È un comando raro che cambia tutto fino all'indicazione metrica successiva (ADR-0026 R11). A circa 1,5
istruzioni per nanosecondo la partitura normale richiede circa 48 ms, appena entro i 50 ms dall'input al fotogramma.

**Test.** `tests/meters.rs` (7) con tasti e clic veri: un metro scritto, il raggruppamento chiesto, un'indicazione
metrica cliccata, con doppio clic ed eliminata, il contenuto mantenuto, i movimenti battuta per battuta, la riga in
vista, C e C tagliato (`common_and_cut_time`: il segno disegnato, il raggruppamento mantenuto dopo aver svuotato il
campo, la frase letta, e la riga scelta come l'elenco la dice a un lettore di schermo, che sente solo quella). `ui` +1 per il pulsante. Schermate `meter-dialog`, `score-window-meter` e `score-window-cut-time`. Sei lingue, glossario `group_beats` e `common_time`.

#### Le proprietà di una battuta e il suo + o − (`bar_dialog`, `window::meter`, `notation::widgets`, F2.22b3)

`notation.bar-properties`, nel menu *Formato*, non ha un tasto; in tutto le azioni sono 116.

**`src/bar_dialog.rs`** riguarda la prima battuta selezionata. Il tipo e la durata si seguono: *Normale* scrive la durata
del metro, un'altra durata scritta in una battuta normale la rende *Incompleta o più lunga*, e *In levare* propone
un'unità del metro. Sulla prima battuta attiva anche *Escludi dal conteggio delle battute* (AH12); se l'utente non ha
toccato la casella, un altro tipo la spegne di nuovo, anche quando la battuta era già un levare non contato all'apertura
della finestra (F2.22b5). Una riga dice che cosa non va, e intanto *OK* è spento.

**Il + e il −** (AH14) li disegna il widget del sistema e non l'incisore, quindi esistono solo sullo schermo. Hanno il
colore del cursore, `ink-selected`, perché non sono musica. Lo screen reader dice la stessa cosa di una singola battuta
selezionata: «più corta della sua indicazione metrica».

**Test.** `tests/meters.rs` (+5) con tasti veri: un levare e ritorno, la casella, durate e numeri giusti e sbagliati, i
numeri dopo l'inserimento di una battuta. Screenshot `bar-dialog` e `score-window-pickup`. Sei lingue, glossario
`bar_properties` e `pickup`.

#### Perché un comando non ha fatto niente (`toast`, `window`, F2.22h)

Un comando rifiutato non cambia niente, e fino a questo passo solo un lettore di schermo sentiva il perché.
Ora un breve messaggio compare anche in basso sulla partitura (ADR-0066 W1–W8).

**Nell'interfaccia** (`crates/ui/src/widget/ui/toast.rs`):

```rust
self.ui.show_toast(text, self.score_area);   // five seconds, or until hide_toast
```

Il riquadro è il widget del suggerimento con un altro aspetto (`Look` in `tooltip.rs`): più largo, testo più
grande, un bordo nel colore `warning`. Ha una radice sua e lo strato della lista di disegno subito sopra
l'interfaccia principale, quindi menu e dialoghi lo coprono. La ricerca di che cosa sta sotto il puntatore
non parte mai da lui, quindi i clic arrivano alla partitura; non prende né il focus né i tasti; resta fuori
dall'albero di accessibilità, perché il nodo vivo della partitura dice già le stesse parole. Un messaggio
nuovo sostituisce il vecchio e il tempo riparte. La finestra dorme finché il tempo non è finito
(`Ui::next_wakeup`), quindi non c'è nessun controllo periodico.

**Nella finestra** (`note_input.rs`) tutti i rifiuti passavano già da una sola funzione:

```rust
fn say_refusal(&mut self, error: &CommandError) {
    self.say_and_show(|localizer| reading::refusal(error, localizer));
}
```

`say_and_show` serve anche a due comandi che riescono senza che si veda niente: riscrivere note che seguono
già la tonalità, e un'interruzione dove un sistema o una pagina finivano comunque. Il secondo caso si trova
confrontando `NotationView::arrangement` (le battute di ogni sistema, i sistemi di ogni pagina) prima e dopo.
Il messaggio è nascosto dalla modifica successiva (`follow_edit`) e quando si sposta la selezione o il
cursore: parlerebbe di una cosa passata.

**Un fotogramma alla fine del gruppo di eventi.** Scrivendo i test si è visto che ciò che un tasto cambiava
dopo il fotogramma della modifica, prima di tutto la selezione, era disegnato solo all'evento successivo: di
solito il rilascio del tasto, e mai dopo una scelta nel menu di sistema di macOS. Ora `score_inputs` finisce
con un fotogramma.

**Costo.** Benchmark `refusal_step` (`notation_view`): 0,17 M di istruzioni sulla partitura normale e 0,34 M su
quella pesante.

**Test.** `crates/ui/tests/popups.rs` (il tempo, la posizione, i clic che passano, nessun nodo, una finestra
stretta), `widgets_no_alloc.rs` (nessuna allocazione a regime), `crates/app/tests/note_input.rs` (tre, con
tasti veri). Screenshot `score-window-refusal`.

#### Taglia, copia, incolla e ripeti nella finestra (`window/clipboard`, F2C.01b)

La metà dell'ADR-0070 che sta nella finestra: quattro comandi, la musica che copiano, e ciò che si dice
all'utente. Le regole di che cosa si copia e si sovrascrive sono del modello ("Copiare e incollare la musica", più
sopra), quindi il modulo è breve.

```rust
match flow.project_mut().editor_mut().execute(&Command::Paste { at, fragment }) {
    Ok(change) => /* fragment.left_out(&change), at.pasted(document, &fragment), at.after(…) */,
    Err(error) => self.say_refusal(&error),
}
```

**I quattro comandi** (`crates/app/src/window/clipboard.rs`). Sono passi della stessa tabella degli altri comandi di
modifica (`InputStep`, `single_step`); con R le azioni sono 117 in tutto.

- `copy_music` ricava un `Fragment` dalla selezione e lo mette negli appunti.
- `cut_music` fa lo stesso, poi chiama `delete`, la funzione del tasto Canc. Se la copia è rifiutata non si elimina
  niente. Una legatura o una dinamica selezionata insieme alle note non è nella copia, quindi esce dalla selezione
  prima dell'eliminazione. Ora `delete` risponde se è stata eseguita, così un rifiuto non viene annunciato come taglio.
- `paste_music` cerca il posto: il cursore nell'inserimento note (nella voce scelta, anche se il rigo non ce l'ha
  ancora), altrimenti `PastePlace::at_selection`.
- `repeat_selection` (R) copia la selezione e la incolla alla sua stessa fine, senza toccare gli appunti.

**Tre domande al modello** (`crates/core-model/src/paste.rs`), perché solo il modello conosce stanghette e righi:
`PastePlace::at_selection` è l'**inizio** della selezione (precisazione di CP2: il cursore è l'ultimo oggetto
scelto, quindi selezionando da destra a sinistra si sarebbe incollato altrove); `after` è il posto dopo la musica
incollata, dove va il cursore e dove incolla R; `pasted` è quella musica come selezione, senza le pause scritte
attorno. `Fragment::left_out` conta i segni che hanno ceduto il posto a quelli già presenti.

**Dove sta la musica.** Negli appunti di sistema (sezione seguente). Un frammento non nomina nessun ID, quindi
sopravvive a qualunque modifica e all'apertura di un altro progetto.

**Che cosa si dice.** Il lettore di schermo sente "2 battute copiate" o "4 note e pause incollate". Sullo schermo
questo si vede, quindi lì si scrivono solo due cose: un rifiuto (otto frasi nuove in `reading::refusal`) e i segni
lasciati fuori. Il messaggio arriva dopo aver mostrato la selezione, perché una selezione che si sposta toglie il
messaggio precedente.

**Un difetto trovato strada facendo** (`crates/ui/src/widget/ui.rs`). Con una finestra di dialogo aperta valgono solo le
azioni di modifica, sul suo campo attivo. Con il fuoco su un *pulsante* arrivavano invece all'applicazione: Ctrl+Z
dietro la finestra *Informazioni* annullava nella partitura, e Ctrl+X l'avrebbe tagliata. Ora `invoke` si ferma lì.

**Costo.** Benchmark (`notation_view`), partitura normale e pesante: `paste_step` (quattro accordi e pause) 3,36 M / 8,85 M di
istruzioni, `repeat_selection_step` (due battute su tutti i righi, copiate e incollate) 7,42 M / 15,18 M; il budget di
un fotogramma è circa 24 M.

**Test.** `crates/app/tests/clipboard.rs` (nove, con tasti veri), altri due in `paste_tests.rs`. Screenshot
`score-window-paste`.

#### La musica negli appunti di sistema (`music_text`, `window/clipboard`, F2C.01c)

Ora la musica copiata passa da una finestra di Orchestra a un'altra, e da un progetto a un altro (ADR-0070 CP11,
AP1–AP10). Gli appunti di sistema portano solo testo, quindi un frammento diventa una riga di JSON.

```rust
let text = music_text::to_text(&fragment)?;      // {"orchestra_music":1,"length":"1/2","staves":…
ui.clipboard().write_text(&text)?;               // Copy
let fragment = music_text::from_text(&text)?;    // Paste: NotMusic, OtherVersion, TooLarge, Unreadable
```

**Il testo** (`crates/io/src/music_text.rs`). Comincia con il suo nome e la versione, così i primi byte dicono che
cos'è (`is_music`). Altezze, durate e nomi dei segni si scrivono come nel file di progetto, con lo stesso codice
(`project::codec`, e alcune funzioni di `project::convert` ora condivise). I record sono suoi: un progetto nomina
le sue parti con un ID, un frammento con il **posto**, quindi una legatura va a `[rigo, voce, evento, nota]`.

**Nessuna migrazione.** Gli appunti vivono minuti: un testo di un'altra versione è rifiutato. Il campione
`tests/golden/music-v1/range.json` deve uscire identico byte per byte, così nessuno può cambiare il formato, nemmeno
attraverso un nome condiviso col file di progetto, senza aumentare `MUSIC_TEXT_VERSION`.

**Un testo che viene da fuori.** Qualunque programma può scrivere negli appunti. La lettura è rigorosa e rifiuta più
di 64 MiB; che cosa debba essere un frammento per avere senso lo controlla il modello quando lo si incolla
(`BrokenFragment`). I test tagliano il campione a ogni carattere e cambiano lettere e numeri a caso: ciò che si
legge ancora viene incollato, ed è rifiutato oppure valido.

**Un posto solo** (`crates/app/src/window/clipboard.rs`). La finestra non tiene più la musica: `copied_music` la legge
dagli appunti quando l'utente incolla, mai prima, perché una lettura può aspettare un altro programma. Per questo
*Incolla* è attivo ogni volta che c'è un rigo, e `NoMusic` dice perché non c'era niente da incollare. Un Taglia che
gli appunti non accettano non elimina niente.

**Le caselle di testo** (`crates/ui`). `Ui::set_not_words` dà alle caselle un controllo per i testi che non devono
incollare; `EventCx::clipboard_words` lo applica. Senza, Ctrl+V nel nome di uno strumento ci avrebbe scritto tutta
la riga di codice. L'applicazione passa `music_text::is_music`, quindi `orchestra-ui` continua a non sapere niente
di musica.

**Costo.** Benchmark `music_to_text` e `music_from_text` (`orchestra-io`): 0,02 M di istruzioni ciascuno per un passaggio,
0,47 M e 0,48 M per due battute su dieci righi, 23 M e 25 M per tutta la partitura normale. Misurata a mano, tutta la
partitura pesante (10,7 MB di testo) si scrive in 0,10 s e si legge in 0,13 s.

**Test.** `crates/io/tests/music_text.rs` (sette), altri tre in `crates/app/tests/clipboard.rs` (due finestre con gli
stessi appunti, ogni rifiuto, appunti che non rispondono), uno in `crates/ui/tests/field.rs`. Gli appunti di sistema
veri si provano a mano, come per il testo (ADR-0047).

#### La finestra Strumenti e la partitura vuota (`instrument_dialog`, `notation`, F2.22e2)

Il lato finestra dell'ADR-0068 (precisazioni AA1–AA9). Con questo passo una partitura si può scrivere da *Nuovo*
fino in fondo senza uscire dal programma.

**Nell'interfaccia.** `Ui::open_large_form` (`ui/dialogs.rs`) è `open_form` con le dimensioni delle Preferenze;
le due condividono il codice dei pulsanti con ogni domanda (`add_dialog_buttons`). `ListBox` guadagna tre cose,
tutte facoltative:

```rust
ListBox::new(names, 0, selected)
    .details(keys)                    // "in B flat"
    .headings(families)               // (index of the first item, "Woodwinds")
    .on_activate(|_| WindowMessage::Instruments(InstrumentMessage::Add))
```

Un'intestazione occupa una riga ma non ha indice: le frecce e i clic non la scelgono mai, e un lettore di
schermo la sente dopo la voce ("Oboe, Woodwinds"). `on_activate` risponde al doppio clic e a Spazio, `on_remove`
a Canc. `Label::status` fa di un'etichetta una regione viva discreta: un lettore di schermo sente il testo che
cambia.

**Dove scorre un elenco lungo.** Scrivendo i test è emerso che Tab su un elenco più lungo della sua area tornava
alle prime righe e lasciava fuori vista quella selezionata, perché veniva portato in vista il widget intero.
`Widget::focus_part` permette a un widget di rispondere quale parte conta; l'elenco risponde la riga selezionata.
`Ui::bring_into_view` chiede lo stesso dall'applicazione, dopo che ha selezionato lei una riga.

**`src/instrument_dialog/plan.rs`.** `Plan` è l'elenco che la partitura avrà: voci che sono tracce del documento
e voci ancora da aggiungere, più le tracce da togliere. Non ha widget e non tocca mai il documento. `add` trova il
posto con `InstrumentKind::position_among` (la regola di `score_position`, ora su un elenco qualsiasi di tipi) e
`number` dà il nome agli strumenti nuovi di quel tipo: uno da solo non ha numero, più di uno sono numerati, e
accanto a uno già in partitura continuano dal suo numero. Si confronta solo lo stesso tipo, perché il francese
*Alto* è sia la viola sia una voce. `changes` risponde i comandi: prima le rimozioni, poi ogni strumento nuovo
alla sua posizione finale dall'alto in basso, così ciascuno finisce dove lo mostra l'elenco.

**`src/instrument_dialog.rs`** costruisce i due elenchi e li tiene aggiornati. La tonalità accanto a un nome si
legge dalla trasposizione del tipo (`key_message`), non da una seconda tabella.

**In `note_input.rs`**, *OK* esegue tutto in una transazione:

```rust
let changes = dialog.answer();        // None: nothing changed, no undo step
self.run_commands(&changes.commands, list);
self.after_instruments(changes.first_added, list);
```

`after_instruments` esce dall'inserimento note se il suo strumento non c'è più, seleziona la prima battuta del
primo strumento nuovo se non è selezionato niente, e porta il focus nella partitura. L'azione è
`notation.instruments`, prima nel menu Aggiungi, tasto I, sempre attiva; 90 azioni in tutto.

**La partitura vuota** (`src/notation/notice.rs`). Finché il documento non ha tracce, `NotationView` tiene un
piccolo pannello al centro dell'area della partitura con una frase e il pulsante. È figlio dell'area, non della
pagina, quindi non scorre; `follow_instruments` lo aggiunge o lo toglie a ogni modifica, annullamenti compresi. N
mostra la stessa frase, come un rifiuto.

**Costo.** Benchmark `instruments_step` (`notation_view`), *OK* con un violino in più: 52,85 M di istruzioni sulla
partitura normale e 1531 M su quella pesante. Come per una nuova armatura, si incide di nuovo tutto; lo giudica
F2.23.

**Test.** `tests/instruments.rs` (6, tasti e clic veri), i test di unità del piano e dei nomi nelle sei lingue,
`ui`: le intestazioni e il modulo grande. Schermate `empty-score` e `instruments-dialog` (la prima senza il fuoco nella partitura, come dopo *Nuovo*: l'anello del fuoco, su macOS, arriverebbe in cima alla finestra). Sei lingue, glossario
`instrument_names`, `instrument_families`, `instrument_keys`, `instruments_dialog`.

#### Cambiare i nomi di uno strumento (`names_dialog`, `instrument_dialog`, `hit`, F2.22e3b)

Il lato finestra dei nomi sulla partitura (ADR-0068 AC8–AC10, AD1–AD5, AE1–AE8).

**Le abbreviazioni** sono trenta messaggi per lingua, `instrument-violin-short = Vln.`: la chiave del nome con
`-short`. `kind_name(kind, localizer)` risponde tutti e due come `KindName`. Un test controlla nelle sei lingue
che non ne manchi nessuna, che non ce ne siano due uguali e che nessuna sia più lunga del suo nome. La tabella e
le fonti sono nell'ADR-0068 e nel glossario (`instrument_abbreviations`).

**Nell'interfaccia: una finestra controllata.** Finora il pulsante di una finestra la chiudeva sempre. Un modulo
con un campo che può essere vuoto deve poter restare aperto:

```rust
DialogSpec::new(DialogKind::Question, title, message)
    .button(ok, ButtonRole::Affirmative, confirmed)   // sends, does not close
    .button(cancel, ButtonRole::Cancel, cancelled)    // closes, as does Escape
    .checked()
```

L'applicazione chiama poi `Ui::close_dialog` quando accetta la risposta. *Annulla* ed Esc chiudono sempre, così
nessuno resta bloccato.

**`src/names_dialog.rs`.** `NamesDialog` ha due campi, *Suggerisci* (solo se il tipo dello strumento è noto) e
una riga viva per dire che cosa manca. `answer` toglie gli spazi alle due estremità; con un nome vuoto scrive
"Scrivi un nome.", rimette il focus sul nome e risponde `None`. `suggestion` scrive l'abbreviazione abituale con
il numero con cui finisce il nome: "Violino 2" dà "Vl. 2". `NamesTarget` dice di chi sono i nomi: una traccia
del documento, o una voce del piano della finestra *Strumenti…*.

**Dalla partitura.** `hit::name_at` risponde quale nome di strumento tocca un punto: il riquadro attorno a tutte
le lettere del nome, quindi contano anche gli spazi in mezzo. `SystemWidget` lo chiede solo alla seconda
pressione di un doppio clic, e allora manda `OpenNames` al posto di un clic. La finestra trova la traccia di
quel rigo, e *OK* esegue un solo `RenameInstrument`, o niente se i due nomi sono com'erano.

**Dalla finestra *Strumenti…*.** *Nomi…*, un doppio clic e Spazio a destra aprono la stessa finestra sopra
quella. `Plan::rename` cambia solo il piano; `changes` aggiunge un `RenameInstrument` per ogni strumento della
partitura che alla fine ha nomi diversi, tra le rimozioni e le aggiunte. Uno strumento nuovo a cui l'utente ha
dato un nome non si numera più; gli altri del suo tipo saltano il numero che usa, così non ce ne sono due
uguali, e si rinumerano attorno a lui, come dopo una rimozione.

**Che cosa si sente.** "1 strumento rinominato". Chiudere la finestra ridà il focus alla partitura, e il lettore
ripeterebbe il suo testo: `names_step` scarta quel messaggio.

**Costo.** Aprirla chiede una dozzina di messaggi brevi. Il cambio in sé è il benchmark `renaming` di
`notation-layout`. `name_at` legge gli elementi di una battuta, una volta per doppio clic.

**Test.** `tests/instruments.rs` (+2, tasti e clic veri), il piano (+3), `names_dialog` (1), `ui`: la finestra
controllata, `notation-layout`: un punto su un nome. Schermata `names-dialog`. Glossario
`instrument_abbreviations`, `instrument_names_dialog`.

#### Dinamiche e forcelle nella finestra (`dynamic_dialog`, `window`, F2.22f1)

Il menu *Aggiungi* ha due sottomenu nuovi, *Dinamiche* e *Forcelle*: 15 azioni in più, 105 in tutto. Solo tre
hanno un tasto: Primario+D, `<` e `>`, gli ultimi due riconosciuti dal carattere, perché il loro tasto cambia da
una tastiera all'altra.

**`src/dynamic_dialog.rs`** è una domanda con un campo di testo. Si apre sulla dinamica che verrebbe sostituita,
già selezionata. Una finestra di dialogo si chiude, con i suoi widget, prima che si legga la risposta: per
questo il campo manda ogni modifica, e il testo sta nel dialogo. `dynamic_message` lo aggiorna mentre si svuota
la coda dei messaggi, e fa della chiusura un passo in ordine con gli altri:

```rust
WindowMessage::Dynamic(message) => {
    inputs.extend(dynamic_message(&mut self.dynamic_dialog, message));
}
```

**`mark_selection`** è la strada comune di dinamiche e forcelle: prepara i comandi, li esegue in una transazione
e dice che cosa è successo (aggiunta o cambiata). Se il segno c'è già lo dice e lo mostra, come ogni comando
senza effetto (F2.22h). Le azioni sono attive su note, pause e intervalli, e sul segno stesso (`mark_states`);
`selection_kinds` lo cerca fra le dinamiche e le forcelle a ogni cambio di selezione, in tempo proporzionale agli
oggetti selezionati per il numero di quei segni.

**Costo.** Benchmark `dynamic_step` e `hairpin_step` (`notation_view`), su un intervallo di battute: `dynamic_step`
1,67 M di istruzioni sulla partitura normale e 5,63 M su quella pesante; `hairpin_step` 1,74 M e 7,24 M.

**Test.** Quattro test con tasti veri in `tests/note_input.rs`. Schermate `score-window-dynamics` e
`dynamic-dialog`. Sei lingue, glossario `dynamic_actions`.

#### Legature di portamento e J nella finestra (`window`, `notation`, F2.22f2)

Due azioni nuove, 107 in tutto: *Aggiungi → Legatura di portamento* (S) e *Modifica → Cambia grafia enarmonica*
(J). X, ora *Inverti direzione*, vale anche per le legature.

**S fuori dall'inserimento note** passa per `mark_selection`, come le dinamiche. **Nell'inserimento note**
`input_slur` ricorda in `open_slur` la nota su cui la legatura comincia; nel documento non entra niente finché la
seconda S non la chiude, in un passo di annullamento suo. `show_input`, da cui passa ogni modifica, la dimentica
quando non serve più:

```rust
self.open_slur = self.open_slur.filter(|&start| /* note input is on, the note is still there */);
```

**Il segno accanto al cursore** è una piccola curva sopra la durata (`CaretMark::slur`), disegnata con gli stessi
elementi delle legature della partitura. `CaretMark::new` riceve dalla finestra, oltre alla durata e alla voce, se una
legatura è aperta: quando cambia, il segno è diverso dal precedente e solo il sistema del cursore si ridisegna.

**X** deve sapere da che lato la legatura è disegnata, anche quando lo decide l'incisione. `ScoreState::slur_above`
lo legge dalla curva a schermo, invece di ricalcolare la regola: così la risposta è sempre quella che si vede.
Legature e gambi selezionati insieme si invertono in un solo passo.

**Costo.** Benchmark `slur_step` e `spelling_step` (`notation_view`), su un intervallo di battute: `slur_step` 2,48 M di istruzioni sulla partitura normale e
7,91 M su quella pesante; `spelling_step` 5,17 M e 21,78 M.

**Test.** Quattro test con tasti veri in `tests/note_input.rs`. Schermata `score-window-slur`. Sei lingue, glossario
`slur_actions` e `next_spelling`.

#### Gli screenshot

Il passo F2.05 (ADR-0041) disegna gli screenshot delle guide con le viste e il renderer del
programma stesso, senza finestra. Lavorano insieme tre pezzi.

**Un catalogo di scene.** `crates/app/src/screenshots.rs` elenca ogni screenshot in `SCENES`: un
nome in kebab case (il nome del file), una dimensione in pixel logici e una funzione che porta una
vista nello stato da mostrare, esattamente come farebbe una finestra: `layout` per la dimensione
della scena, poi eventuali eventi di input. Oggi c'è una sola scena, la finestra di prova con il
focus della tastiera sul suo primo controllo:

```rust
pub const SCENES: &[Scene] = &[Scene {
    name: "demo-window",
    width: 640.0,
    height: 370.0,
    record: Record::Plain(record_demo_window),
}];

fn record_demo_window(bounds: Rect, list: &mut DisplayList, context: &SceneContext) {
    let mut demo = Demo::new(&context.faces, &theme(), &context.app_name, &context.demo);
    demo.layout(bounds, list);
    demo.input(&InputEvent::Key { key: Key::Named(NamedKey::Tab), /* … */ }, list);
}
```

Da F2.12b1 `record` è un `Record`: le scene `Plain` (tutte tranne due) si disegnano con `theme()`; le scene `Themed` rispondono il tema con cui disegnarle. Servono alle scene dell'editor dei temi: i loro colori cambiano il tema stesso, che una finestra vera riceve come richiesta (`WindowRequest::SetTheme`) e che una scena senza finestra deve passare a `render`. Prima dicono anche alla finestra di prova che la metà mostrata è quella scura (`InputEvent::Appearance`), come fa una finestra quando si apre.

`render` disegna una scena con `CpuRenderer::render_to_image` a **scala 2** (una scena larga 640
pixel diventa di 1280, circa 200 dpi sulla larghezza del testo di una pagina A4) nella **metà scura
di Studio**, impostata in modo esplicito e mai letta dal sistema (scelta del proprietario; modifica
ADR-0014 §7 e ADR-0037 T10, che dicevano chiara). La lingua è en-US: da F2.07c `render` prepara un
`SceneContext` (i font inclusi e l'`app-name` in en-US) e lo passa a ogni scena, così le scene
restano semplici funzioni e un font o un catalogo mancante è un errore tipizzato
(`ScreenshotError::Setup`), non un panico. Da F2.09c la scena è
l'anteprima Riproduzione con il focus sul suo primo controllo (un Tab), così l'anello di focus è
nell'immagine.

**Un binario per sviluppatori.** `orchestra-app` ora è una libreria (`src/lib.rs`, con `demo` e
`screenshots`) e due binari: `orchestra`, il programma, e `orchestra-screenshots <OUT_DIR>`, che
disegna ogni scena e scrive `<OUT_DIR>/<nome>.png`. Non si distribuisce mai. Il
`default-run = "orchestra"` del manifest fa sì che `cargo run -p orchestra-app` avvii il programma
(F2.09c). Un'opzione nascosta in
`orchestra` è stata scartata: codice e messaggi per sviluppatori starebbero dentro il programma che
usano gli utenti.

**`cargo xtask screenshots`.** Cancella i file `.png` già presenti in `dist/screenshots/` (così una
scena rinominata non lascia avanzi; gli altri file restano) ed esegue lo strumento con
`cargo run`. Le immagini non si committano mai, come i PDF: `cargo xtask guides` le disegna per
prime, così una guida non mostra mai un'immagine più vecchia del codice, e le include come
`/dist/screenshots/<nome>.png`. Fino a F2.15 le guide tenevano dei riquadri grigi, perché la
finestra di prova dietro ogni finestra di dialogo è una vista provvisoria; con la chiusura della
fase 2A (F2.15, approvazione del proprietario) mostrano ogni scena, e l'ultimo capitolo dice che la
finestra nelle immagini è una dimostrazione. Solo l'immagine delle viste di notazione e DAW non c'è
più, sostituita da una frase: arriva con quelle viste.

**Le scene della finestra principale** (F2.21a1). Con la dimostrazione se ne vanno anche
`demo-window` e `demo-tooltip`, e le altre due cambiano nome: `menu-bar` (File aperto dalla
tastiera, sopra l'area vuota della partitura) e `context-menu`, adesso il menu del campo di ricerca
delle scorciatoie nella sezione Tastiera delle Preferenze (una parola scritta, selezionata, il clic
secondario, il puntatore su *Copia*). La nuova `main-window` mostra la finestra come si apre; le
guide cominciano con lei il giro della finestra. Il test `screenshots_use_studio_dark` adesso accetta vicino all'angolo di una scena
l'uno o l'altro degli sfondi della metà scura: su macOS non c'è una barra dei menu disegnata, così
l'area della partitura (`surface-sunken`) arriva in cima.

**Test.** `crates/app/tests/screenshots.rs` (4 test) gira sulle tre piattaforme, in memoria: i nomi
sono nomi di file unici in kebab case; ogni scena ha la sua dimensione per la scala, è del tutto
opaca, si codifica in PNG e si disegna identica due volte; ogni scena usa Studio scuro; una
dimensione sbagliata è un errore tipizzato (`ScreenshotError::Size`), non un panic. Non si
chiedono immagini identiche al pixel fra piattaforme (`tiny-skia` esegue codice diverso su x86 e su
ARM) e per ora non ci sono immagini di riferimento: i file delle guide li genera la CI su Linux.

Da F2.11c il catalogo ha anche `demo-tooltip` (il suggerimento di un pulsante accorciato), e da
F2.11d2a `demo-context-menu`: il campo Nome traccia con "Violin I", selezionato, con il menu
contestuale aperto da un clic secondario e il puntatore fermo su Copia.
Da F2.11d2b anche `demo-menu-bar`: il menu File aperto dalla tastiera (F10, Invio), con le lettere
sottolineate.

**Dimensioni con un nome, un catalogo aggiornato (quinta revisione del codice, A4 e C2).** Le
dimensioni delle scene hanno un nome (`NARROW_WIDTH` e `DEMO_HEIGHT` per la finestra della
dimostrazione e i dialoghi piccoli, `PREFERENCES_WIDTH` e `PREFERENCES_HEIGHT` per le Preferenze)
invece di venti letterali ripetuti, e la documentazione di `SCENES` non dice più che le guide non ne
includono nessuna: da F2.15 le mostrano tutte.

### orchestra-test-support: contare le allocazioni nei test

Un crate che esiste **solo per test e benchmark** (ADR-0016). Tutti gli altri crate possono
usarlo, ma solo nelle `[dev-dependencies]`: altrimenti `cargo xtask check` fallisce, quindi non
può mai finire nel programma. Non dipende da nulla del workspace, ed è per questo che perfino
`core-time`, in fondo al grafo, può usarlo.

Quello che offre è un **allocatore globale che conta**: `CountingAllocator` passa ogni richiesta
all'allocatore di sistema e, prima di farlo, aumenta di uno un contatore. Lo richiede ADR-0007 ("un
test fallisce se il thread audio alloca") e serve ad ADR-0015 per dimostrare che il tipo razionale
non alloca mai. Un file di test lo registra con una riga e poi misura delle closure:

```rust
// At the top of a file under tests/ (each file there is its own binary):
use std::hint::black_box;

orchestra_test_support::install_counting_allocator!();

#[test]
fn comparison_never_allocates() {
    let a = black_box(3_u64);
    let b = black_box(4_u64);
    // Fails the test if the closure allocates, reallocates or frees on this thread.
    let less = orchestra_test_support::assert_no_allocations(|| a < b);
    assert!(less);
}
```

`count_allocations` restituisce il risultato insieme a un `AllocationStats` con cinque contatori:
allocazioni, riallocazioni, deallocazioni, byte richiesti e byte restituiti (una riallocazione
restituisce il blocco vecchio e ne prende uno nuovo). Per esempio, da `tests/counting.rs`:

```rust
let ((), stats) = count_allocations(|| {
    let v: Vec<u32> = Vec::with_capacity(16);
    drop(black_box(v));
})
.unwrap();
// 1 allocation of 16 × 4 bytes, 1 deallocation.
assert_eq!(stats.bytes_allocated, 64);
```

Tre dettagli che contano:

- **I contatori sono per thread.** I test girano in parallelo: con un solo contatore globale, un
  test che verifica "questo non alloca" fallirebbe a caso ogni volta che un altro test alloca nello
  stesso momento. Ogni thread ha i suoi contatori (un `thread_local!` con inizializzazione `const`
  e senza distruttore, così leggerlo non alloca mai, altrimenti l'allocatore richiamerebbe se
  stesso all'infinito). È anche ciò che servirà al test del thread audio nella Fase 3.
- **Anche liberare memoria conta.** `assert_no_allocations` fallisce per allocazioni,
  riallocazioni *e* deallocazioni: `free` può prendere un lock dentro l'allocatore di sistema,
  quindi il thread audio non deve chiamare nemmeno quella.
- **Niente promozioni a vuoto.** Se un file di test dimentica `install_counting_allocator!()`, ogni
  contatore resta a zero e "non alloca" passerebbe sempre. Perciò `count_allocations` fa prima una
  minuscola allocazione di prova e controlla che il contatore si sia mosso; se no, restituisce
  `NotInstalledError` (e `assert_no_allocations` fa fallire il test). `tests/not_installed.rs` è un
  binario di test senza l'allocatore che verifica proprio questo.

**Quanta memoria trattiene una struttura** (F1.09c). `net_bytes()` è la differenza fra i byte
richiesti e quelli restituiti nella finestra misurata: la crescita della memoria viva, in cui i
buffer temporanei si annullano. Il test di memoria di `core-model` lo usa per misurare i byte per nota
della partitura pesante. Conta ciò che il programma chiede, non gli arrotondamenti dell'allocatore:
un limite inferiore della memoria residente, uguale su ogni piattaforma. Il contatore in più rende
più lenti i benchmark del contatore stesso (istantanee ≈ 1 167 → 1 423 istruzioni, un'allocazione
contata ≈ 7 641 → 8 025): un costo che esiste solo nei test, accettato con il trailer
`Bench-regression: accepted` di ADR-0017.

```rust
let (document, stats) = count_allocations(build_the_heavy_score).unwrap();
// What the document keeps: allocated minus given back, temporary buffers cancel out.
let per_note = stats.net_bytes() / i128::try_from(noteheads(&document)).unwrap();
assert!(per_note <= CEILING_BYTES_PER_NOTE);
```

È il quarto crate in cui è ammesso `unsafe`, perché il trait `GlobalAlloc` è `unsafe` per
definizione; le uniche operazioni unsafe sono le chiamate inoltrate all'allocatore di sistema,
ognuna con il suo commento `// SAFETY:`.

**Una cartella per test: `TempDir` (sesta revisione del codice, P3.1).** Una ventina di file di
test di `io` e `app` si facevano la loro cartella temporanea da `std::env::temp_dir()`, il nome del
test e l'id del processo: metà non la cancellava, quindi un test fallito la lasciava lì, e due
test dello stesso processo con lo stesso nome l'avrebbero condivisa. `TempDir::new(name)`
(`src/temp_dir.rs`) crea `orchestra-<name>-<pid>-<n>` con un contatore, così ogni cartella è
nuova, e la cancella in `Drop`, anche quando il test fallisce. Si comporta come il suo `Path`, quindi
va dovunque va un `&Path`:

```rust
let dir = orchestra_test_support::TempDir::new("settings").unwrap();
let path = dir.join("settings.json");
// … the test; the folder is removed when `dir` goes out of scope.
```

Il crate `tempfile` farebbe lo stesso, ma questo crate esiste già per gli aiuti dei test e l'aiuto
è di trenta righe (CLAUDE.md §10). I pochi test che cancellano una cartella apposta (quelli del
salvataggio automatico, la cui cartella di sessione sparisce) lo fanno ancora da soli.

### orchestra-test-scores: le partiture di riferimento

Il secondo crate che esiste **solo per i test e i benchmark** (ADR-0031, SCALETTA F1.16). Genera da
codice, sempre identiche, le partiture che i test e i benchmark misurano: la partitura **normale**
(100 battute × 10 righi, la dimensione indicata dai budget di ADR-0007) e quella **pesante** (1 000
battute × 30 righi, che mostra se un costo cresce in modo lineare). La Fase 2 (impaginazione) e la
Fase 3 (audio) misureranno la stessa musica.

Perché un crate a sé e non un modulo di `orchestra-test-support`? Perché un generatore costruisce un
`Document`, quindi ha bisogno di `core-model`, mentre `test-support` deve restare in fondo al grafo,
senza dipendere da nulla, così che anche `core-time` possa usare il suo allocatore contatore
(ADR-0016 §6). Il nuovo crate sta invece **sopra** il modello. Vale la stessa regola di
`test-support`: solo in `[dev-dependencies]`, imposto da `cargo xtask check`. Lo possono usare i test
di integrazione e i benchmark, non i test unitari interni di `core-time`/`core-model`, che sono
compilati come una seconda copia del loro crate e vedrebbero tipi diversi.

```rust
// In Cargo.toml: orchestra-test-scores.workspace = true, under [dev-dependencies] only.
use orchestra_test_scores::{Instruments, Size, plain};

// 100 bars × 10 staves, without the empty editing instrument at the end.
let document = plain(Size::Normal, Instruments::Plain);
assert_eq!(document.bars().len(), 100);
```

**Il preset "plain"** (`src/plain.rs`) è il generatore che fino a F1.16 era
`crates/core-model/tests/common/score.rs`, incluso con `#[path]` in sette file di test e benchmark di
`core-model`, `io` e `playback`: note, pause e accordi da 1 a 4 note, 4/4 con un passaggio in 6/8, un
solo tempo, do maggiore, nient'altro. È stato spostato **senza cambiare ciò che produce**: i benchmark
esistenti conservano i loro numeri e il controllo delle regressioni di ADR-0017 continua a confrontare
cose uguali. Lo garantisce `tests/plain_fingerprint.rs`: salva i quattro documenti "plain" (due
taglie, con e senza lo strumento di lavoro) con `orchestra_io::to_bytes` e controlla la lunghezza e un
hash FNV-1a a 64 bit dei byte. I valori sono stati calcolati sia con il nuovo crate sia con il vecchio
file su `main`, e coincidono. Un cambiamento del preset deve quindi essere voluto (ADR-0031 §7): fa
fallire questo test finché le costanti non vengono aggiornate, in un commit a sé.
Poiché i byte sono quelli del file di progetto, anche una nuova **versione del formato** li cambia,
senza che le partiture cambino: il 2026-12-06 (F2.19c2a, versione 2) tutte e sei le impronte, le due
"full" comprese, sono cambiate solo perché il file ora comincia con `"orchestra_format": 2`. Le
lunghezze sono rimaste uguali, e rimettendo quel byte a `1` si ritrovano esattamente i vecchi hash;
le nuove costanti portano questa nota accanto. Il 2026-12-08 (F2.20a2b1, versione 3) è successo lo
stesso alle quattro impronte "plain" (`"orchestra_format": 3`, lunghezze invariate, i vecchi hash
ritrovati rimettendo il byte a `2`), e il 2026-12-09 (F2.20a3b, versione 4) ancora una volta
(`"orchestra_format": 4`, i vecchi hash ritrovati rimettendo il byte a `3`), e il 2026-12-10
(F2.20b1, versione 5) per tutte e sei (`"orchestra_format": 5`, lunghezze invariate, i vecchi hash
ritrovati rimettendo il byte a `4`: il preset non ha scelte di spaziatura), e il 2026-12-24
(F2.22c2b, versione 6) di nuovo per tutte e sei (`"orchestra_format": 6`, lunghezze invariate, i
vecchi hash ritrovati rimettendo il byte a `5`: i preset non hanno scelte di gambi), e il 2026-12-27
(F2.22e1, versione 7) ancora per tutte e sei (`"orchestra_format": 7`, i vecchi hash di nuovo con
il byte a `6`: gli strumenti di quelle partiture sono di tipo ignoto), e il 2026-12-29 (F2.22e3a, versione 8)
di nuovo per tutte e sei (`"orchestra_format": 8`, i vecchi hash ritrovati rimettendo il byte a `7`: nessuna
abbreviazione), e il 2027-01-01 (F2.22b4, versione 9) ancora per tutte e sei (`"orchestra_format": 9`, i vecchi hash
ritrovati rimettendo il byte a `8`: nessuna indicazione disegnata come C). Quei giorni le
partiture "full" sono cambiate anche per motivi propri, ognuno controllato allo stesso modo:
togliendo gli oggetti nuovi (i gruppi in F2.20a2b1, le interruzioni forzate in F2.20a3b:
un'interruzione di pagina prima della sezione C e prima di ogni movimento tranne il primo, una di
sistema prima della coda) e abbassando il contatore del loro numero, tornano esattamente i byte
della versione precedente.

Le scelte casuali vengono da uno xorshift di tre righe scritto nel crate, non da `rand`: l'unico
requisito è che lo stesso seme dia la stessa partitura per sempre, su ogni piattaforma e versione di
Rust. I generatori vanno in panic (con `unwrap`) se un builder rifiuta il loro input: passano solo
input valido, quindi un rifiuto è un bug del generatore, e il crate non arriva mai nel programma
(ADR-0031 §5). Niente `unsafe` (`#![forbid(unsafe_code)]`).

**Il pianoforte vuoto** (`src/piano.rs`, F2.22a2a): `empty_piano(bars)` è il doppio rigo di un
pianoforte senza niente di scritto, 4/4, Do maggiore, come il documento *Nuovo* del programma. I
test dell'inserimento note scrivono lì dentro.

#### Il preset "full"

Il preset **"full"** (`src/full/`, SCALETTA F1.16b) è la partitura di riferimento vera: un brano
**plausibile** che usa tutto ciò che il modello sa contenere (scelta del proprietario, 2026-11-07),
non un catalogo fitto. `full(Size::Normal)` è un movimento di 100 battute per 10 righi (pianoforte,
flauto, oboe, clarinetto in Si♭, corno in Fa, violini I e II, viola, violoncello);
`full(Size::Heavy)` ripete il movimento dieci volte (1 000 battute), ogni volta in un'altra
tonalità, per un'orchestra di 30 righi. Sta in quattro file:

- `plan.rs`, **il piano di un movimento**: una levare e una sezione A ritornellata con due volte
  (4/4, Mi♭ maggiore), una sezione B in 6/8 contato 3+3 con una battuta di emiolia (do minore), una
  sezione C che parte dal segno (Sol maggiore), una sezione D in 3/4 con una battuta libera di
  cadenza e un D.S. al Coda (Si♭ maggiore), e una coda. Poi le indicazioni di tempo (immediate,
  nascoste, solo testo, due "rit." con e senza tempo di partenza) e l'armonia (I IV V I vi IV V I
  per ogni frase di 8 battute). Le sezioni sono una semplice funzione della battuta locale:

```rust
// One movement of the plan, local bars 0–99 (src/full/plan.rs).
pub(super) const fn of(local: u32) -> Self {
    match local {
        0..=17 => Self::A,
        18..=41 => Self::B,
        42..=59 => Self::C,
        60..=79 => Self::D,
        _ => Self::Coda,
    }
}
```

- `ensemble.rs`, **gli strumenti**: nomi, chiavi (di contralto per la viola, di tenore per il
  violoncello nella sezione D), trasposizioni (Si♭, Fa, ottave), i corni scritti senza armatura, e
  per ogni voce un ruolo e un registro scritto.
- `music.rs`, **le note**: celle ritmiche per ruolo e forma della battuta (in sedicesimi), altezze
  scelte nella tonalità scritta dall'armonia della battuta, legature di valore, terzine e duine,
  abbellimenti, ornamenti, articolazioni, arpeggi, corone, microtiming, legature di portamento e la
  cadenza del flauto con un gruppo irregolare annidato e un quarto di tono. I segni che devono
  comparire almeno una volta (ogni articolazione, ogni ornamento) vanno **a rotazione** invece di
  essere lasciati al caso.
- `marks.rs`, **i segni di ogni strumento**: dinamiche a ogni inizio di sezione ("dolce" per il
  flauto, fp per le parti tenute in D), forcelle per frase (una scritta come testo, una a niente,
  una di una sola voce), cambi di chiave, segni di ripetizione di battuta nella sezione B, il "solo
  la 2ª volta" del corno.

Una scelta non è ovvia. Il D.S. al Coda usa `RepeatsAfterJump::Play`. Con il valore predefinito
`Skip`, lo srotolamento salta ogni ritornello successivo **fino alla fine del documento** (ADR-0025
§8). In un brano solo qui non cambia nulla, perché la sezione C non ha ritornelli. Nella partitura
pesante toglierebbe i ritornelli dei movimenti 2–10. Con `Play` ogni movimento si srotola nelle
stesse **133 battute**.

`tests/full.rs` verifica tre cose. Primo, che la partitura normale contenga ogni tipo di oggetto del
documento "everything" dei file golden: un frammento della forma `Debug` di `to_parts()` per tipo,
più le articolazioni tramite l'API, perché in `Debug` sono una maschera di bit. Restano fuori le tre
eccezioni del proprietario: la numerazione con le lettere, una ripresa della numerazione e un'ultima
battuta corta. Secondo, che le due taglie si srotolino in 133 e 1 330 battute e che se ne possano
calcolare le note suonate. Terzo, che salvare e ricaricare restituisca lo stesso documento, ID
compresi. Un test interno di `music.rs` controlla che ogni cella ritmica riempia esattamente la sua
battuta, perché `validate` non segnalerebbe una battuta troppo piena. Oggi la partitura normale ha
3 396 eventi e 3 939 teste di nota, quella pesante 75 811 e 77 225.

`tests/full_fingerprint.rs` fissa il risultato delle due taglie come per il preset "plain"
(lunghezza e FNV-1a dei byte salvati), con la stessa funzione, ora in `tests/common/mod.rs`. Da
F2.20a2b1 (G6) entrambe le taglie raggruppano gli strumenti come le partiture vere, con i gruppi
aggiunti per ultimi così che ogni altro ID resti invariato: nella partitura normale i legni, il
corno da solo e gli archi ciascuno in una parentesi, i due violini in una sotto-parentesi
(`CHAMBER_GROUPS`); in quella pesante una parentesi per famiglia con una sotto-parentesi su ogni
insieme dello stesso strumento, flauti, oboi, clarinetti e fagotti a coppie, i quattro corni, le
trombe, i tromboni e i violini (`ORCHESTRA_GROUPS`); timpani, pianoforte e arpa restano fuori. Le
loro impronte sono state aggiornate quel giorno, dopo aver controllato che togliendo i gruppi,
abbassando il contatore del loro numero e rimettendo la versione a 2 i byte diano esattamente i
vecchi valori. Il test di copertura ora chiede anche una parentesi e una sotto-parentesi; una
parentesi con stanghette separate (la disposizione di un coro) si aggiunge alle esclusioni volute,
perché nessun brano strumentale la usa. Il
proprietario ha scelto questa densità il 2026-11-07: circa la metà di quella del preset "plain",
perché è quella di una partitura vera; il preset "plain" continua a misurare il caso denso.

#### Molti abbellimenti e note lunghe (`playback`, `benches/perform.rs`, F2.23a)

La revisione del 2026-11-08 ha trovato in `playback` due scansioni lineari che nessuna partitura esercitava (punti D5 e D6):
ogni abbellimento cerca la nota precedente fra tutte le note del suo strumento, e ogni aggiornamento percorre le battute
coperte dalle note lunghe. I casi `graces` e `long_notes` le misurano su 1 000 battute di un solo strumento:
un'acciaccatura prima di ognuna di 4 000 semiminime, e quattro voci di note legate per 32 battute. `plain_part` è la stessa
partitura senza né le une né le altre, per confronto.

Il primo era reale: l'esecuzione completa richiedeva 23,5 M di istruzioni senza abbellimenti e 969 M con, perché il costo
cresceva con gli abbellimenti moltiplicati per le note. F2.23b l'ha portata a 67 M con un indice (sezione "Le note da cui un
abbellimento prende il tempo"), e il caso `appoggiaturas`, aggiunto allora, è passato da 204 M a 53 M. Il secondo non è ciò
che la revisione sospettava: un aggiornamento fra le note lunghe costa quanto ricalcolare tutto (15,0 M, circa 4 ms), ma il
percorso sulle battute nel profilo non si vede nemmeno. Le note che si sovrappongono lungo tutta la partitura portano la
finestra da ricalcolare dall'una all'altra. Il proprietario ha scelto di lasciarlo così.

#### I benchmark di fase

`benches/phase.rs` (SCALETTA F1.16c) misura **percorsi completi che l'utente aspetta**, dall'inizio
alla fine, sul preset "full", in istruzioni. Stanno qui e non nei crate che possiedono il codice
perché ne attraversano tre (`io`, `core-model`, `playback`): questo crate solo per i test può
dipendere da tutti come dev-dependency senza aggiungere archi al grafo vero.

- `open`, normale e pesante: dai byte del file a una partitura pronta per suonare, cioè
  `from_bytes`, poi `Unrolled::new`, poi `Performance::new`. Il disco resta fuori. Budget: ≤ 1 s
  per 100 battute.
- `edit`, quattro varianti:
  - `pitch_normal` e `pitch_heavy`: una nota del ritornello della sezione A (suonata due volte)
    sale di un grado, la modifica dalla notazione;
  - `daw_normal` e `daw_heavy`: una nota dello stesso tipo viene trascinata di un sessantaquattresimo
    dalla DAW, entro la soglia di tolleranza, quindi resta uno scostamento d'esecuzione.

  Ogni variante misura il comando attraverso l'editor (passo di annullamento e insieme delle
  modifiche compresi), l'aggiornamento dello srotolamento e quello delle note suonate:

```rust
// One edit end to end: the command, the path's update, the played notes' update.
let changes = editor.execute(black_box(&command)).unwrap();
path.update(editor.document(), &changes).unwrap();
performance.update(editor.document(), &path, &changes).unwrap();
```

  Budget: da input a fotogramma ≤ 50 ms, di cui al modello deve spettare una piccola parte.
- `unroll` e `save`, solo normale: lo srotolamento da solo e i byte del file.

La preparazione di una modifica verifica tre cose, così che non si misuri mai per errore un rifiuto
o un altro percorso: la nota sta in una battuta suonata due volte, il comando va a buon fine e lo
spostamento dalla DAW lascia invariata la posizione scritta.

**Dalle istruzioni al tempo** (regola del proprietario, 2026-11-07): **un'istruzione per
nanosecondo** sul portatile di riferimento. È volutamente pessimista, perché un processore di quella
classe ne esegue 2–4 per nanosecondo: un conteggio molto sotto un budget con questa regola è sotto
il budget con sicurezza. I tempi veri si misurano in F2.23.

I primi numeri (2026-11-07, stabili entro lo 0,005% da un'esecuzione all'altra):

| Benchmark | Istruzioni | Con la regola | Budget |
|---|---|---|---|
| `open` normale | 86,6 M | ~87 ms | ≤ 1 s |
| `open` pesante | 2,03 G | ~2,0 s | (10× le battute, 3× i righi) |
| `edit` altezza, normale / pesante | 0,39 M / 0,49 M | ~0,4 / 0,5 ms | ≤ 50 ms |
| `edit` DAW, normale / pesante | 0,38 M / 0,49 M | ~0,4 / 0,5 ms | ≤ 50 ms |
| `unroll` normale | 0,38 M | ~0,4 ms | — |
| `save` normale | 24,0 M | ~24 ms | — |

L'apertura di 100 battute sta circa undici volte sotto il budget, e una modifica occupa circa l'1%
dei 50 ms. La nota modificata è la prima nota singola del violino I nel ritornello, così che le
varianti normale e pesante modifichino lo stesso tipo di nota. Una prima versione prendeva la prima
nota di uno strumento qualsiasi, che era il pianoforte nella partitura normale e l'ottavino in
quella pesante, e dava conteggi non confrontabili. Quella prima versione mostra anche che una nota
del pianoforte costa di più: circa 1,6 M istruzioni, perché la finestra di aggiornamento del
pianoforte contiene più note. L'esecuzione di questi benchmark aggiunge circa due minuti e mezzo al
job di CI.

### orchestra-i18n: l'interfaccia in sei lingue

È il primo crate con del codice vero. Possiede ogni testo visibile all'utente, in cataloghi Fluent
per en-US (lingua sorgente), en-GB, it, fr, de ed es (ADR-0008).

#### I cataloghi

Ogni lingua ha una cartella in `crates/i18n/locales/` con un file `main.ftl`. I messaggi si
cercano per chiave, mai per testo inglese; numeri e altri valori sono variabili, e i plurali si
scrivono secondo le regole di ciascuna lingua:

```ftl
status-measures-selected =
    { $count ->
        [one] { $count } measure selected
       *[other] { $count } measures selected
    }
```

Il catalogo en-GB è un file a sé, non una correzione ortografica: lì lo stesso messaggio dice
"bars", perché nell'uso britannico la battuta è *bar*.

I cataloghi sono compilati dentro il programma con `include_str!`. Così non serve leggere file
all'avvio (più veloce, niente da installare accanto all'eseguibile, nessun percorso da sbagliare
su Windows), al prezzo di ricompilare questo crate quando un catalogo cambia, cosa trascurabile.

#### Il glossario

`crates/i18n/glossary.toml` elenca ogni termine musicale e tecnico con la parola corretta in
ciascuna lingua, le fonti consultate e una nota sulla scelta. I termini musicali non si traducono
alla lettera: la quarter note è *crotchet* in inglese britannico, *semiminima* in italiano,
*noire* in francese. I primi 45 termini sono stati cercati nei cataloghi di traduzione
dell'interfaccia di MuseScore (notazione) e di Ardour (DAW), nella guida localizzata di Logic Pro
di Apple e nei collegamenti interlingua di Wikipedia. Dove le fonti non sono d'accordo la voce lo
dice e porta `review = true`, in attesa di un musicista madrelingua. La procedura per i nuovi testi
è in `docs/i18n-process.md`.

#### Il Localizer

L'API pubblica è piccola: un enum chiuso `Locale` e un `Localizer` costruito per una lingua.

```rust
use orchestra_i18n::{FluentArgs, Locale, Localizer};

let it = Localizer::new(Locale::It)?;
let mut args = FluentArgs::new();
args.set("count", 3);
let text = it.format("status-measures-selected", Some(&args))?;
```

`Localizer::new` analizza il catalogo della lingua richiesta e quelli di ripiego (en-GB ripiega su
en-US, e anche ogni altra lingua ripiega su en-US) in una catena di bundle Fluent; `format` usa il
primo bundle della catena che conosce la chiave. I bundle sono della variante `concurrent`, così
un `Localizer` si può condividere tra thread.

`format` è severo: una chiave sconosciuta, un messaggio senza valore o un errore di formattazione
(per esempio un `$count` mancante) sono un `I18nError` tipizzato, non una stringa "alla meglio" con
dentro `{$count}`. Fluent inoltre racchiude ogni segnaposto tra i caratteri Unicode invisibili di
isolamento U+2068/U+2069: li teniamo, perché fanno visualizzare correttamente testo misto da
sinistra a destra e da destra a sinistra (una traccia con un nome in arabo, per esempio).

Da F2.11d2b `format_attribute(id, attribute, args)` legge un attributo di un messaggio (il
`.mnemonic` dei menu), dal catalogo che definisce il messaggio: una traduzione non mescola mai il
proprio nome con la lettera di un'altra lingua. Un attributo mancante è
`I18nError::MissingAttribute`.

#### La lingua del sistema ricondotta alle nostre

Da F2.13 (ADR-0053 LR3) il crate sa anche ricondurre un'etichetta di lingua *così come la scrive
un sistema* a una delle nostre sei. Non legge il sistema (quello è il compito di
`platform::language` in `orchestra-ui`): risponde solo alla domanda "quale delle nostre lingue
serve a chi ha chiesto `de-CH`?", così resta deterministico e si prova senza una macchina.

```rust
use orchestra_i18n::Locale;

assert_eq!(Locale::matching("de_DE.UTF-8@euro"), Some(Locale::De));
assert_eq!(Locale::matching("en-AU"), Some(Locale::EnGb));
assert_eq!(Locale::matching("en-CA"), Some(Locale::EnUs));
assert_eq!(Locale::negotiate(["pt-BR", "it-CH", "en-US"]), Some(Locale::It));
```

`matching` taglia quello che un nome POSIX aggiunge dopo la lingua (`.UTF-8`, `@euro`), accetta
`_` oltre a `-`, non guarda maiuscole e minuscole, e guarda prima la **lingua**: `it`, `fr`, `de`,
`es` vincono qualunque sia il paese. Solo l'inglese ha bisogno della **regione**, perché i due
cataloghi inglesi differiscono nelle parole musicali: Gran Bretagna, Australia, Nuova Zelanda,
Irlanda, Sudafrica e India hanno en-GB (*crotchet*, *bar*), tutti gli altri en-US, Canada
compreso. Uno script prima della regione (`en-Latn-GB`) viene saltato, una variante
(`en-oxendict`) non è una regione. `negotiate` scorre l'elenco dell'utente nel suo ordine e prende
la prima lingua che è nostra; `None` vuol dire "nessuna di queste", e chi chiama ripiega
sull'en-US. Nessuna delle due alloca: le sottoetichette sono pezzi dell'etichetta, e lo verifica
`tests/matching_no_alloc.rs` con l'allocatore contatore.

#### I test

`crates/i18n/tests/parity.rs` analizza tutti e sei i cataloghi con `fluent-syntax` e fallisce se
una chiave manca (o avanza) in una lingua, se un messaggio usa variabili diverse da quelle di
en-US, o se un messaggio non si riesce a formattare in qualche lingua con valori di esempio che
raggiungono ogni categoria di plurale.

`crates/i18n/tests/no_hardcoded_strings.rs` cerca nei crate `ui` e `app` le stringhe letterali che
sembrano testo dell'interfaccia (lettera maiuscola e almeno due parole). È un'euristica per i casi
evidenti; una stringa solo per sviluppatori si può esentare con un commento
`// i18n-ignore: <motivo>` sulla stessa riga. Quando esisteranno i nostri widget (ADR-0012), il
piano è una garanzia più forte, a livello di tipi: le loro API per le etichette accetteranno solo
chiavi di messaggio, non stringhe qualsiasi.

**I numeri nei testi: un limite noto (settima revisione del codice, R3.1).** I valori che
l'interfaccia mette nelle frasi tradotte (i millisecondi della taratura della riproduzione, le
percentuali, i pixel, i conteggi delle voci non usate) diventano testo con `to_string` di Rust e
poi riempiono un modello: non ricevono il separatore delle migliaia della lingua dell'utente (il
`NUMBER` di Fluent non entra in gioco). Oggi ogni valore di questo tipo è piccolo (al massimo 2000
ms), e "2000 ms" si legge correttamente nelle sei lingue, quindi non si cambia nulla. Da riprendere
quando arriveranno numeri grandi (numeri di battuta, tempi in secondi nella vista DAW): passeranno
da Fluent con un formattatore di numeri.

## Automazione

### cargo xtask

`xtask/` è un piccolo programma Rust senza dipendenze, che si lancia con l'alias descritto sopra:

```sh
cargo xtask setup        # use the versioned git hooks (once per clone)
cargo xtask check        # everything CI checks
cargo xtask guides       # render the screenshots, then build dist/GUIDA.pdf and dist/GUIDE.pdf
cargo xtask screenshots  # render the guides' screenshots into dist/screenshots/ (ADR-0041)
cargo xtask bench        # instruction-count benchmarks (Linux; compile-only elsewhere)
cargo xtask bench --compare main  # same, plus the regression gate against main (ADR-0017)
cargo xtask bench --shard 1/4     # only one part of the benchmarks (ADR-0069)
cargo xtask timings      # the budgets in milliseconds on this machine (F2.23a), never in CI
```

`check` esegue, in quest'ordine: `cargo fmt --check`, i controlli di parità di documenti e guide,
`cargo clippy -D warnings`, `cargo nextest` (che comprende i test di parità delle traduzioni), i
doctest (che nextest non esegue), `cargo deny check` e infine il **controllo dei crate solo per
test**. Si ferma al primo errore.

L'ultimo passaggio garantisce che i due crate solo per test, `orchestra-test-support` e
`orchestra-test-scores` (ADR-0031), non siano mai una dipendenza normale o di build di nessun crate.
Per ciascuno esegue `cargo tree --invert <crate> --edges normal,build --target all`: l'output elenca il crate e tutto ciò che ne dipende attraverso dipendenze normali o
di build (quelle di test sono escluse), su ogni piattaforma. In un workspace corretto l'output è
esattamente una riga, il crate stesso; ogni riga in più è un colpevole, e l'errore lo nomina.

I controlli di parità stanno in `xtask/src/parity.rs`. Per i due documenti per sviluppatori
calcolano la stessa firma strutturale dell'hook Stop: la sequenza dei livelli dei titoli più il
contenuto esatto dei blocchi di codice. Per le guide richiedono anche gli stessi file in
`docs/guide/it/` e `docs/guide/en/`, e in ogni coppia di file Typst gli stessi titoli, gli stessi
`#include` e gli stessi screenshot. Se falliscono, indicano la prima differenza.

`screenshots` esegue lo strumento per sviluppatori `orchestra-screenshots` (la sezione "Gli
screenshot" sopra); `guides` esegue prima `screenshots`, perché le guide includono le immagini da
`dist/screenshots/`.

### I tempi in millisecondi (`crates/app/examples/timings.rs`, F2.23a)

La CI conta le istruzioni, che non cambiano da un'esecuzione all'altra; i budget dell'ADR-0007 sono in secondi. Questo
strumento dice i secondi, sul computer dove gira:

```sh
cargo xtask timings                  # the normal score: 100 bars, 10 staves
cargo xtask timings --heavy          # the heavy one: 1000 bars, 30 staves
cargo xtask timings meter            # only the cases whose name contains "meter"
cargo xtask timings --window         # scrolling and zooming in a real window, start-up, memory
```

**Che cosa misura.** Ogni caso prepara una finestra a un tasto di distanza dal passo, la disegna una volta (così i glifi
sono già in memoria, come nell'uso) e cronometra due cose: il *lavoro* (comando, incisione, disposizione, registrazione) e
il *disegno* di ciò che è cambiato, in un'immagine in memoria. La tabella dà le mediane e il caso peggiore, e il giudizio
guarda il peggiore. Ciò che supera il budget è segnato `OVER`; non è un errore, perché che cosa farne è una decisione.

**Gli stessi passi dei benchmark.** Le finestre preparate stanno in `crates/app/benches/steps/mod.rs`, usato dal benchmark
`notation_view` e da questo strumento: un conteggio e un tempo con lo stesso nome riguardano la stessa cosa. È un example e
non un programma perché gli servono le partiture di riferimento, che solo i test possono usare (ADR-0031).

**In una finestra.** Un'immagine in memoria non dice nulla del percorso fino allo schermo. `--window` apre la finestra vera,
che scorre e ingrandisce da sola la partitura normale per cinque secondi ciascuno e si chiude. Lo strumento avvolge la
finestra principale in un'app sua (`Driven`), che chiede di essere svegliata subito dopo ogni fotogramma e ignora il
puntatore dell'utente; un risveglio che trova ancora danni da disegnare non conta un fotogramma. Dice anche quanto ha
impiegato il primo fotogramma e quanta memoria occupa un progetto vuoto (letta da `/proc`, quindi solo su Linux).

### Benchmark e test di proprietà

Gli strumenti sono stati scelti in ADR-0016 dopo un confronto (versioni, licenze, numero di
dipendenze e tempi di compilazione sono nell'ADR).

**Benchmark: Gungraun.** `cargo xtask bench` esegue `cargo bench --workspace --bench '*'` (solo i
target `[[bench]]`, non l'harness predefinito e vuoto di ogni libreria). Ogni file di benchmark ha
`harness = false` nel suo `Cargo.toml` e finisce con il `main!` di Gungraun, che passa il lavoro al
programma `gungraun-runner`: questo esegue ogni funzione di benchmark **una volta** sotto Callgrind
di Valgrind e conta le istruzioni eseguite. Il conteggio è lo stesso a ogni esecuzione dello stesso
binario, ed è per questo che ADR-0007 lo preferisce ai tempi in secondi (rumorosi sulle macchine
condivise della CI). Valgrind esiste solo su Linux: su Windows e macOS `cargo xtask bench` si
limita a compilare i benchmark (`--no-run`), così non possono rompersi lì senza che ce ne
accorgiamo.

Cosa installare, una volta sola, su Linux:

```sh
sudo pacman -S valgrind                                       # Arch / CachyOS
cargo install gungraun-runner --version 0.20.0 --locked      # same version as gungraun
cargo xtask bench
```

Il runner deve avere **esattamente** la versione della libreria `gungraun`, ed è per questo che
Cargo.toml la fissa con `=0.20.0`: un innocente `cargo update` non deve spostarla. Quando la si
aggiorna, si reinstalla il runner con la stessa versione e `GUNGRAUN_RUNNER_VERSION` in `ci.yml` si
adegua.

Il primo benchmark (`crates/test-support/benches/counting.rs`) misura il contatore stesso e prova
che tutta la catena funziona. Un'esecuzione stampa, per ogni benchmark, il conteggio e la
differenza rispetto all'esecuzione precedente (conservata in `target/gungraun/`):

```text
counting::counting::snapshots
  Instructions:                                       1167|1167                 (No change)
counting::counting::allocations_of_64_bytes
  Instructions:                                       7641|7641                 (No change)
counting::counting::empty_measurements
  Instructions:                                      10067|10067                (No change)
```

Ogni benchmark esegue la sua operazione su un **lotto di 64** ingressi (i conteggi qui sopra sono
per 64 operazioni: si divide per 64 per averne una). Una singola operazione costa qualche decina
di istruzioni, e un'istruzione in più o in meno può comparire quando cambia codice *non collegato*
nello stesso binario (il compilatore espande e dispone il codice in modo diverso): su un benchmark
da 15 istruzioni sarebbe già il 7%, abbastanza per far scattare il controllo dei peggioramenti
descritto più sotto. I lotti portano i conteggi alle migliaia, dove una deriva del genere è una
frazione di punto percentuale.

I benchmark del tipo razionale (`crates/core-time/benches/rational.rs`, passo F1.03b) coprono ogni
operazione citata da ADR-0015 §9. I loro ingressi sono array `const` calcolati durante la
compilazione (i costruttori sono `const fn`), letti attraverso `black_box` così che il compilatore
non possa calcolare in anticipo anche i risultati. Un estratto di un'esecuzione:

```text
rational::rational::add_same_denominator
  Instructions:                                      12686|12686                (No change)
rational::rational::add_wide_intermediate
  Instructions:                                      77147|77147                (No change)
rational::rational::cmp_different_denominators
  Instructions:                                       1410|1410                 (No change)
```

I primi numeri, per operazione (conteggio ÷ 64), sulla macchina di sviluppo:

| Benchmark | Istruzioni per operazione |
|---|---|
| `add_same_denominator` | ~198 |
| `add_different_denominators` | ~233 |
| `add_wide_intermediate` (intermedi oltre i 64 bit) | ~1205 |
| `sub_different_denominators` | ~232 |
| `mul` | ~196 |
| `div` | ~207 |
| `cmp_same_denominator` | ~18 |
| `cmp_different_denominators` | ~22 |
| `new_with_reduction` | ~99 |
| `overflow_errors` (una somma + un prodotto che vanno in overflow) | ~910 |

Mostrano tre cose. I confronti costano un ordine di grandezza meno dell'aritmetica, come previsto
(niente MCD). La scorciatoia della somma per denominatori uguali fa risparmiare meno del previsto,
perché la riduzione finale (un MCD) domina il costo di entrambi i percorsi. E il MCD a 128 bit
costa circa cinque volte quello a 64 bit, il che conferma la scorciatoia di ADR-0015 §9. Nulla di
questo richiede interventi oggi: questi numeri sono il riferimento con cui si giudicheranno le
modifiche future, e le possibili ottimizzazioni sono annotate nella ROADMAP.

Il caso "oltre i 64 bit" richiede ingressi costruiti con cura: `x = a/(G·P)` e `y = c/(G·Q)` con
`G = 2³⁰` e due primi `P`, `Q` appena sotto 2²⁰, così il denominatore comune è circa 2⁷⁰. `c` è
scelto (con un inverso modulare calcolato durante la compilazione) in modo che il numeratore della
somma sia un multiplo di `G`, e il risultato ridotto abbia un denominatore di circa 2⁴⁰, che ci
sta. Tutti i 64 ingressi sono stati verificati con uno script indipendente prima di usarli.

**Il controllo dei peggioramenti (ADR-0017).** `cargo xtask bench --compare <rev>` misura due
versioni del codice nella stessa esecuzione: prima la **base comune** (merge base) di `HEAD` e
`<rev>` (per un branch e `main`: il commit di `main` da cui il branch è partito), poi l'albero di
lavoro, e fallisce se un conteggio di istruzioni è cresciuto più del **5%**. La logica sta in
`xtask/src/bench.rs`:

- il commit di base viene esportato con `git archive <commit> | tar -x` in `target/bench-base/`
  (niente `git worktree`, che scriverebbe in `.git/`, in sola lettura nella sandbox) e compilato
  in una cartella sua, `target/bench-base-target/`. Condividere il solito `target/` farebbe
  compilare le dipendenze una volta sola, ma è sbagliato: cargo dà agli artefatti dei due alberi
  gli stessi nomi (ricavati da percorsi relativi alla radice del workspace), e nella prima
  esecuzione della CI di F1.03b il suo controllo di aggiornamento, basato sulle date dei file, ha
  eseguito i binari dei benchmark del commit di base al posto di quelli dell'albero attuale;
- quella cartella ha una sottocartella per ogni commit di base, `target/bench-base-target/<hash>/`
  (quarta revisione del codice, D3): l'esportazione conserva le date dei file del commit, quindi
  cargo non distingueva due commit di base e, dopo un confronto con una base più recente,
  prendeva la sua compilazione per quella di una base più vecchia. Un nuovo confronto con la
  stessa base resta incrementale; le cartelle delle altre basi vengono rimosse;
- i suoi numeri vengono salvati come baseline Gungraun `base` in una cartella
  `target/gungraun-compare/` nuova (`GUNGRAUN_SAVE_BASELINE`), poi l'albero di lavoro gira con
  `GUNGRAUN_BASELINE=base` e `GUNGRAUN_CALLGRIND_LIMITS=ir=5%`;
- un benchmark che la base non ha passa (non c'è nulla con cui confrontarlo), e così ogni
  miglioramento;
- se il messaggio del commit `HEAD` ha il trailer `Bench-regression: accepted` (con il motivo nel
  messaggio), il confronto viene comunque stampato ma senza limite.

Perché la base comune e non l'ultimo commit di `main`: un branch va giudicato sulle sue modifiche;
se `main` è andato avanti, contiene il lavoro di altri. Perché misurare entrambi nella stessa
esecuzione: i conteggi sono deterministici per un dato binario, ma dipendono da compilatore,
Valgrind e macchina, quindi solo due misure prese insieme sono confrontabili. Per verificare che il
controllo funzioni, durante lo sviluppo è stato introdotto di proposito un peggioramento (il
benchmark degli snapshot che ne prende due invece di uno):

```text
counting::counting::snapshot
  Instructions:                                         37|15                   (+146.667%) [+2.46667x]
Performance has regressed: Instructions (15 -> 37) regressed by +146.667% (>+5.00000%)
xtask: `cargo bench --workspace --locked --bench *` failed (exit status: 3)
If an instruction count grew by more than the limit (ir=5%) on purpose, explain why in the commit message and add the trailer `Bench-regression: accepted` (ADR-0017).
```

Misurare l'albero di lavoro, e non solo `HEAD`, permette di provare il controllo prima di
committare: `cargo xtask bench --compare HEAD` confronta le modifiche non ancora committate con
l'ultimo commit. Nella CI il controllo gira su ogni branch tranne `main`, e il job
`bench (instruction counts)` è un controllo obbligatorio della regola di `main`, quindi un branch
che peggiora non si può unire senza il trailer. All'inizio il prezzo era piccolo (nelle esecuzioni
della CI di F1.03b il job impiegava circa 49 s invece di 35 s); alla fine del 2026 era di 73 minuti,
ed è stato necessario dividere il lavoro.

**In parallelo, e non due volte (ADR-0069).** `cargo xtask bench --shard 1/4`, con o senza
`--compare`, misura una parte dei benchmark, su entrambi i lati quando confronta: ogni confronto
avviene ancora su una sola macchina. La divisione è una tabella in `xtask/src/shards.rs`:

```rust
enum Share {
    Target(&'static str),
    Functions(&'static str, &'static [&'static str]),
}
```

- le prime tre parti (*shard*) elencano ciò che misurano: file di benchmark interi oppure, per
  `notation_view`, che da solo occupa più di metà del tempo, alcune sue funzioni. **Tutto ciò che non
  è elencato spetta all'ultima parte**, quindi un benchmark nuovo viene misurato anche se nessuno
  tocca la tabella;
- le parti sono bilanciate sul tempo di ogni funzione, non sul suo numero di istruzioni: una funzione
  di `notation_view` richiede circa 28 secondi o un loro multiplo, quasi tutti per il caso `heavy`
  (il `normal` ne richiede da 2 a 6). Nella prima esecuzione della CI una parte ha impiegato 21
  minuti su una macchina normale e 30 su una più lenta, invece dei 73 del job unico;
- i file interi vanno in un solo `cargo bench`. I casi di un file diviso vengono chiesti al file
  stesso (`--list`) ed eseguiti uno per uno, perché Gungraun accetta un solo modello di nome per
  esecuzione. I nomi non cambiano, quindi le baseline restano;
- una parte prosegue dopo un errore, così una sola esecuzione mostra tutti i suoi peggioramenti;
- i test verificano che la tabella elenchi benchmark esistenti, ognuno una volta, e che la matrice
  della CI contenga esattamente queste parti.

Aggiungendo `--marker-key` il comando non misura niente e stampa una chiave fatta della parte, del
trailer e di un'impronta dei due lati: l'hash che git dà all'elenco dei file tracciati, senza i
documenti (`*.md` e `docs/`). La CI conserva la chiave quando una parte passa; quando la ritrova, il
codice è lo stesso e la parte non si ripete. Un esito ottenuto con `Bench-regression: accepted` ha una
chiave sua e non vale mai per un commit senza il trailer. Un test fallisce se un sorgente include un
documento, cosa che renderebbe sbagliata l'esclusione.

Un benchmark il cui significato cambia prende un nome nuovo. In F1.03b i tre benchmark del
contatore sono diventati lotti e sono stati rinominati (`snapshot` → `snapshots`, e così via):
Gungraun associa le baseline al nome, quindi con i vecchi nomi il confronto avrebbe segnalato un
+7000% privo di senso.

Due note pratiche. Il `#[library_benchmark]` di Gungraun rifiuta i doc comment sulle funzioni di
benchmark (sono attributi `#[doc]`), quindi quelle funzioni hanno normali commenti `//` e il file
disattiva i lint sulla documentazione per il codice generato dalle macro. Inoltre Gungraun svuota
l'ambiente di ciò che esegue, quindi Valgrind scriverebbe i suoi file temporanei in `/tmp`: dove
`/tmp` non è scrivibile (la sandbox di Claude Code) xtask inoltra `TMPDIR` tramite `GUNGRAUN_ENVS`.

**Test di proprietà: proptest.** Un test di proprietà enuncia una regola che deve valere per
*ogni* input (per esempio "allocare n buffer conta n allocazioni e la loro dimensione totale in
byte") e proptest la verifica su centinaia di input casuali. Quando trova un errore **riduce**
l'input al caso più semplice che fallisce ancora, e ne salva il seme in un file
`proptest-regressions/` accanto al test: quei file si committano, così il caso viene rieseguito
per sempre. Lo usiamo senza le sue funzionalità predefinite (`fork` e `timeout` porterebbero altri
crate che non ci servono).

#### Aiuti dei test condivisi di `orchestra-ui` e `orchestra-app`

Quarta revisione del codice (2026-12-01, punti B1 e C3, approvati dal proprietario). I due crate
dell'interfaccia non avevano un modulo `tests/common`, a differenza di `core-model`, `io`,
`playback` e `test-scores`, e i loro file di test ripetevano gli stessi aiuti: `theme()` (Studio
chiaro) in dieci file, `rgba()` in quattro, `ctrl()`, `NONE` e `middle()` in tre ciascuno;
nell'applicazione, `demo()` in cinque file, `press()` e `PRIMARY` in tre. Ognuno ora sta una volta
sola in `crates/ui/tests/common/mod.rs` o `crates/app/tests/common/mod.rs`, che un file di test
include con

```rust
mod common;
use common::{rgba, theme};
```

Si sono spostati solo gli aiuti con lo stesso corpo **e lo stesso significato** (la regola della
terza revisione): gli aiuti con lo stesso nome che in ogni file significano altro (la dimensione di
una finestra, un banco di prova, un `press` di un solo tasto con nome, `PRIMARY` con o senza altri
tasti) restano dove sono. Come in `playback`, il modulo permette `dead_code`, perché ogni file di
test è un crate a sé e usa solo alcuni aiuti.

`ThemeTexts::file_templates` dell'editor dei temi esisteva perché un test controllasse nelle sei
lingue i testi con valori dei file di tema, ma nessun test la chiamava: una traduzione che avesse
perso `$file` o `$count` dal resoconto dell'importazione non sarebbe stata scoperta. Il test
`the_texts_exist_in_the_six_languages` di `crates/app/tests/theme.rs` ora li controlla tutti (ogni
variabile al suo posto esattamente una volta); con un conteggio sbagliato iniettato fallisce.

### Gli hook di Claude Code

Il file `.claude/settings.json` del progetto configura tre hook (e il sandbox, vedi l'ultima
sezione):

- **PostToolUse su Edit/Write**: quando Claude scrive un file `.rs`, `rustfmt` lo formatta subito.
  L'hook legge il percorso del file dal JSON che riceve sullo standard input:

```sh
FILE=$(jq -r '.tool_input.file_path // empty'); case "$FILE" in *.rs) rustfmt "$FILE" 2>/dev/null ;; esac; exit 0
```

- **UserPromptSubmit**: quando inizia un nuovo turno, `scripts/turn-start.sh` fotografa il
  working tree e salva l'identificativo dell'albero git in `.git/claude-turn-start-<sessione>`.
  La foto la scatta `scripts/worktree-snapshot.sh` con una copia temporanea dell'indice
  (`git add -A` dentro la copia, poi `git write-tree`), così HEAD, branch, indice vero e stash non
  vengono mai toccati.
- **Stop**: quando Claude sta per chiudere il turno, `scripts/check-docs-updated.sh` scatta una
  nuova foto e la confronta con quella di inizio turno, così vede esattamente i file cambiati *in
  questo turno*, compresi quelli committati durante il turno. Se è cambiato un sorgente (`.rs`,
  `.toml`, `.ftl` sotto `crates/` o `xtask/`; il `Cargo.toml` della radice, `deny.toml`,
  `clippy.toml`, `rustfmt.toml`, `.cargo/config.toml`; i workflow della CI, `scripts/*.sh` e
  `.githooks/`, cioè tutto ciò che questi documenti spiegano, tranne `Cargo.lock` e `spikes/`) e
  `DOCUMENTAZIONE.md` o `DOCUMENTATION.md` non sono
  stati toccati, oppure hanno strutture diverse, risponde `{"decision": "block", "reason": …}` e
  Claude deve sistemare prima di finire. Un indicatore `stop_hook_active` evita un ciclo infinito.
  Senza foto ripiega su tutte le modifiche del branch rispetto a `origin/main`: era il progetto
  originale, e le prove della Fase 0 ne hanno mostrato il difetto: una volta toccati i documenti
  in un punto qualsiasi del branch, non bloccava più nulla.

### L'hook commit-msg

`.githooks/commit-msg` rifiuta ogni commit senza un trailer `User-visible: yes` o
`User-visible: no`; con `yes` il commit deve cambiare anche i sorgenti di entrambe le guide
(`docs/guide/it/` e `docs/guide/en/`). I commit di merge, revert e fixup sono esentati; lo
decide solo la riga dell'**oggetto**, quindi una riga del corpo che inizia con "Merge" non spegne
il controllo. Lo script gira in modalità rigorosa (`set -euo pipefail`). Un amend
(`git commit --amend`) sostituisce HEAD, quindi le modifiche alle guide possono essere già in HEAD
e non di nuovo nell'area di staging: git non dice all'hook che si tratta di un amend, quindi
quando l'oggetto è uguale a quello di HEAD l'hook confronta l'indice anche con il genitore di HEAD.

Git riconosce i trailer solo nell'**ultimo paragrafo** del messaggio, quindi `User-visible` deve
stare nello stesso blocco degli altri trailer:

```text
Add i18n infrastructure (step 9)

Longer explanation of the change.

User-visible: no
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
```

Git non versiona `.git/config`, quindi ogni clone deve eseguire `cargo xtask setup` una volta per
attivare l'hook.

### Integrazione continua

`.github/workflows/ci.yml` parte a ogni push su qualunque branch, a richiesta (`workflow_dispatch`)
e **una volta alla settimana su `main`**, il lunedì alle 06:00 UTC:

```yaml
schedule:
  - cron: "0 6 * * 1"
```

Perché un run settimanale se il codice non è cambiato? Perché cambia il mondo intorno: GitHub
aggiorna le immagini dei runner, e il database degli avvisi di sicurezza RustSec che `cargo deny`
scarica si arricchisce di nuove voci. Senza questo run una piattaforma potrebbe diventare rossa in
silenzio e ce ne accorgeremmo solo alla pull request successiva. Valgono due regole di GitHub:
l'email di fallimento arriva a chi ha modificato per ultimo la riga `cron`, e i run programmati
vengono disattivati dopo 60 giorni senza attività nel repository (GitHub avvisa prima via email).

I job:

- **check**, su `ubuntu-latest`, `windows-latest` e `macos-latest`: installa Rust 1.99.1 (la stessa
  versione di `rust-version`), ripristina la cache di compilazione, installa `cargo-nextest` e
  `cargo-deny` già compilati ed esegue `cargo xtask check`. Le tre piattaforme girano in modo
  indipendente (`fail-fast: false`), così un errore su Windows non nasconde quello su macOS;
- **guides**, su Linux: installa Typst 0.15.1, esegue `cargo xtask guides` (che prima compila
  `orchestra-app` e disegna gli screenshot) e carica `GUIDA.pdf` e `GUIDE.pdf` come artefatto
  `user-guides` e i file PNG come artefatto `screenshots`, entrambi conservati per 30 giorni;
- **bench-shard**, su Linux, quattro job in parallelo (ADR-0069): ognuno installa Valgrind
  (`apt-get`) e il `gungraun-runner` già compilato della versione fissata, esegue
  `cargo xtask bench --shard <n>/4` e carica i numeri (con un `summary.json` per benchmark) come
  artefatto `benchmarks-<n>`. Su ogni branch tranne `main` aggiunge `--compare origin/main`, il
  controllo dei peggioramenti di ADR-0017 (con tutta la cronologia git, `fetch-depth: 0`, perché
  serve la base comune), e salta la misura se lo stesso codice è già passato;
- **bench**, il controllo obbligatorio: aspetta le quattro parti, scrive i loro numeri nella pagina
  di riepilogo dell'esecuzione (solo il confronto, quando c'è) e passa solo se sono riuscite tutte.
  Gira anche quando una parte fallisce (`if: always()`), perché GitHub conterebbe come superato un
  controllo obbligatorio saltato. Su Windows e macOS anche il job **check** esegue `cargo xtask bench`, che lì si
  limita a compilare i benchmark.

Ogni job ha un `timeout-minutes` (check 45, guides 30, bench-shard 60, bench 10): senza, GitHub
aspetta sei ore prima di fermare un job bloccato (un test chiuso in un ciclo, un runner che non risponde più). I
valori sono qualche volta la durata normale più lunga (circa 10 minuti per un check su Windows senza
cache, da 21 a 30 per una parte dei benchmark), così un runner lento finisce comunque e uno bloccato si
ferma presto.

Usiamo solo i runner standard ospitati da GitHub: sono gratuiti per i repository pubblici, mentre
quelli più grandi si pagano anche lì. Ogni action di terzi è fissata con l'hash completo del commit,
con il tag in un commento, perché un tag può essere spostato da chi controlla il repository
dell'action:

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
```

Il workflow ha solo accesso in lettura al repository, e un push più recente sullo stesso branch
annulla l'esecuzione precedente. Il nome dell'evento fa parte del gruppo di annullamento
(`ci-${{ github.ref }}-${{ github.event_name }}`), così un merge in `main` e il run settimanale non
si annullano mai a vicenda.

## Le guide per l'utente

Le guide per l'utente sono scritte in Typst. `docs/guide/template.typ` definisce tutto l'aspetto
una volta sola: una copertina blu inchiostro con il logo di Orchestra in bianco, intestazioni
correnti, aperture di capitolo con un grande numero color ottone, blocchi di
codice, riquadri "nota"/"suggerimento"/"attenzione" e una funzione `screenshot` che incornicia
un'immagine e aggiunge la didascalia. Le due guide si limitano a importarlo:

```typ
#import "/docs/guide/template.typ": guide

#show: guide.with(
  title: "Orchestra",
  // subtitle, edition, lang: set by each guide in its own language
)

#include "chapters/01-introduction.typ"
#include "chapters/02-first-piece.typ"
#include "chapters/03-reading-and-selecting.typ"
#include "chapters/04-writing-music.typ"
#include "chapters/05-projects-and-files.typ"
#include "chapters/06-preferences.typ"
```

`docs/guide/it/` e `docs/guide/en/` contengono gli stessi file con gli stessi capitoli. Gli
screenshot sono generati senza display dall'applicazione (`cargo xtask screenshots`, ADR-0041), in
inglese e nel tema scuro di Studio, condivisi dalle due guide e inclusi come
`/dist/screenshots/<nome>.png` con `screenshot(percorso, didascalia, width: …)`
(una cornice, una didascalia, e una larghezza minore di quella della pagina per le scene da 640
pixel, così una finestra di dialogo non è disegnata più grande di una finestra). Lo
`screenshot-placeholder` delle prime edizioni è stato tolto in F2.15, quando ogni capitolo ha avuto
le sue immagini; un'immagine che non esiste ferma Typst, quindi il job delle guide nella CI le
controlla. Le parole di Typst ("Figura",
"Indice") seguono l'impostazione `lang`, quindi il template non contiene testo in nessuna lingua.

**I capitoli** (F2.24a). Prima tutto, tranne le Preferenze, stava in un solo capitolo di 10 000 parole. Ora il capitolo 1 è il
programma con la sua finestra, il 3 leggere e selezionare, il 4 scrivere, il 5 progetti e file, il 6 le Preferenze. I testi
invecchiati (un'anteprima "senza vista della partitura") sono stati corretti, e la guida dice che cosa non si può ancora
scrivere.

**Il primo brano** (capitolo 2) accompagna il lettore per quattro battute di pianoforte, tasto per tasto. Istruzioni così
diventano sbagliate in silenzio quando il programma cambia, perciò i tasti sono premuti davvero da
`crates/app/src/screenshots/first_piece.rs`:

```rust
const MELODY: &[(char, Modifiers)] = &[
    ('n', PLAIN),
    ('g', PLAIN),
    // …
];
```

Una lista per ogni tappa (la melodia, la seconda voce, la mano sinistra, l'espressione), digitata nella finestra principale a
partire da un progetto vuoto: le stesse liste producono le tre immagini del capitolo e sono controllate da due test, che
leggono nel documento la musica scritta e annullano e ripristinano tutto. Dove il capitolo dice "fai clic", le scene usano i
tasti che selezionano la stessa cosa. Il capitolo e le liste si cambiano insieme.

`cargo xtask guides` disegna gli screenshot, poi compila entrambi i PDF in `dist/` con `--ignore-system-fonts`, così vengono
usati solo i font di `assets/fonts/` e il risultato è identico su ogni macchina. I PDF non si
committano mai: la CI li pubblica come artefatti.

### Il logo e i temi

`assets/logo/orchestra-logo.svg` è l'unico logo di Orchestra (ADR-0014): la sua forma non cambia
mai, solo il colore. Nel disegno originale la scritta era ancora testo nel font Alte Haas Grotesk,
che su qualunque computer senza quel font verrebbe sostituito da un altro; per questo la versione
nel repository è stata ricavata dall'esportazione PDF fatta dall'autore con `pdftocairo -svg`, che
trasforma i caratteri in tracciati: resa a 1000 × 1000 px, differisce dall'originale in 0 pixel.
Tutto il file è riempito con un solo colore, `#000000`, e ricolorarlo significa sostituire quella
stringa prima del disegno. Il template delle guide fa esattamente questo:

```typ
#let logo(colour, width: 100%) = {
  let svg = read("/assets/logo/orchestra-logo.svg").replace("#000000", colour.to-hex())
  image(bytes(svg), format: "svg", width: width)
}
```

Lo stesso ADR stabilisce che il programma ha un tema chiaro e uno scuro fin dal primo widget:
widget e renderer non usano mai colori scritti nel codice, solo i token semantici del tema attivo;
in modo predefinito si segue il sistema operativo, e la partitura può seguire il tema oppure
restare su carta bianca.

A differenza del codice, il logo **non** è sotto GPL: tutti i diritti riservati (decisione del
proprietario). Lo dice il README del repository, e il logo sta solo in `assets/logo/`, così una
distribuzione che richiede grafica interamente libera può sostituirlo senza toccare il codice.

### I font inclusi

`assets/fonts/` contiene quattro famiglie, tutte con licenza SIL Open Font License 1.1 (verificata
tramite l'API di GitHub e annotata con versioni e fonti in `assets/fonts/README.md`): Source Serif
4 per il testo, Inter per i titoli, JetBrains Mono per il codice e Bravura (con Bravura Text), il
font di riferimento dello standard SMuFL per i font musicali, che userà anche il motore di
notazione.

## Prototipi di valutazione

`spikes/` è un workspace Cargo separato con prototipi a tempo limitato: quelli della Fase 0, Passo
13 e il prototipo della memorizzazione del modello del passo F1.06. È escluso dal workspace
principale (`exclude = ["spikes"]` nel `Cargo.toml` della radice), non viene mai compilato da
`cargo xtask check` né dalla CI e non viene mai distribuito: il suo compito era misurare e decidere.
Le decisioni e tutti i numeri sono negli ADR-0011, ADR-0012 e ADR-0022 (con
`spikes/model/ANALYSIS.md`); questa sezione spiega come rieseguire i prototipi.

### Il prototipo dell'interfaccia grafica

`spikes/scene` è la scena di prova comune: esattamente 2000 glifi SMuFL di Bravura su 10 righi,
una barra dei menu, una frase per ogni lingua dell'interfaccia in Inter e un percorso
deterministico di 120 viste che scorrono e cambiano zoom. Quattro candidati (`gui-own`,
`gui-iced`, `gui-egui`, `gui-slint`) la disegnavano in modalità `headless` (PNG senza alcuna
finestra) e `bench` (tempi dei fotogrammi sulla CPU).

I quattro candidati sono stati rimossi dalla quarta revisione del codice (2026-12-01, C5,
approvata dal proprietario): l'ADR-0012 ha deciso da tempo, nessun documento li citava per
percorso, e lo stesso `spikes/Cargo.toml` dice di buttare il codice dopo la decisione. Restano
nella storia, per esempio al tag `pre-refactor-2026-12-01`:

```sh
git show pre-refactor-2026-12-01:spikes/gui-own/src/render.rs
```

`spikes/scene` resta, perché l'ADR-0012 e l'ADR-0039 la citano. Due lezioni vanno conservate.
Primo, i glifi musicali vanno disegnati come contorni messi in cache, mai come "testo" ricomposto a
ogni fotogramma: in iced questo da solo ha portato i fotogrammi da 243 ms a 29 ms. Secondo, ogni
toolkit aveva comunque bisogno di un nostro renderer per la partitura (egui non sa riempire forme
concave, Slint non ha una tela), ed è uno dei motivi per cui l'ADR-0012 ha scelto di non usare
alcun toolkit. `gui-own/src/render.rs` era il renderer tiny-skia su cui si basava la decisione: i
contorni dei glifi letti una volta sola, messi in cache per carattere, e al momento del disegno
solo trasformati e riempiti.

### Il prototipo dell'hosting dei plugin

`spikes/plugin-host` è un unico eseguibile con tre ruoli: `scan`, `host` e `bridge`. L'host avvia
un processo bridge per ogni plugin, condivide con lui un file mappato in memoria per l'audio e fa
partire ogni blocco con un byte sullo stdin del bridge; il bridge risponde con un byte su una
copia privata del suo stdout (i plugin stampano su stdout, quindi il descrittore 1 viene deviato
su stderr). L'host misura l'andata e ritorno, uccide il bridge a metà del flusso, verifica di
sopravvivere e lo riavvia. Una modalità `gui` apre l'editor del plugin in una finestra X11 separata
che appartiene al bridge.

```sh
cd spikes
./target/release/plugin-host scan
./target/release/plugin-host host lv2 "Compressor Stereo"
./target/release/plugin-host gui vst3 "ZL Equalizer 2" 60
```

Il prototipo usava truce-rack dentro il bridge; l'ADR-0011 ha deciso invece di scrivere un nostro
strato di host sugli stessi binding di basso livello, mantenendo l'architettura a bridge che le
misure hanno confermato.

### Il prototipo della memorizzazione del modello

`spikes/model` (passo F1.06) confronta tre modi di memorizzare gli eventi di una voce, con i veri
tipi di `core-time`: P1, un vettore per voce ordinato per posizione assoluta; P2, un blocco per
battuta con scostamenti relativi alla battuta, battute indicate dal numero; P3, gli stessi blocchi
indicizzati da ID di battuta stabili dietro `Arc`. `src/lib.rs` genera due partiture deterministiche
(100 battute × 10 righi, 8 690 note; 1 000 battute × 30 righi, 255 776 note) e le modifiche della
mappa dei metri, `tests/agree.rs` controlla che i tre contengano la stessa musica dopo ogni
operazione, `benches/model.rs` conta le istruzioni e `src/bin/report.rs` misura memoria,
allocazioni e tempi reali:

```sh
cd spikes
cargo test --release -p model
GUNGRAUN_ENVS=TMPDIR cargo bench -p model
cargo run --release -p model --bin report
```

Il workspace `spikes` toglie i simboli dai binari release, quindi il suo `[profile.bench]` li
mantiene: Callgrind trova la funzione misurata per nome, e senza simboli ogni conteggio è 0. I numeri
e la scelta di P3 sono in `spikes/model/ANALYSIS.md` e in ADR-0022.

### Il prototipo del formato del file

`spikes/fileformat` (passo F1.15) misura le codifiche candidate del file di progetto sulle vere
partiture normale e pesante dei test di `core-model`: ne usava il generatore
(`crates/core-model/tests/common/score.rs`, incluso con `#[path]`; da F1.16 dipende dal preset
"plain" di `orchestra-test-scores`, con lo stesso risultato), legge il contenuto delle voci tramite
l'API pubblica del modello in uno schema del file fatto di struct semplici con le derive di serde,
e lo scrive in JSON (strutturato, compatto e indentato), RON e postcard, con e senza deflate. Per
ognuna stampa la dimensione e il tempo reale di scrittura, di rilettura nello schema tipizzato e di
rilettura passando da `serde_json::Value` (il percorso di un file che viene migrato):

```sh
cd spikes
cargo run --release -p fileformat
```

I numeri e le scoperte (l'albero generico di RON non sa rileggere gli enum, postcard non si
descrive da solo) sono in `spikes/fileformat/RESULTS.md` e in ADR-0029.

### Il prototipo dei mattoni dell'interfaccia

`spikes/gui-blocks` (passo F2.01) mette insieme in un solo binario tutti i mattoni di ADR-0012,
prima che uno qualsiasi di loro entri nel workspace: `winit`, `softbuffer`, `tiny-skia`, `skrifa`,
`harfrust`, `accesskit` con `accesskit_winit`, `rfd` e, su macOS, `muda`. Con ciascuno fa quanto
basta perché il linker lo tenga. Sagoma con harfrust una riga di testo in Inter e ne disegna i
contorni letti da skrifa, e fa lo stesso con alcuni glifi di Bravura:

```rust
let shaper = ShaperFont::new(font);
let mut buffer = Buffer::new();
buffer.push_str(text);
buffer.guess_segment_properties();
harfrust::shape(&shaper, &mut buffer, ShapeOptions::new()).expect("shaping failed");
let scaler = ScalerFont::unhinted(font.clone(), Some(ppem));
```

Lo stesso `skrifa::Font` serve sia al sagomatore sia allo scaler: per questo ADR-0036 tiene skrifa
e toglie ttf-parser. La modalità `headless` scrive l'immagine in un PNG. La modalità `window` la
mostra con winit e softbuffer, pubblica un albero AccessKit di due nodi e apre la finestra di
dialogo nativa dei file premendo `O`. Alcune feature di Cargo (`a11y`, `dialogs`, `csd`,
`dialogs-ashpd`) tolgono dei mattoni, così si misura quanto costa ciascuno:

```sh
cd spikes
cargo build --release -p gui-blocks
./target/release/gui-blocks headless out/blocks.png
./target/release/gui-blocks window
cargo build --release -p gui-blocks --no-default-features --features dialogs,csd
```

Le dimensioni, il numero di crate per piattaforma, i tempi di compilazione, le librerie caricate
durante l'esecuzione e le versioni doppie segnalate da `cargo deny` sono in
`spikes/gui-blocks/RESULTS.md`. Le scelte fatte su queste misure sono in ADR-0036. Le librerie
sono registrate in `docs/native-deps.md`.
Per il passo F2.02b il prototipo ha avuto un modo `theme` e tre feature, una per ogni candidato
alla lettura della preferenza chiaro/scuro del sistema: `theme-zbus` (il nostro codice su `zbus`),
`theme-darklight` e `theme-mundy`. `gui-blocks theme` stampa la preferenza, poi ogni cambio. I
numeri sono nello stesso `RESULTS.md`, la scelta in ADR-0038.

### Lo spike del renderer GPU

`spikes/gpu-render` (passo F2.06) risponde a una domanda prima che codice GPU entri nel workspace:
un renderer GPU vale il suo costo, e quale? Disegna la scena di riferimento di F2.03 (10 righi ×
20 battute a 1920 × 1080, più un pannello di widget con l'ombra) con quattro renderer: il nostro
`CpuRenderer` su `tiny-skia` (con segmenti e danni, esattamente come lo usa il prodotto),
`vello_cpu` (su un thread e su più), `vello` su `wgpu` 30 (compute shader sulla GPU) e
`vello_hybrid` su `wgpu` 29 (strisce sulla CPU, riempimento sulla GPU). La scena è descritta una
volta sola come elenco di operazioni semplici, così ogni renderer disegna esattamente la stessa
cosa:

```rust
pub enum Op {
    Rect(Rect, ColorToken),
    RoundRect(Rect, f64, ColorToken),
    StrokeRoundRect(Rect, f64, f64, ColorToken),
    Ellipse { cx: f64, cy: f64, a: f64, b: f64, color: ColorToken },
    Shadow(Rect, f64, f64, ColorToken),
}
```

`gpu-render bench` misura, per ogni renderer in un processo nuovo, l'avvio (apertura della GPU,
compilazione degli shader, primo fotogramma), la memoria e tre casi da 300 fotogrammi: il
fotogramma intero, una nota che si sposta, lo scorrimento con zoom, a 1920 × 1080 e, con `--scale 2`, a 3840 × 2160 (uno schermo 4K). Scrive un PNG per renderer,
per controllare che disegnino tutti la stessa immagine. `vello` e `vello_hybrid` vogliono due
versioni principali diverse di `wgpu`, quindi `run.sh` compila tre varianti del binario e le
esegue tutte; `gpu-render window` apre una finestra che scorre di continuo, per giudicare la
fluidità a occhio:

```sh
cd spikes
./gpu-render/run.sh 300
out/gpu-render/bin/gpu-render-gpu window vello
out/gpu-render/bin/gpu-render-hybrid window hybrid
```

Le misure GPU vanno prese fuori dalla sandbox di Claude Code, che non ha GPU (lì wgpu ripiega su
un driver software; il rapporto stampa il nome dell'adattatore). I numeri sono in
`spikes/gpu-render/RESULTS.md`. La decisione è ADR-0042: per ora niente GPU (a 1080p non era più
veloce del miglior renderer su CPU, e costa tempo di avvio, memoria, crate e dimensione del
binario). La sua scelta di `vello_cpu` è stata annullata da ADR-0043: i numeri di `tiny-skia`
nello spike comprendevano un'ombra ricalcolata a ogni fotogramma, e senza di essa `tiny-skia` era
altrettanto veloce (vedi la correzione in `RESULTS.md`).

### Lo spike dell'incisione

`spikes/engraving` (passo F2.16) fa un prototipo della catena dell'incisione prima di scrivere
`notation-layout`: i quattro stadi di ADR-0056 sul modello vero, con le loro cache e il loro
aggiornamento incrementale a partire dal `ChangeSet` vero. L'incisione in sé è finta dove non
cambia la forma del costo (larghezze dei glifi costanti, travature dritte) e vera dove la cambia
(ogni evento e ogni nota si leggono dal modello, le alterazioni seguono lo stato della battuta, la
spaziatura segue le molle di Gourlay, le interruzioni risolvono forze vere). Il cuore è
`Engraver::apply`, che trasforma un `ChangeSet` nelle celle, colonne e sistemi da ricalcolare; una
cella si ricalcola quando è stata modificata o quando è cambiato il contesto che legge (chiave,
armatura, lunghezza della battuta, alterazioni portate dalle legature di valore):

```rust
let needs = forced || {
    let ctx = context_of(doc, &self.staves[s], BarIndex::new(b as u32), previous);
    self.cells.get(&key).is_none_or(|c| c.ctx_in != ctx)
};
```

Tre modi di farlo girare:

```sh
cd spikes
cargo test --release -p engraving                     # the oracle: incremental = from scratch
cargo run --release -p engraving --bin measure        # times, memory, what each edit recomputed
GUNGRAUN_ENVS=TMPDIR cargo bench -p engraving         # instruction counts (Callgrind)
```

`tests/oracle.rs` esegue una sequenza di modifiche e di annullamenti e, dopo ciascuno, confronta
ogni cache con un'incisione da zero del documento modificato, bit per bit. Dentro il sandbox di
Claude Code Valgrind non può scrivere in `/tmp`: `GUNGRAUN_ENVS=TMPDIR` fa passare la cartella
temporanea del sandbox attraverso Gungraun, che altrimenti svuota l'ambiente (`cargo xtask bench`
fa lo stesso). L'analisi, le fonti e tutti i numeri stanno in `spikes/engraving/ANALYSIS.md`; la
decisione è ADR-0056.

## Lezioni della Fase 0

Cose non ovvie che fanno perdere tempo la prima volta che le si incontra:

- **Il sandbox di Claude Code** filtra il traffico di rete con un proxy HTTP. SSH (`git push` sulla
  porta 22) e il token di `gh` nel portachiavi di sistema (raggiunto via D-Bus) lì dentro non
  funzionano, quindi `git push`, `git fetch`, `git pull`, `git ls-remote` e `gh` sono elencati in
  `sandbox.excludedCommands`. Vale solo per un comando eseguito *da solo*: `cd … && git push` resta
  nel sandbox e fallisce.
- Nel sandbox `~/.cargo`, `~/.rustup` e `.git/config` sono in sola lettura. Le nuove dipendenze si
  scaricano con `cargo fetch` (eseguito da solo, perché è in `sandbox.excludedCommands`; dopo,
  le compilazioni funzionano con `--offline`), gli aggiornamenti della toolchain li fa il proprietario con
  `rustup update stable`, e `cargo xtask setup` si esegue fuori dal sandbox.
- La CI mette in cache `target/` con rust-cache, che elimina i file che non riconosce come
  prodotti della compilazione: il database di cargo-deny che teniamo in `target/advisory-dbs` è
  tornato vuoto alla seconda esecuzione e `cargo deny` è fallito con "failed to load any
  advisories". Il workflow ora cancella quella cartella prima di `cargo xtask check`.
- `gh` dentro una pipeline (`gh … | grep`) gira nel sandbox, senza il suo token: GitHub allora
  risponde come a un utente anonimo (60 richieste l'ora, niente accesso ai log dei job). Esegui
  `gh` da solo.
- I trailer dei commit devono stare nell'ultimo paragrafo del messaggio (vedi l'hook commit-msg).
- `rustfmt` su un singolo file fallisce se quel file dichiara un `mod` il cui file non esiste
  ancora, quindi l'hook di formattazione lo salta in silenzio: scrivi i file dei moduli prima
  della riga `mod` che li usa, oppure esegui `cargo fmt --all` dopo (`cargo xtask check` se ne
  accorge comunque).
- I collegamenti interlingua di Wikipedia sono un buon punto di partenza per la terminologia, ma
  possono trarre in inganno: l'inglese "Bar (music)" punta allo spagnolo "Barra de compás", che è
  la *stanghetta*; la battuta è *compás*. I cataloghi di traduzione dei programmi (MuseScore,
  Ardour) sono una prova migliore di ciò che gli utenti leggono davvero.
- In Typst un solo `*` è grassetto e `_` è corsivo; `**testo**` produce un grassetto vuoto e un
  avviso.
