//! Finding git repositories.
//!
//! A file belongs to the repository that contains it, whatever the workspace
//! root is. A workspace root covers the repository it is inside of (if any)
//! and every repository below it, down to the root's `repos-depth` scan
//! limit (3 by default, 2 in `~`, 0 in `/`) and not inside its `ignore`
//! entries: a root like `~/workplace` holding `kairn/` and `txv-rs/` covers both.

use std::path::{Path, PathBuf};

use git2::Repository;
use ignore::WalkBuilder;

use crate::scan::budget::Budget;
use crate::scan::effective::Effective;
use crate::scan::limits::ScanLimits;
use crate::scan::walk::is_ignored_below;

/// The repository containing `path`, and `path` relative to its working tree.
pub(crate) fn repo_for_file(path: &Path) -> Result<(Repository, PathBuf), String> {
    let dir = path.parent().unwrap_or(path);
    let repo = Repository::discover(dir).map_err(|e| format!("{} is not in a git repository: {e}", path.display()))?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| format!("{}: bare repository", path.display()))?;
    let workdir = workdir.to_path_buf();
    let rel =
        relative_to(&workdir, path).ok_or_else(|| format!("{} is outside {}", path.display(), workdir.display()))?;
    Ok((repo, rel))
}

/// `path` relative to `base`, comparing canonical forms when the spellings
/// differ (symlinks, /var vs /private/var).
fn relative_to(base: &Path, path: &Path) -> Option<PathBuf> {
    if let Ok(rel) = path.strip_prefix(base) {
        return Some(rel.to_path_buf());
    }
    let base = base.canonicalize().ok()?;
    let parent = path.parent()?;
    let parent = parent.canonicalize().ok()?;
    let full = parent.join(path.file_name()?);
    full.strip_prefix(&base).ok().map(Path::to_path_buf)
}

/// A repository's key in per-repository maps: its working tree path in one
/// spelling, whatever form it was given in (symlinks, /var vs /private/var,
/// git2's trailing slash).
pub(crate) fn repo_key(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.components().collect())
}

/// Working trees of the repositories a workspace root covers, sorted.
pub(crate) fn discover_git_roots(root: &Path, limits: &Effective) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Repository::discover(root)
        .ok()
        .and_then(|repo| repo.workdir().map(repo_key))
        .into_iter()
        .collect();
    roots.extend(repos_below(root, limits));
    roots.sort();
    roots.dedup();
    roots
}

/// Directories below `root` (not `root` itself) that hold a `.git`. Hidden,
/// git-ignored and scan-ignored directories (target/, node_modules/,
/// Library/) are not searched.
fn repos_below(root: &Path, limits: &Effective) -> Vec<PathBuf> {
    if limits.repos_depth() == 0 {
        return Vec::new();
    }
    let depth = usize::try_from(limits.repos_depth()).unwrap_or(usize::MAX);
    let base = root.to_path_buf();
    let ignored = limits.clone();
    let mut budget = Budget::new(limits);
    let found = WalkBuilder::new(root)
        .max_depth(Some(depth))
        .hidden(true)
        .git_ignore(true)
        .filter_entry(move |e| {
            e.file_type().is_some_and(|t| t.is_dir()) && !is_ignored_below(&base, e.path(), &ignored)
        })
        .build()
        .filter_map(|entry| match entry {
            Ok(e) => Some(e),
            Err(e) => {
                log::warn!("git: scanning {} for repositories: {e}", root.display());
                None
            }
        })
        .take_while(|_| budget.spend())
        .filter(|e| e.depth() > 0 && e.path().join(".git").exists())
        .map(|e| e.into_path())
        .collect();
    if budget.stopped() {
        log::warn!(
            "git: repository search in {} stopped at its budget ({}); `:scan show`",
            root.display(),
            budget.describe()
        );
    }
    found
}

/// Current branch of the repository holding `path` (a file or directory):
/// the branch name, or the short commit id when HEAD is detached. Reads
/// HEAD through libgit2, so worktrees and submodules (`.git` is a file) work.
pub(crate) fn branch_at(path: &Path) -> Option<String> {
    let dir = if path.is_dir() {
        path
    } else {
        path.parent()?
    };
    let repo = Repository::discover(dir).ok()?;
    let head = repo.find_reference("HEAD").ok()?;
    if let Some(target) = head.symbolic_target() {
        // Also covers a new repository whose branch has no commit yet.
        return Some(target.strip_prefix("refs/heads/").unwrap_or(target).to_string());
    }
    let id = head.target()?;
    Some(id.to_string().chars().take(7).collect())
}

/// Repositories every workspace root covers, without duplicates.
pub(crate) fn workspace_git_roots(roots: &[PathBuf], limits: &ScanLimits) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = roots
        .iter()
        .flat_map(|r| discover_git_roots(r, &limits.for_root(r)))
        .collect();
    all.sort();
    all.dedup();
    all
}

#[cfg(test)]
#[path = "git_repo_tests.rs"]
mod tests;
