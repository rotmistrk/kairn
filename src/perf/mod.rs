//! `:perf` — find out where kairn spends its time.
//!
//! Off by default and then free (one atomic read). On, code paths record how
//! long they take by name; `:perf show` lists the biggest users, and a call
//! longer than the slow threshold is logged at WARN as it happens.

mod inner;
mod report;
mod stat;
mod timer;

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use inner::Inner;
use std::time::Duration;

pub use report::{machine_line, report_lines};
pub use stat::Stat;
pub use timer::Timer;

/// Slow threshold when `:perf on` has no argument, in microseconds.
const DEFAULT_SLOW_US: u64 = 2000;

/// A recorder of durations by name; cloning shares it.
#[derive(Clone)]
pub struct PerfLog {
    inner: Arc<Inner>,
}

impl Default for PerfLog {
    fn default() -> Self {
        Self::new()
    }
}

impl PerfLog {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                on: AtomicBool::new(false),
                slow_us: AtomicU64::new(DEFAULT_SLOW_US),
                stats: Mutex::new(BTreeMap::new()),
            }),
        }
    }

    pub fn is_on(&self) -> bool {
        self.inner.on.load(Ordering::Relaxed)
    }

    /// Start recording; calls longer than `slow` are logged as they happen.
    pub fn enable(&self, slow: Option<Duration>) {
        let us = slow.map_or(DEFAULT_SLOW_US, |d| d.as_micros() as u64);
        self.inner.slow_us.store(us, Ordering::Relaxed);
        self.inner.on.store(true, Ordering::Relaxed);
    }

    pub fn disable(&self) {
        self.inner.on.store(false, Ordering::Relaxed);
    }

    /// The slow threshold.
    pub fn slow(&self) -> Duration {
        Duration::from_micros(self.inner.slow_us.load(Ordering::Relaxed))
    }

    pub fn reset(&self) {
        if let Ok(mut stats) = self.inner.stats.lock() {
            stats.clear();
        }
    }

    /// Time what the returned [`Timer`] lives for, under `name`.
    pub fn timer(&self, name: &'static str) -> Timer {
        Timer::start(self.is_on().then(|| self.clone()), name)
    }

    /// Run `f` and record how long it took under `name`.
    pub fn time<R>(&self, name: &'static str, f: impl FnOnce() -> R) -> R {
        let _t = self.timer(name);
        f()
    }

    /// Record one call of `took` under `name` (nothing when off).
    pub fn record(&self, name: &'static str, took: Duration) {
        if !self.is_on() {
            return;
        }
        if took > self.slow() {
            log::warn!("perf: {name} took {:.1} ms", took.as_secs_f64() * 1000.0);
        }
        if let Ok(mut stats) = self.inner.stats.lock() {
            stats.entry(name).or_default().add(took);
        }
    }

    /// Every name with its numbers, biggest total first.
    pub fn snapshot(&self) -> Vec<(&'static str, Stat)> {
        let Ok(stats) = self.inner.stats.lock() else {
            return Vec::new();
        };
        let mut all: Vec<_> = stats.iter().map(|(n, s)| (*n, *s)).collect();
        all.sort_by_key(|(_, s)| std::cmp::Reverse(s.total()));
        all
    }
}

/// The recorder the application and its background threads share.
pub fn global() -> &'static PerfLog {
    static LOG: OnceLock<PerfLog> = OnceLock::new();
    LOG.get_or_init(PerfLog::new)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
