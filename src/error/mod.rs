use std::fmt;

/// Errori restituiti dalle operazioni Key-Value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QynvexError {
    /// La chiave da inserire è già presente.
    DuplicateKey,
    /// La chiave da aggiornare non è presente.
    KeyNotFound,
}
// implementazione di Display per QynvexError
// Display fornisce una rappresentazione leggibile dell'errore.
impl fmt::Display for QynvexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateKey => write!(f, "key already exists"),
            Self::KeyNotFound => write!(f, "key not found"),
        }
    }
}

impl std::error::Error for QynvexError {}
