//! The Welcome tab lists the tool check (LSP servers, kiro-cli) when it is
//! reopened with `:welcome`, not only at startup. The check runs in the
//! background, so the UI keeps responding while it probes.

mod fixtures;
mod helpers;

use std::time::{Duration, Instant};

use fixtures::tabs::{center_tabs, open};
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

fn key(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    h.inject_key(code, mods);
    h.run_cycles(2);
}

fn mx(h: &mut TestHarness, cmd: &str) {
    key(h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str(cmd);
    key(h, KeyCode::Enter, KeyMod::default());
}

/// kiro-cli is always listed: found (with version) or with an install hint.
fn tools_listed(h: &TestHarness) -> bool {
    h.content_contains("kiro-cli")
}

fn wait_for_tools(h: &mut TestHarness) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !tools_listed(h) {
        assert!(
            Instant::now() < deadline,
            "tool list never appeared:\n{}",
            h.screen_text()
        );
        std::thread::sleep(Duration::from_millis(20));
        h.run_cycles(1);
    }
}

#[test]
fn reopened_welcome_lists_tools() {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    std::fs::write(root.join("main.rs"), "fn main() {\n    println!(\"hello\");\n}\n")
        .unwrap_or_else(|e| panic!("write: {e}"));
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    wait_for_tools(&mut h);

    // Opening a file replaces the startup Welcome tab.
    open(&mut h, &root.join("main.rs"));
    assert!(
        center_tabs(&mut h).iter().all(|t| t.title != "Welcome"),
        "{:?}",
        center_tabs(&mut h)
    );
    assert!(!tools_listed(&h), "Welcome is gone:\n{}", h.screen_text());

    mx(&mut h, "welcome");
    wait_for_tools(&mut h);
}

/// The reported steps: open a file, open another, M-x welcome.
#[test]
fn welcome_after_two_files_lists_tools() {
    let dir = tempfile::TempDir::new().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = dir
        .path()
        .canonicalize()
        .unwrap_or_else(|e| panic!("canonicalize: {e}"));
    std::fs::write(root.join("main.rs"), "fn main() {\n    println!(\"hello\");\n}\n")
        .unwrap_or_else(|e| panic!("write: {e}"));
    std::fs::write(root.join("README.md"), "# Demo\n\nA small project.\n").unwrap_or_else(|e| panic!("write: {e}"));
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    open(&mut h, &root.join("main.rs"));
    open(&mut h, &root.join("README.md"));
    mx(&mut h, "welcome");
    assert!(
        h.content_contains("Navigate files in tree"),
        "Welcome is showing:\n{}",
        h.screen_text()
    );
    wait_for_tools(&mut h);
}
