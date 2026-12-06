// Marker for mcp-lint: #[cfg(test)]
//! Config files after `~/.config/kairn/init.tcl` count: a setting in the
//! project's `.kairn/init.tcl` applies, and a startup hook from the config
//! runs once kairn is up.

mod fixtures;
mod helpers;

use fixtures::keymap::{ring, ring_count};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

fn help_shown(h: &TestHarness) -> bool {
    h.content_contains("Key bindings reference")
}

#[test]
fn a_key_setting_in_the_project_config_applies() {
    let dir = temp_project(&[
        ("stock.txt", "bin 12\n"),
        (".kairn/init.tcl", "set keys.help F12\nset clock.interval 0\n"),
    ]);
    let mut h = TestHarness::with_size(dir.path(), 100, 30);
    h.run_cycles(2);
    assert!(h
        .state
        .settings()
        .key_settings()
        .iter()
        .any(|(k, v)| k == "keys.help" && v == "F12"));
    key(&mut h, KeyCode::F(1), KeyMod::NONE);
    assert!(!help_shown(&h), "F1 moved to F12");
    key(&mut h, KeyCode::F(12), KeyMod::NONE);
    assert!(help_shown(&h), "F12 opens the help:\n{}", h.screen_text());
    assert_eq!(h.state.settings().clock_interval(), 0, "a plain setting applies too");
}

#[test]
fn a_startup_hook_runs_once() {
    let dir = temp_project(&[("stock.txt", "bin 12\n")]);
    let config = dir.path().join("init.tcl");
    std::fs::write(&config, "hook add startup {view message info hook kairn-started}\n")
        .unwrap_or_else(|e| panic!("{e}"));
    let mut h = TestHarness::with_config(dir.path(), 100, 30, &config);
    h.run_cycles(4);
    assert_eq!(ring_count(&h, "kairn-started"), 1, "{:?}", ring(&h));
}
