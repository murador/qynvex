# ADR-017 — Prestazioni e durabilità misurabili

Una scrittura in memoria e una confermata dopo `sync_all` offrono
garanzie diverse. Le stime teoriche non sono risultati sperimentali.

**Decisione.** Misurare su Linux nativo con SSD, a parità di hardware,
dataset, durabilità, batch, thread e modalità embedded. Confrontare con
redb e, per carichi equivalenti, SQLite e RocksDB.

**Conseguenza.** Registrare versioni, configurazione, riscaldamento,
ripetizioni e dispersione. Misurare throughput sequenziale e misto 80/20,
latenze p50/p95/p99, MiB/s su valori da 4 KiB a 1 MiB, tempi di recupero
e pausa del checkpoint, picco RAM e amplificazione delle scritture.
Pubblicare separatamente le [prove di guasto](../releases/v0.2/piano-implementazione.md).
