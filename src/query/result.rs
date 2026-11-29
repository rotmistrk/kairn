//! QueryResult — the table a query produces.

/// Column names, rows of text, and what went wrong quietly on the way.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryResult {
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    bad_times: usize,
}

impl QueryResult {
    pub fn new(headers: Vec<String>, rows: Vec<Vec<String>>, bad_times: usize) -> Self {
        Self {
            headers,
            rows,
            bad_times,
        }
    }

    pub fn headers(&self) -> &[String] {
        &self.headers
    }

    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// Cells `unixt` or `strftime` could not make sense of.
    pub fn bad_times(&self) -> usize {
        self.bad_times
    }

    pub fn into_parts(self) -> (Vec<String>, Vec<Vec<String>>) {
        (self.headers, self.rows)
    }
}
