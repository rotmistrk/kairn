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

/// What a full tools panel does with its oldest Kiro tab (`kiro.evict`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum KiroEvict {
    /// Ask before closing it, like any running terminal.
    #[default]
    Ask,
    /// Close it without asking: it can be reopened by name.
    Close,
}

impl KiroEvict {
    /// Parse the value of `set kiro.evict`.
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "ask" => Some(Self::Ask),
            "close" => Some(Self::Close),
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
    /// Closed tabs kept for reopening by name (`kiro.history`).
    pub(crate) history: usize,
    /// What a full tools panel does with its oldest Kiro tab.
    pub(crate) evict: KiroEvict,
    /// Restored tabs start Kiro when first used (`kiro.lazy-restore`).
    pub(crate) lazy_restore: bool,
    /// Kiro tabs show their state as a word after the badge (`kiro.tab-status word`).
    pub(crate) tab_status_words: bool,
    /// Tell Kiro, with each prompt, which file and line the user is at (`kiro.context`).
    pub(crate) context: bool,
}

impl KiroLaunchSettings {
    pub fn cmd(&self) -> &[String] {
        &self.cmd
    }

    pub fn restore(&self) -> KiroRestore {
        self.restore
    }

    pub fn history(&self) -> usize {
        self.history
    }

    pub fn set_history(&mut self, keep: usize) {
        self.history = keep;
    }

    pub fn evict(&self) -> KiroEvict {
        self.evict
    }

    pub fn set_evict(&mut self, evict: KiroEvict) {
        self.evict = evict;
    }

    pub fn lazy_restore(&self) -> bool {
        self.lazy_restore
    }

    pub fn set_lazy_restore(&mut self, lazy: bool) {
        self.lazy_restore = lazy;
    }

    pub fn tab_status_words(&self) -> bool {
        self.tab_status_words
    }

    pub fn set_tab_status_words(&mut self, words: bool) {
        self.tab_status_words = words;
    }

    pub fn context(&self) -> bool {
        self.context
    }

    pub fn set_context(&mut self, on: bool) {
        self.context = on;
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
            history: 50,
            evict: KiroEvict::default(),
            lazy_restore: true,
            tab_status_words: true,
            context: false,
        }
    }
}

#[cfg(test)]
#[path = "kiro_settings_tests.rs"]
mod tests;
