// Marker for mcp-lint: #[cfg(test)]
//! While a key sequence is half typed the status bar shows what can follow:
//! a listed prefix opens as a menu of all its keys, otherwise only the
//! listed commands show. A long menu pages (`statusbar paging`).

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, status_row};
use fixtures::keys::{escape, key, keys};
use fixtures::session::open_session;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

const H: u16 = 30;

fn start() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("src/lib.rs", "pub fn reorder_level() -> u32 {\n    12\n}\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, H);
    h.run_cycles(2);
    (dir, h)
}

fn bar(h: &TestHarness) -> String {
    status_row(h, H)
}

fn ctrl_w(h: &mut TestHarness) {
    key(h, KeyCode::Char('w'), KeyMod::CTRL);
    h.run_cycles(1);
}

/// The window menu (listed by default: C-w opens it). No timed paging, so
/// a page shows until a test turns it.
fn with_win() -> (tempfile::TempDir, TestHarness) {
    let (dir, mut h) = start();
    mx(&mut h, "statusbar paging off");
    (dir, h)
}

#[test]
fn a_listed_prefix_opens_as_a_menu_of_all_its_keys() {
    let (_dir, mut h) = with_win();
    assert!(bar(&h).contains("C-w…"), "{}", bar(&h));
    ctrl_w(&mut h);
    let row = bar(&h);
    assert!(
        row.contains("win:") && row.contains("s:split-h") && row.contains("v:split-v"),
        "{row}"
    );
    assert!(!row.contains("F1:Help"), "only the menu shows: {row}");
    assert!(row.contains('+') && row.contains('…'), "more on the next pages: {row}");
    escape(&mut h);
    assert!(bar(&h).contains("F1:Help") && !bar(&h).contains("win:"), "{}", bar(&h));
}

#[test]
fn an_unlisted_prefix_shows_only_the_listed_commands() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar hide win");
    mx(&mut h, "statusbar show close-other");
    ctrl_w(&mut h);
    let row = bar(&h);
    assert!(row.contains("o:close-other"), "{row}");
    assert!(!row.contains("win:") && !row.contains("split-h"), "{row}");
}

#[test]
fn the_paging_key_shows_the_next_page() {
    let (_dir, mut h) = with_win();
    mx(&mut h, "statusbar paging -key C-n");
    ctrl_w(&mut h);
    assert!(bar(&h).contains("s:split-h"), "page 1: {}", bar(&h));
    key(&mut h, KeyCode::Char('n'), KeyMod::CTRL);
    h.run_cycles(1);
    let row = bar(&h);
    assert!(row.contains("win:") && !row.contains("s:split-h"), "page 2: {row}");
    key(&mut h, KeyCode::Char('s'), KeyMod::NONE);
    h.run_cycles(1);
    assert!(!bar(&h).contains("win:"), "s still runs split-h: {}", bar(&h));
}

#[test]
fn paging_every_turns_the_page_by_itself() {
    let (_dir, mut h) = with_win();
    mx(&mut h, "statusbar paging -every 0ms");
    ctrl_w(&mut h);
    let before = bar(&h);
    h.run_cycles(1);
    let after = bar(&h);
    assert!(before.contains("win:") && after.contains("win:"), "{before}\n{after}");
    assert_ne!(before, after, "the page turned");
    mx(&mut h, "statusbar paging off");
}

#[test]
fn c_p_completes_in_insert_mode_and_finds_files_elsewhere() {
    let mut s = open_session("orders.txt", "pallet\npal", 100, 24);
    key(&mut s.h, KeyCode::Char('p'), KeyMod::CTRL);
    s.h.run_cycles(2);
    assert!(
        status_row(&s.h, 24).contains("file:"),
        "normal C-p first: {}",
        status_row(&s.h, 24)
    );
    escape(&mut s.h);
    keys(&mut s.h, "Go");
    key(&mut s.h, KeyCode::Char('p'), KeyMod::CTRL);
    s.h.run_cycles(2);
    assert!(
        !status_row(&s.h, 24).contains("file:"),
        "insert C-p is local: {}",
        status_row(&s.h, 24)
    );
    escape(&mut s.h);
    escape(&mut s.h);
    key(&mut s.h, KeyCode::Char('p'), KeyMod::CTRL);
    s.h.run_cycles(2);
    assert!(
        status_row(&s.h, 24).contains("file:"),
        "normal C-p: {}",
        status_row(&s.h, 24)
    );
}
