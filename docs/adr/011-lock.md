# ADR-011 — Lock esclusivo stabile

Un lock sul WAL proteggerebbe il vecchio file dopo la rotazione;
la sola presenza di un file sentinella non distingue un crash da un
proprietario attivo.

**Decisione.** Acquisire senza attesa un lock esclusivo su `LOCK` con
`std::fs::File::try_lock()` (Rust 1.89 come minimo proposto).
Conservare il descrittore per tutta la vita dell'istanza. Restituire
`DatabaseBusy` in caso di contesa, senza mascherare gli errori I/O.

**Conseguenza.** Non cancellare né sostituire `LOCK`. Il sistema libera
il lock alla chiusura dell'ultimo descrittore associato, anche dopo un
crash se non rimangono duplicati o descrittori ereditati. La garanzia
vale fra processi cooperanti, senza sostituzione esterna dei file.
