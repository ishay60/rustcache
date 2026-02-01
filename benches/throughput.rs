//! Benchmark tests for RustCache
//!
//! Run with: cargo bench

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use rustcache::storage::Store;
use std::sync::Arc;

/// Benchmark GET operations
fn bench_get(c: &mut Criterion) {
    let store = Arc::new(Store::new(0, 64));

    // Pre-populate with keys
    for i in 0..10000 {
        store.set(format!("key:{}", i), format!("value:{}", i));
    }

    let mut group = c.benchmark_group("GET");
    group.throughput(Throughput::Elements(1));

    group.bench_function("single_key", |b| {
        b.iter(|| {
            black_box(store.get("key:5000"))
        })
    });

    group.bench_function("random_keys", |b| {
        let mut i = 0u64;
        b.iter(|| {
            i = i.wrapping_add(7919); // Prime number for distribution
            black_box(store.get(&format!("key:{}", i % 10000)))
        })
    });

    group.finish();
}

/// Benchmark SET operations
fn bench_set(c: &mut Criterion) {
    let mut group = c.benchmark_group("SET");
    group.throughput(Throughput::Elements(1));

    group.bench_function("single_key", |b| {
        let store = Arc::new(Store::new(0, 64));
        b.iter(|| {
            store.set(black_box("key".to_string()), black_box("value".to_string()))
        })
    });

    group.bench_function("unique_keys", |b| {
        let store = Arc::new(Store::new(0, 64));
        let mut i = 0u64;
        b.iter(|| {
            i = i.wrapping_add(1);
            store.set(format!("key:{}", i), format!("value:{}", i))
        })
    });

    group.finish();
}

/// Benchmark DELETE operations
fn bench_delete(c: &mut Criterion) {
    let mut group = c.benchmark_group("DEL");
    group.throughput(Throughput::Elements(1));

    group.bench_function("existing_key", |b| {
        let store = Arc::new(Store::new(0, 64));
        let mut i = 0u64;
        b.iter_batched(
            || {
                i = i.wrapping_add(1);
                let key = format!("key:{}", i);
                store.set(key.clone(), "value".to_string());
                key
            },
            |key| black_box(store.delete(&key)),
            criterion::BatchSize::SmallInput,
        )
    });

    group.finish();
}

/// Benchmark INCR operations
fn bench_incr(c: &mut Criterion) {
    let mut group = c.benchmark_group("INCR");
    group.throughput(Throughput::Elements(1));

    group.bench_function("single_counter", |b| {
        let store = Arc::new(Store::new(0, 64));
        store.set("counter".to_string(), "0".to_string());
        b.iter(|| {
            black_box(store.incr("counter", 1))
        })
    });

    group.finish();
}

/// Benchmark list operations
fn bench_list(c: &mut Criterion) {
    let mut group = c.benchmark_group("LIST");
    group.throughput(Throughput::Elements(1));

    group.bench_function("lpush", |b| {
        let store = Arc::new(Store::new(0, 64));
        b.iter(|| {
            black_box(store.lpush("list", vec!["value".to_string()]))
        })
    });

    group.bench_function("rpush", |b| {
        let store = Arc::new(Store::new(0, 64));
        b.iter(|| {
            black_box(store.rpush("list", vec!["value".to_string()]))
        })
    });

    group.bench_function("lrange_small", |b| {
        let store = Arc::new(Store::new(0, 64));
        for _ in 0..100 {
            store.rpush("list", vec!["value".to_string()]);
        }
        b.iter(|| {
            black_box(store.lrange("list", 0, 9))
        })
    });

    group.bench_function("lrange_full", |b| {
        let store = Arc::new(Store::new(0, 64));
        for _ in 0..100 {
            store.rpush("lrange_list", vec!["value".to_string()]);
        }
        b.iter(|| {
            black_box(store.lrange("lrange_list", 0, -1))
        })
    });

    group.finish();
}

/// Benchmark set operations
fn bench_set_ops(c: &mut Criterion) {
    let mut group = c.benchmark_group("SET_OPS");
    group.throughput(Throughput::Elements(1));

    group.bench_function("sadd", |b| {
        let store = Arc::new(Store::new(0, 64));
        let mut i = 0u64;
        b.iter(|| {
            i = i.wrapping_add(1);
            black_box(store.sadd("set", vec![format!("member:{}", i)]))
        })
    });

    group.bench_function("sismember", |b| {
        let store = Arc::new(Store::new(0, 64));
        for i in 0..1000 {
            store.sadd("set", vec![format!("member:{}", i)]);
        }
        b.iter(|| {
            black_box(store.sismember("set", "member:500"))
        })
    });

    group.bench_function("smembers", |b| {
        let store = Arc::new(Store::new(0, 64));
        for i in 0..100 {
            store.sadd("set_members", vec![format!("member:{}", i)]);
        }
        b.iter(|| {
            black_box(store.smembers("set_members"))
        })
    });

    group.finish();
}

