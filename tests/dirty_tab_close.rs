// Marker for mcp-lint: #[cfg(test)]
//! Closing a tab with unsaved changes asks first, for text, CSV and JSON
//! tabs alike. `y` saves, `n` discards, Esc keeps the tab.

mod fixtures;
mod helpers;

use fixtures::keys::{colon, escape, key, keys};
use fixtures::session::{open_session, Session};
use fixtures::tabs::{center_tabs, tabs_for};
use kairn::commands::{CM_APP_QUIT, CM_TAB_CLOSE};
use txv_core::event::{KeyCode, KeyMod};

const ASK: &str = "Save changes?";

fn accounts() -> String {
    let mut csv = String::from("id,owner,plan,seats\n");
    for i in 0..200 {
        csv.push_str(&format!("{i},owner{i},{},{}\n", ["free", "team"][i % 2], 1 + i % 40));
    }
    csv
}

fn services_json() -> String {
    let items: Vec<String> = (0..30)
        .map(|i| format!(r#"{{"name": "svc-{i}", "port": {}, "tags": ["a", "b"]}}"#, 8000 + i))
        .collect();
    format!("{{\"services\": [{}]}}\n", items.join(", "))
}

fn csv_session() -> Session {
    open_session("accounts.csv", &accounts(), 120, 30)
}

/// Change the first cell of the CSV table to `Z<old>`.
fn edit_first_cell(s: &mut Session) {
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    key(&mut s.h, KeyCode::Home, KeyMod::default());
    s.h.inject_str("Z");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
}

fn close_tab(s: &mut Session) {
    s.h.dispatch_command(CM_TAB_CLOSE, None);
    s.h.run_cycles(3);
}

fn open_here(s: &mut Session) -> bool {
    tabs_for(&center_tabs(&mut s.h), &s.file) > 0
}

#[test]
fn a_dirty_csv_tab_asks_and_escape_keeps_it() {
    let mut s = csv_session();
    let before = s.on_disk();
    edit_first_cell(&mut s);
    close_tab(&mut s);
    assert!(s.h.screen_text().contains(ASK), "asks:\n{}", s.h.screen_text());
    assert!(open_here(&mut s));
    escape(&mut s.h);
    assert!(open_here(&mut s), "Esc keeps the tab");
    assert!(s.h.screen_text().contains("Z0"), "the edit is still there");
    assert_eq!(s.on_disk(), before, "nothing written");
}

#[test]
fn y_saves_the_csv_table_and_closes_the_tab() {
    let mut s = csv_session();
    edit_first_cell(&mut s);
    close_tab(&mut s);
    keys(&mut s.h, "y");
    s.h.run_cycles(3);
    assert!(!open_here(&mut s), "tab closed");
    assert!(
        s.on_disk().starts_with("id,owner,plan,seats\nZ0,owner0,free,1\n"),
        "saved"
    );
}

#[test]
fn n_discards_the_csv_edit_and_closes_the_tab() {
    let mut s = csv_session();
    let before = s.on_disk();
    edit_first_cell(&mut s);
    close_tab(&mut s);
    keys(&mut s.h, "n");
    s.h.run_cycles(3);
    assert!(!open_here(&mut s));
    assert_eq!(s.on_disk(), before);
}

#[test]
fn a_clean_csv_tab_closes_without_a_question() {
    let mut s = csv_session();
    close_tab(&mut s);
    assert!(!open_here(&mut s));
    assert!(!s.h.screen_text().contains(ASK));
}

#[test]
fn edits_hidden_behind_a_query_result_still_count() {
    let mut s = csv_session();
    edit_first_cell(&mut s);
    colon(&mut s.h, "select $plan, count()");
    close_tab(&mut s);
    assert!(s.h.screen_text().contains(ASK), "asks:\n{}", s.h.screen_text());
    keys(&mut s.h, "y");
    s.h.run_cycles(3);
    assert!(!open_here(&mut s));
    let saved = s.on_disk();
    assert!(
        saved.starts_with("id,owner,plan,seats\nZ0,"),
        "the table is saved, not the result"
    );
    assert_eq!(saved.lines().count(), 201);
}

#[test]
fn a_dirty_json_tab_asks_and_each_answer_works() {
    for (answer, written) in [("y", true), ("n", false)] {
        let mut s = open_session("services.json", &services_json(), 120, 30);
        let before = s.on_disk();
        keys(&mut s.h, "jjc");
        close_tab(&mut s);
        assert!(s.h.screen_text().contains(ASK), "asks:\n{}", s.h.screen_text());
        keys(&mut s.h, answer);
        s.h.run_cycles(3);
        assert!(!open_here(&mut s), "{answer}: tab closed");
        assert_eq!(s.on_disk() != before, written, "{answer}: file changed or not");
    }
}

#[test]
fn a_text_tab_with_autosave_on_saves_when_it_closes() {
    let mut s = open_session("notes.txt", "alpha\nbeta\n", 100, 30);
    keys(&mut s.h, "ix");
    escape(&mut s.h);
    close_tab(&mut s);
    assert!(!s.h.screen_text().contains(ASK), "autosave is on: no question");
    assert!(!open_here(&mut s));
    assert_eq!(s.on_disk(), "xalpha\nbeta\n");
}

#[test]
fn quitting_with_a_dirty_csv_tab_warns() {
    let mut s = csv_session();
    edit_first_cell(&mut s);
    s.h.dispatch_command(CM_APP_QUIT, None);
    s.h.run_cycles(3);
    assert!(s.h.screen_text().contains("Unsaved changes"), "{}", s.h.screen_text());
}
