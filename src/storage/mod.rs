//! Storage module - thread-safe concurrent storage with TTL and LRU eviction.

mod store;
mod expiry;
mod eviction;

pub use store::{Store, Value, ValueType};
pub use expiry::ExpiryManager;
pub use eviction::LruEvictor;
