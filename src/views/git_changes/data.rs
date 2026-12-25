//! GitChangesData — tree data provider for git changes panel.
//! Groups changed files by status category, optionally per-root.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use txv_core::cell::{Color, Style};
use txv_widgets::tree_view::TreeData;

use crate::git_status::FileStatus;
use crate::git_status_nodes::compute_git_nodes;
use crate::git_status_params::GitStatusParams;
use crate::scan::limits::ScanLimits;

use super::change_node::ChangeNode;

/// Data provider for the git changes tree.
pub struct GitChangesData {
    nodes: Vec<ChangeNode>,
    visible: Vec<usize>,
    /// Badge colors for root header nodes (only in multi-root mode).
    root_badge_colors: Vec<Color>,
    /// Disambiguated display labels for root headers.
    root_labels: Vec<String>,
    /// Git diff base commits per root. When set, shows diff vs these commits.
    diff_base: HashMap<PathBuf, String>,
    /// How far repository discovery goes (the `scan` command's settings).
    limits: ScanLimits,
}

impl GitChangesData {
    pub fn new(root: &Path) -> Self {
        let mut data = Self {
            nodes: Vec::new(),
            visible: Vec::new(),
            root_badge_colors: Vec::new(),
            root_labels: Vec::new(),
            diff_base: HashMap::new(),
            limits: ScanLimits::default(),
        };
        data.rebuild(root);
        data
    }

    /// Rebuild the tree from current git status.
    pub fn rebuild(&mut self, root: &Path) {
        self.rebuild_roots(&[root.to_path_buf()]);
    }

    /// Set badge colors for root headers (one per root, in order).
    pub fn set_root_badge_colors(&mut self, colors: Vec<Color>) {
        self.root_badge_colors = colors;
    }

    /// Set disambiguated display labels for root headers.
    pub fn set_root_labels(&mut self, labels: Vec<String>) {
        self.root_labels = labels;
    }

    /// Use the config's scan limits for the next rebuilds.
    pub fn set_limits(&mut self, limits: ScanLimits) {
        self.limits = limits;
    }

    pub(crate) fn limits(&self) -> &ScanLimits {
        &self.limits
    }

    /// Set the diff base commit hashes per root.
    pub fn set_diff_base(&mut self, base: HashMap<PathBuf, String>) {
        self.diff_base = base;
    }

    /// Get current badge colors.
    pub fn badge_colors(&self) -> &[Color] {
        &self.root_badge_colors
    }

    /// Get current root labels.
    pub fn labels(&self) -> &[String] {
        &self.root_labels
    }

    /// Get the set of collapsed node keys.
    pub fn collapsed_keys(&self) -> HashSet<String> {
        self.nodes
            .iter()
            .filter(|n| n.expandable && !n.expanded)
            .filter_map(|n| n.key.clone())
            .collect()
    }

    /// Replace nodes with precomputed results from async task.
    pub(crate) fn apply_nodes(&mut self, nodes: Vec<ChangeNode>) {
        let collapsed = self.collapsed_keys();
        self.nodes = nodes;
        for node in &mut self.nodes {
            if node.expandable && node.key.as_ref().is_some_and(|k| collapsed.contains(k)) {
                node.expanded = false;
            }
        }
        self.rebuild_visible();
    }

    /// Rebuild from multiple workspace roots (same code as the background refresh).
    pub fn rebuild_roots(&mut self, roots: &[PathBuf]) {
        let params = GitStatusParams {
            roots: roots.to_vec(),
            diff_base: self.diff_base.clone(),
            root_badge_colors: self.root_badge_colors.clone(),
            root_labels: self.root_labels.clone(),
            collapsed: self.collapsed_keys(),
            limits: self.limits.clone(),
        };
        let nodes = compute_git_nodes(&params, &|| false);
        self.apply_nodes(nodes);
    }

    fn rebuild_visible(&mut self) {
        self.visible.clear();
        let mut skip_depth: Option<usize> = None;
        for (i, node) in self.nodes.iter().enumerate() {
            if let Some(sd) = skip_depth {
                if node.depth > sd {
                    continue;
                }
                skip_depth = None;
            }
            self.visible.push(i);
            if node.expandable && !node.expanded {
                skip_depth = Some(node.depth);
            }
        }
    }

    /// Get the file path for a node (if it's a leaf).
    pub fn file_path(&self, id: usize) -> Option<&Path> {
        self.nodes.get(id).and_then(|n| n.file_path.as_deref())
    }

    /// Check if a node is an untracked file.
    pub fn is_untracked(&self, id: usize) -> bool {
        self.nodes
            .get(id)
            .is_some_and(|n| n.status == Some(FileStatus::Untracked))
    }
}

impl TreeData for GitChangesData {
    fn root_count(&self) -> usize {
        self.nodes.iter().filter(|n| n.depth == 0).count()
    }
    fn child_count(&self, _id: usize) -> usize {
        0
    }
    fn label(&self, id: usize) -> &str {
        self.nodes.get(id).map(|n| n.label.as_str()).unwrap_or("")
    }
    fn is_expandable(&self, id: usize) -> bool {
        self.nodes.get(id).is_some_and(|n| n.expandable)
    }
    fn is_expanded(&self, id: usize) -> bool {
        self.nodes.get(id).is_some_and(|n| n.expanded)
    }
    fn toggle(&mut self, id: usize) {
        if let Some(node) = self.nodes.get_mut(id) {
            node.expanded = !node.expanded;
        }
        self.rebuild_visible();
    }
    fn depth(&self, id: usize) -> usize {
        self.nodes.get(id).map(|n| n.depth).unwrap_or(0)
    }
    fn visible_count(&self) -> usize {
        self.visible.len()
    }
    fn visible_id(&self, row: usize) -> usize {
        self.visible.get(row).copied().unwrap_or(0)
    }
    fn style(&self, id: usize) -> Style {
        let color = self.nodes.get(id).map(|n| n.color).unwrap_or(Color::Ansi(7));
        Style::new(color, Color::Reset)
    }
    fn badge_color(&self, id: usize) -> Option<Color> {
        if self.root_badge_colors.is_empty() {
            return None;
        }
        let node = self.nodes.get(id)?;
        // Only root headers (depth 0, expandable, no file_path) get badges
        if node.depth != 0 || node.file_path.is_some() {
            return None;
        }
        Some(node.color)
    }
}
