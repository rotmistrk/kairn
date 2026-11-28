//! CsvPrelude — the block of `#` lines at the top of a CSV/TSV file.
//!
//! Exported data often starts with comment lines: a title, the export date,
//! and the column names behind a `#` (`#id,name,salary`). The prelude keeps
//! those lines out of the table and writes them back unchanged on save.
//! Among them, the line with as many fields as the table has columns
//! (split on the file's delimiter) names the columns, whether it comes
//! first or after the other comments.

use crate::csv_parse::parse;
use crate::csv_write::serialize_row;

/// Leading `#` lines, and which of them (if any) holds the column names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CsvPrelude {
    /// The lines as read, without line endings.
    lines: Vec<String>,
    /// Index into `lines` of the header line.
    header_at: Option<usize>,
    /// Column names as read from the header line, to tell whether they changed.
    header_read: Vec<String>,
}

impl CsvPrelude {
    /// Split off the leading `#` lines of `text`; returns them and the rest.
    pub fn split(text: &str) -> (Self, &str) {
        let mut lines = Vec::new();
        let mut rest = text;
        while rest.starts_with('#') {
            let (line, after) = rest.split_once('\n').unwrap_or((rest, ""));
            lines.push(line.strip_suffix('\r').unwrap_or(line).to_string());
            rest = after;
        }
        let prelude = Self {
            lines,
            ..Self::default()
        };
        (prelude, rest)
    }

    /// Take the column names from the `#` line whose field count (split on
    /// `delimiter`) equals the table's `ncols`; the first such line wins.
    /// A comment that merely contains the delimiter ("# HR export, Q3")
    /// has another field count, so it is never taken for the header.
    pub fn take_header(&mut self, delimiter: char, ncols: usize) -> Option<Vec<String>> {
        if ncols < 2 {
            return None;
        }
        let (at, fields) = self
            .lines
            .iter()
            .map(|line| header_fields(line, delimiter))
            .enumerate()
            .find(|(_, fields)| fields.len() == ncols)?;
        self.header_at = Some(at);
        self.header_read = fields.clone();
        Some(fields)
    }

    /// True when the column names live in a `#` line.
    pub fn has_header(&self) -> bool {
        self.header_at.is_some()
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Write the prelude: every line as read, except a header line whose
    /// names were edited, which is rewritten (same `#` prefix) from `headers`.
    pub fn write(&self, out: &mut String, headers: Option<&[String]>, delimiter: char) {
        for (i, line) in self.lines.iter().enumerate() {
            match headers {
                Some(names) if Some(i) == self.header_at && names != self.header_read.as_slice() => {
                    out.push_str(comment_prefix(line));
                    serialize_row(out, names, delimiter);
                }
                _ => {
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
    }
}

/// `#` and the blanks after it.
fn comment_prefix(line: &str) -> &str {
    let body = line.trim_start_matches('#').trim_start();
    &line[..line.len() - body.len()]
}

/// The fields of a `#` line, trimmed.
fn header_fields(line: &str, delimiter: char) -> Vec<String> {
    let body = &line[comment_prefix(line).len()..];
    parse(body, delimiter)
        .into_iter()
        .next()
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.trim().to_string())
        .collect()
}

#[cfg(test)]
#[path = "csv_prelude_tests.rs"]
mod tests;
