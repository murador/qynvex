// Tracciabilità esempio manuale:
// - docs/adr/011-lock.md:
//   lock esclusivo stabile e rifiuto immediato in contesa.
// - docs/releases/v0.2/design.md:
//   in caso di seconda apertura concorrente, ritorno DatabaseBusy.
use std::path::PathBuf;

use qynvex::{Qynvex, QynvexError};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = db_path_from_args()?;
    println!("database path: {}", path.display());

    let _first = Qynvex::create(&path)?;
    println!("first instance created and lock acquired");

    match Qynvex::open(&path) {
        Err(QynvexError::DatabaseBusy) => {
            println!("second open correctly failed with DatabaseBusy");
        }
        Ok(_) => {
            return Err("unexpected success: second instance should not open".into());
        }
        Err(other) => {
            return Err(format!("unexpected error: {other}").into());
        }
    }

    Ok(())
}

fn db_path_from_args() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: cargo run --example lock_contention -- <db-path>")?;
    Ok(PathBuf::from(path))
}
