# Design delle componenti V0.1 — Core e Key-Value

## Scopo e stato

Questo design dettaglia il [piano V0.1](./piano-implementazione-v0.1-core-key-value.md)
nel rispetto della [baseline architetturale](./baseline_architetturale1.0.md).
Descrive una libreria Rust embedded, con dati esclusivamente in memoria.
I valori sono sequenze arbitrarie di byte, rappresentate da `Vec<u8>` nello
storage e nei risultati posseduti. Le altre scelte dell'API restano da
confermare prima della sua stabilizzazione, come previsto dal piano.

## Diagramma delle componenti UML 2

Il sorgente seguente usa la notazione PlantUML per un diagramma delle
componenti UML 2; può essere renderizzato con un visualizzatore PlantUML.
Le interfacce sono contratti logici: non implicano necessariamente un `trait`
Rust o una selezione dinamica del backend.

![Diagramma delle componenti UML 2](./componenti-v0.1-core-key-value.png)

```plantuml
@startuml
left to right direction
skinparam componentStyle uml2

actor "Applicazione Rust" as Client
package "Crate qynvex — V0.1" {
  component "Core\nQynvex" as Core
  component "Storage\nMemoryStore" as Memory
  component "Errori pubblici\nQynvexError" as Errors
  interface "API Key-Value\npubblica" as Api
  interface "Contratto Key-Value\ninterno" as Store

  Core - Api
  Core ..> Store : usa
  Memory - Store
  Core ..> Errors : espone
  Memory ..> Errors : segnala
}
Client ..> Api : usa
note bottom of Memory
  HashMap<String, Vec<u8>> privata;
  un'istanza per motore.
end note
@enduml
```

Le linee continue indicano le interfacce fornite; le frecce tratteggiate
indicano dipendenze d'uso. `MemoryStore` è un nome illustrativo, non un tipo
pubblico. La `HashMap` è un dettaglio interno dello storage, non un componente
accessibile all'applicazione.

## Responsabilità e confini

| Elemento | Responsabilità | Confine |
| --- | --- | --- |
| Applicazione | Crea e usa il motore; gestisce i risultati. | Dipende solo dall'API pubblica. |
| Core | Crea e possiede lo storage, gestisce la vita dell'istanza ed espone le operazioni. | Delega allo storage senza esporne rappresentazione o mutabilità interna. |
| Contratto Key-Value interno | Definisce le operazioni e le stesse semantiche osservabili del core. | Privato al crate; è un confine logico, non un impegno a introdurre un `trait`. |
| Storage in memoria | Possiede le coppie, applica le regole su presenza e assenza e restituisce i risultati. | La sola implementazione V0.1; nessun accesso a disco. |
| Errori | Rende distinguibili duplicato, chiave assente durante l'aggiornamento ed eventuali errori operativi. | Tipo pubblico indipendente da `HashMap`, usato anche internamente. |

Il core può contenere direttamente `MemoryStore`: il confine è dato dai metodi
interni e dalla visibilità dei moduli. Non servono `trait`, generici, oggetti
dinamici o factory per la sola V0.1. Una sostituzione dello storage può
richiedere modifiche interne al core; non si promette sostituibilità a runtime
né compatibilità invariata per requisiti futuri.

## Contratti e comportamento

Superficie pubblica implementata, da confermare prima della stabilizzazione:

```rust
impl Qynvex {
    pub fn new() -> Self;
    pub fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError>;
    pub fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
    pub fn delete(&mut self, key: &str) -> Result<bool, QynvexError>;
}
```

| Operazione | Chiave presente | Chiave assente |
| --- | --- | --- |
| `insert` | Errore tipizzato di duplicato; valore invariato. | Inserisce e restituisce `Ok(())`. |
| `get` | Restituisce `Ok(Some(...))` con una copia posseduta del valore. | Restituisce `Ok(None)`. |
| `update` | Sostituisce il valore e restituisce `Ok(())`. | Errore tipizzato di chiave assente; stato invariato. |
| `delete` | Rimuove la coppia e restituisce `Ok(true)`. | Restituisce `Ok(false)`; stato invariato. |

`get` e `delete` possono inoltre restituire `Err(QynvexError)` in caso di
errore operativo, distinto dall'assenza della chiave. Il core propaga gli
errori dello storage senza convertirli in `None` o `false`. Lo storage in
memoria V0.1 non prevede attualmente errori operativi recuperabili specifici
per queste operazioni: il tipo `Result` riserva la possibilità di segnalarli,
senza promettere la gestione di panic o errori di allocazione. Eventuali
varianti e garanzie sullo stato dopo un errore operativo saranno definite
insieme alle relative cause.

