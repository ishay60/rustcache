//! # RustCache
//!
//! A high-performance, Redis-compatible in-memory cache server written in Rust.
//!
//! ## Features
//!
//! - **High Performance**: Built with Tokio async runtime and DashMap for concurrent access
//! - **Redis Compatible**: Implements RESP protocol for drop-in Redis replacement
//! - **Thread-Safe**: Sharded concurrent storage with lock-free reads
//! - **TTL Support**: Lazy + active expiration for time-to-live keys
//! - **LRU Eviction**: Approximated LRU eviction when memory limit reached
//! - **Data Structures**: Strings, Lists, Sets, and Hashes
//!
//! ## Quick Start
//!
//! ```no_run
//! use rustcache::server::{Server, ServerConfig};
//!
//! #[tokio::main]
//! async fn main() {
//!     let config = ServerConfig::default();
//!     let server = Server::new(config);
//!     server.run().await.unwrap();
//! }
//! ```
//!
//! ## Supported Commands
//!
//! ### String Commands
//! - `GET`, `SET`, `DEL`, `EXISTS`
//! - `INCR`, `DECR`, `INCRBY`, `DECRBY`
//! - `APPEND`, `STRLEN`
//! - `MGET`, `MSET`, `SETNX`, `SETEX`, `GETSET`
//!
//! ### Key Commands
//! - `KEYS`, `TTL`, `EXPIRE`, `PERSIST`, `TYPE`, `RENAME`
//! - `DBSIZE`, `FLUSHDB`, `FLUSHALL`
//!
//! ### List Commands
//! - `LPUSH`, `RPUSH`, `LPOP`, `RPOP`
//! - `LRANGE`, `LLEN`, `LINDEX`, `LSET`
//!
//! ### Set Commands
//! - `SADD`, `SREM`, `SMEMBERS`, `SISMEMBER`, `SCARD`
//! - `SINTER`, `SUNION`, `SDIFF`
//!
//! ### Hash Commands
//! - `HSET`, `HGET`, `HGETALL`, `HDEL`, `HEXISTS`, `HLEN`
//! - `HKEYS`, `HVALS`, `HMSET`, `HMGET`, `HINCRBY`
//!
//! ### Connection Commands
//! - `PING`, `ECHO`, `QUIT`, `INFO`

pub mod commands;
pub mod persistence;
pub mod protocol;
pub mod server;
pub mod storage;

// Re-export commonly used types
pub use protocol::RespValue;
pub use server::{Server, ServerConfig};
pub use storage::Store;
