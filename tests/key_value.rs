// Tracciabilità test regressione public API:
// - docs/releases/v0.2/piano-implementazione.md (M4): casi CRUD riutilizzati sulle API pubbliche.
// - docs/adr/015-errori.md: verifica pattern di errore tipizzato senza uguaglianza strutturale.
use qynvex::{Qynvex, QynvexError};

#[test]
fn public_api_supports_crud_and_typed_errors() {
    let mut db = Qynvex::new();
    assert!(matches!(db.get("key"), Ok(None)));
    assert!(matches!(db.delete("key"), Ok(false)));
    assert!(matches!(
        db.update("key", b"value"),
        Err(QynvexError::KeyNotFound)
    ));
    assert!(matches!(db.insert("key", b"initial"), Ok(())));
    assert!(matches!(
        db.insert("key", b"other"),
        Err(QynvexError::DuplicateKey)
    ));
    assert_eq!(db.get("key").unwrap(), Some(b"initial".to_vec()));
    assert!(matches!(db.update("key", b"updated"), Ok(())));
    assert_eq!(db.get("key").unwrap(), Some(b"updated".to_vec()));
    assert!(matches!(db.delete("key"), Ok(true)));
    assert!(matches!(db.get("key"), Ok(None)));
    assert!(matches!(db.delete("key"), Ok(false)));
}

#[test]
fn public_api_preserves_bytes_and_independent_values() {
    let mut db = Qynvex::new();
    let mut other = Qynvex::new();
    let mut value = vec![0, 0xff, 0x80];
    assert!(matches!(db.insert("binary", &value), Ok(())));
    assert!(matches!(db.insert("empty", b""), Ok(())));
    value.clear();
    assert_eq!(db.get("empty").unwrap(), Some(vec![]));
    assert!(matches!(db.get("missing"), Ok(None)));
    let mut copy = db.get("binary").unwrap().unwrap();
    assert_eq!(copy, vec![0, 0xff, 0x80]);
    copy.clear();
    assert_eq!(db.get("binary").unwrap(), Some(vec![0, 0xff, 0x80]));
    assert!(matches!(other.get("binary"), Ok(None)));
    assert!(matches!(other.insert("binary", b"other"), Ok(())));
    assert_eq!(db.get("binary").unwrap(), Some(vec![0, 0xff, 0x80]));
    assert!(matches!(Qynvex::new().get("binary"), Ok(None)));
}
