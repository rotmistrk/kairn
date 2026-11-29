// Marker for mcp-lint: #[cfg(test)]
//! Autosave of CSV tables and JSON trees: separate settings, off by default,
//! a write after the delay, nothing while a query result hides the table,
//! and no lost edits when a write fails or the tab closes.

mod fixtures;
mod helpers;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::thread::sleep;
use std::time::Duration;

use fixtures::keys::{colon, key, keys};
use fixtures::session::{open_session_with, Session};
use fixtures::tabs::{center_tabs, tabs_for};
use kairn::commands::CM_TAB_CLOSE;
use kairn::settings::AutosaveSettings;
use txv_core::event::{KeyCode, KeyMod};

const DELAY: Duration = Duration::from_secs(1);
const PAST_DELAY: Duration = Duration::from_millis(1300);

fn accounts() -> String {
    let mut csv = String::from("id,owner,plan,seats\n");
    for i in 0..200 {
        csv.push_str(&format!("{i},owner{i},{},{}\n", ["free", "team"][i % 2], 1 + i % 40));
    }
    csv
}

fn services_json() -> String {
    let items: Vec<String> = (0..20)
        .map(|i| format!(r#"{{"name": "svc-{i}", "port": {}}}"#, 8000 + i))
        .collect();
    format!("{{\"services\": [{}]}}\n", items.join(", "))
}

fn on() -> AutosaveSettings {
    AutosaveSettings::new(true, DELAY)
}

fn csv(csv_setting: AutosaveSettings) -> Session {
    open_session_with("accounts.csv", &accounts(), 120, 30, |h| {
        h.state.settings_mut().set_csv_autosave(csv_setting);
    })
}

fn edit_first_cell(s: &mut Session) {
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
    key(&mut s.h, KeyCode::Home, KeyMod::default());
    s.h.inject_str("Z");
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
}

/// Let `wait` pass, with the ticks that autosave runs on.
fn wait(s: &mut Session, wait: Duration) {
    sleep(wait);
    s.h.run_cycles(4);
}

fn open_here(s: &mut Session) -> bool {
    tabs_for(&center_tabs(&mut s.h), &s.file) > 0
}

#[test]
fn autosave_is_off_unless_the_setting_is_on() {
    let mut s = csv(AutosaveSettings::new(false, DELAY));
    let before = s.on_disk();
    edit_first_cell(&mut s);
    wait(&mut s, PAST_DELAY);
    assert_eq!(s.on_disk(), before);
}

#[test]
fn a_csv_edit_is_written_after_the_delay_and_not_before() {
    let mut s = csv(on());
    let before = s.on_disk();
    edit_first_cell(&mut s);
    s.h.run_cycles(4);
    assert_eq!(s.on_disk(), before, "not yet");
    wait(&mut s, PAST_DELAY);
    assert!(s.on_disk().starts_with("id,owner,plan,seats\nZ0,owner0,free,1\n"));
    assert!(!s.h.screen_text().contains("accounts.csv •"), "the tab is clean again");
}

#[test]
fn the_json_setting_is_separate_from_the_csv_one() {
    let mut s = open_session_with("services.json", &services_json(), 120, 30, |h| {
        h.state.settings_mut().set_csv_autosave(on());
    });
    let before = s.on_disk();
    keys(&mut s.h, "jjc");
    wait(&mut s, PAST_DELAY);
    assert_eq!(s.on_disk(), before, "only csv.autosave is on");

    let mut j = open_session_with("services.json", &services_json(), 120, 30, |h| {
        h.state.settings_mut().set_json_autosave(on());
    });
    keys(&mut j.h, "jjc");
    wait(&mut j, PAST_DELAY);
    assert_ne!(j.on_disk(), before, "json.autosave wrote the tree");
}

#[test]
fn a_query_result_holds_the_write_back_until_the_table_is_shown() {
    let mut s = csv(on());
    let before = s.on_disk();
    edit_first_cell(&mut s);
    colon(&mut s.h, "select $plan, count()");
    wait(&mut s, PAST_DELAY);
    assert_eq!(s.on_disk(), before, "the result is on screen");
    colon(&mut s.h, "noselect");
    wait(&mut s, PAST_DELAY);
    assert!(
        s.on_disk().starts_with("id,owner,plan,seats\nZ0,"),
        "written once the table is back"
    );
}

#[test]
fn a_failed_write_is_reported_keeps_the_edit_and_retries() {
    let mut s = csv(on());
    edit_first_cell(&mut s);
    let locked = fs::Permissions::from_mode(0o444);
    fs::set_permissions(&s.file, locked).unwrap_or_else(|e| panic!("chmod: {e}"));
    wait(&mut s, PAST_DELAY);
    assert!(
        s.h.screen_text().contains("Could not save accounts.csv"),
        "{}",
        s.h.screen_text()
    );
    assert!(s.h.screen_text().contains("Z0"), "the edit is still in the table");
    let writable = fs::Permissions::from_mode(0o644);
    fs::set_permissions(&s.file, writable).unwrap_or_else(|e| panic!("chmod: {e}"));
    wait(&mut s, PAST_DELAY);
    assert!(
        s.on_disk().starts_with("id,owner,plan,seats\nZ0,"),
        "the retry wrote it"
    );
}

#[test]
fn closing_with_autosave_on_saves_without_asking() {
    let mut s = csv(on());
    edit_first_cell(&mut s);
    s.h.dispatch_command(CM_TAB_CLOSE, None);
    s.h.run_cycles(3);
    assert!(!s.h.screen_text().contains("Save changes?"));
    assert!(!open_here(&mut s));
    assert!(s.on_disk().starts_with("id,owner,plan,seats\nZ0,"));
}

#[test]
fn closing_keeps_the_tab_when_the_save_fails() {
    let mut s = csv(on());
    edit_first_cell(&mut s);
    let locked = fs::Permissions::from_mode(0o444);
    fs::set_permissions(&s.file, locked).unwrap_or_else(|e| panic!("chmod: {e}"));
    s.h.dispatch_command(CM_TAB_CLOSE, None);
    s.h.run_cycles(3);
    assert!(open_here(&mut s), "the edit would be lost");
    assert!(s.h.screen_text().contains("Save failed"), "{}", s.h.screen_text());
}
