//! Parsing the smallest expressions: numbers, strings, columns, calls,
//! parentheses and regex literals.

use super::ast::Expr;
use super::error::{QResult, QueryError};
use super::funcs::arity;
use super::parser::Parser;

impl Parser {
    pub(super) fn atom(&mut self) -> QResult<Expr> {
        self.scan.skip_ws();
        match self.scan.peek() {
            Some('(') => self.parenthesized(),
            Some('"') => Ok(Expr::Str(self.scan.string()?)),
            Some('$') => self.column().map(Expr::Col),
            Some('/') => self.regex_literal(),
            Some(c) if c.is_ascii_digit() || c == '.' => self.number(),
            Some(c) if c.is_alphabetic() || c == '_' => self.name(),
            Some(c) => Err(self.scan.error(format!("Unexpected '{c}'"))),
            None => Err(self.scan.error("The expression ends too early")),
        }
    }

    fn parenthesized(&mut self) -> QResult<Expr> {
        self.scan.bump();
        let inner = self.expr()?;
        if !self.scan.eat(')') {
            return Err(self.scan.error("Missing )"));
        }
        Ok(inner)
    }

    fn number(&mut self) -> QResult<Expr> {
        match self.scan.number() {
            Some(n) => Ok(Expr::Num(n)),
            None => Err(self.scan.error("Not a number")),
        }
    }

    /// A function call, or `s` followed by a delimiter (a substitution).
    fn name(&mut self) -> QResult<Expr> {
        let start = self.scan.pos();
        let word = self.scan.word().unwrap_or_default();
        let next = self.scan.peek();
        if word == "s" {
            if let Some(delim) = next.filter(|c| is_delimiter(*c)) {
                self.scan.bump();
                return self.subst_literal(delim);
            }
        }
        self.scan.skip_ws();
        if self.scan.peek() != Some('(') {
            return Err(QueryError::new(
                start,
                format!("Unknown name '{word}' (columns are written $1, $name)"),
            ));
        }
        self.call(word, start)
    }

    fn call(&mut self, name: String, start: usize) -> QResult<Expr> {
        let (lo, hi) = arity(&name).ok_or_else(|| QueryError::new(start, format!("Unknown function '{name}'")))?;
        self.scan.bump();
        let mut args = Vec::new();
        if !self.scan.eat(')') {
            loop {
                args.push(self.expr()?);
                if self.scan.eat(')') {
                    break;
                }
                if !self.scan.eat(',') {
                    return Err(self.scan.error("Expected , or )"));
                }
            }
        }
        if args.len() < lo || args.len() > hi {
            let want = if lo == hi {
                lo.to_string()
            } else {
                format!("{lo} to {hi}")
            };
            return Err(QueryError::new(
                start,
                format!("{name}() takes {want} arguments, not {}", args.len()),
            ));
        }
        Ok(Expr::Call { name, args })
    }

    /// `$3`, `$name` or `${any header text}`: the 0-based column.
    pub(super) fn column(&mut self) -> QResult<usize> {
        let start = self.scan.pos();
        self.scan.bump();
        match self.scan.peek() {
            Some(c) if c.is_ascii_digit() => self.column_number(start),
            Some('{') => {
                self.scan.bump();
                let name = self.scan.until('}')?;
                self.column_named(&name, start)
            }
            Some(c) if c.is_alphabetic() || c == '_' => {
                let name = self.scan.word().unwrap_or_default();
                self.column_named(&name, start)
            }
            _ => Err(QueryError::new(start, "A column is $1, $name or ${some name}")),
        }
    }

    fn column_number(&mut self, start: usize) -> QResult<usize> {
        let from = self.scan.pos();
        while self.scan.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.scan.bump();
        }
        let n: usize = self.scan.slice(from, self.scan.pos()).parse().unwrap_or(0);
        if n == 0 || n > self.ncols {
            let msg = format!("No column ${n}: the table has {} columns, counted from $1", self.ncols);
            return Err(QueryError::new(start, msg));
        }
        Ok(n - 1)
    }

    fn column_named(&self, name: &str, start: usize) -> QResult<usize> {
        if self.headers.is_empty() {
            return Err(QueryError::new(
                start,
                format!("${name}: the table has no header row, use $1, $2"),
            ));
        }
        let exact = self.headers.iter().position(|h| h == name);
        let loose = || self.headers.iter().position(|h| h.eq_ignore_ascii_case(name));
        exact
            .or_else(loose)
            .ok_or_else(|| QueryError::new(start, format!("No column named '{name}'")))
    }
}

/// Characters that may delimit `s/re/repl/`.
fn is_delimiter(c: char) -> bool {
    !c.is_alphanumeric() && !c.is_whitespace() && !matches!(c, '\\' | '(' | ')' | ',' | '_' | '"')
}
