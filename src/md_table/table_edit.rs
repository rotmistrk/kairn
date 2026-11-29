//! TableEdit — the result of changing a table: its new lines and where the
//! cursor goes.

use super::cell_pos::CellPos;
use super::render::render;
use super::table::MdTable;

/// New text for a whole table (aligned, one line per row) and the cursor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableEdit {
    lines: Vec<String>,
    cursor: (usize, usize),
}

impl TableEdit {
    pub fn new(lines: Vec<String>, cursor: (usize, usize)) -> Self {
        Self { lines, cursor }
    }

    /// Write `table` aligned, each line starting with `indent`, with the
    /// cursor at `pos`.
    pub fn of(table: &MdTable, indent: &str, pos: CellPos) -> Self {
        let rendered = render(table, indent);
        let line = pos.line().min(rendered.len().saturating_sub(1));
        let starts = &rendered[line].1;
        let cell = pos.cell().min(starts.len().saturating_sub(1));
        let text_len = table
            .cells(line)
            .and_then(|cells| cells.get(cell))
            .map_or(0, |t| t.chars().count());
        let col = starts.get(cell).map_or(0, |s| s + pos.offset().min(text_len));
        let lines = rendered.into_iter().map(|(text, _)| text).collect();
        Self {
            lines,
            cursor: (line, col),
        }
    }

    /// The table's lines after the change.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// (line within the table, file column) of the cursor.
    pub fn cursor(&self) -> (usize, usize) {
        self.cursor
    }
}
