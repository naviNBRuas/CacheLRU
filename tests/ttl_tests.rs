use cache_lru::ShardedCache;
use std::thread;
use std::time::Duration;

#[test]
fn test_ttl_expiration() {
    let cache = ShardedCache::new(100, 1);

    // Insert with 100ms TTL
    cache.put("key1", "value1", Some(Duration::from_millis(100)));

    // Should exist immediately
    assert_eq!(cache.get(&"key1"), Some("value1"));

    // Sleep for 200ms
    thread::sleep(Duration::from_millis(200));

    // Should be expired
    assert_eq!(cache.get(&"key1"), None);
}

#[test]
fn test_no_ttl_persistence() {
    let cache = ShardedCache::new(100, 1);

    // Insert without TTL
    cache.put("key2", "value2", None);

    // Sleep for 100ms
    thread::sleep(Duration::from_millis(100));

    // Should still exist
    assert_eq!(cache.get(&"key2"), Some("value2"));
}
