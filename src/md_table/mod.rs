//! Markdown pipe tables (GFM): parsing, alignment, and `:fmt`.
//!
//! The file keeps one line per row. `:fmt` pads every cell so the
//! columns line up, sizes the delimiter row to the columns, and leaves
//! everything outside the tables untouched.

pub mod align;
pub mod cell_box;
pub mod cell_nav;
pub mod cell_pos;
pub mod cell_row;
pub mod cell_text;
pub mod cell_words;
pub mod column_clip;
pub mod column_kind;
pub mod column_layout;
pub mod doc_format;
pub mod find;
pub mod fit;
pub mod frame;
pub mod ops_columns;
pub mod ops_rows;
pub mod ops_select;
pub mod ops_sort;
pub mod render;
pub mod sort_args;
pub mod split;
pub mod table;
pub mod table_cache;
pub mod table_edit;
pub mod table_key;
pub mod table_layout;
pub mod table_line;
pub mod table_paint;
pub mod table_rows;
pub mod table_styles;
pub mod vertical;
pub mod wrap;
pub mod wrap_row;

pub use doc_format::{MdFormat, Scope};

/// Sample documents shared with the integration tests.
#[cfg(test)]
#[path = "../../tests/fixtures/runbook.rs"]
mod test_fixture;

#[cfg(test)]
mod test_apply;

#[cfg(test)]
#[path = "md_table_parse_tests.rs"]
mod parse_tests;

#[cfg(test)]
#[path = "md_table_format_tests.rs"]
mod format_tests;

#[cfg(test)]
#[path = "md_table_ops_tests.rs"]
mod ops_tests;

#[cfg(test)]
#[path = "md_table_nav_tests.rs"]
mod nav_tests;

#[cfg(test)]
#[path = "md_table_key_tests.rs"]
mod key_tests;

#[cfg(test)]
#[path = "md_table_vertical_tests.rs"]
mod vertical_tests;

#[cfg(test)]
#[path = "md_table_sort_args_tests.rs"]
mod sort_args_tests;

#[cfg(test)]
#[path = "md_table_words_tests.rs"]
mod words_tests;

#[cfg(test)]
#[path = "md_table_select_tests.rs"]
mod select_tests;
