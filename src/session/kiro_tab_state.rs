//! One saved Kiro tab, open or closed, keyed by its name in `.kairn.state`.

use serde::{Deserialize, Serialize};

/// Whether the tab was open when the state was saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum KiroTabStatus {
    #[default]
    Open,
    Closed,
}

/// A saved Kiro tab. Every field is optional on reading, so hand-edited and
/// older files load.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KiroTabState {
    #[serde(default)]
    pub(crate) state: KiroTabStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) session_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) tab_id: Option<String>,
    /// Position among the open tabs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) order: Option<usize>,
    /// Seconds since 1970 when the tab was last opened or closed.
    #[serde(default)]
    pub(crate) last_used: u64,
}

impl KiroTabState {
    pub fn status(&self) -> KiroTabStatus {
        self.state
    }
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }
    pub fn agent(&self) -> Option<&str> {
        self.agent.as_deref()
    }
    pub fn tab_id(&self) -> Option<&str> {
        self.tab_id.as_deref()
    }
    pub fn order(&self) -> Option<usize> {
        self.order
    }
    pub fn last_used(&self) -> u64 {
        self.last_used
    }
}
