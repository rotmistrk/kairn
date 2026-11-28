//! Frame — the lines drawn around and between a rendered table's cells.

use txv_core::glyphs::glyphs;

/// Which horizontal line of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Middle,
    Bottom,
}

/// Where along a horizontal line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Left,
    Cross,
    Right,
}

/// Box-drawing characters, or plain `+ - |` for ASCII-only terminals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    ascii: bool,
}

impl Frame {
    pub fn unicode() -> Self {
        Self { ascii: false }
    }

    pub fn ascii() -> Self {
        Self { ascii: true }
    }

    /// The style the user's glyph setting asks for.
    pub fn detect() -> Self {
        if glyphs().box_drawing().v().is_ascii() {
            Self::ascii()
        } else {
            Self::unicode()
        }
    }

    pub fn vertical(&self) -> char {
        if self.ascii {
            '|'
        } else {
            '│'
        }
    }

    pub fn horizontal(&self) -> char {
        if self.ascii {
            '-'
        } else {
            '─'
        }
    }

    /// The character where a vertical line meets a horizontal one.
    pub fn junction(&self, edge: Edge, join: Join) -> char {
        if self.ascii {
            return '+';
        }
        match (edge, join) {
            (Edge::Top, Join::Left) => '┌',
            (Edge::Top, Join::Cross) => '┬',
            (Edge::Top, Join::Right) => '┐',
            (Edge::Middle, Join::Left) => '├',
            (Edge::Middle, Join::Cross) => '┼',
            (Edge::Middle, Join::Right) => '┤',
            (Edge::Bottom, Join::Left) => '└',
            (Edge::Bottom, Join::Cross) => '┴',
            (Edge::Bottom, Join::Right) => '┘',
        }
    }
}
