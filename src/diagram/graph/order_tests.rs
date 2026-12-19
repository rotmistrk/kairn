// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::graph::layers::layer;
use crate::diagram::graph::model::Graph;
use crate::diagram::graph::slot::Slot;

fn ordered(edges: &[(&str, &str)]) -> (Graph, Layered) {
    let mut g = Graph::default();
    for (a, b) in edges {
        let (a, b) = (g.ensure(a), g.ensure(b));
        g.connect(a, b, "");
    }
    let mut l = Layered::build(&g, &layer(&g));
    order(&mut l);
    (g, l)
}

fn names(g: &Graph, l: &Layered, row: usize) -> Vec<String> {
    l.rows[row]
        .iter()
        .map(|s| match l.slots[*s] {
            Slot::Node(n) => g.nodes()[n].id().to_string(),
            Slot::Pass => "·".to_string(),
        })
        .collect()
}

#[test]
fn children_line_up_under_their_parents() {
    // a and b on top; b's child y is declared first but goes right, under b.
    let (g, l) = ordered(&[("b", "y"), ("a", "x"), ("a", "x2"), ("b", "y2")]);
    let top = names(&g, &l, 0);
    let bottom = names(&g, &l, 1);
    let left_of = |row: &[String], a: &str, b: &str| row.iter().position(|n| n == a) < row.iter().position(|n| n == b);
    let a_left = left_of(&top, "a", "b");
    assert_eq!(left_of(&bottom, "x", "y"), a_left, "{top:?} {bottom:?}");
    assert_eq!(left_of(&bottom, "x2", "y2"), a_left, "{top:?} {bottom:?}");
}

#[test]
fn a_long_arrow_passes_through_the_rows_between() {
    let (g, l) = ordered(&[("a", "b"), ("b", "c"), ("a", "c")]);
    assert_eq!(names(&g, &l, 1).len(), 2, "b and a pass slot: {:?}", names(&g, &l, 1));
    assert_eq!(l.segments.len(), 4);
    assert_eq!(l.segments.iter().filter(|s| s.lower_end.is_some()).count(), 3);
}

#[test]
fn ordering_is_deterministic() {
    let edges = [("a", "c"), ("b", "c"), ("a", "d"), ("b", "e"), ("c", "f"), ("e", "f")];
    let (_, l1) = ordered(&edges);
    let (_, l2) = ordered(&edges);
    assert_eq!(l1.rows, l2.rows);
}
