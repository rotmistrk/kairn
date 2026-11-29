// Marker for mcp-lint: #[cfg(test)]
use std::fs;
use std::time::Duration;

use crate::autosave_settings::AutosaveSettings;
use crate::config::load_config_from;
use crate::settings::AppSettings;

fn load(script: &str) -> AppSettings {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let path = dir.path().join("init.tcl");
    fs::write(&path, script).unwrap_or_else(|e| panic!("write: {e}"));
    load_config_from(&path)
}

#[test]
fn autosave_is_off_by_default_for_tables_and_trees() {
    let s = load("set editor.wrap false\n");
    assert!(!s.csv_autosave().enabled());
    assert!(!s.json_autosave().enabled());
    assert_eq!(s.csv_autosave().delay(), Duration::from_secs(5));
}

#[test]
fn the_two_kinds_are_set_apart() {
    let s = load("set csv.autosave true\nset csv.autosave-delay 12\nset json.autosave-delay 30\n");
    assert_eq!(s.csv_autosave(), AutosaveSettings::new(true, Duration::from_secs(12)));
    assert_eq!(s.json_autosave(), AutosaveSettings::new(false, Duration::from_secs(30)));
}

#[test]
fn bad_values_keep_the_defaults() {
    let s = load("set csv.autosave maybe\nset csv.autosave-delay 0\nset json.autosave-delay soon\n");
    assert!(!s.csv_autosave().enabled());
    assert_eq!(s.csv_autosave().delay(), Duration::from_secs(5));
    assert_eq!(s.json_autosave().delay(), Duration::from_secs(5));
}

#[test]
fn turning_table_autosave_on_leaves_the_editor_setting_alone() {
    let before = load("set editor.wrap false\n").editor_defaults().autosave();
    let s = load("set csv.autosave true\n");
    assert!(s.csv_autosave().enabled());
    assert_eq!(s.editor_defaults().autosave(), before);
}
