//! TaskProgress — a snapshot of a background task's counters, for display.

use std::time::Duration;

/// Where a background task is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskState {
    Running,
    /// Finished on its own.
    Done,
    /// Stopped by the user (Ctrl-C or closing its tab).
    Stopped,
}

/// Counters of a background task at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskProgress {
    state: TaskState,
    matches: u64,
    lines: u64,
    elapsed: Duration,
}

impl TaskProgress {
    pub fn new(state: TaskState, matches: u64, lines: u64, elapsed: Duration) -> Self {
        Self {
            state,
            matches,
            lines,
            elapsed,
        }
    }

    pub fn state(&self) -> TaskState {
        self.state
    }

    /// Results found so far.
    pub fn matches(&self) -> u64 {
        self.matches
    }

    /// Lines checked so far.
    pub fn lines(&self) -> u64 {
        self.lines
    }

    /// Time since start; frozen once the task ends.
    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }
}
