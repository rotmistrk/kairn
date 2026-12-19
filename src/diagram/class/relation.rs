//! `Animal "1" <|-- "*" Duck : label`: the parts of a relation line.

use crate::diagram::graph::edge::LineStyle;
use crate::diagram::graph::mark::Mark;

/// Left end markers, longest first.
const LEFT: [(&str, Mark); 4] = [
    ("<|", Mark::Triangle),
    ("*", Mark::Diamond),
    ("o", Mark::OpenDiamond),
    ("<", Mark::Arrow),
];
/// Right end markers, longest first.
const RIGHT: [(&str, Mark); 4] = [
    ("|>", Mark::Triangle),
    ("*", Mark::Diamond),
    ("o", Mark::OpenDiamond),
    (">", Mark::Arrow),
];

/// A relation: both classes, the end marks and texts, the line and the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub(crate) left: String,
    pub(crate) right: String,
    pub(crate) marks: (Mark, Mark),
    pub(crate) cards: (String, String),
    pub(crate) style: LineStyle,
    pub(crate) label: String,
    /// Byte range of the operator in the line.
    pub(crate) op: (usize, usize),
}

/// An operator at `s`: (bytes, marks, line), e.g. `<|--` or `..>` or `--`.
fn operator(s: &str) -> Option<(usize, (Mark, Mark), LineStyle)> {
    let (lmark, llen) = LEFT
        .iter()
        .find(|(m, _)| s.starts_with(m))
        .map_or((Mark::None, 0), |(m, k)| (*k, m.len()));
    let body = &s[llen..];
    let style = match (body.starts_with("--"), body.starts_with("..")) {
        (true, _) => LineStyle::Solid,
        (_, true) => LineStyle::Dotted,
        _ => return None,
    };
    let after = &body[2..];
    let (rmark, rlen) = RIGHT
        .iter()
        .find(|(m, _)| after.starts_with(m))
        .map_or((Mark::None, 0), |(m, k)| (*k, m.len()));
    Some((llen + 2 + rlen, (lmark, rmark), style))
}

/// The operator of `line`: the first one with a space (or a quote) on both sides.
fn find(line: &str) -> Option<(usize, usize, (Mark, Mark), LineStyle)> {
    let free = |c: Option<char>| c.is_none_or(|c| c.is_whitespace() || c == '"');
    for (at, _) in line.char_indices() {
        let before = line[..at].chars().next_back();
        if at > 0 && !free(before) {
            continue;
        }
        if let Some((len, marks, style)) = operator(&line[at..]) {
            if free(line[at + len..].chars().next()) {
                return Some((at, len, marks, style));
            }
        }
    }
    None
}

/// `Name "card"` or `"card" Name`: the name and the cardinality.
fn side(text: &str, card_first: bool) -> (String, String) {
    let parts: Vec<&str> = text.split('"').collect();
    if parts.len() < 3 {
        return (text.trim().to_string(), String::new());
    }
    let name = if card_first {
        parts[2]
    } else {
        parts[0]
    };
    (name.trim().to_string(), parts[1].trim().to_string())
}

/// The relation on `line`, or `None` when it has no operator.
pub fn read(line: &str) -> Option<Relation> {
    let (at, len, marks, style) = find(line)?;
    let rest = &line[at + len..];
    let (right, label) = match rest.split_once(':') {
        Some((r, l)) => (r, l.trim()),
        None => (rest, ""),
    };
    let (left, lcard) = side(&line[..at], false);
    let (right, rcard) = side(right, true);
    Some(Relation {
        left,
        right,
        marks,
        cards: (lcard, rcard),
        style,
        label: label.to_string(),
        op: (at, at + len),
    })
}

#[cfg(test)]
#[path = "relation_tests.rs"]
mod tests;
