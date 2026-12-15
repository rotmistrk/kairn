//! Persisted kiro tab session.

use serde::{Deserialize, Serialize};

/// Persisted kiro tab session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KiroSessionState {
    pub(crate) name: String,
    pub(crate) session_id: Option<String>,
    /// Absent in files written before tab ids existed.
    #[serde(default)]
    pub(crate) tab_id: Option<String>,
    /// Absent in files written before agents were saved.
    #[serde(default)]
    pub(crate) agent: Option<String>,
}

impl KiroSessionState {
    pub fn new(name: &str, session_id: Option<&str>, tab_id: Option<&str>, agent: Option<&str>) -> Self {
        Self {
            name: name.to_string(),
            session_id: session_id.map(str::to_string),
            tab_id: tab_id.map(str::to_string),
            agent: agent.map(str::to_string),
        }
    }

    /// The tab title.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }

    pub fn tab_id(&self) -> Option<&str> {
        self.tab_id.as_deref()
    }

    pub fn agent(&self) -> Option<&str> {
        self.agent.as_deref()
    }
}
