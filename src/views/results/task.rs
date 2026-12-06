//! ResultsView's own search: drain it on every tick, stop it on Ctrl-C.

use txv_core::message::Message;

use super::ResultsView;
use crate::commands::{HookFire, CM_HOOK_EVENT};
use crate::scripting::hooks::HookEvent;
use crate::task_progress::{TaskKind, TaskProgress, TaskState};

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
            let origin = match self.kind {
                TaskKind::Search => "grep",
                TaskKind::Build => "build",
            };
            let msg = Message::error(origin, e);
            self.state
                .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
        let ended = done.then(|| task.progress());
        self.append(entries, done);
        if let (Some(progress), TaskKind::Build) = (ended, self.kind) {
            let fired = HookFire::new(HookEvent::BuildDone, build_outcome(&progress));
            self.state.put_command(CM_HOOK_EVENT, Some(Box::new(fired)));
        }
    }

    /// Ctrl-C: ask the worker to stop. The tick after it exits shows "Stopped".
    pub(super) fn stop_task(&mut self) {
        if let Some(task) = &self.task {
            task.cancel();
        }
    }

    /// Progress of the owned task and what kind it is, for the status line and the tab badge.
    pub fn task_status(&self) -> Option<(TaskProgress, TaskKind)> {
        self.task.as_ref().map(|t| (t.progress(), self.kind))
    }
}

/// A finished build's `build-done` filter text: "ok" (exit 0), "failed"
/// (another exit code), or "stopped" (Ctrl-C, tab closed, no exit code).
fn build_outcome(progress: &TaskProgress) -> &'static str {
    match (progress.state(), progress.exit_code()) {
        (TaskState::Stopped, _) | (_, None) => "stopped",
        (_, Some(0)) => "ok",
        (_, Some(_)) => "failed",
    }
}
