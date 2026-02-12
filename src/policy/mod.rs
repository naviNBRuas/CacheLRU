/// Defines the interface for cache eviction strategies.
///
/// This trait utilizes the **Strategy Pattern**, allowing the underlying storage mechanism
/// to remain agnostic to the specific eviction logic (e.g., LRU, LFU, FIFO).
///
/// # Type Parameters
/// *   `K`: The type of the key stored in the cache.
pub trait EvictionPolicy<K> {
    /// Called when an existing key is accessed (read or written).
    ///
    /// # Arguments
    /// *   `key` - A reference to the key that was accessed.
    fn on_access(&mut self, key: &K);

    /// Called when a new key is inserted into the cache.
    ///
    /// # Arguments
    /// *   `key` - The key that was inserted.
    fn on_insert(&mut self, key: K);

    /// Called when a key is explicitly removed from the cache.
    ///
    /// # Arguments
    /// *   `key` - A reference to the key that was removed.
    fn on_remove(&mut self, key: &K);

    /// Determines which key should be evicted when capacity is reached.
    ///
    /// # Returns
    /// *   `Option<K>` - The key to be evicted, or `None` if the policy is empty.
    fn evict(&mut self) -> Option<K>;

    /// Resets the internal state of the policy.
    fn clear(&mut self);
}

pub mod lru;
