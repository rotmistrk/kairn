//! Settings for launching kiro-cli sessions.

/// How restored Kiro tabs find their conversation (`kiro.restore`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KiroRestore {
    /// Each tab resumes its own session id (`--resume-id`); a tab without one starts fresh.
    #[default]
    Ids,
    /// The old way: `kiro.resume-first` for the first tab, `kiro.resume-rest` for the others.
    First,
    /// No resume arguments at all.
    None,
}

impl KiroRestore {
    /// Parse the value of `set kiro.restore`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "ids" => Some(Self::Ids),
            "first" => Some(Self::First),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Settings for launching kiro-cli sessions.
#[derive(Debug, Clone)]
pub struct KiroLaunchSettings {
    /// Base command as argv (e.g. ["kiro-cli", "chat", "--tui"]).
    pub(crate) cmd: Vec<String>,
    /// Extra args appended for first restored session (e.g. ["--resume"]).
    pub(crate) resume_first: Vec<String>,
    /// Extra args appended for remaining restored sessions (e.g. ["--resume-picker"]).
    pub(crate) resume_rest: Vec<String>,
    /// How a restored tab finds its conversation.
    pub(crate) restore: KiroRestore,
}

impl KiroLaunchSettings {
    pub fn cmd(&self) -> &[String] {
        &self.cmd
    }

    pub fn restore(&self) -> KiroRestore {
        self.restore
    }

    /// Arguments that make restored tab number `index` (0-based) resume its conversation.
    pub fn restore_args(&self, index: usize, session_id: Option<&str>) -> Vec<String> {
        match (self.restore, session_id) {
            (KiroRestore::Ids, Some(id)) => vec!["--resume-id".to_string(), id.to_string()],
            (KiroRestore::First, _) if index == 0 => self.resume_first.clone(),
            (KiroRestore::First, _) => self.resume_rest.clone(),
            _ => Vec::new(),
        }
    }
}

impl Default for KiroLaunchSettings {
    fn default() -> Self {
        Self {
            cmd: vec!["kiro-cli".into(), "chat".into()],
            resume_first: vec!["--resume".into()],
            resume_rest: vec!["--resume-picker".into()],
            restore: KiroRestore::default(),
        }
    }
}

#[cfg(test)]
#[path = "kiro_settings_tests.rs"]
mod tests;
