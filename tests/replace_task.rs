//! `:replace` searches in the background like `:grep`, applies on disk
//! without touching other lines or line endings, and pages like any list.

mod fixtures;
mod helpers;

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use fixtures::paging::{assert_pages, tokens};
use helpers::TestHarness;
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

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"))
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

fn wait_for_screen(h: &mut TestHarness, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !h.contains(text) {
        assert!(Instant::now() < deadline, "never showed {text:?}:\n{}", h.screen_text());
        std::thread::sleep(Duration::from_millis(10));
        h.run_cycles(1);
    }
}

/// `count` functions, each logging at info level, joined with `eol`.
fn module(name: &str, count: usize, eol: &str) -> String {
    (0..count)
        .flat_map(|i| {
            [
                format!("/// {name} step {i}."),
                format!("fn {name}_{i}(ctx: &Ctx) {{"),
                format!("    log::info!(\"{name} step {i} for {{}}\", ctx.user());"),
                "}".to_string(),
                String::new(),
            ]
        })
        .collect::<Vec<_>>()
        .join(eol)
}

#[test]
fn replace_all_rewrites_only_matched_lines_and_keeps_line_endings() {
    let (_dir, root) = temp_root();
    let unix = module("load", 30, "\n");
    let windows = module("save", 20, "\r\n");
    write(&root, "src/load.rs", &unix);
    write(&root, "src/save.rs", &windows);
    write(&root, "docs/notes.md", "# Logging\n\nUse log::debug! for tracing.\n");
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    mx(&mut h, "replace /log::info!/log::debug!/");
    wait_for_screen(&mut h, "0/50 applied");
    wait_for_screen(&mut h, "50 matches in");
    key(&mut h, KeyCode::Char('A'), KeyMod::default());
    assert!(h.contains("50/50 applied"), "{}", h.screen_text());
    assert_eq!(read(&root, "src/load.rs"), unix.replace("log::info!", "log::debug!"));
    assert_eq!(read(&root, "src/save.rs"), windows.replace("log::info!", "log::debug!"));
    assert_eq!(
        read(&root, "docs/notes.md"),
        "# Logging\n\nUse log::debug! for tracing.\n"
    );
}

#[test]
fn replace_view_pages_through_matches() {
    let (_dir, root) = temp_root();
    let items = tokens("job", 150);
    for (f, chunk) in items.chunks(10).enumerate() {
        let body: Vec<String> = chunk
            .iter()
            .map(|t| format!("fn run() {{\n    let id = \"{t}\"; // legacy_queue\n}}\n"))
            .collect();
        write(&root, &format!("src/jobs/job_{f:02}.rs"), &body.join("\n"));
    }
    let mut h = TestHarness::with_size(&root, 120, 40);
    h.run_cycles(2);
    mx(&mut h, "replace /legacy_queue/work_queue/");
    key(&mut h, KeyCode::F(5), KeyMod::default());
    wait_for_screen(&mut h, "150 matches in");
    assert_pages(&mut h, &items, "replace view");
}
