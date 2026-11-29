//! Scalar functions: math, text and units.

use super::ast::Expr;
use super::ctx::Ctx;
use super::error::{QResult, QueryError};
use super::eval::eval;
use super::funcs_text::{sub, text_function};
use super::funcs_time::time_function;
use super::value::Value;

/// Call the function `name` on `args`.
pub fn scalar(name: &str, args: &[Expr], ctx: &Ctx) -> QResult<Value> {
    if name == "sub" {
        return sub(args, ctx);
    }
    let values = args.iter().map(|a| eval(a, ctx)).collect::<QResult<Vec<_>>>()?;
    if let Some(v) = math_function(name, &values) {
        return Ok(v);
    }
    if let Some(v) = text_function(name, &values) {
        return Ok(v);
    }
    time_function(name, &values, ctx).unwrap_or_else(|| Err(QueryError::new(0, format!("Unknown function '{name}'"))))
}

/// abs, sqrt, round, floor, ceil and the binary units. A non-number gives
/// an empty result.
fn math_function(name: &str, args: &[Value]) -> Option<Value> {
    let unit_shift = match name {
        "KiB" => Some(10),
        "MiB" => Some(20),
        "GiB" => Some(30),
        "TiB" => Some(40),
        _ => None,
    };
    let known = unit_shift.is_some() || matches!(name, "abs" | "sqrt" | "round" | "floor" | "ceil");
    if !known {
        return None;
    }
    let Some(x) = args.first().and_then(Value::num) else {
        return Some(Value::Empty);
    };
    let n = match (name, unit_shift) {
        (_, Some(shift)) => x / 2f64.powi(shift),
        ("abs", _) => x.abs(),
        ("sqrt", _) => x.sqrt(),
        ("floor", _) => x.floor(),
        ("ceil", _) => x.ceil(),
        _ => round(x, args.get(1).and_then(Value::num).unwrap_or(0.0)),
    };
    Some(if n.is_finite() {
        Value::Num(n)
    } else {
        Value::Empty
    })
}

fn round(x: f64, digits: f64) -> f64 {
    let scale = 10f64.powi(digits as i32);
    (x * scale).round() / scale
}
