//! Builder helpers for git changes tree nodes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use git2::{Delta, Repository};
use txv_core::cell::Color;

use crate::app_palette::app_palette;
use crate::git_repo::repo_key;
use crate::git_status::{collect_git_status, FileStatus};

use super::change_node::ChangeNode;

/// Changed files of every repository, grouped by status. A repository with
/// a baseline lists what changed between that commit and HEAD; one without
/// lists its working tree changes. Labels are relative to `root`.
pub(crate) fn collect_statuses(
    root: &Path,
    git_roots: &[PathBuf],
    bases: &HashMap<PathBuf, String>,
) -> HashMap<FileStatus, Vec<(String, PathBuf)>> {
    let mut by_status: HashMap<FileStatus, Vec<(String, PathBuf)>> = HashMap::new();
    // Compare repositories by key, however the baseline map spelled them.
    let bases: HashMap<PathBuf, &String> = bases.iter().map(|(repo, base)| (repo_key(repo), base)).collect();
    for git_root in git_roots {
        for (rel_path, status) in repo_changes(git_root, bases.get(&repo_key(git_root)).copied()) {
            let abs_path = git_root.join(&rel_path);
            let label = abs_path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or(rel_path);
            by_status.entry(status).or_default().push((label, abs_path));
        }
    }
    by_status
}

fn repo_changes(git_root: &Path, base: Option<&String>) -> Vec<(String, FileStatus)> {
    match base {
        Some(base) => match Repository::discover(git_root) {
            Ok(repo) => diff_tree_files(&repo, base),
            Err(e) => {
                log::warn!("git: {}: {e}", git_root.display());
                Vec::new()
            }
        },
        None => collect_git_status(git_root)
            .into_iter()
            .filter(|(_, s)| *s != FileStatus::Clean && *s != FileStatus::Ignored)
            .collect(),
    }
}

/// Get list of changed files between a base ref and HEAD.
fn diff_tree_files(repo: &Repository, base_ref: &str) -> Vec<(String, FileStatus)> {
    let Ok(base_obj) = repo.revparse_single(base_ref) else {
        return Vec::new();
    };
    let Ok(base_commit) = base_obj.peel_to_commit() else {
        return Vec::new();
    };
    let Ok(base_tree) = base_commit.tree() else {
        return Vec::new();
    };
    let head_tree = repo
        .head()
        .ok()
        .and_then(|h| h.peel_to_commit().ok())
        .and_then(|c| c.tree().ok());
    let Ok(diff) = repo.diff_tree_to_tree(Some(&base_tree), head_tree.as_ref(), None) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for delta in diff.deltas() {
        let path = delta
            .new_file()
            .path()
            .or_else(|| delta.old_file().path())
            .map(|p| p.to_string_lossy().to_string());
        let Some(path) = path else {
            continue;
        };
        let status = match delta.status() {
            Delta::Added | Delta::Copied => FileStatus::Added,
            Delta::Deleted => FileStatus::Modified, // show as modified (file was removed)
            _ => FileStatus::Modified,
        };
        result.push((path, status));
    }
    result
}

pub(crate) fn build_category_nodes(
    nodes: &mut Vec<ChangeNode>,
    by_status: &HashMap<FileStatus, Vec<(String, PathBuf)>>,
    cat_depth: usize,
    file_depth: usize,
    root: &Path,
) {
    let app = app_palette();
    let categories = [
        (FileStatus::Conflict, "Conflicts", app.git().conflict().fg()),
        (FileStatus::Modified, "Modified", app.git().modified().fg()),
        (FileStatus::Added, "Added", app.git().added().fg()),
        (FileStatus::Untracked, "Untracked", app.git().untracked().fg()),
    ];
    let root_str = root.to_string_lossy();
    for (status, name, color) in &categories {
        let Some(files) = by_status.get(status) else {
            continue;
        };
        if files.is_empty() {
            continue;
        }
        let label = format!("{name} ({})", files.len());
        nodes.push(ChangeNode {
            label,
            depth: cat_depth,
            expandable: true,
            expanded: true,
            file_path: None,
            color: *color,
            status: None,
            key: Some(format!("{root_str}:{name}")),
        });
        push_file_nodes(nodes, files, file_depth, *color, *status);
    }
}

fn push_file_nodes(
    nodes: &mut Vec<ChangeNode>,
    files: &[(String, PathBuf)],
    depth: usize,
    color: Color,
    status: FileStatus,
) {
    let mut sorted = files.to_vec();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (rel, abs) in sorted {
        nodes.push(ChangeNode {
            label: rel,
            depth,
            expandable: false,
            expanded: false,
            file_path: Some(abs),
            color,
            status: Some(status),
            key: None,
        });
    }
}
