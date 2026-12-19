// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn blocks(text: &str) -> Vec<(usize, usize)> {
    find_blocks(text).iter().map(|b| (b.open(), b.close())).collect()
}

#[test]
fn a_mermaid_sequence_block_is_found_with_its_fence_lines() {
    let text = "intro\n```mermaid\nsequenceDiagram\nA->>B: hi\n```\nafter";
    assert_eq!(blocks(text), [(1, 4)]);
    assert_eq!(find_blocks(text)[0].kind(), Kind::Sequence);
    assert!(find_blocks(text)[0].contains(3));
    assert!(!find_blocks(text)[0].contains(5));
}

#[test]
fn other_fences_and_other_diagram_kinds_are_not_blocks() {
    assert!(blocks("```rust\nfn main() {}\n```").is_empty());
    assert!(blocks("```mermaid\npie title x\n```").is_empty());
    assert!(blocks("```\nsequenceDiagram\n```").is_empty());
}

#[test]
fn comments_and_blank_lines_before_the_header_are_skipped() {
    assert_eq!(
        blocks("```mermaid\n\n%% note\nsequenceDiagram\nA->>B: x\n```"),
        [(0, 5)]
    );
}

#[test]
fn a_block_that_is_never_closed_is_not_drawn() {
    assert!(blocks("```mermaid\nsequenceDiagram\nA->>B: x\n").is_empty());
}

#[test]
fn a_diagram_shown_inside_another_fence_is_text() {
    let text = "````md\n```mermaid\nsequenceDiagram\nA->>B: x\n```\n````";
    assert!(blocks(text).is_empty(), "{:?}", blocks(text));
    let after = format!("{text}\n```mermaid\nsequenceDiagram\nA->>B: y\n```");
    assert_eq!(blocks(&after), [(6, 9)], "the block after the outer fence is found");
}

#[test]
fn several_blocks_come_in_order_and_indented_fences_count() {
    let text = "```mermaid\nsequenceDiagram\nA->>B: 1\n```\ntext\n  ```mermaid\n  sequenceDiagram\n  B->>A: 2\n  ```";
    assert_eq!(blocks(text), [(0, 3), (5, 8)]);
}

#[test]
fn a_deps_fence_is_a_dependency_block_with_or_without_options() {
    for (info, lr) in [("deps", false), ("deps lr", true), ("deps  lr", true)] {
        let text = format!("```{info}\napp: lib\n```");
        let kind = find_blocks(&text).first().map(|b| b.kind());
        assert_eq!(kind, Some(Kind::Deps { left_to_right: lr }), "{info}");
    }
}

#[test]
fn mermaid_flowcharts_are_found_by_their_header() {
    for head in ["flowchart TD", "graph LR", "graph TD;", "flowchart"] {
        let text = format!("```mermaid\n{head}\nA-->B\n```");
        assert_eq!(find_blocks(&text).first().map(|b| b.kind()), Some(Kind::Flow), "{head}");
    }
}

#[test]
fn er_and_class_diagrams_are_found() {
    let kind = |head: &str| {
        find_blocks(&format!("```mermaid\n{head}\nA\n```"))
            .first()
            .map(|b| b.kind())
    };
    assert_eq!(kind("erDiagram"), Some(Kind::Er));
    assert_eq!(kind("classDiagram"), Some(Kind::Class));
}

#[test]
fn no_text_no_blocks() {
    assert!(blocks("").is_empty());
}
