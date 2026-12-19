// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::diagnostic::Severity;
use crate::diagram::graph::edge::LineStyle;
use crate::diagram::graph::node::Shape;

fn edges(p: &Parsed<Graph>) -> Vec<String> {
    let g = p.model();
    g.edges()
        .iter()
        .map(|e| {
            let (a, b) = (g.nodes()[e.from()].id(), g.nodes()[e.to()].id());
            format!("{a}>{b}:{}", e.label())
        })
        .collect()
}

#[test]
fn a_chain_with_shapes_and_labels() {
    let p = parse("flowchart TD\n  A[Start] --> B{Ok?}\n  B -->|yes| C(Done)\n  B -- no --> A");
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
    assert_eq!(edges(&p), ["A>B:", "B>C:yes", "B>A:no"]);
    let shapes: Vec<(&str, Shape)> = p.model().nodes().iter().map(|n| (n.label(), n.shape())).collect();
    assert_eq!(
        shapes,
        [("Start", Shape::Rect), ("Ok?", Shape::Decision), ("Done", Shape::Round)]
    );
}

#[test]
fn chains_and_groups_make_every_arrow() {
    let p = parse("graph TD\nA --> B --> C\nA & B --> D & E");
    assert_eq!(edges(&p), ["A>B:", "B>C:", "A>D:", "A>E:", "B>D:", "B>E:"]);
}

#[test]
fn styles_and_headless_lines() {
    let p = parse("flowchart TD\nA -.-> B\nB === C\nC --- D");
    let looks: Vec<(LineStyle, bool)> = p.model().edges().iter().map(|e| (e.style(), e.has_head())).collect();
    assert_eq!(
        looks,
        [
            (LineStyle::Dotted, true),
            (LineStyle::Thick, false),
            (LineStyle::Solid, false)
        ]
    );
}

#[test]
fn a_later_mention_keeps_the_label_and_quotes_are_dropped() {
    let p = parse("flowchart TD\nA[\"Hello world\"] --> B\nA --> C");
    assert_eq!(p.model().nodes()[0].label(), "Hello world");
}

#[test]
fn semicolons_comments_and_ignored_keywords() {
    let p = parse("flowchart TD;\nA-->B; B-->C %% the end\nsubgraph S\nC-->D\nend\nstyle A fill:#f9f");
    assert_eq!(edges(&p).len(), 3);
    let warnings = p
        .diagnostics()
        .iter()
        .filter(|d| d.severity() == Severity::Warning)
        .count();
    assert_eq!(warnings, 1, "only `style`: {:?}", p.diagnostics());
    assert!(!p.has_errors(), "{:?}", p.diagnostics());
}

#[test]
fn the_direction_is_read_and_reversed_ones_warn() {
    let lr = parse("flowchart LR\nA-->B");
    assert!(lr.diagnostics().is_empty() && lr.model().left_to_right());
    assert!(!parse("graph TD\nA-->B").model().left_to_right());
    for (head, lr) in [("flowchart RL", true), ("flowchart BT", false), ("graph XY", false)] {
        let p = parse(&format!("{head}\nA-->B"));
        assert_eq!(p.diagnostics().len(), 1, "{head}");
        assert_eq!(p.model().left_to_right(), lr, "{head}");
        assert_eq!(p.model().edges().len(), 1);
    }
}

#[test]
fn broken_statements_are_errors_and_the_rest_is_read() {
    let p = parse("flowchart TD\nA --> \n--> B\nC --> D");
    assert_eq!(edges(&p), ["C>D:"]);
    let errors: Vec<usize> = p
        .diagnostics()
        .iter()
        .filter(|d| d.severity() == Severity::Error)
        .map(|d| d.line())
        .collect();
    assert_eq!(errors, [1, 2]);
}

#[test]
fn a_missing_header_is_an_error_but_the_graph_is_read() {
    let p = parse("A --> B");
    assert!(p.has_errors());
    assert_eq!(edges(&p), ["A>B:"]);
}

#[test]
fn spans_mark_names_labels_and_arrows() {
    use crate::diagram::span::TokenRole::{Arrow, Label, Name};
    let p = parse("flowchart TD\nAa[Hi] -->|x| B");
    let s: Vec<_> = p
        .spans()
        .iter()
        .filter(|s| s.line() == 1)
        .map(|s| (s.start(), s.end(), s.role()))
        .collect();
    assert!(s.contains(&(0, 2, Name)), "{s:?}");
    assert!(s.contains(&(3, 5, Label)), "{s:?}");
    assert!(s.contains(&(7, 13, Arrow)), "{s:?}");
    assert!(s.contains(&(14, 15, Name)), "{s:?}");
}

#[test]
fn subgraphs_take_the_nodes_named_in_them() {
    let p =
        parse("flowchart TD\nA --> B\nsubgraph one [Back end]\nB --> C\nC --> D\nend\nsubgraph two\nE\nend\nD --> E");
    let g = p.model();
    let titles: Vec<&str> = g.subgraphs().iter().map(|s| s.title()).collect();
    assert_eq!(titles, ["Back end", "two"]);
    let id = |i: usize| g.nodes()[i].id().to_string();
    let members = |k: usize| g.subgraphs()[k].members().iter().map(|&i| id(i)).collect::<Vec<_>>();
    assert_eq!(members(0), ["B", "C", "D"], "named inside: B too, though named before");
    assert_eq!(members(1), ["E"]);
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
}

#[test]
fn an_unclosed_subgraph_and_a_stray_end_warn() {
    assert_eq!(parse("flowchart TD\nsubgraph S\nA-->B").diagnostics().len(), 1);
    assert_eq!(parse("flowchart TD\nA-->B\nend").diagnostics().len(), 1);
}

#[test]
fn a_node_stays_in_the_first_subgraph_that_names_it() {
    let p = parse("flowchart TD\nsubgraph one\nA --> B\nend\nsubgraph two\nB --> C\nend");
    let g = p.model();
    let ids = |k: usize| {
        g.subgraphs()[k]
            .members()
            .iter()
            .map(|&i| g.nodes()[i].id().to_string())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        (ids(0), ids(1)),
        (vec!["A".to_string(), "B".to_string()], vec!["C".to_string()])
    );
}
