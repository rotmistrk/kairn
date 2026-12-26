// Marker for mcp-lint: #[cfg(test)]
use std::fs;
use std::time::Duration;

use crate::config::load_config_from;
use crate::settings::{AppSettings, EvalLimits, LogPages, McpSearchSettings};

fn load(script: &str) -> AppSettings {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let path = dir.path().join("init.tcl");
    fs::write(&path, script).unwrap_or_else(|e| panic!("write: {e}"));
    load_config_from(&path)
}

#[test]
fn defaults_apply_when_nothing_is_set() {
    let s = load("set editor.wrap false\n");
    assert_eq!(s.undo_memory_bytes(), 128 * 1024 * 1024);
    assert_eq!(s.structured_max_bytes(), 10 * 1024 * 1024);
    assert_eq!(s.log_pages(), LogPages::new(200, 400));
    assert_eq!(s.mcp_search(), McpSearchSettings::new(Duration::from_secs(3), 500, 8));
}

#[test]
fn every_limit_is_read_from_the_config() {
    let s = load(
        "# Large data sets, slow network disk.\n\
         set undo.memory-mb 512\n\
         set structured.max-file-mb 64\n\
         set git.log-page 1000\n\
         set git.log-more 2000\n\
         set mcp.search-wait-ms 10000\n\
         set mcp.search-limit 2000\n\
         set mcp.search-tasks 3\n",
    );
    assert_eq!(s.undo_memory_bytes(), 512 * 1024 * 1024);
    assert_eq!(s.structured_max_bytes(), 64 * 1024 * 1024);
    assert_eq!(s.log_pages(), LogPages::new(1000, 2000));
    assert_eq!(s.mcp_search(), McpSearchSettings::new(Duration::from_secs(10), 2000, 3));
}

#[test]
fn bad_values_keep_the_defaults() {
    let s = load(
        "set undo.memory-mb lots\n\
         set git.log-page -5\n\
         set mcp.search-limit 2.5\n",
    );
    assert_eq!(s.undo_memory_bytes(), 128 * 1024 * 1024);
    assert_eq!(s.log_pages().first(), 200);
    assert_eq!(s.mcp_search().reply_limit(), 500);
}

#[test]
fn zero_means_the_smallest_useful_value() {
    let s = load(
        "set undo.memory-mb 0\n\
         set git.log-page 0\n\
         set mcp.search-wait-ms 0\n\
         set mcp.search-tasks 0\n",
    );
    // No budget still keeps one undo step (see UndoStack).
    assert_eq!(s.undo_memory_bytes(), 0);
    assert_eq!(s.log_pages().first(), 1);
    assert_eq!(s.mcp_search().wait(), Duration::ZERO);
    assert_eq!(s.mcp_search().max_tasks(), 1);
}

#[test]
fn the_eval_limits_are_read_from_the_config() {
    assert_eq!(load("").mcp_eval(), EvalLimits::default());
    let s = load("set mcp.eval-commands 5000\nset mcp.eval-ms 250\n");
    assert_eq!(s.mcp_eval(), EvalLimits::new(5000, Duration::from_millis(250)));
}
