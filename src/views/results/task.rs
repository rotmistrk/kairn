//! ResultsView's own search: drain it on every tick, stop it on Ctrl-C.

use txv_core::message::Message;

use super::ResultsView;
use crate::task_progress::TaskProgress;

impl ResultsView {
    /// Move results the worker produced since the last tick into the view.
    /// While running this also redraws, since counters and elapsed time change.
    pub(super) fn poll_task(&mut self) {
        if self.done {
            return;
        }
        let Some(task) = &self.task else {
            return;
        };
        // Read done before draining: anything pushed before done is in this poll.
        let done = task.is_done();
        let (entries, error) = task.poll();
        if let Some(e) = error {
            let msg = Message::error("grep", e);
            self.state
                .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
        self.append(entries, done);
    }

    /// Ctrl-C: ask the worker to stop. The tick after it exits shows "Stopped".
    pub(super) fn stop_task(&mut self) {
        if let Some(task) = &self.task {
            task.cancel();
        }
    }

    /// Progress of the owned search, for the status line and the tab badge.
    pub fn task_progress(&self) -> Option<TaskProgress> {
        self.task.as_ref().map(|t| t.progress())
    }
}
