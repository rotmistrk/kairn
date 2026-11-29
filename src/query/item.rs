//! Item — one output column of a query.

use super::ast::Expr;

/// An expression and the name its column gets.
#[derive(Clone, Debug)]
pub struct Item {
    expr: Expr,
    name: String,
}

impl Item {
    pub fn new(expr: Expr, name: impl Into<String>) -> Self {
        Self {
            expr,
            name: name.into(),
        }
    }

    pub fn expr(&self) -> &Expr {
        &self.expr
    }

    pub fn name(&self) -> &str {
        &self.name
    }
}
