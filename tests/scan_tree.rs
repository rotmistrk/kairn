// Marker for mcp-lint: #[cfg(test)]
//! The file tree follows the scan limits: `ignore` entries stay listed but
//! dim and italic, `hide` entries are not listed, and a run-time `:scan`
//! change applies at once.

mod helpers;

use helpers::{temp_project, TestHarness};
use kairn::commands::CM_EXECUTE_COMMAND;
use txv_core::cell::Style;

const INIT: &str = "scan add * -hide {*.log}\n";

fn project() -> tempfile::TempDir {
    temp_project(&[
        (".kairn/init.tcl", INIT),
        ("node_modules/pkg/index.js", "x\n"),
        ("src/main.rs", "fn main() {}\n"),
        ("notes.txt", "hi\n"),
        ("debug.log", "noise\n"),
    ])
}

/// The style of the first cell of `text` on screen, if shown.
fn style_of(h: &TestHarness, text: &str) -> Option<Style> {
    let buf = h.backend.buffer()?;
    for y in 0..buf.height() {
        let row: String = (0..buf.width()).map(|x| buf.cell(x, y).ch()).collect();
        if let Some(col) = row.find(text) {
            let x = row[..col].chars().count();
            return Some(buf.cell(u16::try_from(x).ok()?, y).style());
        }
    }
    None
}

#[test]
fn ignored_entries_are_marked_and_hidden_ones_left_out() {
    let dir = project();
    let mut h = TestHarness::with_size(dir.path(), 100, 30);
    h.run_cycles(3);
    let junk = style_of(&h, "node_modules").expect("node_modules is listed");
    assert!(junk.attrs().italic_val());
    let src = style_of(&h, "src").expect("src is listed");
    assert!(!src.attrs().italic_val());
    assert!(h.content_contains("notes.txt"));
    assert!(!h.content_contains("debug.log"));
}

#[test]
fn a_scan_change_at_run_time_applies_at_once() {
    let dir = project();
    let mut h = TestHarness::with_size(dir.path(), 100, 30);
    h.run_cycles(3);
    assert!(h.content_contains("notes.txt"));
    let cmd = "scan add * -hide notes.txt".to_string();
    h.dispatch_command(CM_EXECUTE_COMMAND, Some(Box::new(cmd)));
    h.run_cycles(3);
    assert!(!h.content_contains("notes.txt"));
    assert!(h.content_contains("node_modules"));
}

#[test]
fn startup_says_what_the_limits_change() {
    let dir = project();
    let root = dir.path().canonicalize().unwrap();
    let init = format!("{INIT}scan set {} -repos-depth 1 -poll off\n", root.display());
    std::fs::write(dir.path().join(".kairn/init.tcl"), init).unwrap();
    let mut h = TestHarness::with_size(dir.path(), 100, 30);
    h.run_cycles(3);
    let ring: Vec<String> = h
        .state
        .messages()
        .lock()
        .map(|r| r.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default();
    let want = format!(
        "{}: repos searched 1 level deep; polling off. `:scan show`",
        root.display()
    );
    assert!(ring.contains(&want), "{ring:?}");
}
