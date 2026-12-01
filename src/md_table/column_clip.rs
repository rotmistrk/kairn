//! ColumnClip — columns taken out of a table, kept to paste elsewhere.

use super::align::Align;

/// Columns of a table: the header cell and body cells of each column row
/// by row, and their alignments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnClip {
    /// Row by row: the header row first, then the body rows.
    rows: Vec<Vec<String>>,
    aligns: Vec<Align>,
}

impl ColumnClip {
    pub fn new(rows: Vec<Vec<String>>, aligns: Vec<Align>) -> Self {
        Self { rows, aligns }
    }

    /// The header row, then the body rows.
    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }

    pub fn aligns(&self) -> &[Align] {
        &self.aligns
    }

    /// How many columns.
    pub fn width(&self) -> usize {
        self.aligns.len()
    }

    /// The columns as text, one `| a | b |` line per row, for the register
    /// (pasting them anywhere but into a table gives this text).
    pub fn text(&self) -> String {
        let lines: Vec<String> = self.rows.iter().map(|row| format!("| {} |", row.join(" | "))).collect();
        lines.join("\n")
    }
}
