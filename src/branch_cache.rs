//! BranchCache — the git branch shown in the status bar, for the active file.
//!
//! The status bar follows the file tab: it shows the branch of the repository
//! holding the active file (or the project root when no file is active).
//! The context is rebuilt on every tick, so the lookup is cached: it runs
//! again when the file changes, and at most every `RECHECK` otherwise, so a
//! `git checkout` made elsewhere shows up.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::git_repo::branch_at;

/// How long a looked-up branch is trusted for the same file.
const RECHECK: Duration = Duration::from_secs(2);

/// Last branch lookup: for which path, its result, and when.
#[derive(Default)]
pub(crate) struct BranchCache {
    path: Option<PathBuf>,
    branch: String,
    checked: Option<Instant>,
}

impl BranchCache {
    /// Branch of the repository holding `path` ("" outside any repository).
    pub(crate) fn branch_for(&mut self, path: &Path) -> &str {
        let fresh = self.checked.is_some_and(|t| t.elapsed() < RECHECK);
        if !fresh || self.path.as_deref() != Some(path) {
            self.branch = branch_at(path).unwrap_or_default();
            self.path = Some(path.to_path_buf());
            self.checked = Some(Instant::now());
        }
        &self.branch
    }
}
