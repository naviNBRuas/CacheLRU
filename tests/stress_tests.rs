use cache_lru::ShardedCache;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

#[test]
fn stress_test_concurrent_writes_and_evictions() {
    let capacity = 1000;
    let shards = 16;
    let cache = Arc::new(ShardedCache::builder(capacity).shards(shards).build());

    let mut handles = vec![];

    // Spawn 10 threads doing heavy writes to force evictions
    for t in 0..10 {
        let c = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for i in 0..2000 {
                let key = format!("thread-{}-key-{}", t, i);
                c.put(key, i, Some(Duration::from_millis(100)));
            }
        }));
    }

    // Spawn 10 threads doing reads
    for t in 0..10 {
        let c = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for i in 0..2000 {
                let key = format!("thread-{}-key-{}", t, i);
                let _ = c.get(&key);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    let metrics = cache.metrics();
    println!(
        "Stress Test Results: Puts={}, Hits={}, Misses={}, Evictions={}",
        metrics.puts(),
        metrics.hits(),
        metrics.misses(),
        metrics.evictions()
    );

    assert!(metrics.puts() > 0);
}

#[test]
fn test_complex_weight_scenarios() {
    let cache = ShardedCache::builder(50).shards(1).build();

    // Fill with weight 10 each: 10, 20, 30, 40, 50.
    for i in 0..5 {
        cache.put_with_weight(i, i, 10, None);
    }

    // Add one item that is 25 weight.
    // Current 50 + 25 = 75.
    // To get under 50, we must remove 25 weight.
    // Removing one item (10) -> 65.
    // Removing second item (10) -> 55.
    // Removing third item (10) -> 45. (Matches capacity)
    cache.put_with_weight(99, 99, 25, None);

    let m = cache.metrics();
    assert_eq!(m.evictions(), 3);
}
