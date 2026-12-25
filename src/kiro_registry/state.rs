//! Saving and loading the registry; reading the old list format.

use std::collections::BTreeMap;

use super::KiroTabRegistry;
use crate::kiro_name::sanitize_name;
use crate::kiro_session::{new_tab_id, KiroSession};
use crate::session::schema::{KiroSessionState, KiroTabState, KiroTabStatus};

/// The old list format saved whole tab titles (`Kiro:review`) as names; only
/// that stored data is read this way, never what a tab shows.
const LEGACY_TITLE_PREFIX: &str = "Kiro:";

impl KiroTabRegistry {
    /// Everything to save, keyed by name.
    pub fn to_state(&self) -> BTreeMap<String, KiroTabState> {
        self.entries
            .iter()
            .map(|(name, e)| {
                let state = KiroTabState {
                    state: if e.open {
                        KiroTabStatus::Open
                    } else {
                        KiroTabStatus::Closed
                    },
                    session_id: e.session_id.clone(),
                    agent: e.agent.clone(),
                    tab_id: Some(e.tab_id.clone()),
                    order: e.open.then_some(e.order),
                    last_used: e.last_used,
                };
                (name.clone(), state)
            })
            .collect()
    }

    /// Replace the entries with saved ones. `tabs` is the current format;
    /// when it is empty, `legacy` (the old list of open tabs) is read instead.
    /// Names that are not valid any more are cleaned up; duplicates are dropped.
    pub fn load(&mut self, tabs: &BTreeMap<String, KiroTabState>, legacy: &[KiroSessionState]) {
        self.entries.clear();
        if tabs.is_empty() {
            self.load_legacy(legacy);
        } else {
            for (i, (name, saved)) in tabs.iter().enumerate() {
                self.insert_saved(name, saved, i);
            }
        }
        self.dirty = false;
        self.publish_names();
    }

    fn insert_saved(&mut self, name: &str, saved: &KiroTabState, index: usize) {
        let Ok(name) = sanitize_name(name) else {
            log::warn!("kiro tabs: dropping a saved tab without a usable name ({name:?})");
            return;
        };
        let entry = KiroSession {
            tab_id: saved.tab_id().map_or_else(new_tab_id, str::to_string),
            session_id: saved.session_id().map(str::to_string),
            agent: saved.agent().map(str::to_string),
            open: saved.status() == KiroTabStatus::Open,
            order: saved.order().unwrap_or(index),
            last_used: saved.last_used(),
        };
        self.entries_mut().entry(name.into_name()).or_insert(entry);
    }

    fn load_legacy(&mut self, legacy: &[KiroSessionState]) {
        for (i, old) in legacy.iter().enumerate() {
            let raw = old.name().strip_prefix(LEGACY_TITLE_PREFIX).unwrap_or(old.name());
            let saved = KiroTabState {
                state: KiroTabStatus::Open,
                session_id: old.session_id().map(str::to_string),
                agent: old.agent().map(str::to_string),
                tab_id: old.tab_id().map(str::to_string),
                order: Some(i),
                last_used: 0,
            };
            self.insert_saved(raw, &saved, i);
        }
    }

    /// A registry loaded from saved state (tests, tools).
    pub fn from_state(tabs: &BTreeMap<String, KiroTabState>, legacy: &[KiroSessionState]) -> Self {
        let mut registry = Self::default();
        registry.load(tabs, legacy);
        registry
    }
}
