use crate::builder::CacheBuilder;
use crate::metrics::CacheMetrics;
use crate::policy::lru::LruPolicy;
use crate::policy::EvictionPolicy;
use parking_lot::Mutex;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[cfg(feature = "background-cleanup")]
use tokio;

/// Represents a single unit of data storage within the cache.
///
/// Encapsulates the value, its metadata (expiration time), and its weight (cost).
#[derive(Clone, Debug)]
struct CacheEntry<V> {
    /// The actual value stored.
    value: V,
    /// The absolute timestamp after which this entry is considered invalid.
    expires_at: Option<Instant>,
    /// The weight (cost) of this entry.
    weight: usize,
}

/// A single partition (shard) of the distributed cache.
///
/// Each shard operates independently with its own lock, storage, and eviction policy.
pub struct Shard<K, V> {
    /// The primary storage mechanism.
    data: HashMap<K, CacheEntry<V>>,
    /// The eviction strategy utilized by this shard.
    policy: Box<dyn EvictionPolicy<K> + Send>,
    /// The maximum total weight allowed in this shard.
    capacity: usize,
    /// The current total weight of all entries in this shard.
    ///
    /// This field is used to track the total weight of entries in the shard for eviction purposes.
    current_weight: usize,
    /// The interval at which the shard performs cleanup of expired entries.
    #[allow(dead_code)]
    cleanup_interval: Option<Duration>,
    /// The maximum number of expired entries to clean up in a single batch.
    #[allow(dead_code)]
    cleanup_batch_size: usize,
}

/// The main entry point for the Sharded Cache system.
///
/// This structure manages the distribution of keys across multiple `Shard` instances
/// to reduce lock contention.
///
/// # Type Parameters
/// *   `K`: The key type. Must implement `Hash`, `Eq`, `Clone`, and `Send`.
/// *   `V`: The value type. Must implement `Clone` and `Send`.
pub struct ShardedCache<K, V> {
    /// The vector of shards.
    shards: Arc<Vec<Mutex<Shard<K, V>>>>,
    /// Bitmask used for modulo arithmetic optimization (requires power-of-two shards).
    shard_mask: usize,
    /// Shared metrics collector.
    metrics: Arc<CacheMetrics>,
    /// Default TTL for entries if not specified.
    default_ttl: Option<Duration>,
}

