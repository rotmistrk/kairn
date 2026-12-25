//! Restored Kiro tabs waiting to start, and resumed ones watched for a busy session.

use std::time::{Duration, Instant};

use txv_widgets::TabLabel;

use crate::kiro_session_list::KiroSessionList;

/// Longest a start waits for the session list before going ahead without it.
pub const LIST_WAIT: Duration = Duration::from_secs(5);

/// A restored tab that should start: (label, asked at, not before, attempt).
type Wake = (TabLabel, Instant, Instant, u32);

/// A resumed tab watched for "session is open elsewhere": (label, started at, attempt).
type Watched = (TabLabel, Instant, u32);

/// Start requests for restored Kiro tabs and the session list they are checked against.
#[derive(Debug, Default)]
pub struct KiroRestoreState {
    list: KiroSessionList,
    queue: Vec<Wake>,
    watched: Vec<Watched>,
}

impl KiroRestoreState {
    pub fn set_list(&mut self, list: KiroSessionList) {
        self.list = list;
    }

    pub fn list(&self) -> &KiroSessionList {
        &self.list
    }

    /// Ask (at `now`) to start tab `label`, no earlier than `not_before`; a
    /// second request for a tab already waiting is ignored.
    pub fn request(&mut self, label: &TabLabel, now: Instant, not_before: Instant, attempt: u32) {
        if self.queue.iter().any(|w| w.0 == *label) {
            return;
        }
        self.queue.push((label.clone(), now, not_before, attempt));
    }

    /// Requests that may start now: their time has come and the session list
    /// is in, or waited for long enough. (label, attempt).
    pub fn take_due(&mut self, now: Instant) -> Vec<(TabLabel, u32)> {
        let list_ready = self.list.is_ready();
        let (due, wait): (Vec<Wake>, Vec<Wake>) = self.queue.drain(..).partition(|(_, asked, not_before, _)| {
            *not_before <= now && (list_ready || now.duration_since(*asked) >= LIST_WAIT)
        });
        self.queue = wait;
        due.into_iter().map(|(label, _, _, attempt)| (label, attempt)).collect()
    }

    /// Watch a resumed tab for a session that is busy elsewhere.
    pub fn watch(&mut self, label: &TabLabel, attempt: u32) {
        self.watched.retain(|w| w.0 != *label);
        self.watched.push((label.clone(), Instant::now(), attempt));
    }

    /// Hand the watched tabs over; the caller puts back the ones still watched.
    pub fn take_watched(&mut self) -> Vec<Watched> {
        std::mem::take(&mut self.watched)
    }

    pub fn put_watched(&mut self, watched: Watched) {
        self.watched.push(watched);
    }

    /// Nothing waits and nothing is watched.
    pub fn is_idle(&self) -> bool {
        self.queue.is_empty() && self.watched.is_empty()
    }
}

#[cfg(test)]
#[path = "kiro_restore_state_tests.rs"]
mod tests;
