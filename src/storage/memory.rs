use std::collections::{HashMap, hash_map::Entry};

use crate::QynvexError;

#[derive(Default)]
pub(crate) struct MemoryStore {
    entries: HashMap<String, Vec<u8>>,
}

impl MemoryStore {
    pub(crate) fn insert(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        match self.entries.entry(key.to_owned()) {
            Entry::Vacant(entry) => {
                entry.insert(value.to_vec());
                Ok(())
            }
            Entry::Occupied(_) => Err(QynvexError::DuplicateKey),
        }
    }

    pub(crate) fn get(&self, key: &str) -> Result<Option<Vec<u8>>, QynvexError> {
        Ok(self.entries.get(key).cloned())
    }

    pub(crate) fn update(&mut self, key: &str, value: &[u8]) -> Result<(), QynvexError> {
        let current = self.entries.get_mut(key).ok_or(QynvexError::KeyNotFound)?;
        *current = value.to_vec();
        Ok(())
    }

    pub(crate) fn delete(&mut self, key: &str) -> Result<bool, QynvexError> {
        Ok(self.entries.remove(key).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crud_keeps_keys_independent() {
        let mut store = MemoryStore::default();
        assert_eq!(store.get("first"), Ok(None));
        assert_eq!(store.insert("first", b"one"), Ok(()));
        assert_eq!(store.insert("second", b"two"), Ok(()));
        assert_eq!(store.update("first", b"updated"), Ok(()));
        assert_eq!(store.get("first"), Ok(Some(b"updated".to_vec())));
        assert_eq!(store.get("second"), Ok(Some(b"two".to_vec())));
        assert_eq!(store.delete("first"), Ok(true));
        assert_eq!(store.get("first"), Ok(None));
        assert_eq!(store.get("second"), Ok(Some(b"two".to_vec())));
        assert_eq!(store.delete("first"), Ok(false));
    }

    #[test]
    fn duplicate_insert_does_not_replace_value() {
        let mut store = MemoryStore::default();
        assert_eq!(store.insert("key", b"original"), Ok(()));
        assert_eq!(
            store.insert("key", b"replacement"),
            Err(QynvexError::DuplicateKey)
        );
        assert_eq!(store.get("key"), Ok(Some(b"original".to_vec())));
    }

    #[test]
    fn update_missing_key_does_not_modify_store() {
        let mut store = MemoryStore::default();
        assert_eq!(store.insert("existing", b"value"), Ok(()));
        assert_eq!(
            store.update("missing", b"new"),
            Err(QynvexError::KeyNotFound)
        );
        assert_eq!(store.get("missing"), Ok(None));
        assert_eq!(store.get("existing"), Ok(Some(b"value".to_vec())));
    }

    #[test]
    fn stores_empty_and_arbitrary_bytes_and_copies_inputs_and_outputs() {
        let mut store = MemoryStore::default();
        let mut key = String::from("chiave-è");
        let mut value = vec![0, 0xff, 0x80];
        assert_eq!(store.insert(&key, &value), Ok(()));
        assert_eq!(store.insert("empty", b""), Ok(()));

        key.clear();
        value.clear();
        let mut retrieved = store.get("chiave-è").unwrap().unwrap();
        assert_eq!(retrieved, vec![0, 0xff, 0x80]);
        retrieved.clear();
        assert_eq!(store.get("chiave-è"), Ok(Some(vec![0, 0xff, 0x80])));
        assert_eq!(store.get("empty"), Ok(Some(vec![])));
        assert_eq!(store.get("absent"), Ok(None));
        assert_eq!(store.delete("empty"), Ok(true));
        assert_eq!(store.get("empty"), Ok(None));

        let mut updated = vec![0xfe, 0];
        assert_eq!(store.update("chiave-è", &updated), Ok(()));
        updated.clear();
        assert_eq!(store.get("chiave-è"), Ok(Some(vec![0xfe, 0])));
    }

    #[test]
    fn stores_are_independent() {
        let mut first = MemoryStore::default();
        let second = MemoryStore::default();
        assert_eq!(first.insert("key", b"value"), Ok(()));
        assert_eq!(second.get("key"), Ok(None));
    }
}
