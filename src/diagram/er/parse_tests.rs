// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::graph::end::End;

#[test]
fn entities_attributes_and_relationships() {
    let p = parse(
        "erDiagram\n  CUSTOMER ||--o{ ORDER : places\n  CUSTOMER {\n    string name PK \"the key\"\n    int age\n  }",
    );
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
    let g = p.model();
    assert_eq!(
        g.nodes()[0].body(),
        [vec!["string name PK".to_string(), "int age".to_string()]]
    );
    let e = &g.edges()[0];
    assert_eq!(
        (e.text(End::From), e.text(End::To)),
        ("1".to_string(), "0..* places".to_string())
    );
    assert!(!e.has_head());
}

#[test]
fn a_lone_entity_name_is_an_entity() {
    let p = parse("erDiagram\nCUSTOMER");
    assert_eq!(p.model().nodes().len(), 1);
    assert!(p.diagnostics().is_empty());
}

#[test]
fn broken_lines_and_an_open_block_are_reported() {
    let p = parse("erDiagram\nthis is not it\nA ||--|| B : x\nC {\nint id");
    assert_eq!(p.model().edges().len(), 1);
    assert_eq!(p.diagnostics().len(), 2, "{:?}", p.diagnostics());
}

#[test]
fn a_missing_header_is_an_error_but_the_diagram_is_read() {
    let p = parse("A ||--|| B : x");
    assert!(p.has_errors());
    assert_eq!(p.model().edges().len(), 1);
}
