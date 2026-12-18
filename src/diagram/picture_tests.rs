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
fn without_errors_the_first_warning_is_named() {
    let p = Picture::draw(Kind::Sequence, "sequenceDiagram\nA->>B: hi\nloop x");
    assert_eq!(p.first_error(), Some("line 3: `loop` is not drawn (ignored)"));
}

#[test]
fn deps_lr_is_drawn_left_to_right() {
    let p = Picture::draw(Kind::Deps { left_to_right: true }, "app: lib");
    assert_eq!(p.warnings(), 0);
    assert!(p.canvas().to_text().contains('▶'), "{}", p.canvas().to_text());
    let down = Picture::draw(Kind::Deps { left_to_right: false }, "app: lib");
    assert!(down.canvas().to_text().contains('▼'));
}

#[test]
fn a_block_with_nothing_to_draw_is_not_drawn() {
    assert!(!Picture::draw(Kind::Sequence, "sequenceDiagram").is_drawn());
}
