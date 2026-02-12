use cache_lru::ShardedCache;

#[test]
fn test_weighted_eviction() {
    // Capacity 10 (weight units), 1 shard
    let cache = ShardedCache::builder(10).shards(1).build();

    // Insert item with weight 5
    cache.put_with_weight("heavy_1", "val1", 5, None);
    assert!(cache.get(&"heavy_1").is_some());

    // Insert another weight 5
    cache.put_with_weight("heavy_2", "val2", 5, None);
    assert!(cache.get(&"heavy_1").is_some());
    assert!(cache.get(&"heavy_2").is_some());

    // Total weight is now 10. Inserting anything with weight > 0 should trigger eviction.
    // Insert item with weight 2. This requires 2 units.
    // LRU is heavy_1.
    // heavy_1 (5) + heavy_2 (5) + new (2) = 12 > 10.
    // Evict heavy_1. New total: 5 + 2 = 7.
    cache.put_with_weight("light_3", "val3", 2, None);

    assert!(cache.get(&"heavy_1").is_none(), "heavy_1 should be evicted");
    assert!(cache.get(&"heavy_2").is_some());
    assert!(cache.get(&"light_3").is_some());
}

#[test]
fn test_builder_api() {
    let cache = ShardedCache::builder(100)
        .shards(4)
        .default_ttl(std::time::Duration::from_secs(60))
        .build();

    cache.put("key", "val", None);
    assert!(cache.get(&"key").is_some());
}
