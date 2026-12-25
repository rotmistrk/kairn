// Marker for mcp-lint: #[cfg(test)]
//! Class `todo`: the panel's keys and its status bar labels come from the
//! live bindings.

mod fixtures;
mod helpers;

use fixtures::keymap::{mx, status_row};
use fixtures::keys::key;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::TabLabel;

const H: u16 = 24;

fn todo_file(titles: &[&str]) -> String {
    let items: Vec<String> = titles
        .iter()
        .map(|t| format!(r#"{{"title":"{t}","completed":"Open","important":false,"folded":false,"items":[]}}"#))
        .collect();
    format!(r#"{{"version":"2.0","title":"Todo","items":[{}]}}"#, items.join(","))
}

fn focus_todo(h: &mut TestHarness) {
    use kairn::handler::downcast_desktop;
    use kairn::slots::{focus_tab, SlotId};
    if let Some(d) = downcast_desktop(h.program.desktop_mut()) {
        focus_tab(d, SlotId::Left, &TabLabel::new("Todo"));
        d.focus_panel(SlotId::Left as usize);
    }
    h.run_cycles(2);
}

fn start(titles: &[&str]) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("notes.md", "# Sprint 14\n")]);
    std::fs::write(dir.path().join(".kairn.todo"), todo_file(titles)).unwrap_or_else(|e| panic!("{e}"));
    let h = TestHarness::with_size(dir.path(), 120, H);
    (dir, h)
}

#[test]
fn a_rebound_key_adds_an_item_and_the_old_one_does_not() {
    let (_dir, mut h) = start(&["ship picking report"]);
    mx(&mut h, "keymap unbind todo n");
    mx(&mut h, "keymap bind todo a new-sibling");
    focus_todo(&mut h);
    key(&mut h, KeyCode::Char('n'), KeyMod::NONE);
    assert!(
        !h.screen_text().contains("<new task>"),
        "n is unbound:\n{}",
        h.screen_text()
    );
    key(&mut h, KeyCode::Char('a'), KeyMod::NONE);
    key(&mut h, KeyCode::Esc, KeyMod::NONE);
    h.run_cycles(2);
    let saved = std::fs::read_to_string(_dir.path().join(".kairn.todo")).unwrap_or_default();
    assert_eq!(saved.matches("\"title\"").count(), 3, "a added an item: {saved}");
}

#[test]
fn the_status_labels_show_the_live_keys() {
    let (_dir, mut h) = start(&["call the forklift vendor"]);
    focus_todo(&mut h);
    assert!(status_row(&h, H).contains("i:▶"), "{}", status_row(&h, H));
    mx(&mut h, "keymap unbind todo i");
    mx(&mut h, "keymap bind todo w progress");
    focus_todo(&mut h);
    let row = status_row(&h, H);
    assert!(row.contains("w:▶") && !row.contains("i:▶"), "{row}");
}
