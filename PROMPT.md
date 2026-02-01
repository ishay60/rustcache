# 🦀 rustcache - High-Performance In-Memory Cache

## Project Goal
Build a production-grade, Redis-inspired in-memory cache server in Rust that demonstrates systems programming expertise, memory management, and concurrent programming skills.

## Why This Project?
- Showcases Rust proficiency (memory safety, ownership, lifetimes)
- Demonstrates systems-level thinking (performance, concurrency)
- Practical utility - can actually be used in production
- Shows understanding of data structures and algorithms

---

## Core Features to Implement

### Phase 1: Foundation
- [ ] TCP server accepting connections (tokio async runtime)
- [ ] RESP protocol parser (Redis serialization protocol)
- [ ] Basic commands: `GET`, `SET`, `DEL`, `EXISTS`, `PING`
- [ ] Thread-safe concurrent HashMap with sharding
- [ ] Connection pooling

### Phase 2: Advanced Features
- [ ] TTL (Time-To-Live) with lazy + active expiration
- [ ] LRU eviction when memory limit reached
- [ ] `INCR`, `DECR`, `APPEND` atomic operations
- [ ] `MGET`, `MSET` batch operations
- [ ] `KEYS` pattern matching with glob support

### Phase 3: Data Structures
- [ ] Lists: `LPUSH`, `RPUSH`, `LPOP`, `RPOP`, `LRANGE`
- [ ] Sets: `SADD`, `SREM`, `SMEMBERS`, `SINTER`, `SUNION`
- [ ] Sorted Sets: `ZADD`, `ZRANGE`, `ZRANK`
- [ ] Hashes: `HSET`, `HGET`, `HGETALL`

### Phase 4: Production Features
- [ ] Pub/Sub messaging (`SUBSCRIBE`, `PUBLISH`)
- [ ] Persistence: RDB snapshots and AOF logging
- [ ] Cluster mode with consistent hashing
- [ ] Prometheus metrics endpoint
- [ ] Graceful shutdown

---

## Technical Requirements

### Architecture
```
┌─────────────────────────────────────────────────────────┐
│                    TCP Listener (tokio)                  │
├─────────────────────────────────────────────────────────┤
│                    RESP Protocol Parser                  │
├─────────────────────────────────────────────────────────┤
│                    Command Router                        │
├──────────────┬──────────────┬──────────────┬────────────┤
│   String Ops │   List Ops   │   Set Ops    │  Hash Ops  │
├──────────────┴──────────────┴──────────────┴────────────┤
│              Sharded Concurrent Storage                  │
│         (DashMap or custom sharded RwLock)              │
├─────────────────────────────────────────────────────────┤
│    TTL Manager    │    LRU Evictor    │    Persistence  │
└─────────────────────────────────────────────────────────┘
```

### Dependencies (Cargo.toml)
```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
bytes = "1"
dashmap = "5"
parking_lot = "0.12"
tracing = "0.1"
tracing-subscriber = "0.3"
thiserror = "1"
clap = { version = "4", features = ["derive"] }
serde = { version = "1", features = ["derive"] }
prometheus = "0.13"

[dev-dependencies]
criterion = "0.5"
redis = "0.23"  # For compatibility testing
tokio-test = "0.4"
```

### Performance Targets
- 100k+ ops/second on single core
- Sub-millisecond latency for basic operations
- Memory efficiency within 10% of stored data size
- Zero-copy parsing where possible

---

## Code Quality Standards

### Must Have
- [ ] Comprehensive error handling (no unwrap in production code)
- [ ] Unit tests for all commands (>80% coverage)
- [ ] Integration tests with actual TCP connections
- [ ] Benchmarks using Criterion
- [ ] Documentation with examples
- [ ] GitHub Actions CI/CD
- [ ] Pre-commit hooks (rustfmt, clippy)

### README Should Include
- Architecture diagram
- Performance benchmarks vs Redis
- Quick start guide
- API documentation
- Contributing guidelines

---

## File Structure
```
rustcache/
├── Cargo.toml
├── README.md
├── LICENSE
├── .github/
│   └── workflows/
│       ├── ci.yml
│       └── release.yml
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── server/
│   │   ├── mod.rs
│   │   ├── connection.rs
│   │   └── handler.rs
│   ├── protocol/
│   │   ├── mod.rs
│   │   ├── parser.rs
│   │   └── response.rs
│   ├── storage/
│   │   ├── mod.rs
│   │   ├── store.rs
│   │   ├── expiry.rs
│   │   └── eviction.rs
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── strings.rs
│   │   ├── lists.rs
│   │   ├── sets.rs
│   │   └── hashes.rs
│   └── persistence/
│       ├── mod.rs
│       ├── rdb.rs
│       └── aof.rs
├── benches/
│   └── throughput.rs
└── tests/
    ├── integration_test.rs
    └── compatibility_test.rs
```

---

## Implementation Notes

### Concurrency Strategy
Use sharded storage with 16-256 shards based on key hash. Each shard has its own RwLock. This allows concurrent reads and minimizes write contention.

### TTL Implementation
- **Lazy expiration**: Check TTL on access, delete if expired
- **Active expiration**: Background task samples random keys periodically
- Use a min-heap or timing wheel for efficient expiry tracking

### LRU Eviction
Implement approximated LRU (like Redis) using sampling:
1. When memory limit reached, sample N random keys
2. Evict the least recently used among samples
3. More efficient than true LRU with similar results

### RESP Protocol
```
Simple Strings: +OK\r\n
Errors: -ERR message\r\n
Integers: :1000\r\n
Bulk Strings: $5\r\nhello\r\n
Arrays: *2\r\n$3\r\nfoo\r\n$3\r\nbar\r\n
```

---

## Stretch Goals
- [ ] Lua scripting support
- [ ] Transactions (MULTI/EXEC)
- [ ] Streams data type
- [ ] TLS support
- [ ] Web UI dashboard

---

## Commands for Development

```bash
# Run in development
cargo run -- --port 6380

# Run tests
cargo test

# Run benchmarks
cargo bench

# Check with clippy
cargo clippy -- -D warnings

# Format code
cargo fmt

# Build release
cargo build --release
```

---

## Success Criteria
This project is complete when:
1. All Phase 1-3 features are implemented
2. Benchmark shows >100k ops/sec
3. Can be used as a drop-in Redis replacement for basic operations
4. Has comprehensive documentation and tests
5. Published to crates.io
