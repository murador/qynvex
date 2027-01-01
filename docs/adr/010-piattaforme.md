# ADR-010 — Piattaforme e filesystem

La conferma [sincrona](./009-durabilita.md) dipende dal comportamento
reale di lock, rename e sincronizzazione di file e directory. Non basta
che le API siano disponibili su più sistemi.

**Decisione.** Qualificare prima Linux x86-64 e ARM64 su Ext4 locale.
In WSL2 usare il filesystem Linux, non `/mnt/c`, per sviluppo e prove di
processo. XFS e Btrfs richiedono qualifiche separate; APFS e NTFS nativo
sono sviluppi futuri. NFS e SMB sono fuori ambito V0.2.

**Conseguenza.** Documentare configurazione, dispositivo e garanzie
verificate. Né un test sotto hypervisor né l'arresto di un processo
certificano la resistenza alla perdita di alimentazione.
