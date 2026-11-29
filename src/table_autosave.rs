//! TableAutosave — how long each table or tree tab has been unsaved, so
//! the tick handler knows when to write it.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Per-file clock of unsaved changes.
#[derive(Debug, Default)]
pub struct TableAutosave {
    unsaved_since: HashMap<PathBuf, Instant>,
    failed: HashSet<PathBuf>,
}

impl TableAutosave {
    /// True when the file has been unsaved for at least `delay`. A file
    /// without unsaved changes starts over.
    pub fn is_due(&mut self, file: &Path, unsaved: bool, now: Instant, delay: Duration) -> bool {
        if !unsaved {
            self.unsaved_since.remove(file);
            self.failed.remove(file);
            return false;
        }
        let since = *self.unsaved_since.entry(file.to_path_buf()).or_insert(now);
        now.saturating_duration_since(since) >= delay
    }

    /// The write succeeded: the clock restarts at the next change.
    pub fn saved(&mut self, file: &Path) {
        self.unsaved_since.remove(file);
        self.failed.remove(file);
    }

    /// The write failed: try again after another `delay`. True only the
    /// first time in a row, so the user is told once.
    pub fn failed(&mut self, file: &Path, now: Instant) -> bool {
        self.unsaved_since.insert(file.to_path_buf(), now);
        self.failed.insert(file.to_path_buf())
    }
}

#[cfg(test)]
#[path = "table_autosave_tests.rs"]
mod tests;
