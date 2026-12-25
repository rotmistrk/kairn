//! LogRequest — what the Log tab shows: which repositories, branch, file,
//! and how many commits.

use std::path::{Path, PathBuf};

use txv_core::cell::Color;

use crate::git_log_pages::LogPages;
use crate::scan::limits::ScanLimits;

/// A log query. Re-running it with a larger limit loads more.
#[derive(Clone, Debug)]
pub struct LogRequest {
    roots: Vec<(PathBuf, Color)>,
    branch: Option<String>,
    file: Option<PathBuf>,
    repo: Option<PathBuf>,
    pages: LogPages,
    limit: usize,
    scan: ScanLimits,
}

impl LogRequest {
    /// Every repository the workspace roots (with their badge colors) cover,
    /// `pages.first()` commits at first.
    pub fn new(roots: Vec<(PathBuf, Color)>, pages: LogPages) -> Self {
        Self {
            roots,
            branch: None,
            file: None,
            repo: None,
            pages,
            limit: pages.first(),
            scan: ScanLimits::default(),
        }
    }

    /// Start from `branch` (or every ref with `--all`) instead of HEAD.
    pub fn with_branch(self, branch: Option<String>) -> Self {
        Self { branch, ..self }
    }

    /// Only commits touching `file` (absolute), from its repository.
    pub fn with_file(self, file: Option<PathBuf>) -> Self {
        Self { file, ..self }
    }

    /// Only this repository (its working tree); None for all.
    pub fn with_repo(self, repo: Option<PathBuf>) -> Self {
        Self { repo, ..self }
    }

    /// Find repositories within these scan limits.
    pub fn with_scan_limits(self, scan: ScanLimits) -> Self {
        Self { scan, ..self }
    }

    pub fn scan_limits(&self) -> &ScanLimits {
        &self.scan
    }

    /// The same query with the next page of commits.
    pub fn more(&self) -> Self {
        Self {
            limit: self.limit + self.pages.more(),
            ..self.clone()
        }
    }

    pub fn roots(&self) -> &[(PathBuf, Color)] {
        &self.roots
    }

    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    pub fn file(&self) -> Option<&Path> {
        self.file.as_deref()
    }

    pub fn repo(&self) -> Option<&Path> {
        self.repo.as_deref()
    }

    /// Commits each "load more" adds.
    pub fn more_page(&self) -> usize {
        self.pages.more()
    }

    pub fn limit(&self) -> usize {
        self.limit
    }
}
