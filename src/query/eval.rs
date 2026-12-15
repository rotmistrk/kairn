//! Evaluating an expression on a row or a group.

use super::ast::{BinOp, Expr};
use super::ctx::Ctx;
use super::error::{QResult, QueryError};
use super::eval_ops::{arithmetic, compare};
use super::funcs::is_aggregate;
use super::funcs_agg::{aggregate, nth};
use super::funcs_scalar::scalar;
use super::value::Value;

pub fn eval(expr: &Expr, ctx: &Ctx) -> QResult<Value> {
    match expr {
        Expr::Num(n) => Ok(Value::Num(*n)),
        Expr::Str(s) => Ok(Value::Str(s.clone())),
        Expr::Col(c) => Ok(ctx.cell(*c)),
        Expr::Neg(e) => {
            let value = eval(e, ctx)?;
            Ok(value.num().map_or(Value::Empty, |n| Value::Num(-n)))
        }
        Expr::Not(e) => Ok(Value::from_bool(!eval_truthy(e, ctx)?)),
        Expr::Bin(op, a, b) => binary(*op, a, b, ctx),
        Expr::Match { target, re, negate } => {
            let text = eval_text(target, ctx)?;
            Ok(Value::from_bool(re.is_match(&text) != *negate))
        }
        Expr::Replace { target, subst } => match eval(target, ctx)? {
            Value::Empty => Ok(Value::Empty),
            other => Ok(Value::Str(subst.apply(&other.text()))),
        },
        Expr::Regex(_) => Err(QueryError::new(
            0,
            "A /regex/ goes after ~ or in a function such as sub()",
        )),
        Expr::Call { name, args } if is_aggregate(name) => aggregate(name, args, ctx),
        Expr::Call { name, args } => scalar(name, args, ctx),
        Expr::Nth { name, index, arg } => nth(name, *index, arg, ctx),
    }
}

/// `expr` as a condition.
pub fn eval_truthy(expr: &Expr, ctx: &Ctx) -> QResult<bool> {
    let value = eval(expr, ctx)?;
    Ok(value.truthy())
}

/// `expr` as text.
pub fn eval_text(expr: &Expr, ctx: &Ctx) -> QResult<String> {
    let value = eval(expr, ctx)?;
    Ok(value.text())
}

fn binary(op: BinOp, a: &Expr, b: &Expr, ctx: &Ctx) -> QResult<Value> {
    match op {
        BinOp::Or => Ok(Value::from_bool(eval_truthy(a, ctx)? || eval_truthy(b, ctx)?)),
        BinOp::And => Ok(Value::from_bool(eval_truthy(a, ctx)? && eval_truthy(b, ctx)?)),
        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge => {
            Ok(compare(op, &eval(a, ctx)?, &eval(b, ctx)?))
        }
        _ => Ok(arithmetic(op, &eval(a, ctx)?, &eval(b, ctx)?)),
    }
}
