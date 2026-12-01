//! Persistence module - RDB snapshots and AOF logging (future implementation).
//!
//! This module provides persistence capabilities for the cache:
//! - RDB: Point-in-time snapshots
//! - AOF: Append-only file logging
//!
//! Currently a placeholder for Phase 4 implementation.

mod aof;
mod rdb;

pub use aof::AofPersistence;
pub use rdb::RdbPersistence;
