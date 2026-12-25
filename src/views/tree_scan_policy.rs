//! The file tree's entry policy from the scan limits: `ignore` entries are
//! listed but skipped (drawn apart, never loaded on their own), `hide`
//! entries are not listed, and `tree-depth` bounds what filtering loads.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use txv_widgets::{EntryKind, EntryPolicy};

use crate::scan::effective::Effective;
use crate::scan::limits::ScanLimits;

/// Scan limits per tree root, resolved once per root.
pub struct ScanTreePolicy {
    limits: ScanLimits,
    roots: Mutex<HashMap<PathBuf, Effective>>,
}

impl ScanTreePolicy {
    pub fn new(limits: ScanLimits) -> ScanTreePolicy {
        ScanTreePolicy {
            limits,
            roots: Mutex::new(HashMap::new()),
        }
    }

    /// Runs `f` on the settings of `root`.
    fn with_root<T>(&self, root: &Path, f: impl FnOnce(&Effective) -> T) -> T {
        match self.roots.lock() {
            Ok(mut roots) => f(roots
                .entry(root.to_path_buf())
                .or_insert_with(|| self.limits.for_root(root))),
            Err(e) => {
                log::error!("tree scan limits unavailable: {e}");
                f(&Effective::default())
            }
        }
    }
}

impl EntryPolicy for ScanTreePolicy {
    fn kind(&self, root: &Path, path: &Path) -> EntryKind {
        let Ok(rel) = path.strip_prefix(root) else {
            return EntryKind::Shown;
        };
        let rel = rel.to_string_lossy();
        self.with_root(root, |eff| {
            if eff.is_hidden(&rel) {
                EntryKind::Hidden
            } else if eff.is_ignored(&rel) {
                EntryKind::Skipped
            } else {
                EntryKind::Shown
            }
        })
    }

    fn load_depth(&self, root: &Path) -> Option<usize> {
        let depth = self.with_root(root, Effective::tree_depth)?;
        Some(usize::try_from(depth).unwrap_or(usize::MAX))
    }
}
