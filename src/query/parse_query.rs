//! Parsing a whole query: the select list, `where`, `group by`,
//! `order by` and `limit`.

use super::ast::Expr;
use super::error::{QResult, QueryError};
use super::item::Item;
use super::order_key::{OrderBy, OrderKey};
use super::parsed_query::Query;
use super::parser::Parser;

impl Parser {
    /// A query, with or without the leading word `select`.
    pub fn query(&mut self) -> QResult<Query> {
        self.scan.eat_keyword("select");
        let items = self.items()?;
        let filter = if self.scan.eat_keyword("where") {
            Some(self.expr()?)
        } else {
            None
        };
        let group_by = if self.keyword_pair("group", "by")? {
            self.expr_list()?
        } else {
            Vec::new()
        };
        let order = if self.keyword_pair("order", "by")? {
            self.order_keys()?
        } else {
            Vec::new()
        };
        let limit = self.limit()?;
        if !self.scan.at_end() {
            return Err(self
                .scan
                .error("Unexpected text (clauses go where, group by, order by, limit)"));
        }
        Ok(Query {
            items,
            filter,
            group_by,
            order,
            limit,
        })
    }

    fn keyword_pair(&mut self, first: &str, second: &str) -> QResult<bool> {
        if !self.scan.eat_keyword(first) {
            return Ok(false);
        }
        if !self.scan.eat_keyword(second) {
            return Err(self.scan.error(format!("Expected '{second}' after '{first}'")));
        }
        Ok(true)
    }

    fn limit(&mut self) -> QResult<Option<usize>> {
        if !self.scan.eat_keyword("limit") {
            return Ok(None);
        }
        match self.scan.number() {
            Some(n) if n >= 0.0 && n.fract() == 0.0 => Ok(Some(n as usize)),
            _ => Err(self.scan.error("limit needs a whole number")),
        }
    }

    fn expr_list(&mut self) -> QResult<Vec<Expr>> {
        let mut list = vec![self.expr()?];
        while self.scan.eat(',') {
            list.push(self.expr()?);
        }
        Ok(list)
    }

    fn order_keys(&mut self) -> QResult<Vec<OrderKey>> {
        let mut keys = Vec::new();
        loop {
            let by_list = self.order_by()?;
            let descending = if self.scan.eat_keyword("desc") {
                true
            } else {
                self.scan.eat_keyword("asc");
                false
            };
            keys.extend(by_list.into_iter().map(|by| OrderKey::new(by, descending)));
            if !self.scan.eat(',') {
                return Ok(keys);
            }
        }
    }

    /// One key: an output column number, an expression, or a column range.
    fn order_by(&mut self) -> QResult<Vec<OrderBy>> {
        let start = self.scan.pos();
        let expr = self.expr()?;
        if let Some(range) = self.range(&expr)? {
            return Ok(range.into_iter().map(|c| OrderBy::Expr(Expr::Col(c))).collect());
        }
        match expr {
            Expr::Num(n) if n >= 1.0 && n.fract() == 0.0 => Ok(vec![OrderBy::Output(n as usize - 1)]),
            Expr::Num(_) => Err(QueryError::new(start, "order by N counts output columns from 1")),
            other => Ok(vec![OrderBy::Expr(other)]),
        }
    }

    /// `$4..7` after the column expression `first`: the columns it spans.
    pub(super) fn range(&mut self, first: &Expr) -> QResult<Option<Vec<usize>>> {
        let Expr::Col(from) = first else {
            return Ok(None);
        };
        if !self.scan.eat_str("..") {
            return Ok(None);
        }
        let to = match self.scan.number() {
            Some(n) if n >= 1.0 && (n as usize) <= self.ncols => n as usize - 1,
            _ => {
                return Err(self
                    .scan
                    .error(format!("A range ends at a column number 1 to {}", self.ncols)))
            }
        };
        if to < *from {
            return Err(self.scan.error("A range goes up: $4..7"));
        }
        Ok(Some((*from..=to).collect()))
    }

    fn items(&mut self) -> QResult<Vec<Item>> {
        if self.scan.eat('*') {
            return Ok((0..self.ncols).map(|c| self.column_item(c)).collect());
        }
        let mut items = Vec::new();
        loop {
            self.item(&mut items)?;
            if !self.scan.eat(',') {
                break;
            }
        }
        check_unique_generated(&items, self.scan.pos())?;
        Ok(items)
    }

    pub(super) fn column_item(&self, col: usize) -> Item {
        let name = self
            .headers
            .get(col)
            .cloned()
            .unwrap_or_else(|| format!("${}", col + 1));
        Item::new(Expr::Col(col), name)
    }
}

/// Names made by `first(n, ..)` and friends must not repeat.
fn check_unique_generated(items: &[Item], pos: usize) -> QResult<()> {
    for (i, item) in items.iter().enumerate() {
        let generated = matches!(item.expr(), Expr::Nth { .. }) && item.name().contains('.');
        if generated && items[..i].iter().any(|other| other.name() == item.name()) {
            return Err(QueryError::new(
                pos,
                format!("Two columns are named {}: add 'as' to one", item.name()),
            ));
        }
    }
    Ok(())
}
