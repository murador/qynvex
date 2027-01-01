# ADR-016 — Checkpoint esplicito

Il WAL cresce a ogni mutazione. Rinviare tutta la compattazione impedirebbe
di verificare il recupero durante la sostituzione dei file.

**Decisione.** In V0.2 `checkpoint()` sospende le mutazioni e pubblica
lo snapshot durevole prima di ruotare il WAL, secondo il
[protocollo](../releases/v0.2/design.md#snapshot-e-compattazione).
Se il prossimo record supererebbe 8 GiB di WAL, rifiutarlo prima
dell'append con `CheckpointRequired`.

**Conseguenza.** Misurare la pausa. Per V0.2.x valutare una soglia
configurabile iniziale di 64 MiB, non attiva in V0.2. I byte riflettono
la variabilità dei valori meglio del conteggio delle operazioni.
Il checkpoint in background richiede un futuro modello di concorrenza.
