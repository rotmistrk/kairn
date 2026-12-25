// Marker for mcp-lint: #[cfg(test)]
use std::time::Duration;

use super::change::{Change, ListOp};
use super::config::ScanConfig;
use super::glob::glob_match;
use super::groups::{expand, group};
use super::layer::Layer;
use super::pattern::Pattern;
use super::rule::Rule;

const HOME: &str = "/home/u";

fn names(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

fn rule(pattern: &str, change: Change) -> Rule {
    Rule::new(Pattern::parse(pattern, HOME), change)
}

#[test]
fn glob_matches_wildcards() {
    assert!(glob_match("*.swp", "a.swp"));
    assert!(glob_match("cmake-build-*", "cmake-build-debug"));
    assert!(glob_match("a?c", "abc"));
    assert!(!glob_match("*.swp", "a.swo"));
    assert!(!glob_match("abc", "abcd"));
}

#[test]
fn pattern_forms() {
    let any = Pattern::parse("*", HOME);
    assert!(any.matches("/") && any.matches("/x/y"));
    let home = Pattern::parse("~", HOME);
    assert!(home.matches("/home/u") && !home.matches("/home/u/work"));
    let work = Pattern::parse("~/*", HOME);
    assert!(work.matches("/home/u/work") && !work.matches("/home/u/a/b"));
    let deep = Pattern::parse("~/work/**", HOME);
    assert!(deep.matches("/home/u/work") && deep.matches("/home/u/work/a/b"));
    let tail = Pattern::parse("src", HOME);
    assert!(tail.matches("/a/b/src") && !tail.matches("/a/src/b"));
    assert!(Pattern::parse("/", HOME).matches("/"));
    assert!(!Pattern::parse("/", HOME).matches("/home"));
}

#[test]
fn longer_literal_is_more_specific() {
    let any = Pattern::parse("*", HOME);
    let home = Pattern::parse("~", HOME);
    assert!(home.literal_len() > any.literal_len());
}

#[test]
fn groups_expand_and_unknown_is_error() {
    assert_eq!(group("@rust"), Some(&["target"][..]));
    assert_eq!(expand(&names(&["@rust", "x"])), Ok(names(&["target", "x"])));
    assert_eq!(expand(&names(&["@nope"])), Err("@nope".to_string()));
}

#[test]
fn builtin_home_profile() {
    let cfg = ScanConfig::new(HOME);
    let (eff, errors) = cfg.effective(HOME);
    assert!(errors.is_empty());
    assert_eq!(eff.repos_depth(), 2);
    assert_eq!(eff.poll(), None);
    assert!(eff.is_ignored("Library") && eff.is_ignored("a/node_modules/b"));
    assert!(!eff.is_ignored("build"));
    assert_eq!(eff.origin("poll"), Some(Layer::Builtin));
}

#[test]
fn builtin_root_and_general_profiles() {
    let cfg = ScanConfig::new(HOME);
    let (root, _) = cfg.effective("/");
    assert_eq!((root.repos_depth(), root.tree_depth(), root.poll()), (0, Some(1), None));
    assert!(root.is_ignored("proc"));
    let (gen, _) = cfg.effective("/work/app");
    assert_eq!((gen.repos_depth(), gen.poll()), (3, Some(Duration::from_secs(10))));
    assert_eq!(gen.budget(), (Duration::from_secs(2), 50_000));
    assert!(gen.is_ignored("target") && !gen.is_ignored("Library") && gen.is_hidden(".DS_Store"));
    assert!(gen.is_hidden("x/y.swp"));
}

#[test]
fn entry_with_slash_and_glob() {
    let cfg = ScanConfig::new(HOME);
    let (eff, _) = cfg.effective("/work/app");
    assert!(eff.is_ignored("pkg/foo.egg-info") && eff.is_ignored("cmake-build-debug"));
    let (home, _) = cfg.effective(HOME);
    assert!(home.is_ignored(".yarn/cache") && !home.is_ignored(".yarn/other"));
}

#[test]
fn user_adds_and_deletes_builtin_entries() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(
        Layer::User,
        rule("*", Change::Ignore(ListOp::Add(names(&["@build", "tmp"])))),
    );
    cfg.push(Layer::User, rule("*", Change::Ignore(ListOp::Del(names(&["@js"])))));
    let (eff, _) = cfg.effective("/work/app");
    assert!(eff.is_ignored("dist") && eff.is_ignored("tmp") && !eff.is_ignored("node_modules"));
    assert!(eff.is_ignored("target"));
    assert_eq!(eff.origin("ignore"), Some(Layer::User));
}

#[test]
fn project_layer_applies_after_user_and_can_loosen() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(Layer::User, rule("*", Change::ReposDepth(1)));
    cfg.push(Layer::Project, rule("*", Change::ReposDepth(5)));
    cfg.push(
        Layer::Project,
        rule("*", Change::Ignore(ListOp::Del(names(&["target"])))),
    );
    let (eff, _) = cfg.effective("/work/app");
    assert_eq!(eff.repos_depth(), 5);
    assert!(!eff.is_ignored("target"));
    assert_eq!(eff.origin("repos-depth"), Some(Layer::Project));
}

#[test]
fn specific_pattern_beats_general_within_a_layer() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(Layer::User, rule("~/work/**", Change::ReposDepth(6)));
    cfg.push(Layer::User, rule("*", Change::ReposDepth(1)));
    assert_eq!(cfg.effective("/home/u/work/x").0.repos_depth(), 6);
    assert_eq!(cfg.effective("/other").0.repos_depth(), 1);
}

#[test]
fn set_replaces_a_list() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(Layer::User, rule("~", Change::Ignore(ListOp::Set(names(&["Library"])))));
    let (eff, _) = cfg.effective(HOME);
    assert_eq!(eff.ignore(), ["Library".to_string()]);
}

#[test]
fn reset_drops_only_that_layer_and_pattern() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(Layer::User, rule("~", Change::ReposDepth(9)));
    cfg.push(Layer::User, rule("~", Change::Warn(false)));
    let home = Pattern::parse("~", HOME);
    assert_eq!(cfg.reset(Layer::User, &home, Some("warn")), 1);
    assert_eq!(cfg.effective(HOME).0.repos_depth(), 9);
    assert!(cfg.effective(HOME).0.warn());
    assert_eq!(cfg.reset(Layer::User, &home, None), 1);
    assert_eq!(cfg.effective(HOME).0.repos_depth(), 2);
    assert_eq!(cfg.reset(Layer::Project, &home, None), 0);
}

#[test]
fn unknown_group_is_reported_and_skipped() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(Layer::User, rule("*", Change::Ignore(ListOp::Add(names(&["@nope"])))));
    let (eff, errors) = cfg.effective("/work/app");
    assert_eq!(errors, vec!["unknown scan group @nope".to_string()]);
    assert!(eff.is_ignored("target"));
}

#[test]
fn clear_layer_removes_its_rules() {
    let mut cfg = ScanConfig::new(HOME);
    cfg.push(Layer::Project, rule("*", Change::ReposDepth(7)));
    cfg.clear_layer(Layer::Project);
    assert_eq!(cfg.effective("/work/app").0.repos_depth(), 3);
}
