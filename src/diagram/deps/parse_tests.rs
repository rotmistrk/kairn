// Marker for mcp-lint: #[cfg(test)]
use super::*;
use crate::diagram::diagnostic::Severity;

fn edges(p: &Parsed<Graph>) -> Vec<(String, String, String)> {
    let g = p.model();
    g.edges()
        .iter()
        .map(|e| {
            (
                g.nodes()[e.from()].id().to_string(),
                g.nodes()[e.to()].id().to_string(),
                e.label().to_string(),
            )
        })
        .collect()
}

fn e(a: &str, b: &str, l: &str) -> (String, String, String) {
    (a.to_string(), b.to_string(), l.to_string())
}

#[test]
fn a_rule_draws_arrows_from_prerequisites_to_the_target() {
    let p = parse("app: main.o util.o");
    assert_eq!(edges(&p), [e("main.o", "app", ""), e("util.o", "app", "")]);
    assert!(p.diagnostics().is_empty());
}

#[test]
fn the_command_labels_the_rules_arrows_from_an_indented_line_or_after_a_semicolon() {
    let p = parse("app: main.o\n\tlink -o app\n\techo extra\nmain.o: main.c ; cc");
    assert_eq!(
        edges(&p),
        [e("main.o", "app", "link -o app"), e("main.c", "main.o", "cc")]
    );
    assert!(
        p.diagnostics().is_empty(),
        "later recipe lines are fine: {:?}",
        p.diagnostics()
    );
}

#[test]
fn several_targets_and_repeated_rules_add_up() {
    let p = parse("a b: c\na: d");
    assert_eq!(edges(&p), [e("c", "a", ""), e("c", "b", ""), e("d", "a", "")]);
}

#[test]
fn a_target_without_prerequisites_is_a_plain_node() {
    let p = parse("clean:\n\trm -rf out");
    assert_eq!(p.model().nodes().len(), 1);
    assert!(p.model().edges().is_empty());
}

#[test]
fn comments_and_blank_lines_are_skipped_and_a_hash_starts_a_comment_anywhere() {
    let p = parse("# build\n\napp: lib # the library\n");
    assert!(p.diagnostics().is_empty(), "{:?}", p.diagnostics());
    assert_eq!(p.model().nodes().len(), 2, "as in make: {:?}", p.model().nodes());
}

#[test]
fn a_cycle_is_an_error_at_its_rule_and_the_rest_is_kept() {
    let p = parse("a: b\nb: c\nc: a\nd: a");
    let errors: Vec<_> = p
        .diagnostics()
        .iter()
        .filter(|d| d.severity() == Severity::Error)
        .collect();
    assert_eq!(errors.len(), 1, "{:?}", p.diagnostics());
    assert!(errors[0].message().contains("cycle"), "{}", errors[0].message());
    assert_eq!(
        p.model().edges().len(),
        4,
        "the model keeps every arrow; drawing leaves the cut one out"
    );
}

#[test]
fn a_line_without_a_colon_is_an_error_and_the_rest_is_read() {
    let p = parse("app: lib\nnonsense here\nlib: src");
    assert_eq!(p.model().edges().len(), 2);
    assert_eq!(p.diagnostics().len(), 1);
    assert_eq!(p.diagnostics()[0].line(), 1);
}

#[test]
fn a_command_without_a_rule_warns() {
    let p = parse("\tcc x\napp: lib");
    assert_eq!(p.diagnostics().len(), 1);
    assert_eq!(p.diagnostics()[0].severity(), Severity::Warning);
}

#[test]
fn spans_mark_names_the_colon_and_the_command() {
    use crate::diagram::span::TokenRole::{Arrow, Label, Name};
    let p = parse("app: lib ; cc");
    let s: Vec<_> = p.spans().iter().map(|s| (s.start(), s.end(), s.role())).collect();
    assert!(s.contains(&(0, 3, Name)), "{s:?}");
    assert!(s.contains(&(3, 4, Arrow)), "{s:?}");
    assert!(s.contains(&(5, 8, Name)), "{s:?}");
    assert!(s.contains(&(11, 13, Label)), "{s:?}");
}
