# Documentazione Qynvex

Questa cartella separa la visione architetturale, lo stato delle milestone e
i documenti progettuali delle singole versioni.

## Stato

| Milestone | Stato | Evidenza |
| --- | --- | --- |
| V0.1 - Core Key-Value | Chiusa | [Verbale V0.1.0](./releases/v0.1/chiusura.md) |
| V0.2 - Persistence | In progettazione | [Design](./releases/v0.2/design.md), [piano](./releases/v0.2/piano-implementazione.md) |
| V0.3 - Document Store | Da fare | Collezioni e documenti con ID |
| V0.4-V0.5 - Indici e full-text | Da fare | Metadati, indici e ricerca testuale |
| V0.6-V0.7 - Ricerca vettoriale e ibrida | Da fare | Embedding e retrieval combinato |
| V0.8-V1.0 - Query, rete e LLM | Da fare | Query engine, API remota e integrazione RAG |

La V0.1 usa esclusivamente storage in memoria. I dati non sopravvivono alla
fine dell'istanza o del processo.

## Percorsi

- [Baseline architetturale](./architecture/baseline-v1.0.md): visione a lungo termine, moduli futuri, modello dei dati e strategia di persistenza.
- [Roadmap operativa](./roadmap.md): stato sintetico e prossimi passi.
- [V0.1 piano](./releases/v0.1/piano-implementazione.md): piano completo della prima milestone.
- [V0.1 design](./releases/v0.1/design.md): componenti, tipi, sequenze e confini dell'implementazione.

## Decisioni

- [ADR-009: conferma delle scritture e recupero](./adr/009-durabilita.md) (proposta V0.2, dettaglia ADR-004).

Le decisioni architetturali registrate nella baseline hanno lo stato definito dalla baseline. Quando una decisione cambia, aggiungere un ADR numerato nella cartella `adr/` e aggiornare il documento interessato.

## Verifica locale

Dalla radice del progetto:

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```