//! Storage module - thread-safe concurrent storage with TTL and LRU eviction.

mod eviction;
mod expiry;
mod store;

pub use eviction::LruEvictor;
pub use expiry::ExpiryManager;
pub use store::{Store, Value, ValueType};
