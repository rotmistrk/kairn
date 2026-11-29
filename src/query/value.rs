//! Value — what an expression gives: nothing, a number or text.

use std::cmp::Ordering;

/// A cell or the result of an expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Empty,
    Num(f64),
    Str(String),
}

impl Value {
    /// A cell's value: empty, a number if it reads as one, else text.
    pub fn from_cell(cell: &str) -> Self {
        let text = cell.trim();
        if text.is_empty() {
            return Self::Empty;
        }
        match parse_number(text) {
            Some(n) => Self::Num(n),
            None => Self::Str(cell.to_string()),
        }
    }

    pub fn from_bool(b: bool) -> Self {
        Self::Num(if b {
            1.0
        } else {
            0.0
        })
    }

    /// The text written into a result cell.
    pub fn text(&self) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Num(n) => format_number(*n),
            Self::Str(s) => s.clone(),
        }
    }

    pub fn num(&self) -> Option<f64> {
        match self {
            Self::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Empty)
    }

    /// Non-zero numbers and non-empty text.
    pub fn truthy(&self) -> bool {
        match self {
            Self::Empty => false,
            Self::Num(n) => *n != 0.0,
            Self::Str(s) => !s.is_empty(),
        }
    }

    /// Numbers compare as numbers, anything else as text. Empty is
    /// greater than everything (it sorts last).
    pub fn compare(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Empty, Self::Empty) => Ordering::Equal,
            (Self::Empty, _) => Ordering::Greater,
            (_, Self::Empty) => Ordering::Less,
            (Self::Num(a), Self::Num(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (a, b) => a.text().cmp(&b.text()),
        }
    }
}

fn parse_number(text: &str) -> Option<f64> {
    let first = text.chars().next()?;
    if !(first.is_ascii_digit() || matches!(first, '-' | '+' | '.')) {
        return None;
    }
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Whole numbers without a decimal point, others as short as they can be.
pub fn format_number(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 {
        format!("{}", n as i64)
    } else {
        format!("{n}")
    }
}
