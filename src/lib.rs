//! Libreria embedded Key-Value in memoria.
//!
//! I dati sono mantenuti solo per la durata dell'istanza.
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
