# Roadmap operativa

Lo stato riportato qui è verificato sul codice e sui test presenti nel repository.
La baseline architetturale resta la visione delle evoluzioni future.

## V0.1 - Core e Key-Value

**Stato: chiusa il 29 dicembre 2026** — [Verbale V0.1.0](./releases/v0.1/chiusura.md)

Implementato:

- Crate Rust `qynvex` versione `0.1.0`.
- Tipo pubblico `Qynvex`.
- Operazioni `insert`, `get`, `update` e `delete`.
- Storage privato in memoria basato su `HashMap<String, Vec<u8>>`.
- Errori tipizzati `DuplicateKey` e `KeyNotFound`.
- Copie possedute in ingresso e in uscita.
- Supporto a valori vuoti e byte arbitrari.
- Test unitari dello storage e test d'integrazione dell'API pubblica.
- Suite `tests/contract.rs` per validare il contratto osservabile del core.

Verifiche attive:

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Documenti:

- [Piano V0.1](./releases/v0.1/piano-implementazione.md)
- [Design V0.1](./releases/v0.1/design.md)

## V0.2 - Persistence

**Stato: in progettazione, non implementata**

[Design e diagrammi UML](./releases/v0.2/design.md) ·
[Piano di implementazione](./releases/v0.2/piano-implementazione.md) ·
[ADR-009 proposta](./adr/009-durabilita.md)

- Progettare il formato del WAL e le relative garanzie.
- Definire i criteri di append, flush e sincronizzazione.
- Implementare recupero all'avvio.
- Gestire snapshot e corruzione dei record.
- Definire il comportamento dopo arresti anomali.
- Aggiungere test di riavvio e integrità.
- Aggiornare l'API pubblica solo per esigenze realmente emerse dal progetto.

## V0.3 - Document Store

**Stato: da fare**

- Modello `Document`.
- Identificativo stabile.
- Collezioni.
- Inserimento, recupero, aggiornamento ed eliminazione di documenti.
- Gestione dei metadati.
- Test e documentazione degli invarianti.

## V0.4-V0.5 - Indici e ricerca testuale

**Stato: da fare**

- Indice per chiave e metadata.
- Filtri.
- Ricerca full-text.
- Strategie di aggiornamento degli indici.

## V0.6-V0.7 - Ricerca vettoriale e ibrida

**Stato: da fare**

- Modello degli embedding.
- Ricerca vettoriale.
- Ricerca ibrida.
- Politiche di ranking e metriche.

## V0.8-V1.0 - Query engine, rete e LLM

**Stato: da fare**

- Parser, planner ed executor.
- API di rete.
- Sicurezza e concorrenza.
- Protocollo remoto.
- Integrazione RAG.

## Ordine di lavoro raccomandato

1. Riesaminare la proposta ADR-009 e le garanzie di recupero.
2. Chiudere le decisioni aperte del design prima di stabilizzare il formato su disco.
3. Implementare WAL e recupero con test di riavvio.
4. Solo dopo la persistenza, estendere il modello dati verso i documenti V0.3.