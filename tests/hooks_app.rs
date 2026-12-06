// Marker for mcp-lint: #[cfg(test)]
//! Hook events of the app fire, with the documented filter text:
//! pre-save (its edits are saved) and file-save with the file's path,
//! file-open, file-close, tab-switched, build-done and idle.

mod fixtures;
mod helpers;

use std::time::{Duration, Instant};

use fixtures::keymap::{mx, ring, ring_count, ring_has};
use fixtures::keys::{colon, key};
use fixtures::session::{open_session, Session};
use helpers::TestHarness;
use txv_core::event::{KeyCode, KeyMod};

fn session() -> Session {
    open_session("orders.txt", "pallet 7\n", 100, 30)
}

fn hook(h: &mut TestHarness, event: &str, filter: &str, marker: &str) {
    mx(
        h,
        &format!("hook add {event} -filter {{{filter}}} {{view message info hook {marker}}}"),
    );
}

#[test]
fn pre_save_edits_are_in_the_saved_file_and_file_save_gets_the_path() {
    let mut s = session();
    mx(&mut s.h, "hook add pre-save -filter {*.txt} {editor insert {# }}");
    hook(&mut s.h, "file-save", "*/orders.txt", "saved-orders");
    hook(&mut s.h, "file-save", "*.md", "saved-markdown");
    colon(&mut s.h, "w");
    assert_eq!(s.on_disk(), "# pallet 7\n", "the pre-save edit was written");
    assert!(ring_has(&s.h, &["saved-orders"]), "{:?}", ring(&s.h));
    assert!(!ring_has(&s.h, &["saved-markdown"]), "the filter is the path");
}

#[test]
fn mx_save_saves_the_focused_editor() {
    let mut s = session();
    fixtures::keys::keys(&mut s.h, "Ax");
    fixtures::keys::escape(&mut s.h);
    mx(&mut s.h, "save");
    assert_eq!(s.on_disk(), "pallet 7x\n");
}

#[test]
fn opening_switching_and_closing_tabs_fire_their_hooks() {
    let mut s = session();
    std::fs::write(s.file.with_file_name("returns.txt"), "crate 3\n").unwrap_or_else(|e| panic!("{e}"));
    hook(&mut s.h, "file-open", "*/returns.txt", "opened-returns");
    hook(&mut s.h, "tab-switched", "*/returns.txt", "to-returns");
    hook(&mut s.h, "file-close", "*/returns.txt", "closed-returns");
    mx(&mut s.h, "edit docs/returns.txt");
    s.h.run_cycles(2);
    assert!(
        ring_has(&s.h, &["opened-returns"]) && ring_has(&s.h, &["to-returns"]),
        "{:?}",
        ring(&s.h)
    );
    colon(&mut s.h, "q");
    s.h.run_cycles(2);
    assert!(ring_has(&s.h, &["closed-returns"]), "{:?}", ring(&s.h));
}

/// Run cycles until a message has `marker` or 10 seconds pass.
fn wait_for(h: &mut TestHarness, marker: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        h.run_cycles(1);
        if ring_has(h, &[marker]) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn build_done_fires_with_the_outcome() {
    let mut s = session();
    mx(&mut s.h, "proc build-command {} { return true }");
    hook(&mut s.h, "build-done", "ok", "build-went-ok");
    hook(&mut s.h, "build-done", "failed", "build-failed");
    mx(&mut s.h, "build");
    assert!(wait_for(&mut s.h, "build-went-ok"), "{:?}", ring(&s.h));
    assert!(!ring_has(&s.h, &["build-failed"]));
}

#[test]
fn an_idle_hook_runs_once_until_the_next_key() {
    let mut s = session();
    hook(&mut s.h, "idle", "0", "idle-now");
    s.h.run_cycles(3);
    assert_eq!(ring_count(&s.h, "idle-now"), 1, "{:?}", ring(&s.h));
    s.h.run_cycles(3);
    assert_eq!(ring_count(&s.h, "idle-now"), 1, "once per idle period");
    key(&mut s.h, KeyCode::Char('l'), KeyMod::NONE);
    s.h.run_cycles(2);
    assert_eq!(ring_count(&s.h, "idle-now"), 2, "a key starts a new period");
}
