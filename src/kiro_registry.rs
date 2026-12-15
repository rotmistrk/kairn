//! KiroTabRegistry — tracks kiro tab metadata for session persistence.

use std::mem;

use crate::kiro_session::{new_tab_id, KiroSession};
use crate::session::schema::KiroSessionState;

/// Registry of active kiro tabs in tab order. Each tab has a stable id; the
/// title (e.g. "Kiro:0") changes on rename.
#[derive(Debug, Default)]
pub struct KiroTabRegistry {
    sessions: Vec<KiroSession>,
    /// Something changed that `.kairn.state` should hold.
    dirty: bool,
}

impl KiroTabRegistry {
    /// Register a new tab; returns its tab id.
    pub fn register(&mut self, title: &str) -> String {
        self.register_restored(title, None, None, None)
    }

    /// Register a tab that may already have a session and an id (restore).
    /// A missing tab id gets a fresh one. Returns the tab id.
    pub fn register_restored(
        &mut self,
        title: &str,
        session_id: Option<&str>,
        tab_id: Option<&str>,
        agent: Option<&str>,
    ) -> String {
        self.remove(title);
        self.dirty = true;
        let tab_id = tab_id.map_or_else(new_tab_id, str::to_string);
        self.sessions.push(KiroSession {
            tab_id: tab_id.clone(),
            display_name: title.to_string(),
            session_id: session_id.map(str::to_string),
            agent: agent.map(str::to_string),
        });
        tab_id
    }

    pub fn remove(&mut self, title: &str) {
        let before = self.sessions.len();
        self.sessions.retain(|s| s.display_name != title);
        self.dirty |= self.sessions.len() != before;
    }

    pub fn rename(&mut self, old: &str, new: &str) {
        if let Some(s) = self.sessions.iter_mut().find(|s| s.display_name == old) {
            s.display_name = new.to_string();
            self.dirty = true;
        }
    }

    pub fn contains(&self, title: &str) -> bool {
        self.sessions.iter().any(|s| s.display_name == title)
    }

    pub fn count(&self) -> usize {
        self.sessions.len()
    }

    /// The stable id of the tab titled `title`.
    pub fn tab_id_of(&self, title: &str) -> Option<&str> {
        self.sessions
            .iter()
            .find(|s| s.display_name == title)
            .map(|s| s.tab_id.as_str())
    }

    /// The current title of tab `tab_id`.
    pub fn title_of(&self, tab_id: &str) -> Option<&str> {
        self.sessions
            .iter()
            .find(|s| s.tab_id == tab_id)
            .map(|s| s.display_name.as_str())
    }

    pub fn session_of(&self, tab_id: &str) -> Option<&str> {
        self.sessions
            .iter()
            .find(|s| s.tab_id == tab_id)
            .and_then(|s| s.session_id.as_deref())
    }

    /// Remember the Kiro session of tab `tab_id`. True when that changed
    /// something (unknown tab or same id: false).
    pub fn bind_session(&mut self, tab_id: &str, session_id: &str) -> bool {
        match self.sessions.iter_mut().find(|s| s.tab_id == tab_id) {
            Some(s) if s.session_id.as_deref() != Some(session_id) => {
                s.session_id = Some(session_id.to_string());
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

    /// The agent the tab was started with.
    pub fn agent_of(&self, tab_id: &str) -> Option<&str> {
        self.sessions
            .iter()
            .find(|s| s.tab_id == tab_id)
            .and_then(|s| s.agent.as_deref())
    }

    pub fn to_state(&self) -> Vec<KiroSessionState> {
        self.sessions
            .iter()
            .map(|s| {
                KiroSessionState::new(
                    &s.display_name,
                    s.session_id.as_deref(),
                    Some(&s.tab_id),
                    s.agent.as_deref(),
                )
            })
            .collect()
    }

    pub fn from_state(states: &[KiroSessionState]) -> Self {
        let mut registry = Self::default();
        for s in states {
            registry.register_restored(s.name(), s.session_id(), s.tab_id(), s.agent());
        }
        registry
    }
}

#[cfg(test)]
#[path = "kiro_registry_tests.rs"]
mod tests;
