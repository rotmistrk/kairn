//! Markdown pipe tables (GFM): parsing, alignment, and `:fmt`.
//!
//! The file keeps one line per row. `:fmt` pads every cell so the
//! columns line up, sizes the delimiter row to the columns, and leaves
//! everything outside the tables untouched.

pub mod align;
pub mod cell_box;
pub mod cell_row;
pub mod cell_text;
pub mod column_kind;
pub mod column_layout;
pub mod doc_format;
pub mod find;
pub mod fit;
pub mod frame;
pub mod render;
pub mod split;
pub mod table;
pub mod table_cache;
pub mod table_layout;
pub mod table_line;
pub mod table_paint;
pub mod table_rows;
pub mod table_styles;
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
