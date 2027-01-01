# Documentazione Qynvex

Qynvex è un motore embedded in Rust per la memoria e il contesto dei sistemi AI.
La **V0.1** offre un archivio Key-Value volatile. In **V0.2** è ora presente una
prima implementazione della persistenza con create/open, WAL, lock esclusivo,
replay all'avvio e checkpoint con snapshot + compattazione del WAL.

## Da dove iniziare

| Per capire… | Documento | Contenuto |
| --- | --- | --- |
| Cosa esiste e cosa viene dopo | [Roadmap](./roadmap.md) | Stato delle release e priorità AI-native |
| Perché sono state fatte queste scelte | [Registro ADR](./adr/README.md) | Decisioni, alternative e conseguenze |
| Come funzionerà la persistenza | [Design V0.2](./releases/v0.2/design.md) | API, formati, recupero e checkpoint |
| Cosa serve per rilasciarla | [Piano V0.2](./releases/v0.2/piano-implementazione.md) | Milestone, prove e criteri di accettazione |
| Come verificare requisito→codice→test | [Tracciabilità V0.2](./releases/v0.2/tracciabilita.md) | Mappa visuale e matrice di copertura |

## Architettura e fonti

Le [decisioni del 31 dicembre 2026](./architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md)
raccolgono la strategia AI-native, i vettori binari di riferimento e le
proprietà da verificare. Per stato e priorità usare la roadmap; per i
contratti della release usare il design e gli ADR collegati.
La [baseline 1.0](./architecture/baseline-v1.0.md) conserva la proposta
iniziale e gli ADR-001–008, non il calendario corrente.

## V0.1 — Core Key-Value (chiusa)

- [Verbale V0.1.0](./releases/v0.1/chiusura.md): risultati e verifiche.
- [V0.1 piano](./releases/v0.1/piano-implementazione.md): piano completo della prima milestone.
- [V0.1 design](./releases/v0.1/design.md): componenti, tipi, sequenze e confini dell'implementazione.

## Verifica locale

Dalla radice del progetto:

```sh
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

## Esempi manuali

Per una prova rapida:

```sh
# CRUD volatile (nessun file su disco)
cargo run --example volatile_crud

# create/open con persistenza WAL (il path deve non esistere)
cargo run --example persistent_roundtrip -- /tmp/qynvex-manual-db

# verifica lock esclusivo: la seconda open fallisce con DatabaseBusy
cargo run --example lock_contention -- /tmp/qynvex-lock-db
```

