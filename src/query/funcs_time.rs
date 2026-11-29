//! `unixt` and `strftime`.

use chrono::format::{Item, StrftimeItems};
use chrono::{DateTime, Local};

use super::ctx::Ctx;
use super::error::QResult;
use super::unixt::parse_unixt;
use super::value::Value;

/// The time functions, or None when `name` is not one of them. A cell that
/// is not a time gives an empty result and is counted in the notes.
pub fn time_function(name: &str, args: &[Value], ctx: &Ctx) -> Option<QResult<Value>> {
    match name {
        "unixt" => Some(Ok(unixt(args.first(), ctx))),
        "strftime" => Some(Ok(strftime(args, ctx))),
        _ => None,
    }
}

fn unixt(arg: Option<&Value>, ctx: &Ctx) -> Value {
    let Some(value) = arg.filter(|v| !v.is_empty()) else {
        return Value::Empty;
    };
    match parse_unixt(&value.text()) {
        Some(seconds) => Value::Num(seconds as f64),
        None => {
            ctx.notes().bad_time();
            Value::Empty
        }
    }
}

fn strftime(args: &[Value], ctx: &Ctx) -> Value {
    let (Some(format), Some(seconds)) = (args.first(), args.get(1).and_then(Value::num)) else {
        return Value::Empty;
    };
    let format = format.text();
    let valid = StrftimeItems::new(&format).all(|item| item != Item::Error);
    let when = DateTime::from_timestamp(seconds as i64, 0).filter(|_| valid);
    match when {
        Some(utc) => Value::Str(utc.with_timezone(&Local).format(&format).to_string()),
        None => {
            ctx.notes().bad_time();
            Value::Empty
        }
    }
}
