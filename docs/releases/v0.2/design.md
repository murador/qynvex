# Design delle componenti V0.2 — Persistence

## Scopo e stato

**Proposta, non implementata.** Estendere il [Core V0.1](../v0.1/design.md)
per riaprire un database dopo la chiusura del processo, conservando le
mutazioni confermate. La [baseline](../../architecture/baseline-v1.0.md)
indica WAL e snapshot; [ADR-009](../../adr/009-durabilita.md) propone quando
confermare una scrittura. Il [piano](./piano-implementazione.md) definisce
come verificare le garanzie.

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
pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self, QynvexError>;
```

- `new()` e `Default` restano volatili, senza accesso al filesystem.
- `open` riceve una directory. Crea un database solo su percorso nuovo o
  vuoto; non interpreta file mancanti in un database esistente come dati
  vuoti. Mantiene un lock esclusivo su un file stabile, distinto dal WAL,
  fino alla distruzione dell'istanza. Una seconda apertura fallisce subito.
- Distinguere errori di dominio, I/O, database occupato, dati corrotti,
  formato incompatibile, limiti superati ed esito incerto. Conservare la
  causa I/O tramite `Error::source` implica riesaminare `Copy`, `Clone`, `Eq`
  e i test che confrontano `Result` interi. Anche nuove varianti possono
  rompere i `match` esaustivi: documentare la migrazione prima del rilascio.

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

## Formato proposto del WAL

Il file `wal` cresce solo per accodamento tra due checkpoint. Interi senza segno little-endian,
nessun padding o serializzazione diretta di strutture Rust. LSN indica il
numero progressivo di una mutazione, a partire da 1, senza riuso dopo snapshot.

| Parte | Campi in ordine |
| --- | --- |
| File | Magic `QWAL` (4 byte), versione `u16` = 1, LSN di base `u64` (0 all'inizio), CRC32C `u32` dei campi precedenti |
| Intestazione record | LSN `u64`, operazione `u8` (1 insert, 2 update, 3 delete), lunghezze chiave e valore `u32`, CRC32C `u32` dei campi dell'intestazione precedenti |
| Corpo | Chiave UTF-8, valore binario, CRC32C `u32` di intestazione completa e payload |

Le lunghezze contano byte. Per `delete` il valore ha lunghezza zero; per
`insert` e `update` zero rappresenta un valore vuoto. Controllare il CRC
dell'intestazione prima di usare le lunghezze, poi limiti, somme e offset
senza overflow, prima di allocare. Rifiutare record non rappresentabili
prima dell'append. Il checksum rileva errori accidentali, non autentica i dati.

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

1. Senza snapshot partire vuoti a `S = 0`. La base del WAL non può superare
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

## Snapshot e compattazione

Con scritture sospese, salvare lo stato al LSN `S` in un file temporaneo
nella stessa directory: magic `QSNP`, versione, `S`, numero di coppie,
coppie con lunghezze esplicite e checksum globale. Rifiutare duplicati,
file incompleti o checksum non valido. Non usare file temporanei nel replay.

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
positiva è un errore. In caso di errore di pubblicazione sospendere l'uso
del motore e riaprire; non annullare scritture già confermate.

## Decisioni aperte prima dell'implementazione

- Filesystem e piattaforme supportati, lock e gestione di una creazione
  interrotta prima della pubblicazione del primo WAL.
- Limiti effettivi di chiave, valore e snapshot, libreria CRC32C e vettori
  binari di riferimento per congelare il formato.
- Rappresentazione degli errori pubblici e compatibilità dei chiamanti.
- Attivazione dei checkpoint (esplicita o a soglia) e relativo costo.
