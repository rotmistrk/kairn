//! A diagram block that is drawn as a picture now.

use crate::diagram::fence::Block;

/// The block and the size of its picture.
#[derive(Clone, Copy)]
pub struct Shown {
    pub(crate) block: Block,
    pub(crate) rows: usize,
    pub(crate) cols: usize,
}
