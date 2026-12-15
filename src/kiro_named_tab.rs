//! A named Kiro tab, open or closed, as completion sees it.

/// A named Kiro tab, open or closed (closed ones can be reopened by name).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedTab {
    pub(crate) name: String,
    pub(crate) agent: Option<String>,
    /// Seconds since 1970 when it was last opened or closed.
    pub(crate) last_used: u64,
    pub(crate) open: bool,
    pub(crate) session_id: Option<String>,
}

impl NamedTab {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn agent(&self) -> Option<&str> {
        self.agent.as_deref()
    }
    pub fn last_used(&self) -> u64 {
        self.last_used
    }
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }
}
