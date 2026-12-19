//! One flowchart statement: `A[Start] --> B{Ok?} -->|yes| C & D`.

use super::cursor::Cursor;
use super::link::Link;
use super::node_ref::NodeRef;
use super::parse_link::parse_link;
use super::parse_node::parse_node;
use crate::diagram::graph::edge::Edge;
use crate::diagram::graph::mark::Mark;
use crate::diagram::graph::model::Graph;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Read the statement at the cursor (line `n`) into the graph; returns the nodes it names.
pub fn statement(out: &mut Parsed<Graph>, n: usize, cur: &mut Cursor) -> Vec<usize> {
    let Some(mut left) = node_list(out, n, cur) else {
        unknown(out, n, cur);
        return Vec::new();
    };
    let mut named = left.clone();
    while let Some(link) = parse_link(cur) {
        out.span(n, link.cols, TokenRole::Arrow);
        let Some(right) = node_list(out, n, cur) else {
            let at = cur.col();
            out.error(n, (link.cols.0, at), "an arrow needs a node after it");
            return named;
        };
        connect(out, (&left, &right), &link);
        named.extend(&right);
        left = right;
    }
    cur.skip_spaces();
    if !cur.at_end() {
        unknown(out, n, cur);
    }
    named
}

fn unknown(out: &mut Parsed<Graph>, n: usize, cur: &Cursor) {
    let start = cur.col();
    let end = start + cur.rest().trim_end().chars().count();
    out.error(n, (start, end.max(start + 1)), "cannot understand this");
}

/// `A & B[Text] & C`: the nodes, added to the graph (with their labels).
fn node_list(out: &mut Parsed<Graph>, n: usize, cur: &mut Cursor) -> Option<Vec<usize>> {
    let mut nodes = vec![add_node(out, n, parse_node(cur)?)];
    loop {
        let mut probe = cur.clone();
        probe.skip_spaces();
        if !probe.eat("&") {
            return Some(nodes);
        }
        let node = parse_node(&mut probe)?;
        *cur = probe;
        nodes.push(add_node(out, n, node));
    }
}

fn add_node(out: &mut Parsed<Graph>, n: usize, node: NodeRef) -> usize {
    out.span(n, node.id_cols, TokenRole::Name);
    if let Some(cols) = node.label_cols {
        out.span(n, cols, TokenRole::Label);
    }
    match node.label {
        Some((text, shape)) => {
            let at = out.model.label(&node.id, &text);
            out.model.shape(at, shape);
            at
        }
        None => out.model.ensure(&node.id),
    }
}

/// Arrows from every node on the left to every node on the right.
fn connect(out: &mut Parsed<Graph>, sides: (&[usize], &[usize]), link: &Link) {
    let (left, right) = sides;
    for &a in left {
        for &b in right {
            let edge = Edge::new(a, b, &link.label)
                .styled(link.style, true)
                .with_marks((Mark::None, link.mark));
            out.model.push_edge(edge);
        }
    }
}
