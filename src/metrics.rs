use serde::{Serialize, Serializer};
use std::sync::atomic::{AtomicU64, Ordering};

/// A thread-safe, lock-free metrics collector.
///
/// utilized to gather runtime performance statistics without introducing synchronization bottlenecks.
/// It uses atomic primitives (`AtomicU64`) to ensure validity under concurrent access.
#[derive(Debug)]
pub struct CacheMetrics {
    /// Total number of hit operations.
    hits: AtomicU64,
    /// Total number of miss operations.
    misses: AtomicU64,
    /// Total number of put (insert) operations.
    puts: AtomicU64,
    /// Total number of eviction operations (forced removal due to capacity).
    evictions: AtomicU64,
}

impl CacheMetrics {
    /// Initializes a new `CacheMetrics` instance with all counters at zero.
    pub fn new() -> Self {
        Self {
            hits: AtomicU64::new(0),
            misses: AtomicU64::new(0),
            puts: AtomicU64::new(0),
            evictions: AtomicU64::new(0),
        }
    }

    /// Increments the hit counter.
    ///
    /// # Memory Ordering
    /// Uses `Ordering::Relaxed` as strict consistency is not required for statistical counters.
    pub fn record_hit(&self) {
        self.hits.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments the miss counter.
    pub fn record_miss(&self) {
        self.misses.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments the put counter.
    pub fn record_put(&self) {
        self.puts.fetch_add(1, Ordering::Relaxed);
    }

    /// Increments the eviction counter.
    pub fn record_eviction(&self) {
        self.evictions.fetch_add(1, Ordering::Relaxed);
    }

    /// Retrieves the current hit count.
    pub fn hits(&self) -> u64 {
        self.hits.load(Ordering::Relaxed)
    }

    /// Retrieves the current miss count.
    pub fn misses(&self) -> u64 {
        self.misses.load(Ordering::Relaxed)
    }

    /// Retrieves the current put count.
    pub fn puts(&self) -> u64 {
        self.puts.load(Ordering::Relaxed)
    }

    /// Retrieves the current eviction count.
    pub fn evictions(&self) -> u64 {
        self.evictions.load(Ordering::Relaxed)
    }

    /// Calculates the cache hit ratio.
    ///
    /// # Returns
    /// A float between 0.0 and 1.0 representing $\frac{\text{Hits}}{\text{Hits} + \text{Misses}}$.
    /// Returns 0.0 if there have been no accesses.
    pub fn hit_ratio(&self) -> f64 {
        let h = self.hits() as f64;
        let m = self.misses() as f64;
        let total = h + m;
        if total == 0.0 {
            0.0
        } else {
            h / total
        }
    }
}

impl Default for CacheMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Implements custom serialization to export atomic values as standard integers.
impl Serialize for CacheMetrics {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut state = serializer.serialize_struct("CacheMetrics", 4)?;
        state.serialize_field("hits", &self.hits())?;
        state.serialize_field("misses", &self.misses())?;
        state.serialize_field("puts", &self.puts())?;
        state.serialize_field("evictions", &self.evictions())?;
        state.end()
    }
}
