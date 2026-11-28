// Marker for mcp-lint: #[cfg(test)]
use std::fs;

use crate::config::load_config_from;
use crate::settings::AppSettings;

fn load(script: &str) -> AppSettings {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let path = dir.path().join("init.tcl");
    fs::write(&path, script).unwrap_or_else(|e| panic!("write: {e}"));
    load_config_from(&path)
}

#[test]
fn tables_are_rendered_at_14_columns_by_default() {
    let s = load("set editor.wrap false\n");
    assert!(s.editor_defaults().md_tables());
    assert_eq!(s.editor_defaults().md_table_min_col(), 14);
}

#[test]
fn both_settings_are_read() {
    let s = load("set md.tables raw\nset md.table-min-col 20\n");
    assert!(!s.editor_defaults().md_tables());
    assert_eq!(s.editor_defaults().md_table_min_col(), 20);
    let s = load("set md.tables rendered\n");
    assert!(s.editor_defaults().md_tables());
}

#[test]
fn bad_values_keep_the_defaults() {
    let s = load("set md.tables fancy\nset md.table-min-col 1\n");
    assert!(s.editor_defaults().md_tables());
    assert_eq!(s.editor_defaults().md_table_min_col(), 14);
    let s = load("set md.table-min-col wide\n");
    assert_eq!(s.editor_defaults().md_table_min_col(), 14);
}
