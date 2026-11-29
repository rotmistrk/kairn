//! CellPos — a place in a table: which line, which cell, how far into the
//! cell's text. Unlike a file column it survives re-aligning the table.

use super::split::{cell_pieces, cell_spans};

/// A position inside a pipe table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellPos {
    line: usize,
    cell: usize,
    offset: usize,
}

impl CellPos {
    /// `offset` counts characters of the cell's text (as written in the file).
    pub fn new(line: usize, cell: usize, offset: usize) -> Self {
        Self { line, cell, offset }
    }

    /// The position of file column `col` in `text`, table line `line`.
    /// A pipe belongs to the cell it closes; padding to the cell it is in.
    pub fn at(text: &str, line: usize, col: usize) -> Self {
        let pieces = cell_pieces(text);
        let spans = cell_spans(text);
        let cell = pieces
            .iter()
            .position(|p| col <= p.end)
            .unwrap_or(pieces.len().saturating_sub(1));
        let offset = spans
            .get(cell)
            .map_or(0, |span| col.saturating_sub(span.start).min(span.len()));
        Self { line, cell, offset }
    }

    /// Line within the table: 0 is the header, 1 the delimiter row.
    pub fn line(&self) -> usize {
        self.line
    }

    pub fn cell(&self) -> usize {
        self.cell
    }

    pub fn offset(&self) -> usize {
        self.offset
    }
}
