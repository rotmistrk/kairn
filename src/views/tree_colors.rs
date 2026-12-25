//! The git colours of the file tree: one background scan at a time.
//!
//! A scan walks every repository the tree's roots cover, which can take a
//! second or more in a big workspace. Requests come every few ticks and
//! after every change, so a scan that is still running must not be joined
//! by more: at most one runs, and a request that arrives meanwhile is kept
//! and served once, when the scan is done.

use std::collections::HashMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use txv_core::cell::Color;

use crate::git_repo::discover_git_roots;
use crate::git_status::{collect_git_status, FileStatus};
use crate::perf::global as perf;
use crate::scan::limits::ScanLimits;

/// The colour of every path with a git status.
pub type Colors = HashMap<PathBuf, Color>;

/// The scan that is running (or not), its result, and a request kept for later.
pub struct ColorJob {
    slot: Arc<Mutex<Option<Colors>>>,
    running: Arc<AtomicBool>,
    again: bool,
    last_start: Option<Instant>,
}

impl Default for ColorJob {
    fn default() -> Self {
        Self::new()
    }
}

impl ColorJob {
    pub fn new() -> Self {
        Self {
            slot: Arc::new(Mutex::new(None)),
            running: Arc::new(AtomicBool::new(false)),
            again: false,
            last_start: None,
        }
    }

    /// Scan `roots` (within their scan limits) in the background; while a
    /// scan runs, remember that another is wanted.
    pub fn request(&mut self, roots: Vec<PathBuf>, limits: ScanLimits, status_color: fn(FileStatus) -> Color) {
        self.request_with(move || scan(&roots, &limits, status_color));
    }

    /// Like [`request`](Self::request) for a periodic poll: nothing when the
    /// last scan started less than `min` ago.
    pub fn request_polled(
        &mut self,
        roots: Vec<PathBuf>,
        limits: ScanLimits,
        status_color: fn(FileStatus) -> Color,
        min: Duration,
    ) {
        if !self.poll_due(min) {
            return;
        }
        self.request(roots, limits, status_color);
    }

    /// Run `scan` in the background unless one runs already (then note the request).
    pub fn request_with(&mut self, scan: impl FnOnce() -> Colors + Send + 'static) {
        if self.running.swap(true, Ordering::AcqRel) {
            self.again = true;
            return;
        }
        self.last_start = Some(Instant::now());
        let (slot, running) = (Arc::clone(&self.slot), Arc::clone(&self.running));
        thread::spawn(move || {
            // A panicking scan must not leave the job "running" for good.
            let result = catch_unwind(AssertUnwindSafe(|| perf().time("file tree git scan", scan)));
            match result {
                Ok(colors) => {
                    if let Ok(mut guard) = slot.lock() {
                        *guard = Some(colors);
                    }
                }
                Err(_) => log::error!("tree colours: the git scan panicked"),
            }
            running.store(false, Ordering::Release);
        });
    }

    /// The finished scan's colours, once.
    pub fn take(&self) -> Option<Colors> {
        self.slot.lock().ok().and_then(|mut guard| guard.take())
    }

    /// True once when a request was kept while a scan ran and that scan is done.
    pub fn rerun_due(&mut self) -> bool {
        if self.again && !self.running.load(Ordering::Acquire) {
            self.again = false;
            return true;
        }
        false
    }

    /// True when no scan started in the last `min`.
    pub fn poll_due(&self, min: Duration) -> bool {
        self.last_start.is_none_or(|t| t.elapsed() >= min)
    }

    /// True while a scan runs.
    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }
}

/// Colours for every repository `roots` cover, by absolute path.
fn scan(roots: &[PathBuf], limits: &ScanLimits, status_color: fn(FileStatus) -> Color) -> Colors {
    let mut colors = Colors::new();
    for root in roots {
        for repo in discover_git_roots(root, &limits.for_root(root)) {
            for (rel, status) in collect_git_status(&repo) {
                colors.insert(repo.join(rel), status_color(status));
            }
        }
    }
    colors
}

#[cfg(test)]
#[path = "tree_colors_tests.rs"]
mod tests;
