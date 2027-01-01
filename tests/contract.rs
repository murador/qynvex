// Tracciabilità test contratto API:
// - docs/releases/v0.2/design.md (tabella CRUD/get): semantica visibile al chiamante.
// - docs/releases/v0.2/piano-implementazione.md: preservazione contratto V0.1.
use qynvex::{Qynvex, QynvexError};

#[test]
fn new_engine_is_empty_and_instances_are_independent() {
    let mut first = Qynvex::new();
    let mut second = Qynvex::new();

    assert!(matches!(first.get("alpha"), Ok(None)));
    assert!(matches!(first.delete("alpha"), Ok(false)));
    assert!(matches!(first.insert("alpha", b"one"), Ok(())));

    assert!(matches!(second.get("alpha"), Ok(None)));
    assert!(matches!(second.delete("alpha"), Ok(false)));
    assert_eq!(first.get("alpha").unwrap(), Some(b"one".to_vec()));
}

#[test]
fn duplicate_insert_and_failed_update_leave_state_invariant() {
    let mut db = Qynvex::new();
    assert!(matches!(db.insert("alpha", b"original"), Ok(())));
    assert!(matches!(db.insert("beta", b"other"), Ok(())));
    assert!(matches!(
        db.insert("alpha", b"replacement"),
        Err(QynvexError::DuplicateKey)
    ));
    assert!(matches!(
        db.update("missing", b"new-value"),
        Err(QynvexError::KeyNotFound)
    ));

    assert_eq!(db.get("alpha").unwrap(), Some(b"original".to_vec()));
    assert_eq!(db.get("beta").unwrap(), Some(b"other".to_vec()));
    assert!(matches!(db.get("missing"), Ok(None)));
}

#[test]
fn deleted_key_can_be_reinserted_with_a_new_value() {
    let mut db = Qynvex::new();
    assert!(matches!(db.insert("key", b"old"), Ok(())));
    assert!(matches!(db.delete("key"), Ok(true)));
    assert!(matches!(db.get("key"), Ok(None)));
    assert!(matches!(db.delete("key"), Ok(false)));
    assert!(matches!(db.insert("key", b"new"), Ok(())));
    assert_eq!(db.get("key").unwrap(), Some(b"new".to_vec()));
}

#[test]
fn binary_values_are_preserved_and_copied() {
    let mut db = Qynvex::new();
    let mut inserted = vec![0x00, 0xff, 0x80, 0x41, 0x00];
    assert!(matches!(db.insert("binary", &inserted), Ok(())));
    inserted.fill(0x7f);
    assert_eq!(
        db.get("binary").unwrap(),
        Some(vec![0x00, 0xff, 0x80, 0x41, 0x00])
    );

    let mut returned = db.get("binary").unwrap().unwrap();
    returned.fill(0);
    assert_eq!(
        db.get("binary").unwrap(),
        Some(vec![0x00, 0xff, 0x80, 0x41, 0x00])
    );

    let mut updated = vec![0xfe, 0x00, 0x81];
    assert!(matches!(db.update("binary", &updated), Ok(())));
    updated.fill(0);
    assert_eq!(db.get("binary").unwrap(), Some(vec![0xfe, 0x00, 0x81]));
}

#[test]
fn empty_values_and_absent_keys_have_distinct_results() {
    let mut db = Qynvex::new();
    assert!(matches!(db.get("empty"), Ok(None)));
    assert!(matches!(db.insert("empty", b""), Ok(())));
    assert_eq!(db.get("empty").unwrap(), Some(Vec::<u8>::new()));
    assert!(matches!(db.get("missing"), Ok(None)));
    assert!(matches!(db.delete("missing"), Ok(false)));
}

#[test]
fn keys_and_values_remain_distinct() {
    let mut db = Qynvex::new();
    assert!(matches!(db.insert("left", b"shared"), Ok(())));
    assert!(matches!(db.insert("right", b"shared"), Ok(())));
    assert!(matches!(db.update("left", b"left-only"), Ok(())));

    assert_eq!(db.get("left").unwrap(), Some(b"left-only".to_vec()));
    assert_eq!(db.get("right").unwrap(), Some(b"shared".to_vec()));

    assert!(matches!(db.delete("left"), Ok(true)));
    assert!(matches!(db.get("left"), Ok(None)));
    assert_eq!(db.get("right").unwrap(), Some(b"shared".to_vec()));
}
