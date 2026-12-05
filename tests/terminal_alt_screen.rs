// Marker for mcp-lint: #[cfg(test)]
//! A full-screen program in a terminal tab (here a script that behaves like
//! a pager) gets its own screen: the shell's screen comes back unchanged and
//! the pager's lines never reach the scrollback. Each kind of tab has its
//! own setting.

mod fixtures;
mod helpers;

use fixtures::terminal::{open_terminal_with, press, scroll_key, settle, wait_for};
use helpers::{temp_project, TestHarness};
use kairn::settings::{AltScreenSettings, AppSettings};
use kairn::term_settings::TermSettings;
use txv_core::event::KeyCode;

/// Waits for Enter (so the tab has its final size before any output: a
/// resize clears the cursor row), prints 60 shell lines, then a pager on the
/// alternate screen that waits for Enter, then the shell again.
const PAGER: &str = "read go; i=1; while [ $i -le 60 ]; do printf 'shell-line-%04d\\n' $i; i=$((i+1)); done; \
printf '\\033[?1049h\\033[H'; j=1; while [ $j -le 120 ]; do printf 'pager-%04d\\n' $j; j=$((j+1)); done; \
printf 'PAGER-END'; read x; printf '\\033[?1049l'; echo back-at-shell; exec cat";

fn harness() -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("README.md", "# pager\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 40);
    h.run_cycles(2);
    (dir, h)
}

/// Open the pager tab and start it.
fn start(h: &mut TestHarness, dir: &std::path::Path, term: &TermSettings) {
    open_terminal_with(h, dir, PAGER, term, "");
    settle(h);
    press(h, KeyCode::Enter);
    wait_for(h, "PAGER-END");
}

fn settings(alt_screen: AltScreenSettings) -> AppSettings {
    let mut s = AppSettings::default();
    s.set_alt_screen(alt_screen);
    s
}

#[test]
fn the_shell_screen_comes_back_and_the_pager_never_reaches_the_history() {
    let (dir, mut h) = harness();
    let term = TermSettings::shell(&AppSettings::default(), &kairn::keymap::default_bindings());
    start(&mut h, dir.path(), &term);
    assert!(!h.screen_text().contains("shell-line-0060"), "the pager has the screen");
    press(&mut h, KeyCode::Enter);
    wait_for(&mut h, "back-at-shell");
    settle(&mut h);
    let screen = h.screen_text();
    assert!(
        screen.contains("shell-line-0060"),
        "the shell screen is back:\n{screen}"
    );
    assert!(!screen.contains("pager-"), "no pager lines on it:\n{screen}");
    scroll_key(&mut h);
    press(&mut h, KeyCode::Home);
    let history = h.screen_text();
    assert!(
        history.contains("shell-line-0001"),
        "the history starts with the shell:\n{history}"
    );
    assert!(!history.contains("pager-"), "and holds no pager lines:\n{history}");
}

#[test]
fn page_keys_go_to_the_program_while_it_is_on_the_alternate_screen() {
    let (dir, mut h) = harness();
    let mut app = AppSettings::default();
    app.set_terminal_page_keys(txv_widgets::PageKeys::Scroll);
    let term = TermSettings::shell(&app, &kairn::keymap::default_bindings());
    start(&mut h, dir.path(), &term);
    press(&mut h, KeyCode::PageUp);
    settle(&mut h);
    assert!(
        h.screen_text().contains("PAGER-END"),
        "kairn did not scroll away from the pager"
    );
}

#[test]
fn with_the_setting_off_the_pager_draws_over_the_shell_as_before() {
    let (dir, mut h) = harness();
    let off = settings(AltScreenSettings::new(false, true, true));
    start(
        &mut h,
        dir.path(),
        &TermSettings::shell(&off, &kairn::keymap::default_bindings()),
    );
    press(&mut h, KeyCode::Enter);
    wait_for(&mut h, "back-at-shell");
    settle(&mut h);
    let screen = h.screen_text();
    assert!(
        screen.contains("pager-0120"),
        "the pager's lines stay on screen:\n{screen}"
    );
}

#[test]
fn each_kind_of_tab_follows_its_own_setting() {
    let only_kiro_off = settings(AltScreenSettings::new(true, false, true));
    assert_ne!(
        TermSettings::shell(&only_kiro_off, &kairn::keymap::default_bindings()),
        TermSettings::kiro(&only_kiro_off, &kairn::keymap::default_bindings())
    );
    assert_eq!(
        TermSettings::shell(&only_kiro_off, &kairn::keymap::default_bindings()),
        TermSettings::run(&only_kiro_off, &kairn::keymap::default_bindings())
    );
    let (dir, mut h) = harness();
    start(
        &mut h,
        dir.path(),
        &TermSettings::kiro(&only_kiro_off, &kairn::keymap::default_bindings()),
    );
    press(&mut h, KeyCode::Enter);
    wait_for(&mut h, "back-at-shell");
    settle(&mut h);
    assert!(h.screen_text().contains("pager-0120"), "kiro tabs: off");
}
