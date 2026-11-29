//! Query — a parsed `select`.

use super::ast::Expr;
use super::item::Item;
use super::order_key::OrderKey;

/// The clauses of a query.
#[derive(Clone, Debug)]
pub struct Query {
    pub(super) items: Vec<Item>,
    pub(super) filter: Option<Expr>,
    pub(super) group_by: Vec<Expr>,
    pub(super) order: Vec<OrderKey>,
    pub(super) limit: Option<usize>,
}

impl Query {
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// True when some select item aggregates, so rows are grouped.
    pub fn is_grouped(&self) -> bool {
        !self.group_by.is_empty() || self.items.iter().any(|i| i.expr().has_aggregate())
    }
}
