# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.0.0] - 2026-02-12

### Added
- **Time-To-Live (TTL) Support**: Keys can now be inserted with an optional expiration duration.
- **Lazy Expiration**: Expired keys are automatically removed upon access.

### Changed
- `ShardedCache::put` signature updated to accept `Option<Duration>`.
- Removed unused dependencies: `chrono` and `crossbeam-utils`.

## [Unreleased] - 2025-01-05

### Added
- Initial stage of `CacheLRU`.
- Sharded cache implementation using `parking_lot`.
- LRU eviction policy.
- Thread-safe instrumentation and metrics.
- JSON serialization for persistence.