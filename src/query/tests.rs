// Marker for mcp-lint: #[cfg(test)]
//! Query tests; the files below group them by what they check.

#[path = "query_error_tests.rs"]
mod error_tests;
#[path = "query_fixture.rs"]
mod fixture;
#[path = "query_group_tests.rs"]
mod group_tests;
#[path = "query_select_tests.rs"]
mod select_tests;
#[path = "query_text_tests.rs"]
mod text_tests;
#[path = "query_time_tests.rs"]
mod time_tests;
