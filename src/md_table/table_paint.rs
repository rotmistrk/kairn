//! Painting one table line: roles to styles, the cursor, and the
//! horizontal window, producing the `LineLayout` the editor view draws.

use txv_core::cell::Style;
use txv_core::text::display_char_width;
use txv_edit::view::{LayoutCell, LineLayout};

use super::frame::Frame;
use super::table_layout::TableLayout;
use super::table_rows::{line_rows, Glyph, Role};
use super::table_styles::TableStyles;

/// Where the cursor is and how it is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorPaint {
    /// Not on this line.
    Away,
    /// At this file column; the terminal draws the cursor.
    Hardware(usize),
    /// At this file column; the character under it is drawn in cursor style.
    Software(usize),
}

/// Everything painting needs besides the table itself.
#[derive(Clone, Copy, Debug)]
pub struct PaintCtx {
    styles: TableStyles,
    frame: Frame,
    cursor: CursorPaint,
    selected: bool,
    merge_before: Option<usize>,
    /// Columns drawn as selected (first, last).
    columns: Option<(usize, usize)>,
    /// File columns of this line drawn as selected (first, last).
    chars: Option<(usize, usize)>,
    x_off: usize,
    avail: usize,
}

impl PaintCtx {
    pub fn new(styles: TableStyles, frame: Frame) -> Self {
        Self {
            styles,
            frame,
            cursor: CursorPaint::Away,
            selected: false,
            merge_before: None,
            columns: None,
            chars: None,
            x_off: 0,
            avail: usize::MAX,
        }
    }

    pub fn with_cursor(self, cursor: CursorPaint) -> Self {
        Self { cursor, ..self }
    }

    /// The line is inside the visual selection.
    pub fn with_selected(self, selected: bool) -> Self {
        Self { selected, ..self }
    }

    /// Mark the left column line of column `col` (a merge is pending).
    pub fn with_merge_mark(self, col: Option<usize>) -> Self {
        Self {
            merge_before: col,
            ..self
        }
    }

    /// Draw the characters at file columns `first..=last` of this line as
    /// selected, wherever their cell wraps them.
    pub fn with_chars(self, chars: Option<(usize, usize)>) -> Self {
        Self { chars, ..self }
    }

    /// Draw columns `first..=last` as selected.
    pub fn with_columns(self, columns: Option<(usize, usize)>) -> Self {
        Self { columns, ..self }
    }

    /// Show only `avail` columns starting at table column `x_off`.
    pub fn with_window(self, x_off: usize, avail: usize) -> Self {
        Self { x_off, avail, ..self }
    }

    fn style_of(&self, role: Role) -> Style {
        match role {
            Role::Frame => self.styles.frame(),
            Role::Merge => self.styles.merge(),
            Role::Mark => self.styles.mark(),
            Role::Header if self.selected => self.styles.selected(),
            Role::Body if self.selected => self.styles.selected(),
            Role::Header => self.styles.header(),
            Role::Body => self.styles.body(),
        }
    }
}

/// The styled rows of table line `idx`, windowed, with the cursor.
pub fn paint_line(layout: &TableLayout, idx: usize, ctx: &PaintCtx) -> LineLayout {
    let (glyphs, first) = line_rows(layout, idx, ctx.frame, ctx.merge_before);
    let band = ctx.columns.map(|(first, last)| column_band(layout, first, last));
    let mut rows: Vec<Vec<LayoutCell>> = glyphs.iter().map(|row| styled(row, ctx, band)).collect();
    if let Some((from, to)) = ctx.chars {
        paint_chars(&mut rows, layout, idx, first, (from, to), ctx.styles.selected());
    }
    let at = cursor_at(layout, idx, first, ctx.cursor);
    if let (Some((row, x)), CursorPaint::Software(_)) = (at, ctx.cursor) {
        if let Some(r) = rows.get_mut(row) {
            restyle(r, x, ctx.styles.cursor());
        }
    }
    let rows = rows.iter().map(|r| clip(r, ctx.x_off, ctx.avail)).collect();
    let out = LineLayout::new(rows);
    match at {
        Some((row, x)) if x >= ctx.x_off => out.with_cursor(row, x - ctx.x_off),
        _ => out,
    }
}

/// Display columns `start..end` of the table covered by columns
/// `first..=last`, their padding included.
fn column_band(layout: &TableLayout, first: usize, last: usize) -> (usize, usize) {
    let last = last.min(layout.widths().len().saturating_sub(1));
    let start = layout.cell_left(first).saturating_sub(1);
    (
        start,
        layout.cell_left(last) + layout.widths().get(last).copied().unwrap_or(0) + 1,
    )
}

fn styled(row: &[Glyph], ctx: &PaintCtx, band: Option<(usize, usize)>) -> Vec<LayoutCell> {
    let mut x = 0;
    let mut out = Vec::with_capacity(row.len());
    for (ch, role) in row {
        let picked = band.is_some_and(|(from, to)| x >= from && x < to) && matches!(role, Role::Header | Role::Body);
        let style = if picked {
            ctx.styles.selected()
        } else {
            ctx.style_of(*role)
        };
        out.push(LayoutCell::new(*ch, style));
        x += usize::from(display_char_width(*ch));
    }
    out
}

/// (row among the line's rows, x in the table) of the cursor.
fn cursor_at(layout: &TableLayout, idx: usize, first_cells: usize, cursor: CursorPaint) -> Option<(usize, usize)> {
    let col = match cursor {
        CursorPaint::Away => return None,
        CursorPaint::Hardware(col) | CursorPaint::Software(col) => col,
    };
    let (row, x) = layout.locate(idx, col);
    Some((first_cells + row, x))
}

/// Restyle the characters at file columns `from..=to` of table line `idx`.
fn paint_chars(
    rows: &mut [Vec<LayoutCell>],
    layout: &TableLayout,
    idx: usize,
    first_cells: usize,
    (from, to): (usize, usize),
    style: Style,
) {
    for col in from..=to {
        let (row, x) = layout.locate(idx, col);
        if let Some(r) = rows.get_mut(first_cells + row) {
            restyle(r, x, style);
        }
    }
}

/// Give the character at display column `x` another style.
fn restyle(row: &mut [LayoutCell], x: usize, style: Style) {
    let mut col = 0;
    for cell in row.iter_mut() {
        if col == x {
            *cell = LayoutCell::new(cell.ch(), style);
            return;
        }
        col += usize::from(display_char_width(cell.ch()));
    }
}

/// The part of `row` in display columns `x_off..x_off + avail`. A wide
/// character cut by the left edge becomes a space.
fn clip(row: &[LayoutCell], x_off: usize, avail: usize) -> Vec<LayoutCell> {
    let mut out = Vec::new();
    let mut col = 0;
    let mut shown = 0;
    for cell in row {
        let w = usize::from(display_char_width(cell.ch()));
        let start = col;
        col += w;
        if start + w <= x_off {
            continue;
        }
        if shown + w > avail {
            break;
        }
        if start < x_off {
            out.push(LayoutCell::new(' ', cell.style()));
            shown += 1;
            continue;
        }
        out.push(*cell);
        shown += w;
    }
    out
}

#[cfg(test)]
#[path = "table_paint_tests.rs"]
mod tests;
