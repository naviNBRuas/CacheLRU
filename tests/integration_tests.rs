use cache_lru::ShardedCache;
use std::sync::Arc;
use std::thread;

#[test]
fn test_basic_put_get() {
    let cache = ShardedCache::new(10, 2);
    cache.put("a".to_string(), 1, None);
    assert_eq!(cache.get(&"a".to_string()), Some(1));
    assert_eq!(cache.get(&"b".to_string()), None);
}

#[test]
fn test_eviction() {
    // Capacity 2, 1 shard -> strict LRU of size 2
    let cache = ShardedCache::new(2, 1);
    cache.put(1, "one", None);
    cache.put(2, "two", None);
    cache.put(3, "three", None); // Should evict 1

    assert_eq!(cache.get(&1), None);
    assert_eq!(cache.get(&2), Some("two"));
    assert_eq!(cache.get(&3), Some("three"));
}

#[test]
fn test_concurrency_sharded() {
    let cache = Arc::new(ShardedCache::new(1000, 4));
    let mut handles = vec![];

    for i in 0..10 {
        let c = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for j in 0..50 {
                c.put(format!("{}-{}", i, j), j, None);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    // Check we can retrieve some values
    assert!(cache.get(&"0-0".to_string()).is_some());
}

#[test]
fn test_metrics() {
    let cache = ShardedCache::new(10, 1);
    cache.put(1, 100, None);
    let _ = cache.get(&1); // Hit
    let _ = cache.get(&2); // Miss

    let m = cache.metrics();
    assert_eq!(m.hits(), 1);
    assert_eq!(m.misses(), 1);
}
