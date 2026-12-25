// Marker for mcp-lint: #[cfg(test)]
//! The Tcl `grep` command takes the flags M-x grep takes (`-i`, `-w`,
//! `-F`): its words are read as one grep line.

mod fixtures;
mod helpers;

use std::time::{Duration, Instant};

use fixtures::keymap::mx;
use helpers::{tab_text, temp_project, TestHarness};

/// Run cycles until `text` is on the screen (the search runs on a worker
/// thread) or 10 seconds pass.
fn wait_for(h: &mut TestHarness, text: &str) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while Instant::now() < deadline {
        h.run_cycles(1);
        if h.content_contains(text) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    false
}

#[test]
fn tcl_grep_with_minus_i_ignores_case() {
    let dir = temp_project(&[("notes.txt", "Reorder point: 40 pallets\n")]);
    let mut h = TestHarness::with_size(dir.path(), 120, 30);
    h.run_cycles(2);
    // `if` is not an M-x command, so this runs the Tcl grep.
    mx(&mut h, "if 1 {grep -i REORDER}");
    let ring = fixtures::keymap::ring(&h);
    assert!(wait_for(&mut h, "Reorder point"), "{ring:?}\n{}", h.screen_text());
    assert!(
        h.content_contains(&tab_text(&["grep", "-i REORDER"])),
        "the tab names the search: {}",
        h.screen_text()
    );
}
