// Marker for mcp-lint: #[cfg(test)]
//! Editing a todo note with characters wider than one byte (`◒`, `₁`, `…`)
//! and pipes: Backspace over them crashed kairn.

mod helpers;

use helpers::{temp_project, TestHarness};
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::TabLabel;

const NOTE: &str = "# Kiro tab cleanup\n\nNow it looks a bit strange:\n\n2. would be great";

fn open_note(note: &str) -> (tempfile::TempDir, TestHarness) {
    let dir = temp_project(&[("dummy.txt", "")]);
    let json = serde_json::json!({"version":"2.0","title":"Todo","items":[
        {"title":"Task","completed":"Open","important":false,"folded":false,"note":note,"items":[]}]});
    std::fs::write(dir.path().join(".kairn.todo"), json.to_string()).unwrap();
    let mut h = TestHarness::with_size(dir.path(), 100, 30);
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

fn key(h: &mut TestHarness, code: KeyCode) {
    h.inject_key(code, KeyMod::default());
    h.run_cycles(1);
}

#[test]
fn backspace_over_wide_characters_in_a_note() {
    let (_d, mut h) = open_note(NOTE);
    key(&mut h, KeyCode::Char('G'));
    key(&mut h, KeyCode::Char('A'));
    for ch in "|working ◒₁ …|".chars() {
        key(&mut h, KeyCode::Char(ch));
    }
    assert!(h.content_contains("great|working ◒₁ …|"), "{}", h.screen_text());
    for _ in 0..4 {
        key(&mut h, KeyCode::Backspace);
    }
    key(&mut h, KeyCode::Esc);
    assert!(h.content_contains("great|working ◒"), "{}", h.screen_text());
    assert!(!h.content_contains("◒₁"), "{}", h.screen_text());
}
