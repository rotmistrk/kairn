//! DeletedFiles — notices open files that were deleted on disk.
//!
//! A file counts as deleted only when it is missing on two checks in a row:
//! tools that save by replacing (git checkout, many editors) leave it missing
//! for a moment, which must not close its tab. Files never seen on disk (a
//! new buffer not saved yet) are not reported at all.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How often open files are checked; a deletion is confirmed on the second
/// check in a row, so within about two of these.
const CHECK_INTERVAL: Duration = Duration::from_secs(1);

/// Which open files existed, and which were missing at the last check.
#[derive(Default)]
pub(crate) struct DeletedFiles {
    seen: HashSet<PathBuf>,
    missing_once: HashSet<PathBuf>,
    last_check: Option<Instant>,
}

impl DeletedFiles {
    /// Whether a check is due at `now` (real time: the UI's tick counter
    /// advances with every command, not at a steady rate).
    pub(crate) fn due(&mut self, now: Instant) -> bool {
        if self.last_check.is_some_and(|t| now.duration_since(t) < CHECK_INTERVAL) {
            return false;
        }
        self.last_check = Some(now);
        true
    }

    /// Record newly opened files that exist on disk. Cheap: only paths not
    /// seen yet are checked. Call on every tick so a file deleted right
    /// after opening is still recognized as a saved file.
    pub(crate) fn note_open(&mut self, open: &[PathBuf], exists: impl Fn(&Path) -> bool) {
        for path in open {
            if !self.seen.contains(path) && exists(path) {
                self.seen.insert(path.clone());
            }
        }
    }

    /// Check the open files; return the ones that are now confirmed deleted.
    /// Each deletion is reported once.
    pub(crate) fn check(&mut self, open: &[PathBuf], exists: impl Fn(&Path) -> bool) -> Vec<PathBuf> {
        self.seen.retain(|p| open.contains(p));
        self.missing_once.retain(|p| open.contains(p));
        let mut deleted = Vec::new();
        for path in open {
            if exists(path) {
                self.seen.insert(path.clone());
                self.missing_once.remove(path);
            } else if !self.seen.contains(path) {
                continue;
            } else if self.missing_once.remove(path) {
                self.seen.remove(path);
                deleted.push(path.clone());
            } else {
                self.missing_once.insert(path.clone());
            }
        }
        deleted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(names: &[&str]) -> Vec<PathBuf> {
        names.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn missing_twice_in_a_row_is_deleted_once() {
        let mut d = DeletedFiles::default();
        let open = paths(&["/p/a.rs", "/p/b.rs"]);
        assert!(d.check(&open, |_| true).is_empty());
        let gone = |p: &Path| p != Path::new("/p/a.rs");
        assert!(d.check(&open, gone).is_empty(), "first miss is only a suspicion");
        assert_eq!(d.check(&open, gone), paths(&["/p/a.rs"]));
        assert!(d.check(&open, gone).is_empty(), "reported once");
    }

    #[test]
    fn briefly_missing_file_is_not_deleted() {
        let mut d = DeletedFiles::default();
        let open = paths(&["/p/a.rs"]);
        d.check(&open, |_| true);
        d.check(&open, |_| false);
        assert!(d.check(&open, |_| true).is_empty());
        assert!(d.check(&open, |_| false).is_empty(), "suspicion starts over");
    }

    #[test]
    fn never_saved_file_is_not_reported() {
        let mut d = DeletedFiles::default();
        let open = paths(&["/p/new.rs"]);
        for _ in 0..3 {
            assert!(d.check(&open, |_| false).is_empty());
        }
    }

    #[test]
    fn file_deleted_right_after_opening_is_reported() {
        let mut d = DeletedFiles::default();
        let open = paths(&["/p/a.rs"]);
        d.note_open(&open, |_| true);
        assert!(d.check(&open, |_| false).is_empty());
        assert_eq!(d.check(&open, |_| false), open);
    }

    #[test]
    fn closed_tab_is_forgotten() {
        let mut d = DeletedFiles::default();
        d.check(&paths(&["/p/a.rs"]), |_| true);
        d.check(&paths(&["/p/a.rs"]), |_| false);
        d.check(&[], |_| false);
        let reopened = paths(&["/p/a.rs"]);
        assert!(
            d.check(&reopened, |_| false).is_empty(),
            "reopened, never seen on disk since"
        );
    }
}
