//! The box of a node: its label, then compartments of lines under a
//! separator each (fields, methods).

use super::node::Node;
use crate::diagram::canvas::Canvas;
use crate::diagram::cell::Role;
use crate::diagram::width::text_width;

/// Width and height of the box of `node`.
pub fn box_size(node: &Node) -> (usize, usize) {
    let lines = node.body().iter().flatten().map(|l| text_width(l));
    let widest = lines.chain([text_width(node.label())]).max().unwrap_or(0);
    let rows: usize = shown(node).map(|part| 1 + part.len()).sum();
    (widest + 4, 3 + rows)
}

/// Draw `node` in a box of `size` at `at`; the label is centred on the row
/// `label_row` rows below the top (the middle of a plain box).
pub fn draw_node(canvas: &mut Canvas, node: &Node, at: (usize, usize), size: (usize, usize)) {
    let (x0, y0) = at;
    let (w, h) = size;
    canvas.frame(at, size, node.shape().corners());
    let label_row = if shown(node).next().is_none() {
        h / 2
    } else {
        1
    };
    let lx = x0 + (w - text_width(node.label())) / 2;
    canvas.text(lx, y0 + label_row, node.label(), Role::Text);
    let mut y = y0 + label_row + 1;
    for part in shown(node) {
        separator(canvas, (x0, y), w);
        for line in part {
            y += 1;
            canvas.text(x0 + 2, y, line, Role::Label);
        }
        y += 1;
    }
}

/// Rows (in the box) of the separators.
pub fn separator_rows(node: &Node) -> Vec<usize> {
    let mut rows = Vec::new();
    let mut y = 2;
    for part in shown(node) {
        rows.push(y);
        y += 1 + part.len();
    }
    rows
}

/// The compartments that have lines (an empty one is not drawn).
fn shown(node: &Node) -> impl Iterator<Item = &Vec<String>> {
    node.body().iter().filter(|part| !part.is_empty())
}

/// `├──┤` across the box at row `at.1`.
fn separator(canvas: &mut Canvas, at: (usize, usize), w: usize) {
    let (x0, y) = at;
    canvas.put(x0, y, '├', Role::Frame);
    for x in x0 + 1..x0 + w - 1 {
        canvas.put(x, y, '─', Role::Frame);
    }
    canvas.put(x0 + w - 1, y, '┤', Role::Frame);
}
