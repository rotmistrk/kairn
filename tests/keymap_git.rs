// Marker for mcp-lint: #[cfg(test)]
//! Class `git`: the `git.*` settings move the default keys, and the help
//! page lists the live bindings.

mod fixtures;
mod helpers;

use std::fs;

use fixtures::keymap::{mx, ring_has};
use helpers::{temp_project, TestHarness};

#[test]
fn git_settings_move_the_default_keys() {
    let dir = temp_project(&[("src/lib.rs", "pub fn reorder_point() -> u32 { 40 }\n")]);
    let config = dir.path().join("git-keys.tcl");
    fs::write(&config, "set git.stage S\nset git.commit C-k\n").unwrap_or_else(|e| panic!("{e}"));
    let mut h = TestHarness::with_config(dir.path(), 120, 30, &config);
    h.run_cycles(2);
    mx(&mut h, "keymap list git");
    assert!(ring_has(&h, &["{S stage}", "{C-k commit}", "{u unstage}"]));
    assert!(!ring_has(&h, &["{s stage}"]), "s is no longer stage");
}

#[test]
fn the_git_help_page_lists_the_live_bindings() {
    let dir = temp_project(&[("README.md", "# depot\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 30);
    h.run_cycles(2);
    mx(&mut h, "keymap bind git a stage");
    mx(&mut h, "help git");
    let screen = h.screen_text();
    assert!(
        screen.contains("s, a") && screen.contains("stage — Stage the file"),
        "{screen}"
    );
}