/// Benchmark hash operations
fn bench_hash(c: &mut Criterion) {
    let mut group = c.benchmark_group("HASH");
    group.throughput(Throughput::Elements(1));

    group.bench_function("hset", |b| {
        let store = Arc::new(Store::new(0, 64));
        let mut i = 0u64;
        b.iter(|| {
            i = i.wrapping_add(1);
            black_box(store.hset("hash", format!("field:{}", i), format!("value:{}", i)))
        })
    });

    group.bench_function("hget", |b| {
        let store = Arc::new(Store::new(0, 64));
        for i in 0..1000 {
            store.hset("hash", format!("field:{}", i), format!("value:{}", i));
        }
        b.iter(|| {
            black_box(store.hget("hash", "field:500"))
        })
    });

    group.bench_function("hgetall", |b| {
        let store = Arc::new(Store::new(0, 64));
        for i in 0..100 {
            store.hset("hash_all", format!("field:{}", i), format!("value:{}", i));
        }
        b.iter(|| {
            black_box(store.hgetall("hash_all"))
        })
    });

    group.finish();
}

/// Benchmark concurrent access
fn bench_concurrent(c: &mut Criterion) {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    let mut group = c.benchmark_group("CONCURRENT");

    group.bench_function("parallel_set_4_threads", |b| {
        let store = Arc::new(Store::new(0, 64));
        let counter = Arc::new(AtomicU64::new(0));

        b.iter(|| {
            let handles: Vec<_> = (0..4)
                .map(|_| {
                    let store = Arc::clone(&store);
                    let counter = Arc::clone(&counter);
                    thread::spawn(move || {
                        for _ in 0..100 {
                            let i = counter.fetch_add(1, Ordering::Relaxed);
                            store.set(format!("key:{}", i), format!("value:{}", i));
                        }
                    })
                })
                .collect();

            for h in handles {
                h.join().unwrap();
            }
        })
    });

    group.bench_function("parallel_get_4_threads", |b| {
        let store = Arc::new(Store::new(0, 64));

        // Pre-populate
        for i in 0..10000 {
            store.set(format!("key:{}", i), format!("value:{}", i));
        }

        b.iter(|| {
            let handles: Vec<_> = (0..4)
                .map(|t| {
                    let store = Arc::clone(&store);
                    thread::spawn(move || {
                        for i in 0..100 {
                            let key = format!("key:{}", (t * 100 + i) % 10000);
                            black_box(store.get(&key));
                        }
                    })
                })
                .collect();

            for h in handles {
                h.join().unwrap();
            }
        })
    });

    group.bench_function("mixed_read_write_4_threads", |b| {
        let store = Arc::new(Store::new(0, 64));

        // Pre-populate
        for i in 0..10000 {
            store.set(format!("key:{}", i), format!("value:{}", i));
        }

        let counter = Arc::new(AtomicU64::new(10000));

        b.iter(|| {
            let handles: Vec<_> = (0..4)
                .map(|t| {
                    let store = Arc::clone(&store);
                    let counter = Arc::clone(&counter);
                    thread::spawn(move || {
                        for i in 0..100 {
                            if i % 4 == 0 {
                                // 25% writes
                                let key_num = counter.fetch_add(1, Ordering::Relaxed);
                                store.set(format!("key:{}", key_num), "value".to_string());
                            } else {
                                // 75% reads
                                let key = format!("key:{}", (t * 100 + i) % 10000);
                                black_box(store.get(&key));
                            }
                        }
                    })
                })
                .collect();

            for h in handles {
                h.join().unwrap();
            }
        })
    });

    group.finish();
}

/// Benchmark MGET/MSET batch operations
fn bench_batch(c: &mut Criterion) {
    let mut group = c.benchmark_group("BATCH");

    for batch_size in [10, 50, 100].iter() {
        let store = Arc::new(Store::new(0, 64));

        // Pre-populate
        for i in 0..1000 {
            store.set(format!("key:{}", i), format!("value:{}", i));
        }

        group.throughput(Throughput::Elements(*batch_size as u64));

        group.bench_with_input(
            BenchmarkId::new("mget", batch_size),
            batch_size,
            |b, &size| {
                let keys: Vec<&str> = (0..size)
                    .map(|i| {
                        // Leak strings for the benchmark (they're small and it's a benchmark)
                        let s: &'static str = Box::leak(format!("key:{}", i).into_boxed_str());
                        s
                    })
                    .collect();
                b.iter(|| {
                    black_box(store.mget(&keys))
                })
            },
        );
    }

    group.finish();
}

/// Benchmark KEYS pattern matching
fn bench_keys_pattern(c: &mut Criterion) {
    let mut group = c.benchmark_group("KEYS");

    let store = Arc::new(Store::new(0, 64));

    // Pre-populate with different key patterns
    for i in 0..1000 {
        store.set(format!("user:{}", i), "value".to_string());
        store.set(format!("session:{}", i), "value".to_string());
        store.set(format!("cache:{}", i), "value".to_string());
    }

    group.bench_function("all_keys", |b| {
        b.iter(|| {
            black_box(store.keys("*"))
        })
    });

    group.bench_function("prefix_pattern", |b| {
        b.iter(|| {
            black_box(store.keys("user:*"))
        })
    });

    group.finish();
}

criterion_group!(
    benches,
    bench_get,
    bench_set,
    bench_delete,
    bench_incr,
    bench_list,
    bench_set_ops,
    bench_hash,
    bench_concurrent,
    bench_batch,
    bench_keys_pattern,
);

criterion_main!(benches);
