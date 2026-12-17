//! KiroTabRegistry — every Kiro tab by name: the open ones and a history of
//! closed ones that can be reopened (`M-x kiro --name NAME`).

mod history;
mod state;

pub use history::Renamed;

use std::collections::BTreeMap;
use std::mem;
use std::sync::{Arc, Mutex};

use crate::kiro_named_tab::NamedTab;
use crate::kiro_session::{new_tab_id, now_secs, KiroSession};

/// Kiro tab titles are `Kiro:NAME`.
pub const TITLE_PREFIX: &str = "Kiro:";

/// Claude Code tab titles are `Claude:NAME`.
pub const CLAUDE_PREFIX: &str = "Claude:";

/// True for the title of any agent tab (Kiro or Claude Code).
pub fn is_agent_title(title: &str) -> bool {
    title.starts_with(TITLE_PREFIX) || title.starts_with(CLAUDE_PREFIX)
}

/// Named tabs (open and closed) for completion, newest first; shared with the completer.
pub type NamedTabs = Arc<Mutex<Vec<NamedTab>>>;

/// The name in a Kiro tab title, `None` for any other tab.
pub fn name_of(title: &str) -> Option<&str> {
    title.strip_prefix(TITLE_PREFIX)
}

/// The tab title for a name.
pub fn title_for(name: &str) -> String {
    format!("{TITLE_PREFIX}{name}")
}

/// Registry of Kiro tabs keyed by name. Open entries have a tab in the tools
/// panel; closed entries keep their session so the name can resume it.
#[derive(Debug)]
pub struct KiroTabRegistry {
    /// The part of a tab title before the name (`Kiro:`, `Claude:`).
    prefix: &'static str,
    entries: BTreeMap<String, KiroSession>,
    /// Something changed that `.kairn.state` should hold.
    dirty: bool,
    named_tabs: NamedTabs,
}

impl Default for KiroTabRegistry {
    fn default() -> Self {
        Self::with_prefix(TITLE_PREFIX)
    }
}

impl KiroTabRegistry {
    /// An empty registry whose tab titles start with `prefix`.
    pub fn with_prefix(prefix: &'static str) -> Self {
        Self {
            prefix,
            entries: BTreeMap::new(),
            dirty: false,
            named_tabs: NamedTabs::default(),
        }
    }

    /// The name in `title`, `None` for a title of another kind of tab.
    pub fn name_in<'a>(&self, title: &'a str) -> Option<&'a str> {
        title.strip_prefix(self.prefix)
    }

    /// The tab title for `name`.
    pub fn title_of_name(&self, name: &str) -> String {
        format!("{}{name}", self.prefix)
    }

    /// True when `title` belongs to this registry's kind of tab.
    pub fn owns_title(&self, title: &str) -> bool {
        title.starts_with(self.prefix)
    }

    /// Any entry, open or closed.
    pub fn entry(&self, name: &str) -> Option<&KiroSession> {
        self.entries.get(name)
    }

    fn open_entry(&self, title: &str) -> Option<&KiroSession> {
        self.name_in(title).and_then(|n| self.entries.get(n)).filter(|e| e.open)
    }

    fn by_tab(&self, tab_id: &str) -> Option<(&String, &KiroSession)> {
        self.entries.iter().find(|(_, e)| e.tab_id == tab_id)
    }

    /// Open `name` as a new tab: keeps nothing of an earlier entry of that name.
    /// Returns its tab id.
    pub fn open(&mut self, name: &str, session_id: Option<&str>, tab_id: Option<&str>, agent: Option<&str>) -> String {
        let tab_id = tab_id.map_or_else(new_tab_id, str::to_string);
        let order = self.next_order();
        let entry = KiroSession {
            tab_id: tab_id.clone(),
            session_id: session_id.map(str::to_string),
            agent: agent.map(str::to_string),
            open: true,
            order,
            last_used: now_secs(),
        };
        self.entries.insert(name.to_string(), entry);
        self.dirty = true;
        tab_id
    }

    /// Open a fresh entry for the tab titled `title`; returns its tab id.
    pub fn register(&mut self, title: &str) -> String {
        let name = self.name_in(title).unwrap_or(title).to_string();
        self.open(&name, None, None, None)
    }

    fn next_order(&self) -> usize {
        let open = self.entries.values().filter(|e| e.open);
        open.map(|e| e.order + 1).max().unwrap_or(0)
    }

    /// True when an open tab has this title.
    pub fn contains(&self, title: &str) -> bool {
        self.open_entry(title).is_some()
    }

    /// Number of open Kiro tabs.
    pub fn count(&self) -> usize {
        self.entries.values().filter(|e| e.open).count()
    }

    /// The stable id of the open tab titled `title`.
    pub fn tab_id_of(&self, title: &str) -> Option<&str> {
        self.open_entry(title).map(|e| e.tab_id.as_str())
    }

    /// The current title of open tab `tab_id`.
    pub fn title_of(&self, tab_id: &str) -> Option<String> {
        self.by_tab(tab_id)
            .filter(|(_, e)| e.open)
            .map(|(n, _)| self.title_of_name(n))
    }

    pub fn session_of(&self, tab_id: &str) -> Option<&str> {
        self.by_tab(tab_id).and_then(|(_, e)| e.session_id.as_deref())
    }

    /// The agent the tab was started with.
    pub fn agent_of(&self, tab_id: &str) -> Option<&str> {
        self.by_tab(tab_id).and_then(|(_, e)| e.agent.as_deref())
    }

    /// Remember the Kiro session of open tab `tab_id`. True when that changed
    /// something (unknown tab or same id: false).
    pub fn bind_session(&mut self, tab_id: &str, session_id: &str) -> bool {
        let entry = self.entries.values_mut().find(|e| e.tab_id == tab_id && e.open);
        match entry {
            Some(e) if e.session_id.as_deref() != Some(session_id) => {
                e.session_id = Some(session_id.to_string());
                self.dirty = true;
                true
            }
            _ => false,
        }
    }

    /// True once after something changed; the caller then saves the state.
    pub fn take_dirty(&mut self) -> bool {
        mem::take(&mut self.dirty)
    }

    /// The closed-tab list the completer reads.
    pub fn named_tabs(&self) -> NamedTabs {
        Arc::clone(&self.named_tabs)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_history;
