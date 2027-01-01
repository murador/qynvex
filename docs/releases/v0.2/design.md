# Design delle componenti V0.2 — Reliable Persistence

## Scopo e stato

**Proposta, non implementata.** Estendere il [Core V0.1](../v0.1/design.md)
per riaprire un database dopo la chiusura del processo, conservando le
mutazioni confermate. Il [registro ADR](../../adr/README.md) motiva le
scelte; il [piano](./piano-implementazione.md) definisce come verificarle.
La garanzia riguarda una mutazione alla volta, non transazioni multi-oggetto.
La prima qualificazione prevista è Linux x86-64 e ARM64 su Ext4 locale;
WSL2 serve allo sviluppo e ai test di processo ([ADR-010](../../adr/010-piattaforme.md)).

## Diagramma delle componenti UML 2

![Componenti della persistenza](./assets/componenti.png)

```plantuml
@startuml componenti
!pragma layout smetana
actor Applicazione
component "Core: Qynvex" as Core
component MemoryStore
package Persistence {
  component Recovery
  component WAL
  component Snapshot
}
database "File locali" as Disk
Applicazione --> Core : API Rust
Core --> MemoryStore : valida, applica, legge
Core --> Recovery : apre
Core --> WAL : registra
Core --> Snapshot : checkpoint
Recovery --> Snapshot : carica
Recovery --> WAL : legge
Recovery --> MemoryStore : ricostruisce
WAL --> Disk
Snapshot --> Disk
@enduml
```

Il Core coordina le scritture. `MemoryStore` resta l'unica sorgente per le
letture e non conosce i file. Il recupero usa le stesse regole CRUD senza
richiamare l'API che scrive il log. Nessun backend generico è necessario.

## Contratto pubblico proposto

```rust
// Firme proposte nell'impl di Qynvex
pub fn new() -> Self;
pub fn create(path: impl AsRef<std::path::Path>) -> Result<Self, QynvexError>;
pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, QynvexError>;
pub fn checkpoint(&mut self) -> Result<(), QynvexError>;
```

- `new()` e `Default` restano volatili, senza file né limiti di persistenza.
- `create(path)` richiede un padre esistente. Se il percorso esiste già,
  anche vuoto, restituisce `DatabaseAlreadyExists`.
- `open(path)` apre solo database inizializzati. Non crea file mancanti.
- `checkpoint()` pubblica lo snapshot e compatta il WAL su richiesta.
  Il comportamento in modalità volatile resta da decidere in M0.

Per errori, stato dell'istanza e migrazione dei chiamanti vedere
[ADR-015](../../adr/015-errori.md).

### Creazione durevole

1. Creare in esclusiva la directory e il file stabile `LOCK`. Acquisire
   il lock esclusivo senza attesa e rendere persistente il file.
2. Generare una sola volta il Database ID (UUID v4). Scrivere in `wal.tmp`
   l'header con questo ID e base LSN zero.
3. Eseguire `sync_all()` sul temporaneo e rinominarlo in `wal` nella stessa directory.
4. Sincronizzare la directory del database e il padre prima di restituire l'istanza.

Anche `open` acquisisce il [lock](../../adr/011-lock.md) prima del recupero.
Mantenerlo per tutta la vita dell'istanza, senza sostituirlo durante le
rotazioni. In caso di contesa restituire subito `DatabaseBusy`.
Se la creazione è stata interrotta, l'assenza di `LOCK` o del WAL definitivo
impedisce l'apertura: conservare gli artefatti per la diagnosi. Con un WAL
valido completare le sincronizzazioni necessarie prima dell'uso, inclusa
quella del padre ([ADR-012](../../adr/012-creazione-apertura.md)).

### Contratto CRUD e registrazione nel WAL

Le due modalità mantengono le firme della V0.1:

```rust
pub fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError>;
pub fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
pub fn delete(&mut self, key: &str) -> Result<bool, QynvexError>;
```

