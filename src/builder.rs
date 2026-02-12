use crate::ShardedCache;
use std::hash::Hash;
use std::marker::PhantomData;
use std::time::Duration;

/// A builder for constructing a `ShardedCache` with precise configuration.
///
/// # Example
/// ```rust
/// use cache_lru::CacheBuilder;
/// use std::time::Duration;
///
/// // Specify key and value types (e.g., String and u32)
/// let cache = CacheBuilder::<String, u32>::new(1024)
///     .shards(32)
///     .default_ttl(Duration::from_secs(60))
///     .build();
/// ```
pub struct CacheBuilder<K, V> {
    capacity: usize,
    num_shards: usize,
    default_ttl: Option<Duration>,
    _marker: PhantomData<(K, V)>,
}

impl<K, V> CacheBuilder<K, V>
where
    K: Eq + Hash + Clone + Send + 'static,
    V: Clone + Send + 'static,
{
    /// Starts the builder chain with a specified total capacity (weight).
    ///
    /// # Arguments
    /// *   `capacity` - The total capacity of the cache. By default, this is the count of items,
    ///     but can represent bytes if weighted inserts are used.
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            num_shards: 16, // Default to 16 shards
            default_ttl: None,
            _marker: PhantomData,
        }
    }

    /// Sets the number of shards (partitions).
    ///
    /// Higher values reduce lock contention but increase memory overhead per shard.
    /// The value will be rounded up to the next power of two.
    pub fn shards(mut self, num_shards: usize) -> Self {
        self.num_shards = num_shards;
        self
    }

    /// Sets a default Time-To-Live (TTL) for entries.
    ///
    /// If an entry is inserted without an explicit TTL, this value will be used.
    pub fn default_ttl(mut self, ttl: Duration) -> Self {
        self.default_ttl = Some(ttl);
        self
    }

    /// Builds and returns the `ShardedCache` instance.
    pub fn build(self) -> ShardedCache<K, V> {
        ShardedCache::create_from_builder(self.capacity, self.num_shards, self.default_ttl)
    }
}