Le chiavi sono stringhe UTF-8; i valori sono byte arbitrari, anche non UTF-8.
Lo storage conserva copie possedute e `get` restituisce una copia indipendente.
Per i valori testuali, codifica e decodifica sono responsabilità del chiamante.
I valori vuoti sono ammessi e distinti da una chiave assente. `new` crea
un'istanza vuota e indipendente; la distruzione dell'istanza ne elimina i dati.
Le scritture richiedono `&mut self`, la lettura `&self`: non viene introdotta
sincronizzazione concorrente interna. Gli errori pubblici implementano
`Display` e `std::error::Error` e sono distinguibili senza interpretare testo.
`QynvexError` è esportato dal crate con le varianti `DuplicateKey` per
`insert` e `KeyNotFound` per `update`. Il core espone le operazioni e le
delega allo storage privato in memoria.

## Diagramma delle classi UML 2 — tipi Rust

Il diagramma integra quello delle componenti: le classi UML rappresentano
`struct` Rust, mentre `QynvexError` rappresenta l'`enum` implementato.
Il motore e lo storage in memoria sono implementati; lo storage rimane un
componente privato.

![Diagramma delle classi e dei tipi Rust](./classi-v0.1-core-key-value.png)

```plantuml
@startuml
top to bottom direction
skinparam classAttributeIconSize 0

class Qynvex <<struct pubblica>> {
  - storage: MemoryStore
  + {static} new(): Qynvex
  + insert(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  + get(&self, key: &str): Result<Option<Vec<u8>>, QynvexError>
  + update(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  + delete(&mut self, key: &str): Result<bool, QynvexError>
}

class MemoryStore <<struct interna>> {
  - entries: HashMap<String, Vec<u8>>
  ~ insert(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  ~ get(&self, key: &str): Result<Option<Vec<u8>>, QynvexError>
  ~ update(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  ~ delete(&mut self, key: &str): Result<bool, QynvexError>
}

enum QynvexError <<pubblico>> {
  DuplicateKey
  KeyNotFound
}

Qynvex "1" *-- "1" MemoryStore : possiede
Qynvex ..> QynvexError : espone
MemoryStore ..> QynvexError : segnala

note right of Qynvex
  Le scritture richiedono &mut self;
  la lettura usa &self.
end note
note bottom of MemoryStore
  Chiavi e valori in ingresso sono prestati;
  lo storage ne conserva copie possedute.
  get restituisce una copia indipendente.
end note
note right of QynvexError
  Varianti illustrative.
  Implementa Display e std::error::Error.
end note
@enduml
```

Il rombo pieno indica che il motore possiede lo storage; le frecce tratteggiate
indicano dipendenze. `+` indica elementi pubblici, `-` campi privati e `~`
operazioni interne accessibili al core, non all'applicazione: la loro
visibilità Rust precisa sarà definita nell'implementazione. `new` è una
funzione associata, non un metodo con `self`. Le varianti dell'errore
distinguono duplicato e chiave assente durante `update`. Non è previsto un
`trait` di storage nella V0.1.

## Diagramma di sequenza UML 2 — insert

Il diagramma mostra il comportamento osservabile nei due casi. La verifica
della presenza è logica: lo storage può usare l'API più adatta della `HashMap`,
senza imporre una ricerca separata prima dell'inserimento.

