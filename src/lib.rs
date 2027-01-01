//! Libreria embedded Key-Value con modalità volatile e persistenza su filesystem.
//!
//! Tracciabilità:
//! - docs/releases/v0.2/design.md: esposizione API pubblica Core (Qynvex + QynvexError).
//! - docs/releases/v0.2/piano-implementazione.md: convivenza modalità volatile e persistente.
//!
//! ```
//! use qynvex::Qynvex;
//!
//! let mut db = Qynvex::new();
//! db.insert("chiave", b"valore")?;
//! assert_eq!(db.get("chiave")?, Some(b"valore".to_vec()));
//! db.update("chiave", b"nuovo")?;
//! assert!(db.delete("chiave")?);
//! # Ok::<(), qynvex::QynvexError>(())
//! ```

mod core;
mod error;
mod storage;

pub use core::Qynvex;
pub use error::QynvexError;
