//! TableLine — one file line of a rendered table.

use std::ops::Range;

use super::cell_box::CellBox;

/// What a table line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Header,
    /// The `|---|---|` row, drawn as the frame line under the header.
    Delimiter,
    Body,
}

/// A line's cells wrapped for the columns, and the pieces of the file
/// line they came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableLine {
    kind: LineKind,
    /// Between-pipes ranges of the file line, one per cell it really has.
    pieces: Vec<Range<usize>>,
    /// One per table column (empty cells fill short lines); none for the
    /// delimiter row.
    cells: Vec<CellBox>,
    /// Length of the file line in characters.
    len: usize,
}

impl TableLine {
    pub fn new(kind: LineKind, pieces: Vec<Range<usize>>, cells: Vec<CellBox>, len: usize) -> Self {
        Self {
            kind,
            pieces,
            cells,
            len,
        }
    }

    pub fn kind(&self) -> LineKind {
        self.kind
    }

    pub fn cells(&self) -> &[CellBox] {
        &self.cells
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn pieces(&self) -> &[Range<usize>] {
        &self.pieces
    }

    /// Screen rows of the line's cells (at least 1).
    pub fn height(&self) -> usize {
        self.cells.iter().map(CellBox::height).max().unwrap_or(1)
    }

    /// Index of the cell that file column `col` belongs to: the one whose
    /// piece it is in, a pipe counting for the cell it closes.
    pub fn cell_at(&self, col: usize) -> usize {
        self.pieces
            .iter()
            .position(|p| col <= p.end)
            .unwrap_or(self.pieces.len().saturating_sub(1))
    }
}
