//! TaskHandle — the owning view's handle on a background task.
//!
//! The view that shows a task's results owns its handle. Dropping the handle
//! (closing or evicting the tab) cancels the task: the worker stops at its
//! next check, exits, and releases the shared output, so nothing outlives
//! the view.

use std::sync::Arc;

use crate::task_output::TaskOutput;
use crate::task_progress::TaskProgress;
use crate::views::results::ResultEntry;

/// Owning handle: cancels the task on drop.
pub struct TaskHandle {
    output: Arc<TaskOutput>,
}

impl TaskHandle {
    pub fn new(output: Arc<TaskOutput>) -> Self {
        Self { output }
    }

    /// Results and an error message produced since the last poll.
    pub fn poll(&self) -> (Vec<ResultEntry>, Option<String>) {
        (self.output.take_entries(), self.output.take_error())
    }

    pub fn progress(&self) -> TaskProgress {
        self.output.progress()
    }

    pub fn is_done(&self) -> bool {
        self.output.is_done()
    }

    /// Ask the worker to stop (Ctrl-C).
    pub fn cancel(&self) {
        self.output.cancel();
    }
}

impl Drop for TaskHandle {
    fn drop(&mut self) {
        self.output.cancel();
    }
}
