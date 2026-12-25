//! Closing, renaming and naming Kiro tabs; the history of closed ones.

use std::collections::BTreeMap;

use txv_widgets::TabLabel;

use super::KiroTabRegistry;
use crate::kiro_named_tab::NamedTab;
use crate::kiro_session::{now_secs, KiroSession};

/// What a rename did.
#[derive(Debug, PartialEq, Eq)]
pub enum Renamed {
    /// Not a Kiro tab, or no open entry: nothing to do.
    NotKiro,
    Done,
    /// Done; a closed tab of that name was dropped.
    ReplacedClosed,
}

impl KiroTabRegistry {
    /// The tab labelled `label` was closed. With a session it joins the history
    /// (at most `keep` closed tabs, oldest dropped first); without one there is
    /// nothing to reopen, so it is forgotten.
    pub fn close(&mut self, label: &TabLabel, keep: usize) {
        let Some(name) = self.name_in(label) else {
            return;
        };
        let Some(entry) = self.entries.get_mut(name).filter(|e| e.open) else {
            return;
        };
        if entry.session_id.is_some() {
            entry.open = false;
            entry.last_used = now_secs();
        } else {
            self.entries.remove(name);
        }
        self.dirty = true;
        self.trim_history(keep);
    }

    /// Drop the oldest closed tabs until at most `keep` are left.
    pub fn trim_history(&mut self, keep: usize) {
        loop {
            let closed = self.entries.iter().filter(|(_, e)| !e.open);
            if closed.clone().count() <= keep {
                return;
            }
            let oldest = closed
                .min_by_key(|(n, e)| (e.last_used, (*n).clone()))
                .map(|(n, _)| n.clone());
            match oldest {
                Some(name) => {
                    self.entries.remove(&name);
                    self.dirty = true;
                }
                None => return,
            }
        }
    }

    /// Rename open tab `old` to `new`.
    ///
    /// # Errors
    /// A message when another open tab already has the new name.
    pub fn rename(&mut self, old: &TabLabel, new: &TabLabel) -> Result<Renamed, String> {
        let (Some(old), Some(new)) = (self.name_in(old), self.name_in(new)) else {
            return Ok(Renamed::NotKiro);
        };
        if old == new || !self.entries.get(old).is_some_and(|e| e.open) {
            return Ok(Renamed::NotKiro);
        }
        let replaced = match self.entries.get(new) {
            Some(e) if e.open => return Err(format!("a {} tab named {new} is already open", self.kind)),
            Some(_) => Renamed::ReplacedClosed,
            None => Renamed::Done,
        };
        if let Some(entry) = self.entries.remove(old) {
            self.entries.insert(new.to_string(), entry);
            self.dirty = true;
        }
        Ok(replaced)
    }

    /// Drop the session of tab `tab_id` (it no longer exists in Kiro).
    pub fn forget_session(&mut self, tab_id: &str) {
        if let Some(e) = self.entries.values_mut().find(|e| e.tab_id == tab_id) {
            e.session_id = None;
            self.dirty = true;
        }
    }

    /// Position of open tab `tab_id` among the open tabs (0 = first).
    pub fn open_index(&self, tab_id: &str) -> usize {
        let Some(order) = self.entries.values().find(|e| e.tab_id == tab_id).map(|e| e.order) else {
            return 0;
        };
        self.entries.values().filter(|e| e.open && e.order < order).count()
    }

    /// True when any tab, open or closed, has a session.
    pub fn any_session(&self) -> bool {
        self.entries.values().any(|e| e.session_id.is_some())
    }

    /// The smallest number not used as a name by an open or a closed tab.
    pub fn next_number(&self) -> String {
        (0..)
            .map(|n: usize| n.to_string())
            .find(|n| !self.entries.contains_key(n))
            .unwrap_or_default()
    }

    /// Visit the open tabs in their order: (name, entry).
    pub fn visit_open(&self, visitor: &mut dyn FnMut(&str, &KiroSession)) {
        let mut open: Vec<(&String, &KiroSession)> = self.entries.iter().filter(|(_, e)| e.open).collect();
        open.sort_by_key(|(n, e)| (e.order, (*n).clone()));
        for (name, entry) in open {
            visitor(name, entry);
        }
    }

    /// Refresh the tab list the completer reads (newest first).
    pub fn publish_names(&self) {
        let mut list: Vec<NamedTab> = self
            .entries
            .iter()
            .map(|(n, e)| NamedTab {
                name: n.clone(),
                agent: e.agent.clone(),
                last_used: e.last_used,
                open: e.open,
                session_id: e.session_id.clone(),
            })
            .collect();
        list.sort_by(|a, b| b.last_used.cmp(&a.last_used).then_with(|| a.name.cmp(&b.name)));
        match self.named_tabs.lock() {
            Ok(mut guard) => *guard = list,
            Err(e) => log::error!("kiro named tabs: lock poisoned: {e}"),
        }
    }

    /// The name of the tab (open or closed) that has session `session_id`.
    pub fn name_of_session(&self, session_id: &str) -> Option<&str> {
        self.entries
            .iter()
            .find(|(_, e)| e.session_id.as_deref() == Some(session_id))
            .map(|(n, _)| n.as_str())
    }

    pub(super) fn entries_mut(&mut self) -> &mut BTreeMap<String, KiroSession> {
        &mut self.entries
    }
}
