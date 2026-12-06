// Marker for mcp-lint: #[cfg(test)]
//! `statusbar show/hide/clear`: the status bar shows the listed commands
//! and prefixes with the keys they are bound to now, folds commands that
//! share a prefix, and shows a view's keys only while it has the focus.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has, status_row};
use fixtures::keys::key;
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

#[test]
fn the_default_bar_shows_the_app_keys_and_the_window_prefix() {
    let (_dir, h) = start();
    let row = bar(&h);
    for label in ["F1:Help", "F5:Zoom", "F6:Msg", "C-q:Quit", "C-w…"] {
        assert!(row.contains(label), "{label} in: {row}");
    }
}

#[test]
fn an_open_prompt_keeps_its_room_and_the_labels_shrink() {
    let dir = temp_project(&[("notes.md", "# Cycle count\n")]);
    let mut h = TestHarness::with_size(dir.path(), 80, H);
    h.run_cycles(2);
    key(&mut h, KeyCode::Char('x'), KeyMod::ALT);
    h.inject_str("statusbar");
    h.run_cycles(2);
    let row = bar(&h);
    assert!(row.contains(":statusbar"), "the typed command shows: {row}");
    assert!(row.contains("C-q:Quit") && !row.contains("F5:Zoom"), "{row}");
}

#[test]
fn show_replaces_a_label_and_hide_removes_it() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar show messages -label {~%k~:Log}");
    assert!(bar(&h).contains("F6:Log") && !bar(&h).contains("F6:Msg"), "{}", bar(&h));
    mx(&mut h, "statusbar hide messages");
    assert!(!bar(&h).contains("F6:"), "{}", bar(&h));
    mx(&mut h, "statusbar hide messages");
    assert!(ring_has(&h, &["statusbar hide", "'messages' is not shown"]));
}

#[test]
fn without_an_entry_label_the_binding_label_then_the_default_is_used() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar show messages");
    assert!(bar(&h).contains("F6:messages"), "{}", bar(&h));
    mx(&mut h, "keymap bind global F6 messages -label {~%k~:Ring}");
    assert!(bar(&h).contains("F6:Ring"), "{}", bar(&h));
}

#[test]
fn commands_under_one_prefix_fold_unless_solo() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar hide win");
    mx(&mut h, "statusbar show split-h");
    assert!(
        bar(&h).contains("C-w s:split-h") && !bar(&h).contains("C-w…"),
        "one: {}",
        bar(&h)
    );
    mx(&mut h, "statusbar show split-v");
    assert!(
        bar(&h).contains("C-w…") && !bar(&h).contains("split-h"),
        "two fold: {}",
        bar(&h)
    );
    mx(&mut h, "statusbar show close-other -solo");
    assert!(bar(&h).contains("C-w o:close-other"), "solo stays: {}", bar(&h));
}

#[test]
fn a_listed_prefix_takes_its_commands_and_its_own_label() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar show split-h");
    mx(&mut h, "statusbar show win -label {~%k~:Win}");
    let row = bar(&h);
    assert!(row.contains("C-w:Win") && !row.contains("split-h"), "{row}");
}

#[test]
fn a_glob_shows_every_matching_command() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar clear");
    assert!(!bar(&h).contains("F1:Help"), "cleared: {}", bar(&h));
    mx(&mut h, "statusbar show focus-* -solo");
    assert!(bar(&h).contains("F2:focus-panel"), "{}", bar(&h));
    assert!(bar(&h).contains("C-S-Left:focus-left"), "{}", bar(&h));
}

#[test]
fn a_view_prefix_shows_only_while_the_view_has_the_focus() {
    let (_dir, mut h) = start();
    key(&mut h, KeyCode::F(2), KeyMod::NONE);
    assert!(bar(&h).contains("M-f:File"), "tree focused: {}", bar(&h));
    key(&mut h, KeyCode::F(3), KeyMod::NONE);
    assert!(!bar(&h).contains("M-f:File"), "tree not focused: {}", bar(&h));
}

#[test]
fn a_bad_option_is_an_error_that_names_the_options() {
    let (_dir, mut h) = start();
    mx(&mut h, "statusbar show help -prio 3");
    assert!(ring_has(&h, &["statusbar show", "unknown option '-prio'", "-priority"]));
    mx(&mut h, "statusbar show help -priority high");
    assert!(ring_has(&h, &["-priority wants a number", "high"]));
}

#[test]
fn a_narrow_bar_with_long_labels_keeps_the_highest_priorities() {
    let dir = temp_project(&[("notes.md", "# Cycle count\n")]);
    let mut h = TestHarness::with_size(dir.path(), 60, H);
    h.run_cycles(2);
    mx(&mut h, "statusbar verbosity expanded");
    let row = bar(&h);
    assert!(row.contains("C-q:Quit"), "priority 9 stays: {row}");
    assert!(!row.contains("F5"), "priority 5 goes first: {row}");
}
