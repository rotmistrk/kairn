//! The scan limits as the scans see them: settings for a root, on demand.

use std::env;
use std::fmt;
use std::path::Path;

use super::effective::Effective;
use super::state::{ScanHandle, ScanState};
use super::warning::limits_note;

/// A cheap, cloneable view of the shared scan config, for background scans.
#[derive(Clone)]
pub struct ScanLimits {
    handle: ScanHandle,
}

impl fmt::Debug for ScanLimits {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ScanLimits")
    }
}

impl Default for ScanLimits {
    /// Only the built-in profiles (views made before the config loads, tests).
    fn default() -> ScanLimits {
        ScanLimits::new(ScanState::shared(&env::var("HOME").unwrap_or_default()))
    }
}

impl ScanLimits {
    pub fn new(handle: ScanHandle) -> ScanLimits {
        ScanLimits { handle }
    }

    /// What the limits change for `root` against the general settings, for
    /// the message ring at startup (`None`: nothing, or `warn off`).
    pub fn startup_note(&self, root: &Path) -> Option<String> {
        let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let path = canonical.to_string_lossy().into_owned();
        let state = self
            .handle
            .lock()
            .map_err(|e| log::error!("scan limits unavailable: {e}"))
            .ok()?;
        let home = state.config().home();
        let shown = if !home.is_empty() && path == home {
            "~"
        } else {
            path.as_str()
        };
        let (eff, _) = state.config().effective(&path);
        limits_note(shown, &eff, &state.config().general())
    }

    /// Settings for `root` (canonicalized when it exists).
    pub fn for_root(&self, root: &Path) -> Effective {
        let canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
        let path = canonical.to_string_lossy();
        let state = match self.handle.lock() {
            Ok(state) => state,
            Err(e) => {
                log::error!("scan limits unavailable, using defaults: {e}");
                return Effective::default();
            }
        };
        let (eff, errors) = state.config().effective(&path);
        for e in errors {
            log::warn!("scan limits for {path}: {e}");
        }
        eff
    }
}
