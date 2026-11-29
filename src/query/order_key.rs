//! OrderKey — one `order by` key.

use super::ast::Expr;

/// What to sort by.
#[derive(Clone, Debug)]
pub enum OrderBy {
    /// An output column, 0-based (`order by 2`).
    Output(usize),
    Expr(Expr),
}

/// A sort key and its direction.
#[derive(Clone, Debug)]
pub struct OrderKey {
    by: OrderBy,
    descending: bool,
}

impl OrderKey {
    pub fn new(by: OrderBy, descending: bool) -> Self {
        Self { by, descending }
    }

    pub fn by(&self) -> &OrderBy {
        &self.by
    }

    pub fn descending(&self) -> bool {
        self.descending
    }
}
