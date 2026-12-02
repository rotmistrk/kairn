//! Writing the table, or a query result, to another file.

use std::fs;
use std::path::Path;

use super::CsvView;
use crate::csv_parse::{self, CsvPrelude};

impl CsvView {
    /// Write what the view shows to `target`: a query result is written
    /// with its column names, the whole table as it would be saved. The
    /// delimiter follows the target's extension (`.tsv` tabs, `.csv`
    /// commas), else the view's own. An existing file is only replaced when
    /// `overwrite` is set. `shown` is the name as typed, for messages. The view's file and unsaved state do not change.
    pub(crate) fn export_to(&self, target: &Path, shown: &str, overwrite: bool) -> Result<String, String> {
        if target.exists() && !overwrite {
            return Err(format!("{shown} exists; :w! {shown} replaces it"));
        }
        let delimiter = delimiter_for(target, self.delimiter);
        let text = if self.in_query() {
            csv_parse::serialize(&CsvPrelude::default(), self.headers.as_deref(), &self.rows, delimiter)
        } else {
            csv_parse::serialize(&self.prelude, self.headers.as_deref(), &self.rows, delimiter)
        };
        fs::write(target, text).map_err(|e| format!("Could not write {shown}: {e}"))?;
        let what = if self.in_query() {
            "result"
        } else {
            "table"
        };
        Ok(format!("Wrote the {what} ({} rows) to {shown}", self.rows.len()))
    }
}

fn delimiter_for(target: &Path, own: char) -> char {
    match target.extension().and_then(|e| e.to_str()) {
        Some("tsv" | "tab") => '\t',
        Some("csv") => ',',
        _ => own,
    }
}
