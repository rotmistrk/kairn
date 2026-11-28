//! Walking one repository's history for the Log tab.

use std::collections::HashMap;
use std::path::Path;

use git2::{Oid, Repository, Sort};
use txv_core::cell::Color;

use crate::git_log::CommitEntry;

/// One repository's walk: which history, which file, how many commits.
pub(crate) struct RepoWalk<'a> {
    pub(crate) repo_dir: &'a Path,
    pub(crate) branch: Option<&'a str>,
    /// Only commits touching this path (relative to the working tree).
    pub(crate) file: Option<&'a Path>,
    pub(crate) color: Color,
    pub(crate) limit: usize,
}

/// Up to `limit` commits, newest first, and whether more exist.
pub(crate) fn walk_repo(walk: &RepoWalk) -> Result<(Vec<CommitEntry>, bool), String> {
    let repo = Repository::discover(walk.repo_dir).map_err(|e| format!("Not a git repo: {e}"))?;
    let mut revwalk = repo.revwalk().map_err(|e| format!("Revwalk failed: {e}"))?;
    // TIME alone leaves equal-timestamp commits (scripted commits, rebases)
    // in arbitrary order; TOPOLOGICAL keeps children before parents like `git log`.
    if let Err(e) = revwalk.set_sorting(Sort::TOPOLOGICAL | Sort::TIME) {
        log::warn!("git log: revwalk sorting failed for {}: {e}", walk.repo_dir.display());
    }
    push_start(&repo, &mut revwalk, walk.branch)?;
    let decorations = build_decoration_map(&repo);
    let mut entries = Vec::new();
    for oid in revwalk.filter_map(Result::ok) {
        let Ok(commit) = repo.find_commit(oid) else {
            continue;
        };
        if walk.file.is_some_and(|f| !commit_touches_path(&repo, &commit, f)) {
            continue;
        }
        if entries.len() == walk.limit {
            return Ok((entries, true));
        }
        entries.push(make_entry(&commit, oid, &decorations, walk.repo_dir, walk.color));
    }
    Ok((entries, false))
}

fn make_entry(
    commit: &git2::Commit,
    oid: Oid,
    decorations: &HashMap<Oid, Vec<String>>,
    root: &Path,
    root_color: Color,
) -> CommitEntry {
    let hash = format!("{}", oid)[..7].to_string();
    let summary = commit.summary().unwrap_or("").to_string();
    let author = commit.author().name().unwrap_or("?").to_string();
    let time_secs = commit.time().seconds();
    let decor = decorations.get(&oid).cloned().unwrap_or_default();
    CommitEntry {
        hash,
        summary,
        author,
        time_secs,
        decorations: decor,
        root: root.to_path_buf(),
        root_color,
    }
}

fn push_start(repo: &git2::Repository, revwalk: &mut git2::Revwalk, branch: Option<&str>) -> Result<(), String> {
    match branch {
        Some("--all") => {
            revwalk.push_glob("refs/*").map_err(|e| format!("push_glob: {e}"))?;
        }
        Some(name) => {
            let obj = repo
                .revparse_single(name)
                .map_err(|e| format!("Unknown ref '{name}': {e}"))?;
            revwalk.push(obj.id()).map_err(|e| format!("push: {e}"))?;
        }
        None => {
            revwalk.push_head().map_err(|e| format!("push_head: {e}"))?;
        }
    }
    Ok(())
}

fn build_decoration_map(repo: &git2::Repository) -> HashMap<Oid, Vec<String>> {
    let mut map: HashMap<Oid, Vec<String>> = HashMap::new();
    if let Ok(refs) = repo.references() {
        for r in refs.flatten() {
            if let Some(target) = r.target() {
                let name = r.shorthand().unwrap_or("?").to_string();
                map.entry(target).or_default().push(name);
            }
        }
    }
    if let Ok(head) = repo.head() {
        if let Some(target) = head.target() {
            let branch_name = head.shorthand().unwrap_or("HEAD").to_string();
            let label = format!("HEAD -> {branch_name}");
            map.entry(target).or_default().insert(0, label);
        }
    }
    map
}

fn commit_touches_path(repo: &git2::Repository, commit: &git2::Commit, path: &Path) -> bool {
    let Ok(tree) = commit.tree() else {
        return false;
    };
    if commit.parent_count() == 0 {
        return tree.get_path(path).is_ok();
    }
    for i in 0..commit.parent_count() {
        let Ok(parent) = commit.parent(i) else {
            continue;
        };
        let Ok(parent_tree) = parent.tree() else {
            continue;
        };
        let Ok(diff) = repo.diff_tree_to_tree(Some(&parent_tree), Some(&tree), None) else {
            continue;
        };
        if diff_contains_path(&diff, path) {
            return true;
        }
    }
    false
}

fn diff_contains_path(diff: &git2::Diff, path: &Path) -> bool {
    diff.deltas().any(|delta| delta.new_file().path() == Some(path))
}
