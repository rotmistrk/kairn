//! Metadata for a single kiro tab.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// Metadata for a single kiro tab.
#[derive(Debug, Clone)]
pub struct KiroSession {
    /// Never changes; the title does (rename).
    pub(crate) tab_id: String,
    pub(crate) display_name: String,
    pub(crate) session_id: Option<String>,
    /// The `--agent=` the tab runs, so a restored tab runs the same agent.
    pub(crate) agent: Option<String>,
}

/// A fresh tab id: time plus a counter, so two tabs never share one.
pub fn new_tab_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // A clock before 1970 only makes ids start from zero.
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("t{nanos:x}{n:x}")
}
