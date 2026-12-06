//! `HookWatch` — what the hook watcher saw at the last tick, so it can
//! tell what changed: the start, files opened and closed, the active tab,
//! and how long no key was pressed (idle hooks).

use std::path::PathBuf;
use std::time::Instant;

/// The state behind the startup, file-open, file-close, tab-switched and
/// idle hooks (`handler_hook_watch` reads the workspace each tick).
#[derive(Debug, Default)]
pub struct HookWatch {
    started_at: Option<Instant>,
    open: Vec<PathBuf>,
    active: Option<Option<String>>,
    /// The key the idle time counts from, and the idle hooks (by index)
    /// that ran since it.
    idle_key: Option<Instant>,
    idle_ran: Vec<usize>,
}

impl HookWatch {
    /// True the first time only (the startup hook), at `now`.
    pub fn start(&mut self, now: Instant) -> bool {
        if self.started_at.is_some() {
            return false;
        }
        self.started_at = Some(now);
        true
    }

    /// The files open now: (opened, closed) since the last call.
    pub fn files(&mut self, now: Vec<PathBuf>) -> (Vec<PathBuf>, Vec<PathBuf>) {
        let opened = now.iter().filter(|p| !self.open.contains(p)).cloned().collect();
        let closed = self.open.iter().filter(|p| !now.contains(p)).cloned().collect();
        self.open = now;
        (opened, closed)
    }

    /// The active tab now (file path or title): Some when it changed since
    /// the last call (the first call only records it).
    pub fn active(&mut self, now: Option<String>) -> Option<String> {
        let changed = self.active.as_ref().is_some_and(|before| *before != now);
        self.active = Some(now.clone());
        if changed {
            now
        } else {
            None
        }
    }

    /// Milliseconds since the last key (or the start). A new key starts a
    /// new idle period: every idle hook may run again.
    pub fn idle_ms(&mut self, last_key: Option<Instant>, now: Instant) -> u64 {
        if last_key != self.idle_key {
            self.idle_key = last_key;
            self.idle_ran.clear();
        }
        let since = last_key.or(self.started_at).unwrap_or(now);
        u64::try_from(now.saturating_duration_since(since).as_millis()).unwrap_or(u64::MAX)
    }

    /// Of `hooks` (index, threshold ms), those due after `idle_ms` that did
    /// not run in this idle period; they are marked as run.
    pub fn idle_due(&mut self, hooks: &[(usize, u64)], idle_ms: u64) -> Vec<usize> {
        let due: Vec<usize> = hooks
            .iter()
            .filter(|(i, ms)| *ms <= idle_ms && !self.idle_ran.contains(i))
            .map(|(i, _)| *i)
            .collect();
        self.idle_ran.extend(&due);
        due
    }
}

#[cfg(test)]
#[path = "hook_watch_tests.rs"]
mod tests;
