//! PgUp/PgDn in panel views: file tree, Todo, Git changes, search results,
//! Messages, Problems, Clipboard, Log. Each holds several pages of items.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};

use fixtures::paging::{assert_pages, assert_pages_from_end, tokens, wait_for_items};
use fixtures::tabs::desktop;
use helpers::TestHarness;
use kairn::commands::CM_DIAGNOSTIC;
use kairn::lsp::diagnostics::{Diagnostic, Severity};
use kairn::slots::SlotId;
use txv_core::event::{KeyCode, KeyMod};
use txv_core::message::Message;

fn temp_root() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    (dir, root)
}

fn write(root: &Path, rel: &str, content: &str) {
    let full = root.join(rel);
    if let Some(parent) = full.parent() {
        std::fs::create_dir_all(parent).unwrap_or_else(|e| panic!("mkdir: {e}"));
    }
    std::fs::write(full, content).unwrap_or_else(|e| panic!("write {rel}: {e}"));
}

fn harness(root: &Path) -> TestHarness {
    let mut h = TestHarness::with_size(root, 100, 40);
    h.run_cycles(2);
    h
}

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

/// Focus the tools panel and zoom it (F5): it is only a few rows high otherwise.
fn tools_zoomed(h: &mut TestHarness) {
    key(h, KeyCode::F(4), KeyMod::default());
    key(h, KeyCode::F(5), KeyMod::default());
}

fn mx(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
}

/// Focus the left panel and make tab `idx` (Files 0, Git 1, Todo 2) active.
fn left_tab(h: &mut TestHarness, idx: usize) {
    key(h, KeyCode::F(2), KeyMod::default());
    if let Some(p) = desktop(h).panel_mut(SlotId::Left as usize) {
        p.set_active(idx);
    }
    h.run_cycles(2);
}

#[test]
fn file_tree_pages_through_files() {
    let (_dir, root) = temp_root();
    let items = tokens("mod", 120);
    for t in &items {
        write(&root, &format!("{t}.rs"), "fn f() {}\n");
    }
    let mut h = harness(&root);
    left_tab(&mut h, 0);
    assert_pages(&mut h, &items, "file tree");
}

