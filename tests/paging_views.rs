//! PgUp/PgDn in Help and in the diff view: both hold several pages of lines.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};

use fixtures::paging::{assert_pages, distinct_lines, tokens};
use helpers::TestHarness;
use kairn::commands::{OpenFileRequest, CM_OPEN_FILE};
use kairn::help_topics::generate_topic;
use txv_core::event::{KeyCode, KeyMod};

fn temp_root() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    (dir, root)
}

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

fn mx(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
}

#[test]
fn help_pages_through_topic() {
    let (_dir, root) = temp_root();
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    // The center panel is about 90 columns wide next to the file tree.
    let items = distinct_lines(&generate_topic("commands", &[]), 80);
    mx(&mut h, "help commands");
    key(&mut h, KeyCode::F(3), KeyMod::default());
    assert_pages(&mut h, &items, "help");
}

/// A Rust module with one function per name; the name is in the function's
/// doc comment, the body lines vary in length.
fn rust_module(names: &[String], edited: bool) -> String {
    names
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let body = if edited && i % 4 == 0 {
                format!("    let total = values.iter().map(|v| v * {i}).sum::<u64>();\n    total + 1")
            } else {
                format!("    values.iter().map(|v| v + {i}).sum()")
            };
            format!("/// Sum for {name}.\nfn sum_{i}(values: &[u64]) -> u64 {{\n{body}\n}}\n")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn commit_file(root: &Path, rel: &str, content: &str) {
    std::fs::write(root.join(rel), content).unwrap_or_else(|e| panic!("write: {e}"));
    let repo = git2::Repository::init(root).unwrap_or_else(|e| panic!("git init: {e}"));
    let sig = git2::Signature::now("Test", "test@example.com").unwrap_or_else(|e| panic!("sig: {e}"));
    let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
    index.add_path(Path::new(rel)).unwrap_or_else(|e| panic!("add: {e}"));
    let tree_id = index.write_tree().unwrap_or_else(|e| panic!("write_tree: {e}"));
    let tree = repo.find_tree(tree_id).unwrap_or_else(|e| panic!("find_tree: {e}"));
    repo.commit(Some("HEAD"), &sig, &sig, "initial", &tree, &[])
        .unwrap_or_else(|e| panic!("commit: {e}"));
}

#[test]
fn diff_view_pages_through_changes() {
    let (_dir, root) = temp_root();
    let names = tokens("case", 120);
    commit_file(&root, "sums.rs", &rust_module(&names, false));
    std::fs::write(root.join("sums.rs"), rust_module(&names, true)).unwrap_or_else(|e| panic!("edit: {e}"));
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    let req = OpenFileRequest::new(root.join("sums.rs"));
    h.dispatch_command(CM_OPEN_FILE, Some(Box::new(req)));
    h.run_cycles(2);
    key(&mut h, KeyCode::F(3), KeyMod::default());
    key(&mut h, KeyCode::Char(':'), KeyMod::default());
    h.inject_str("diff");
    key(&mut h, KeyCode::Enter, KeyMod::default());
    h.run_cycles(3);
    assert!(
        h.contains("[HEAD] sums.rs"),
        "diff view should be open:\n{}",
        h.screen_text()
    );
    assert_pages(&mut h, &names, "diff view");
}
