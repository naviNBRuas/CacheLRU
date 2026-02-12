use cache_lru::{Persistence, Result, ShardedCache};
use std::sync::Arc;
use std::thread;
use std::time::Instant;

fn main() -> Result<()> {
    println!("💎 === CacheLRU v1.2: Enterprise Sharded Implementation === 💎\n");

    // 1. Initialize a sharded cache using the Builder Pattern
    let cache = Arc::new(
        ShardedCache::builder(2048) // Total capacity (items or weight)
            .shards(16) // Distribution
            .build(),
    );
    let metrics = cache.metrics();

    println!("🏗️  Cache initialized via Builder with 16 independent shards.");

    // 2. High-concurrency workload simulation
    println!("🧵 Starting concurrent ingestion and retrieval...");
    let start = Instant::now();
    let mut handles = vec![];

    for t_id in 0..8 {
        let c = Arc::clone(&cache);
        handles.push(thread::spawn(move || {
            for i in 0..1000 {
                let key = format!("thread-{}-key-{}", t_id, i);
                let val = i * 10;
                // Standard put (weight = 1)
                c.put(key.clone(), val, None);

                if i % 2 == 0 {
                    let _ = c.get(&key);
                }
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    let duration = start.elapsed();
    println!("✅ Workload finished in {:?}\n", duration);

    // 3. Metrics Analysis
    println!("📊 Performance Analysis:");
    println!("   - Puts: {}", metrics.puts());
    println!("   - Hits: {}", metrics.hits());
    println!("   - Misses: {}", metrics.misses());
    println!("   - Evictions: {}", metrics.evictions());
    println!("   - Hit Ratio: {:.2}%\n", metrics.hit_ratio() * 100.0);

    // 4. Persistence Showcase
    println!("💾 Simulating state persistence...");
    let sample_stats = metrics; // For demo, we persist metrics
    let path = "cache_metrics_snapshot.json";

    Persistence::save(&*sample_stats, path)?;
    println!("   ✅ Metrics snapshot saved to: {}", path);

    // Clean up
    let _ = std::fs::remove_file(path);

    println!("\n🚀 Done. The system is stable, sharded, and instrumented.");
    Ok(())
}
