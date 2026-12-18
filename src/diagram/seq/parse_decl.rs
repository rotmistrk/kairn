//! `participant A as Alice` and `actor B`.

use super::model::SequenceModel;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Whether a line was a declaration.
pub(super) enum Decl {
    Done,
    NotADeclaration,
}

/// Read a declaration at `line` (starting in column `indent`).
pub(super) fn parse_decl(out: &mut Parsed<SequenceModel>, n: usize, indent: usize, line: &str) -> Decl {
    let (keyword, rest) = match line.split_once(char::is_whitespace) {
        Some((k, r)) => (k, r.trim()),
        None => (line, ""),
    };
    let actor = match keyword {
        "participant" => false,
        "actor" => true,
        _ => return Decl::NotADeclaration,
    };
    let kw_end = indent + keyword.chars().count();
    out.span(n, (indent, kw_end), TokenRole::Keyword);
    let (id, label) = match rest.split_once(" as ") {
        Some((id, label)) => (id.trim(), label.trim()),
        None => (rest, rest),
    };
    if id.is_empty() {
        out.error(n, (indent, kw_end), format!("`{keyword}` needs a name"));
        return Decl::Done;
    }
    let start = line.find(id).map_or(kw_end, |at| indent + line[..at].chars().count());
    out.span(n, (start, start + id.chars().count()), TokenRole::Name);
    out.model.declare(id, label, actor);
    Decl::Done
}
