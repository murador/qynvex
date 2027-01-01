// Tracciabilità storage in-memory:
// - docs/releases/v0.2/design.md (contratto CRUD):
//   regole di dominio locali (duplicate key, key not found, delete assente -> false).
// - docs/releases/v0.2/piano-implementazione.md:
//   riuso invarianti V0.1 in modalità volatile e come base per replay WAL.
use std::collections::{HashMap, hash_map::Entry};

use crate::QynvexError;

#[derive(Default)]
pub(crate) struct MemoryStore {
    // HashMap privata: il core possiede questa struttura e il modulo storage
    // ne controlla l'accesso. Le chiavi e i valori sono copie indipendenti.
    entries: HashMap<String, Vec<u8>>,
}

impl MemoryStore {
    pub(crate) fn contains_key(&self, key: &str) -> Result<bool, QynvexError> {
        Ok(self.entries.contains_key(key))
    }

    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn sorted_entries(&self) -> Vec<(String, Vec<u8>)> {
        let mut entries = self
            .entries
            .iter()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect::<Vec<_>>();
        entries.sort_by(|left, right| left.0.as_bytes().cmp(right.0.as_bytes()));
        entries
    }

    // Inserisce una coppia solo se la chiave è assente.
    //
    // key viene convertita in String posseduto e value in Vec<u8> posseduto,
    // così le successive modifiche ai buffer del chiamante non alterano lo store.
    // Entry::Occupied impedisce la sovrascrittura e restituisce DuplicateKey.
    pub(crate) fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        match self.entries.entry(key.to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(value.to_vec());
                Ok(())
            }
            Entry::Occupied(_) => Err(QynvexError::DuplicateKey),
        }
    }

    // Cerca una chiave senza modificare lo stato.
    //
    // None rappresenta assenza della chiave. Se presente, cloned restituisce
    // una copia indipendente del Vec<u8>, lasciando il valore interno intatto.
    pub(crate) fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError> {
        Ok(self.entries.get(key).cloned())
    }

    // Aggiorna esclusivamente una chiave già presente.
    //
    // get_mut restituisce un riferimento mutabile solo in caso di presenza;
    // altrimenti viene restituito KeyNotFound senza modificare lo stato.
    // Il nuovo Vec viene creato per copia prima di sostituire il valore esistente.
    pub(crate) fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        let current = self.entries.get_mut(key).ok_or(QynvexError::KeyNotFound)?;
        *current = value.to_vec();
        Ok(())
    }

    // Elimina una coppia in modo condizionale.
    //
    // remove restituisce Some soltanto se la chiave esisteva. In tal caso il
    // metodo restituisce true; l'assenza restituisce false, non un errore.
    pub(crate) fn delete(&mut self, key: &str) -> Result<bool, QynvexError> {
        Ok(self.entries.remove(key).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Verifica il comportamento combinato delle quattro operazioni e conferma
    // che chiavi diverse restano indipendenti durante lettura ed eliminazione.
    #[test]
    fn crud_keeps_keys_independent() {
        let mut store = MemoryStore::default();
        assert!(matches!(store.get("first"), Ok(None)));
        assert!(matches!(store.insert("first", b"one"), Ok(())));
        assert!(matches!(store.insert("second", b"two"), Ok(())));
        assert!(matches!(store.update("first", b"updated"), Ok(())));
        assert_eq!(store.get("first").unwrap(), Some(b"updated".to_vec()));
        assert_eq!(store.get("second").unwrap(), Some(b"two".to_vec()));
        assert!(matches!(store.delete("first"), Ok(true)));
        assert!(matches!(store.get("first"), Ok(None)));
        assert_eq!(store.get("second").unwrap(), Some(b"two".to_vec()));
        assert!(matches!(store.delete("first"), Ok(false)));
    }

    // Verifica che un inserimento duplicato sia un errore e che il valore
    // precedente non venga sostituito neanche parzialmente.
    #[test]
    fn duplicate_insert_does_not_replace_value() {
        let mut store = MemoryStore::default();
        assert!(matches!(store.insert("key", b"original"), Ok(())));
        assert!(matches!(
            store.insert("key", b"replacement"),
            Err(QynvexError::DuplicateKey)
        ));
        assert_eq!(store.get("key").unwrap(), Some(b"original".to_vec()));
    }

    // Verifica che l'aggiornamento di una chiave assente restituisca
    // KeyNotFound senza creare la chiave o modificare le coppie esistenti.
    #[test]
    fn update_missing_key_does_not_modify_store() {
        let mut store = MemoryStore::default();
        assert!(matches!(store.insert("existing", b"value"), Ok(())));
        assert!(matches!(
            store.update("missing", b"new"),
            Err(QynvexError::KeyNotFound)
        ));
        assert!(matches!(store.get("missing"), Ok(None)));
        assert_eq!(store.get("existing").unwrap(), Some(b"value".to_vec()));
    }

    // Verifica copie indipendenti, valori vuoti e preservazione dei byte
    // arbitrari, inclusi zero e sequenze non valide come testo UTF-8.
    #[test]
    fn stores_empty_and_arbitrary_bytes_and_copies_inputs_and_outputs() {
        let mut store = MemoryStore::default();
        let mut key = String::from("chiave-è");
        let mut value = vec![0, 0xff, 0x80];
        assert!(matches!(store.insert(&key, &value), Ok(())));
        assert!(matches!(store.insert("empty", b""), Ok(())));

        key.clear();
        value.clear();
        let mut retrieved = store.get("chiave-è").unwrap().unwrap();
        assert_eq!(retrieved, vec![0, 0xff, 0x80]);
        retrieved.clear();
        assert_eq!(store.get("chiave-è").unwrap(), Some(vec![0, 0xff, 0x80]));
        assert_eq!(store.get("empty").unwrap(), Some(vec![]));
        assert!(matches!(store.get("absent"), Ok(None)));
        assert!(matches!(store.delete("empty"), Ok(true)));
        assert!(matches!(store.get("empty"), Ok(None)));

        let mut updated = vec![0xfe, 0];
        assert!(matches!(store.update("chiave-è", &updated), Ok(())));
        updated.clear();
        assert_eq!(store.get("chiave-è").unwrap(), Some(vec![0xfe, 0]));
    }

    // Verifica che due istanze di MemoryStore siano indipendenti:
    // la scrittura sulla prima non deve comparire nella seconda.
    #[test]
    fn stores_are_independent() {
        let mut first = MemoryStore::default();
        let second = MemoryStore::default();
        assert!(matches!(first.insert("key", b"value"), Ok(())));
        assert!(matches!(second.get("key"), Ok(None)));
    }
}
