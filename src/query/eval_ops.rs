//! The operators of expressions: comparison and arithmetic.

use std::cmp::Ordering;

use super::ast::BinOp;
use super::value::Value;

/// `==`, `!=`, `<`, `<=`, `>`, `>=`: numbers compare as numbers, anything
/// else as text. An empty cell is never less or greater than anything.
pub fn compare(op: BinOp, a: &Value, b: &Value) -> Value {
    let equal = match (a, b) {
        (Value::Num(x), Value::Num(y)) => x == y,
        _ => a.text() == b.text(),
    };
    match op {
        BinOp::Eq => return Value::from_bool(equal),
        BinOp::Ne => return Value::from_bool(!equal),
        _ => {}
    }
    if a.is_empty() || b.is_empty() {
        return Value::from_bool(false);
    }
    let order = a.compare(b);
    Value::from_bool(match op {
        BinOp::Lt => order == Ordering::Less,
        BinOp::Le => order != Ordering::Greater,
        BinOp::Gt => order == Ordering::Greater,
        _ => order != Ordering::Less,
    })
}

/// `+ - * / % ^`. A side that is not a number makes the result empty, and
/// so does division by zero.
pub fn arithmetic(op: BinOp, a: &Value, b: &Value) -> Value {
    let (Some(x), Some(y)) = (a.num(), b.num()) else {
        return Value::Empty;
    };
    let n = match op {
        BinOp::Add => x + y,
        BinOp::Sub => x - y,
        BinOp::Mul => x * y,
        BinOp::Div | BinOp::Mod if y == 0.0 => return Value::Empty,
        BinOp::Div => x / y,
        BinOp::Mod => x % y,
        _ => x.powf(y),
    };
    if n.is_finite() {
        Value::Num(n)
    } else {
        Value::Empty
    }
}
