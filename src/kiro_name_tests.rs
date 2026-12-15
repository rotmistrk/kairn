// Marker for mcp-lint: #[cfg(test)]
//! Tab names never need quoting.

use super::*;

fn name(raw: &str) -> String {
    sanitize_name(raw).map(KiroName::into_name).unwrap_or_else(|e| e)
}

#[test]
fn good_names_pass_unchanged() {
    for ok in ["review", "a-b_c.1", "0", "Fix.42"] {
        let n = sanitize_name(ok).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(n.as_str(), ok);
        assert!(!n.changed());
    }
}

#[test]
fn other_characters_become_one_dash() {
    assert_eq!(name("my review!"), "my-review");
    assert_eq!(name("a:b"), "a-b");
    assert_eq!(name("a  //  b"), "a-b");
    assert_eq!(name("'quoted'"), "quoted");
    assert_eq!(name("über"), "ber");
    assert!(sanitize_name("a:b").is_ok_and(|n| n.changed()));
}

#[test]
fn nothing_usable_is_an_error() {
    assert!(sanitize_name("").is_err());
    assert!(sanitize_name("  ").is_err());
    assert!(sanitize_name("!!!").is_err());
}

#[test]
fn long_names_are_cut_to_forty_without_a_trailing_dash() {
    assert_eq!(name(&"a".repeat(45)).chars().count(), MAX_NAME_CHARS);
    let cut_at_dash = name(&("a".repeat(39) + " bcd"));
    assert_eq!(cut_at_dash, "a".repeat(39), "the dash at the cut is dropped");
}
