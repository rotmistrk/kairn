//! Finding git repositories.
//!
//! A file belongs to the repository that contains it, whatever the workspace
//! root is. A workspace root covers the repository it is inside of (if any)
//! and every repository below it, down to `SCAN_DEPTH` directories: a root
//! like `~/workplace` holding `kairn/` and `txv-rs/` covers both.

use std::path::{Path, PathBuf};

use git2::Repository;
use ignore::WalkBuilder;

/// How many directory levels below a root are searched for repositories.
const SCAN_DEPTH: usize = 3;

/// The repository containing `path`, and `path` relative to its working tree.
pub(crate) fn repo_for_file(path: &Path) -> Result<(Repository, PathBuf), String> {
    let dir = path.parent().unwrap_or(path);
    let repo = Repository::discover(dir).map_err(|e| format!("{} is not in a git repository: {e}", path.display()))?;
    let workdir = repo
        .workdir()
        .ok_or_else(|| format!("{}: bare repository", path.display()))?
        .to_path_buf();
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
    let parent = path.parent()?.canonicalize().ok()?;
    let full = parent.join(path.file_name()?);
    full.strip_prefix(&base).ok().map(Path::to_path_buf)
}

/// Working trees of the repositories a workspace root covers, sorted.
pub(crate) fn discover_git_roots(root: &Path) -> Vec<PathBuf> {
    let mut roots: Vec<PathBuf> = Repository::discover(root)
        .ok()
        .and_then(|repo| repo.workdir().map(Path::to_path_buf))
        .into_iter()
        .collect();
    roots.extend(repos_below(root));
    roots.sort();
    roots.dedup();
    roots
}

/// Directories below `root` (not `root` itself) that hold a `.git`. Hidden
/// and git-ignored directories (target/, node_modules/) are not searched.
fn repos_below(root: &Path) -> Vec<PathBuf> {
    WalkBuilder::new(root)
        .max_depth(Some(SCAN_DEPTH))
        .hidden(true)
        .git_ignore(true)
        .filter_entry(|e| e.file_type().is_some_and(|t| t.is_dir()))
        .build()
        .filter_map(|entry| match entry {
            Ok(e) => Some(e),
            Err(e) => {
                log::warn!("git: scanning {} for repositories: {e}", root.display());
                None
            }
        })
        .filter(|e| e.depth() > 0 && e.path().join(".git").exists())
        .map(|e| e.into_path())
        .collect()
}

/// Repositories every workspace root covers, without duplicates.
pub(crate) fn workspace_git_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = roots.iter().flat_map(|r| discover_git_roots(r)).collect();
    all.sort();
    all.dedup();
    all
}

#[cfg(test)]
#[path = "git_repo_tests.rs"]
mod tests;
