# Verbale di chiusura V0.1 — Core e Key-Value

**29 dicembre 2026 · Esito: milestone accettata e chiusa.**

Crate `qynvex` 0.1.0, Rust 2024, senza dipendenze esterne.
Il tag annotato `v0.1.0` identifica la revisione verificata
`7892cca7857c549ab02a2b713570ae9550803fea`. Il verbale è successivo
alla revisione. La chiusura non implica una pubblicazione su crates.io.

## Riscontro dei criteri di accettazione

Riferimenti: [piano](./piano-implementazione.md) e [design](./design.md).

| Criterio | Evidenza | Esito |
| --- | --- | --- |
| Creazione senza percorso, isolamento, CRUD | [API pubblica](../../../tests/key_value.rs), [contratto](../../../tests/contract.rs) | Superato |
| Duplicati, chiavi assenti, stato invariato dopo errori | [Errori](../../../tests/error.rs), [contratto](../../../tests/contract.rs) | Superato |
| Byte arbitrari, valori vuoti, copie indipendenti | [Storage](../../../src/storage/memory.rs), [contratto](../../../tests/contract.rs) | Superato |
| Uso esterno e limite di vita dei dati esplicito | [Documentazione ed esempio eseguibile](../../../src/lib.rs) | Superato |

## Verifica locale in WSL

| Comando | Risultato |
| --- | --- |
| `cargo build --release --locked` | Compilazione riuscita |
| `cargo test --locked` | 15 superati: 5 unitari, 6 di contratto, 3 di integrazione API/errori, 1 doc-test |
| `cargo fmt --check` | Conforme |
| `cargo clippy --locked --all-targets -- -D warnings` | Nessun warning |

Nessun impedimento emerso per l'avvio della [V0.2](../v0.2/design.md).
La V0.1 perde i dati alla distruzione dell'istanza. I test di contratto
restano il riferimento per verificare la modalità in memoria nella V0.2.
