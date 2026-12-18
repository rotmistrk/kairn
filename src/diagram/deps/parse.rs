//! Parse the text of a `deps` block. Tolerant: what cannot be understood is
//! reported and skipped; a cycle is reported with its rule.

use super::rule::Rule;
use crate::diagram::graph::layers::layer;
use crate::diagram::graph::model::Graph;
use crate::diagram::parsed::Parsed;
use crate::diagram::span::TokenRole;

/// Parse `text` (the lines between the fences).
pub fn parse(text: &str) -> Parsed<Graph> {
    let mut out = Parsed::new(Graph::default());
    let mut rules: Vec<Rule> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = raw.trim_end();
        let body = line.trim_start();
        let indent = line.chars().count() - body.chars().count();
        if body.is_empty() {
            continue;
        }
        if body.starts_with('#') {
            out.span(n, (indent, indent + body.chars().count()), TokenRole::Comment);
        } else if indent > 0 {
            command_line(&mut out, rules.last_mut(), n, (indent, body));
        } else {
            let code = strip_comment(&mut out, n, line);
            if let Some(rule) = rule_line(&mut out, n, code) {
                rules.push(rule);
            }
        }
    }
    connect(&mut out, &rules);
    out
}

/// An indented line: the command of the rule above (the first one only).
fn command_line(out: &mut Parsed<Graph>, rule: Option<&mut Rule>, n: usize, at: (usize, &str)) {
    let (indent, body) = at;
    let end = indent + body.chars().count();
    match rule {
        Some(rule) if rule.command.is_none() => {
            out.span(n, (indent, end), TokenRole::Label);
            rule.command = Some(body.to_string());
        }
        Some(_) => out.span(n, (indent, end), TokenRole::Comment),
        None => out.warn(n, (indent, end), "a command without a rule above it (ignored)"),
    }
}

/// A rule line without its `# comment` (as in make, `#` starts one anywhere).
fn strip_comment<'a>(out: &mut Parsed<Graph>, n: usize, line: &'a str) -> &'a str {
    let Some(at) = line.find('#') else {
        return line;
    };
    let start = line[..at].chars().count();
    out.span(n, (start, line.chars().count()), TokenRole::Comment);
    line[..at].trim_end()
}

/// `targets: prereqs ; command`, or an error.
fn rule_line(out: &mut Parsed<Graph>, n: usize, line: &str) -> Option<Rule> {
    let end = line.chars().count();
    let Some((left, right)) = line.split_once(':') else {
        out.error(n, (0, end), "expected `target: prerequisites`");
        return None;
    };
    let colon = left.chars().count();
    out.span(n, (colon, colon + 1), TokenRole::Arrow);
    let (deps, command) = match right.split_once(';') {
        Some((d, c)) => (d, Some(c.trim()).filter(|c| !c.is_empty())),
        None => (right, None),
    };
    let mut rule = Rule {
        line: n,
        command: command.map(str::to_string),
        ..Rule::default()
    };
    rule.targets = names(out, n, (0, left));
    rule.prereqs = names(out, n, (colon + 1, deps));
    if let Some(c) = command {
        out.span(n, (end - c.chars().count(), end), TokenRole::Label);
    }
    if rule.targets.is_empty() {
        out.error(n, (0, colon + 1), "a rule needs a target before `:`");
        return None;
    }
    Some(rule)
}

/// The names in `text` (which starts at column `start`), added as nodes.
fn names(out: &mut Parsed<Graph>, n: usize, at: (usize, &str)) -> Vec<usize> {
    let (start, text) = at;
    let mut found = Vec::new();
    let mut col = start;
    for piece in text.split(' ') {
        let len = piece.chars().count();
        if !piece.is_empty() {
            out.span(n, (col, col + len), TokenRole::Name);
            found.push(out.model.ensure(piece));
        }
        col += len + 1;
    }
    found
}

/// Arrows from every prerequisite to every target; cycles reported at their rule.
fn connect(out: &mut Parsed<Graph>, rules: &[Rule]) {
    let mut line_of_edge = Vec::new();
    for rule in rules {
        connect_rule(&mut out.model, rule, &mut line_of_edge);
    }
    let layering = layer(&out.model);
    for &cut in layering.cut() {
        let e = &out.model.edges()[cut];
        let (from, to) = (out.model.nodes()[e.from()].id(), out.model.nodes()[e.to()].id());
        let message = format!("cycle: `{to}` needs `{from}`, which needs `{to}` (arrow not drawn)");
        let n = line_of_edge[cut];
        out.error(n, (0, 0), message);
    }
}

/// The arrows of one rule; `line_of_edge` gets the rule's line for each new arrow.
fn connect_rule(graph: &mut Graph, rule: &Rule, line_of_edge: &mut Vec<usize>) {
    let label = rule.command.as_deref().unwrap_or("");
    let pairs = rule
        .targets
        .iter()
        .flat_map(|&t| rule.prereqs.iter().map(move |&p| (t, p)));
    for (t, p) in pairs {
        let before = graph.edges().len();
        graph.connect(p, t, label);
        if graph.edges().len() > before {
            line_of_edge.push(rule.line);
        }
    }
}

#[cfg(test)]
#[path = "parse_tests.rs"]
mod tests;
