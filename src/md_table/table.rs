//! MdTable — a GFM pipe table: header, column alignments, body rows.

use super::align::Align;
use super::split::{has_pipe, split_row};

/// One pipe table, cells as written (trimmed, escapes kept).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MdTable {
    header: Vec<String>,
    aligns: Vec<Align>,
    rows: Vec<Vec<String>>,
}

impl MdTable {
    /// The table made of `lines`: header, delimiter row, body rows. None
    /// unless the delimiter row is valid and has the header's cell count.
    pub fn parse(lines: &[&str]) -> Option<Self> {
        let [header, delimiter, body @ ..] = lines else {
            return None;
        };
        let header = split_row(header);
        let aligns = parse_delimiter(delimiter)?;
        if aligns.len() != header.len() {
            return None;
        }
        let rows = body.iter().map(|l| split_row(l)).collect();
        Some(Self { header, aligns, rows })
    }

    /// A table made of already split parts.
    pub fn from_parts(header: Vec<String>, aligns: Vec<Align>, rows: Vec<Vec<String>>) -> Self {
        Self { header, aligns, rows }
    }

    /// Alignment of every column of the delimiter row.
    pub fn aligns(&self) -> &[Align] {
        &self.aligns
    }

    /// The cells of table line `line`: 0 is the header, 2 and up the body
    /// rows. The delimiter row (1) has none.
    pub fn cells(&self, line: usize) -> Option<&Vec<String>> {
        match line {
            0 => Some(&self.header),
            1 => None,
            n => self.rows.get(n - 2),
        }
    }

    /// Columns: the widest of the header and every row.
    pub fn ncols(&self) -> usize {
        self.rows.iter().map(Vec::len).fold(self.header.len(), usize::max)
    }

    pub fn header(&self) -> &[String] {
        &self.header
    }

    /// Alignment of column `col` (columns past the delimiter row: Default).
    pub fn align(&self, col: usize) -> Align {
        self.aligns.get(col).copied().unwrap_or(Align::Default)
    }

    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    /// Body row indices (0-based) with more cells than the header.
    pub fn widened_rows(&self) -> Vec<usize> {
        let n = self.header.len();
        (0..self.rows.len()).filter(|&r| self.rows[r].len() > n).collect()
    }

    /// The cells of column `col` in the body, "" where a row is short.
    pub fn column(&self, col: usize) -> impl Iterator<Item = &str> {
        self.rows.iter().map(move |r| r.get(col).map_or("", String::as_str))
    }
}

/// The alignments of a delimiter row, or None when it is not one. It
/// needs an unescaped `|` (a lone `---` is a rule or a heading underline).
pub fn parse_delimiter(line: &str) -> Option<Vec<Align>> {
    if !has_pipe(line) {
        return None;
    }
    split_row(line).iter().map(|c| Align::parse(c)).collect()
}
