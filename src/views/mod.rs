//! Application views — concrete View implementations for kairn.

pub mod clipboard_viewer;
pub mod csv_view;
pub mod diff_view;
pub mod editor;
pub mod git_changes;
pub mod git_log;
mod git_log_draw;
mod git_log_keys;
pub mod help;
pub mod kiro_dormant;
pub(crate) mod list_window;
pub mod messages;
pub mod notes;
pub mod problems;
pub mod result_entry;
pub mod results;
pub(crate) mod save_report;
pub mod scroll_map;
pub(crate) mod scroll_util;
pub mod search_replace;
pub mod struct_view;
pub mod terminal;
pub mod todo_tree;
pub mod tree;
pub mod tree_colors;
mod tree_handlers;
pub mod welcome;
