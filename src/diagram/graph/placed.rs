//! Where every slot of a layered graph goes across.

/// The centre column and the width of every slot (by slot id).
#[derive(Debug, Clone)]
pub struct Placed {
    pub(crate) center: Vec<usize>,
    pub(crate) width: Vec<usize>,
    /// Width of the slot's box (1 for a pass slot).
    pub(crate) boxw: Vec<usize>,
}

impl Placed {
    pub fn center(&self, slot: usize) -> usize {
        self.center[slot]
    }

    pub fn width(&self, slot: usize) -> usize {
        self.width[slot]
    }

    /// Where a piece of arrow joins slot `slot`: the centre, or off centre
    /// for an arrow that goes up, so it does not meet the box's own arrows.
    pub fn attach(&self, slot: usize, reversed: bool) -> usize {
        let w = self.boxw[slot];
        if !reversed || w < 5 {
            return self.center[slot];
        }
        // The box spans center - w/2 ..= center + (w - 1) / 2: stay one cell inside.
        self.center[slot] + ((w - 1) / 2 - 1).max(1)
    }

    /// Width of the slot's box.
    pub fn box_width(&self, slot: usize) -> usize {
        self.boxw[slot]
    }
}
