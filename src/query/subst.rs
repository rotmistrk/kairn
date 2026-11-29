//! Subst — an `s/re/repl/flags` literal.

use regex::{Captures, Regex};

use super::error::QResult;
use super::regex_lit::{compile, flags};
use super::repl_part::{parse_replacement, ReplPart};
use super::scan::Scanner;

/// A substitution: pattern, replacement and whether it replaces every match.
#[derive(Clone, Debug)]
pub struct Subst {
    re: Regex,
    parts: Vec<ReplPart>,
    global: bool,
}

impl Subst {
    /// Read the rest of `s/re/repl/flags` after the opening delimiter.
    pub fn parse(scan: &mut Scanner, delim: char) -> QResult<Self> {
        let start = scan.pos();
        let pattern = scan.until(delim)?;
        let repl = scan.until(delim)?;
        let flags = flags(scan, "gism")?;
        let re = compile(&pattern, &flags, start)?;
        let parts = parse_replacement(&repl, &re, start)?;
        Ok(Self {
            re,
            parts,
            global: flags.contains('g'),
        })
    }

    /// Build from the function form `sub(x, /re/, "repl", "g")`.
    pub fn from_parts(re: Regex, repl: &str, global: bool, pos: usize) -> QResult<Self> {
        let parts = parse_replacement(repl, &re, pos)?;
        Ok(Self { re, parts, global })
    }

    pub fn apply(&self, text: &str) -> String {
        let mut out = String::new();
        let mut last = 0;
        for caps in self.re.captures_iter(text) {
            let Some(whole) = caps.get(0) else {
                continue;
            };
            out.push_str(&text[last..whole.start()]);
            self.expand(&caps, &mut out);
            last = whole.end();
            if !self.global {
                break;
            }
        }
        out.push_str(&text[last..]);
        out
    }

    fn expand(&self, caps: &Captures, out: &mut String) {
        for part in &self.parts {
            match part {
                ReplPart::Text(t) => out.push_str(t),
                ReplPart::Group(n) => out.push_str(caps.get(*n).map_or("", |m| m.as_str())),
                ReplPart::Named(name) => out.push_str(caps.name(name).map_or("", |m| m.as_str())),
            }
        }
    }
}
