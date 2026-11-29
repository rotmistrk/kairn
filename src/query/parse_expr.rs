//! Parsing expressions: operators and their precedence.

use super::ast::{BinOp, Expr};
use super::error::QResult;
use super::parser::Parser;
use super::regex_lit::RegexLit;
use super::subst::Subst;

impl Parser {
    pub(super) fn expr(&mut self) -> QResult<Expr> {
        self.binary_chain(&[("||", BinOp::Or)], Self::and)
    }

    fn and(&mut self) -> QResult<Expr> {
        self.binary_chain(&[("&&", BinOp::And)], Self::not)
    }

    fn not(&mut self) -> QResult<Expr> {
        self.scan.skip_ws();
        let negation = self.scan.peek() == Some('!') && !matches!(self.scan.peek_at(1), Some('=' | '~'));
        if negation {
            self.scan.bump();
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.cmp()
    }

    fn cmp(&mut self) -> QResult<Expr> {
        let left = self.sum()?;
        for (text, negate) in [("!~", true), ("~", false)] {
            if self.scan.eat_str(text) {
                return self.match_rhs(left, negate);
            }
        }
        const OPS: [(&str, BinOp); 6] = [
            ("==", BinOp::Eq),
            ("!=", BinOp::Ne),
            ("<=", BinOp::Le),
            (">=", BinOp::Ge),
            ("<", BinOp::Lt),
            (">", BinOp::Gt),
        ];
        for (text, op) in OPS {
            if self.scan.eat_str(text) {
                let right = self.sum()?;
                return Ok(Expr::Bin(op, Box::new(left), Box::new(right)));
            }
        }
        Ok(left)
    }

    /// The right side of `~` / `!~`: `/re/` or `s/re/repl/`.
    fn match_rhs(&mut self, target: Expr, negate: bool) -> QResult<Expr> {
        let target = Box::new(target);
        match self.atom()? {
            Expr::Regex(re) => Ok(Expr::Match { target, re, negate }),
            Expr::Replace { subst, .. } if !negate => Ok(Expr::Replace { target, subst }),
            Expr::Replace { .. } => Err(self.scan.error("!~ takes /re/, not a substitution")),
            _ => Err(self.scan.error("~ needs /re/ or s/re/repl/ on its right")),
        }
    }

    fn sum(&mut self) -> QResult<Expr> {
        self.binary_chain(&[("+", BinOp::Add), ("-", BinOp::Sub)], Self::prod)
    }

    fn prod(&mut self) -> QResult<Expr> {
        self.binary_chain(&[("*", BinOp::Mul), ("/", BinOp::Div), ("%", BinOp::Mod)], Self::pow)
    }

    fn pow(&mut self) -> QResult<Expr> {
        let base = self.unary()?;
        if self.scan.eat('^') {
            let exp = self.pow()?;
            return Ok(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(exp)));
        }
        Ok(base)
    }

    fn unary(&mut self) -> QResult<Expr> {
        if self.scan.eat('-') {
            return Ok(Expr::Neg(Box::new(self.unary()?)));
        }
        self.atom()
    }

    /// `next (op next)*`, left-associative, for the operators in `ops`.
    fn binary_chain(&mut self, ops: &[(&str, BinOp)], next: fn(&mut Self) -> QResult<Expr>) -> QResult<Expr> {
        let mut left = next(self)?;
        'more: loop {
            for (text, op) in ops {
                if self.at_operator(text) {
                    self.scan.eat_str(text);
                    let right = next(self)?;
                    left = Expr::Bin(*op, Box::new(left), Box::new(right));
                    continue 'more;
                }
            }
            return Ok(left);
        }
    }

    /// True when `text` is next (nothing is consumed).
    fn at_operator(&mut self, text: &str) -> bool {
        let save = self.scan.pos();
        let found = self.scan.eat_str(text);
        self.scan.set_pos(save);
        found
    }

    /// `/re/flags` or `s/re/repl/flags`, the opening `/` or `s` already
    /// recognised by the caller.
    pub(super) fn regex_literal(&mut self) -> QResult<Expr> {
        self.scan.bump();
        Ok(Expr::Regex(RegexLit::parse(&mut self.scan, '/')?))
    }

    pub(super) fn subst_literal(&mut self, delim: char) -> QResult<Expr> {
        let subst = Subst::parse(&mut self.scan, delim)?;
        Ok(Expr::Replace {
            target: Box::new(Expr::Str(String::new())),
            subst,
        })
    }
}
