# Piano di implementazione V0.2 — Persistence

**Stato: progettazione.** Nessuna delle fasi implementative è conclusa.
Riferimenti: [design](./design.md), [ADR-009](../../adr/009-durabilita.md),
[contratto di partenza](../../../tests/contract.rs).

## Risultato atteso e ambito

Un'applicazione scrive, chiude il processo e riapre la stessa directory
recuperando lo stato confermato. Il motore volatile continua a funzionare
senza file. Sono esclusi transazioni multi-operazione, scrittori concorrenti,
replica, documenti, indici, rete e migrazione da formati sperimentali.

## Ordine di lavoro e verifiche

### 1. Stabilizzare il contratto

Riesaminare ADR-009 e le decisioni aperte nel design. Definire apertura,
lock, limiti, errori, piattaforme e formato. Preparare esempi binari con
risultato atteso indipendente dal futuro encoder.

**Verifica:** specificare per ogni errore se l'istanza resta utilizzabile,
se l'operazione può riapparire e come recuperare. Approvare le decisioni
prima di promettere compatibilità del formato.

### 2. Implementare il codec WAL

Separare codifica e lettura dei record dall'accesso ai file. Distinguere
fine pulita, coda incompleta, errore I/O e corruzione.

**Verifica:** confrontare i byte con gli esempi di riferimento. Provare
chiavi multibyte, byte non UTF-8 nei valori, valori vuoti, limiti, overflow,
opcode e versioni ignoti, checksum alterati e tagli a ogni offset.

### 3. Implementare apertura e replay

Acquisire il lock, inizializzare o verificare i file, ricostruire uno
storage temporaneo e pubblicarlo solo a recupero completato. Partire con
WAL a base zero e log di prova prodotti nella fase 2.

**Verifica:** doppia apertura rifiutata, lock rilasciato anche dopo errore,
due riaperture identiche senza append, coda riparata seguita da un nuovo
record leggibile, corruzione interna rifiutata senza modificare il file.

### 4. Integrare le scritture nel Core

Separare validazione e applicazione nello storage senza duplicare le regole.
Inserire la sincronizzazione del WAL fra i due passaggi. Riutilizzare i
casi di contratto della V0.1 nelle due modalità con directory isolate.

**Verifica:** in un processo scrivere, aggiornare, eliminare e reinserire;
in un altro verificare valori e assenze. Duplicati, aggiornamenti falliti e
delete assenti non cambiano né stato né lunghezza del log. Simulare errori
di append, flush e sync e verificare il blocco dell'istanza.

### 5. Aggiungere snapshot e compattazione

Introdurre checkpoint e rotazione secondo il protocollo del design.

**Verifica:** confrontare recupero da WAL completo e da snapshot più
modifiche successive. Interrompere prima e dopo ogni rinomina e sincronizzazione
di directory. Provare snapshot vuoto, corrotto, mancante dopo rotazione,
due checkpoint consecutivi e cancellazioni che non devono riapparire.

### 6. Validare il rilascio

Usare processi separati e punti di arresto deterministici, senza affidarsi
a ritardi temporali. Fermare il processo senza distruttori prima dell'append,
durante la scrittura, dopo sync e dopo conferma. Confrontare il recupero
con la matrice ADR-009. Il solo arresto del processo non simula un blackout:
documentare a parte le garanzie effettivamente verificate sul filesystem.

## Criteri di accettazione

- [ ] Modalità volatile senza file e contratto CRUD V0.1 preservato.
- [ ] Riapertura da altro processo e recupero delle mutazioni confermate.
- [ ] Errori di dominio senza effetti; errori I/O e corruzione distinguibili.
- [ ] Nessuno stato parziale esposto dopo apertura fallita.
- [ ] Snapshot e compattazione verificati anche a fronte di interruzioni.
- [ ] Esempio pubblico eseguibile, limiti e incompatibilità documentati.
- [ ] `cargo build --release --locked`, `cargo test --locked`, `cargo fmt --check`
      e `cargo clippy --locked --all-targets -- -D warnings` superati.

Aggiornare versione e stato della roadmap solo alla verifica del rilascio.
