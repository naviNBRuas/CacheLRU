//! # CacheLRU Library
//!
//! ## Overview
//! This library provides a high-performance, concurrent caching mechanism utilizing a **Sharded Lock** architecture.
//! It is designed to minimize lock contention in multi-threaded applications by partitioning the key space
//! into independent segments.
//!
//! ## Modules
//!
//! *   [`builder`]: Provides the fluent configuration API.
//! *   [`shard`]: Defines the core `ShardedCache` and `Shard` structures.
//! *   [`policy`]: Defines the `EvictionPolicy` trait and the `LruPolicy` implementation.
//! *   [`metrics`]: Provides atomic, thread-safe instrumentation.
//! *   [`persistence`]: Handles serialization and deserialization of cache state.
//! *   [`error`]: Defines the result and error types used throughout the library.
//!
//! ## Architectural Invariants
//!
//! 1.  **Thread Safety:** All public structures implement `Send` and `Sync`.
//! 2.  **Panic Freedom:** Public APIs utilize `Result` or `Option` types rather than panicking on errors.
//! 3.  **Complexity:** Core operations adhere to $O(1)$ amortized time complexity.

pub mod builder;
pub mod error;
pub mod metrics;
pub mod persistence;
pub mod policy;
pub mod shard;

// Re-exporting primary types for ease of access.
pub use builder::CacheBuilder;
pub use error::{CacheError, Result};
pub use metrics::CacheMetrics;
pub use persistence::Persistence;
pub use policy::EvictionPolicy;
pub use shard::ShardedCache;
