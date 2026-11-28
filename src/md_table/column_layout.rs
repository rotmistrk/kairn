//! ColumnLayout — how wide a column is and how its cells are padded.
//!
//! An explicit marker wins: `:--` left, `:-:` centered, `--:` right. With
//! a plain `---` the content decides: text left, integers right,
//! decimals on the `.`. A right-aligned decimal column still lines up
//! its points. Widths are display widths (CJK and emoji count 2).

use txv_core::text::display_char_width;

use super::align::Align;
use super::column_kind::{number_parts, ColumnKind};
use super::table::MdTable;

/// Width, alignment and content kind of one column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColumnLayout {
    width: usize,
    align: Align,
    kind: ColumnKind,
}

/// Narrowest column: room for the `---` delimiter.
const MIN_WIDTH: usize = 3;

impl ColumnLayout {
    /// Layouts of every column of `table`.
    pub fn for_table(table: &MdTable) -> Vec<Self> {
        (0..table.ncols()).map(|c| Self::for_column(table, c)).collect()
    }

    fn for_column(table: &MdTable, col: usize) -> Self {
        let kind = ColumnKind::of(table.column(col));
        let header = table.header().get(col).map_or(0, |h| width(h));
        let cells = table.column(col).map(width).max().unwrap_or(0);
        let block = match kind {
            ColumnKind::Decimal { int, frac } => int + frac,
            _ => 0,
        };
        Self {
            width: MIN_WIDTH.max(header).max(cells).max(block),
            align: table.align(col),
            kind,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    /// True for a column of numbers: it keeps its width and never wraps.
    pub fn is_numeric(&self) -> bool {
        self.kind != ColumnKind::Text
    }

    pub fn align(&self) -> Align {
        self.align
    }

    /// A body cell padded to the column width, and how many columns of
    /// padding come before its text.
    pub fn fit(&self, cell: &str) -> (String, usize) {
        match (self.align, self.kind) {
            (Align::Default | Align::Right, ColumnKind::Decimal { int, frac }) if !cell.is_empty() => {
                let (i, f) = number_parts(cell).unwrap_or((cell, ""));
                let lead = int.saturating_sub(width(i));
                let block = format!(
                    "{}{cell}{}",
                    " ".repeat(lead),
                    " ".repeat(frac.saturating_sub(width(f)))
                );
                let (padded, extra) = self.pad(&block, Align::Right);
                (padded, extra + lead)
            }
            _ => self.pad(cell, self.effective()),
        }
    }

    /// A header cell: aligned like the column, never on the point.
    pub fn fit_header(&self, cell: &str) -> (String, usize) {
        self.pad(cell, self.effective())
    }

    /// The alignment used for plain padding.
    fn effective(&self) -> Align {
        match (self.align, self.kind) {
            (Align::Default, ColumnKind::Text) => Align::Left,
            (Align::Default, _) => Align::Right,
            (a, _) => a,
        }
    }

    fn pad(&self, text: &str, align: Align) -> (String, usize) {
        let gap = self.width.saturating_sub(width(text));
        let before = match align {
            Align::Right => gap,
            Align::Center => gap / 2,
            Align::Left | Align::Default => 0,
        };
        let padded = format!("{}{text}{}", " ".repeat(before), " ".repeat(gap - before));
        (padded, before)
    }
}

fn width(s: &str) -> usize {
    s.chars().map(|c| usize::from(display_char_width(c))).sum()
}
