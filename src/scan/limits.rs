//! The scan limits as the scans see them: settings for a root, on demand.

use std::env;
use std::fmt;
use std::path::Path;

use super::effective::Effective;
use super::state::{ScanHandle, ScanState};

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
