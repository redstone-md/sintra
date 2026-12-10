//! Loaded voices kept within a memory budget, least recently used first out.

use std::sync::Arc;

struct Entry<T: ?Sized> {
    name: &'static str,
    cost_mb: u32,
    value: Arc<T>,
}

/// An LRU cache whose capacity is memory, not a count: each voice costs its
/// measured resident size. A voice being spoken while it is evicted stays
/// alive until that request ends, because requests hold their own `Arc`.
pub struct VoiceCache<T: ?Sized> {
    budget_mb: u32,
    /// Least recently used first.
    entries: Vec<Entry<T>>,
}

impl<T: ?Sized> VoiceCache<T> {
    /// An empty cache holding at most `budget_mb` of voices.
    pub fn new(budget_mb: u32) -> Self {
        Self {
            budget_mb,
            entries: Vec::new(),
        }
    }

    /// The voice `name`, marked as just used.
    pub fn get(&mut self, name: &str) -> Option<Arc<T>> {
        let at = self.entries.iter().position(|e| e.name == name)?;
        let entry = self.entries.remove(at);
        let value = entry.value.clone();
        self.entries.push(entry);
        Some(value)
    }

    /// Adds a freshly loaded voice and unloads the least recently used ones
    /// until the total fits the budget. A voice larger than the whole budget
    /// is still kept, alone. Returns the names unloaded.
    pub fn insert(&mut self, name: &'static str, cost_mb: u32, value: Arc<T>) -> Vec<&'static str> {
        self.entries.retain(|e| e.name != name);
        let mut evicted = Vec::new();
        while !self.entries.is_empty() && self.used_mb() + cost_mb > self.budget_mb {
            evicted.push(self.entries.remove(0).name);
        }
        self.entries.push(Entry {
            name,
            cost_mb,
            value,
        });
        evicted
    }

    /// Memory the loaded voices take, in MB.
    pub fn used_mb(&self) -> u32 {
        self.entries.iter().map(|e| e.cost_mb).sum()
    }

    /// Loaded voices, least recently used first.
    pub fn loaded(&self) -> Vec<&'static str> {
        self.entries.iter().map(|e| e.name).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::VoiceCache;
    use std::sync::Arc;

    #[test]
    fn the_least_recently_used_voice_leaves_when_the_budget_is_full() {
        let mut cache = VoiceCache::<u8>::new(256);
        assert!(cache.insert("dmitri", 85, Arc::new(1)).is_empty());
        assert!(cache.insert("ljspeech", 85, Arc::new(2)).is_empty());
        assert!(cache.insert("irina", 85, Arc::new(3)).is_empty());
        // Using dmitri makes ljspeech the oldest.
        assert!(cache.get("dmitri").is_some());
        assert_eq!(cache.insert("amy", 85, Arc::new(4)), ["ljspeech"]);
        assert_eq!(cache.loaded(), ["irina", "dmitri", "amy"]);
        assert!(cache.used_mb() <= 256);
        // A voice over the whole budget still loads, alone.
        assert_eq!(cache.insert("huge", 300, Arc::new(5)).len(), 3);
        assert_eq!(cache.loaded(), ["huge"]);
    }
}
