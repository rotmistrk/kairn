//! Git log — async commit history loading via git2 Revwalk.
//!
//! A `LogRequest` says what to show; the log covers every repository the
//! workspace roots hold (or one, or one file's history), newest first,
//! `limit` commits at a time.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::thread::Builder;

use txv_core::cell::Color;

use crate::git_log_request::LogRequest;
use crate::git_log_walk::{walk_repo, RepoWalk};
use crate::git_repo::{discover_git_roots, repo_for_file, repo_key};

/// A single commit entry for display.
#[derive(Debug, Clone)]
pub struct CommitEntry {
    pub(crate) hash: String,
    pub(crate) summary: String,
    pub(crate) author: String,
    pub(crate) time_secs: i64,
    pub(crate) decorations: Vec<String>,
    /// Working tree of the repository the commit belongs to.
    pub(crate) root: PathBuf,
    pub(crate) root_color: Color,
}

/// State of the log loading.
#[derive(Debug, Clone)]
pub enum LogState {
    Loading,
    /// Commits newest first; `more` when older ones exist beyond the limit.
    Ready {
        entries: Vec<CommitEntry>,
        more: bool,
    },
    Error(String),
}

/// Shared log result, written by background thread.
pub type SharedLog = Arc<Mutex<LogState>>;

/// Load the log for `request` on a worker thread.
pub fn log_async(request: &LogRequest) -> SharedLog {
    let state: SharedLog = Arc::new(Mutex::new(LogState::Loading));
    let worker_state = Arc::clone(&state);
    let request = request.clone();
    let spawned = Builder::new().name("git-log".to_string()).spawn(move || {
        let result = compute_log(&request);
        if let Ok(mut guard) = worker_state.lock() {
            *guard = result;
        }
    });
    if let Err(e) = spawned {
        if let Ok(mut guard) = state.lock() {
            *guard = LogState::Error(format!("cannot start git log thread: {e}"));
        }
    }
    state
}

fn compute_log(request: &LogRequest) -> LogState {
    if let Some(file) = request.file() {
        return file_log(request, file);
    }
    let repos = selected_repos(request);
    if repos.is_empty() {
        return LogState::Error("No git repository in the workspace".to_string());
    }
    let mut entries = Vec::new();
    let mut more = false;
    for (repo, color) in &repos {
        let walk = RepoWalk {
            repo_dir: repo,
            branch: request.branch(),
            file: None,
            color: *color,
            limit: request.limit(),
        };
        match walk_repo(&walk) {
            Ok((found, has_more)) => {
                entries.extend(found);
                more |= has_more;
            }
            Err(e) if repos.len() == 1 => return LogState::Error(e),
            Err(e) => log::warn!("git log for {}: {e}", repo.display()),
        }
    }
    // Stable: equal times keep each repository's (topological) order.
    entries.sort_by(|a, b| b.time_secs.cmp(&a.time_secs));
    more |= entries.len() > request.limit();
    entries.truncate(request.limit());
    LogState::Ready { entries, more }
}

/// Repositories to walk, each in the color of the workspace root it is under.
fn selected_repos(request: &LogRequest) -> Vec<(PathBuf, Color)> {
    let all = request.roots().iter().flat_map(|(root, color)| {
        let limits = request.scan_limits().for_root(root);
        discover_git_roots(root, &limits)
            .into_iter()
            .map(move |repo| (repo, *color))
    });
    match request.repo().map(repo_key) {
        Some(only) => all.filter(|(repo, _)| repo_key(repo) == only).collect(),
        None => all.collect(),
    }
}

/// History of one file (`:log %`), from the repository that contains it.
fn file_log(request: &LogRequest, file: &Path) -> LogState {
    let (repo, rel) = match repo_for_file(file) {
        Ok(found) => found,
        Err(e) => return LogState::Error(e),
    };
    let Some(workdir) = repo.workdir().map(repo_key) else {
        return LogState::Error(format!("{}: bare repository", file.display()));
    };
    let walk = RepoWalk {
        repo_dir: &workdir,
        branch: request.branch(),
        file: Some(&rel),
        color: color_for(request.roots(), file),
        limit: request.limit(),
    };
    match walk_repo(&walk) {
        Ok((entries, more)) => LogState::Ready { entries, more },
        Err(e) => LogState::Error(e),
    }
}

/// Badge color of the innermost workspace root holding `path`.
fn color_for(roots: &[(PathBuf, Color)], path: &Path) -> Color {
    roots
        .iter()
        .filter(|(root, _)| path.starts_with(root))
        .max_by_key(|(root, _)| root.as_os_str().len())
        .or(roots.first())
        .map(|(_, color)| *color)
        .unwrap_or_default()
}
