//! LRU eviction strategy.

/// Approximated LRU evictor using sampling
///
/// This implements an approximated LRU strategy similar to Redis:
/// 1. When eviction is needed, sample N random keys
/// 2. Evict the key with the oldest last_access timestamp
/// 3. Repeat until memory is under limit
pub struct LruEvictor {
    sample_size: usize,
}

impl LruEvictor {
    /// Create a new evictor with the given sample size
    pub fn new(sample_size: usize) -> Self {
        Self {
            sample_size: sample_size.max(1),
        }
    }

    /// Get the sample size for eviction
    pub fn sample_size(&self) -> usize {
        self.sample_size
    }
}

impl Default for LruEvictor {
    fn default() -> Self {
        Self::new(5)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evictor_creation() {
        let evictor = LruEvictor::new(10);
        assert_eq!(evictor.sample_size(), 10);
    }

    #[test]
    fn test_minimum_sample_size() {
        let evictor = LruEvictor::new(0);
        assert_eq!(evictor.sample_size(), 1);
    }

    #[test]
    fn test_default() {
        let evictor = LruEvictor::default();
        assert_eq!(evictor.sample_size(), 5);
    }
}
