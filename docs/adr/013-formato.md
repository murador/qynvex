# ADR-013 — Formato binario v1 e identità del database

La rappresentazione Rust in memoria non è un contratto su disco. Due
file singolarmente validi possono appartenere a database diversi.

**Decisione.** Versionare il formato indipendentemente dal crate.
Generare un UUID v4 alla creazione, conservarne i 16 byte nel WAL e
nello snapshot e rifiutare identificativi diversi. Conservare la sequenza
LSN attraverso i checkpoint. Ordinare le coppie per byte della chiave.

**Conseguenza.** Congelare il [layout e i vettori di riferimento](../architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md#42-convenzioni-di-serializzazione)
prima del codec. L'ID rileva scambi accidentali, non autentica i file.