impl<K, V> ShardedCache<K, V>
where
    K: Eq + Hash + Clone + Send + 'static,
    V: Clone + Send + 'static,
{
    /// Creates a `CacheBuilder` to configure a new cache instance.
    ///
    /// # Arguments
    /// *   `capacity` - The total capacity (max weight) of the cache.
    pub fn builder(capacity: usize) -> CacheBuilder<K, V> {
        CacheBuilder::new(capacity)
    }

    /// Internal method used by the builder to construct the cache.
    pub(crate) fn create_from_builder(
        capacity: usize,
        num_shards: usize,
        default_ttl: Option<Duration>,
        cleanup_interval: Option<Duration>,
        cleanup_batch_size: usize,
    ) -> Self {
        let num_shards = num_shards.next_power_of_two();
        let shard_capacity = capacity.div_ceil(num_shards);

        let mut shards = Vec::with_capacity(num_shards);
        for _ in 0..num_shards {
            shards.push(Mutex::new(Shard {
                data: HashMap::with_capacity(shard_capacity),
                policy: Box::new(LruPolicy::new()),
                capacity: shard_capacity,
                current_weight: 0,
                cleanup_interval,
                cleanup_batch_size,
            }));
        }

        Self {
            shards: Arc::new(shards),
            shard_mask: num_shards - 1,
            metrics: Arc::new(CacheMetrics::new()),
            default_ttl,
        }
    }

    /// Initializes a new `ShardedCache` with default settings (16 shards, count-based capacity).
    ///
    /// # Deprecated
    /// Use `ShardedCache::builder(capacity).shards(num_shards).build()` instead.
    pub fn new(capacity: usize, num_shards: usize) -> Self {
        Self::create_from_builder(capacity, num_shards, None, None, 100)
    }

    /// Computes the shard index for a given key.
    ///
    /// # Methodology
    /// Uses the default Rust hasher to generate a hash, then applies a bitwise AND
    /// with the `shard_mask` (equivalent to modulo $N$ where $N$ is a power of two).
    fn hash_key(&self, key: &K) -> usize {
        let mut s = DefaultHasher::new();
        key.hash(&mut s);
        (s.finish() as usize) & self.shard_mask
    }

    /// Inserts a key-value pair into the cache with a default weight of 1.
    ///
    /// # Arguments
    /// *   `key` - The key to identify the entry.
    /// *   `value` - The value to store.
    /// *   `ttl` - Optional Time-To-Live duration. If `None`, uses the default TTL.
    pub fn put(&self, key: K, value: V, ttl: Option<Duration>) {
        self.put_with_weight(key, value, 1, ttl);
    }

    /// Inserts a key-value pair with a specific weight (cost).
    ///
    /// This is useful for caching objects of varying sizes, where `weight` represents
    /// the memory usage (e.g., in bytes).
    ///
    /// # Arguments
    /// *   `key` - The key.
    /// *   `value` - The value.
    /// *   `weight` - The cost of this entry.
    /// *   `ttl` - Optional TTL.
    pub fn put_with_weight(&self, key: K, value: V, weight: usize, ttl: Option<Duration>) {
        let shard_idx = self.hash_key(&key);
        let mut shard = self.shards.as_ref()[shard_idx].lock();

        let effective_ttl = ttl.or(self.default_ttl);
        let expires_at = effective_ttl.map(|d| Instant::now() + d);
        let entry = CacheEntry {
            value,
            expires_at,
            weight,
        };

        if let Some(old_entry) = shard.data.get(&key) {
            // Update existing entry: adjust weight difference
            if weight > old_entry.weight {
                shard.current_weight += weight - old_entry.weight;
            } else {
                shard.current_weight -= old_entry.weight - weight;
            }
            shard.data.insert(key.clone(), entry);
            shard.policy.on_access(&key);
        } else {
            // New entry: check capacity
            shard.current_weight += weight;
            shard.data.insert(key.clone(), entry);
            shard.policy.on_insert(key.clone());
        }

        // Evict while over capacity
        while shard.current_weight > shard.capacity && !shard.data.is_empty() {
            if let Some(evicted_key) = shard.policy.evict() {
                if let Some(evicted_entry) = shard.data.remove(&evicted_key) {
                    shard.current_weight -= evicted_entry.weight;
                    self.metrics.record_eviction();
                }
            } else {
                break; // Should not happen if data is not empty
            }
        }

        self.metrics.record_put();
    }

    /// Retrieves a value from the cache.
    pub fn get(&self, key: &K) -> Option<V> {
        let shard_idx = self.hash_key(key);
        let mut shard = self.shards[shard_idx].lock();

        if let Some(entry) = shard.data.get(key).cloned() {
            if let Some(expires_at) = entry.expires_at {
                if Instant::now() > expires_at {
                    // Lazy expiration
                    if let Some(removed) = shard.data.remove(key) {
                        shard.current_weight -= removed.weight;
                        shard.policy.on_remove(key);
                        self.metrics.record_eviction();
                        self.metrics.record_miss();
                    }
                    return None;
                }
            }

            shard.policy.on_access(key);
            self.metrics.record_hit();
            Some(entry.value)
        } else {
            self.metrics.record_miss();
            None
        }
    }

    /// Explicitly removes a key from the cache.
    pub fn remove(&self, key: &K) -> Option<V> {
        let shard_idx = self.hash_key(key);
        let mut shard = self.shards.as_ref()[shard_idx].lock();

        if let Some(entry) = shard.data.remove(key) {
            shard.current_weight -= entry.weight;
            shard.policy.on_remove(key);
            Some(entry.value)
        } else {
            None
        }
    }

    /// Returns a reference to the shared metrics collector.
    pub fn metrics(&self) -> Arc<CacheMetrics> {
        Arc::clone(&self.metrics)
    }

    /// Clears all entries from all shards.
    pub fn clear(&self) {
        for shard in self.shards.as_ref() {
            let mut shard = shard.lock();
            shard.data.clear();
            shard.policy.clear();
            shard.current_weight = 0;
        }
    }

    /// Starts a background cleanup task to remove expired entries periodically.
    ///
    /// Returns a handle that can be used to abort the cleanup task.
    #[cfg(feature = "background-cleanup")]
    pub fn start_cleanup_task(&self) -> Option<CleanupHandle> {
        if self.shards.is_empty() {
            return None;
        }

        let cleanup_interval = {
            let shard = self.shards.as_ref()[0].lock();
            shard.cleanup_interval
        };

        let cleanup_batch_size = {
            let shard = self.shards.as_ref()[0].lock();
            shard.cleanup_batch_size
        };

        let interval = cleanup_interval?;
        let batch_size = cleanup_batch_size;

        let shards = self.shards.clone();
        let metrics = self.metrics.clone();
        let handle = tokio::spawn(async move {
            let mut interval = tokio::time::interval(interval);
            loop {
                interval.tick().await;
                for shard_mutex in shards.as_ref() {
                    let mut shard = shard_mutex.lock();
                    let removed = shard.cleanup_expired(batch_size);
                    for _ in 0..removed {
                        metrics.record_eviction();
                    }
                }
            }
        });

        Some(CleanupHandle { handle })
    }

    #[cfg(not(feature = "background-cleanup"))]
    pub fn start_cleanup_task(&self) -> Option<CleanupHandle> {
        None
    }
}

/// Handle to control the background cleanup task.
#[cfg(feature = "background-cleanup")]
pub struct CleanupHandle {
    handle: tokio::task::JoinHandle<()>,
}

#[cfg(feature = "background-cleanup")]
impl CleanupHandle {
    /// Aborts the background cleanup task.
    pub fn abort(self) {
        self.handle.abort();
    }
}

#[cfg(feature = "background-cleanup")]
impl Drop for CleanupHandle {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

#[cfg(not(feature = "background-cleanup"))]
pub struct CleanupHandle;

#[cfg(not(feature = "background-cleanup"))]
impl CleanupHandle {
    /// Aborts the background cleanup task (no-op when feature is disabled).
    pub fn abort(self) {}
}

/// Implementation of the Shard struct with cleanup logic.
impl<K, V> Shard<K, V>
where
    K: Eq + std::hash::Hash + Clone,
{
    /// Cleans up expired entries up to the specified limit.
    ///
    /// Returns the number of entries removed.
    pub fn cleanup_expired(&mut self, limit: usize) -> usize {
        let now = Instant::now();
        let mut removed = 0;

        self.data.retain(|key, entry| {
            if removed >= limit {
                return true;
            }

            if let Some(expires_at) = entry.expires_at {
                if now > expires_at {
                    self.current_weight -= entry.weight;
                    self.policy.on_remove(key);
                    removed += 1;
                    return false;
                }
            }
            true
        });

        removed
    }
}
