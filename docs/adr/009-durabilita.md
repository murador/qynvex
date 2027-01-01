# ADR-009 — Conferma delle scritture e recupero

**Stato: proposta del 29 dicembre, condivisa il 31 dicembre 2026.** Dettaglia ADR-004 della
[baseline](../architecture/baseline-v1.0.md) senza sostituirla.

## Contesto

Il WAL permette di ricostruire lo stato, ma la sola scrittura in un buffer
non dice al chiamante se un'operazione sopravvivrà a un arresto.
La V0.2 deve mantenere il comportamento delle operazioni rifiutate dalla V0.1.

## Decisione proposta

Per ogni database persistente, un solo motore detiene il lock esclusivo.
Validare prima di scrivere. Per ogni mutazione effettiva aggiungere un
record completo, svuotare gli eventuali buffer e chiamare `sync_all` sul
WAL prima di applicare la modifica in memoria e restituire successo.
Alla creazione rendere durevole anche la voce di directory prima di
accettare scritture. Non affidare la durabilità a `Drop`.

| Punto di arresto | Stato atteso alla riapertura |
| --- | --- |
| Prima dell'append | Nessun effetto della richiesta |
| Durante append o sincronizzazione | Prefisso valido; un record finale completo può essere presente anche senza conferma |
| Dopo sincronizzazione, prima della risposta | Operazione recuperata, anche se il chiamante non ha ricevuto successo |
| Dopo successo | Operazione recuperata, salvo successive modifiche valide |

Un errore durante append, flush o sincronizzazione rende incerto l'esito:
restituire `CommitUncertain` e rifiutare anche le letture con
`RecoveryRequired` fino alla riapertura ([ADR-015](./015-errori.md)).
Non ritentare automaticamente. Un errore di validazione, invece, non tocca
né log né memoria e lascia l'istanza utilizzabile.

## Alternative e conseguenze

- Scrivere prima in memoria richiederebbe un rollback in caso di errore.
- Il solo flush non garantisce il trasferimento sul dispositivo. Raggruppare
  le sincronizzazioni può ridurre la latenza media, ma richiede un nuovo
  contratto di conferma: rimandato.
- Una sincronizzazione per mutazione aumenta il costo delle scritture.
  Le garanzie presuppongono un filesystem locale che rispetti lock,
  sincronizzazione dei file e delle directory e sostituzione atomica.
  Non coprono perdita del dispositivo o corruzione arbitraria dei dati.

Prima dell'accettazione verificare i punti di arresto e il supporto del
filesystem come indicato nel [piano V0.2](../releases/v0.2/piano-implementazione.md).


