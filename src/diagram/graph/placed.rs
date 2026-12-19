//! Where every slot of a layered graph goes across (columns top to bottom,
//! rows left to right).

/// Per slot (by id): the point arrows join (`center`), the room the slot
/// takes, and its box: size across, size along, and how far its first
/// cell is before `center` (`anchor`). `margin`: cells a port keeps from
/// the box's corners; `avoid`: points no port may take (separator rows).
#[derive(Debug, Clone)]
pub struct Placed {
    pub(crate) center: Vec<usize>,
    pub(crate) width: Vec<usize>,
    pub(crate) boxw: Vec<usize>,
    pub(crate) along: Vec<usize>,
    pub(crate) anchor: Vec<usize>,
    pub(crate) margin: usize,
    pub(crate) avoid: Vec<Vec<usize>>,
    /// First and last point (across) of every band (index 0: no subgraph).
    pub(crate) bands: Vec<(usize, usize)>,
}

impl Placed {
    pub fn center(&self, slot: usize) -> usize {
        self.center[slot]
    }

    pub fn width(&self, slot: usize) -> usize {
        self.width[slot]
    }

    /// First and last point (across) of the slot's box.
    pub fn extent(&self, slot: usize) -> (usize, usize) {
        let lo = self.center[slot] - self.anchor[slot];
        (lo, lo + self.boxw[slot] - 1)
    }

    /// Where a piece of arrow joins slot `slot`: the centre, or near the far
    /// side for an arrow that goes up, so it does not meet the box's own arrows.
    pub fn attach(&self, slot: usize, reversed: bool) -> usize {
        if !reversed || self.boxw[slot] < 5 {
            return self.center[slot];
        }
        self.extent(slot).1 - 1
    }

    /// True when a port may not sit at `point` of `slot`.
    pub fn avoided(&self, slot: usize, point: usize) -> bool {
        self.avoid.get(slot).is_some_and(|a| a.contains(&point))
    }

    /// First and last point (across) of the band of subgraph `s`.
    pub fn band(&self, s: usize) -> Option<(usize, usize)> {
        self.bands.get(s + 1).copied().filter(|(a, b)| a <= b)
    }

    /// Size of the slot's box across.
    pub fn box_width(&self, slot: usize) -> usize {
        self.boxw[slot]
    }

    /// Size of the slot's box along the arrows.
    pub fn box_along(&self, slot: usize) -> usize {
        self.along[slot]
    }

    /// How far the box's first cell (across) is before its centre.
    pub fn anchor(&self, slot: usize) -> usize {
        self.anchor[slot]
    }
}
