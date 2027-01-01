# ADR-018 — Architettura AI-native

Un RDBMS generalista sposterebbe le priorità sul modello relazionale.
Un archivio di soli vettori non gestirebbe il ciclo di vita delle fonti
e della memoria degli agenti.

**Decisione.** Costruire un database per memoria e contesto sopra il core
Key-Value binario. Separare persistenza, oggetti, ricerca vettoriale e
ibrida, memoria e composizione del contesto. Inferenza e generazione degli
embedding restano esterne al core. SQL, JOIN e planner relazionale
generalista non sono obiettivi della V1.0.

**Conseguenza.** Conservare le fonti e associare gli embedding a revisione,
modello, dimensione e metrica. Non confrontare spazi incompatibili né
presentare revisioni obsolete come correnti. Dichiarare la consistenza
degli indici. La [roadmap](../roadmap.md) rinvia alla V0.3 le transazioni
multi-oggetto: la V0.2 garantisce nel progetto solo la durabilità delle
singole mutazioni, non l'atomicità di un batch.
