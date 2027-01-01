# ADR-014 — Limiti dimensionali e CRC32C

Usare direttamente lunghezze lette da disco potrebbe provocare overflow
o allocazioni sproporzionate prima della verifica del contenuto.

**Decisione.** Usare CRC32C Castagnoli (`crc32c` 0.6.8 proposto).
Verificare separatamente l'header del record prima di usare le lunghezze,
poi il record completo. Applicare i [limiti persistenti](../releases/v0.2/design.md#limiti-persistenti)
con aritmetica controllata, anche allo stato risultante da una mutazione.

**Conseguenza.** Rifiutare preventivamente scritture non rappresentabili
senza consumare LSN. Il checksum rileva danni accidentali; non protegge
da manomissioni. Validare i limiti tenendo conto di RAM e spazio per
file temporanei durante il checkpoint.
