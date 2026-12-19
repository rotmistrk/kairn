//! Parse the text of a flowchart block. Tolerant: every statement is looked
//! at, what cannot be understood is reported and skipped.

use super::cursor::Cursor;
use super::statement::statement;
use crate::diagram::graph::model::Graph;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Keywords that are known and not drawn.
const IGNORED: [&str; 6] = ["direction", "classDef", "class", "style", "linkStyle", "click"];

/// Directions Mermaid knows.
const DIRECTIONS: [&str; 5] = ["TD", "TB", "LR", "RL", "BT"];

/// Parse `text` (the lines between the fences).
pub fn parse(text: &str) -> Parsed<Graph> {
    let mut out = Parsed::new(Graph::default());
    let mut header = false;
    // Open subgraphs, innermost last.
    let mut open: Vec<usize> = Vec::new();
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
        parse_line(&mut out, n, code, &mut open);
    }
    if !open.is_empty() {
        out.warn(
            text.lines().count().saturating_sub(1),
            (0, 0),
            "a subgraph is not closed with `end`",
        );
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
fn parse_line(out: &mut Parsed<Graph>, n: usize, line: &str, open: &mut Vec<usize>) {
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
        if group_line(out, (n, start), body, open) {
            continue;
        }
        let named = statement(out, n, &mut Cursor::new(body, start));
        if let Some(&inner) = open.last() {
            // Nodes named inside a subgraph belong to it (the first subgraph that names them).
            for node in named {
                out.model.put_in(inner, node);
            }
        }
    }
}

/// `subgraph id [Title]`, `subgraph Title`, `end`; false for other lines.
fn group_line(out: &mut Parsed<Graph>, at: (usize, usize), body: &str, open: &mut Vec<usize>) -> bool {
    let (n, start) = at;
    let end = start + body.trim_end().chars().count();
    if body.trim() == "end" {
        out.span(n, (start, start + 3), TokenRole::Keyword);
        if open.pop().is_none() {
            out.warn(n, (start, end), "`end` without a subgraph (ignored)");
        }
        return true;
    }
    let Some(rest) = body.strip_prefix("subgraph") else {
        return false;
    };
    out.span(n, (start, start + 8), TokenRole::Keyword);
    let rest = rest.trim();
    let title = match (rest.find('['), rest.rfind(']')) {
        (Some(a), Some(b)) if a < b => rest[a + 1..b].trim().trim_matches('"'),
        _ => rest.trim_matches('"'),
    };
    if !open.is_empty() {
        out.warn(n, (start, end), "a subgraph inside a subgraph is drawn beside it");
    }
    open.push(out.model.add_subgraph(title));
    true
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
