// Marker for mcp-lint: #[cfg(test)]
//! What a program in a terminal tab tells us through OSC sequences and the
//! bell shows on its tab: progress, errors, waiting for input, finished work
//! nobody looked at, and notifications in the message ring.

mod fixtures;
mod helpers;

use fixtures::terminal::{open_terminal_with, press, settle, wait_for};
use helpers::{temp_project, TestHarness};
use kairn::settings::AppSettings;
use kairn::term_settings::TermSettings;
use txv_core::event::{KeyCode, KeyMod};

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# signals\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 40);
    h.run_cycles(2);
    (dir, h)
}

/// Open a tab "Build" that waits for Enter, then runs `after_enter`, prints
/// READY and echoes input. The Enter makes sure the tab has its final size
/// before the program writes anything.
fn start(h: &mut TestHarness, dir: &std::path::Path, after_enter: &str) {
    let script = format!("read go; {after_enter}; printf 'READY'; exec cat");
    let term = TermSettings::shell(&AppSettings::default(), &kairn::keymap::default_bindings());
    open_terminal_with(h, dir, &script, &term, "");
    settle(h);
    press(h, KeyCode::Enter);
    wait_for(h, "READY");
    settle(h);
}

/// The screen line holding the tab title, badge included.
fn tab_line(h: &TestHarness) -> String {
    h.screen_text()
        .lines()
        .find(|l| l.contains("Build"))
        .unwrap_or_default()
        .to_string()
}

fn messages(h: &TestHarness) -> Vec<String> {
    h.state
        .messages()
        .lock()
        .map(|ring| ring.entries().iter().map(|m| m.text().to_string()).collect())
        .unwrap_or_default()
}

#[test]
fn a_progress_error_marks_the_tab() {
    let (dir, mut h) = harness();
    start(&mut h, dir.path(), r"printf '\033]9;4;2\007'");
    assert!(tab_line(&h).contains('✗'), "tab: {:?}", tab_line(&h));
}

#[test]
fn a_program_waiting_for_input_marks_the_tab() {
    let (dir, mut h) = harness();
    start(&mut h, dir.path(), r"printf '\033]9;4;4\007'");
    assert!(tab_line(&h).contains('⏸'), "tab: {:?}", tab_line(&h));
}

#[test]
fn reported_percent_shows_on_the_tab() {
    let (dir, mut h) = harness();
    start(&mut h, dir.path(), r"printf '\033]9;4;1;42\007'");
    assert!(tab_line(&h).contains("42%"), "tab: {:?}", tab_line(&h));
}

#[test]
fn an_explicit_done_beats_the_output_activity_guess() {
    // The program just wrote output, which alone would show a busy spinner;
    // its own `done` makes the tab idle at once.
    let (dir, mut h) = harness();
    start(
        &mut h,
        dir.path(),
        r"printf '\033]7501;state=working\007\033]7501;state=done\007'",
    );
    let line = tab_line(&h);
    assert!(line.contains('○'), "tab: {line:?}");
    assert!(!"◐◑◒◓".chars().any(|c| line.contains(c)), "no spinner: {line:?}");
}

#[test]
fn working_shows_a_spinner() {
    let (dir, mut h) = harness();
    start(&mut h, dir.path(), r"printf '\033]7501;state=working\007'");
    let line = tab_line(&h);
    assert!("◐◑◒◓".chars().any(|c| line.contains(c)), "tab: {line:?}");
}

#[test]
fn notifications_reach_the_message_ring_with_the_tab_name() {
    let (dir, mut h) = harness();
    start(
        &mut h,
        dir.path(),
        r"printf '\033]9;Build finished\007\033]777;notify;Tests;42 passed\007'",
    );
    let ring = messages(&h);
    assert!(
        ring.iter().any(|t| t.contains("Build: Build finished")),
        "ring: {ring:#?}"
    );
    assert!(
        ring.iter().any(|t| t.contains("Build: Tests: 42 passed")),
        "ring: {ring:#?}"
    );
}

#[test]
fn a_notification_is_shown_once() {
    let (dir, mut h) = harness();
    start(&mut h, dir.path(), r"printf '\033]9;only once\007'");
    h.run_cycles(10);
    let n = messages(&h).iter().filter(|t| t.contains("only once")).count();
    assert_eq!(n, 1, "ring: {:#?}", messages(&h));
}

#[test]
fn unknown_sequences_are_swallowed_not_drawn() {
    let (dir, mut h) = harness();
    start(&mut h, dir.path(), r"printf '\033]12345;secret-payload\007shown-text '");
    let screen = h.screen_text();
    assert!(screen.contains("shown-text"), "screen:\n{screen}");
    assert!(!screen.contains("secret-payload"), "screen:\n{screen}");
}

#[test]
fn finished_work_in_a_tab_nobody_looks_at_is_unread() {
    let (dir, mut h) = harness();
    let script = "read go; sleep 1; printf '\\033]7501;state=done\\007'; printf 'READY'; exec cat";
    let term = TermSettings::shell(&AppSettings::default(), &kairn::keymap::default_bindings());
    open_terminal_with(&mut h, dir.path(), script, &term, "");
    settle(&mut h);
    press(&mut h, KeyCode::Enter);
    // Un-zoom the terminal and look at the editor while the program works.
    h.inject_key(KeyCode::F(5), KeyMod::default());
    h.run_cycles(2);
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(2);
    wait_for(&mut h, "◆");
    assert!(tab_line(&h).contains('◆'), "tab: {:?}", tab_line(&h));
}

#[test]
fn an_agent_waiting_for_approval_marks_the_tab_and_says_what_waits() {
    // Kiro's own sequences: what it is about to do, then blocked on approval.
    let (dir, mut h) = harness();
    let script = "read go; sleep 1; \
        printf '\\033]7501;state=working:msg=UnVubmluZyBDcmVhdGUgdGhlIG1hZGUtYnkta2lybyBmaWxl:app=kiro-cli\\007'; \
        printf '\\033]7501;state=blocked:kind=permission:app=kiro-cli\\007'; printf 'READY'; exec cat";
    let term = TermSettings::shell(&AppSettings::default(), &kairn::keymap::default_bindings());
    open_terminal_with(&mut h, dir.path(), script, &term, "");
    settle(&mut h);
    press(&mut h, KeyCode::Enter);
    // Look elsewhere while the agent works.
    h.inject_key(KeyCode::F(5), KeyMod::default());
    h.run_cycles(2);
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(2);
    wait_for(&mut h, "⏸");
    let ring = messages(&h);
    assert!(
        ring.iter()
            .any(|t| t.contains("Build: waiting for approval: Running Create the made-by-kiro file")),
        "ring: {ring:#?}"
    );
    assert_eq!(
        ring.iter().filter(|t| t.contains("waiting for approval")).count(),
        1,
        "once per wait"
    );
}
