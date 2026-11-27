//! Build-related state: which results tab holds the latest build, and where
//! next-error / prev-error are in it.
//!
//! The build itself belongs to its results tab (like a grep); the errors are
//! read from that tab, so there is one list, gone when the tab is closed.

/// Latest build/test results tab and the error navigation position.
pub(crate) struct BuildState {
    results_title: Option<String>,
    /// Error last jumped to; None until the first :next-error / :prev-error.
    error_idx: Option<usize>,
}

impl BuildState {
    pub(crate) fn new() -> Self {
        Self {
            results_title: None,
            error_idx: None,
        }
    }

    /// Title of the tools tab showing the latest build or test run.
    pub(crate) fn results_title(&self) -> Option<&str> {
        self.results_title.as_deref()
    }

    /// A new run: its tab becomes the error list, navigation restarts.
    pub(crate) fn start(&mut self, title: &str) {
        self.results_title = Some(title.to_string());
        self.error_idx = None;
    }

    pub(crate) fn error_idx(&self) -> Option<usize> {
        self.error_idx
    }

    pub(crate) fn set_error_idx(&mut self, idx: usize) {
        self.error_idx = Some(idx);
    }
}
