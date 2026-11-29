//! Aggregate functions: they run over all rows of a group.

use super::ast::Expr;
use super::ctx::Ctx;
use super::error::{QResult, QueryError};
use super::eval::eval;
use super::stats::percentile;
use super::value::Value;

/// `count`, `min`, `max`, `sum`, `avg`, `median`, `p`, and the one-column
/// forms of `any`, `first` and `last`.
pub fn aggregate(name: &str, args: &[Expr], ctx: &Ctx) -> QResult<Value> {
    let Some(rows) = ctx.group() else {
        return Err(QueryError::new(
            0,
            format!("{name}() works on groups of rows, not in where"),
        ));
    };
    if name == "count" && args.is_empty() {
        return Ok(Value::Num(rows.len() as f64));
    }
    match name {
        "first" | "any" | "last" => nth(name, 0, &args[0], ctx),
        "p" => {
            let at = eval(&args[0], ctx)?;
            let values = numbers(&column_values(&args[1], ctx)?);
            Ok(at
                .num()
                .and_then(|p| percentile(&values, p))
                .map_or(Value::Empty, Value::Num))
        }
        _ => reduce(name, &column_values(&args[0], ctx)?),
    }
}

/// The value of `arg` for each row of the group.
fn column_values(arg: &Expr, ctx: &Ctx) -> QResult<Vec<Value>> {
    let rows = ctx.group().unwrap_or(&[]);
    rows.iter().map(|row| eval(arg, &ctx.for_row(row))).collect()
}

fn numbers(values: &[Value]) -> Vec<f64> {
    values.iter().filter_map(Value::num).collect()
}

fn reduce(name: &str, values: &[Value]) -> QResult<Value> {
    let present: Vec<&Value> = values.iter().filter(|v| !v.is_empty()).collect();
    let nums = numbers(values);
    Ok(match name {
        "count" => Value::Num(present.len() as f64),
        "sum" => Value::Num(nums.iter().sum()),
        "avg" if nums.is_empty() => Value::Empty,
        "avg" => Value::Num(nums.iter().sum::<f64>() / nums.len() as f64),
        "median" => percentile(&nums, 50.0).map_or(Value::Empty, Value::Num),
        "min" => present
            .iter()
            .min_by(|a, b| a.compare(b))
            .map_or(Value::Empty, |v| (*v).clone()),
        "max" => present
            .iter()
            .max_by(|a, b| a.compare(b))
            .map_or(Value::Empty, |v| (*v).clone()),
        _ => Value::Empty,
    })
}

/// The `index`th value of `first` (from the start), `last` (from the end)
/// or `any` (input order), empty when the group is shorter.
pub fn nth(name: &str, index: usize, arg: &Expr, ctx: &Ctx) -> QResult<Value> {
    let Some(rows) = ctx.group() else {
        return Err(QueryError::new(
            0,
            format!("{name}() works on groups of rows, not in where"),
        ));
    };
    let row = if name == "last" {
        rows.len().checked_sub(index + 1).and_then(|i| rows.get(i))
    } else {
        rows.get(index)
    };
    row.map_or(Ok(Value::Empty), |r| eval(arg, &ctx.for_row(r)))
}
