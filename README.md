# RustCache

A high-performance, Redis-compatible in-memory cache server written in Rust.

[![CI](https://github.com/ishay60/rustcache/actions/workflows/ci.yml/badge.svg)](https://github.com/ishay60/rustcache/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Features

- **High Performance**: Built with the Tokio async runtime and DashMap for sharded concurrent access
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
# Install straight from GitHub (not published on crates.io)
cargo install --git https://github.com/ishay60/rustcache

# Or build from source
git clone https://github.com/ishay60/rustcache.git
cd rustcache
cargo build --release
./target/release/rustcache
```

### Prebuilt binaries

Download a binary for Linux, macOS or Windows from the [latest release](https://github.com/ishay60/rustcache/releases/latest).

### Using Docker

```bash
# Run the published image (linux/amd64 and linux/arm64)
docker run -p 6379:6379 -p 9090:9090 ghcr.io/ishay60/rustcache:latest

# Or build and run locally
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

### Network throughput vs Redis

`scripts/bench_vs_redis.py` starts a throwaway `redis-server` and `rustcache` on spare ports and runs the same `redis-benchmark` load against both (50 clients, 100k requests, x16 when pipelined, median of 3 runs):

```bash
scripts/bench_vs_redis.py                          # builds target/release/rustcache
RUSTCACHE_BIN=./rustcache scripts/bench_vs_redis.py  # or use a downloaded binary
```

Measured on an Apple M2 laptop (8 cores, macOS) against Redis 8.2.1, both over loopback, in one session. Each cell is rustcache's throughput divided by Redis's (1.00x = parity); runs vary by about ±10%.

| Command | Unpipelined | Pipeline 16, v0.1.0 | Pipeline 16, current |
|---|---:|---:|---:|
| PING | 0.99x | 0.56x | 0.92x |
| SET | 0.97x | 0.52x | 0.91x |
| GET | 1.00x | 0.59x | 0.80x |
| INCR | 0.91x | 0.53x | 0.68x |
| LPUSH | 0.97x | 0.68x | 0.85x |
| RPUSH | 1.02x | 0.61x | 0.83x |
| LPOP | 0.99x | 0.75x | 1.13x |
| RPOP | 0.95x | 0.75x | 1.03x |
| SADD | 0.98x | 0.59x | 0.78x |
| HSET | 0.96x | 0.60x | 0.94x |
| MSET (10 keys) | 0.88x | 0.67x | 0.83x |

Without pipelining, both servers are bound by the round trip and are at parity (about 120k req/s each). Pipelining exposes server overhead: v0.1.0 flushed the socket after every reply, so 16 pipelined commands cost 16 writes. The current code flushes once per batch, which raised rustcache's pipelined throughput 19-52% per command (SET: 792k to 1.20M req/s).

### In-process storage engine

The benchmarks in `benches/throughput.rs` call the storage engine directly, in process. They do not go through TCP or the RESP parser, so they measure the store, not end-to-end server throughput.

```bash
cargo bench
```

Criterion, release build, Rust 1.97, Linux x86_64 on a shared 2-vCPU cloud VM (Intel Xeon 2.3 GHz). Median of each run; expect different numbers on your hardware.

| Benchmark | Time per op |
|---|---|
| `GET/single_key` | 94 ns |
| `GET/random_keys` | 159 ns |
| `SET/single_key` | 107 ns |
| `SET/unique_keys` | 292 ns |
| `DEL/existing_key` | 121 ns |
| `INCR/single_counter` | 162 ns |
| `LIST/lpush` | 85 ns |
| `LIST/rpush` | 85 ns |
| `SET_OPS/sadd` | 194 ns |
| `SET_OPS/sismember` | 39 ns |
| `HASH/hset` | 216 ns |
| `HASH/hget` | 45 ns |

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

- Rust 1.87+ (built and tested with 1.97)
- Docker (optional)

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run unit tests
cargo test

# Run the integration tests (they need a server on 127.0.0.1:6379)
cargo run --release &
cargo test --test integration_test -- --ignored

# Run benchmarks
cargo bench

# Check code style
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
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
├── Cargo.lock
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
