//! TableCtx — the table the cursor is in, as the key handlers need it.

use crate::md_table::cell_pos::CellPos;
use crate::md_table::table::MdTable;
use crate::md_table::table_edit::TableEdit;

/// A parsed table and where the cursor is in it.
pub(crate) struct TableCtx {
    first: usize,
    lines: Vec<String>,
    table: MdTable,
    line: usize,
    col: usize,
}

impl TableCtx {
    /// None when the lines do not parse as a table.
    pub(crate) fn new(first: usize, lines: Vec<String>, line: usize, col: usize) -> Option<Self> {
        let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let table = MdTable::parse(&refs)?;
        Some(Self {
            first,
            lines,
            table,
            line,
            col,
        })
    }

    /// Document line of the table's header.
    pub(crate) fn first(&self) -> usize {
        self.first
    }

    pub(crate) fn lines(&self) -> &[String] {
        &self.lines
    }

    pub(crate) fn table(&self) -> &MdTable {
        &self.table
    }

    /// The cursor's line within the table (0 is the header).
    pub(crate) fn line(&self) -> usize {
        self.line
    }

    pub(crate) fn col(&self) -> usize {
        self.col
    }

    /// Text of the cursor's line.
    pub(crate) fn text(&self) -> &str {
        self.lines.get(self.line).map_or("", String::as_str)
    }

    pub(crate) fn pos(&self) -> CellPos {
        CellPos::at(self.text(), self.line, self.col)
    }

    /// The new text of `table` (the changed one), the cursor at `pos`.
    pub(crate) fn edit(&self, table: &MdTable, pos: CellPos) -> TableEdit {
        let header = self.lines.first().map_or("", String::as_str);
        let indent = &header[..header.len() - header.trim_start().len()];
        TableEdit::of(table, indent, pos)
    }
}
