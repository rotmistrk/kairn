//! `StatusLayout` — what the status bar shows of the key bindings.

use std::time::Duration;

use txv_core::prelude::KeyEvent;

use super::status_entry::StatusEntry;
use super::verbosity::Verbosity;

/// The entries (`statusbar show`), how the labels shorten and how an
/// opened menu pages.
#[derive(Clone, Debug, Default)]
pub struct StatusLayout {
    entries: Vec<StatusEntry>,
    paging_key: Option<KeyEvent>,
    paging_every: Option<Duration>,
    verbosity: Verbosity,
}

impl StatusLayout {
    pub fn new(entries: Vec<StatusEntry>) -> Self {
        Self {
            entries,
            ..Self::default()
        }
    }

    pub fn entries(&self) -> &[StatusEntry] {
        &self.entries
    }

    /// Show `entry`; an entry of the same name is replaced in place.
    pub fn show(&mut self, entry: StatusEntry) {
        match self.entries.iter_mut().find(|e| e.name() == entry.name()) {
            Some(slot) => *slot = entry,
            None => self.entries.push(entry),
        }
    }

    /// Stop showing `name`; false when it was not shown.
    pub fn hide(&mut self, name: &str) -> bool {
        let before = self.entries.len();
        self.entries.retain(|e| e.name() != name);
        self.entries.len() != before
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn paging_key(&self) -> Option<KeyEvent> {
        self.paging_key
    }

    pub fn paging_every(&self) -> Option<Duration> {
        self.paging_every
    }

    /// `statusbar paging -key K -every D`, or off (both None).
    pub fn set_paging(&mut self, key: Option<KeyEvent>, every: Option<Duration>) {
        self.paging_key = key;
        self.paging_every = every;
    }

    /// `statusbar verbosity`.
    pub fn verbosity(&self) -> Verbosity {
        self.verbosity
    }

    pub fn set_verbosity(&mut self, verbosity: Verbosity) {
        self.verbosity = verbosity;
    }
}
