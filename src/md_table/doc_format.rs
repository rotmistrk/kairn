//! Formatting the pipe tables of a Markdown document.
//!
//! The result is a list of line edits, one per changed line. A table
//! keeps its line count (one line per row), so text outside tables never
//! moves and each line keeps its own line ending. The cursor stays on the
//! same character of the same cell.

use std::ops::Range;

use super::find::{find_tables, table_at};
use super::render::render;
use super::split::cell_spans;
use super::table::MdTable;

/// Which tables to format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// The table holding this line.
    At(usize),
    /// Every table touching these lines (first, last; 0-based, inclusive).
    Lines(usize, usize),
    All,
}

/// Line edits, the new cursor, and what to tell the user.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct MdFormat {
    /// (line, chars to replace, new text), lines in increasing order.
    edits: Vec<(usize, usize, String)>,
    cursor: Option<(usize, usize)>,
    /// Document lines of rows that had more cells than the header.
    widened: Vec<usize>,
    tables: usize,
}

impl MdFormat {
    /// Format the tables of `text` in `scope`; `cursor` is (line, char).
    pub fn of(text: &str, scope: Scope, cursor: (usize, usize)) -> Self {
        let lines: Vec<&str> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).collect();
        let ranges = match scope {
            Scope::All => find_tables(&lines),
            Scope::At(line) => table_at(&lines, line).into_iter().collect(),
            Scope::Lines(first, last) => find_tables(&lines)
                .into_iter()
                .filter(|r| r.start <= last && first < r.end)
                .collect(),
        };
        let mut out = Self::default();
        for range in ranges {
            out.add_table(&lines, range, cursor);
        }
        out
    }

    fn add_table(&mut self, lines: &[&str], range: Range<usize>, cursor: (usize, usize)) {
        let Some(table) = MdTable::parse(&lines[range.clone()]) else {
            return;
        };
        let header = lines[range.start];
        let indent = &header[..header.len() - header.trim_start().len()];
        let rendered = render(&table, indent);
        self.tables += 1;
        self.widened
            .extend(table.widened_rows().iter().map(|r| range.start + 2 + r));
        for (i, (new, starts)) in rendered.iter().enumerate() {
            let line = range.start + i;
            if line == cursor.0 {
                self.cursor = Some((line, new_col(lines[line], i == 1, cursor.1, starts)));
            }
            if lines[line] != new {
                self.edits.push((line, lines[line].chars().count(), new.clone()));
            }
        }
    }

    pub fn edits(&self) -> &[(usize, usize, String)] {
        &self.edits
    }

    /// Where the cursor goes, when it was in a formatted table.
    pub fn cursor(&self) -> Option<(usize, usize)> {
        self.cursor
    }

    pub fn widened(&self) -> &[usize] {
        &self.widened
    }

    /// How many tables were formatted.
    pub fn tables(&self) -> usize {
        self.tables
    }
}

/// The cursor column in the formatted line: same cell, same offset in the
/// cell text. In padding or on a pipe it is clamped into the cell to the
/// left; on the delimiter row it goes to the cell start.
fn new_col(old: &str, delimiter: bool, col: usize, starts: &[usize]) -> usize {
    let spans = cell_spans(old);
    let cell = spans.iter().rposition(|s| s.start <= col).unwrap_or(0);
    let offset = match spans.get(cell) {
        Some(span) if !delimiter => col.saturating_sub(span.start).min(span.len()),
        _ => 0,
    };
    starts.get(cell).map_or(col, |s| s + offset)
}
