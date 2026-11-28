//! CellBox — one cell of a rendered table: its text wrapped to the column
//! width, padded by the column's alignment.
//!
//! Positions come in two kinds: columns in the file line (what the editor's
//! cursor holds) and (row, x) inside the cell on screen. A column in the
//! file maps through the cell's text: file column -> offset in the cell's
//! file text -> drawn character -> row and x, and back.

use std::ops::Range;

use super::align::Align;
use super::cell_row::CellRow;
use super::cell_text::CellText;
use super::column_layout::ColumnLayout;
use super::wrap::{index_at, position, text_width, wrap};
use super::wrap_row::WrapRow;

/// The mark drawn at the end of a row whose word was cut.
pub const CUT_MARK: char = '›';

/// One cell, wrapped and padded for its column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellBox {
    span: Range<usize>,
    text: CellText,
    rows: Vec<WrapRow>,
    width: usize,
    align: Align,
    /// A number: its padded text and the columns of padding before it.
    fixed: Option<(Vec<char>, usize)>,
}

impl CellBox {
    /// The cell whose trimmed text is `raw`, at `span` in the file line,
    /// in a column `width` wide. `header` cells align like their column
    /// but never on the decimal point.
    pub fn new(span: Range<usize>, raw: &str, width: usize, column: &ColumnLayout, header: bool) -> Self {
        let text = CellText::parse(raw);
        let numeric = column.is_numeric();
        let rows = if numeric {
            vec![WrapRow::new(0, text.chars().len(), text.chars().len(), false)]
        } else {
            wrap(text.chars(), width)
        };
        let align = match column.align() {
            Align::Default => Align::Left,
            a => a,
        };
        let fixed = numeric.then(|| {
            let (padded, lead) = if header {
                column.fit_header(raw)
            } else {
                column.fit(raw)
            };
            (padded.chars().collect(), lead)
        });
        Self {
            span,
            text,
            rows,
            width,
            align,
            fixed,
        }
    }

    /// Rows this cell takes (at least 1).
    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Where the cell's trimmed text sits in the file line.
    pub fn span(&self) -> &Range<usize> {
        &self.span
    }

    /// Screen row `r`, padded to the column width. A row past the cell's
    /// height is blank.
    pub fn row(&self, r: usize) -> CellRow {
        if let Some((padded, _)) = &self.fixed {
            // A number is one row; the rows below it (its neighbors wrapped
            // taller) are blank.
            let chars = if r == 0 {
                padded.clone()
            } else {
                vec![' '; self.width]
            };
            return CellRow::new(chars, None);
        }
        let Some(row) = self.rows.get(r) else {
            return CellRow::new(vec![' '; self.width], None);
        };
        let chars = &self.text.chars()[row.start()..row.end()];
        let lead = self.lead(text_width(chars) + usize::from(row.broken()));
        let mut out = vec![' '; lead];
        out.extend_from_slice(chars);
        // Pad by display width (wide characters take 2 columns); a cut row
        // leaves its last column for the mark.
        let target = self.width.saturating_sub(usize::from(row.broken()));
        while text_width(&out) < target {
            out.push(' ');
        }
        let mark_at = row.broken().then_some(out.len());
        if mark_at.is_some() {
            out.push(CUT_MARK);
        }
        CellRow::new(out, mark_at)
    }

    /// Padding before a row that is `shown` columns wide.
    fn lead(&self, shown: usize) -> usize {
        let gap = self.width.saturating_sub(shown);
        match self.align {
            Align::Right => gap,
            Align::Center => gap / 2,
            Align::Left | Align::Default => 0,
        }
    }

    /// (row, x) in the cell of file column `col`.
    pub fn locate(&self, col: usize) -> (usize, usize) {
        let offset = col.saturating_sub(self.span.start).min(self.span.len());
        if let Some((_, lead)) = &self.fixed {
            return (0, lead + offset);
        }
        let idx = self.text.drawn_index(offset);
        let (row, x) = position(self.text.chars(), &self.rows, idx);
        let r = self.rows[row];
        let shown = text_width(&self.text.chars()[r.start()..r.end()]) + usize::from(r.broken());
        (row, self.lead(shown) + x)
    }

    /// File column for screen position (`row`, `x`), the inverse of
    /// [`CellBox::locate`]; clamped into the cell's text.
    pub fn col_at(&self, row: usize, x: usize) -> usize {
        if let Some((_, lead)) = &self.fixed {
            return self.span.start + x.saturating_sub(*lead).min(self.span.len());
        }
        let r = self.rows[row.min(self.rows.len() - 1)];
        let shown = text_width(&self.text.chars()[r.start()..r.end()]) + usize::from(r.broken());
        let idx = index_at(self.text.chars(), &self.rows, row, x.saturating_sub(self.lead(shown)));
        self.span.start + self.text.raw_offset(idx)
    }
}

#[cfg(test)]
#[path = "cell_box_tests.rs"]
mod tests;
