// Marker for mcp-lint: #[cfg(test)]
use std::fs;

use tempfile::TempDir;

use super::*;
use crate::scan::change::{Change, ListOp};
use crate::scan::layer::Layer;

/// Settings of a plain directory: repos 3 levels deep, nothing ignored.
fn general() -> Effective {
    Effective::default()
}

fn with(changes: &[Change]) -> Effective {
    let mut eff = Effective::default();
    for change in changes {
        eff.apply(change, Layer::User).unwrap();
    }
    eff
}

fn canonical_tmp() -> (TempDir, PathBuf) {
    let dir = TempDir::new().unwrap();
    let root = dir.path().canonicalize().unwrap();
    (dir, root)
}

fn init(path: &Path) {
    fs::create_dir_all(path).unwrap();
    Repository::init(path).unwrap();
    fs::write(path.join("README.md"), "# project\n").unwrap();
}

#[test]
fn workspace_folder_of_repositories_covers_each_of_them() {
    let (_dir, ws) = canonical_tmp();
    init(&ws.join("kairn"));
    init(&ws.join("libs/txv-rs"));
    fs::create_dir_all(ws.join("notes")).unwrap();
    assert_eq!(
        discover_git_roots(&ws, &general()),
        [ws.join("kairn"), ws.join("libs/txv-rs")]
    );
}

#[test]
fn repository_root_also_covers_nested_repositories() {
    let (_dir, ws) = canonical_tmp();
    init(&ws);
    init(&ws.join("vendor/txv"));
    assert_eq!(discover_git_roots(&ws, &general()), [ws.clone(), ws.join("vendor/txv")]);
}

#[test]
fn subdirectory_of_a_repository_covers_that_repository() {
    let (_dir, ws) = canonical_tmp();
    init(&ws);
    fs::create_dir_all(ws.join("src/views")).unwrap();
    assert_eq!(
        discover_git_roots(&ws.join("src"), &general()),
        std::slice::from_ref(&ws)
    );
}

#[test]
fn hidden_and_too_deep_directories_are_not_searched() {
    let (_dir, ws) = canonical_tmp();
    init(&ws.join(".cache/clone"));
    init(&ws.join("a/b/c/deep"));
    assert!(discover_git_roots(&ws, &general()).is_empty());
}

#[test]
fn file_resolves_to_its_own_repository() {
    let (_dir, ws) = canonical_tmp();
    init(&ws.join("kairn"));
    fs::create_dir_all(ws.join("kairn/src")).unwrap();
    fs::write(ws.join("kairn/src/main.rs"), "fn main() {}\n").unwrap();
    let (repo, rel) = repo_for_file(&ws.join("kairn/src/main.rs")).unwrap();
    assert_eq!(rel, PathBuf::from("src/main.rs"));
    assert_eq!(
        repo.workdir().map(|w| w.canonicalize().unwrap()),
        Some(ws.join("kairn"))
    );
}

#[test]
fn file_outside_any_repository_is_an_error() {
    let (_dir, ws) = canonical_tmp();
    fs::write(ws.join("scratch.txt"), "notes\n").unwrap();
    assert!(repo_for_file(&ws.join("scratch.txt")).is_err());
}

#[test]
fn repos_depth_limits_the_search() {
    let (_dir, ws) = canonical_tmp();
    init(&ws.join("a"));
    init(&ws.join("x/b"));
    assert_eq!(discover_git_roots(&ws, &with(&[Change::ReposDepth(1)])), [ws.join("a")]);
    assert!(discover_git_roots(&ws, &with(&[Change::ReposDepth(0)])).is_empty());
}

#[test]
fn ignored_directories_are_not_searched() {
    let (_dir, ws) = canonical_tmp();
    init(&ws.join("Library/clone"));
    init(&ws.join("work/app"));
    let names = vec!["Library".to_string()];
    let limits = with(&[Change::Ignore(ListOp::Add(names))]);
    assert_eq!(discover_git_roots(&ws, &limits), [ws.join("work/app")]);
}
