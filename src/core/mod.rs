// Tracciabilità modulo core:
// - engine: contratto pubblico e orchestrazione operazioni.
// - persistence: protocollo WAL/lock/recovery della prima implementazione V0.2.
mod engine;
mod persistence;

pub use engine::Qynvex;
