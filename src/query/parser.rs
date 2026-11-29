//! Parser — turns query text into a `Query`.

use super::scan::Scanner;

/// Reads a query. `headers` are the column names (empty when the table has
/// no header row) and `ncols` how many columns there are.
pub struct Parser {
    pub(super) scan: Scanner,
    pub(super) headers: Vec<String>,
    pub(super) ncols: usize,
}

impl Parser {
    pub fn new(text: &str, headers: &[String], ncols: usize) -> Self {
        Self {
            scan: Scanner::new(text),
            headers: headers.to_vec(),
            ncols,
        }
    }
}
