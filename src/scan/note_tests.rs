// Marker for mcp-lint: #[cfg(test)]
use std::time::Duration;

use super::budget::Budget;
use super::change::{Change, ListOp};
use super::config::ScanConfig;
use super::effective::Effective;
use super::layer::Layer;
use super::pattern::Pattern;
use super::rule::Rule;
use super::warning::limits_note;

const HOME: &str = "/home/u";

fn note(cfg: &ScanConfig, path: &str, shown: &str) -> Option<String> {
    limits_note(shown, &cfg.effective(path).0, &cfg.general())
}

#[test]
fn home_says_what_is_limited() {
    let cfg = ScanConfig::new(HOME);
    let text = note(&cfg, HOME, "~").unwrap();
    assert!(
        text.starts_with("~: Library, Applications, Movies, Music and 3 more ignored; "),
        "{text}"
    );
    assert!(
        text.ends_with("repos searched 2 levels deep; polling off. `:scan show`"),
        "{text}"
    );
}

#[test]
fn root_and_plain_directories() {
    let cfg = ScanConfig::new(HOME);
    let root = note(&cfg, "/", "/").unwrap();
    assert!(root.contains("no repos searched below the root") && root.contains("the tree loads 1 level on"));
    assert_eq!(note(&cfg, "/work/app", "/work/app"), None);
}

#[test]
fn warn_off_and_user_general_rules() {
    let mut cfg = ScanConfig::new(HOME);
    let home = Pattern::parse("~", HOME);
    cfg.push(Layer::User, Rule::new(home, Change::Warn(false)));
    assert_eq!(note(&cfg, HOME, "~"), None);
    let any = Pattern::parse("*", HOME);
    cfg.push(
        Layer::User,
        Rule::new(any, Change::Ignore(ListOp::Add(vec!["Library".to_string()]))),
    );
    assert!(cfg.general().is_ignored("Library"));
}

#[test]
fn budget_stops_after_its_entries() {
    let mut limits = Effective::default();
    limits
        .apply(&Change::Budget(Duration::from_secs(60), 2), Layer::User)
        .unwrap();
    let mut budget = Budget::new(&limits);
    assert!(budget.spend() && budget.spend() && !budget.stopped());
    assert!(!budget.spend() && budget.stopped());
    assert!(budget.describe().starts_with("3 entries in "));
}

#[test]
fn budget_stops_after_its_time() {
    let mut limits = Effective::default();
    limits
        .apply(&Change::Budget(Duration::ZERO, 1000), Layer::User)
        .unwrap();
    let mut budget = Budget::new(&limits);
    std::thread::sleep(Duration::from_millis(2));
    assert!(!budget.spend() && budget.stopped());
}
