//! TableCache — the tables of one buffer, laid out once per revision.
//!
//! The editor view asks for a line's layout many times per draw (to size
//! it, to place the cursor, to draw it), so what is expensive is kept:
//! the lines of the text, where the tables are, each table's layout, and
//! how far a table that is wider than the pane is scrolled sideways. All
//! of it is dropped when the text, the pane width or the minimum column
//! width changes.

use std::collections::HashMap;
use std::ops::Range;

use super::find::find_tables;
use super::table_layout::TableLayout;

/// Cached tables of a buffer.
#[derive(Debug, Default)]
pub struct TableCache {
    key: Option<(u64, usize, usize)>,
    lines: Vec<String>,
    ranges: Vec<Range<usize>>,
    built: HashMap<usize, Option<TableLayout>>,
    x_off: HashMap<usize, usize>,
}

impl TableCache {
    /// Reload when `revision`, `avail` or `min_col` differ from last time.
    /// `text` supplies the buffer content, and is only called on a reload.
    pub fn sync(&mut self, revision: u64, avail: usize, min_col: usize, text: impl FnOnce() -> String) {
        if self.key == Some((revision, avail, min_col)) {
            return;
        }
        let content = text();
        self.lines = content
            .split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
            .collect();
        let refs: Vec<&str> = self.lines.iter().map(String::as_str).collect();
        self.ranges = find_tables(&refs);
        self.built.clear();
        // Keep the sideways scroll of tables that are still where they were.
        let starts: Vec<usize> = self.ranges.iter().map(|r| r.start).collect();
        self.x_off.retain(|first, _| starts.contains(first));
        self.key = Some((revision, avail, min_col));
    }

    /// First line of the table holding `line`.
    pub fn table_start(&self, line: usize) -> Option<usize> {
        let i = self.ranges.partition_point(|r| r.end <= line);
        self.ranges.get(i).filter(|r| r.start <= line).map(|r| r.start)
    }

    /// The lines of the table starting at `first`.
    pub fn table_range(&self, first: usize) -> Option<Range<usize>> {
        self.ranges.iter().find(|r| r.start == first).cloned()
    }

    /// The text of line `line` as of the last sync.
    pub fn line(&self, line: usize) -> Option<&str> {
        self.lines.get(line).map(String::as_str)
    }

    /// The layout of the table at `first`, built on first use. `avail`
    /// and `min_col` are those of the last sync.
    pub fn layout(&mut self, first: usize) -> Option<&TableLayout> {
        if !self.built.contains_key(&first) {
            let built = self.build(first);
            self.built.insert(first, built);
        }
        self.built.get(&first).and_then(Option::as_ref)
    }

    fn build(&self, first: usize) -> Option<TableLayout> {
        let range = self.table_range(first)?;
        let (_, avail, min_col) = self.key?;
        let lines: Vec<&str> = self.lines[range].iter().map(String::as_str).collect();
        TableLayout::build(&lines, avail, min_col)
    }

    /// How many columns the table at `first` is scrolled sideways.
    /// `focus` is the cursor's cell: (its left border, the cursor's own
    /// column), both in table columns. A table that fits is not scrolled.
    /// Otherwise the offset moves only as far as needed to bring the cursor
    /// into view, then a little further left if that shows the cell's whole
    /// left edge and the cursor still fits.
    pub fn window(&mut self, first: usize, focus: Option<(usize, usize)>) -> usize {
        let Some((_, avail, _)) = self.key else {
            return 0;
        };
        let total = self.layout(first).map_or(0, TableLayout::width);
        let old = self.x_off.get(&first).copied().unwrap_or(0);
        let max = total.saturating_sub(avail);
        let mut off = old.min(max);
        if let Some((edge, x)) = focus {
            if x < off {
                off = x;
            } else if avail > 0 && x >= off + avail {
                off = x + 1 - avail;
            }
            if edge < off && x - edge.min(x) < avail {
                off = edge;
            }
        }
        let off = off.min(max);
        self.x_off.insert(first, off);
        off
    }
}

#[cfg(test)]
#[path = "table_cache_tests.rs"]
mod tests;
