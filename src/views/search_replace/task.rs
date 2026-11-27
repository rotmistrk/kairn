//! SearchReplaceView's own search: matches stream in on every tick.

use txv_core::message::Message;

use super::SearchReplaceView;
use crate::task_progress::{TaskKind, TaskProgress};

impl SearchReplaceView {
    /// Turn matches found since the last tick into replacement previews.
    pub(super) fn poll_task(&mut self) {
        if self.done {
            return;
        }
        // Read done before draining: anything pushed before done is in this poll.
        let done = self.task.is_done();
        let (entries, error) = self.task.poll();
        if let Some(e) = error {
            let msg = Message::error("replace", e);
            self.state
                .put_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
        for entry in entries {
            let preview = self.re.replace_all(&entry.text, self.replacement.as_str()).to_string();
            self.matches.push((entry, preview, false));
        }
        self.done = done;
        self.state.mark_dirty();
    }

    /// Progress of the owned search, for the header and the tab badge.
    pub fn task_status(&self) -> Option<(TaskProgress, TaskKind)> {
        Some((self.task.progress(), TaskKind::Search))
    }
}
