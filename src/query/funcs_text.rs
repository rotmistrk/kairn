//! Text functions: len, lower, upper, num, str, trim, sub.

use super::ast::Expr;
use super::ctx::Ctx;
use super::error::{QResult, QueryError};
use super::eval::{eval, eval_text};
use super::subst::Subst;
use super::value::Value;

/// The text functions, or None when `name` is not one of them.
pub fn text_function(name: &str, args: &[Value]) -> Option<Value> {
    let text = args.first().map(Value::text).unwrap_or_default();
    Some(match name {
        "len" => Value::Num(text.chars().count() as f64),
        "lower" => Value::Str(text.to_lowercase()),
        "upper" => Value::Str(text.to_uppercase()),
        "str" => Value::Str(text),
        "num" => match Value::from_cell(&text) {
            Value::Num(n) => Value::Num(n),
            _ => Value::Empty,
        },
        "trim" | "ltrim" | "rtrim" => Value::Str(trim(name, &text, args.get(1))),
        _ => return None,
    })
}

/// Trim whitespace, or the characters of the second argument.
fn trim(name: &str, text: &str, chars: Option<&Value>) -> String {
    let set: Option<Vec<char>> = chars.map(|c| c.text().chars().collect());
    let strip = |c: char| set.as_ref().map_or(c.is_whitespace(), |s| s.contains(&c));
    match name {
        "ltrim" => text.trim_start_matches(strip).to_string(),
        "rtrim" => text.trim_end_matches(strip).to_string(),
        _ => text.trim_matches(strip).to_string(),
    }
}

/// `sub(expr, /re/, "repl" [, "g"])`.
pub fn sub(args: &[Expr], ctx: &Ctx) -> QResult<Value> {
    let Expr::Regex(re) = &args[1] else {
        return Err(QueryError::new(0, "sub() needs a /regex/ as its second argument"));
    };
    let repl = eval_text(&args[2], ctx)?;
    let global = match args.get(3) {
        Some(flag) => {
            let flags = eval_text(flag, ctx)?;
            flags.contains('g')
        }
        None => false,
    };
    let subst = Subst::from_parts(re.regex().clone(), &repl, global, 0)?;
    match eval(&args[0], ctx)? {
        Value::Empty => Ok(Value::Empty),
        other => Ok(Value::Str(subst.apply(&other.text()))),
    }
}
