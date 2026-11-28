//! The screen rows of one table line, before styling and clipping.
//!
//! A line's rows are its cells' rows side by side between column lines.
//! The header line also owns the table's top border, the delimiter line
//! is drawn as the frame line under the header, and the last line also
//! owns the bottom border.

use std::iter::repeat_n;

use super::frame::{Edge, Frame, Join};
use super::table_layout::TableLayout;
use super::table_line::{LineKind, TableLine};

/// What a drawn character is, for coloring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Frame,
    /// A column line marked for merging (shown red).
    Merge,
    Header,
    Body,
    /// The continuation mark of a cut word.
    Mark,
}

/// One character and its role.
pub type Glyph = (char, Role);

/// The rows of table line `idx`, and the index of its first row of cells
/// (after the top border when it has one). `merge_before` is the column
/// whose left column line is marked.
pub fn line_rows(
    layout: &TableLayout,
    idx: usize,
    frame: Frame,
    merge_before: Option<usize>,
) -> (Vec<Vec<Glyph>>, usize) {
    let line = &layout.lines()[idx];
    let widths = layout.widths();
    let mut rows = Vec::new();
    if idx == 0 {
        rows.push(border(widths, frame, Edge::Top, merge_before));
    }
    let first_cells = rows.len();
    if line.kind() == LineKind::Delimiter {
        rows.push(border(widths, frame, Edge::Middle, merge_before));
    } else {
        for r in 0..line.height() {
            rows.push(cells_row(line, r, widths, frame, merge_before));
        }
    }
    if idx + 1 == layout.lines().len() {
        rows.push(border(widths, frame, Edge::Bottom, merge_before));
    }
    (rows, first_cells)
}

/// A horizontal frame line: junctions at the column lines, dashes between.
fn border(widths: &[usize], frame: Frame, edge: Edge, merge_before: Option<usize>) -> Vec<Glyph> {
    let mut row = Vec::new();
    for (c, w) in widths.iter().enumerate() {
        let join = if c == 0 {
            Join::Left
        } else {
            Join::Cross
        };
        row.push((frame.junction(edge, join), column_line_role(c, merge_before)));
        row.extend(repeat_n((frame.horizontal(), Role::Frame), w + 2));
    }
    row.push((frame.junction(edge, Join::Right), Role::Frame));
    row
}

/// Row `r` of a header or body line.
fn cells_row(line: &TableLine, r: usize, widths: &[usize], frame: Frame, merge_before: Option<usize>) -> Vec<Glyph> {
    let role = if line.kind() == LineKind::Header {
        Role::Header
    } else {
        Role::Body
    };
    let mut row = Vec::new();
    for (c, cell) in line.cells().iter().enumerate() {
        row.push((frame.vertical(), column_line_role(c, merge_before)));
        row.push((' ', Role::Body));
        let cell_row = cell.row(r);
        for (i, ch) in cell_row.chars().iter().enumerate() {
            let role = if cell_row.mark_at() == Some(i) {
                Role::Mark
            } else {
                role
            };
            row.push((*ch, role));
        }
        row.push((' ', Role::Body));
    }
    debug_assert_eq!(line.cells().len(), widths.len());
    row.push((frame.vertical(), Role::Frame));
    row
}

fn column_line_role(col: usize, merge_before: Option<usize>) -> Role {
    if merge_before == Some(col) {
        Role::Merge
    } else {
        Role::Frame
    }
}
