// Tracciabilità test persistenza (V0.2 prima iterazione).
//
// Requisiti/sorgenti coperti:
// - docs/releases/v0.2/piano-implementazione.md:
//   - M2: create/open con lock esclusivo e gestione percorsi incompleti/esistenti.
//   - M3/M4: replay WAL e recupero stato confermato dopo riapertura.
// - docs/releases/v0.2/design.md:
//   - contratto create/open, lock DatabaseBusy, replay consistente delle mutazioni.
// - docs/adr/011-lock.md e docs/adr/012-creazione-apertura.md:
//   - contesa lock e apertura fallita su database non inizializzato.
use std::fs::{File, create_dir};
use std::io::Read;

use qynvex::{Qynvex, QynvexError};
use tempfile::tempdir;

#[test]
fn create_open_and_recover_confirmed_mutations() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("db");

    {
        let mut db = Qynvex::create(&db_path).unwrap();
        assert!(matches!(db.insert("alpha", b"one"), Ok(())));
        assert!(matches!(db.insert("empty", b""), Ok(())));
        assert!(matches!(db.update("alpha", b"updated"), Ok(())));
        assert!(matches!(db.delete("empty"), Ok(true)));
        assert!(matches!(db.delete("missing"), Ok(false)));
        assert!(matches!(
            db.insert("alpha", b"duplicate"),
            Err(QynvexError::DuplicateKey)
        ));
    }

    let reopened = Qynvex::open(&db_path).unwrap();
    assert_eq!(reopened.get("alpha").unwrap(), Some(b"updated".to_vec()));
    assert!(matches!(reopened.get("empty"), Ok(None)));
}

#[test]
fn create_fails_if_path_already_exists() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("existing");
    create_dir(&db_path).unwrap();

    let result = Qynvex::create(&db_path);
    assert!(matches!(result, Err(QynvexError::DatabaseAlreadyExists)));
}

#[test]
fn open_fails_if_database_is_incomplete() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("incomplete");
    create_dir(&db_path).unwrap();
    File::create(db_path.join("LOCK")).unwrap();

    let result = Qynvex::open(&db_path);
    assert!(matches!(result, Err(QynvexError::Io(_))));
}

#[test]
fn open_is_exclusive_while_lock_is_held() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("db");
    let _first = Qynvex::create(&db_path).unwrap();

    let second = Qynvex::open(&db_path);
    assert!(matches!(second, Err(QynvexError::DatabaseBusy)));
}

#[test]
fn checkpoint_publishes_snapshot_and_compacts_wal() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("db");

    {
        let mut db = Qynvex::create(&db_path).unwrap();
        db.insert("alpha", b"one").unwrap();
        db.update("alpha", b"two").unwrap();
        db.insert("beta", b"value").unwrap();
        db.delete("beta").unwrap();
        db.checkpoint().unwrap();
    }

    assert!(db_path.join("snapshot").exists());
    assert_eq!(read_wal_base_lsn(&db_path), 4);

    let wal_size = std::fs::metadata(db_path.join("wal")).unwrap().len();
    assert_eq!(wal_size, 34);

    let reopened = Qynvex::open(&db_path).unwrap();
    assert_eq!(reopened.get("alpha").unwrap(), Some(b"two".to_vec()));
    assert!(matches!(reopened.get("beta"), Ok(None)));
}

#[test]
fn recovery_uses_snapshot_plus_new_wal_records() {
    let temp = tempdir().unwrap();
    let db_path = temp.path().join("db");

    {
        let mut db = Qynvex::create(&db_path).unwrap();
        db.insert("k1", b"v1").unwrap();
        db.insert("k2", b"v2").unwrap();
        db.checkpoint().unwrap();
        db.update("k1", b"v1-new").unwrap();
        db.delete("k2").unwrap();
        db.insert("k3", b"v3").unwrap();
    }

    let reopened = Qynvex::open(&db_path).unwrap();
    assert_eq!(reopened.get("k1").unwrap(), Some(b"v1-new".to_vec()));
    assert!(matches!(reopened.get("k2"), Ok(None)));
    assert_eq!(reopened.get("k3").unwrap(), Some(b"v3".to_vec()));
}

fn read_wal_base_lsn(db_path: &std::path::Path) -> u64 {
    let mut file = File::open(db_path.join("wal")).unwrap();
    let mut header = [0u8; 34];
    file.read_exact(&mut header).unwrap();
    u64::from_le_bytes(header[22..30].try_into().unwrap())
}
