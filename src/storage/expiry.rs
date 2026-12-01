//! TTL expiration management.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Entry in the expiry queue
#[derive(Debug, Clone, Eq, PartialEq)]
struct ExpiryEntry {
    key: String,
    expires_at: u64,
}

// Implement ordering for min-heap (smallest expires_at first)
impl Ord for ExpiryEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        // Reverse order for min-heap behavior
        other.expires_at.cmp(&self.expires_at)
    }
}

impl PartialOrd for ExpiryEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Manages TTL expiration for keys using a min-heap
pub struct ExpiryManager {
    /// Min-heap of expiry times
    heap: RwLock<BinaryHeap<ExpiryEntry>>,
    /// Map from key to expiry time (for quick lookup)
    keys: RwLock<HashMap<String, u64>>,
}

impl ExpiryManager {
    /// Create a new expiry manager
    pub fn new() -> Self {
        Self {
            heap: RwLock::new(BinaryHeap::new()),
            keys: RwLock::new(HashMap::new()),
        }
    }

    /// Schedule a key to expire at the given timestamp
    pub fn schedule(&self, key: &str, expires_at: u64) {
        let entry = ExpiryEntry {
            key: key.to_string(),
            expires_at,
        };

        self.keys
            .write()
            .unwrap()
            .insert(key.to_string(), expires_at);
        self.heap.write().unwrap().push(entry);
    }

    /// Remove a key from expiry tracking
    pub fn remove(&self, key: &str) {
        self.keys.write().unwrap().remove(key);
        // Note: We don't remove from heap immediately (lazy cleanup)
        // The heap entry will be ignored when it's popped
    }

    /// Get keys that have expired
    pub fn get_expired(&self) -> Vec<String> {
        let now = Self::current_time_millis();
        let mut expired = Vec::new();

        let mut heap = self.heap.write().unwrap();
        let keys = self.keys.read().unwrap();

        while let Some(entry) = heap.peek() {
            if entry.expires_at > now {
                break;
            }

            let entry = heap.pop().unwrap();

            // Check if this entry is still valid (key hasn't been removed or updated)
            if let Some(&expected_time) = keys.get(&entry.key) {
                if expected_time == entry.expires_at {
                    expired.push(entry.key);
                }
            }
        }

        expired
    }

    /// Get the next expiry time (for scheduling)
    pub fn next_expiry(&self) -> Option<u64> {
        self.heap.read().unwrap().peek().map(|e| e.expires_at)
    }

    /// Clear all entries
    pub fn clear(&self) {
        self.heap.write().unwrap().clear();
        self.keys.write().unwrap().clear();
    }

    /// Get current time in milliseconds
    fn current_time_millis() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }
}

impl Default for ExpiryManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_schedule_and_expire() {
        let manager = ExpiryManager::new();
        let now = ExpiryManager::current_time_millis();

        // Schedule a key to expire immediately
        manager.schedule("key1", now - 1000);

        let expired = manager.get_expired();
        assert!(expired.contains(&"key1".to_string()));
    }

    #[test]
    fn test_not_expired_yet() {
        let manager = ExpiryManager::new();
        let now = ExpiryManager::current_time_millis();

        // Schedule a key to expire in the future
        manager.schedule("key1", now + 60000);

        let expired = manager.get_expired();
        assert!(expired.is_empty());
    }

    #[test]
    fn test_remove() {
        let manager = ExpiryManager::new();
        let now = ExpiryManager::current_time_millis();

        manager.schedule("key1", now - 1000);
        manager.remove("key1");

        let expired = manager.get_expired();
        assert!(expired.is_empty());
    }

    #[test]
    fn test_multiple_keys() {
        let manager = ExpiryManager::new();
        let now = ExpiryManager::current_time_millis();

        manager.schedule("key1", now - 2000);
        manager.schedule("key2", now - 1000);
        manager.schedule("key3", now + 60000);

        let expired = manager.get_expired();
        assert_eq!(expired.len(), 2);
        assert!(expired.contains(&"key1".to_string()));
        assert!(expired.contains(&"key2".to_string()));
        assert!(!expired.contains(&"key3".to_string()));
    }

    #[test]
    fn test_next_expiry() {
        let manager = ExpiryManager::new();
        let now = ExpiryManager::current_time_millis();

        assert!(manager.next_expiry().is_none());

        manager.schedule("key1", now + 1000);
        manager.schedule("key2", now + 500);

        assert_eq!(manager.next_expiry(), Some(now + 500));
    }

    #[test]
    fn test_clear() {
        let manager = ExpiryManager::new();
        let now = ExpiryManager::current_time_millis();

        manager.schedule("key1", now + 1000);
        manager.schedule("key2", now + 2000);

        manager.clear();

        assert!(manager.next_expiry().is_none());
        assert!(manager.get_expired().is_empty());
    }
}