![Diagramma di sequenza dell'operazione insert](./sequenza-insert-v0.1.png)

```plantuml
@startuml
actor "Applicazione Rust" as App
participant "Core\nQynvex" as Core
participant "Storage\nMemoryStore" as Store

App -> Core : insert(key: &str, value: &[u8])
Core -> Store : insert(key, value)
note over Core, Store
  Chiave e valore sono prestati;
  la scrittura richiede &mut self.
end note
Store -> Store : valuta la presenza della chiave

alt Chiave assente
  Store -> Store : salva copie possedute di chiave e valore
  Store --> Core : Ok(())
  Core --> App : Ok(())
else Chiave già presente
  note right of Store
    Stato invariato:
    il valore esistente non viene sovrascritto.
  end note
  Store --> Core : Err(errore di duplicato)
  Core --> App : Err(errore di duplicato)
end
@enduml
```

Il risultato previsto è un `Result<(), QynvexError>`; la variante per il
duplicato è `DuplicateKey`. I valori sono byte arbitrari: lo storage non
interpreta né converte il loro contenuto.

## Diagramma di sequenza UML 2 — get

La lettura restituisce una copia indipendente. Il ramo di errore rappresenta
un eventuale errore operativo, non un errore attualmente previsto dalla
`HashMap` in memoria.

![Diagramma di sequenza dell'operazione get](./sequenza-get-v0.1.png)

```plantuml
@startuml
actor "Applicazione Rust" as App
participant "Core\nQynvex" as Core
participant "Storage\nMemoryStore" as Store

App -> Core : get(key: &str)
Core -> Store : get(key)
Store -> Store : cerca la chiave

alt Chiave presente
  Store -> Store : copia il valore
  Store --> Core : Ok(Some(copia))
  Core --> App : Ok(Some(copia))
else Chiave assente
  Store --> Core : Ok(None)
  Core --> App : Ok(None)
else Eventuale errore operativo
  Store --> Core : Err(errore operativo)
  Core --> App : Err(errore operativo)
end
@enduml
```

## Diagramma di sequenza UML 2 — update

L'aggiornamento modifica solo una chiave esistente; in caso di assenza
restituisce un errore e lascia invariato lo stato.

![Diagramma di sequenza dell'operazione update](./sequenza-update-v0.1.png)

```plantuml
@startuml
actor "Applicazione Rust" as App
participant "Core\nQynvex" as Core
participant "Storage\nMemoryStore" as Store

App -> Core : update(key: &str, value: &[u8])
Core -> Store : update(key, value)
Store -> Store : valuta la presenza della chiave

alt Chiave presente
  Store -> Store : sostituisce il valore con una copia posseduta
  Store --> Core : Ok(())
  Core --> App : Ok(())
else Chiave assente
  note right of Store : Stato invariato
  Store --> Core : Err(errore di chiave assente)
  Core --> App : Err(errore di chiave assente)
end
@enduml
```

## Diagramma di sequenza UML 2 — delete

L'assenza non è un errore; il ramo di errore operativo è previsto dal
contratto, ma non ha attualmente una causa recuperabile specifica nello
storage in memoria V0.1.

![Diagramma di sequenza dell'operazione delete](./sequenza-delete-v0.1.png)

```plantuml
@startuml
actor "Applicazione Rust" as App
participant "Core\nQynvex" as Core
participant "Storage\nMemoryStore" as Store

App -> Core : delete(key: &str)
Core -> Store : delete(key)
Store -> Store : valuta la presenza della chiave

alt Chiave presente
  Store -> Store : rimuove la coppia
  Store --> Core : Ok(true)
  Core --> App : Ok(true)
else Chiave assente
  note right of Store : Stato invariato
  Store --> Core : Ok(false)
  Core --> App : Ok(false)
else Eventuale errore operativo
  Store --> Core : Err(errore operativo)
  Core --> App : Err(errore operativo)
end
@enduml
```

## Organizzazione proposta

```text
src/
  lib.rs             # esporta il motore e gli errori pubblici
  core/
    mod.rs
    engine.rs        # Qynvex e delega allo storage
  storage/
    mod.rs           # confine interno al crate
    memory.rs        # implementazione e test unitari
  error/
    mod.rs           # QynvexError
tests/
  key_value.rs       # test attraverso la sola API pubblica
```

La suddivisione dei file è indicativa. Il modulo storage e la sua struttura
dati restano privati al crate; il chiamante non dipende dai loro nomi.

## Evoluzione e decisioni aperte

- **Valori:** la scelta di `Vec<u8>` consente dati binari senza imporre una
  codifica; eventuali API di comodità per il testo non fanno parte della V0.1.
- **Persistenza V0.2:** riprogettare il confine interno quando saranno note le
  garanzie di WAL, recupero, sincronizzazione e durabilità. Non basta sostituire
  la `HashMap`: apertura, errori I/O e coordinamento delle scritture richiedono
  un progetto esplicito. I `Result` di `get` e `delete` consentono di
  rappresentare errori, ma non definiscono ancora varianti I/O né garanzie
  di recupero o di stato: la persistenza potrebbe richiedere altre modifiche
  all'API.
- **Altri requisiti:** introdurre un'interfaccia Rust esplicita solo se un
  secondo backend o altre esigenze concrete la giustificano. Documenti,
  indici, query, rete e transazioni non fanno parte di questo design V0.1.

## Verifica del design

- Test unitari dello storage: CRUD, duplicato senza sovrascrittura,
  aggiornamento assente senza modifica, eliminazione assente, valori vuoti e
  byte arbitrari non UTF-8.
- Test d'integrazione dalla sola API pubblica: flusso completo, lettura dopo
  eliminazione, indipendenza tra istanze e nuova istanza vuota. Verificare che
  byte non UTF-8 e byte zero siano restituiti invariati, che un valore vuoto sia
  distinto da una chiave assente e che la copia restituita sia indipendente.
- Verificare che gli errori siano distinguibili per tipo e che il crate compili
  senza esporre lo storage; eseguire formattazione, test e lint del progetto.
- Se saranno introdotti errori operativi per `get` o `delete`, verificarne la
  propagazione distinta da `Ok(None)` e `Ok(false)`.
- Non usare test di riavvio come prova di persistenza V0.1: la perdita dei
  dati alla fine della vita dell'istanza è il comportamento previsto.

### Esecuzione dei test

Con la toolchain Rust e Cargo installati, dalla radice del repository eseguire:

```sh
cargo test
```

Il comando esegue tutti i test unitari, i test d'integrazione e gli esempi
verificabili nella documentazione. Per eseguire solo gruppi specifici:

```sh
cargo test --lib                          # test unitari della libreria
cargo test --test key_value --test error  # test d'integrazione
cargo test --doc                          # esempi nella documentazione
```
