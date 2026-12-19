//! `CUSTOMER ||--o{ ORDER : places`: the parts of a relationship line.

use crate::diagram::graph::edge::LineStyle;

/// Cardinality markers on the left of the line and what they mean.
const LEFT: [(&str, &str); 4] = [("||", "1"), ("|o", "0..1"), ("}|", "1..*"), ("}o", "0..*")];
/// Cardinality markers on the right of the line.
const RIGHT: [(&str, &str); 4] = [("||", "1"), ("o|", "0..1"), ("|{", "1..*"), ("o{", "0..*")];

/// A relationship: both entities, both cardinalities, the line and the label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    pub(crate) left: String,
    pub(crate) right: String,
    pub(crate) cards: (String, String),
    pub(crate) style: LineStyle,
    pub(crate) label: String,
    /// Byte range of the operator (`||--o{`) in the line.
    pub(crate) op: (usize, usize),
}

/// The relationship on `line`, or `None` when it has no operator.
pub fn read(line: &str) -> Option<Relation> {
    let (at, len, cards, style) = find_operator(line)?;
    let left = line[..at].trim().trim_matches('"').to_string();
    let rest = &line[at + len..];
    let (right, label) = match rest.split_once(':') {
        Some((r, l)) => (r, l.trim().trim_matches('"').trim()),
        None => (rest, ""),
    };
    Some(Relation {
        left,
        right: right.trim().trim_matches('"').to_string(),
        cards,
        style,
        label: label.to_string(),
        op: (at, at + len),
    })
}

/// (byte position, length, cardinalities, line) of the first operator.
fn find_operator(line: &str) -> Option<(usize, usize, (String, String), LineStyle)> {
    for (at, _) in line.char_indices() {
        for (l, lcard) in LEFT {
            let Some(after) = line[at..].strip_prefix(l) else {
                continue;
            };
            let (style, rest) = match (after.strip_prefix("--"), after.strip_prefix("..")) {
                (Some(r), _) => (LineStyle::Solid, r),
                (_, Some(r)) => (LineStyle::Dotted, r),
                _ => continue,
            };
            if let Some((_, rcard)) = RIGHT.iter().find(|(r, _)| rest.starts_with(r)) {
                return Some((at, 6, (lcard.to_string(), rcard.to_string()), style));
            }
        }
    }
    None
}

#[cfg(test)]
#[path = "relation_tests.rs"]
mod tests;
