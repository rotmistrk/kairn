//! A file deleted on disk closes its own tab — not whatever tab is active —
//! for every kind of view; unsaved changes keep the tab open; a replace-style
//! save (briefly missing) keeps it; `editor.close-on-delete false` keeps it.
//!
//! Deletion is checked once a second and confirmed on the second miss in a
//! row; the tests wait for the outcome (with a deadline) in real time.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fixtures::tabs::{center_tabs, open};
use helpers::TestHarness;
use kairn::config::load_config_from;
use txv_core::event::{KeyCode, KeyMod};

/// Run the UI in real time until `done` holds; fail after 5 seconds.
fn wait_until(h: &mut TestHarness, what: &str, mut done: impl FnMut(&mut TestHarness) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while !done(h) {
        assert!(Instant::now() < deadline, "timed out: {what}\n{}", h.screen_text());
        run_for(h, Duration::from_millis(20));
    }
}

/// Run the UI in real time for `d`.
fn run_for(h: &mut TestHarness, d: Duration) {
    let end = Instant::now() + d;
    while Instant::now() < end {
        h.run_cycles(1);
        std::thread::sleep(Duration::from_millis(10));
    }
}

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

fn remove(root: &Path, rel: &str) {
    std::fs::remove_file(root.join(rel)).unwrap_or_else(|e| panic!("rm {rel}: {e}"));
}

const PARSER: &str = "pub fn parse(input: &str) -> Vec<&str> {\n    input.split(',').map(str::trim).collect()\n}\n";
const MAIN: &str = "mod parser;\n\nfn main() {\n    println!(\"{:?}\", parser::parse(\"a, b\"));\n}\n";

fn project() -> (tempfile::TempDir, PathBuf, TestHarness) {
    let (dir, root) = temp_root();
    write(&root, "src/parser.rs", PARSER);
    write(&root, "src/main.rs", MAIN);
    write(&root, "data/users.csv", "id,name,plan\n1,ada,team\n2,linus,free\n");
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    (dir, root, h)
}

/// Texts in the message ring (the status bar shows only the latest).
fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

fn has_message(h: &TestHarness, text: &str) -> bool {
    messages(h).iter().any(|m| m.contains(text))
}

fn titles(h: &mut TestHarness) -> Vec<String> {
    center_tabs(h).into_iter().map(|t| t.title).collect()
}

#[test]
fn deleted_background_file_closes_its_own_tab() {
    let (_dir, root, mut h) = project();
    open(&mut h, &root.join("src/parser.rs"));
    open(&mut h, &root.join("src/main.rs"));
    // Focus the tools panel (shell): the old code closed the focused panel's active tab.
    h.inject_key(KeyCode::F(4), KeyMod::default());
    h.run_cycles(2);
    remove(&root, "src/parser.rs");
    wait_until(&mut h, "parser.rs tab closed", |h| titles(h).len() == 1);
    assert_eq!(titles(&mut h), ["main.rs"], "only the deleted file's tab closed");
    assert!(
        h.contains("Shell"),
        "the focused shell tab is untouched:\n{}",
        h.screen_text()
    );
    assert!(
        has_message(&h, "src/parser.rs deleted on disk — tab closed"),
        "{:?}",
        messages(&h)
    );
}

#[test]
fn deleted_csv_closes_its_table_tab() {
    let (_dir, root, mut h) = project();
    open(&mut h, &root.join("src/main.rs"));
    open(&mut h, &root.join("data/users.csv"));
    remove(&root, "data/users.csv");
    wait_until(&mut h, "users.csv tab closed", |h| titles(h) == ["main.rs"]);
}

#[test]
fn unsaved_changes_keep_the_tab() {
    let (_dir, root, mut h) = project();
    open(&mut h, &root.join("src/parser.rs"));
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.inject_str("O// TODO: handle quotes");
    h.inject_key(KeyCode::Esc, KeyMod::default());
    // Delete while the edit is unsaved (autosave would save it shortly).
    h.run_cycles(1);
    remove(&root, "src/parser.rs");
    wait_until(&mut h, "deletion reported", |h| has_message(h, "unsaved changes kept"));
    assert_eq!(titles(&mut h), ["parser.rs"], "tab kept");
    // Autosave must not bring the deleted file back.
    run_for(&mut h, Duration::from_millis(1500));
    assert!(
        !root.join("src/parser.rs").exists(),
        "autosave recreated the deleted file"
    );
}

#[test]
fn replaced_file_keeps_its_tab_and_reloads() {
    let (_dir, root, mut h) = project();
    open(&mut h, &root.join("src/parser.rs"));
    // Gone for less than the check interval: at most one check sees it missing.
    remove(&root, "src/parser.rs");
    run_for(&mut h, Duration::from_millis(300));
    write(&root, "src/parser.rs", &PARSER.replace("split(',')", "split(';')"));
    wait_until(&mut h, "reloaded", |h| h.content_contains("split(';')"));
    run_for(&mut h, Duration::from_millis(2500));
    assert_eq!(titles(&mut h), ["parser.rs"]);
    assert!(h.content_contains("split(';')"), "reloaded:\n{}", h.screen_text());
}

#[test]
fn close_on_delete_off_keeps_the_tab() {
    let (dir, root, mut h) = project();
    let config = dir.path().join("init.tcl");
    std::fs::write(&config, "set editor.close-on-delete false\n").unwrap_or_else(|e| panic!("config: {e}"));
    *h.state.settings_mut() = load_config_from(&config);
    open(&mut h, &root.join("src/parser.rs"));
    remove(&root, "src/parser.rs");
    wait_until(&mut h, "deletion reported", |h| {
        has_message(h, "deleted on disk; :w writes it again")
    });
    assert_eq!(titles(&mut h), ["parser.rs"]);
}
