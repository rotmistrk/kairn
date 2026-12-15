//! One session from Kiro's own list.

/// One session from `kiro-cli chat --list-sessions`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KiroSessionInfo {
    pub(crate) id: String,
    pub(crate) title: String,
    /// As Kiro prints it (ISO 8601); sorts like the time.
    pub(crate) updated: String,
}

impl KiroSessionInfo {
    pub fn new(id: &str, title: &str, updated: &str) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            updated: updated.to_string(),
        }
    }
    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn title(&self) -> &str {
        &self.title
    }
    pub fn updated(&self) -> &str {
        &self.updated
    }
}
