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

/// What a background task does; decides how its progress reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskKind {
    /// grep / replace: matches found in lines checked.
    Search,
    /// build / test / run: output lines and the exit code.
    Build,
}

/// Counters of a background task at one moment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TaskProgress {
    state: TaskState,
    matches: u64,
    lines: u64,
    elapsed: Duration,
    exit_code: Option<i32>,
}

impl TaskProgress {
    pub fn new(state: TaskState, matches: u64, lines: u64, elapsed: Duration) -> Self {
        Self {
            state,
            matches,
            lines,
            elapsed,
            exit_code: None,
        }
    }

    /// The process exit code of a finished build.
    pub fn with_exit_code(self, exit_code: Option<i32>) -> Self {
        Self { exit_code, ..self }
    }

    pub fn exit_code(&self) -> Option<i32> {
        self.exit_code
    }

    pub fn state(&self) -> TaskState {
        self.state
    }

    /// Results found so far (a build: output lines).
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
