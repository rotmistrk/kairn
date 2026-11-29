//! ReplPart — one piece of a `s/re/repl/` replacement.

use std::mem::take;

use regex::Regex;

use super::error::{QResult, QueryError};

/// Literal text or a reference to a capture group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReplPart {
    Text(String),
    Group(usize),
    Named(String),
}

/// Split `repl` into parts. `\0`..`\9`, `\{12}` and `\{name}` name groups
/// of `re`; `\\`, `\n` and `\t` are characters; any other escape is an
/// error, as is a group `re` does not have.
pub fn parse_replacement(repl: &str, re: &Regex, pos: usize) -> QResult<Vec<ReplPart>> {
    let mut parts = Vec::new();
    let mut text = String::new();
    let mut chars = repl.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            text.push(ch);
            continue;
        }
        let escape = chars
            .next()
            .ok_or_else(|| QueryError::new(pos, "Replacement ends with a lone backslash"))?;
        match escape {
            '\\' => text.push('\\'),
            'n' => text.push('\n'),
            't' => text.push('\t'),
            d if d.is_ascii_digit() => flush(&mut parts, &mut text, group(d.to_string(), re, pos)?),
            '{' => {
                let name: String = chars.by_ref().take_while(|c| *c != '}').collect();
                flush(&mut parts, &mut text, group(name, re, pos)?);
            }
            other => {
                return Err(QueryError::new(
                    pos,
                    format!("Unknown escape \\{other} in replacement (use \\0-\\9, \\{{name}}, \\\\, \\n, \\t)"),
                ))
            }
        }
    }
    if !text.is_empty() {
        parts.push(ReplPart::Text(text));
    }
    Ok(parts)
}

fn flush(parts: &mut Vec<ReplPart>, text: &mut String, part: ReplPart) {
    if !text.is_empty() {
        parts.push(ReplPart::Text(take(text)));
    }
    parts.push(part);
}

fn group(name: String, re: &Regex, pos: usize) -> QResult<ReplPart> {
    if let Ok(n) = name.parse::<usize>() {
        if n >= re.captures_len() {
            return Err(QueryError::new(pos, format!("The pattern has no group {n}")));
        }
        return Ok(ReplPart::Group(n));
    }
    if re.capture_names().flatten().any(|n| n == name) {
        return Ok(ReplPart::Named(name));
    }
    Err(QueryError::new(pos, format!("The pattern has no group named {name}")))
}
