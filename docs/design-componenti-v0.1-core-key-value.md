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
| Errori | Rende distinguibili duplicato e chiave assente durante l'aggiornamento. | Tipo pubblico indipendente da `HashMap`, usato anche internamente. |

Il core può contenere direttamente `MemoryStore`: il confine è dato dai metodi
interni e dalla visibilità dei moduli. Non servono `trait`, generici, oggetti
dinamici o factory per la sola V0.1. Una sostituzione dello storage può
richiedere modifiche interne al core; non si promette sostituibilità a runtime
né compatibilità invariata per requisiti futuri.

## Contratti e comportamento

Proposta di superficie pubblica, da confermare prima della pubblicazione:

```rust
impl Qynvex {
    pub fn new() -> Self;
    pub fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
    pub fn get(&self, key: &str) -> Option<Vec<u8>>;
    pub fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError>;
    pub fn delete(&mut self, key: &str) -> bool;
}
```

| Operazione | Chiave presente | Chiave assente |
| --- | --- | --- |
| `insert` | Errore tipizzato di duplicato; valore invariato. | Inserisce e restituisce `Ok(())`. |
| `get` | Restituisce `Some` con una copia posseduta del valore. | Restituisce `None`. |
| `update` | Sostituisce il valore e restituisce `Ok(())`. | Errore tipizzato di chiave assente; stato invariato. |
| `delete` | Rimuove la coppia e restituisce `true`. | Restituisce `false`; stato invariato. |

Le chiavi sono stringhe UTF-8; i valori sono byte arbitrari, anche non UTF-8.
Lo storage conserva copie possedute e `get` restituisce una copia indipendente.
Per i valori testuali, codifica e decodifica sono responsabilità del chiamante.
I valori vuoti sono ammessi e distinti da una chiave assente. `new` crea
un'istanza vuota e indipendente; la distruzione dell'istanza ne elimina i dati.
Le scritture richiedono `&mut self`, la lettura `&self`: non viene introdotta
sincronizzazione concorrente interna. Gli errori pubblici implementano
`Display` e `std::error::Error` e sono distinguibili senza interpretare testo.

## Diagramma delle classi UML 2 — tipi Rust

Il diagramma integra quello delle componenti: le classi UML rappresentano
`struct` Rust, mentre `QynvexError` rappresenta un `enum`. È una proposta di
organizzazione interna, non un'implementazione già esistente; i nomi dei campi
e delle varianti di errore sono illustrativi.

![Diagramma delle classi e dei tipi Rust](./classi-v0.1-core-key-value.png)

```plantuml
@startuml
top to bottom direction
skinparam classAttributeIconSize 0

class Qynvex <<struct pubblica>> {
  - storage: MemoryStore
  + {static} new(): Qynvex
  + insert(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  + get(&self, key: &str): Option<Vec<u8>>
  + update(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  + delete(&mut self, key: &str): bool
}

class MemoryStore <<struct interna>> {
  - entries: HashMap<String, Vec<u8>>
  ~ insert(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  ~ get(&self, key: &str): Option<Vec<u8>>
  ~ update(&mut self, key: &str, value: &[u8]): Result<(), QynvexError>
  ~ delete(&mut self, key: &str): bool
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
funzione associata, non un metodo con `self`. Le varianti dell'errore devono
distinguere duplicato e chiave assente durante `update`; nomi e contenuto
restano da definire. Non è previsto un `trait` di storage nella V0.1.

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

Il risultato è un `Result<(), QynvexError>`; il nome concreto della variante
per il duplicato resta da definire. I valori sono byte arbitrari: lo storage
non interpreta né converte il loro contenuto.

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
  un progetto esplicito. In particolare `get -> Option<Vec<u8>>` e
  `delete -> bool` non possono rappresentare errori I/O; una soluzione
  persistente potrebbe richiedere nuove API o firme incompatibili.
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
- Non usare test di riavvio come prova di persistenza V0.1: la perdita dei
  dati alla fine della vita dell'istanza è il comportamento previsto.
