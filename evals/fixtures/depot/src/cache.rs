//! The last addresses looked up, so the map service isn't asked twice.

#[derive(Debug, Clone)]
struct Entry {
    key: String,
    value: String,
    until: u64,
}

/// Holds up to `size` entries, each for `ttl` seconds.
#[derive(Debug, Clone)]
pub struct Cache {
    size: usize,
    ttl: u64,
    // The one used longest ago is first.
    entries: Vec<Entry>,
}

impl Cache {
    pub fn new(size: usize, ttl: u64) -> Self {
        Cache { size, ttl, entries: Vec::new() }
    }

    /// The value for a key, unless `ttl` seconds have passed since it was put. Reading an entry makes
    /// it the last to be dropped, and doesn't make it last any longer.
    pub fn get(&mut self, key: &str, now: u64) -> Option<String> {
        let at = self.entries.iter().position(|e| e.key == key)?;
        let entry = self.entries.remove(at);
        if now >= entry.until {
            return None;
        }
        let value = entry.value.clone();
        self.entries.push(entry);
        Some(value)
    }

    /// Puts a value in, in place of the key's old one, for a fresh `ttl`. With no room, entries whose
    /// time is up go first; if none are, the one used longest ago goes. Putting counts as using.
    pub fn put(&mut self, key: &str, value: &str, now: u64) {
        self.entries.retain(|e| e.key != key);
        if self.entries.len() >= self.size {
            self.entries.retain(|e| now < e.until);
        }
        if self.entries.len() >= self.size && !self.entries.is_empty() {
            self.entries.remove(0);
        }
        if self.size > 0 {
            self.entries.push(Entry { key: key.into(), value: value.into(), until: now + self.ttl });
        }
    }

    /// How many entries are held, those whose time is up included.
    pub fn held(&self) -> usize {
        self.entries.len()
    }
}
