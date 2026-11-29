//! Parsing one select item: an expression, a column range, or
//! `first(n, expr)` and friends (which make n columns), plus `as name`.

use super::ast::Expr;
use super::error::{QResult, QueryError};
use super::item::Item;
use super::parser::Parser;

impl Parser {
    pub(super) fn item(&mut self, items: &mut Vec<Item>) -> QResult<()> {
        self.scan.skip_ws();
        let start = self.scan.pos();
        let expr = self.expr()?;
        let text = self.scan.slice(start, self.scan.pos()).trim().to_string();
        if let Some(cols) = self.range(&expr)? {
            items.extend(cols.into_iter().map(|c| self.column_item(c)));
            return Ok(());
        }
        let alias = self.alias()?;
        if let Some(parts) = self.nth_items(&expr, alias.as_deref(), start)? {
            items.extend(parts);
            return Ok(());
        }
        let name = match (&alias, &expr) {
            (Some(a), _) => a.clone(),
            (None, Expr::Col(c)) => self.column_item(*c).name().to_string(),
            _ => text,
        };
        items.push(Item::new(expr, name));
        Ok(())
    }

    fn alias(&mut self) -> QResult<Option<String>> {
        if !self.scan.eat_keyword("as") {
            return Ok(None);
        }
        match self.scan.word() {
            Some(w) => Ok(Some(w)),
            None => Err(self.scan.error("A name is expected after 'as'")),
        }
    }

    /// `first(3, e)` as three columns `first.1 .. first.3` (or `as.1 ..`);
    /// None when `expr` is not one of those calls.
    fn nth_items(&self, expr: &Expr, alias: Option<&str>, start: usize) -> QResult<Option<Vec<Item>>> {
        let Expr::Call { name, args } = expr else {
            return Ok(None);
        };
        if !matches!(name.as_str(), "first" | "last" | "any") || args.len() != 2 {
            return Ok(None);
        }
        let count = match &args[0] {
            Expr::Num(n) if *n >= 1.0 && n.fract() == 0.0 => *n as usize,
            _ => {
                return Err(QueryError::new(
                    start,
                    format!("{name}(n, expr) needs a whole number n"),
                ))
            }
        };
        let base = alias.unwrap_or(name);
        let items = (0..count)
            .map(|index| {
                let nth = Expr::Nth {
                    name: name.clone(),
                    index,
                    arg: Box::new(args[1].clone()),
                };
                Item::new(nth, format!("{base}.{}", index + 1))
            })
            .collect();
        Ok(Some(items))
    }
}
