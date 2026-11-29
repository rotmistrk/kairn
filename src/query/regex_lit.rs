//! RegexLit — a `/re/flags` literal and the `Regex` it compiles to.

use regex::{Regex, RegexBuilder};

use super::error::{QResult, QueryError};
use super::scan::Scanner;

/// A compiled regular expression written in a query.
#[derive(Clone, Debug)]
pub struct RegexLit {
    re: Regex,
}

impl RegexLit {
    /// Read the rest of `/re/flags` after the opening delimiter.
    pub fn parse(scan: &mut Scanner, delim: char) -> QResult<Self> {
        let start = scan.pos();
        let pattern = scan.until(delim)?;
        let flags = flags(scan, "ism")?;
        Ok(Self {
            re: compile(&pattern, &flags, start)?,
        })
    }

    pub fn is_match(&self, text: &str) -> bool {
        self.re.is_match(text)
    }

    pub fn regex(&self) -> &Regex {
        &self.re
    }
}

/// The letters right after a literal: only those in `allowed` are valid.
pub fn flags(scan: &mut Scanner, allowed: &str) -> QResult<String> {
    let mut out = String::new();
    while scan.peek().is_some_and(char::is_alphabetic) {
        let flag = scan.peek().unwrap_or(' ');
        if !allowed.contains(flag) {
            return Err(scan.error(format!("Unknown flag '{flag}' (use {allowed})")));
        }
        out.push(flag);
        scan.bump();
    }
    Ok(out)
}

/// Compile `pattern` with the flags `i`, `s` and `m`.
pub fn compile(pattern: &str, flags: &str, pos: usize) -> QResult<Regex> {
    RegexBuilder::new(pattern)
        .case_insensitive(flags.contains('i'))
        .dot_matches_new_line(flags.contains('s'))
        .multi_line(flags.contains('m'))
        .build()
        .map_err(|e| QueryError::new(pos, format!("Bad regular expression: {e}")))
}
