//! Connector lines on a grid: each cell remembers which of its four sides a
//! line leaves through, so crossings and joins get the right box character.

use std::collections::BTreeMap;

use super::canvas::Canvas;
use super::cell::Role;
use super::graph::edge::LineStyle;

const UP: u8 = 1;
const DOWN: u8 = 2;
const LEFT: u8 = 4;
const RIGHT: u8 = 8;

/// The lines drawn so far, by (x, y).
#[derive(Debug, Default)]
pub struct LineGrid {
    cells: BTreeMap<(usize, usize), (u8, LineStyle)>,
    /// Style of the lines drawn next.
    style: LineStyle,
}

impl LineGrid {
    pub fn new() -> Self {
        Self::default()
    }

    /// Draw the next lines with `style` (a cell keeps the strongest style drawn in it).
    pub fn set_style(&mut self, style: LineStyle) {
        self.style = style;
    }

    fn add(&mut self, x: usize, y: usize, sides: u8) {
        let cell = self.cells.entry((x, y)).or_insert((0, LineStyle::Dotted));
        cell.0 |= sides;
        cell.1 = cell.1.max(self.style);
    }

    /// A horizontal line on row `y` between columns `a` and `b` (either order).
    pub fn horizontal(&mut self, y: usize, a: usize, b: usize) {
        let (lo, hi) = (a.min(b), a.max(b));
        if lo == hi {
            return self.add(lo, y, LEFT | RIGHT);
        }
        for x in lo..=hi {
            let mut sides = 0;
            if x > lo {
                sides |= LEFT;
            }
            if x < hi {
                sides |= RIGHT;
            }
            self.add(x, y, sides);
        }
    }

    /// A vertical line in column `x` between rows `a` and `b` (either order).
    pub fn vertical(&mut self, x: usize, a: usize, b: usize) {
        let (lo, hi) = (a.min(b), a.max(b));
        if lo == hi {
            return self.add(x, lo, UP | DOWN);
        }
        for y in lo..=hi {
            let mut sides = 0;
            if y > lo {
                sides |= UP;
            }
            if y < hi {
                sides |= DOWN;
            }
            self.add(x, y, sides);
        }
    }

    /// Put every line cell on `canvas`, without covering what is there.
    pub fn paint(&self, canvas: &mut Canvas) {
        for (&(x, y), &(sides, style)) in &self.cells {
            if canvas.ch_at(x, y) != ' ' {
                continue;
            }
            if let Some(ch) = box_char(sides).map(|c| styled(c, style)) {
                canvas.put(x, y, ch, Role::Line);
            }
        }
    }
}

/// A straight line in `style`; corners and junctions stay plain.
fn styled(ch: char, style: LineStyle) -> char {
    match (style, ch) {
        (LineStyle::Dotted, '│') => '┆',
        (LineStyle::Dotted, '─') => '┄',
        (LineStyle::Thick, '│') => '┃',
        (LineStyle::Thick, '─') => '━',
        _ => ch,
    }
}

/// The box-drawing character with lines leaving through `sides`.
fn box_char(sides: u8) -> Option<char> {
    let ch = match sides {
        0 => return None,
        s if s == UP || s == DOWN || s == UP | DOWN => '│',
        s if s == LEFT || s == RIGHT || s == LEFT | RIGHT => '─',
        s if s == DOWN | RIGHT => '┌',
        s if s == DOWN | LEFT => '┐',
        s if s == UP | RIGHT => '└',
        s if s == UP | LEFT => '┘',
        s if s == UP | DOWN | RIGHT => '├',
        s if s == UP | DOWN | LEFT => '┤',
        s if s == LEFT | RIGHT | DOWN => '┬',
        s if s == LEFT | RIGHT | UP => '┴',
        _ => '┼',
    };
    Some(ch)
}

#[cfg(test)]
#[path = "route_tests.rs"]
mod tests;
