// Tracciabilità contratto errori pubblico (V0.2 prima iterazione).
//
// Requisiti/sorgenti coperti:
// - docs/adr/015-errori.md:
//   - introduzione varianti per persistenza/recovery/incertezza.
//   - Error::source() per preservare la causa I/O originale.
// - docs/releases/v0.2/design.md:
//   - distinzione fra errori di dominio, errori formato/corruzione e stato bloccato.
use std::fmt;

/// Errori restituiti dalle operazioni Key-Value.
#[derive(Debug)]
#[non_exhaustive]
pub enum QynvexError {
    /// La chiave da inserire è già presente.
    DuplicateKey,
    /// La chiave da aggiornare non è presente.
    KeyNotFound,
    /// Errore I/O senza esito ambiguo dell'operazione.
    Io(std::io::Error),
    /// Esiste già un'altra istanza con lock attivo.
    DatabaseBusy,
    /// Il percorso di creazione esiste già.
    DatabaseAlreadyExists,
    /// Directory o file richiesti non rispettano il formato minimo del database.
    InvalidDatabase,
    /// Dati persistenti corrotti o incoerenti.
    CorruptedData,
    /// Versione o opcode non supportati.
    UnsupportedFormat,
    /// Limite strutturale superato.
    LimitExceeded,
    /// Sequenza LSN esaurita.
    LsnExhausted,
    /// Scrittura potenzialmente persistita ma non confermabile.
    CommitUncertain { lsn: u64, source: std::io::Error },
    /// Il WAL deve essere compattato prima di nuovi append.
    CheckpointRequired,
    /// Checkpoint avviato con esito non confermabile.
    CheckpointUncertain { source: std::io::Error },
    /// Istanza bloccata finché non viene riaperta.
    RecoveryRequired,
}

impl fmt::Display for QynvexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey => write!(f, "key already exists"),
            Self::KeyNotFound => write!(f, "key not found"),
            Self::Io(_) => write!(f, "i/o error"),
            Self::DatabaseBusy => write!(f, "database is busy"),
            Self::DatabaseAlreadyExists => write!(f, "database already exists"),
            Self::InvalidDatabase => write!(f, "invalid database"),
            Self::CorruptedData => write!(f, "corrupted data"),
            Self::UnsupportedFormat => write!(f, "unsupported format"),
            Self::LimitExceeded => write!(f, "limit exceeded"),
            Self::LsnExhausted => write!(f, "lsn exhausted"),
            Self::CommitUncertain { lsn, .. } => {
                write!(f, "commit outcome uncertain at lsn {lsn}")
            }
            Self::CheckpointRequired => write!(f, "checkpoint required"),
            Self::CheckpointUncertain { .. } => write!(f, "checkpoint outcome uncertain"),
            Self::RecoveryRequired => write!(f, "recovery required"),
        }
    }
}

impl std::error::Error for QynvexError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(source) => Some(source),
            Self::CommitUncertain { source, .. } => Some(source),
            Self::CheckpointUncertain { source } => Some(source),
            _ => None,
        }
    }
}

impl From<std::io::Error> for QynvexError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}
