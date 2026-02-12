use cache_lru::ShardedCache;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::sync::Arc;
use std::thread;

fn bench_sharded_put(c: &mut Criterion) {
    let cache = Arc::new(ShardedCache::new(10000, 16));

    c.bench_function("sharded_put_contended", |b| {
        b.iter(|| {
            let mut handles = vec![];
            for t in 0..4 {
                let cache = Arc::clone(&cache);
                handles.push(thread::spawn(move || {
                    for i in 0..100 {
                        cache.put(black_box(format!("{}-{}", t, i)), i, None);
                    }
                }));
            }
            for h in handles {
                h.join().unwrap();
            }
        })
    });
}

fn bench_single_shard_get(c: &mut Criterion) {
    let cache = ShardedCache::new(1000, 1);
    cache.put("key", 1, None);

    c.bench_function("single_shard_get", |b| {
        b.iter(|| {
            black_box(cache.get(&"key"));
        })
    });
}

criterion_group!(benches, bench_sharded_put, bench_single_shard_get);
criterion_main!(benches);
