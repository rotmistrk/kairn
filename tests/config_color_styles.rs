// Marker for mcp-lint: #[cfg(test)]
//! A chrome style of one color ("8", no background or attributes) is valid:
//! it used to crash kairn at start (slice past the end).

mod helpers;

use std::fs;

use helpers::{temp_project, TestHarness};

#[test]
fn a_style_with_only_a_foreground_starts_kairn() {
    let dir = temp_project(&[("README.md", "# depot\n")]);
    let config = dir.path().join("colors.tcl");
    let styles = "set color.chrome.scrollbar_track \"8\"\nset color.chrome.status_bar \"7 p:236\"\n";
    fs::write(&config, styles).unwrap_or_else(|e| panic!("{e}"));
    let mut h = TestHarness::with_config(dir.path(), 100, 24, &config);
    h.run_cycles(2);
    assert!(h.contains("F1:Help"), "kairn is up:\n{}", h.screen_text());
}
