# Roadmap operativa

## V0.1 — Key-Value Engine

**Chiusa il 29 dicembre 2026.** Il crate `qynvex` 0.1.0 espone `Qynvex`
con `insert`, `get`, `update` e `delete`. Il core usa una
`HashMap<String, Vec<u8>>` privata, accetta valori binari anche vuoti
e restituisce copie indipendenti. I dati non sopravvivono all'istanza.
Gli errori di dominio sono `DuplicateKey` e `KeyNotFound`.

[Design](./releases/v0.1/design.md) · [Piano](./releases/v0.1/piano-implementazione.md) ·
[Test di contratto](../tests/contract.rs) · [Chiusura](./releases/v0.1/chiusura.md)

## V0.2 — Reliable Persistence

**In progettazione, M0 aperta.** Il prossimo passo è congelare i contratti
e le fixture binarie prima di implementare il codec. La release aggiungerà
una modalità persistente senza cambiare la semantica CRUD volatile.

- **M0–M2:** contratti, formato v1, creazione e apertura distinte, lock esclusivo.
- **M3–M4:** recupero dal WAL e conferma sincrona di ogni singola mutazione.
- **M5–M6:** checkpoint esplicito, rotazione, prove di guasto e benchmark.

Il checkpoint automatico è previsto per V0.2.x. Batch e letture zero-copy
sono sviluppi successivi, non condizioni di rilascio.

[Design](./releases/v0.2/design.md) · [Piano e verifiche](./releases/v0.2/piano-implementazione.md) ·
[Decisioni ADR-009–018](./adr/README.md)

## Evoluzione AI-native

Le tappe seguenti sono obiettivi, non funzionalità disponibili. La
[strategia AI-native](./adr/018-ai-native.md) anticipa la ricerca vettoriale
e privilegia il recupero del contesto rispetto a un motore SQL generalista.

| Release | Componente | Obiettivo |
| --- | --- | --- |
| V0.3 | AI Object Store | Oggetti, documenti, metadati, versionamento e transazioni ACID multi-oggetto |
| V0.4 | Vector Engine | Embedding, metriche, ricerca esatta e poi indici approssimati |
| V0.5 | Hybrid Retrieval | Ricerca testuale e semantica, filtri sui metadati e ranking combinato |
| V0.6 | AI Memory Engine | Memoria degli agenti, provenienza, validità temporale e scadenze |
| V0.7 | Context Engine | Selezione e deduplicazione dei contenuti entro un budget di token |
| V0.8 | Multi-Agent Storage | Concorrenza, isolamento e condivisione controllata |
| V0.9–V1.0 | AI Database Platform | Ottimizzazioni, API remote, sicurezza e integrazioni con agenti |
