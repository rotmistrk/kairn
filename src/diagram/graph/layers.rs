//! Put nodes in rows: every arrow goes at least one row down (longest path
//! from the sources). Arrows that close a cycle are cut first.

use super::layering::Layering;
use super::model::Graph;

/// Depth-first visit state.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    New,
    Active,
    Done,
}

/// Arrows that point back into the path being visited (they close a cycle).
fn back_edges(graph: &Graph) -> Vec<usize> {
    let n = graph.nodes().len();
    let mut marks = vec![Mark::New; n];
    let mut cut = Vec::new();
    for start in 0..n {
        if marks[start] == Mark::New {
            visit(graph, start, &mut marks, &mut cut);
        }
    }
    cut
}

/// Depth-first from `start` (iterative: a stack of (node, next out-arrow)).
fn visit(graph: &Graph, start: usize, marks: &mut [Mark], cut: &mut Vec<usize>) {
    let mut stack = vec![(start, 0usize)];
    marks[start] = Mark::Active;
    while let Some(&mut (node, ref mut next)) = stack.last_mut() {
        let out = graph
            .edges()
            .iter()
            .enumerate()
            .filter(|(_, e)| e.from() == node)
            .nth(*next);
        *next += 1;
        let Some((i, e)) = out else {
            marks[node] = Mark::Done;
            stack.pop();
            continue;
        };
        match marks[e.to()] {
            Mark::Active => cut.push(i),
            Mark::New => {
                marks[e.to()] = Mark::Active;
                stack.push((e.to(), 0));
            }
            Mark::Done => {}
        }
    }
}

/// Rows for `graph`.
pub fn layer(graph: &Graph) -> Layering {
    let cut = back_edges(graph);
    let n = graph.nodes().len();
    let mut layer_of = vec![0usize; n];
    // Longest path: relax until stable; at most n rounds in a DAG.
    for _ in 0..n {
        let mut changed = false;
        for (i, e) in graph.edges().iter().enumerate() {
            if cut.contains(&i) || e.from() == e.to() {
                continue;
            }
            if layer_of[e.to()] < layer_of[e.from()] + 1 {
                layer_of[e.to()] = layer_of[e.from()] + 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Layering::new(layer_of, cut)
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
