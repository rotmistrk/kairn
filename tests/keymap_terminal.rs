// Marker for mcp-lint: #[cfg(test)]
//! Class `terminal`: scroll-mode keys come from the live bindings, and only
//! scroll actions can be bound (no command can run in scroll mode).

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has};
use fixtures::terminal::{build_log_script, log_lines, open_terminal_with, press, scroll_key, settle};
use helpers::{temp_project, TestHarness};
use kairn::term_settings::TermSettings;
use txv_core::event::KeyCode;

const LINES: usize = 400;

/// A build log in a terminal tab set up as kairn sets its tabs up.
fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# build\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 40);
    h.run_cycles(2);
    let settings = TermSettings::shell(h.state.settings(), h.state.bindings());
    open_terminal_with(&mut h, dir.path(), &build_log_script(LINES), &settings, "out-0400");
    settle(&mut h);
    (dir, h)
}

#[test]
fn a_rebound_scroll_key_runs_and_the_old_one_goes_to_the_program() {
    let (_dir, mut h) = harness();
    mx(&mut h, "keymap bind terminal k line-back");
    mx(&mut h, "keymap unbind terminal Home");
    scroll_key(&mut h);
    let live = log_lines(&h);
    press(&mut h, KeyCode::Char('k'));
    let back = log_lines(&h);
    assert!(back[0] < live[0], "k scrolls back: {back:?} vs {live:?}");
    press(&mut h, KeyCode::Home);
    assert_ne!(
        log_lines(&h).first(),
        Some(&1),
        "Home no longer jumps to the oldest line"
    );
}

#[test]
fn commands_are_refused_in_the_terminal_class() {
    let (_dir, mut h) = harness();
    mx(&mut h, "keymap bind terminal x build");
    assert!(ring_has(&h, &["'build' is not an action of 'terminal'"]));
}
