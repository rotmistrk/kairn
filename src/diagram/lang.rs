//! Language help for diagram text: what to offer for completion. The token
//! spans and diagnostics come from the parsers (see [`Picture`]).
//!
//! [`Picture`]: super::picture::Picture

use super::class::parse::parse as class_parse;
use super::deps::parse::parse as deps_parse;
use super::er::parse::parse as er_parse;
use super::fence::Kind;
use super::flow::parse::parse as flow_parse;
use super::seq::parse::parse as seq_parse;

/// A completion: the text to insert and what it is.
pub type Offer = (String, &'static str);

const SEQ_WORDS: [&str; 12] = [
    "participant",
    "actor",
    "Note left of",
    "Note right of",
    "Note over",
    "loop",
    "alt",
    "else",
    "opt",
    "par",
    "end",
    "autonumber",
];
const SEQ_ARROWS: [&str; 8] = ["->>", "-->>", "->", "-->", "-x", "--x", "-)", "--)"];
const FLOW_WORDS: [&str; 5] = ["subgraph", "end", "direction", "classDef", "style"];
const FLOW_ARROWS: [&str; 7] = ["-->", "---", "-.->", "==>", "-->|text|", "--x", "--o"];
const ER_ARROWS: [&str; 6] = ["||--o{", "||--|{", "|o--o{", "}o--o{", "||--||", "|o--||"];
const CLASS_WORDS: [&str; 2] = ["class", "direction"];
const CLASS_ARROWS: [&str; 8] = ["<|--", "*--", "o--", "-->", "--", "..>", "..|>", ".."];

/// Keywords, arrows and the names the block already uses, for a block of `kind` holding `body`.
pub fn completions(kind: Kind, body: &str) -> Vec<Offer> {
    let (words, arrows): (&[&str], &[&str]) = match kind {
        Kind::Sequence => (&SEQ_WORDS, &SEQ_ARROWS),
        Kind::Flow => (&FLOW_WORDS, &FLOW_ARROWS),
        Kind::Er => (&[], &ER_ARROWS),
        Kind::Class => (&CLASS_WORDS, &CLASS_ARROWS),
        Kind::Deps { .. } => (&[], &[]),
    };
    let mut out: Vec<Offer> = names(kind, body).into_iter().map(|n| (n, "name")).collect();
    out.extend(words.iter().map(|w| (w.to_string(), "keyword")));
    out.extend(arrows.iter().map(|a| (a.to_string(), "arrow")));
    out
}

/// The participants, nodes, entities or classes `body` names, in order.
fn names(kind: Kind, body: &str) -> Vec<String> {
    match kind {
        Kind::Sequence => seq_parse(body)
            .model()
            .participants()
            .iter()
            .map(|p| p.id().to_string())
            .collect(),
        Kind::Flow => ids(flow_parse(body).model()),
        Kind::Er => ids(er_parse(body).model()),
        Kind::Class => ids(class_parse(body).model()),
        Kind::Deps { .. } => ids(deps_parse(body).model()),
    }
}

fn ids(graph: &super::graph::model::Graph) -> Vec<String> {
    graph.nodes().iter().map(|n| n.id().to_string()).collect()
}

#[cfg(test)]
#[path = "lang_tests.rs"]
mod tests;
