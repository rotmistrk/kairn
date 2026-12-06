// Marker for mcp-lint: #[cfg(test)]
//! `statusbar verbosity` and `-short`: labels in their long, short or
//! keys-only form; with `auto` a narrow bar shortens labels before it
//! hides any, and an opened menu always has the long labels.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, ring_has, status_row};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};

const H: u16 = 30;

fn start(width: u16) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("pick.txt", "aisle 4, bin 12\n")]);
    let mut h = TestHarness::with_size(dir.path(), width, H);
    h.run_cycles(2);
    (dir, h)
}

fn bar(h: &TestHarness) -> String {
    status_row(h, H)
}

#[test]
fn abbr_shows_only_the_keys() {
    let (_dir, mut h) = start(120);
    mx(&mut h, "statusbar verbosity abbr");
    let row = bar(&h);
    assert!(row.contains("F1  F5  F6  C-q  C-w…"), "{row}");
    assert!(!row.contains("Help"), "{row}");
    mx(&mut h, "statusbar verbosity expanded");
    assert!(bar(&h).contains("F1:Help"), "{}", bar(&h));
}

#[test]
fn compact_uses_the_short_labels_of_entries_and_bindings() {
    let (_dir, mut h) = start(120);
    mx(&mut h, "statusbar show help -label {~%k~:Help} -short {~%k~:?}");
    mx(
        &mut h,
        "keymap bind global F9 build -label {~%k~:Build} -short {~%k~:B}",
    );
    mx(&mut h, "statusbar show build");
    mx(&mut h, "statusbar verbosity compact");
    let row = bar(&h);
    assert!(row.contains("F1:?") && row.contains("F9:B"), "{row}");
    assert!(row.contains("C-q:Quit"), "no short label: the long one: {row}");
}

#[test]
fn auto_shortens_low_priorities_before_hiding_any() {
    let (_dir, mut h) = start(70);
    let row = bar(&h);
    assert!(row.contains("C-q:Quit"), "priority 9 keeps its label: {row}");
    assert!(
        row.contains("F5") && !row.contains("F5:Zoom"),
        "priority 5 is keys only: {row}"
    );
    mx(&mut h, "statusbar verbosity expanded");
    assert!(!bar(&h).contains("F5"), "fixed: it hides instead: {}", bar(&h));
}

#[test]
fn an_opened_menu_has_the_long_labels() {
    let (_dir, mut h) = start(120);
    mx(&mut h, "statusbar verbosity abbr");
    mx(&mut h, "statusbar paging off");
    key(&mut h, KeyCode::Char('w'), KeyMod::CTRL);
    h.run_cycles(1);
    assert!(bar(&h).contains("s:split-h"), "{}", bar(&h));
}

#[test]
fn a_bad_verbosity_is_an_error_that_names_the_choices() {
    let (_dir, mut h) = start(120);
    mx(&mut h, "statusbar verbosity tiny");
    assert!(ring_has(
        &h,
        &["statusbar verbosity", "tiny", "auto, expanded, compact, abbr"]
    ));
}
