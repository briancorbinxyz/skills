//! A limit on how fast a customer can call us: a bucket of tokens that refills over time.

#[derive(Debug, Clone)]
pub struct Bucket {
    capacity: u64,
    every: u64,
    tokens: u64,
    filled: u64,
}

impl Bucket {
    /// A full bucket that gets one token back every `every` milliseconds.
    pub fn new(capacity: u64, every: u64, now: u64) -> Self {
        Bucket { capacity, every, tokens: capacity, filled: now }
    }

    /// Takes `cost` tokens, or none of them and says how many milliseconds until there'd be enough.
    /// A cost over the capacity can never be paid: that's `Err(None)`.
    ///
    /// Part of a token's time isn't lost: it counts towards the next one. A full bucket saves up
    /// nothing, so its next token takes the whole time from when it was last full. A clock that
    /// goes back adds nothing and takes nothing away.
    pub fn take(&mut self, cost: u64, now: u64) -> Result<(), Option<u64>> {
        if cost > self.capacity {
            return Err(None);
        }
        let gained = now.saturating_sub(self.filled) / self.every;
        if self.tokens + gained >= self.capacity {
            self.tokens = self.capacity;
            self.filled = self.filled.max(now);
        } else {
            self.tokens += gained;
            self.filled += gained * self.every;
        }
        if cost <= self.tokens {
            self.tokens -= cost;
            return Ok(());
        }
        let ready = self.filled + (cost - self.tokens) * self.every;
        Err(Some(ready - now.max(self.filled)))
    }

    pub fn tokens(&self) -> u64 {
        self.tokens
    }
}
