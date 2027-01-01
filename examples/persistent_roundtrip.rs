// Tracciabilità esempio manuale:
// - docs/releases/v0.2/design.md:
//   create(path) + open(path) e recupero mutazioni confermate da WAL.
// - docs/releases/v0.2/piano-implementazione.md:
//   verifica pratica M4 (scrittura persistente + riapertura da altro processo/istanza).
use std::path::PathBuf;

use qynvex::Qynvex;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = db_path_from_args()?;
    println!("database path: {}", path.display());

    {
        let mut db = Qynvex::create(&path)?;
        db.insert("name", b"qynvex")?;
        db.insert("empty", b"")?;
        db.update("name", b"qynvex-v0.2")?;
        db.delete("empty")?;
        println!("created and wrote data");
    }

    {
        let db = Qynvex::open(&path)?;
        println!("reopened database");
        println!("name => {:?}", db.get("name")?);
        println!("empty => {:?}", db.get("empty")?);
    }

    Ok(())
}

fn db_path_from_args() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: cargo run --example persistent_roundtrip -- <db-path>")?;
    Ok(PathBuf::from(path))
}
