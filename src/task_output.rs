//! TaskOutput — shared async output state for background tasks (grep, build).

use std::mem;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::task_progress::{TaskProgress, TaskState};
use crate::views::results::ResultEntry;

/// Shared state between a background task thread and the UI.
///
/// The worker pushes entries and counts progress; the UI takes entries and
/// may request cancellation, which the worker checks between units of work.
pub struct TaskOutput {
    entries: Mutex<Vec<ResultEntry>>,
    done: AtomicBool,
    cancelled: AtomicBool,
    matches: AtomicU64,
    lines: AtomicU64,
    started: Instant,
    finished: Mutex<Option<Instant>>,
    error: Mutex<Option<String>>,
    exit_code: Mutex<Option<i32>>,
}

impl TaskOutput {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            entries: Mutex::new(Vec::new()),
            done: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
            matches: AtomicU64::new(0),
            lines: AtomicU64::new(0),
            started: Instant::now(),
            finished: Mutex::new(None),
            error: Mutex::new(None),
            exit_code: Mutex::new(None),
        })
    }

    /// Hand a batch of results to the UI; each entry counts as a match.
    pub fn push_entries(&self, batch: &mut Vec<ResultEntry>) {
        self.matches.fetch_add(batch.len() as u64, Ordering::Relaxed);
        if let Ok(mut v) = self.entries.lock() {
            v.append(batch);
        }
    }

    pub fn take_entries(&self) -> Vec<ResultEntry> {
        self.entries.lock().map(|mut v| mem::take(&mut *v)).unwrap_or_default()
    }

    /// Count lines the worker has checked.
    pub fn add_lines(&self, n: u64) {
        self.lines.fetch_add(n, Ordering::Relaxed);
    }

    pub fn mark_done(&self) {
        if let Ok(mut f) = self.finished.lock() {
            f.get_or_insert_with(Instant::now);
        }
        self.done.store(true, Ordering::Release);
    }

    pub fn is_done(&self) -> bool {
        self.done.load(Ordering::Acquire)
    }

    /// Ask the worker to stop; it finishes (marks done) at its next check.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    /// Counters now. A cancelled task reads as Stopped once the worker exits.
    pub fn progress(&self) -> TaskProgress {
        let state = match (self.is_done(), self.is_cancelled()) {
            (false, _) => TaskState::Running,
            (true, false) => TaskState::Done,
            (true, true) => TaskState::Stopped,
        };
        TaskProgress::new(
            state,
            self.matches.load(Ordering::Relaxed),
            self.lines.load(Ordering::Relaxed),
            self.elapsed(),
        )
        .with_exit_code(self.exit_code())
    }

    fn elapsed(&self) -> Duration {
        let end = self.finished.lock().ok().and_then(|f| *f).unwrap_or_else(Instant::now);
        end.saturating_duration_since(self.started)
    }

    pub fn set_error(&self, msg: String) {
        if let Ok(mut e) = self.error.lock() {
            *e = Some(msg);
        }
    }

    pub fn take_error(&self) -> Option<String> {
        self.error.lock().ok().and_then(|mut e| e.take())
    }

    pub fn set_exit_code(&self, code: i32) {
        if let Ok(mut c) = self.exit_code.lock() {
            *c = Some(code);
        }
    }

    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code.lock().ok().and_then(|c| *c)
    }
}
