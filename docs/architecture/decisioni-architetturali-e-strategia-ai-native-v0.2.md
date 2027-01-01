# Qynvex — Decisioni architetturali v0.2 e strategia AI-native

**Progetto:** DB IN RUST / Qynvex  
**Autore:** Gianfranco Murador  
**Data:** 31 dicembre 2026  
**Stato:** documento di consolidamento delle decisioni progettuali condivise; dettagli da formalizzare prima dell'implementazione  
**Repository:** [murador/qynvex](https://github.com/murador/qynvex)

---

> **Nota di lettura.** Il testo fotografa la discussione del 31 dicembre.
> Per lo stato successivo della formalizzazione consultare il
> [registro ADR](../adr/README.md), il [design](../releases/v0.2/design.md),
> il [piano V0.2](../releases/v0.2/piano-implementazione.md) e la
> [roadmap](../roadmap.md).

## 1. Visione e obiettivi

Qynvex non deve essere un database relazionale tradizionale al quale aggiungere funzionalità AI. Deve essere un motore dati progettato per la memoria, la conoscenza e il contesto utilizzati e prodotti dai sistemi di intelligenza artificiale.

La competitività non deriva dal numero di funzionalità tradizionali implementate, ma dalla combinazione di:

1. **Affidabilità:** persistenza durevole, integrità, recupero verificabile e transazioni ACID.
2. **Prestazioni:** accessi per chiave efficienti, gestione di dati binari, riduzione delle copie e costi di sincronizzazione misurabili.
3. **Semplicità:** architettura embedded, modulare, con poche dipendenze e API Rust.
4. **AI-native:** gestione di oggetti, documenti, embedding, memoria degli agenti, provenienza e costruzione del contesto.

### 1.1 Posizionamento

| Aspetto | Database relazionale tradizionale | Qynvex AI-native |
| --- | --- | --- |
| Modello logico | Tabelle e relazioni | Oggetti, documenti, dati binari, vettori |
| Schema | Generalmente esplicito | Flessibile, con validazione ove necessaria |
| Interrogazione | SQL, predicati, JOIN | API specializzate, similarità, filtri, recupero contestuale |
| Indici | Prevalentemente relazionali | Vettoriali, testuali e associativi |
| Transazioni | Record e tabelle | Oggetti, documenti, embedding e metadati |
| Utilizzatori prioritari | Applicazioni gestionali | LLM, agenti AI, RAG, sistemi scientifici |
| Strategia | General-purpose | Specializzazione AI Context & Memory Database |

Non sono obiettivi della v1.0:

- parser SQL;
- query planner relazionale general-purpose;
- implementazione di JOIN relazionali;
- normalizzazione di tabelle;
- riproduzione delle funzionalità di PostgreSQL o di altri RDBMS;
- incorporazione obbligatoria di un LLM o di uno specifico generatore di embedding.

Questa scelta non elimina la possibilità di un query engine specializzato: Qynvex deve poter interrogare e combinare contenuti semantici, testuali e metadati attraverso API adatte ai propri casi d'uso.

### 1.2 Stato verificato di partenza

Nel repository esaminato durante la discussione:

- la v0.1 è conclusa;
- il core embedded usa `HashMap<String, Vec<u8>>`;
- il motore offre `insert`, `get`, `update` e `delete`;
- il valore di `get` è una copia indipendente;
- `QynvexError` contiene `DuplicateKey` e `KeyNotFound`;
- la v0.2 è in progettazione: WAL, snapshot, recovery e durabilità non sono ancora implementati;
- ADR-009 è una proposta sulla durabilità sincrona;
- la roadmap originaria prevedeva document store, indici, ricerca vettoriale e infine query engine e rete.

Riferimenti di progetto: [design v0.2](https://github.com/murador/qynvex/blob/HEAD/docs/releases/v0.2/design.md), [piano v0.2](https://github.com/murador/qynvex/blob/HEAD/docs/releases/v0.2/piano-implementazione.md), [ADR-009](https://github.com/murador/qynvex/blob/HEAD/docs/adr/009-durabilita.md), [roadmap](https://github.com/murador/qynvex/blob/HEAD/docs/roadmap.md).

---

## 2. Architettura di riferimento

```mermaid
flowchart TD
    A["LLM · Agenti AI · RAG · Applicazioni scientifiche"] --> B["Qynvex API: Store · Retrieve · Search · Context"]
    B --> C["Object Store"]
    B --> D["Vector Search"]
    B --> E["AI Memory / Context Engine"]
    C --> F["Core Engine: Key-Value · HashMap · Transazioni"]
    D --> F
    E --> F
    F --> G["Persistence Engine: WAL · Snapshot · Recovery · CRC32C"]
    G --> H["Filesystem locale"]
```

La v0.2 interessa principalmente il Core e il Persistence Engine. Le componenti AI accedono alla persistenza tramite il Core, senza introdurre dipendenze dai modelli AI nel motore di storage.

### 2.1 Modello dati

La struttura interna iniziale rimane:

```rust
HashMap<String, Vec<u8>>
```

La HashMap è una **struttura dati interna**, non il formato logico o su disco. Le chiavi sono stringhe UTF-8; i valori sono sequenze arbitrarie di byte. L'API esistente resta:

```rust
pub fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError>;
pub fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
pub fn delete(&mut self, key: &str) -> Result<bool, QynvexError>;
```

| Categoria | Esempio di rappresentazione |
| --- | --- |
| Testo | Byte UTF-8 |
| Documento JSON | Byte serializzati |
| Embedding | Array di float serializzato con dimensione e modello |
| Immagini e file | Dati binari |
| Conversazione | Messaggi serializzati |
| Risultato scientifico | Array numerico serializzato |
| Memoria di un agente | Oggetto con metadati e provenienza |

L'accesso per chiave è mediamente O(1); la HashMap non implementa tuttavia una ricerca vettoriale efficiente. Le strutture necessarie alla ricerca saranno introdotte in componenti indipendenti.

La modalità volatile della v0.1 conserva il contratto CRUD e non è soggetta ai nuovi limiti specifici della persistenza.

---

## 3. Decisioni v0.2 — filesystem, locking e apertura

### 3.1 Piattaforme

Adottare una strategia Linux-first, non Linux-only.

| Piattaforma / filesystem | Supporto previsto |
| --- | --- |
| Linux x86-64, Ext4 | Piattaforma prioritaria da qualificare |
| Linux ARM64, Ext4 | Piattaforma prioritaria da qualificare |
| WSL2, filesystem Linux | Sviluppo e test di processo |
| Linux XFS / Btrfs | Da qualificare separatamente |
| macOS / APFS | Evoluzione futura |
| Windows nativo / NTFS | Evoluzione futura |
| NFS, SMB, filesystem di rete | Fuori dal perimetro v0.2 |

Su WSL2 utilizzare un percorso del filesystem Linux, ad esempio `~/projects/qynvex`, evitando `/mnt/c` per il database di test. Le garanzie dichiarate dipendono da filesystem, configurazione, hypervisor e dispositivo di storage che rispettano le primitive richieste. Il semplice funzionamento su una piattaforma non equivale alla qualificazione della durabilità.

### 3.2 Lock esclusivo

Usare un file stabile, distinto dal WAL:

```text
my_database/
├── LOCK
├── wal
└── snapshot       # opzionale prima del primo checkpoint
```

- MSRV proposto: Rust 1.89, che permette di usare `std::fs::File::try_lock()`.
- Acquisizione esclusiva, non bloccante; nessuna attesa indefinita.
- Conservare il descrittore del file di lock per tutta la vita dell'istanza.
- Una seconda apertura concorrente restituisce `DatabaseBusy`.
- Il sistema operativo rilascia il lock quando tutti i descrittori associati vengono chiusi, incluso in caso di crash del processo (salvo descrittori duplicati o ereditati rimasti aperti).
- La presenza di `LOCK` su disco non significa che il database sia occupato.
- Non cancellare, sostituire o ricreare `LOCK` per forzare l'apertura: si rischierebbero lock su inode distinti.
- Non permettere la sostituzione esterna dei file del database mentre un'istanza è attiva. Le garanzie presuppongono processi cooperanti.

Il lock è indipendente dai file soggetti a rotazione.

### 3.3 API di creazione e apertura

Modificare la proposta originaria di `open()` con creazione implicita, distinguendo:

```rust
pub fn new() -> Self;
pub fn create(path: impl AsRef<std::path::Path>) -> Result<Self, QynvexError>;
pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, QynvexError>;
```

| Metodo | Semantica |
| --- | --- |
| `new()` / `Default` | Istanza volatile senza filesystem |
| `create(path)` | Crea una nuova directory; fallisce se il percorso esiste già, anche se vuoto |
| `open(path)` | Apre esclusivamente un database persistente già inizializzato |

La directory padre deve già esistere. In futuro un eventuale `open_or_create()` richiederà un contratto separato. Non sovrascrivere database o directory esistenti automaticamente.

### 3.4 Creazione durevole

Ordine proposto:

1. Creare esclusivamente la nuova directory.
2. Creare il file `LOCK` e acquisire il lock; assicurare la persistenza del file.
3. Generare l'identificativo univoco del database.
4. Scrivere in `wal.tmp` un header iniziale valido con base LSN zero.
5. Sincronizzare il file temporaneo con `sync_all()`.
6. Rinominare `wal.tmp` in `wal` nella stessa directory.
7. Sincronizzare la directory del database e la directory padre.
8. Soltanto dopo il completamento restituire un'istanza operativa.

Se `open()` interviene durante la creazione, non deve esporre uno stato non inizializzato. Se ottiene il lock e trova un WAL definitivo valido dopo una creazione interrotta, deve completare le sincronizzazioni necessarie prima di accettare scritture.

**Un database senza WAL non è un database vuoto.** Se il WAL definitivo o il lock stabile mancano, l'apertura deve fallire; non ricreare i file mancanti interpretando il database come vuoto. Una creazione incompleta può lasciare artefatti da conservare per la diagnosi e da rimuovere soltanto con un intervento esplicito dopo aver verificato che si tratti realmente di un database mai inizializzato. In nessun caso rimuovere automaticamente dati potenzialmente recuperabili.

---

## 4. Decisioni v0.2 — formato binario, limiti e checksum

### 4.1 Limiti iniziali proposti

| Grandezza | Limite |
| --- | ---: |
| Chiave UTF-8 (anche vuota) | 65.536 byte (64 KiB) |
| Valore binario (anche vuoto) | 67.108.864 byte (64 MiB) |
| Numero di coppie attive | 10.000.000 |
| Snapshot serializzato, incluse intestazioni e checksum | 4 GiB |
| Singolo record WAL | 67.174.425 byte |
| File WAL, incluso header | 8 GiB |
| LSN | `u64`, da 1 a 2^64-1 |
| Versione binaria | `u16`, inizialmente 1 |

I limiti sono scelte di progetto, non benchmark. Distinguere memoria utilizzata, stato serializzato e occupazione fisica su disco: durante un checkpoint possono coesistere vecchio snapshot, WAL e file temporanei. In RAM si aggiunge l'overhead della HashMap e delle copie.

- Verificare lunghezze, conteggi, somme, conversioni e offset con aritmetica checked prima di allocare.
- Verificare preventivamente l'effetto delle mutazioni sul numero di coppie e sulla dimensione serializzata.
- Conservare le regole del contratto CRUD: duplicate insert, update assente e delete assente non alterano lo stato, non scrivono record e non consumano LSN.
- Al raggiungimento del limite WAL, rifiutare una mutazione che lo supererebbe con `CheckpointRequired` prima dell'append.
- Non riutilizzare LSN dopo il checkpoint e non consentire overflow.

```rust
let next_lsn = last_lsn
    .checked_add(1)
    .ok_or(QynvexError::LsnExhausted)?;
```

L'esaurimento dell'LSN impedisce ulteriori mutazioni ma non rende necessariamente impossibili letture o checkpoint.

### 4.2 Convenzioni di serializzazione

- Interi senza segno little-endian, senza padding.
- Lunghezze espresse in byte, non caratteri.
- Nessuna serializzazione diretta della rappresentazione in memoria di strutture Rust.
- Versionare il formato indipendentemente dal numero di release della libreria.
- Aggiungere un Database ID persistente di 128 bit (UUID v4, codificato in 16 byte in ordine convenzionale, rappresentazione raw) al formato del WAL e dello snapshot.
- Generarlo una sola volta alla creazione, conservarlo attraverso checkpoint e recovery.
- Rifiutare l'associazione di snapshot e WAL con identificativi differenti.

L'identificativo protegge dall'associazione accidentale di file appartenenti a database differenti; non autentica i dati e non rileva tutti i casi di sostituzione esterna di file.

### 4.3 Header WAL, formato v1

| Campo | Tipo | Offset | Byte |
| --- | --- | ---: | ---: |
| Magic `QWAL` | ASCII | 0 | 4 |
| Versione | u16 | 4 | 2 |
| Database ID | 16 bytes | 6 | 16 |
| Base LSN | u64 | 22 | 8 |
| CRC32C dei precedenti 30 byte | u32 | 30 | 4 |
| **Totale** | | | **34** |

### 4.4 Record WAL

| Campo | Tipo | Byte |
| --- | --- | ---: |
| LSN | u64 | 8 |
| Opcode (1 insert, 2 update, 3 delete) | u8 | 1 |
| Lunghezza chiave | u32 | 4 |
| Lunghezza valore | u32 | 4 |
| CRC32C sui precedenti 17 byte | u32 | 4 |
| Chiave UTF-8 | byte | variabile |
| Valore | byte | variabile |
| CRC32C dell'header completo e del payload | u32 | 4 |

L'header record misura 21 byte; l'overhead fisso del record è 25 byte. Per delete la lunghezza del valore è zero. Per insert e update è ammesso un valore vuoto.

Controllare l'header CRC prima di usare le lunghezze del payload. Validare poi limiti, opcode, LSN, UTF-8 e checksum finale. Il checksum finale comprende anche il CRC dell'header.

### 4.5 Snapshot

| Campo | Tipo | Byte |
| --- | --- | ---: |
| Magic `QSNP` | ASCII | 4 |
| Versione | u16 | 2 |
| Database ID | 16 bytes | 16 |
| Ultimo LSN S | u64 | 8 |
| Numero coppie | u64 | 8 |
| Coppie | record variabili | variabile |
| CRC32C di tutti i byte precedenti | u32 | 4 |

Ogni coppia contiene due lunghezze u32, seguite da chiave UTF-8 e valore binario. Ordinare le chiavi lessicograficamente per byte UTF-8 allo scopo di ottenere una serializzazione deterministica. Rifiutare duplicati, strutture incomplete, trailing byte non previsti, limiti superati e checksum errato. La dimensione fissa senza coppie è pari a 42 byte.

### 4.6 CRC32C

Dipendenza proposta:

```toml
[dependencies]
crc32c = "0.6.8"
```

Usare Castagnoli CRC32C, polinomio normale 0x1EDC6F41, riflesso 0x82F63B78, inizializzazione e XOR finale 0xFFFFFFFF. Salvare il risultato a 32 bit in little-endian. Il crate offre accelerazione hardware ove disponibile e calcolo incrementale con `crc32c_append()`, utile per evitare copie non necessarie.

Checksum significa rilevazione di corruzione accidentale: non protezione crittografica contro una persona che può modificare i file.

### 4.7 Vettori binari iniziali di riferimento

Vettore standard dell'algoritmo:

```text
Input ASCII: 123456789
CRC32C:      0xE3069283
Su disco:    83 92 06 e3
```

Esempio con Database ID `00112233-4455-4677-8899-aabbccddeeff`, versione 1 e base LSN zero:

```text
# WAL header (34 byte)
51 57 41 4c 01 00
00 11 22 33 44 55 46 77 88 99 aa bb cc dd ee ff
00 00 00 00 00 00 00 00
05 a4 3d b3
```

Record insert, LSN 1, chiave ASCII `k` (0x6B), valore 0xFF:

```text
# Record WAL (27 byte)
01 00 00 00 00 00 00 00
01
01 00 00 00
01 00 00 00
61 7e 4e e5
6b
ff
fc 61 38 d3
```

Snapshot al LSN 1 con una coppia identica:

```text
# Snapshot (52 byte)
51 53 4e 50 01 00
00 11 22 33 44 55 46 77 88 99 aa bb cc dd ee ff
01 00 00 00 00 00 00 00
01 00 00 00 00 00 00 00
01 00 00 00
01 00 00 00
6b ff
bd 67 0a c8
```

I vettori sono stati generati con un calcolo CRC32C indipendente dall'encoder Rust da implementare. Devono diventare fixture immutabili del codec una volta congelato il formato. Aggiungere fixture e test per valori vuoti, chiavi UTF-8 multibyte, delete, limiti e overflow, opcode/versione ignoti, corruzione e interruzioni a ogni offset.

---

## 5. Decisioni v0.2 — errori pubblici

### 5.1 Contratto proposto

```rust
#[derive(Debug)]
#[non_exhaustive]
pub enum QynvexError {
    DuplicateKey,
    KeyNotFound,
    Io(std::io::Error),
    DatabaseBusy,
    DatabaseAlreadyExists,
    InvalidDatabase,
    CorruptedData,
    UnsupportedFormat,
    UnsupportedPlatform,
    LimitExceeded,
    LsnExhausted,
    CommitUncertain {
        lsn: u64,
        source: std::io::Error,
    },
    CheckpointRequired,
    CheckpointUncertain {
        source: std::io::Error,
    },
    RecoveryRequired,
}
```

Implementare `Display` e `std::error::Error::source()` preservando la causa originale per errori I/O, commit incerti e checkpoint incerti. I nomi e gli eventuali dettagli diagnostici aggiuntivi dei campi vanno congelati prima del rilascio.

| Errore | Stato istanza | La richiesta può aver mutato i dati? |
| --- | --- | --- |
| DuplicateKey / KeyNotFound | Utilizzabile | No |
| LimitExceeded | Utilizzabile | No |
| LsnExhausted | Letture e checkpoint possibili | No |
| CheckpointRequired | Utilizzabile | No |
| DatabaseBusy / DatabaseAlreadyExists | Nessuna istanza nuova | No |
| InvalidDatabase / CorruptedData / UnsupportedFormat | Apertura fallita | Nessuno stato parziale esposto |
| Io | Dipende dalla fase; utilizzabile per errori prima di mutare senza esito incerto | No per l'operazione non iniziata |
| CommitUncertain | Bloccata, riapertura necessaria | Sì |
| CheckpointUncertain | Bloccata, riapertura necessaria | Le mutazioni già confermate devono restare recuperabili |
| RecoveryRequired | Bloccata | Dipende dall'errore precedente |

`Io` non deve nascondere un esito ambiguo. Non ritentare automaticamente una mutazione di esito incerto; riaprire e verificare lo stato prima di decidere come procedere.

Distinguere assenza della chiave e valore vuoto: `Ok(None)` per get assente, `Ok(Some(vec![]))` per valore vuoto, `Ok(false)` per delete assente.

### 5.2 Compatibilità

L'attuale enum v0.1 implementa Copy, Clone, PartialEq ed Eq. La conservazione dell'errore I/O rende opportuno abbandonare queste derivazioni e migrare i test:

```rust
assert!(matches!(result, Err(QynvexError::DuplicateKey)));
```

L'introduzione di `#[non_exhaustive]` richiede ai chiamanti esterni un ramo di fallback e riduce il rischio di nuove incompatibilità con le future estensioni. È una modifica intenzionalmente incompatibile per alcuni utilizzatori v0.1 e va documentata in una nota di migrazione.

---

## 6. Durabilità delle scritture e recovery

### 6.1 ADR-009: conferma sincrona

```mermaid
sequenceDiagram
    participant A as Applicazione
    participant C as Core
    participant M as MemoryStore
    participant W as WAL
    A->>C: Mutazione
    C->>M: Valida e prepara
    alt Errore di dominio o no-op
        C-->>A: Errore o no-op senza append
    else Mutazione valida
        C->>W: Append record + flush + sync_all
        alt Errore I/O durante scrittura/sync
            C-->>A: CommitUncertain; istanza bloccata
        else Sync riuscita
            C->>M: Applica mutazione
            C-->>A: Successo
        end
    end
```

Effettuare le verifiche di dominio, limiti e preparazione delle risorse necessarie prima dell'append, evitando per quanto possibile operazioni fallibili di allocazione dopo la sincronizzazione. Le letture in condizioni normali consultano esclusivamente lo stato in memoria. Dopo un esito incerto non devono più essere esposte letture o scritture fino alla riapertura.

| Interruzione | Esito atteso dopo recovery |
| --- | --- |
| Prima dell'append | Nessun effetto |
| Durante append / flush / sync | Prefisso valido; una mutazione completa senza conferma può riapparire |
| Dopo sync, prima del successo | Mutazione recuperabile, anche se risposta non ricevuta |
| Dopo successo | Mutazione recuperabile, salvo modifiche successive confermate o recuperate |

Non affidare la durabilità al distruttore Drop. La garanzia presuppone che il filesystem e il dispositivo rispettino le sincronizzazioni; non copre la perdita del dispositivo, la manomissione dei file o la corruzione arbitraria.

### 6.2 Relazione snapshot-WAL

- Se non esiste snapshot, partire da S=0 e pretendere base WAL=0.
- Se esiste snapshot, il Database ID deve coincidere con il WAL.
- La base WAL non può essere maggiore di S.
- Se la base è minore di S, il WAL deve avere una sequenza continua almeno fino a S.
- Verificare anche i record precedenti o uguali a S senza applicarli di nuovo.
- Applicare i record successivi a S secondo la semantica CRUD, senza append durante il replay.
- Ricostruire lo stato in memoria temporaneo, esporlo soltanto a recovery completato.
- È riparabile soltanto una coda finale incompleta, dopo il prefisso necessario. Troncarla all'ultimo confine valido e sincronizzare prima di riprendere gli append.
- CRC errato su record completo, LSN non consecutivo, replay incompatibile, formato ignoto, snapshot mancante dopo rotazione e dati non validi impediscono l'apertura; non saltare record.
- Un errore I/O non è EOF.
- Una troncatura esterna esattamente sul confine di un record può risultare indistinguibile da un WAL originariamente più corto: non promettere il rilevamento universale di corruzione.
- Prima della riapertura operativa, rendere persistente il WAL recuperato e le eventuali riparazioni, completando le sincronizzazioni di directory necessarie.

---

## 7. Checkpoint

### 7.1 Strategia di rilascio

| Modalità | Release |
| --- | --- |
| Checkpoint esplicito | v0.2 |
| Checkpoint automatico a soglia configurabile | v0.2.x |
| Checkpoint asincrono / in background | Evoluzione successiva |

```rust
pub fn checkpoint(&mut self) -> Result<(), QynvexError>;
```

La v0.2 deve già definire e testare snapshot, compattazione e rotazione; l'automatismo può essere differito. Per un'istanza volatile occorre definire esplicitamente il comportamento di checkpoint (preferibilmente rifiuto esplicito o no-op documentato) prima di congelare l'API.

### 7.2 Soglia

Usare la dimensione del WAL in byte come metrica primaria. A differenza del numero di mutazioni o dell'intervallo temporale, i byte tengono conto di valori molto diversi per dimensione, tipici delle applicazioni AI.

- Soglia automatica iniziale proposta: **64 MiB**, configurabile e da validare tramite benchmark.
- Limite massimo file WAL v0.2: **8 GiB**, oltre il quale prima di un nuovo append occorre checkpoint.
- L'automatismo non è attivo nella v0.2 iniziale.

Esempio teorico: con header di 34 byte e record completi di 4 KiB, una soglia di 64 MiB viene raggiunta dopo circa 16.384 mutazioni. Non è una misura del motore.

### 7.3 Protocollo

```mermaid
flowchart TD
    A["Sospendere le mutazioni; fissare LSN S"] --> B["Scrivere snapshot.tmp nella stessa directory"]
    B --> C["sync_all(snapshot.tmp)"]
    C --> D["rename snapshot.tmp → snapshot"]
    D --> E["sync directory: snapshot durevole"]
    E --> F["Scrivere wal.tmp con base LSN S e stesso Database ID"]
    F --> G["sync_all(wal.tmp)"]
    G --> H["rename wal.tmp → wal"]
    H --> I["sync directory e passaggio al nuovo WAL"]
    I --> J["Riprendere le mutazioni"]
```

**Invariante:** il WAL non può essere sostituito prima della pubblicazione durevole dello snapshot.

| Stato dopo interruzione | Recovery |
| --- | --- |
| Prima della pubblicazione del nuovo snapshot | Vecchio snapshot (se presente) + vecchio WAL |
| Nuovo snapshot pubblicato, prima della rotazione WAL | Nuovo snapshot + record del vecchio WAL con LSN > S |
| Dopo rotazione durevole del WAL | Nuovo snapshot + nuovo WAL, base S |

Ignorare i file temporanei come fonti di replay. Non sostituire il file di lock. Una pubblicazione con esito incerto blocca l'istanza e richiede riapertura, senza annullare scritture già confermate. Se il fallimento precede qualunque tentativo di pubblicazione e il vecchio stato permane integro, è possibile lasciare l'istanza utilizzabile.

Il checkpoint attuale richiede sospensione delle mutazioni, serializzazione dello stato, ordinamento delle chiavi, sincronizzazioni e rename. La durata deve essere misurata: dipende anche da RAM, dispositivo e dimensione dello stato; evitare la copia integrale dei valori per il solo calcolo dei checksum.

---

## 8. Proprietà formali e test

Queste proprietà sono obiettivi progettuali da verificare, non teoremi già dimostrati sul codice v0.2. Per Durabile(op) si intende appartenenza dell'operazione a uno storico recuperabile coerente, salvo successive mutazioni legittime e nei limiti del modello di guasto dichiarato.

### H1 — Durabilità delle mutazioni confermate

```text
{ Ready ∧ Valid(op) ∧ AssumptionsFS }
    execute(op)
{ result = Ok(successo_mutazione) ⇒ Durable(op) }
```

### H2 — Invarianza delle mutazioni rifiutate

```text
{ Ready ∧ State = M ∧ WAL = W ∧ LSN = L ∧ InvalidDomain(op) }
    execute(op)
{ State = M ∧ WAL = W ∧ LSN = L ∧ Ready }
```

Valida anche per i no-op del dominio e per il rifiuto preventivo di limiti, secondo il rispettivo contratto di ritorno.

### H3 — Equivalenza del checkpoint

```text
{ Recover(snapshot, wal) = M ∧ Ready ∧ NoConcurrentMutations }
    checkpoint()
{ result = Ok ⇒ Recover(snapshot', wal') = M }
```

### H4 — Esclusività

```text
∀ db: |ActiveCooperatingOwners(db)| ≤ 1
```

### H5 — Esito incerto

```text
CommitUncertain ⇒ RecoveryRequired
CheckpointUncertain ⇒ RecoveryRequired
```

### 8.1 Criteri di verifica

- [ ] Contratto v0.1 preservato per la modalità volatile; nessun file creato.
- [ ] Test codec contro fixture indipendenti, byte per byte.
- [ ] Limiti, overflow, Unicode, valori vuoti, duplicati e record ignoti.
- [ ] Doppia apertura nello stesso processo e in processi separati.
- [ ] Lock rilasciato dopo chiusura, apertura fallita e crash del processo.
- [ ] Creazione interrotta in ogni punto significativo; mancanza WAL non interpretata come vuoto.
- [ ] Replay idempotente rispetto allo stato recuperato e senza append.
- [ ] Troncamento e sincronizzazione della sola coda finale ammessa, seguiti da un nuovo append valido.
- [ ] Corruzione interna, LSN incoerenti e accoppiamento di file appartenenti a database diversi rifiutati.
- [ ] Duplicati, update assente, delete assente e limiti non cambiano WAL, LSN e stato.
- [ ] Fault injection su append, flush e sync con blocco dell'istanza in caso di esito incerto.
- [ ] Recovery equivalente con e senza checkpoint; checkpoint consecutivi, anche con stato vuoto.
- [ ] Interruzioni durante le fasi di scrittura, rename e sync della directory.
- [ ] Test su processi separati con arresti deterministici, senza affidarsi a sleep.
- [ ] Qualificazione esplicita di filesystem e dispositivo; kill -9 non equivale a perdita di alimentazione.
- [ ] Esempio pubblico, limiti e incompatibilità documentati.
- [ ] `cargo build --release --locked`
- [ ] `cargo test --locked`
- [ ] `cargo fmt --check`
- [ ] `cargo clippy --locked --all-targets -- -D warnings`

---

## 9. Prestazioni e competitività

### 9.1 Scritture

La sincronizzazione per ogni mutazione è la prima scelta corretta per un contratto forte, ma limita il throughput.

Stima teorica legata al solo tempo di sincronizzazione:

```text
Sync per mutazione: throughput ≈ 1000 / T_sync_ms
Batch di B mutazioni: throughput ≈ B × 1000 / T_sync_ms
```

| Tempo sync ipotetico | Sync per mutazione | Batch 32 |
| ---: | ---: | ---: |
| 0,1 ms | 10.000 op/s | 320.000 op/s |
| 1 ms | 1.000 op/s | 32.000 op/s |
| 5 ms | 200 op/s | 6.400 op/s |

Questi sono limiti teorici dovuti alla sola durata della sync, ignorando altri costi; **non sono misure di Qynvex**.

Evoluzione:

1. Scritture sincrone individuali nella v0.2.
2. Raggruppare più mutazioni nella stessa sincronizzazione, confermandole soltanto dopo persistenza.
3. Group commit per richieste concorrenti.
4. Checkpoint asincroni, quando sarà definito il modello di concorrenza.

Un batch sincrono non è automaticamente una transazione multi-operazione atomica. L'atomicità multi-oggetto necessita di un protocollo di confini/commit nel WAL e di recovery che applichi soltanto transazioni complete. Il futuro formato dovrà estendersi in modo versionato senza interpretazioni ambigue.

### 9.2 Letture

Mantenere `get()` con copie indipendenti. Studiare un'API aggiuntiva zero-copy con lifetime vincolato all'istanza:

```rust
pub fn get_ref(&self, key: &str)
    -> Result<Option<&[u8]>, QynvexError>;
```

Utile per il recupero di grandi oggetti e vettori; devono rimanere garantite le regole di borrowing e il blocco dopo esito incerto. L'API è una proposta futura e non sostituisce get.

### 9.3 Benchmark

Confrontare inizialmente Qynvex con redb (embedded Rust) e, per carichi comparabili, SQLite e RocksDB. Redb è un riferimento per transazioni, crash safety, MVCC e zero-copy, non un modello da riprodurre integralmente.

| Carico | Metrica |
| --- | --- |
| Inserimenti sequenziali | Operazioni/s |
| Letture casuali | p50, p95, p99 |
| Carico misto 80% letture / 20% scritture | Operazioni/s e latenza |
| Valori binari da 4 KiB a 1 MiB | MiB/s |
| Recovery | Tempo di riapertura |
| Checkpoint | Durata della sospensione, latenza di coda |
| Memoria | Byte per coppia e picco |
| Storage | Amplificazione delle scritture, dimensione su disco |

Confronti a parità di hardware, dataset, durabilità, batch, thread e modalità embedded: una scrittura senza sync non deve essere contrapposta a una conferma durevole. WSL2 per sviluppo; Linux nativo con SSD per qualificazione. Registrare versione, configurazione, warm-up, ripetizioni, dispersione e limiti dell'esperimento.

Nelle successive release AI aggiungere recall@k rispetto a una ricerca esatta, precisione dei retrieval, latenza end-to-end con e senza inferenza, utilità del contesto selezionato, rispetto del budget di token e coerenza di indici e metadati.

---

## 10. Il valore aggiunto AI-native

Qynvex non deve limitarsi a essere un vector database. La proposta è un **AI Context & Memory Database** specializzato nel ciclo di vita della conoscenza.

| Componente | Responsabilità |
| --- | --- |
| AI Object Store | Oggetti/documenti, contenuti binari, identificativi, metadati |
| Vector Engine | Embedding, metriche di distanza, ricerca esatta e poi approssimata |
| Hybrid Retrieval | Combinazione di ricerca semantica, testuale e filtri |
| AI Memory Engine | Memoria di agenti, osservazioni, decisioni, esperienze |
| Provenienza e versionamento | Fonti, modello di embedding, trasformazioni, revisioni |
| Memoria temporale | Validità, scadenze, rilevanza temporale e storico |
| Relazioni semantiche | Collegamenti tra oggetti, concetti, fonti ed esperienze |
| Context Engine | Scelta e deduplicazione delle informazioni entro un budget di token |

Gli embedding sono dati derivati, non una sostituzione del contenuto sorgente. Conservare modello/versione, dimensione, metrica e identificativo della revisione del contenuto. Non confrontare vettori appartenenti a spazi incompatibili come se fossero equivalenti.

Le modalità di aggiornamento dell'indice devono dichiarare se la ricerca è immediatamente consistente o differita. In presenza di aggiornamenti, cancellazioni o re-embedding non devono essere presentati come correnti risultati relativi a revisioni obsolete. Gli indici ricostruibili possono essere derivati dallo stato persistente, garantendo la coerenza secondo un contratto esplicito.

### 10.1 ACID per dati non strutturati

Una transazione AI può comprendere un documento, il relativo embedding, la versione e la provenienza. Il commit deve rendere visibili tutti gli oggetti concordati oppure nessuno, secondo le future garanzie di isolamento.

```mermaid
flowchart TD
    A["Documento / contenuto originale"] --> T["Transazione multi-oggetto"]
    B["Embedding della stessa revisione"] --> T
    C["Metadati e provenienza"] --> T
    T --> D{"Commit"}
    D -->|Successo| E["Stato coerente e recuperabile"]
    D -->|Rollback| F["Nessuno stato parziale"]
```

La v0.2 è focalizzata sulla durabilità delle singole mutazioni; non promette ancora transazioni ACID multi-oggetto. La v0.3 dovrà definire atomicità, coerenza, isolamento e durabilità del nuovo contratto.

### 10.2 Esempi di API orientate all'AI

Ricerca semantica:

```rust
let results = db.search()
    .semantic(&embedding)
    .collection("technical_documents")
    .filter("domain", "rust")
    .top_k(10)
    .execute()?;
```

Memoria di un agente:

```rust
let context = db.memory()
    .agent("diagnostic_agent")
    .similar_to(&embedding)
    .token_budget(4096)
    .retrieve()?;
```

Le API sono illustrative e non ancora implementate. La generazione di embedding e l'inferenza rimangono esterne al Core, per consentire di usare modelli locali o remoti senza legare il database a un provider. La misurazione del budget di token dovrà indicare il tokenizer o la politica di stima impiegata.

Applicazioni potenziali:

- memoria persistente di agenti software;
- knowledge base di un assistente personale o di un sistema RAG;
- archivio di artefatti binari, risultati e provenienza di esperimenti nel Personal AI Lab;
- indicizzazione di documenti tecnici e diagnostica;
- memorizzazione di conoscenze contestuali e risultati statistici per applicazioni scientifiche.

---

## 11. Roadmap interna della v0.2

| Milestone | Obiettivo | Priorità |
| --- | --- | --- |
| M0 | Approvazione e formalizzazione dei contratti: piattaforme, lock, creazione, limiti, CRC, formato, errori, snapshot-WAL | P0 |
| M1 | Codec WAL e fixture binarie | P0 |
| M2 | Creazione, apertura, locking | P0 |
| M3 | WAL e recovery | P0 |
| M4 | Integrazione delle mutazioni con il Core | P0 |
| M5 | Snapshot, compattazione e checkpoint esplicito | P0 |
| M6 | Crash test, fault injection, benchmark e gate di rilascio | P0 |
| M7 | Checkpoint automatici configurabili | P1 / v0.2.x |
| M8 | Ottimizzazioni batch e zero-copy | P1 / evoluzione successiva |

L'attivazione automatica dei checkpoint è differibile; il contratto di recovery, il protocollo di snapshot e rotazione e i test della compattazione non lo sono.

**Prossimo incremento minimo:** completare M0, congelare il formato e preparare fixture binarie e matrici degli errori. Soltanto dopo implementare M1, separando il codec dalla gestione dei file.

---

## 12. Roadmap generale AI-native riveduta

| Release | Nome proposto | Finalità |
| --- | --- | --- |
| v0.1 | Key-Value Engine | Core in memoria, CRUD, dati binari — completata |
| v0.2 | Reliable Persistence | WAL, snapshot, recovery, durabilità — in progettazione |
| v0.3 | AI Object Store | Oggetti, documenti, metadati, versionamento, transazioni multi-oggetto |
| v0.4 | Vector Engine | Embedding, metriche, ricerca esatta e poi indici approssimati |
| v0.5 | Hybrid Retrieval | Full-text, metadati, ranking combinato |
| v0.6 | AI Memory Engine | Memoria agenti, provenienza, scadenza, temporalità |
| v0.7 | Context Engine | Assemblaggio del contesto, deduplicazione, token budget |
| v0.8 | Multi-Agent Storage | Concorrenza, isolamento, condivisione controllata |
| v0.9–v1.0 | AI Database Platform | Ottimizzazioni, API remote, sicurezza e integrazioni agentiche |

La ricerca vettoriale viene anticipata rispetto alla roadmap originaria. Le funzionalità avanzate devono essere introdotte tramite incrementi minimi verificabili: le release future non sono già implementate e la numerazione può essere affinata quando si formalizza la roadmap nel repository.

---

## 13. Registro delle decisioni architetturali

La direzione generale e le proposte v0.2 sono state approvate nella discussione. I riferimenti seguenti costituiscono una numerazione proposta delle ADR da integrare nel repository, non file ADR già creati.

| ADR | Decisione | Stato di elaborazione |
| --- | --- | --- |
| ADR-009 | Durabilità sincrona per ogni mutazione | Proposta esistente, condivisa da consolidare |
| ADR-010 | Linux-first e filesystem locali qualificati | Condivisa, qualificazione da completare |
| ADR-011 | Lock esclusivo tramite standard library Rust | Condivisa, da formalizzare |
| ADR-012 | Separazione create e open | Condivisa, sostituisce la creazione implicita proposta |
| ADR-013 | Formato binario v1 e identificativo database | Condivisa, da congelare con fixture |
| ADR-014 | Limiti dimensionali e CRC32C | Condivisa, valori iniziali da validare |
| ADR-015 | Nuovo contratto degli errori pubblici | Condivisa, migrazione da documentare |
| ADR-016 | Checkpoint esplicito, poi a soglia | Condivisa, automatismo differito |
| ADR-017 | Benchmark di prestazioni e durabilità | Condivisa, baseline da misurare |
| ADR-018 | AI-Native Database Architecture | Direzione strategica condivisa |

### 13.1 ADR-018 — AI-Native Database Architecture

**Contesto:** il progetto deve distinguersi nella gestione della conoscenza, della memoria e del contesto per LLM e agenti. Un query engine SQL general-purpose assorbirebbe risorse senza costituire il vantaggio competitivo prioritario.

**Decisione:**

- mantenere un Core semplice Key-Value con supporto a dati binari;
- non implementare un motore SQL relazionale nella v1.0;
- conservare le garanzie ACID orientandole a oggetti, documenti, indici ed embedding;
- privilegiare Vector Engine, Hybrid Retrieval, AI Memory e Context Engine;
- mantenere indipendenza dai modelli AI e dalla generazione di embedding;
- adottare la revisione della roadmap AI-native;
- fare di correttezza, tracciabilità e prestazioni misurabili requisiti essenziali.

**Conseguenze:** maggiore specializzazione, minore compatibilità con applicazioni che si aspettano SQL; investimento concentrato su ricerca, consistenza dei dati derivati, gestione del contesto e memoria. Nessuna modifica al perimetro di base della v0.2, salvo consolidamento delle decisioni tecniche già descritte.

**Alternative:** realizzare un RDBMS general-purpose o esclusivamente un vector database. La prima alternativa disperde risorse sul modello relazionale; la seconda limita la gestione del ciclo di vita della conoscenza, dei contenuti originali e della memoria degli agenti.

---

## 14. Fonti tecniche di riferimento

- [Rust: std::fs::File](https://doc.rust-lang.org/std/fs/struct.File.html) — lock, sincronizzazione dei file.
- [Linux: flock(2)](https://man7.org/linux/man-pages/man2/flock.2.html) — semantica del lock e rilascio dei descrittori.
- [Linux: fsync(2)](https://man7.org/linux/man-pages/man2/fsync.2.html) — sincronizzazione di file e directory.
- [Rust crate crc32c](https://docs.rs/crc32c/0.6.8/crc32c/) — algoritmo, accelerazione hardware e API incrementale.
- [SQLite Write-Ahead Logging](https://sqlite.org/wal.html) — politiche di checkpoint e trade-off di durabilità/latenza.
- [redb](https://github.com/cberner/redb) — riferimento competitivo embedded Rust.
- [Microsoft Learn: working across WSL filesystems](https://learn.microsoft.com/en-us/windows/wsl/filesystems) — scelta del filesystem per sviluppo WSL.

## 15. Conclusione

Il progetto deve preservare il rigore dei database tradizionali nelle fondamenta, senza riprodurne indiscriminatamente il modello di interrogazione.

La v0.2 deve garantire una base affidabile su cui sviluppare l'AI Object Store. Le versioni successive devono dimostrare progressivamente il valore competitivo nella gestione di documenti, embedding, memoria, recupero semantico e contesto.

**Qynvex: storage affidabile e verificabile per la conoscenza e la memoria dei sistemi AI.**

> Nota di stato: questo documento consolida la discussione progettuale. Non costituisce una modifica del repository, non certifica il supporto dei filesystem e non dichiara benchmark o test v0.2 già superati. I limiti, le soglie, la numerazione ADR e la roadmap sono da formalizzare nei documenti di progetto prima di dichiarare conclusa M0.
