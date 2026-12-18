//! Read a node: an id, then optionally its text in a shape.

use super::cursor::Cursor;
use super::node_ref::NodeRef;
use crate::diagram::graph::node::Shape;

/// Brackets and the shape they make, longest opener first.
const SHAPES: [(&str, &str, Shape); 13] = [
    ("((", "))", Shape::Round),
    ("([", "])", Shape::Round),
    ("[[", "]]", Shape::Rect),
    ("[(", ")]", Shape::Rect),
    ("{{", "}}", Shape::Decision),
    ("[/", "/]", Shape::Rect),
    ("[\\", "\\]", Shape::Rect),
    ("[/", "\\]", Shape::Rect),
    ("[\\", "/]", Shape::Rect),
    ("(", ")", Shape::Round),
    ("[", "]", Shape::Rect),
    ("{", "}", Shape::Decision),
    (">", "]", Shape::Rect),
];

/// Characters an id is made of.
fn id_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// A node at the cursor; `None` when there is no id here (the cursor is not moved).
pub fn parse_node(cur: &mut Cursor) -> Option<NodeRef> {
    cur.skip_spaces();
    let start = cur.col();
    let id = cur.take_while(id_char);
    if id.is_empty() {
        return None;
    }
    let mut node = NodeRef {
        id,
        label: None,
        id_cols: (start, cur.col()),
        label_cols: None,
    };
    shape_text(cur, &mut node);
    Some(node)
}

/// The shape and text after the id, when the next characters open one.
fn shape_text(cur: &mut Cursor, node: &mut NodeRef) {
    let rest = cur.rest();
    let Some((open, close, shape)) = SHAPES.iter().find(|(o, _, _)| rest.starts_with(o)) else {
        return;
    };
    let inner = &rest[open.len()..];
    let Some(end) = inner.find(close) else {
        return;
    };
    let raw = &inner[..end];
    let text = raw.trim().trim_matches('"').trim();
    let from = cur.col() + open.chars().count();
    node.label_cols = Some((from, from + raw.chars().count()));
    node.label = Some((text.to_string(), *shape));
    cur.advance(open.chars().count() + raw.chars().count() + close.chars().count());
}
