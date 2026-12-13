use crate::{QynvexError, storage::memory::MemoryStore};

/// Motore Key-Value embedded con dati esclusivamente in memoria.
#[derive(Default)]
pub struct Qynvex {
    storage: MemoryStore,
}

impl Qynvex {
    /// Crea un'istanza vuota e indipendente.
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserisce una copia della chiave e del valore.
    ///
    /// Restituisce [`QynvexError::DuplicateKey`] se la chiave è già presente,
    /// senza modificare il valore esistente.
    pub fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        self.storage.insert(key, value)
    }

    /// Restituisce una copia del valore, o `None` se la chiave è assente.
    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError> {
        self.storage.get(key)
    }

    /// Sostituisce il valore associato a una chiave esistente.
    ///
    /// Restituisce [`QynvexError::KeyNotFound`] se la chiave è assente.
    pub fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        self.storage.update(key, value)
    }

    /// Rimuove la chiave, restituendo `true` se era presente.
    pub fn delete(&mut self, key: &str) -> Result<bool, QynvexError> {
        self.storage.delete(key)
    }
}
