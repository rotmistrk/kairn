//! RootPaths — how lists show file locations in a multi-root workspace.
//!
//! With one root a location is its path relative to the root. With several
//! roots it is `rootName:relative/path`, where rootName is the root's label
//! in the file tree (the shortest unique trailing part of its path).

use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use txv_core::disambiguate::{disambiguate, Side};
use txv_core::event::Event;

use crate::commands::{RootsChangedData, CM_ROOTS_CHANGED};
use crate::workspace_roots::WorkspaceRoots;

/// File tree labels for `paths`: the shortest unique trailing directory names.
pub fn root_labels(paths: &[PathBuf]) -> Vec<String> {
    let strs: Vec<String> = paths.iter().map(|p| p.to_string_lossy().to_string()).collect();
    let refs: Vec<&str> = strs.iter().map(|s| s.as_str()).collect();
    disambiguate(&refs, MAIN_SEPARATOR, Side::Right)
}

/// Workspace roots with their labels, for showing locations.
#[derive(Clone, Debug, Default)]
pub struct RootPaths {
    roots: Vec<(PathBuf, String)>,
}

impl RootPaths {
    pub fn from_roots(roots: &WorkspaceRoots) -> Self {
        let paths: Vec<PathBuf> = roots.paths().iter().map(|p| p.to_path_buf()).collect();
        Self::from_paths(paths)
    }

    /// Roots after CM_ROOTS_CHANGED.
    pub fn from_changed(data: &RootsChangedData) -> Self {
        let roots = data
            .paths()
            .iter()
            .cloned()
            .zip(data.labels().iter().cloned())
            .collect();
        Self { roots }
    }

    pub fn from_paths(paths: Vec<PathBuf>) -> Self {
        let labels = root_labels(&paths);
        Self {
            roots: paths.into_iter().zip(labels).collect(),
        }
    }

    /// Root paths, for canonicalizing locations reported outside every root.
    pub fn paths(&self) -> impl Iterator<Item = &Path> {
        self.roots.iter().map(|(p, _)| p.as_path())
    }

    /// Take the new roots from a CM_ROOTS_CHANGED broadcast. True if `event` was one.
    pub fn update_from(&mut self, event: &Event) -> bool {
        let Event::Command {
            id: CM_ROOTS_CHANGED,
            data,
            ..
        } = event
        else {
            return false;
        };
        let Some(changed) = data.as_ref().and_then(|d| d.downcast_ref::<RootsChangedData>()) else {
            return false;
        };
        *self = Self::from_changed(changed);
        true
    }

    /// Name of a repository (or any directory): the root's label when it is
    /// a workspace root, else its location as `display` shows it
    /// (`libs/shared`, or `work:libs/shared` with several roots).
    pub fn repo_name(&self, repo: &Path) -> String {
        let key = repo.components().collect::<PathBuf>();
        match self.roots.iter().find(|(root, _)| *root == key) {
            Some((_, label)) => label.clone(),
            None => self.display(repo),
        }
    }

    /// `rel/path` (one root), `rootName:rel/path` (several roots), or the
    /// path as given when it lies outside every root.
    pub fn display(&self, path: &Path) -> String {
        let root = self
            .roots
            .iter()
            .filter(|(r, _)| path.starts_with(r))
            .max_by_key(|(r, _)| r.as_os_str().len());
        let Some((root, label)) = root else {
            return path.display().to_string();
        };
        let rel = path.strip_prefix(root).unwrap_or(path).display().to_string();
        if self.roots.len() > 1 {
            format!("{label}:{rel}")
        } else {
            rel
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    #[test]
    fn single_root_shows_relative_path() {
        let roots = RootPaths::from_paths(vec![p("/work/kairn")]);
        assert_eq!(roots.display(&p("/work/kairn/src/grep.rs")), "src/grep.rs");
    }

    #[test]
    fn several_roots_prefix_the_tree_label() {
        let roots = RootPaths::from_paths(vec![p("/work/kairn"), p("/work/txv-rs")]);
        assert_eq!(roots.display(&p("/work/kairn/src/grep.rs")), "kairn:src/grep.rs");
        assert_eq!(
            roots.display(&p("/work/txv-rs/txv-core/src/lib.rs")),
            "txv-rs:txv-core/src/lib.rs"
        );
    }

    #[test]
    fn same_named_roots_get_disambiguated_labels() {
        let roots = RootPaths::from_paths(vec![p("/a/app/web"), p("/b/lib/web")]);
        assert_eq!(roots.display(&p("/a/app/web/index.ts")), "app/web:index.ts");
        assert_eq!(roots.display(&p("/b/lib/web/index.ts")), "lib/web:index.ts");
    }

    #[test]
    fn nested_root_wins_over_its_parent() {
        let roots = RootPaths::from_paths(vec![p("/work/mono"), p("/work/mono/vendor/txv")]);
        assert_eq!(roots.display(&p("/work/mono/vendor/txv/src/a.rs")), "txv:src/a.rs");
        assert_eq!(roots.display(&p("/work/mono/vendor/other.rs")), "mono:vendor/other.rs");
    }

    #[test]
    fn repository_names() {
        let roots = RootPaths::from_paths(vec![p("/work/kairn"), p("/work/space")]);
        assert_eq!(roots.repo_name(&p("/work/kairn/")), "kairn");
        assert_eq!(roots.repo_name(&p("/work/space/libs/shared")), "space:libs/shared");
        let single = RootPaths::from_paths(vec![p("/work/space")]);
        assert_eq!(single.repo_name(&p("/work/space/libs/shared")), "libs/shared");
        assert_eq!(single.repo_name(&p("/work/space")), "space");
    }

    #[test]
    fn outside_every_root_shows_the_full_path() {
        let roots = RootPaths::from_paths(vec![p("/work/kairn"), p("/work/txv-rs")]);
        assert_eq!(roots.display(&p("/usr/include/stdio.h")), "/usr/include/stdio.h");
    }
}
