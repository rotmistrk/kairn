//! Parsing `scan set|add|del` option values into changes.

use std::time::Duration;

use super::change::{Change, ListOp};
use super::groups::expand;

/// What a `scan` subcommand does with a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Set,
    Add,
    Del,
}

/// Option names `scan` accepts (without the dash).
pub const OPTIONS: &[&str] = &["ignore", "hide", "repos-depth", "poll", "tree-depth", "budget", "warn"];

/// The change `verb -option words` makes. `add`/`del` only edit lists.
pub fn parse_change(verb: Verb, option: &str, words: Vec<String>) -> Result<Change, String> {
    match option {
        "ignore" => list_op(verb, words).map(Change::Ignore),
        "hide" => list_op(verb, words).map(Change::Hide),
        _ if verb != Verb::Set => Err(format!("-{option} is a single value: use `scan set`")),
        _ => single(option, &one_word(option, words)?),
    }
}

fn list_op(verb: Verb, words: Vec<String>) -> Result<ListOp, String> {
    expand(&words).map_err(|g| format!("unknown scan group {g} (see `scan groups`)"))?;
    Ok(match verb {
        Verb::Set => ListOp::Set(words),
        Verb::Add => ListOp::Add(words),
        Verb::Del => ListOp::Del(words),
    })
}

fn one_word(option: &str, words: Vec<String>) -> Result<String, String> {
    match <[String; 1]>::try_from(words) {
        Ok([word]) => Ok(word),
        Err(_) => Err(format!("-{option} takes one value")),
    }
}

fn single(option: &str, value: &str) -> Result<Change, String> {
    match option {
        "repos-depth" => number(value).map(Change::ReposDepth),
        "poll" => off_or(value, duration).map(Change::Poll),
        "tree-depth" => off_or(value, number).map(Change::TreeDepth),
        "budget" => budget(value),
        "warn" => switch(value).map(Change::Warn),
        _ => Err(format!("unknown option -{option} (one of: -{})", OPTIONS.join(" -"))),
    }
}

fn off_or<T>(value: &str, parse: fn(&str) -> Result<T, String>) -> Result<Option<T>, String> {
    match value {
        "off" | "unlimited" => Ok(None),
        _ => parse(value).map(Some),
    }
}

fn number(value: &str) -> Result<u32, String> {
    value.parse().map_err(|_| format!("`{value}` is not a whole number"))
}

/// `500ms`, `10s`, `2m`; a bare number is seconds.
pub fn duration(value: &str) -> Result<Duration, String> {
    let bad = || format!("`{value}` is not a duration (500ms, 10s, 2m)");
    let (num, scale) = if let Some(n) = value.strip_suffix("ms") {
        (n, 0.001)
    } else if let Some(n) = value.strip_suffix('s') {
        (n, 1.0)
    } else if let Some(n) = value.strip_suffix('m') {
        (n, 60.0)
    } else {
        (value, 1.0)
    };
    let secs: f64 = num.parse().map_err(|_| bad())?;
    Duration::try_from_secs_f64(secs * scale).map_err(|_| bad())
}

/// `TIME/ENTRIES`, entries may end in `k` (thousands): `2s/50k`.
fn budget(value: &str) -> Result<Change, String> {
    let bad = || format!("`{value}` is not a budget (TIME/ENTRIES, e.g. 2s/50k)");
    let (time, entries) = value.split_once('/').ok_or_else(bad)?;
    let (digits, scale) = match entries.strip_suffix('k') {
        Some(d) => (d, 1000),
        None => (entries, 1),
    };
    let count: usize = digits.parse().map_err(|_| bad())?;
    Ok(Change::Budget(duration(time)?, count * scale))
}

fn switch(value: &str) -> Result<bool, String> {
    match value {
        "on" | "1" | "true" | "yes" => Ok(true),
        "off" | "0" | "false" | "no" => Ok(false),
        _ => Err(format!("`{value}` is not on or off")),
    }
}
