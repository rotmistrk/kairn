//! TableLayout — a pipe table fitted to a pane: column widths, wrapped
//! cells, and where each file position falls on screen.
//!
//! Screen positions here are relative to the table's own top-left
//! corner: `row` counts rows of one file line's cells (the frame lines
//! are not counted) and `x` counts columns from the table's left border.

use super::cell_box::CellBox;
use super::cell_text::CellText;
use super::column_layout::ColumnLayout;
use super::fit::{fit_widths, table_width};
use super::split::{cell_pieces, cell_spans};
use super::table::MdTable;
use super::table_line::{LineKind, TableLine};
use super::wrap::widest_line;

/// Narrowest a column can be: room for `---`.
const MIN_TEXT: usize = 3;

/// A table ready to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableLayout {
    widths: Vec<usize>,
    lines: Vec<TableLine>,
}

impl TableLayout {
    /// Lay out `lines` (header, delimiter row, body rows) for a pane
    /// `avail` columns wide. None when they are not a table.
    pub fn build(lines: &[&str], avail: usize, min_col: usize) -> Option<Self> {
        let table = MdTable::parse(lines)?;
        let columns = ColumnLayout::for_table(&table);
        let natural: Vec<usize> = columns
            .iter()
            .enumerate()
            .map(|(c, l)| natural_width(&table, l, c))
            .collect();
        let rigid: Vec<bool> = columns.iter().map(ColumnLayout::is_numeric).collect();
        let widths = fit_widths(&natural, &rigid, avail, min_col);
        let lines = lines
            .iter()
            .enumerate()
            .map(|(i, text)| build_line(text, kind_of(i), &widths, &columns))
            .collect();
        Some(Self { widths, lines })
    }

    pub fn widths(&self) -> &[usize] {
        &self.widths
    }

    pub fn lines(&self) -> &[TableLine] {
        &self.lines
    }

    /// Columns the whole table takes, frame included.
    pub fn width(&self) -> usize {
        table_width(&self.widths)
    }

    /// Screen column of the first text character of column `col`.
    pub fn cell_left(&self, col: usize) -> usize {
        2 + self.widths.iter().take(col).map(|w| w + 3).sum::<usize>()
    }

    /// (row, x) of file column `col` of table line `idx`.
    pub fn locate(&self, idx: usize, col: usize) -> (usize, usize) {
        let line = &self.lines[idx];
        let k = line.cell_at(col);
        match line.cells().get(k) {
            Some(cell) => {
                let (row, x) = cell.locate(col);
                (row, self.cell_left(k) + x)
            }
            None => (0, self.cell_left(k)),
        }
    }

    /// Screen column of the left border of the cell that file column `col`
    /// of table line `idx` is in.
    pub fn cell_border(&self, idx: usize, col: usize) -> usize {
        self.cell_left(self.lines[idx].cell_at(col)) - 2
    }

    /// File column of the character at (`row`, `x`) in table line `idx`.
    pub fn col_at(&self, idx: usize, row: usize, x: usize) -> usize {
        let line = &self.lines[idx];
        let k = (0..self.widths.len())
            .rev()
            .find(|k| self.cell_left(*k) <= x)
            .unwrap_or(0);
        match (line.cells().get(k), line.pieces().get(k)) {
            (Some(cell), Some(_)) => cell.col_at(row, x.saturating_sub(self.cell_left(k))),
            (_, Some(piece)) => piece.start,
            _ => line.len(),
        }
    }
}

fn kind_of(index: usize) -> LineKind {
    match index {
        0 => LineKind::Header,
        1 => LineKind::Delimiter,
        _ => LineKind::Body,
    }
}

/// Widest the column's cells draw: numbers keep their aligned width, text
/// is as wide as its longest line.
fn natural_width(table: &MdTable, layout: &ColumnLayout, col: usize) -> usize {
    if layout.is_numeric() {
        return layout.width();
    }
    let header = table.header().get(col).map_or("", String::as_str);
    std::iter::once(header)
        .chain(table.column(col))
        .map(|raw| widest_line(CellText::parse(raw).chars()))
        .max()
        .unwrap_or(0)
        .max(MIN_TEXT)
}

fn build_line(text: &str, kind: LineKind, widths: &[usize], columns: &[ColumnLayout]) -> TableLine {
    let chars: Vec<char> = text.chars().collect();
    let pieces = cell_pieces(text);
    if kind == LineKind::Delimiter {
        return TableLine::new(kind, pieces, Vec::new(), chars.len());
    }
    let spans = cell_spans(text);
    let cells = (0..widths.len())
        .map(|c| {
            let span = spans.get(c).cloned().unwrap_or(chars.len()..chars.len());
            let raw: String = chars[span.clone()].iter().collect();
            CellBox::new(span, &raw, widths[c], &columns[c], kind == LineKind::Header)
        })
        .collect();
    TableLine::new(kind, pieces, cells, chars.len())
}

#[cfg(test)]
#[path = "table_layout_tests.rs"]
mod tests;
