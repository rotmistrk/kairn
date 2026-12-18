//! A grid of cells a diagram is drawn on. It grows as cells are put.

use super::cell::{Cell, Role};
use super::width::text_width;

/// The picture of a diagram: rows of cells.
#[derive(Debug, Default, Clone)]
pub struct Canvas {
    rows: Vec<Vec<Cell>>,
}

impl Canvas {
    pub fn new() -> Self {
        Self::default()
    }

    /// Put `ch` at column `x`, row `y`.
    pub fn put(&mut self, x: usize, y: usize, ch: char, role: Role) {
        while self.rows.len() <= y {
            self.rows.push(Vec::new());
        }
        let row = &mut self.rows[y];
        if row.len() <= x {
            row.resize(x + 1, Cell::BLANK);
        }
        row[x] = Cell::new(ch, role);
    }

    /// Put `text` from column `x`, row `y`; wide characters take two cells.
    pub fn text(&mut self, x: usize, y: usize, text: &str, role: Role) {
        let mut at = x;
        for ch in text.chars() {
            let w = text_width(ch.encode_utf8(&mut [0; 4])).max(1);
            self.put(at, y, ch, role);
            for extra in 1..w {
                self.put(at + extra, y, Cell::CONTINUATION, role);
            }
            at += w;
        }
    }

    /// A frame of `size` (width, height) at `at` with `corners` (top left, top
    /// right, bottom left, bottom right); the inside is blanked.
    pub fn frame(&mut self, at: (usize, usize), size: (usize, usize), corners: [char; 4]) {
        let (x0, y0) = at;
        let (w, h) = size;
        let (x1, y1) = (x0 + w - 1, y0 + h - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let ch = match (x == x0, x == x1, y == y0, y == y1) {
                    (true, _, true, _) => corners[0],
                    (_, true, true, _) => corners[1],
                    (true, _, _, true) => corners[2],
                    (_, true, _, true) => corners[3],
                    (_, _, true, _) | (_, _, _, true) => '─',
                    (true, ..) | (_, true, ..) => '│',
                    _ => ' ',
                };
                self.put(x, y, ch, Role::Frame);
            }
        }
    }

    /// The cell at column `x`, row `y`, if anything was put there or after it.
    pub fn get(&self, x: usize, y: usize) -> Option<Cell> {
        self.rows.get(y).and_then(|r| r.get(x)).copied()
    }

    /// The character at `x`, `y` (a space where nothing was put).
    pub fn ch_at(&self, x: usize, y: usize) -> char {
        self.get(x, y).map_or(' ', |c| c.ch())
    }

    pub fn height(&self) -> usize {
        self.rows.len()
    }

    /// Width of the widest row, trailing blanks not counted.
    pub fn width(&self) -> usize {
        self.rows.iter().map(|r| Self::used(r)).max().unwrap_or(0)
    }

    /// The cells of row `y` (trailing blanks cut).
    pub fn row(&self, y: usize) -> &[Cell] {
        self.rows.get(y).map_or(&[], |r| &r[..Self::used(r)])
    }

    fn used(row: &[Cell]) -> usize {
        row.iter().rposition(|c| *c != Cell::BLANK).map_or(0, |i| i + 1)
    }

    /// The picture as plain text, one line per row, trailing spaces cut.
    pub fn to_text(&self) -> String {
        let lines: Vec<String> = (0..self.height())
            .map(|y| {
                self.row(y)
                    .iter()
                    .filter(|c| c.ch() != Cell::CONTINUATION)
                    .map(Cell::ch)
                    .collect()
            })
            .collect();
        lines.join("\n")
    }
}

#[cfg(test)]
#[path = "canvas_tests.rs"]
mod tests;
