//! Writing an MdTable back as aligned text: `| cell | cell |` rows with
//! one space inside each pipe, the delimiter row sized to the columns.

use super::column_layout::ColumnLayout;
use super::table::MdTable;

/// One written line, and the char index where each cell's text starts
/// (for putting the cursor back on the same character).
pub type RenderedLine = (String, Vec<usize>);

/// Every line of `table` (header, delimiter, body), each starting with
/// `indent`.
pub fn render(table: &MdTable, indent: &str) -> Vec<RenderedLine> {
    let layouts = ColumnLayout::for_table(table);
    let mut lines = Vec::with_capacity(table.rows().len() + 2);
    lines.push(row(indent, &layouts, |l, c| l.fit_header(cell(table.header(), c))));
    lines.push(row(indent, &layouts, |l, _| (l.align().delimiter(l.width()), 0)));
    for r in table.rows() {
        lines.push(row(indent, &layouts, |l, c| l.fit(cell(r, c))));
    }
    lines
}

fn cell(cells: &[String], col: usize) -> &str {
    cells.get(col).map_or("", String::as_str)
}

/// `indent| a | b |`, filling each column with `fit(layout, column)`.
fn row(indent: &str, layouts: &[ColumnLayout], fit: impl Fn(&ColumnLayout, usize) -> (String, usize)) -> RenderedLine {
    let mut text = String::from(indent);
    let mut starts = Vec::with_capacity(layouts.len());
    for (col, layout) in layouts.iter().enumerate() {
        text.push_str("| ");
        let (padded, before) = fit(layout, col);
        starts.push(text.chars().count() + before);
        text.push_str(&padded);
        text.push(' ');
    }
    text.push('|');
    (text, starts)
}
