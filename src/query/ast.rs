//! Expr — the parsed form of an expression.

use super::funcs::is_aggregate;
use super::regex_lit::RegexLit;
use super::subst::Subst;

/// Binary operators, lowest precedence first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinOp {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Pow,
}

/// An expression over the columns of a row.
#[derive(Clone, Debug)]
pub enum Expr {
    Num(f64),
    Str(String),
    /// A column, 0-based.
    Col(usize),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Bin(BinOp, Box<Expr>, Box<Expr>),
    /// `target ~ /re/` or `target !~ /re/`.
    Match {
        target: Box<Expr>,
        re: RegexLit,
        negate: bool,
    },
    /// `target ~ s/re/repl/`.
    Replace {
        target: Box<Expr>,
        subst: Subst,
    },
    /// A regex literal as a function argument.
    Regex(RegexLit),
    Call {
        name: String,
        args: Vec<Expr>,
    },
    /// The `index`th value (0-based) of `first`, `last` or `any`.
    Nth {
        name: String,
        index: usize,
        arg: Box<Expr>,
    },
}

impl Expr {
    /// True when the expression computes over a whole group of rows.
    pub fn has_aggregate(&self) -> bool {
        match self {
            Self::Nth { .. } => true,
            Self::Call { name, args } => is_aggregate(name) || args.iter().any(Self::has_aggregate),
            Self::Neg(e) | Self::Not(e) => e.has_aggregate(),
            Self::Bin(_, a, b) => a.has_aggregate() || b.has_aggregate(),
            Self::Match { target, .. } | Self::Replace { target, .. } => target.has_aggregate(),
            _ => false,
        }
    }
}
