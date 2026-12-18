//! Parse the text of a flowchart block. Tolerant: every statement is looked
//! at, what cannot be understood is reported and skipped.

use super::cursor::Cursor;
use super::statement::statement;
use crate::diagram::graph::model::Graph;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Keywords that are known and not drawn.
const IGNORED: [&str; 8] = [
    "subgraph",
    "end",
    "direction",
    "classDef",
    "class",
    "style",
    "linkStyle",
    "click",
];

/// Directions Mermaid knows.
const DIRECTIONS: [&str; 5] = ["TD", "TB", "LR", "RL", "BT"];

/// Parse `text` (the lines between the fences).
pub fn parse(text: &str) -> Parsed<Graph> {
    let mut out = Parsed::new(Graph::default());
    let mut header = false;
    for (n, raw) in text.lines().enumerate() {
        let code = raw.split("%%").next().unwrap_or("");
        if code.len() < raw.len() {
            let start = code.chars().count();
            out.span(n, (start, raw.chars().count()), TokenRole::Comment);
        }
        if code.trim().is_empty() {
            continue;
        }
        if !header {
            header = true;
            if parse_header(&mut out, n, code) {
                continue;
            }
        }
        parse_line(&mut out, n, code);
    }
    out
}

/// `flowchart TD` / `graph LR`; true when the line was the header.
fn parse_header(out: &mut Parsed<Graph>, n: usize, line: &str) -> bool {
    let body = line.trim_start();
    let indent = line.chars().count() - body.chars().count();
    let mut words = body.split_whitespace();
    let keyword = words.next().unwrap_or("");
    if keyword != "flowchart" && keyword != "graph" {
        out.error(
            n,
            (indent, indent + keyword.chars().count()),
            "expected `flowchart TD` or `graph TD`",
        );
        return false;
    }
    out.span(n, (indent, indent + keyword.chars().count()), TokenRole::Keyword);
    let dir = words.next().unwrap_or("TD").trim_end_matches(';');
    let all = (indent, indent + body.chars().count());
    out.model.set_left_to_right(matches!(dir, "LR" | "RL"));
    match dir {
        "TD" | "TB" | "LR" => {}
        "RL" => out.warn(n, all, "`RL` is drawn left to right"),
        "BT" => out.warn(n, all, "`BT` is drawn top to bottom"),
        _ => out.warn(n, all, format!("unknown direction `{dir}`; drawn top to bottom")),
    }
    true
}

/// The statements of a line (`;` separates them).
fn parse_line(out: &mut Parsed<Graph>, n: usize, line: &str) {
    let mut col = 0;
    for piece in line.split(';') {
        let body = piece.trim_start();
        let start = col + piece.chars().count() - body.chars().count();
        col += piece.chars().count() + 1;
        if body.trim().is_empty() {
            continue;
        }
        let word = body.split_whitespace().next().unwrap_or("");
        if IGNORED.contains(&word) {
            out.span(n, (start, start + word.chars().count()), TokenRole::Keyword);
            let end = start + body.trim_end().chars().count();
            out.warn(n, (start, end), format!("`{word}` is not drawn (ignored)"));
            continue;
        }
        statement(out, n, &mut Cursor::new(body, start));
    }
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
