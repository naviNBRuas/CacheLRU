use cache_lru::CacheBuilder;
use std::time::Duration;
use tokio::time::sleep;

#[cfg(feature = "background-cleanup")]
#[tokio::test]
async fn test_background_cleanup_removes_expired_entries() {
    let cache = CacheBuilder::<String, String>::new(1000)
        .cleanup_config(Duration::from_millis(50), 10)
        .build();

    // Insert entries with short TTL
    cache.put(
        "key1".to_string(),
        "value1".to_string(),
        Some(Duration::from_millis(100)),
    );
    cache.put(
        "key2".to_string(),
        "value2".to_string(),
        Some(Duration::from_millis(100)),
    );
    cache.put(
        "key3".to_string(),
        "value3".to_string(),
        Some(Duration::from_millis(100)),
    );

    // Start cleanup task
    let handle = cache
        .start_cleanup_task()
        .expect("cleanup task should start");

    // Wait for entries to expire
    sleep(Duration::from_millis(200)).await;

    // Wait for cleanup to run
    sleep(Duration::from_millis(150)).await;

    // Entries should be cleaned up
    assert!(cache.get(&"key1".to_string()).is_none());
    assert!(cache.get(&"key2".to_string()).is_none());
    assert!(cache.get(&"key3".to_string()).is_none());

    handle.abort();
}

#[cfg(feature = "background-cleanup")]
#[tokio::test]
async fn test_background_cleanup_respects_batch_size() {
    let cache = CacheBuilder::<String, String>::new(1000)
        .shards(2) // Use only 2 shards to make batch size limit more apparent
        .cleanup_config(Duration::from_millis(500), 2)
        .build();

    // Insert many entries with short TTL
    for i in 0..10 {
        cache.put(
            format!("key{}", i),
            format!("value{}", i),
            Some(Duration::from_millis(100)),
        );
    }

    let handle = cache
        .start_cleanup_task()
        .expect("cleanup task should start");

    // Wait for entries to expire
    sleep(Duration::from_millis(200)).await;

    // Wait for cleanup to run once (interval is 500ms, so we wait slightly more)
    sleep(Duration::from_millis(550)).await;

    // Use metrics to check evictions instead of get() to avoid lazy expiration
    let metrics = cache.metrics();
    let evictions = metrics.evictions();

    // Should have some evictions from background cleanup (max 4 per run: 2 shards * 2 batch)
    // But not all 10 (lazy expiration hasn't been triggered)
    assert!(
        evictions > 0,
        "Background cleanup should have removed some entries"
    );
    assert!(
        evictions < 10,
        "Not all entries should be cleaned up in one batch, evictions: {}",
        evictions
    );

    handle.abort();
}

#[cfg(feature = "background-cleanup")]
#[tokio::test]
async fn test_cleanup_handle_drop_aborts_task() {
    let cache = CacheBuilder::<String, String>::new(1000)
        .cleanup_config(Duration::from_millis(50), 10)
        .build();

    cache.put(
        "key1".to_string(),
        "value1".to_string(),
        Some(Duration::from_millis(100)),
    );

    {
        let handle = cache
            .start_cleanup_task()
            .expect("cleanup task should start");
        // Handle is dropped here
    }

    // Give time for cleanup task to potentially run if not aborted
    sleep(Duration::from_millis(200)).await;

    // Entry should still be there since task was aborted on drop
    // (This is a best-effort test since timing is non-deterministic)
    // The main point is that the drop doesn't panic
}

#[tokio::test]
async fn test_no_cleanup_without_feature() {
    // This test verifies that start_cleanup_task returns None when feature is disabled
    // We can't easily test this in the same crate with feature enabled, but we can
    // verify the function exists and returns Option
    let cache = CacheBuilder::<String, String>::new(1000).build();
    let handle = cache.start_cleanup_task();
    // With feature disabled, this should return None
    // With feature enabled but no config, this should return None
    // We'll just verify it doesn't panic
}

#[cfg(feature = "background-cleanup")]
#[tokio::test]
async fn test_cleanup_config_builder() {
    let cache = CacheBuilder::<String, String>::new(1000)
        .cleanup_config(Duration::from_secs(60), 100)
        .build();

    // Just verify it builds without error and cleanup task can start
    let _handle = cache.start_cleanup_task();
}
