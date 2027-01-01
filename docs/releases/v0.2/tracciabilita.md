# Tracciabilità requisiti ↔ codice (V0.2, prima implementazione)

Questa vista collega rapidamente specifiche/ADR ai file implementativi e ai test.

## Matrice sintetica

| Requisito / scelta tecnica | Fonte | Implementazione | Verifica |
| --- | --- | --- | --- |
| Separazione `new`/`create`/`open` | [design](./design.md), [ADR-012](../../adr/012-creazione-apertura.md) | [engine.rs](../../../src/core/engine.rs), [persistence.rs](../../../src/core/persistence.rs) | [persistence.rs](../../../tests/persistence.rs) |
| Lock esclusivo stabile (`LOCK`) | [design](./design.md), [ADR-011](../../adr/011-lock.md) | [persistence.rs](../../../src/core/persistence.rs) | [persistence.rs](../../../tests/persistence.rs) |
| Append WAL + `sync_all` prima dell'applicazione | [design](./design.md), [ADR-009](../../adr/009-durabilita.md) | [engine.rs](../../../src/core/engine.rs), [persistence.rs](../../../src/core/persistence.rs) | [persistence.rs](../../../tests/persistence.rs) |
| Replay WAL in apertura | [design](./design.md), [piano](./piano-implementazione.md) | [persistence.rs](../../../src/core/persistence.rs) | [persistence.rs](../../../tests/persistence.rs) |
| Checkpoint con snapshot + compattazione WAL | [design](./design.md), [ADR-016](../../adr/016-checkpoint.md) | [engine.rs](../../../src/core/engine.rs), [persistence.rs](../../../src/core/persistence.rs) | [persistence.rs](../../../tests/persistence.rs) |
| Errori pubblici V0.2 (`CommitUncertain`, `RecoveryRequired`, ecc.) | [ADR-015](../../adr/015-errori.md) | [mod.rs](../../../src/error/mod.rs), [engine.rs](../../../src/core/engine.rs) | [error.rs](../../../tests/error.rs) |
| Contratto CRUD e semantica `get`/`delete` | [design](./design.md) | [memory.rs](../../../src/storage/memory.rs), [engine.rs](../../../src/core/engine.rs) | [contract.rs](../../../tests/contract.rs), [key_value.rs](../../../tests/key_value.rs) |
| Limiti e checksum CRC32C su WAL | [design](./design.md), [ADR-014](../../adr/014-limiti-crc.md) | [persistence.rs](../../../src/core/persistence.rs) | [persistence.rs](../../../tests/persistence.rs) |

## Vista visuale (grafo)

```mermaid
flowchart LR
  D[Design V0.2] --> E[src/core/engine.rs]
  D --> P[src/core/persistence.rs]
  A11[ADR-011 Lock] --> P
  A12[ADR-012 Create/Open] --> E
  A12 --> P
  A09[ADR-009 Durabilità] --> E
  A09 --> P
  A14[ADR-014 Limiti/CRC] --> P
  A16[ADR-016 Checkpoint] --> P
  A16 --> E
  A15[ADR-015 Errori] --> R[src/error/mod.rs]
  A15 --> E

  E --> TP[tests/persistence.rs]
  P --> TP
  R --> TE[tests/error.rs]
  E --> TC[tests/contract.rs]
  M[src/storage/memory.rs] --> TC
  M --> TK[tests/key_value.rs]
```

## Stato checkpoint

- `checkpoint()` ora pubblica snapshot e ruota il WAL in modo atomico a passaggi.
- L'automatismo a soglia resta fuori scope (M7, V0.2.x).
