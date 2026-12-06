// Marker for mcp-lint: #[cfg(test)]
//! Class `tree`: the file tree runs its keys from the live `tree` bindings,
//! including the M-f file-operation prefix.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, status_row};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

const H: u16 = 30;

fn project() -> tempfile::TempDir {
    temp_project(&[
        ("Cargo.toml", "[package]\nname = \"depot\"\nversion = \"0.3.1\"\n"),
        ("README.md", "# depot\n\nStock keeping for the east warehouse.\n"),
    ])
}

/// A harness with the tree focused (F2).
fn tree_focused(dir: &tempfile::TempDir) -> TestHarness {
    let mut h = TestHarness::with_size(dir.path(), 120, H);
    h.run_cycles(2);
    key(&mut h, KeyCode::F(2), KeyMod::NONE);
    h
}

/// Press `moves`, then Enter, and return the tab row (shows the opened file).
fn open_after(h: &mut TestHarness, moves: &[(KeyCode, KeyMod)]) -> String {
    for (code, mods) in moves {
        key(h, *code, *mods);
    }
    key(h, KeyCode::Enter, KeyMod::NONE);
    h.run_cycles(3);
    h.screen_text()
}

#[test]
fn a_key_bound_to_down_moves_like_down() {
    let dir = project();
    let mut by_arrow = tree_focused(&dir);
    let arrow = open_after(&mut by_arrow, &[(KeyCode::Down, KeyMod::NONE)]);
    let mut by_j = tree_focused(&dir);
    mx(&mut by_j, "keymap bind tree J down");
    key(&mut by_j, KeyCode::F(2), KeyMod::NONE);
    let j = open_after(&mut by_j, &[(KeyCode::Char('J'), KeyMod::NONE)]);
    let opened = |screen: &str| screen.contains("Stock keeping") || screen.contains("name = \"depot\"");
    assert!(opened(&arrow), "Down + Enter opens a file:\n{arrow}");
    assert!(opened(&j), "J + Enter opens a file:\n{j}");
    assert_eq!(
        arrow.contains("Stock keeping"),
        j.contains("Stock keeping"),
        "the same file"
    );
}

#[test]
fn the_file_prefix_prefills_the_command_line() {
    let dir = project();
    let mut h = tree_focused(&dir);
    mx(&mut h, "statusbar paging off");
    key(&mut h, KeyCode::F(2), KeyMod::NONE);
    assert!(status_row(&h, H).contains("M-f:File"), "{}", status_row(&h, H));
    key(&mut h, KeyCode::Char('f'), KeyMod::ALT);
    assert!(status_row(&h, H).contains("n:new-file"), "{}", status_row(&h, H));
    key(&mut h, KeyCode::Char('n'), KeyMod::NONE);
    h.run_cycles(2);
    assert!(prefilled(&h, &dir), "{}", status_row(&h, H));
}

/// The M-x line holds `new-file <project dir>/` (its end is visible).
fn prefilled(h: &TestHarness, dir: &tempfile::TempDir) -> bool {
    let name = dir.path().file_name().map(|n| n.to_string_lossy().to_string());
    let row = status_row(h, H);
    name.is_some_and(|n| row.contains(&format!("{n}/")))
}

#[test]
fn a_rebound_command_shows_its_new_keys_and_runs() {
    let dir = project();
    let mut h = tree_focused(&dir);
    mx(&mut h, "keymap unbind tree {M-f n}");
    mx(&mut h, "keymap unbind tree {ƒ n}");
    mx(&mut h, "keymap bind tree {C-o n} new-file");
    mx(&mut h, "statusbar show new-file");
    key(&mut h, KeyCode::F(2), KeyMod::NONE);
    // One shown command under C-o: it is not folded into the prefix.
    assert!(status_row(&h, H).contains("C-o n:new-file"), "{}", status_row(&h, H));
    key(&mut h, KeyCode::Char('o'), KeyMod::CTRL);
    h.run_cycles(2);
    assert!(status_row(&h, H).contains(" n:new-file"), "{}", status_row(&h, H));
    key(&mut h, KeyCode::Char('n'), KeyMod::NONE);
    h.run_cycles(2);
    assert!(prefilled(&h, &dir), "{}", status_row(&h, H));
}
