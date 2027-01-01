# ADR-012 — Creazione distinta dall'apertura

La creazione implicita con `open` rischia di presentare come vuoto un
database incompleto o di inizializzare un percorso errato.

**Decisione.** `create` richiede una directory nuova con padre esistente.
`open` richiede `LOCK` e WAL definitivo validi. Non inizializzare una
directory esistente, nemmeno vuota. `new` e `Default` restano volatili.

**Conseguenza.** Seguire il [protocollo di creazione](../releases/v0.2/design.md#creazione-durevole).
Una creazione interrotta può lasciare file da diagnosticare: nessuna
rimozione automatica e nessuna ricostruzione da soli temporanei.
