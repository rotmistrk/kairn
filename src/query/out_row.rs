//! OutRow — one result row with the values it sorts by.

use std::cmp::Ordering;

use super::value::Value;

/// A result row before sorting.
pub struct OutRow {
    pub(super) cells: Vec<Value>,
    pub(super) keys: Vec<Value>,
}

impl OutRow {
    /// Order by the keys; `descending[i]` flips key `i`. Empty keys sort
    /// last in either direction.
    pub fn compare(&self, other: &Self, descending: &[bool]) -> Ordering {
        for (i, desc) in descending.iter().enumerate() {
            let (a, b) = (&self.keys[i], &other.keys[i]);
            let order = a.compare(b);
            let order = if *desc && !a.is_empty() && !b.is_empty() {
                order.reverse()
            } else {
                order
            };
            if order != Ordering::Equal {
                return order;
            }
        }
        Ordering::Equal
    }
}
