# ADR-015 — Errori pubblici e migrazione dalla V0.1

Un generico errore I/O non dice se sia sicuro ritentare. Distinguere i
rifiuti preventivi dagli esiti incerti e preservare la causa originale
tramite `Display` ed `Error::source()` per gli errori con causa I/O.

| Esito proposto | Effetto e azione del chiamante |
| --- | --- |
| `DuplicateKey`, `KeyNotFound`, `LimitExceeded` | Nessuna modifica; correggere la richiesta |
| `LsnExhausted` | Niente nuove mutazioni; letture e checkpoint possibili |
| `CheckpointRequired` | Nessun append; eseguire un checkpoint prima di riprovare |
| `DatabaseBusy`, `DatabaseAlreadyExists` | Nessuna nuova istanza; verificare proprietario o percorso |
| `InvalidDatabase`, `CorruptedData`, `UnsupportedFormat`, `UnsupportedPlatform` | Apertura non riuscita; nessuno stato parziale esposto |
| `Io(std::io::Error)` | Nessun esito ambiguo; prima della mutazione l'istanza resta utilizzabile |
| `CommitUncertain { lsn, source }` | La mutazione può riapparire; riaprire e verificare prima di decidere se ripetere |
| `CheckpointUncertain { source }` | Pubblicazione incerta; riaprire, preservando le mutazioni confermate |
| `RecoveryRequired` | Istanza bloccata dopo esito incerto; nessuna operazione, nemmeno letture |

**Migrazione prevista.** `QynvexError` conserverà `Debug`, ma non `Copy`,
`Clone`, `PartialEq` o `Eq` per poter contenere `std::io::Error`.
Con `#[non_exhaustive]` i `match` esterni richiederanno un ramo di
fallback. Nei test sostituire il confronto di `Result` interi con:

```rust
assert!(matches!(result, Err(QynvexError::DuplicateKey)));
```

Congelare nomi e campi sulla base della [proposta di enum](../architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md#51-contratto-proposto).
