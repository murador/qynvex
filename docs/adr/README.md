# Registro delle decisioni architetturali

Gli ADR-001–008 rimangono nella [baseline, §14](../architecture/baseline-v1.0.md#14-decisioni-architetturali).
Gli ADR seguenti formalizzano gli orientamenti condivisi il
[31 dicembre 2026](../architecture/decisioni-architetturali-e-strategia-ai-native-v0.2.md).
Lo stato indica la maturità della decisione, non dell'implementazione.

| ADR | Decisione | Stato |
| --- | --- | --- |
| [009](./009-durabilita.md) | Conferma sincrona di ogni mutazione | Proposta condivisa, da verificare |
| [010](./010-piattaforme.md) | Linux e filesystem locali | Qualificazione da eseguire |
| [011](./011-lock.md) | Lock esclusivo stabile | MSRV da confermare |
| [012](./012-creazione-apertura.md) | Separazione di `create` e `open` | Sostituisce la creazione implicita |
| [013](./013-formato.md) | Formato v1 e identità del database | Da congelare con fixture |
| [014](./014-limiti-crc.md) | Limiti e CRC32C | Valori iniziali da validare |
| [015](./015-errori.md) | Errori pubblici e migrazione | Varianti e campi da stabilizzare |
| [016](./016-checkpoint.md) | Checkpoint esplicito | Automatismo rinviato alla V0.2.x |
| [017](./017-benchmark.md) | Benchmark comparabili | Baseline da misurare |
| [018](./018-ai-native.md) | Architettura AI-native | Direzione strategica condivisa |

Il [piano V0.2](../releases/v0.2/piano-implementazione.md) distingue il
congelamento dei contratti dalle verifiche sul motore. Per modificare una
decisione, aggiungere un ADR numerato, indicare quale sostituisce e
aggiornare questo registro e i documenti interessati.
