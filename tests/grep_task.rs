//! A search belongs to its results tab: progress badge while it runs, Ctrl-C
//! stops it, closing the tab cancels it and releases what it found. Searches
//! report every match and never block the UI.
//!
//! Tests that need exact control own the TaskOutput (no worker thread), so
//! they are deterministic; the end-to-end ones run real searches.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use fixtures::tabs::desktop;
use helpers::{tab_text, TestHarness};
use kairn::root_paths::RootPaths;
use kairn::slots::SlotId;
use kairn::task_format::grouped;
use kairn::task_handle::TaskHandle;
use kairn::task_output::TaskOutput;
use kairn::task_progress::TaskKind;
use kairn::views::results::{ResultEntry, ResultsView};
use txv_core::event::{KeyCode, KeyMod};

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

/// A Rust module of `count` request handlers, each logging once.
fn handlers_module(module: usize, count: usize) -> String {
    (0..count)
        .map(|i| {
            format!(
                "/// Handle request kind {i} for module {module}.\npub fn handle_{i}(req: &Request) -> Response {{\n    \
                 log::info!(\"module {module} kind {i}: {{}}\", req.id());\n    Response::ok(req.id())\n}}\n"
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn harness(root: &Path) -> TestHarness {
    let mut h = TestHarness::with_size(root, 120, 40);
    h.run_cycles(2);
    h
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

/// Run UI cycles until the screen shows `text`. Fails after 10 seconds.
/// (Status glyphs such as ✓ are two cells wide on screen; match the words after them.)
fn wait_for_screen(h: &mut TestHarness, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !h.contains(text) {
        assert!(Instant::now() < deadline, "never showed {text:?}:\n{}", h.screen_text());
        std::thread::sleep(Duration::from_millis(10));
        h.run_cycles(1);
    }
}

/// Open a results tab fed by a TaskOutput the test controls, focused.
fn manual_search(h: &mut TestHarness, root: &Path) -> Arc<TaskOutput> {
    let out = TaskOutput::new();
    let roots = RootPaths::from_paths(vec![root.to_path_buf()]);
    let view = ResultsView::for_task(
        "grep:manual",
        roots,
        TaskHandle::new(out.clone()),
        TaskKind::Search,
        kairn::keymap::default_bindings(),
    );
    desktop(h).insert_tab(SlotId::Tools as usize, "grep:manual", Box::new(view));
    key(h, KeyCode::F(4), KeyMod::default());
    out
}

fn hits(root: &Path, count: usize) -> Vec<ResultEntry> {
    (0..count)
        .map(|i| {
            let text = format!("    log::info!(\"request {i}\");");
            ResultEntry::new(root.join("src/server.rs"), i as u32 * 4 + 2, 0, text)
        })
        .collect()
}

#[test]
fn running_search_shows_busy_badge_with_progress() {
    let (_dir, root) = temp_root();
    let mut h = harness(&root);
    let out = manual_search(&mut h, &root);
    out.push_entries(&mut hits(&root, 7));
    out.add_lines(12_345);
    h.run_cycles(2);
    assert!(
        h.contains("7/12.3k"),
        "tab badge shows matches/lines:\n{}",
        h.screen_text()
    );
    assert!(
        h.contains("Searching… 7 matches in 12,345 lines"),
        "status line while running"
    );

    out.mark_done();
    h.run_cycles(2);
    assert!(
        !h.contains("7/12.3k"),
        "badge goes away when the search ends:\n{}",
        h.screen_text()
    );
    assert!(
        h.contains("7 matches in 12,345 lines ("),
        "final totals:\n{}",
        h.screen_text()
    );
    assert!(!h.contains("Searching"), "no longer running:\n{}", h.screen_text());
}

#[test]
fn ctrl_c_stops_the_search() {
    let (_dir, root) = temp_root();
    let mut h = harness(&root);
    let out = manual_search(&mut h, &root);
    out.push_entries(&mut hits(&root, 3));
    h.run_cycles(2);
    key(&mut h, KeyCode::Char('c'), KeyMod::CTRL);
    assert!(out.is_cancelled(), "Ctrl-C asks the worker to stop");
    out.mark_done(); // the worker exits at its next check
    h.run_cycles(2);
    assert!(h.contains("■ Stopped: 3 matches"), "{}", h.screen_text());
}

#[test]
fn closing_the_tab_cancels_and_releases_the_search() {
    let (_dir, root) = temp_root();
    let mut h = harness(&root);
    let out = manual_search(&mut h, &root);
    out.push_entries(&mut hits(&root, 50));
    h.run_cycles(2);
    key(&mut h, KeyCode::Char('q'), KeyMod::default());
    assert!(out.is_cancelled(), "closing the tab stops the search");
    assert_eq!(
        Arc::strong_count(&out),
        1,
        "the view and its results are gone; only the test holds the task"
    );
}

#[test]
fn grep_lists_every_match_across_the_project() {
    let (_dir, root) = temp_root();
    // 6 modules × 300 handlers: far past the old limits (10 per file, 1000 total).
    let mut lines: u64 = 0;
    for m in 0..6 {
        let module = handlers_module(m, 300);
        lines += module.lines().count() as u64;
        write(&root, &format!("src/handlers/mod_{m}.rs"), &module);
    }
    let readme = "# Service\n\nRequest handlers live in src/handlers.\n";
    lines += readme.lines().count() as u64;
    write(&root, "README.md", readme);
    let mut h = harness(&root);
    mx(&mut h, "grep log::info!");
    wait_for_screen(&mut h, &format!("1,800 matches in {} lines (", grouped(lines)));
}

#[test]
fn script_grep_opens_a_results_tab() {
    let (_dir, root) = temp_root();
    let module = handlers_module(0, 40);
    write(&root, "src/handlers/mod_0.rs", &module);
    let mut h = harness(&root);
    // A user command defined in Tcl, run from M-x (as in the Tcl reference).
    h.state
        .script_mut()
        .eval("proc find-ok {} { grep Response::ok }")
        .unwrap_or_else(|e| panic!("tcl: {e}"));
    mx(&mut h, "find-ok");
    wait_for_screen(&mut h, &format!("40 matches in {} lines (", module.lines().count()));
    assert!(
        h.contains(&tab_text(&["grep", "Response::ok"])),
        "results tab title:\n{}",
        h.screen_text()
    );
}
