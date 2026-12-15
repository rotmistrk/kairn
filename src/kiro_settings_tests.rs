// Marker for mcp-lint: #[cfg(test)]
//! Which arguments a restored Kiro tab gets.

use super::*;

fn args(s: &KiroLaunchSettings, index: usize, id: Option<&str>) -> Vec<String> {
    s.restore_args(index, id)
}

#[test]
fn ids_resume_each_tab_by_its_own_session() {
    let s = KiroLaunchSettings::default();
    assert_eq!(args(&s, 0, Some("sess_a")), ["--resume-id", "sess_a"]);
    assert_eq!(args(&s, 3, Some("sess_b")), ["--resume-id", "sess_b"]);
}

#[test]
fn ids_start_a_tab_without_a_session_fresh() {
    let s = KiroLaunchSettings::default();
    assert!(args(&s, 0, None).is_empty());
}

#[test]
fn first_is_the_old_behavior_and_ignores_ids() {
    let mut s = KiroLaunchSettings::default();
    s.restore = KiroRestore::First;
    assert_eq!(args(&s, 0, Some("sess_a")), ["--resume"]);
    assert_eq!(args(&s, 1, Some("sess_b")), ["--resume-picker"]);
    assert_eq!(args(&s, 1, None), ["--resume-picker"]);
}

#[test]
fn none_adds_nothing() {
    let mut s = KiroLaunchSettings::default();
    s.restore = KiroRestore::None;
    assert!(args(&s, 0, Some("sess_a")).is_empty());
}

#[test]
fn the_default_is_ids() {
    assert_eq!(KiroLaunchSettings::default().restore(), KiroRestore::Ids);
}

#[test]
fn parse_knows_three_words_and_nothing_else() {
    assert_eq!(KiroRestore::parse("ids"), Some(KiroRestore::Ids));
    assert_eq!(KiroRestore::parse("first"), Some(KiroRestore::First));
    assert_eq!(KiroRestore::parse("none"), Some(KiroRestore::None));
    assert_eq!(KiroRestore::parse("IDS"), None);
    assert_eq!(KiroRestore::parse(""), None);
}
