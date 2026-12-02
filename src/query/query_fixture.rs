// Marker for mcp-lint: #[cfg(test)]
//! A staff table of 120 people, shared by the query tests.

use crate::query::{run_query, QueryError, QueryResult};

pub const HEADERS: [&str; 7] = ["id", "name", "dept", "salary", "age", "joined", "note"];
pub const ROWS: usize = 120;

const FIRST: [&str; 6] = ["Alice", "Bob", "Chen", "Dara", "Eli", "Fatima"];
const LAST: [&str; 5] = ["Smith", "O'Neil", "Garcia", "Kim", "Brandt-Lee"];
const DEPTS: [&str; 4] = ["eng", "ops", "sales", "hr"];

pub fn headers() -> Vec<String> {
    HEADERS.iter().map(|h| h.to_string()).collect()
}

/// Row `i`: every field follows from `i`, so tests can compute the answer.
pub fn staff_row(i: usize) -> Vec<String> {
    vec![
        i.to_string(),
        format!("{} {}", FIRST[i % 6], LAST[i % 5]),
        DEPTS[i % 4].to_string(),
        (40_000 + (i * 137 % 50) * 1000).to_string(),
        (20 + i % 40).to_string(),
        format!("2021-{:02}-{:02}", 1 + i % 12, 1 + i % 28),
        if i.is_multiple_of(7) {
            String::new()
        } else {
            format!("note {i}")
        },
    ]
}

pub fn staff() -> Vec<Vec<String>> {
    (0..ROWS).map(staff_row).collect()
}

/// Run `text` over the staff table, with its header row.
pub fn select(text: &str) -> Result<QueryResult, QueryError> {
    run_query(text, &headers(), HEADERS.len(), &staff())
}

/// Like [`select`], but the answer must be a result.
pub fn rows(text: &str) -> Vec<Vec<String>> {
    match select(text) {
        Ok(r) => r.rows().to_vec(),
        Err(e) => panic!("{text}: {e}"),
    }
}

/// The first column of every result row.
pub fn first_column(text: &str) -> Vec<String> {
    rows(text).into_iter().map(|r| r[0].clone()).collect()
}
