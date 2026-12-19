//! Parse the text of a `classDiagram` block. Tolerant: what cannot be
//! understood is reported and skipped.

use super::members::{compartment, generic};
use super::relation::read;
use crate::diagram::graph::edge::Edge;
use crate::diagram::graph::model::Graph;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// A line of the block and where its text starts.
struct Line<'a> {
    n: usize,
    cols: (usize, usize),
    body: &'a str,
}

/// Parse `text` (the lines between the fences).
pub fn parse(text: &str) -> Parsed<Graph> {
    let mut out = Parsed::new(Graph::default());
    let mut header = false;
    // The class whose `{ ... }` block is open.
    let mut block: Option<usize> = None;
    for (n, raw) in text.lines().enumerate() {
        let code = raw.split("%%").next().unwrap_or("").trim_end();
        let body = code.trim_start();
        if body.is_empty() {
            continue;
        }
        let indent = code.chars().count() - body.chars().count();
        let line = Line {
            n,
            cols: (indent, indent + body.chars().count()),
            body,
        };
        if !header {
            header = true;
            if body == "classDiagram" {
                out.span(n, line.cols, TokenRole::Keyword);
                continue;
            }
            out.error(n, line.cols, "expected `classDiagram`");
        }
        block = statement(&mut out, &line, block);
    }
    if block.is_some() {
        out.warn(
            text.lines().count().saturating_sub(1),
            (0, 0),
            "a class block is not closed with `}`",
        );
    }
    out
}

/// One line; returns the class whose block is open after it.
fn statement(out: &mut Parsed<Graph>, line: &Line, block: Option<usize>) -> Option<usize> {
    let body = line.body;
    if let Some(class) = block {
        if body == "}" {
            return None;
        }
        out.span(line.n, line.cols, TokenRole::Label);
        out.model.add_line(class, compartment(body), body);
        return block;
    }
    if let Some(rest) = body.strip_prefix("class ") {
        return class_line(out, line, rest);
    }
    if let Some(dir) = body.strip_prefix("direction ") {
        out.span(line.n, (line.cols.0, line.cols.0 + 9), TokenRole::Keyword);
        out.model.set_left_to_right(matches!(dir.trim(), "LR" | "RL"));
        return None;
    }
    if body.starts_with("<<") || body.starts_with("note") || body.starts_with("style") {
        out.warn(
            line.n,
            line.cols,
            "annotations, notes and styles are not drawn (ignored)",
        );
        return None;
    }
    if !relation(out, line) && !member(out, line) {
        out.error(
            line.n,
            line.cols,
            "expected a class, a member (`A : +x`) or a relation (`A <|-- B`)",
        );
    }
    None
}

/// `class Name`, `class Name {`, `class Name~T~`: the class; its block is open after `{`.
fn class_line(out: &mut Parsed<Graph>, line: &Line, rest: &str) -> Option<usize> {
    out.span(line.n, (line.cols.0, line.cols.0 + 5), TokenRole::Keyword);
    let (name, open) = match rest.trim().strip_suffix('{') {
        Some(name) => (name.trim(), true),
        None => (rest.trim(), false),
    };
    let start = line.cols.0 + 6;
    out.span(line.n, (start, start + name.chars().count()), TokenRole::Name);
    let at = out.model.ensure(name);
    out.model.label(name, &generic(name));
    open.then_some(at)
}

/// `Animal : +int age`; false when the line is not one.
fn member(out: &mut Parsed<Graph>, line: &Line) -> bool {
    let Some((class, member)) = line.body.split_once(':') else {
        return false;
    };
    let (class, member) = (class.trim(), member.trim());
    if class.is_empty() || class.contains(char::is_whitespace) || member.is_empty() {
        return false;
    }
    out.span(
        line.n,
        (line.cols.0, line.cols.0 + class.chars().count()),
        TokenRole::Name,
    );
    let at = out.model.ensure(class);
    out.model.add_line(at, compartment(member), member);
    true
}

/// A relation line, added as an arrow with its end marks; false when it is not one.
fn relation(out: &mut Parsed<Graph>, line: &Line) -> bool {
    let Some(r) = read(line.body) else {
        return false;
    };
    let col = |byte: usize| line.cols.0 + line.body[..byte].chars().count();
    out.span(line.n, (col(r.op.0), col(r.op.1)), TokenRole::Arrow);
    if r.left.is_empty() || r.right.is_empty() {
        out.error(line.n, line.cols, "a relation needs a class on each side");
        return true;
    }
    let (a, b) = (out.model.ensure(&r.left), out.model.ensure(&r.right));
    let edge = Edge::new(a, b, &r.label)
        .styled(r.style, false)
        .with_marks(r.marks)
        .with_texts(&r.cards.0, &r.cards.1);
    out.model.push_edge(edge);
    true
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
