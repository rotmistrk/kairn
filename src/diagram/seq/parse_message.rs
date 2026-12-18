//! `A->>B: text`.

use super::message::{Head, LineKind, Message};
use super::model::{Event, SequenceModel};
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// The arrows, longest first so `-->>` is not read as `--` + `>>`.
const ARROWS: [(&str, LineKind, Head); 8] = [
    ("-->>", LineKind::Dotted, Head::Arrow),
    ("->>", LineKind::Solid, Head::Arrow),
    ("--x", LineKind::Dotted, Head::Cross),
    ("-x", LineKind::Solid, Head::Cross),
    ("--)", LineKind::Dotted, Head::Open),
    ("-)", LineKind::Solid, Head::Open),
    ("-->", LineKind::Dotted, Head::None),
    ("->", LineKind::Solid, Head::None),
];

/// The first arrow in `line`: its byte position, text and look.
fn find_arrow(line: &str) -> Option<(usize, &'static str, LineKind, Head)> {
    let mut best: Option<(usize, &'static str, LineKind, Head)> = None;
    for (text, kind, head) in ARROWS {
        if let Some(at) = line.find(text) {
            let better = best.is_none_or(|(b, t, ..)| at < b || (at == b && text.len() > t.len()));
            if better {
                best = Some((at, text, kind, head));
            }
        }
    }
    best
}

fn cols(line: &str, byte: usize) -> usize {
    line[..byte].chars().count()
}

/// Read a message line; false when the line has no arrow.
pub(super) fn parse_message(out: &mut Parsed<SequenceModel>, n: usize, indent: usize, line: &str) -> bool {
    let Some((at, arrow, kind, head)) = find_arrow(line) else {
        return false;
    };
    let from = line[..at].trim();
    let after = &line[at + arrow.len()..];
    let (to_part, text) = match after.split_once(':') {
        Some((t, text)) => (t, Some(text.trim())),
        None => (after, None),
    };
    let to = to_part.trim().trim_start_matches(['+', '-']).trim();
    let arrow_cols = (indent + cols(line, at), indent + cols(line, at + arrow.len()));
    out.span(n, arrow_cols, TokenRole::Arrow);
    if from.is_empty() || to.is_empty() {
        out.error(
            n,
            (indent, indent + line.chars().count()),
            "a message needs two participants",
        );
        return true;
    }
    name_span(out, n, indent, line, from);
    name_span(out, n, indent, line, to);
    if let Some(text) = text {
        let at = line.rfind(text).unwrap_or(line.len());
        out.span(
            n,
            (indent + cols(line, at), indent + line.chars().count()),
            TokenRole::Label,
        );
    } else {
        out.warn(n, (indent, indent + line.chars().count()), "the message has no text");
    }
    let ends = (out.model.ensure(from), out.model.ensure(to));
    out.model
        .push(Event::Message(Message::new(ends, (kind, head), text.unwrap_or(""))));
    true
}

fn name_span(out: &mut Parsed<SequenceModel>, n: usize, indent: usize, line: &str, name: &str) {
    if let Some(at) = line.find(name) {
        let start = indent + cols(line, at);
        out.span(n, (start, start + name.chars().count()), TokenRole::Name);
    }
}
