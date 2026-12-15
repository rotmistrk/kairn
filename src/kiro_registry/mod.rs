//! KiroTabRegistry — every Kiro tab by name: the open ones and a history of
//! closed ones that can be reopened (`M-x kiro --name NAME`).

mod history;
mod state;

pub use history::Renamed;

use std::collections::BTreeMap;
use std::mem;
use std::sync::{Arc, Mutex};

use crate::kiro_closed_name::ClosedName;
use crate::kiro_session::{new_tab_id, now_secs, KiroSession};

/// Kiro tab titles are `Kiro:NAME`.
pub const TITLE_PREFIX: &str = "Kiro:";

/// Closed tabs for completion, newest first; shared with the completer.
pub type ClosedNames = Arc<Mutex<Vec<ClosedName>>>;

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
#[derive(Debug, Default)]
pub struct KiroTabRegistry {
    entries: BTreeMap<String, KiroSession>,
    /// Something changed that `.kairn.state` should hold.
    dirty: bool,
    closed_names: ClosedNames,
}

impl KiroTabRegistry {
    /// Any entry, open or closed.
    pub fn entry(&self, name: &str) -> Option<&KiroSession> {
        self.entries.get(name)
    }

    fn open_entry(&self, title: &str) -> Option<&KiroSession> {
        name_of(title).and_then(|n| self.entries.get(n)).filter(|e| e.open)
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
        let name = name_of(title).unwrap_or(title).to_string();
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
        self.by_tab(tab_id).filter(|(_, e)| e.open).map(|(n, _)| title_for(n))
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
    pub fn closed_names(&self) -> ClosedNames {
        Arc::clone(&self.closed_names)
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod tests_history;
