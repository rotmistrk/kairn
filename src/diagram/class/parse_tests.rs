// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::graph::end::End;
use crate::diagram::graph::mark::Mark;

#[test]
fn classes_members_in_compartments_and_relations() {
    let text = [
        "classDiagram",
        "  Animal <|-- Duck",
        "  Animal : +int age",
        "  Animal : +mate()",
        "  class Duck {",
        "    +String beak",
        "    +swim() void",
        "  }",
    ]
    .join("\n");
    let p = parse(&text);
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
    let g = p.model();
    assert_eq!(
        g.nodes()[0].body(),
        [vec!["+int age".to_string()], vec!["+mate()".to_string()]]
    );
    assert_eq!(
        g.nodes()[1].body(),
        [vec!["+String beak".to_string()], vec!["+swim() void".to_string()]]
    );
    let e = &g.edges()[0];
    assert_eq!((e.mark(End::From), e.mark(End::To)), (Mark::Triangle, Mark::None));
}

#[test]
fn cardinalities_labels_and_generics() {
    let p = parse("classDiagram\nclass List~T~\nCustomer \"1\" --> \"*\" Ticket : buys");
    let g = p.model();
    assert_eq!(g.nodes()[0].label(), "List<T>");
    let e = &g.edges()[0];
    assert_eq!(
        (e.text(End::From), e.text(End::To)),
        ("1".to_string(), "* buys".to_string())
    );
}

#[test]
fn direction_lr_is_read() {
    assert!(parse("classDiagram\ndirection LR\nA --> B").model().left_to_right());
}

#[test]
fn annotations_warn_and_nonsense_is_an_error() {
    let p = parse("classDiagram\n<<interface>> Shape\nthis is nothing\nA --> B");
    assert_eq!(p.model().edges().len(), 1);
    assert_eq!(p.diagnostics().len(), 2, "{:?}", p.diagnostics());
    assert!(p.has_errors());
}

#[test]
fn an_unclosed_block_warns() {
    let p = parse("classDiagram\nclass A {\n+x");
    assert_eq!(p.diagnostics().len(), 1);
}