**Lettura.** All'apertura, il motore ricostruisce `MemoryStore` dallo
snapshot e dal WAL. Da quel momento `get` consulta solo la memoria, anche
quando non trova la chiave. Non rilegge i file e non scrive nel WAL.
Il `Result` indica se la lettura è riuscita; solo in caso di successo
l'`Option` indica se la chiave esiste.

| Risultato di `get` | Significato per il chiamante |
| --- | --- |
| `Ok(None)` | La lettura è riuscita e la chiave non esiste. |
| `Ok(Some(vec![]))` | La chiave esiste e il suo valore è una sequenza di zero byte. |
| `Ok(Some(bytes))` | La chiave esiste. Il chiamante riceve una copia indipendente dei byte, anche se non sono UTF-8. |
| `Err(errore)` | La lettura non è riuscita. Non si può dedurre se la chiave esista. Per esempio, dopo una scrittura di esito incerto il motore rifiuta anche le letture fino alla riapertura. |

**Scrittura.** Il motore verifica in memoria la presenza della chiave prima
di scrivere nel WAL. La tabella assume un'istanza operativa, dati entro i
limiti del formato e nessun errore di I/O. La colonna WAL si applica solo
alla modalità persistente; in modalità volatile non esiste alcun log.

| Operazione | Stato iniziale | Risultato | Effetto in memoria | Record WAL |
| --- | --- | --- | --- | --- |
| `insert` | Chiave assente | `Ok(())` | Crea la coppia | `insert` con chiave e valore |
| `insert` | Chiave presente | `Err(QynvexError::DuplicateKey)` | Conserva il valore originale | Nessuno |
| `update` | Chiave presente | `Ok(())` | Sostituisce il valore | `update` con chiave e valore |
| `update` | Chiave assente | `Err(QynvexError::KeyNotFound)` | Non crea la chiave | Nessuno |
| `delete` | Chiave presente | `Ok(true)` | Rimuove la coppia | `delete` con la sola chiave |
| `delete` | Chiave assente | `Ok(false)` | Nessuna modifica | Nessuno |

Un errore di dominio o una cancellazione senza effetto non consumano un
numero di sequenza (LSN) e lasciano l'istanza utilizzabile. Diversamente,
se l'append o la sincronizzazione falliscono, il record potrebbe già essere
su disco: si applica la procedura per l'esito incerto di
[ADR-009](../../adr/009-durabilita.md).

**Esempio:** su un database persistente vuoto, `insert("k", b"")` crea
il primo record. `get("k")` restituisce `Ok(Some(vec![]))`. Un secondo
`insert("k", b"altro")` fallisce e lascia il valore vuoto. Il primo
`delete("k")` restituisce `Ok(true)` e crea il secondo record; ripeterlo
restituisce `Ok(false)` senza scrivere. Alla riapertura, il replay dei due
record ricostruisce lo stato finale: `get("k")` restituisce `Ok(None)`.

## Diagramma delle classi UML 2 — tipi Rust

