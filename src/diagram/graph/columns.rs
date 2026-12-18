//! Where the columns of a left-to-right graph are.

/// Left edge and width of every column, and the right edge of every box.
#[derive(Debug, Clone)]
pub struct Columns {
    left: Vec<usize>,
    width: Vec<usize>,
    /// Right border column of every slot's box (by slot id; the column's right edge for a pass slot).
    right_of: Vec<usize>,
}

impl Columns {
    pub fn from_parts(left: Vec<usize>, width: Vec<usize>, right_of: Vec<usize>) -> Self {
        Self { left, width, right_of }
    }

    pub fn left(&self, r: usize) -> usize {
        self.left[r]
    }

    pub fn right(&self, r: usize) -> usize {
        self.left[r] + self.width[r] - 1
    }

    pub fn right_of(&self, slot: usize) -> usize {
        self.right_of[slot]
    }
}
