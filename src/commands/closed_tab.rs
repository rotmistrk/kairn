//! Payload of CM_FILE_CLOSED: a center or tools tab was removed.
//!
//! Sent once, by the code that removed the tab, after removing it.

use crate::buffer_registry::BufferId;
use txv_widgets::TabLabel;

/// What was removed: the tab title (kiro registry key) and the editor's
/// shared-buffer id, if the tab was an editor.
#[derive(Clone, Debug)]
pub struct ClosedTab {
    label: TabLabel,
    buffer: Option<BufferId>,
}

impl ClosedTab {
    pub fn new(label: TabLabel, buffer: Option<BufferId>) -> Self {
        Self { label, buffer }
    }

    pub fn label(&self) -> &TabLabel {
        &self.label
    }

    pub fn buffer(&self) -> Option<BufferId> {
        self.buffer
    }
}
