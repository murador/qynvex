// Tracciabilità implementazione Core (V0.2 prima iterazione).
//
// Requisiti/sorgenti coperti:
// - docs/releases/v0.2/design.md:
//   - contratto pubblico: new/create/open/checkpoint + CRUD invariato.
//   - sequenza di scrittura: validazione in memoria, append WAL, applicazione stato.
// - docs/adr/009-durabilita.md:
//   - su commit incerto l'istanza entra in stato bloccato (RecoveryRequired).
// - docs/adr/012-creazione-apertura.md:
//   - separazione esplicita modalità volatile (new) e persistente (create/open).
// - docs/adr/015-errori.md:
//   - rifiuto letture/scritture in stato di recovery-required.
use std::path::Path;

use crate::{
    QynvexError,
    core::persistence::{Persistence, WalOperation},
    storage::memory::MemoryStore,
};

const MAX_ACTIVE_PAIRS: usize = 10_000_000;

enum EngineState {
    Ready,
    RecoveryRequired,
}

/// Motore Key-Value embedded con modalità volatile o persistente.
pub struct Qynvex {
    storage: MemoryStore,
    persistence: Option<Persistence>,
    state: EngineState,
}

impl Default for Qynvex {
    fn default() -> Self {
        Self {
            storage: MemoryStore::default(),
            persistence: None,
            state: EngineState::Ready,
        }
    }
}

impl Qynvex {
    /// Crea un'istanza volatile vuota e indipendente.
    pub fn new() -> Self {
        Self::default()
    }

    /// Crea un nuovo database persistente nella directory indicata.
    pub fn create(path: impl AsRef<Path>) -> Result<Self, QynvexError> {
        let persistence = Persistence::create(path.as_ref())?;
        Ok(Self {
            storage: MemoryStore::default(),
            persistence: Some(persistence),
            state: EngineState::Ready,
        })
    }

    /// Apre un database persistente esistente e ricostruisce lo stato dal WAL.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, QynvexError> {
        let (persistence, storage) = Persistence::open(path.as_ref())?;
        Ok(Self {
            storage,
            persistence: Some(persistence),
            state: EngineState::Ready,
        })
    }

    /// Esegue checkpoint persistente (snapshot + compattazione WAL) in modalità persistente.
    pub fn checkpoint(&mut self) -> Result<(), QynvexError> {
        self.ensure_ready()?;
        let sorted_entries = self.storage.sorted_entries();
        if let Some(persistence) = self.persistence.as_mut()
            && let Err(error) = persistence.checkpoint(&sorted_entries)
        {
            if matches!(error, QynvexError::CheckpointUncertain { .. }) {
                self.state = EngineState::RecoveryRequired;
            }
            return Err(error);
        }
        Ok(())
    }

    /// Inserisce una copia della chiave e del valore.
    ///
    /// Restituisce [`QynvexError::DuplicateKey`] se la chiave è già presente,
    /// senza modificare il valore esistente.
    pub fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        self.ensure_ready()?;
        if self.storage.contains_key(key)? {
            return Err(QynvexError::DuplicateKey);
        }
        if self.persistence.is_some() && self.storage.len() >= MAX_ACTIVE_PAIRS {
            return Err(QynvexError::LimitExceeded);
        }
        if let Some(persistence) = self.persistence.as_mut()
            && let Err(error) = persistence.append(WalOperation::Insert, key, value)
        {
            if matches!(error, QynvexError::CommitUncertain { .. }) {
                self.state = EngineState::RecoveryRequired;
            }
            return Err(error);
        }
        self.storage.insert(key, value)
    }

    /// Restituisce una copia del valore, o `None` se la chiave è assente.
    pub fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError> {
        self.ensure_ready()?;
        self.storage.get(key)
    }

    /// Sostituisce il valore associato a una chiave esistente.
    ///
    /// Restituisce [`QynvexError::KeyNotFound`] se la chiave è assente.
    pub fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        self.ensure_ready()?;
        if !self.storage.contains_key(key)? {
            return Err(QynvexError::KeyNotFound);
        }
        if let Some(persistence) = self.persistence.as_mut()
            && let Err(error) = persistence.append(WalOperation::Update, key, value)
        {
            if matches!(error, QynvexError::CommitUncertain { .. }) {
                self.state = EngineState::RecoveryRequired;
            }
            return Err(error);
        }
        self.storage.update(key, value)
    }

    /// Rimuove la chiave, restituendo `true` se era presente.
    pub fn delete(&mut self, key: &str) -> Result<bool, QynvexError> {
        self.ensure_ready()?;
        if !self.storage.contains_key(key)? {
            return Ok(false);
        }
        if let Some(persistence) = self.persistence.as_mut()
            && let Err(error) = persistence.append(WalOperation::Delete, key, &[])
        {
            if matches!(error, QynvexError::CommitUncertain { .. }) {
                self.state = EngineState::RecoveryRequired;
            }
            return Err(error);
        }
        self.storage.delete(key)
    }

    fn ensure_ready(&self) -> Result<(), QynvexError> {
        match self.state {
            EngineState::Ready => Ok(()),
            EngineState::RecoveryRequired => Err(QynvexError::RecoveryRequired),
        }
    }
}
