//! The Git panel's tree nodes, built from every workspace repository's
//! status (each against its own baseline, if any). Used for the panel's
//! first build and by the background refresh (`git_status_async`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::app_palette::{app_palette, AppPalette};
use crate::git_repo::{discover_git_roots, repo_key};
use crate::git_status_params::GitStatusParams;
use crate::views::git_changes::builders::{build_category_nodes, collect_statuses};
use crate::views::git_changes::change_node::ChangeNode;

/// Nodes for the panel; `cancelled` is polled between repositories.
pub(crate) fn compute_git_nodes(params: &GitStatusParams, cancelled: &dyn Fn() -> bool) -> Vec<ChangeNode> {
    let mut nodes = Vec::new();
    if params.roots.len() > 1 {
        compute_multi_root(&mut nodes, params, cancelled);
    } else {
        compute_single_root(&mut nodes, params, cancelled);
    }
    nodes
}

fn compute_single_root(nodes: &mut Vec<ChangeNode>, params: &GitStatusParams, cancelled: &dyn Fn() -> bool) {
    let root = params.roots.first().cloned().unwrap_or_else(|| PathBuf::from("."));
    let git_roots = discover_git_roots(&root, &params.limits.for_root(&root));
    if cancelled() {
        return;
    }
    let by_status = collect_statuses(&root, &git_roots, &params.diff_base);
    if cancelled() {
        return;
    }
    build_category_nodes(nodes, &by_status, 0, 1, &root);
}

fn compute_multi_root(nodes: &mut Vec<ChangeNode>, params: &GitStatusParams, cancelled: &dyn Fn() -> bool) {
    let app = app_palette();
    for (root_idx, root) in params.roots.iter().enumerate() {
        if cancelled() {
            return;
        }
        let git_roots = discover_git_roots(root, &params.limits.for_root(root));
        let by_status = collect_statuses(root, &git_roots, &params.diff_base);
        if cancelled() || by_status.is_empty() {
            continue;
        }
        let header = RootHeader {
            idx: root_idx,
            root,
            bases: bases_of(&git_roots, &params.diff_base),
        };
        push_root_header(nodes, params, &header, &app);
        build_category_nodes(nodes, &by_status, 1, 2, root);
    }
}

/// Baselines of the repositories under one root, for its header.
fn bases_of(git_roots: &[PathBuf], bases: &HashMap<PathBuf, String>) -> Vec<String> {
    let bases: HashMap<PathBuf, &String> = bases.iter().map(|(repo, base)| (repo_key(repo), base)).collect();
    git_roots
        .iter()
        .filter_map(|r| bases.get(&repo_key(r)).map(|b| b.to_string()))
        .collect()
}

/// One workspace root's header row: which root and its repositories' baselines.
struct RootHeader<'a> {
    idx: usize,
    root: &'a Path,
    bases: Vec<String>,
}

fn push_root_header(nodes: &mut Vec<ChangeNode>, params: &GitStatusParams, header: &RootHeader, app: &AppPalette) {
    let root = header.root;
    let mut name = params.root_labels.get(header.idx).cloned().unwrap_or_else(|| {
        root.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| root.to_string_lossy().to_string())
    });
    if !header.bases.is_empty() {
        name.push_str(&format!(" [{}]", header.bases.join(", ")));
    }
    let color = params
        .root_badge_colors
        .get(header.idx)
        .copied()
        .unwrap_or(app.git().modified().fg());
    let expanded = !params.collapsed.contains(&root.to_string_lossy().to_string());
    nodes.push(ChangeNode {
        label: name,
        depth: 0,
        expandable: true,
        expanded,
        file_path: None,
        color,
        status: None,
        key: Some(root.to_string_lossy().to_string()),
    });
}
