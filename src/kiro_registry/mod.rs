//! KiroTabRegistry — every Kiro tab by name: the open ones and a history of
//! closed ones that can be reopened (`M-x kiro --name NAME`).

mod history;
mod state;

pub use history::Renamed;

use std::collections::BTreeMap;
use std::mem;
use std::sync::{Arc, Mutex};

use txv_widgets::TabLabel;

use crate::kiro_named_tab::NamedTab;
use crate::kiro_session::{new_tab_id, now_secs, KiroSession};

/// The kind of a Kiro tab's label (`Kiro` `NAME`).
pub const KIRO_KIND: &str = "Kiro";

/// The kind of a Claude Code tab's label (`Claude` `NAME`).
pub const CLAUDE_KIND: &str = "Claude";

/// True for the label of any agent tab (Kiro or Claude Code).
pub fn is_agent_label(label: &TabLabel) -> bool {
    label.is_kind(KIRO_KIND) || label.is_kind(CLAUDE_KIND)
}

/// Named tabs (open and closed) for completion, newest first; shared with the completer.
pub type NamedTabs = Arc<Mutex<Vec<NamedTab>>>;

/// Registry of Kiro tabs keyed by name. Open entries have a tab in the tools
/// panel; closed entries keep their session so the name can resume it.
#[derive(Debug)]
pub struct KiroTabRegistry {
    /// The kind of this registry's tab labels (`Kiro`, `Claude`).
    kind: &'static str,
    entries: BTreeMap<String, KiroSession>,
    /// Something changed that `.kairn.state` should hold.
    dirty: bool,
    named_tabs: NamedTabs,
}

impl Default for KiroTabRegistry {
    fn default() -> Self {
        Self::with_kind(KIRO_KIND)
    }
}

impl KiroTabRegistry {
    /// An empty registry whose tab titles start with `prefix`.
    pub fn with_kind(kind: &'static str) -> Self {
        Self {
            kind,
            entries: BTreeMap::new(),
            dirty: false,
            named_tabs: NamedTabs::default(),
        }
    }

    /// The name in `label`, `None` for a label of another kind of tab.
    pub fn name_in<'a>(&self, label: &'a TabLabel) -> Option<&'a str> {
        label.name().filter(|_| label.is_kind(self.kind))
    }

    /// The tab label for `name`.
    pub fn label_of_name(&self, name: &str) -> TabLabel {
        TabLabel::named(self.kind, name)
    }

    /// True when `label` belongs to this registry's kind of tab.
    pub fn owns_label(&self, label: &TabLabel) -> bool {
        label.is_kind(self.kind)
    }

    /// Any entry, open or closed.
    pub fn entry(&self, name: &str) -> Option<&KiroSession> {
        self.entries.get(name)
    }

    fn open_entry(&self, label: &TabLabel) -> Option<&KiroSession> {
        self.name_in(label).and_then(|n| self.entries.get(n)).filter(|e| e.open)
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

    /// Open a fresh entry for the tab labelled `label`; returns its tab id.
    pub fn register(&mut self, label: &TabLabel) -> String {
        let name = self.name_in(label).unwrap_or(label.kind()).to_string();
        self.open(&name, None, None, None)
    }

    fn next_order(&self) -> usize {
        let open = self.entries.values().filter(|e| e.open);
        open.map(|e| e.order + 1).max().unwrap_or(0)
    }

    /// True when an open tab has this label.
    pub fn contains(&self, label: &TabLabel) -> bool {
        self.open_entry(label).is_some()
    }

    /// Number of open Kiro tabs.
    pub fn count(&self) -> usize {
        self.entries.values().filter(|e| e.open).count()
    }

    /// The stable id of the open tab labelled `label`.
    pub fn tab_id_of(&self, label: &TabLabel) -> Option<&str> {
        self.open_entry(label).map(|e| e.tab_id.as_str())
    }

    /// The current label of open tab `tab_id`.
    pub fn label_of(&self, tab_id: &str) -> Option<TabLabel> {
        self.by_tab(tab_id)
            .filter(|(_, e)| e.open)
            .map(|(n, _)| self.label_of_name(n))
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
