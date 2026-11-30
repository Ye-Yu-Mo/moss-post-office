use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

/// Small in-process fixed-window limiter. The service runs behind the
/// same-host `serve.py` proxy, so the proxied peer address is always loopback
/// and per-IP buckets would collapse; the useful buckets here are global
/// (account creation, challenges) and per-account (login attempts, friend-code
/// probes, telemetry).
pub struct RateLimiter {
    windows: Mutex<HashMap<String, Window>>,
}

struct Window {
    start: Instant,
    count: u32,
}

impl Default for RateLimiter {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiter {
    pub fn new() -> Self {
        Self {
            windows: Mutex::new(HashMap::new()),
        }
    }

    /// Counts one hit against `key`. Returns false once `limit` hits fall in
    /// the current window; the window resets after `window`.
    pub fn allow(&self, key: &str, limit: u32, window: Duration) -> bool {
        let now = Instant::now();
        let mut windows = self
            .windows
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if windows.len() > 4096 {
            windows.retain(|_, entry| now.duration_since(entry.start) < Duration::from_secs(3600));
        }
        let entry = windows.entry(key.to_string()).or_insert(Window {
            start: now,
            count: 0,
        });
        if now.duration_since(entry.start) >= window {
            entry.start = now;
            entry.count = 0;
        }
        if entry.count >= limit {
            return false;
        }
        entry.count += 1;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_up_to_the_limit_then_resets() {
        let limiter = RateLimiter::new();
        for _ in 0..3 {
            assert!(limiter.allow("k", 3, Duration::from_millis(10)));
        }
        assert!(!limiter.allow("k", 3, Duration::from_millis(10)));
        std::thread::sleep(Duration::from_millis(15));
        assert!(limiter.allow("k", 3, Duration::from_millis(10)));
    }

    #[test]
    fn keys_are_independent() {
        let limiter = RateLimiter::new();
        assert!(limiter.allow("a", 1, Duration::from_secs(60)));
        assert!(!limiter.allow("a", 1, Duration::from_secs(60)));
        assert!(limiter.allow("b", 1, Duration::from_secs(60)));
    }
}
