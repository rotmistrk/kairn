//! LogRequest — what the Log tab shows: which repositories, branch, file,
//! and how many commits.

use std::path::{Path, PathBuf};

use txv_core::cell::Color;

/// Commits shown at first.
pub const FIRST_PAGE: usize = 200;
/// Commits added by each "load more".
pub const MORE_PAGE: usize = 400;

/// A log query. Re-running it with a larger limit loads more.
#[derive(Clone, Debug)]
pub struct LogRequest {
    roots: Vec<(PathBuf, Color)>,
    branch: Option<String>,
    file: Option<PathBuf>,
    repo: Option<PathBuf>,
    limit: usize,
}

impl LogRequest {
    /// Every repository the workspace roots (with their badge colors) cover.
    pub fn new(roots: Vec<(PathBuf, Color)>) -> Self {
        Self {
            roots,
            branch: None,
            file: None,
            repo: None,
            limit: FIRST_PAGE,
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

    /// The same query with the next page of commits.
    pub fn more(&self) -> Self {
        Self {
            limit: self.limit + MORE_PAGE,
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

    pub fn limit(&self) -> usize {
        self.limit
    }
}
