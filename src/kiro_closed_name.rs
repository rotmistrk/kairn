//! A closed Kiro tab that can be reopened by name (for completion).

/// A closed Kiro tab that can be reopened by name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClosedName {
    pub(crate) name: String,
    pub(crate) agent: Option<String>,
    /// Seconds since 1970 when it was closed.
    pub(crate) last_used: u64,
}

impl ClosedName {
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn agent(&self) -> Option<&str> {
        self.agent.as_deref()
    }
    pub fn last_used(&self) -> u64 {
        self.last_used
    }
}
