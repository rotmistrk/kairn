//! Where every slot of a layered graph goes across.

/// The centre column and the width of every slot (by slot id).
#[derive(Debug, Clone)]
pub struct Placed {
    pub(crate) center: Vec<usize>,
    pub(crate) width: Vec<usize>,
}

impl Placed {
    pub fn center(&self, slot: usize) -> usize {
        self.center[slot]
    }

    pub fn width(&self, slot: usize) -> usize {
        self.width[slot]
    }
}
