// Marker for mcp-lint: #[cfg(test)]
use std::time::Duration;

use super::change::{Change, ListOp};
use super::config::ScanConfig;
use super::describe::{describe, describe_groups, show_duration};
use super::parse::{duration, parse_change, Verb};

fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn parses_list_options_for_each_verb() {
    let add = parse_change(Verb::Add, "ignore", words(&["@build", "tmp"]));
    assert_eq!(add, Ok(Change::Ignore(ListOp::Add(words(&["@build", "tmp"])))));
    let del = parse_change(Verb::Del, "hide", words(&["*.swp"]));
    assert_eq!(del, Ok(Change::Hide(ListOp::Del(words(&["*.swp"])))));
    let bad = parse_change(Verb::Add, "ignore", words(&["@nope"]));
    assert!(bad.is_err_and(|e| e.contains("unknown scan group @nope")));
}

#[test]
fn parses_single_values() {
    assert_eq!(
        parse_change(Verb::Set, "repos-depth", words(&["2"])),
        Ok(Change::ReposDepth(2))
    );
    assert_eq!(parse_change(Verb::Set, "poll", words(&["off"])), Ok(Change::Poll(None)));
    let poll = parse_change(Verb::Set, "poll", words(&["500ms"]));
    assert_eq!(poll, Ok(Change::Poll(Some(Duration::from_millis(500)))));
    let depth = parse_change(Verb::Set, "tree-depth", words(&["unlimited"]));
    assert_eq!(depth, Ok(Change::TreeDepth(None)));
    let budget = parse_change(Verb::Set, "budget", words(&["1s/20k"]));
    assert_eq!(budget, Ok(Change::Budget(Duration::from_secs(1), 20_000)));
    assert_eq!(
        parse_change(Verb::Set, "warn", words(&["off"])),
        Ok(Change::Warn(false))
    );
}

#[test]
fn rejects_bad_single_values() {
    assert!(parse_change(Verb::Add, "poll", words(&["1s"])).is_err_and(|e| e.contains("scan set")));
    assert!(parse_change(Verb::Set, "repos-depth", words(&["two"])).is_err());
    assert!(parse_change(Verb::Set, "repos-depth", words(&["1", "2"])).is_err());
    assert!(parse_change(Verb::Set, "budget", words(&["2s"])).is_err());
    assert!(parse_change(Verb::Set, "warn", words(&["maybe"])).is_err());
    assert!(parse_change(Verb::Set, "colour", words(&["x"])).is_err_and(|e| e.contains("unknown option")));
}

#[test]
fn durations() {
    assert_eq!(duration("2m"), Ok(Duration::from_secs(120)));
    assert_eq!(duration("3"), Ok(Duration::from_secs(3)));
    assert!(duration("-1s").is_err() && duration("s").is_err());
    assert_eq!(show_duration(Duration::from_millis(250)), "250ms");
    assert_eq!(show_duration(Duration::from_secs(10)), "10s");
    assert_eq!(show_duration(Duration::from_millis(1500)), "1.5s");
}

#[test]
fn describes_home_settings_with_their_origin() {
    let (eff, _) = ScanConfig::new("/home/u").effective("/home/u");
    let mut lines = Vec::new();
    describe(&eff, &mut |l| lines.push(l.to_string()));
    assert_eq!(lines.len(), 7);
    assert!(lines[0].starts_with("ignore: Library ") && lines[0].ends_with("(built-in)"));
    assert_eq!(lines[3], "poll: off (built-in)");
    assert_eq!(lines[4], "tree-depth: unlimited (default)");
    assert_eq!(lines[5], "budget: 2s/50000 (built-in)");
}

#[test]
fn describes_groups() {
    let mut lines = Vec::new();
    describe_groups(&mut |l| lines.push(l.to_string()));
    assert!(lines.contains(&"@rust: target".to_string()));
    assert_eq!(lines.len(), 10);
}
