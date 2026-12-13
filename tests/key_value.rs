use qynvex::{Qynvex, QynvexError};

#[test]
fn public_api_supports_crud_and_typed_errors() {
    let mut db = Qynvex::new();
    assert_eq!(db.get("key"), Ok(None));
    assert_eq!(db.delete("key"), Ok(false));
    assert_eq!(db.update("key", b"value"), Err(QynvexError::KeyNotFound));
    assert_eq!(db.insert("key", b"initial"), Ok(()));
    assert_eq!(db.insert("key", b"other"), Err(QynvexError::DuplicateKey));
    assert_eq!(db.get("key"), Ok(Some(b"initial".to_vec())));
    assert_eq!(db.update("key", b"updated"), Ok(()));
    assert_eq!(db.get("key"), Ok(Some(b"updated".to_vec())));
    assert_eq!(db.delete("key"), Ok(true));
    assert_eq!(db.get("key"), Ok(None));
    assert_eq!(db.delete("key"), Ok(false));
}

#[test]
fn public_api_preserves_bytes_and_independent_values() {
    let mut db = Qynvex::new();
    let mut other = Qynvex::new();
    let mut value = vec![0, 0xff, 0x80];
    assert_eq!(db.insert("binary", &value), Ok(()));
    assert_eq!(db.insert("empty", b""), Ok(()));
    value.clear();
    assert_eq!(db.get("empty"), Ok(Some(vec![])));
    assert_eq!(db.get("missing"), Ok(None));
    let mut copy = db.get("binary").unwrap().unwrap();
    assert_eq!(copy, vec![0, 0xff, 0x80]);
    copy.clear();
    assert_eq!(db.get("binary"), Ok(Some(vec![0, 0xff, 0x80])));
    assert_eq!(other.get("binary"), Ok(None));
    assert_eq!(other.insert("binary", b"other"), Ok(()));
    assert_eq!(db.get("binary"), Ok(Some(vec![0, 0xff, 0x80])));
    assert_eq!(Qynvex::new().get("binary"), Ok(None));
}
