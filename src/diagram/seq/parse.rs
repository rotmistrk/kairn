//! Parse the text of a `sequenceDiagram` block. Tolerant: every line is
//! looked at, what cannot be understood is reported and skipped.

use super::model::SequenceModel;
use super::parse_decl::{parse_decl, Decl};
use super::parse_message::parse_message;
use super::parse_note::parse_note;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Keywords of Mermaid sequence diagrams that are known and not drawn.
const IGNORED: [&str; 16] = [
    "loop",
    "alt",
    "else",
    "opt",
    "par",
    "and",
    "end",
    "rect",
    "critical",
    "break",
    "activate",
    "deactivate",
    "title",
    "box",
    "autonumber",
    "link",
];

/// Parse `text` (the lines between the fences).
pub fn parse(text: &str) -> Parsed<SequenceModel> {
    let mut out = Parsed::new(SequenceModel::default());
    let mut header = false;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim_start();
        let indent = raw.chars().count() - line.chars().count();
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        if !header && !line.starts_with("%%") {
            header = true;
            parse_header(&mut out, n, indent, line);
            continue;
        }
        parse_line(&mut out, n, indent, line);
    }
    out
}

fn parse_header(out: &mut Parsed<SequenceModel>, n: usize, indent: usize, line: &str) {
    if line == "sequenceDiagram" {
        out.span(n, (indent, indent + line.chars().count()), TokenRole::Keyword);
        return;
    }
    out.error(n, (indent, indent + line.chars().count()), "expected `sequenceDiagram`");
    parse_line(out, n, indent, line);
}

fn parse_line(out: &mut Parsed<SequenceModel>, n: usize, indent: usize, line: &str) {
    let end = indent + line.chars().count();
    if line.starts_with("%%") {
        return out.span(n, (indent, end), TokenRole::Comment);
    }
    let word = line.split_whitespace().next().unwrap_or("");
    if IGNORED.contains(&word) {
        out.span(n, (indent, indent + word.chars().count()), TokenRole::Keyword);
        return out.warn(n, (indent, end), format!("`{word}` is not drawn (ignored)"));
    }
    let handled = match parse_decl(out, n, indent, line) {
        Decl::Done => true,
        Decl::NotADeclaration => parse_note(out, n, indent, line) || parse_message(out, n, indent, line),
    };
    if !handled {
        out.error(n, (indent, end), "cannot understand this line");
    }
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
