//! One Kiro tab in the registry, open or closed.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

/// One Kiro tab, open or in the history of closed tabs. Keyed by name.
#[derive(Debug, Clone)]
pub struct KiroSession {
    /// Never changes while the entry lives; the name can (rename).
    pub(crate) tab_id: String,
    pub(crate) session_id: Option<String>,
    /// The `--agent=` the tab runs, so a restored or reopened tab runs the same agent.
    pub(crate) agent: Option<String>,
    pub(crate) open: bool,
    /// Position among the open tabs (opening order).
    pub(crate) order: usize,
    /// Seconds since 1970 when the tab was last opened or closed.
    pub(crate) last_used: u64,
}

impl KiroSession {
    pub fn is_open(&self) -> bool {
        self.open
    }
    pub fn session_id(&self) -> Option<&str> {
        self.session_id.as_deref()
    }
    pub fn agent(&self) -> Option<&str> {
        self.agent.as_deref()
    }
}

/// Seconds since 1970 (0 for a clock before that).
pub fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// A fresh tab id: time plus a counter, so two tabs never share one.
pub fn new_tab_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    // A clock before 1970 only makes ids start from zero.
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("t{nanos:x}{n:x}")
}
