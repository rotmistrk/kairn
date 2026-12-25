//! The built-in scan profiles.

use std::time::Duration;

use super::change::{Change, ListOp};
use super::pattern::Pattern;
use super::rule::Rule;

fn list(items: &[&str]) -> ListOp {
    ListOp::Set(items.iter().map(|s| s.to_string()).collect())
}

fn rule(pattern: &str, home: &str, change: Change) -> Rule {
    Rule::new(Pattern::parse(pattern, home), change)
}

/// Built-in rules for `home`: general, home and system roots.
pub fn builtin(home: &str) -> Vec<Rule> {
    let mut rules = general(home);
    rules.extend(home_rules(home));
    for root in ["/", "/home", "/Users"] {
        rules.extend(root_rules(root, home));
    }
    rules
}

fn general(home: &str) -> Vec<Rule> {
    let groups = ["@vcs", "@rust", "@js", "@python", "@jvm", "@cpp", "@infra", "@cache"];
    vec![
        rule("*", home, Change::Ignore(list(&groups))),
        rule("*", home, Change::Hide(list(&[".DS_Store", "Thumbs.db", "*.swp"]))),
        rule("*", home, Change::Budget(Duration::from_secs(2), 50_000)),
    ]
}

fn home_rules(home: &str) -> Vec<Rule> {
    let groups = ["@os", "@cache", "@js", "@python", "@rust", "@vcs"];
    vec![
        rule("~", home, Change::Ignore(list(&groups))),
        rule("~", home, Change::ReposDepth(2)),
        rule("~", home, Change::Poll(None)),
    ]
}

fn root_rules(root: &str, home: &str) -> Vec<Rule> {
    let items = ["@vcs", "proc", "sys", "dev", "Volumes", "System"];
    vec![
        rule(root, home, Change::Ignore(list(&items))),
        rule(root, home, Change::ReposDepth(0)),
        rule(root, home, Change::Poll(None)),
        rule(root, home, Change::TreeDepth(Some(1))),
    ]
}
