//! Payload of CM_FILE_CLOSED: a center or tools tab was removed.
//!
//! Sent once, by the code that removed the tab, after removing it.

use crate::buffer_registry::BufferId;

/// What was removed: the tab title (kiro registry key) and the editor's
/// shared-buffer id, if the tab was an editor.
#[derive(Clone, Debug)]
pub struct ClosedTab {
    title: String,
    buffer: Option<BufferId>,
}

impl ClosedTab {
    pub fn new(title: String, buffer: Option<BufferId>) -> Self {
        Self { title, buffer }
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn buffer(&self) -> Option<BufferId> {
        self.buffer
    }
}
