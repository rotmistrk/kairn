//! Parse the text of an `erDiagram` block. Tolerant: what cannot be
//! understood is reported and skipped.

use super::relation::read;
use crate::diagram::graph::edge::Edge;
use crate::diagram::graph::mark::Mark;
use crate::diagram::graph::model::Graph;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Parse `text` (the lines between the fences).
pub fn parse(text: &str) -> Parsed<Graph> {
    let mut out = Parsed::new(Graph::default());
    let mut header = false;
    // The entity whose attribute block is open.
    let mut block: Option<usize> = None;
    for (n, raw) in text.lines().enumerate() {
        let line = raw.split("%%").next().unwrap_or("").trim_end();
        let body = line.trim_start();
        let indent = line.chars().count() - body.chars().count();
        if body.is_empty() {
            continue;
        }
        let cols = (indent, indent + body.chars().count());
        if !header {
            header = true;
            if body == "erDiagram" {
                out.span(n, cols, TokenRole::Keyword);
                continue;
            }
            out.error(n, cols, "expected `erDiagram`");
        }
        block = line_in(&mut out, n, (cols, body), block);
    }
    if block.is_some() {
        out.warn(
            text.lines().count().saturating_sub(1),
            (0, 0),
            "an attribute block is not closed with `}`",
        );
    }
    out
}

/// One line; returns the entity whose block is open after it.
fn line_in(out: &mut Parsed<Graph>, n: usize, line: ((usize, usize), &str), block: Option<usize>) -> Option<usize> {
    let (cols, body) = line;
    if let Some(entity) = block {
        if body == "}" {
            return None;
        }
        out.span(n, cols, TokenRole::Label);
        out.model.add_line(entity, 0, &attribute(body));
        return block;
    }
    if let Some(name) = body.strip_suffix('{') {
        let name = name.trim().trim_matches('"');
        out.span(n, (cols.0, cols.0 + name.chars().count()), TokenRole::Name);
        return Some(out.model.ensure(name));
    }
    if !relation(out, n, cols, body) {
        let at = out.model.index_of(body.trim_matches('"'));
        match at {
            Some(_) => {}
            None if !body.contains(char::is_whitespace) => {
                out.model.ensure(body.trim_matches('"'));
            }
            None => out.error(n, cols, "expected `A ||--o{ B : label` or `A {`"),
        }
    }
    None
}

/// `string name PK "comment"`: the attribute as shown (the comment dropped).
fn attribute(body: &str) -> String {
    let code = body.split('"').next().unwrap_or(body);
    code.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A relationship line, added as an arrow without heads; false when it is not one.
fn relation(out: &mut Parsed<Graph>, n: usize, cols: (usize, usize), body: &str) -> bool {
    let Some(r) = read(body) else {
        return false;
    };
    let col = |byte: usize| cols.0 + body[..byte].chars().count();
    out.span(n, (col(r.op.0), col(r.op.1)), TokenRole::Arrow);
    if r.left.is_empty() || r.right.is_empty() {
        out.error(n, cols, "a relationship needs an entity on each side");
        return true;
    }
    let (a, b) = (out.model.ensure(&r.left), out.model.ensure(&r.right));
    let edge = Edge::new(a, b, &r.label)
        .styled(r.style, false)
        .with_marks((Mark::None, Mark::None))
        .with_texts(&r.cards.0, &r.cards.1);
    out.model.push_edge(edge);
    true
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
