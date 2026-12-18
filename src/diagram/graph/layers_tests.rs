// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn graph(edges: &[(&str, &str)]) -> Graph {
    let mut g = Graph::default();
    for (a, b) in edges {
        let (a, b) = (g.ensure(a), g.ensure(b));
        g.connect(a, b, "");
    }
    g
}

#[test]
fn every_arrow_goes_down_and_the_longest_path_decides() {
    let g = graph(&[("a", "b"), ("b", "c"), ("a", "c")]);
    let l = layer(&g);
    assert_eq!((l.layer_of(0), l.layer_of(1), l.layer_of(2)), (0, 1, 2));
    assert_eq!(l.count(), 3);
    assert!(l.cut().is_empty());
}

#[test]
fn unconnected_nodes_are_on_top() {
    let mut g = graph(&[("a", "b")]);
    g.ensure("lonely");
    assert_eq!(layer(&g).layer_of(2), 0);
}

#[test]
fn a_cycle_is_cut_and_the_rest_is_layered() {
    let g = graph(&[("a", "b"), ("b", "c"), ("c", "a"), ("c", "d")]);
    let l = layer(&g);
    assert_eq!(l.cut(), [2], "c -> a closes the cycle");
    assert_eq!(
        (l.layer_of(0), l.layer_of(1), l.layer_of(2), l.layer_of(3)),
        (0, 1, 2, 3)
    );
}

#[test]
fn a_self_loop_is_a_cycle() {
    let g = graph(&[("a", "a")]);
    assert_eq!(layer(&g).cut(), [0]);
}

#[test]
fn an_empty_graph_has_no_rows() {
    assert_eq!(layer(&Graph::default()).count(), 0);
}
