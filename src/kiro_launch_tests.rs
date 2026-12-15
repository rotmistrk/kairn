// Marker for mcp-lint: #[cfg(test)]
//! `--name` and `--new` in `M-x kiro`.

use super::*;

fn parse<'a>(args: &[&'a str]) -> LaunchArgs<'a> {
    LaunchArgs::parse(args).unwrap_or_else(|e| panic!("{e}"))
}

fn name_of(args: &[&str]) -> Option<String> {
    parse(args).name().map(|n| n.as_str().to_string())
}

#[test]
fn no_name_leaves_the_arguments_alone() {
    let p = parse(&["--agent=x", "--tui"]);
    assert_eq!(p.name(), None);
    assert!(!p.fresh());
    assert_eq!(p.rest(), ["--agent=x", "--tui"]);
}

#[test]
fn both_spellings_give_the_name_and_drop_the_tokens() {
    assert_eq!(
        name_of(&["--agent=x", "--name=review", "--tui"]).as_deref(),
        Some("review")
    );
    let p = parse(&["--name", "review", "--agent=x"]);
    assert_eq!(p.rest(), ["--agent=x"]);
}

#[test]
fn new_is_taken_out_too() {
    let p = parse(&["--new", "--name=x", "--tui"]);
    assert!(p.fresh());
    assert_eq!(p.rest(), ["--tui"]);
}

#[test]
fn the_last_name_wins() {
    assert_eq!(name_of(&["--name=a", "--name=b"]).as_deref(), Some("b"));
}

#[test]
fn a_name_needs_a_value() {
    assert!(LaunchArgs::parse(&["--name"]).is_err());
    assert!(LaunchArgs::parse(&["--name="]).is_err());
    assert!(
        LaunchArgs::parse(&["--name", "--tui"]).is_err(),
        "the next option is not a value"
    );
}

#[test]
fn a_name_is_cleaned_up_not_refused() {
    let p = parse(&["--name=a:b"]);
    assert_eq!(p.name().map(KiroName::as_str), Some("a-b"));
    assert!(p.name().is_some_and(KiroName::changed));
    assert!(LaunchArgs::parse(&["--name=!!!"]).is_err());
}