#[test]
fn todo_pages_through_items() {
    let (_dir, root) = temp_root();
    let items = tokens("task", 120);
    let entries: Vec<String> = items
        .iter()
        .map(|t| format!(r#"{{"id":"{t}","title":"{t} review handler","completed":"Open","important":false,"folded":false,"note":"","items":[]}}"#))
        .collect();
    let todo = format!(
        r#"{{"version":"2.0","title":"Todo","note":"","items":[{}]}}"#,
        entries.join(",")
    );
    write(&root, ".kairn.todo", &todo);
    let mut h = harness(&root);
    left_tab(&mut h, 2);
    assert_pages(&mut h, &items, "todo");
}

#[test]
fn git_changes_pages_through_files() {
    let (_dir, root) = temp_root();
    git2::Repository::init(&root).unwrap_or_else(|e| panic!("git init: {e}"));
    let items = tokens("changed", 120);
    for t in &items {
        write(&root, &format!("{t}.txt"), "new\n");
    }
    let mut h = harness(&root);
    h.run_cycles(10); // git status is collected in the background
    left_tab(&mut h, 1);
    h.run_cycles(10);
    assert_pages(&mut h, &items, "git changes");
}

#[test]
fn search_results_page_through_matches() {
    let (_dir, root) = temp_root();
    // Grep keeps at most 10 matches per file, so spread 150 hits over 15 modules,
    // each hit surrounded by ordinary code that does not match.
    let items = tokens("hit", 150);
    for (file_idx, hits) in items.chunks(10).enumerate() {
        let body: Vec<String> = hits
            .iter()
            .enumerate()
            .map(|(i, t)| {
                format!(
                    "/// Lookup entry {i} for module {file_idx}.\nfn entry_{i}() -> &'static str {{\n    \
                     let key = \"{t}\"; // needle\n    key\n}}\n"
                )
            })
            .collect();
        write(&root, &format!("src/mod_{file_idx:02}.rs"), &body.join("\n"));
    }
    let mut h = harness(&root);
    mx(&mut h, "grep needle");
    tools_zoomed(&mut h);
    wait_for_items(&mut h, &items, "search results");
    assert_pages(&mut h, &items, "search results");
}

#[test]
fn messages_page_through_history() {
    let (_dir, root) = temp_root();
    let items = tokens("event", 150);
    let mut h = harness(&root);
    for t in &items {
        let msg = Message::info("test", format!("{t} build finished"));
        h.dispatch_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
        h.run_cycles(1);
    }
    mx(&mut h, "messages");
    tools_zoomed(&mut h);
    // Newest at the bottom; the view opens at the end.
    assert_pages_from_end(&mut h, &items, "messages");
}

#[test]
fn problems_page_through_diagnostics() {
    let (_dir, root) = temp_root();
    let items = tokens("diag", 150);
    write(&root, "src/main.rs", &"fn main() {}\n".repeat(200));
    let mut h = harness(&root);
    // Realistic: diagnostics arrive for a file open in an editor, through the
    // program's command sink (as the LSP client delivers them).
    fixtures::tabs::open(&mut h, &root.join("src/main.rs"));
    let uri = root.join("src/main.rs").to_string_lossy().to_string();
    let diags: Vec<Diagnostic> = items
        .iter()
        .enumerate()
        .map(|(i, t)| Diagnostic::new(i, 0, 4, Severity::Error, format!("{t} cannot find value")))
        .collect();
    h.program
        .sink()
        .push_command(CM_DIAGNOSTIC, Some(Box::new((uri, diags))));
    h.run_cycles(3);
    mx(&mut h, "problems");
    tools_zoomed(&mut h);
    assert_pages(&mut h, &items, "problems");
}

#[test]
fn clipboard_viewer_pages_through_entries() {
    let (_dir, root) = temp_root();
    // The ring keeps 50 entries by default (clipboard.max_entries); fill it.
    let items = tokens("clip", 50);
    // A standard 24-row terminal, so the full ring spans several pages.
    let mut h = TestHarness::with_size(&root, 100, 24);
    h.run_cycles(2);
    if let Ok(mut ring) = h.state.clipboard_ref().lock() {
        for t in items.iter().rev() {
            ring.push(&format!("{t} copied text"), "test");
        }
    }
    mx(&mut h, "clipboard");
    tools_zoomed(&mut h);
    assert_pages(&mut h, &items, "clipboard viewer");
}

#[test]
fn git_log_pages_through_commits() {
    let (_dir, root) = temp_root();
    let repo = git2::Repository::init(&root).unwrap_or_else(|e| panic!("git init: {e}"));
    let sig = git2::Signature::now("Test", "test@example.com").unwrap_or_else(|e| panic!("sig: {e}"));
    let items = tokens("commit", 80);
    let mut parent: Option<git2::Oid> = None;
    for t in &items {
        write(&root, "log.txt", t);
        let mut index = repo.index().unwrap_or_else(|e| panic!("index: {e}"));
        index
            .add_path(Path::new("log.txt"))
            .unwrap_or_else(|e| panic!("add: {e}"));
        let tree = repo
            .find_tree(index.write_tree().unwrap_or_else(|e| panic!("{e}")))
            .unwrap_or_else(|e| panic!("{e}"));
        let parents: Vec<git2::Commit> = parent.iter().filter_map(|p| repo.find_commit(*p).ok()).collect();
        let refs: Vec<&git2::Commit> = parents.iter().collect();
        parent = Some(
            repo.commit(Some("HEAD"), &sig, &sig, &format!("{t} update"), &tree, &refs)
                .unwrap_or_else(|e| panic!("{e}")),
        );
    }
    let mut h = harness(&root);
    mx(&mut h, "log");
    tools_zoomed(&mut h);
    h.run_cycles(10);
    // Newest commit first: screen order is the reverse of commit order.
    let screen_order: Vec<String> = items.iter().rev().cloned().collect();
    assert_pages(&mut h, &screen_order, "git log");
}
