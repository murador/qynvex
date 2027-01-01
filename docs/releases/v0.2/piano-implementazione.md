# Piano di implementazione V0.2 — Reliable Persistence

**Stato: progettazione.** Nessuna delle fasi implementative è conclusa.
Riferimenti: [design](./design.md), [registro ADR](../../adr/README.md),
[contratto di partenza](../../../tests/contract.rs).

## Risultato atteso e ambito

Un'applicazione scrive, chiude il processo e riapre la stessa directory
recuperando lo stato confermato. Il motore volatile continua a funzionare
senza file. Sono esclusi transazioni multi-operazione, scrittori concorrenti,
replica, documenti, indici, rete e migrazione da formati sperimentali.

## Ordine di lavoro e verifiche

M0–M6 sono obbligatorie (P0). Le proprietà
[H1–H5](../../architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md#8-proprietà-formali-e-test)
sono obiettivi da verificare, non risultati già ottenuti.

### M0 — Stabilizzare il contratto

Chiudere i [punti aperti](./design.md#da-chiudere-in-m0), confermare il
protocollo snapshot-WAL e trasformare i [vettori di riferimento](../../architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md#47-vettori-binari-iniziali-di-riferimento)
in fixture immutabili per header, record e snapshot.

**Verifica:** specificare per ogni errore se l'istanza resta utilizzabile,
se l'operazione può riapparire e come recuperare. Approvare le decisioni
prima di promettere compatibilità del formato.

### M1 — Implementare il codec WAL

Separare codifica e lettura dei record dall'accesso ai file. Distinguere
fine pulita, coda incompleta, errore I/O e corruzione.

**Verifica:** confrontare i byte con gli esempi di riferimento. Provare
chiavi multibyte, byte non UTF-8 nei valori, valori vuoti, limiti, overflow,
opcode e versioni ignoti, checksum alterati e tagli a ogni offset.

### M2 — Separare creazione e apertura, acquisire il lock

Implementare il [protocollo di creazione](./design.md#creazione-durevole)
e l'accesso esclusivo ai file esistenti. Non esporre istanze prima del recupero.

**Verifica (H4):** seconda apertura rifiutata nello stesso processo e fra
processi; lock rilasciato dopo chiusura, errore e crash. Provare percorso
esistente anche vuoto, padre assente e interruzioni a ogni passo di `create`.
Verificare che `open` non ricrei `LOCK` o `wal` mancanti.

### M3 — Ricostruire lo stato dal WAL

Partire con base zero e log di prova del codec. Pubblicare lo storage
temporaneo solo dopo il replay e le sincronizzazioni.

**Verifica:** due riaperture identiche senza append; sola coda incompleta
ammessa troncata e sincronizzata, seguita da un nuovo record leggibile.
Rifiutare corruzione interna, LSN non consecutivi e replay incompatibile
senza saltare record. Distinguere un errore di lettura da EOF.

### M4 — Integrare le scritture nel Core

Separare validazione e applicazione nello storage senza duplicare le regole.
Inserire la sincronizzazione del WAL fra i due passaggi. Riutilizzare i
casi di contratto della V0.1 nelle due modalità con directory isolate.

**Verifica (H1, H2, H5):** in un processo scrivere, aggiornare, eliminare e reinserire;
in un altro verificare valori e assenze. Duplicati, aggiornamenti falliti e
delete assenti e rifiuti per limiti non cambiano stato, WAL o LSN.
Simulare errori di append, flush e sync e verificare `CommitUncertain`,
poi `RecoveryRequired` anche per le letture.

### M5 — Aggiungere snapshot, checkpoint esplicito e compattazione

Introdurre checkpoint e rotazione secondo il protocollo del design.

**Verifica (H3, H5):** confrontare recupero da WAL completo e da snapshot più
modifiche successive. Interrompere prima e dopo ogni rinomina e sincronizzazione
di directory. Provare snapshot vuoto, corrotto, mancante dopo rotazione,
due checkpoint consecutivi e cancellazioni che non devono riapparire.
Rifiutare ID discordanti e WAL che non coprono il prefisso richiesto.
Verificare il blocco dopo `CheckpointUncertain` e il recupero delle
scritture confermate.

### M6 — Validare il rilascio

Usare processi separati e punti di arresto deterministici, senza affidarsi
a ritardi temporali. Fermare il processo senza distruttori prima dell'append,
durante la scrittura, dopo sync e dopo conferma. Confrontare il recupero
con la [matrice ADR-009](../../adr/009-durabilita.md). Il solo arresto del processo non simula un blackout:
documentare a parte le garanzie effettivamente verificate sul filesystem.

## Criteri di accettazione

- [ ] Modalità volatile senza file e contratto CRUD V0.1 preservato.
- [ ] Riapertura da altro processo e recupero delle mutazioni confermate.
- [ ] Errori di dominio senza effetti; errori I/O e corruzione distinguibili.
- [ ] Nessuno stato parziale esposto dopo apertura fallita.
- [ ] Snapshot e compattazione verificati anche a fronte di interruzioni.
- [ ] Qualificazione delle piattaforme documentata e benchmark riproducibili
      secondo [ADR-017](../../adr/017-benchmark.md).
- [ ] Esempio pubblico eseguibile, limiti e incompatibilità documentati.
- [ ] `cargo build --release --locked`, `cargo test --locked`, `cargo fmt --check`
      e `cargo clippy --locked --all-targets -- -D warnings` superati.

Aggiornare versione e stato della roadmap solo alla verifica del rilascio.

## Dopo la V0.2 (P1)

- **M7 — V0.2.x:** checkpoint automatico a soglia configurabile in byte,
  da tarare sui benchmark ([ADR-016](../../adr/016-checkpoint.md)).
- **M8 — Successiva:** valutare batch sincroni e letture zero-copy senza
  sostituire `get` né confondere il batch con una transazione atomica.
