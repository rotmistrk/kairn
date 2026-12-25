//! The numbers kept for one name.

use std::time::Duration;

/// How often, how long in all, and the longest call.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stat {
    count: u64,
    total: Duration,
    max: Duration,
}

impl Stat {
    pub fn add(&mut self, took: Duration) {
        self.count += 1;
        self.total += took;
        self.max = self.max.max(took);
    }

    pub fn count(&self) -> u64 {
        self.count
    }

    pub fn total(&self) -> Duration {
        self.total
    }

    pub fn max(&self) -> Duration {
        self.max
    }
}
