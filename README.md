# RustCache

A high-performance, Redis-compatible in-memory cache server written in Rust.

[![CI](https://github.com/yourusername/rustcache/actions/workflows/ci.yml/badge.svg)](https://github.com/yourusername/rustcache/actions/workflows/ci.yml)
[![Crates.io](https://img.shields.io/crates/v/rustcache.svg)](https://crates.io/crates/rustcache)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Features

- **High Performance**: Built with Tokio async runtime and DashMap for lock-free concurrent access
- **Redis Compatible**: Implements RESP protocol - works with existing Redis clients
- **Thread-Safe**: Sharded concurrent storage with 64 shards by default
- **TTL Support**: Lazy + active expiration for time-to-live keys
- **LRU Eviction**: Approximated LRU eviction when memory limit is reached
- **Data Structures**: Strings, Lists, Sets, and Hashes
- **Prometheus Metrics**: Built-in metrics endpoint for monitoring
- **Graceful Shutdown**: Clean shutdown with signal handling

## Architecture

```
+-------------------------------------------------------------+
|                    TCP Listener (tokio)                      |
+-------------------------------------------------------------+
|                    RESP Protocol Parser                      |
+-------------------------------------------------------------+
|                    Command Router                            |
+---------------+---------------+---------------+--------------+
|   String Ops  |   List Ops    |   Set Ops     |  Hash Ops    |
+---------------+---------------+---------------+--------------+
|              Sharded Concurrent Storage (DashMap)            |
+-------------------------------------------------------------+
|    TTL Manager    |    LRU Evictor    |    Persistence*      |
+-------------------------------------------------------------+
* Persistence is planned for future releases
```

## Quick Start

### Using Cargo

```bash
# Install from crates.io
cargo install rustcache

# Or build from source
git clone https://github.com/yourusername/rustcache.git
cd rustcache
cargo build --release
./target/release/rustcache
```

### Using Docker

```bash
# Build and run
docker build -t rustcache .
docker run -p 6379:6379 -p 9090:9090 rustcache

# Or use docker-compose
docker-compose up -d
```

### Connect with redis-cli

```bash
$ redis-cli -p 6379
127.0.0.1:6379> PING
PONG
127.0.0.1:6379> SET hello world
OK
127.0.0.1:6379> GET hello
"world"
```

## Configuration

```bash
rustcache --help

Usage: rustcache [OPTIONS]

Options:
  -p, --port <PORT>            Port to listen on [default: 6379]
      --host <HOST>            Host to bind to [default: 127.0.0.1]
      --maxmemory <MAXMEMORY>  Maximum memory in bytes (0 = unlimited) [default: 0]
      --shards <SHARDS>        Number of shards for concurrent access [default: 64]
      --metrics-port <PORT>    Metrics port for Prometheus endpoint [default: 9090]
      --log-level <LEVEL>      Log level (trace, debug, info, warn, error) [default: info]
  -h, --help                   Print help
  -V, --version                Print version
```

## Supported Commands

### String Commands
| Command | Description |
|---------|-------------|
| `GET key` | Get the value of a key |
| `SET key value [EX seconds] [PX milliseconds] [NX\|XX]` | Set a key to a value |
| `DEL key [key ...]` | Delete one or more keys |
| `EXISTS key [key ...]` | Check if keys exist |
| `INCR key` | Increment the integer value by one |
| `DECR key` | Decrement the integer value by one |
| `INCRBY key increment` | Increment the integer value by the given amount |
| `DECRBY key decrement` | Decrement the integer value by the given amount |
| `APPEND key value` | Append a value to a key |
| `STRLEN key` | Get the length of the value |
| `MGET key [key ...]` | Get values of multiple keys |
| `MSET key value [key value ...]` | Set multiple keys to values |
| `SETNX key value` | Set key only if it does not exist |
| `SETEX key seconds value` | Set key with expiration |
| `GETSET key value` | Set key and return old value |

### Key Commands
| Command | Description |
|---------|-------------|
| `KEYS pattern` | Find all keys matching pattern |
| `TTL key` | Get the time to live for a key |
| `EXPIRE key seconds` | Set a key's expiration |
| `PERSIST key` | Remove the expiration from a key |
| `TYPE key` | Get the type of a key |
| `RENAME oldkey newkey` | Rename a key |
| `DBSIZE` | Return the number of keys |
| `FLUSHDB` | Remove all keys |

### List Commands
| Command | Description |
|---------|-------------|
| `LPUSH key element [element ...]` | Prepend elements to a list |
| `RPUSH key element [element ...]` | Append elements to a list |
| `LPOP key` | Remove and get the first element |
| `RPOP key` | Remove and get the last element |
| `LRANGE key start stop` | Get a range of elements |
| `LLEN key` | Get the length of a list |
| `LINDEX key index` | Get element by index |
| `LSET key index element` | Set element at index |

### Set Commands
| Command | Description |
|---------|-------------|
| `SADD key member [member ...]` | Add members to a set |
| `SREM key member [member ...]` | Remove members from a set |
| `SMEMBERS key` | Get all members in a set |
| `SISMEMBER key member` | Check if member exists |
| `SCARD key` | Get the number of members |
| `SINTER key [key ...]` | Intersect multiple sets |
| `SUNION key [key ...]` | Union multiple sets |
| `SDIFF key [key ...]` | Subtract multiple sets |

### Hash Commands
| Command | Description |
|---------|-------------|
| `HSET key field value [field value ...]` | Set hash fields |
| `HGET key field` | Get a hash field value |
| `HGETALL key` | Get all fields and values |
| `HDEL key field [field ...]` | Delete hash fields |
| `HEXISTS key field` | Check if field exists |
| `HLEN key` | Get number of fields |
| `HKEYS key` | Get all field names |
| `HVALS key` | Get all values |
| `HMSET key field value [field value ...]` | Set multiple fields |
| `HMGET key field [field ...]` | Get multiple field values |
| `HINCRBY key field increment` | Increment a hash field |

### Connection Commands
| Command | Description |
|---------|-------------|
| `PING [message]` | Ping the server |
| `ECHO message` | Echo the message |
| `QUIT` | Close the connection |
| `INFO` | Get server information |

## Performance

RustCache is designed for high performance:

- **Target**: 100k+ ops/second on single core
- **Latency**: Sub-millisecond for basic operations
- **Memory**: Efficient storage with ~10% overhead

Run benchmarks:

```bash
cargo bench
```

### Benchmark Results (Example)

```
GET/single_key          time:   [45.2 ns 45.5 ns 45.9 ns]
SET/single_key          time:   [89.3 ns 90.1 ns 91.0 ns]
INCR/single_counter     time:   [78.4 ns 79.2 ns 80.1 ns]
LPUSH                   time:   [112 ns 114 ns 116 ns]
SADD                    time:   [95.2 ns 96.8 ns 98.5 ns]
HSET                    time:   [105 ns 107 ns 109 ns]
```

## Metrics

RustCache exposes Prometheus metrics at `http://localhost:9090/metrics`:

```
# HELP rustcache_commands_total Total number of commands processed
# TYPE rustcache_commands_total counter
rustcache_commands_total 12345

# HELP rustcache_commands_failed Total number of failed commands
# TYPE rustcache_commands_failed counter
rustcache_commands_failed 0

# HELP rustcache_active_connections Number of active connections
# TYPE rustcache_active_connections gauge
rustcache_active_connections 5

# HELP rustcache_keys_total Total number of keys in cache
# TYPE rustcache_keys_total gauge
rustcache_keys_total 1000

# HELP rustcache_memory_used_bytes Memory used by cache in bytes
# TYPE rustcache_memory_used_bytes gauge
rustcache_memory_used_bytes 1048576

# HELP rustcache_command_duration_seconds Command execution duration
# TYPE rustcache_command_duration_seconds histogram
```

## Development

### Prerequisites

- Rust 1.70+
- Docker (optional)

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Run benchmarks
cargo bench

# Check code style
cargo fmt -- --check
cargo clippy -- -D warnings
```

### Project Structure

```
rustcache/
├── src/
│   ├── main.rs              # Entry point
│   ├── lib.rs               # Library exports
│   ├── server/              # TCP server and connection handling
│   │   ├── mod.rs
│   │   ├── connection.rs
│   │   └── handler.rs
│   ├── protocol/            # RESP protocol parser
│   │   ├── mod.rs
│   │   ├── parser.rs
│   │   └── response.rs
│   ├── storage/             # Data storage
│   │   ├── mod.rs
│   │   ├── store.rs
│   │   ├── expiry.rs
│   │   └── eviction.rs
│   ├── commands/            # Command implementations
│   │   ├── mod.rs
│   │   ├── strings.rs
│   │   ├── lists.rs
│   │   ├── sets.rs
│   │   └── hashes.rs
│   └── persistence/         # Persistence (future)
│       ├── mod.rs
│       ├── rdb.rs
│       └── aof.rs
├── benches/
│   └── throughput.rs
├── tests/
│   └── integration_test.rs
├── .github/workflows/
│   ├── ci.yml
│   └── release.yml
├── Dockerfile
├── docker-compose.yml
└── README.md
```

## Roadmap

### Phase 1: Foundation (Complete)
- [x] TCP server with async runtime
- [x] RESP protocol parser
- [x] Basic commands: GET, SET, DEL, EXISTS, PING
- [x] Thread-safe concurrent HashMap with sharding
- [x] Connection handling

### Phase 2: Advanced Features (Complete)
- [x] TTL with lazy + active expiration
- [x] LRU eviction when memory limit reached
- [x] INCR, DECR, APPEND atomic operations
- [x] MGET, MSET batch operations
- [x] KEYS pattern matching with glob support

### Phase 3: Data Structures (Complete)
- [x] Lists: LPUSH, RPUSH, LPOP, RPOP, LRANGE
- [x] Sets: SADD, SREM, SMEMBERS, SINTER, SUNION
- [x] Hashes: HSET, HGET, HGETALL

### Phase 4: Production Features (Planned)
- [ ] Pub/Sub messaging
- [ ] RDB snapshots
- [ ] AOF logging
- [ ] Cluster mode
- [ ] TLS support

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the repository
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Acknowledgments

- Inspired by [Redis](https://redis.io/)
- Built with [Tokio](https://tokio.rs/) and [DashMap](https://github.com/xacrimon/dashmap)
