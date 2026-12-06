// Marker for mcp-lint: #[cfg(test)]
//! Class `global` (status bar and workspace keys): rebinding and unbinding
//! apply at once, the status bar labels follow, and a key sequence shows
//! its continuations while it is typed.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has, status_row};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

const W: u16 = 120;
const H: u16 = 30;

fn harness(dir: &tempfile::TempDir) -> TestHarness {
    let mut h = TestHarness::with_size(dir.path(), W, H);
    h.run_cycles(2);
    h
}

fn project() -> tempfile::TempDir {
    temp_project(&[("src/main.rs", "fn main() {\n    println!(\"inventory\");\n}\n")])
}

fn help_shown(h: &TestHarness) -> bool {
    h.content_contains("Key bindings reference")
}

fn press(h: &mut TestHarness, code: KeyCode, mods: KeyMod) {
    key(h, code, mods);
    h.run_cycles(2);
}

#[test]
fn f1_opens_the_help_until_it_is_unbound() {
    let dir = project();
    let mut h = harness(&dir);
    assert!(status_row(&h, H).contains("F1:Help"), "{}", status_row(&h, H));
    mx(&mut h, "keymap unbind global F1");
    press(&mut h, KeyCode::F(1), KeyMod::NONE);
    assert!(!help_shown(&h), "F1 is unbound:\n{}", h.screen_text());
    assert!(!status_row(&h, H).contains("F1:Help"), "{}", status_row(&h, H));
}

#[test]
fn a_new_key_runs_the_action_and_its_label_shows_it() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "keymap unbind global F1");
    mx(&mut h, "keymap bind global F10 help");
    assert!(status_row(&h, H).contains("F10:Help"), "{}", status_row(&h, H));
    press(&mut h, KeyCode::F(10), KeyMod::NONE);
    assert!(help_shown(&h), "F10 opens the help:\n{}", h.screen_text());
}

#[test]
fn a_sequence_shows_its_continuations_and_runs_on_the_last_key() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "keymap bind global {C-c h} help");
    press(&mut h, KeyCode::Char('c'), KeyMod::CTRL);
    // No `statusbar show` entry under C-c: the menu has all its keys,
    // labelled as the bar labels them ("help" is shown as "Help").
    let hint = status_row(&h, H);
    assert!(hint.contains("h:Help"), "{hint}");
    assert!(!help_shown(&h), "nothing runs on the prefix");
    press(&mut h, KeyCode::Char('h'), KeyMod::NONE);
    assert!(help_shown(&h), "C-c h opens the help:\n{}", h.screen_text());
    assert!(!status_row(&h, H).contains("h:Help"), "the menu is gone");
}

#[test]
fn an_unbound_continuation_is_reported_not_typed() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "statusbar paging off");
    press(&mut h, KeyCode::Char('w'), KeyMod::CTRL);
    assert!(status_row(&h, H).contains("s:split-h"), "{}", status_row(&h, H));
    press(&mut h, KeyCode::Char('z'), KeyMod::NONE);
    assert!(ring_has(&h, &["C-w z is not bound"]));
}

#[test]
fn a_global_key_can_run_an_mx_command_line() {
    let dir = project();
    let mut h = harness(&dir);
    mx(&mut h, "keymap bind global F9 {help csv}");
    press(&mut h, KeyCode::F(9), KeyMod::NONE);
    assert!(h.content_contains("CSV/TSV Table View"), "{}", h.screen_text());
}

#[test]
fn esc_cancels_a_sequence_quietly() {
    let dir = project();
    let mut h = harness(&dir);
    press(&mut h, KeyCode::Char('w'), KeyMod::CTRL);
    press(&mut h, KeyCode::Esc, KeyMod::NONE);
    assert!(!status_row(&h, H).contains("s:split-h"), "{}", status_row(&h, H));
    assert!(!ring_has(&h, &["not bound"]), "no warning for Esc");
}
