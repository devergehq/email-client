//! Exponential backoff with jitter (REQ-PRV-28).

/// `delay = rand(cap/2 ..= cap)` where `cap = min(max, base * 2^attempt)`, raised to any
/// server `Retry-After`. The jitter source is a seeded xorshift so tests are repeatable.
#[derive(Clone, Debug)]
pub struct Backoff {
    pub base_ms: u64,
    pub max_ms: u64,
    attempt: u32,
    rng: u64,
}

impl Backoff {
    pub fn new(base_ms: u64, max_ms: u64, seed: u64) -> Self {
        Self { base_ms, max_ms, attempt: 0, rng: seed | 1 }
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    /// The next delay, in ms.
    pub fn next_delay(&mut self, retry_after_ms: Option<u64>) -> u64 {
        let cap = self.base_ms.saturating_mul(1u64 << self.attempt.min(20)).min(self.max_ms);
        self.attempt = self.attempt.saturating_add(1);
        let half = cap / 2;
        let jittered = half + self.next_rand() % (cap - half + 1);
        jittered.max(retry_after_ms.unwrap_or(0))
    }

    pub fn attempts(&self) -> u32 {
        self.attempt
    }

    pub fn reset(&mut self) {
        self.attempt = 0;
    }
}

impl Default for Backoff {
    fn default() -> Self {
        Self::new(1_000, 5 * 60_000, 0x9E37_79B9_7F4A_7C15)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prv_28_backoff_grows_exponentially_with_jitter_and_honours_retry_after() {
        let mut b = Backoff::new(1000, 60_000, 42);
        let d: Vec<u64> = (0..8).map(|_| b.next_delay(None)).collect();
        for (i, v) in d.iter().enumerate() {
            let cap = (1000u64 << i).min(60_000);
            assert!(*v >= cap / 2 && *v <= cap, "attempt {i}: {v} not in [{}, {cap}]", cap / 2);
        }
        // Jitter: two seeds disagree somewhere.
        let mut c = Backoff::new(1000, 60_000, 7);
        assert_ne!(d, (0..8).map(|_| c.next_delay(None)).collect::<Vec<_>>());
        let mut r = Backoff::new(1000, 60_000, 1);
        assert!(r.next_delay(Some(30_000)) >= 30_000);
        r.reset();
        assert_eq!(r.attempts(), 0);
    }
}
