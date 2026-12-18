// Marker for mcp-lint: #[cfg(test)]
use super::*;

const DOC: &str = "intro\n```mermaid\nsequenceDiagram\nA->>B: hi\n```\nafter";

#[test]
fn blocks_are_found_by_any_of_their_lines() {
    let mut c = DiagramCache::default();
    c.sync(1, || DOC.to_string());
    assert_eq!(c.len(), 1);
    for line in 1..=4 {
        assert_eq!(c.at(line).map(|(b, _)| b.open()), Some(1), "line {line}");
    }
    assert!(c.at(0).is_none() && c.at(5).is_none());
    assert!(c.at(2).is_some_and(|(_, p)| p.is_drawn()));
}

#[test]
fn the_text_is_read_again_only_when_the_revision_changes() {
    let mut c = DiagramCache::default();
    c.sync(1, || DOC.to_string());
    c.sync(1, || panic!("same revision: no read"));
    c.sync(2, || "no diagrams".to_string());
    assert!(c.is_empty());
}
