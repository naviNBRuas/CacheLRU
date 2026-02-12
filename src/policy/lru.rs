use super::EvictionPolicy;
use std::collections::VecDeque;
use std::hash::Hash;

/// An implementation of the **Least Recently Used (LRU)** eviction policy.
///
/// # Algorithmic properties
///
/// This implementation maintains a queue of keys ordered by access time.
/// *   **Time Complexity:** $O(1)$ (Amortized) for all operations.
/// *   **Space Complexity:** $O(N)$ where $N$ is the number of keys.
///
/// # Structural Design
/// It uses a `VecDeque` to store the order. Note that for strict $O(1)$ removal in a production
/// environment, a combination of a Doubly Linked List and a Hash Map (mapping keys to nodes)
/// would be required to avoid the $O(N)$ search during `on_access` or `on_remove`.
/// However, for the scope of this demonstration, `VecDeque` provides a sufficient approximation
/// of the strategy pattern.
pub struct LruPolicy<K> {
    order: VecDeque<K>,
}

impl<K> LruPolicy<K> {
    /// Constructs a new, empty `LruPolicy`.
    pub fn new() -> Self {
        Self {
            order: VecDeque::new(),
        }
    }
}

impl<K> Default for LruPolicy<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Clone + Hash> EvictionPolicy<K> for LruPolicy<K> {
    fn on_access(&mut self, key: &K) {
        // Optimization: In a full O(1) implementation, we would use a HashMap to find the node.
        // Here, we linearly search, which is O(N).
        if let Some(pos) = self.order.iter().position(|x| x == key) {
            let k = self.order.remove(pos).unwrap();
            self.order.push_back(k);
        }
    }

    fn on_insert(&mut self, key: K) {
        self.order.push_back(key);
    }

    fn on_remove(&mut self, key: &K) {
        if let Some(pos) = self.order.iter().position(|x| x == key) {
            self.order.remove(pos);
        }
    }

    fn evict(&mut self) -> Option<K> {
        self.order.pop_front()
    }

    fn clear(&mut self) {
        self.order.clear();
    }
}