Vista parziale dei tipi interni e del percorso di riapertura; le firme
complete sono nel [contratto pubblico](#contratto-pubblico-proposto).

![Tipi interni e ciclo di vita](./assets/classi.png)

```plantuml
@startuml classi
!pragma layout smetana
class Qynvex {
  +new()
  +open(path)
  +insert(key, value)
  +get(key)
  +update(key, value)
  +delete(key)
}
class MemoryStore {
  -entries
  validate(operation)
  apply(operation)
}
class Persistence {
  -lock
  -state
  checkpoint()
}
class Wal {
  -last_lsn
  append_and_sync(record)
}
class Recovery {
  restore()
}
class Snapshot
Qynvex *-- "1" MemoryStore
Qynvex *-- "0..1" Persistence
Persistence *-- Wal
Persistence ..> Snapshot
Recovery ..> Wal
Recovery ..> Snapshot
Recovery ..> MemoryStore
@enduml
```

## Formato binario v1

Il [layout di riferimento e i vettori binari](../../architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md#43-header-wal-formato-v1)
specificano i byte da congelare in M0. La versione del formato è
indipendente da quella del crate. Il Database ID occupa 16 byte in ordine
UUID convenzionale e non cambia con il checkpoint.

Il file `wal` cresce solo per accodamento tra due checkpoint. Interi senza segno little-endian,
nessun padding o serializzazione diretta di strutture Rust. LSN indica il
numero progressivo di una mutazione, a partire da 1, senza riuso dopo snapshot.

| Parte | Campi in ordine |
| --- | --- |
| Header WAL (34 byte) | Magic `QWAL` (4 byte), versione `u16` = 1, Database ID, LSN di base `u64` (0 all'inizio), CRC32C `u32` dei 30 byte precedenti |
| Intestazione record | LSN `u64`, operazione `u8` (1 insert, 2 update, 3 delete), lunghezze chiave e valore `u32`, CRC32C `u32` dei campi dell'intestazione precedenti |
| Corpo | Chiave UTF-8, valore binario, CRC32C `u32` di intestazione completa e payload |
| Snapshot (42 byte fissi) | Magic `QSNP`, versione `u16` = 1, Database ID, ultimo LSN `u64`, numero di coppie `u64`, coppie, CRC32C `u32` di tutti i byte precedenti |

Le lunghezze contano byte. Per `delete` il valore ha lunghezza zero; per
`insert` e `update` zero rappresenta un valore vuoto. Controllare il CRC
dell'intestazione prima di usare le lunghezze, poi limiti, somme e offset
senza overflow, prima di allocare. Rifiutare record non rappresentabili
prima dell'append. Il checksum rileva errori accidentali, non autentica i dati.

### Limiti persistenti

Valori iniziali da validare ([ADR-014](../../adr/014-limiti-crc.md)):

| Grandezza | Massimo incluso |
| --- | ---: |
| Chiave UTF-8, anche vuota | 64 KiB |
| Valore binario, anche vuoto | 64 MiB |
| Coppie attive | 10.000.000 |
| Snapshot completo | 4 GiB |
| Record WAL (21 byte di header e 4 di CRC finale oltre al payload) | 67.174.425 byte |
| WAL incluso header | 8 GiB |
| LSN di mutazione | `u64::MAX` |

Prima dell'append preparare le risorse e calcolare con aritmetica
controllata il numero di coppie e la dimensione serializzata risultanti.
Rifiutare i superamenti con `LimitExceeded`, il superamento del limite
WAL con `CheckpointRequired` e l'esaurimento degli LSN con `LsnExhausted`.
Nessuno di questi rifiuti modifica memoria, WAL o LSN.

## Sequenza UML 2 — scrittura persistente

![Scrittura e gestione degli errori](./assets/sequenza-scrittura.png)

```plantuml
@startuml sequenza-scrittura
actor Client
participant Qynvex
participant MemoryStore
participant Wal
Client -> Qynvex : insert / update / delete
Qynvex -> MemoryStore : valida senza mutare
alt errore di dominio o delete assente
  Qynvex --> Client : Err oppure Ok(false)
else mutazione valida e rappresentabile
  Qynvex -> Wal : append, flush, sync_all
  alt errore di scrittura
    Qynvex -> Qynvex : blocca istanza
    Qynvex --> Client : esito incerto
  else sincronizzazione riuscita
    Qynvex -> MemoryStore : applica operazione validata
    Qynvex --> Client : successo
  end
end
@enduml
```

La mutabilità esclusiva del motore impedisce modifiche intermedie tra
validazione e applicazione. In modalità volatile si omette il passaggio WAL.
Un'istanza bloccata rifiuta anche le letture fino alla riapertura.

## Sequenza UML 2 — apertura e recupero

![Recupero da snapshot e WAL](./assets/sequenza-recupero.png)

```plantuml
@startuml sequenza-recupero
actor Client
participant Qynvex
participant Recovery
participant Snapshot
participant Wal
participant MemoryStore
Client -> Qynvex : open(path)
Qynvex -> Qynvex : acquisisce lock esclusivo
Qynvex -> Recovery : ricostruisce stato temporaneo
Recovery -> Snapshot : carica e verifica se presente
Recovery -> MemoryStore : inizializza al LSN S
Recovery -> Wal : verifica base e sequenza
loop record validi con LSN > S
  Recovery -> MemoryStore : applica senza append
end
alt coda incompleta ammessa
  Recovery -> Wal : tronca e sincronizza
else errore non recuperabile
  Recovery --> Qynvex : scarta stato temporaneo
  Qynvex --> Client : Err, rilascia lock
end
opt recupero riuscito
  Recovery --> Qynvex : stato e ultimo LSN
  Qynvex --> Client : Ok(motore)
end
@enduml
```

1. Senza snapshot partire vuoti a `S = 0` e richiedere base WAL zero.
   Con snapshot verificare che i Database ID coincidano. La base del WAL non può superare
   `S`. Verificare LSN consecutivi dalla base + 1, anche per i record già
   inclusi nello snapshot. Il log deve arrivare almeno a `S` se la base è
   precedente. Non applicare due volte i record fino a `S`.
2. Solo un ultimo record incompleto a fine file dopo il prefisso richiesto
   può essere rimosso. Prima di riprendere gli append, troncare all'ultimo
   confine valido e sincronizzare. Un errore di lettura non è fine file.
3. CRC errato su record completo, formato ignoto, salto di LSN, chiave non
   UTF-8 o replay incompatibile con lo stato interrompono l'apertura senza
   saltare record né esporre dati parziali. Una troncatura esterna a un
   confine valido può essere indistinguibile da un log più corto.
4. Sincronizzare WAL recuperato, eventuali riparazioni e directory interessate
   prima di esporre lo stato temporaneo. In caso di errore rilasciare il lock.

## Snapshot e compattazione

Con scritture sospese, salvare lo stato al LSN `S` in `snapshot.tmp`
nella stessa directory. Ordinare le chiavi per byte UTF-8; per ogni coppia
scrivere le due lunghezze `u32`, poi chiave e valore. Rifiutare duplicati,
file incompleti, byte in eccesso o checksum non valido. Non usare file
temporanei nel replay. Il nuovo WAL conserva il Database ID e ha base `S`.

![Pubblicazione dello snapshot e rotazione del log](./assets/sequenza-snapshot.png)

```plantuml
@startuml sequenza-snapshot
participant Qynvex
participant Snapshot
participant Wal
database Directory
Qynvex -> Snapshot : salva stato al LSN S
Snapshot -> Directory : scrive e sincronizza snapshot.tmp
Snapshot -> Directory : rinomina in snapshot, sincronizza directory
Snapshot --> Qynvex : snapshot durevole
Qynvex -> Wal : prepara WAL con base S
Wal -> Directory : scrive e sincronizza wal.tmp
Wal -> Directory : sostituisce wal, sincronizza directory
Wal --> Qynvex : usa nuovo file per append
@enduml
```

Non sostituire il WAL prima della pubblicazione durevole dello snapshot.
Tra le due sostituzioni il vecchio WAL è ancora valido: il recupero salta
il prefisso fino a `S`. Dopo la rotazione uno snapshot mancante con base
positiva è un errore. Se la pubblicazione è incerta, restituire
`CheckpointUncertain` e bloccare l'istanza fino alla riapertura senza
annullare le scritture confermate. Prima di ogni tentativo di pubblicazione,
se lo stato precedente è integro, un errore può lasciare il motore operativo.
La soglia automatica è rinviata alla V0.2.x ([ADR-016](../../adr/016-checkpoint.md)).

## Da chiudere in M0

- Confermare MSRV, dipendenze e criteri di qualificazione dei filesystem.
- Validare i limiti e congelare il formato con fixture indipendenti.
- Stabilizzare varianti e campi degli errori e decidere se `checkpoint()`
  volatile vada rifiutato o documentato come operazione senza effetto.
