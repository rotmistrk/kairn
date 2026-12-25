// Marker for mcp-lint: #[cfg(test)]
//! Todo notes behave like a Markdown file: pipe tables are drawn framed.

mod fixtures;
mod helpers;

use fixtures::runbook::CAPACITY;
use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::TabLabel;

fn open_note(note: &str) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("dummy.txt", "")]);
    let json = serde_json::json!({"version":"2.0","title":"Todo","items":[
        {"title":"Task","completed":"Open","important":false,"folded":false,"note":note,"items":[]}]});
    std::fs::write(dir.path().join(".kairn.todo"), json.to_string()).unwrap();
    let mut h = TestHarness::new(dir.path());
    h.run_cycles(2);
    {
        use kairn::handler::downcast_desktop;
        use kairn::slots::{focus_tab, SlotId};
        if let Some(d) = downcast_desktop(h.program.desktop_mut()) {
            focus_tab(d, SlotId::Left, &TabLabel::new("Todo"));
            d.focus_panel(SlotId::Left as usize);
        }
    }
    h.run_cycles(2);
    h.inject_key(KeyCode::Char('N'), KeyMod::default());
    h.run_cycles(4);
    (dir, h)
}

#[test]
fn note_tables_are_drawn_with_frames() {
    let (_d, h) = open_note(CAPACITY);
    assert!(h.contains("┌"), "framed table expected:\n{}", h.screen_text());
    assert!(!h.contains("|---|---|"), "raw delimiter row hidden");
}

fn colon(h: &mut TestHarness, cmd: &str) {
    h.inject_key(KeyCode::Esc, KeyMod::default());
    h.inject_key(KeyCode::Char(':'), KeyMod::default());
    for c in cmd.chars() {
        h.inject_key(KeyCode::Char(c), KeyMod::default());
    }
    h.inject_key(KeyCode::Enter, KeyMod::default());
    h.run_cycles(3);
}

#[test]
fn md_tables_raw_switches_a_note_to_plain_text() {
    let (_d, mut h) = open_note(CAPACITY);
    colon(&mut h, "md-tables raw");
    assert!(h.contains("|---|---|"), "{}", h.screen_text());
    assert!(!h.contains("┌"));
}

#[test]
fn fmt_aligns_a_note_table() {
    let (_d, mut h) = open_note(CAPACITY);
    colon(&mut h, "fmt");
    let content = {
        use kairn::handler::downcast_desktop;
        use kairn::slots::{find_view_mut, SlotId};
        let d = downcast_desktop(h.program.desktop_mut()).unwrap();
        find_view_mut::<kairn::views::notes::NotesView>(d, SlotId::Center)
            .unwrap()
            .content()
    };
    assert_eq!(content, fixtures::runbook::CAPACITY_ALIGNED);
}

#[test]
fn w_saves_the_note_into_the_todo_file() {
    let (d, mut h) = open_note("hi");
    h.inject_key(KeyCode::Esc, KeyMod::default());
    h.inject_key(KeyCode::Char('A'), KeyMod::default());
    for c in " there".chars() {
        h.inject_key(KeyCode::Char(c), KeyMod::default());
    }
    colon(&mut h, "w");
    h.run_cycles(4);
    let todo = std::fs::read_to_string(d.path().join(".kairn.todo")).unwrap();
    assert!(todo.contains("hi there"), "{todo}");
}

fn note_text(h: &mut TestHarness) -> String {
    use kairn::handler::downcast_desktop;
    use kairn::slots::{find_view_mut, SlotId};
    let d = downcast_desktop(h.program.desktop_mut()).unwrap();
    find_view_mut::<kairn::views::notes::NotesView>(d, SlotId::Center)
        .unwrap()
        .content()
}

#[test]
fn undo_works_in_a_note() {
    let (_d, mut h) = open_note("hi");
    h.inject_key(KeyCode::Esc, KeyMod::default());
    h.inject_key(KeyCode::Char('A'), KeyMod::default());
    h.inject_key(KeyCode::Char('!'), KeyMod::default());
    h.inject_key(KeyCode::Esc, KeyMod::default());
    h.run_cycles(3);
    assert_eq!(note_text(&mut h), "hi!");
    h.inject_key(KeyCode::Char('u'), KeyMod::default());
    h.run_cycles(3);
    assert_eq!(note_text(&mut h), "hi");
}

#[test]
fn set_number_applies_to_a_note() {
    let (_d, mut h) = open_note("hi");
    colon(&mut h, "set number");
    assert!(h.contains("1 hi") || h.contains("1  hi"), "{}", h.screen_text());
}
