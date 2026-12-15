//! Restored Kiro tabs waiting to start, and resumed ones watched for a busy session.

use std::time::{Duration, Instant};

use crate::kiro_session_list::KiroSessionList;

/// Longest a start waits for the session list before going ahead without it.
pub const LIST_WAIT: Duration = Duration::from_secs(5);

/// A restored tab that should start: (title, asked at, not before, attempt).
type Wake = (String, Instant, Instant, u32);

/// A resumed tab watched for "session is open elsewhere": (title, started at, attempt).
type Watched = (String, Instant, u32);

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

    /// Ask (at `now`) to start `title`, no earlier than `not_before`; a second
    /// request for a title already waiting is ignored.
    pub fn request(&mut self, title: &str, now: Instant, not_before: Instant, attempt: u32) {
        if self.queue.iter().any(|w| w.0 == title) {
            return;
        }
        self.queue.push((title.to_string(), now, not_before, attempt));
    }

    /// Requests that may start now: their time has come and the session list
    /// is in, or waited for long enough. (title, attempt).
    pub fn take_due(&mut self, now: Instant) -> Vec<(String, u32)> {
        let list_ready = self.list.is_ready();
        let (due, wait): (Vec<Wake>, Vec<Wake>) = self.queue.drain(..).partition(|(_, asked, not_before, _)| {
            *not_before <= now && (list_ready || now.duration_since(*asked) >= LIST_WAIT)
        });
        self.queue = wait;
        due.into_iter().map(|(title, _, _, attempt)| (title, attempt)).collect()
    }

    /// Watch a resumed tab for a session that is busy elsewhere.
    pub fn watch(&mut self, title: &str, attempt: u32) {
        self.watched.retain(|w| w.0 != title);
        self.watched.push((title.to_string(), Instant::now(), attempt));
    }

    /// Hand the watched tabs over; the caller puts back the ones still watched.
    pub fn take_watched(&mut self) -> Vec<(String, Instant, u32)> {
        std::mem::take(&mut self.watched)
    }

    pub fn put_watched(&mut self, watched: (String, Instant, u32)) {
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
