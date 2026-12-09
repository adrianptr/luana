//! Rate limits of section 3 of `docs/operations.md`. Time is given by the caller, in
//! seconds, so the logic is testable.

use std::collections::HashMap;

/// At most three confirmations per minute and per app.
#[derive(Debug, Default)]
pub struct RateLimiter {
    recent: HashMap<String, Vec<u64>>,
}

const WINDOW: u64 = 60;
const MAX_CONFIRMATIONS: usize = 3;

impl RateLimiter {
    /// An empty limiter.
    pub fn new() -> Self {
        Self::default()
    }

    /// Counts a dialog for `app` at `now`; false if the limit is reached.
    pub fn allow(&mut self, app: &str, now: u64) -> bool {
        let times = self.recent.entry(app.to_owned()).or_default();
        times.retain(|&time| now.saturating_sub(time) < WINDOW);
        if times.len() >= MAX_CONFIRMATIONS {
            return false;
        }
        times.push(now);
        true
    }
}

/// Three wrong passwords lock the operation for one minute.
#[derive(Debug, Default)]
pub struct PasswordGate {
    failures: u32,
    locked_until: u64,
}

const MAX_FAILURES: u32 = 3;
const LOCK_SECONDS: u64 = 60;

impl PasswordGate {
    /// A gate with no failures.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether a password may be tried now.
    pub fn open(&self, now: u64) -> bool {
        now >= self.locked_until
    }

    /// Records a wrong password.
    pub fn failed(&mut self, now: u64) {
        self.failures += 1;
        if self.failures >= MAX_FAILURES {
            self.failures = 0;
            self.locked_until = now + LOCK_SECONDS;
        }
    }

    /// Records a right password.
    pub fn succeeded(&mut self) {
        self.failures = 0;
    }
}
