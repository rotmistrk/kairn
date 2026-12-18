// Marker for mcp-lint: #[cfg(test)]
use super::*;

#[test]
fn a_good_block_has_a_picture_and_no_problems() {
    let p = Picture::draw(Kind::Sequence, "sequenceDiagram\nA->>B: hi");
    assert!(p.is_drawn());
    assert_eq!((p.errors(), p.warnings()), (0, 0));
    assert_eq!(p.first_error(), None);
}

#[test]
fn errors_are_counted_and_the_first_is_named() {
    let p = Picture::draw(Kind::Sequence, "sequenceDiagram\nA->>B: hi\nwhat?\nloop x");
    assert!(p.is_drawn(), "what parsed is still drawn");
    assert_eq!((p.errors(), p.warnings()), (1, 1));
    assert_eq!(p.first_error(), Some("line 3: cannot understand this line"));
}

#[test]
fn a_block_with_nothing_to_draw_is_not_drawn() {
    assert!(!Picture::draw(Kind::Sequence, "sequenceDiagram").is_drawn());
}
