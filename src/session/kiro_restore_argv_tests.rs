// Marker for mcp-lint: #[cfg(test)]
//! What a restored Kiro tab runs.

use super::*;
use crate::kiro_settings::KiroRestore;

/// (session, agent) of a saved tab.
fn state<'a>(session: Option<&'a str>, agent: Option<&'a str>) -> (Option<&'a str>, Option<&'a str>) {
    (session, agent)
}

fn kiro_restore_argv(kiro: &KiroLaunchSettings, index: usize, saved: &(Option<&str>, Option<&str>)) -> Vec<String> {
    super::kiro_restore_argv(kiro, index, saved.0, saved.1)
}

#[test]
fn a_tab_with_a_session_resumes_exactly_that_session_with_its_own_agent() {
    let argv = kiro_restore_argv(
        &KiroLaunchSettings::default(),
        2,
        &state(Some("sess_7"), Some("kairn-review")),
    );
    assert_eq!(
        argv,
        ["kiro-cli", "chat", "--resume-id", "sess_7", "--agent=kairn-review"]
    );
}

#[test]
fn a_tab_without_a_session_starts_fresh_with_the_default_agent() {
    let argv = kiro_restore_argv(&KiroLaunchSettings::default(), 0, &state(None, None));
    assert_eq!(argv, ["kiro-cli", "chat", "--agent=kairn"]);
}

#[test]
fn an_agent_in_the_base_command_is_not_doubled() {
    let mut s = KiroLaunchSettings::default();
    s.cmd = vec!["kiro-cli".into(), "chat".into(), "--agent=mine".into()];
    let argv = kiro_restore_argv(&s, 0, &state(Some("sess_1"), Some("kairn-other")));
    assert_eq!(argv, ["kiro-cli", "chat", "--agent=mine", "--resume-id", "sess_1"]);
}

#[test]
fn the_old_mode_resumes_the_newest_for_the_first_tab_and_picks_for_the_rest() {
    let mut s = KiroLaunchSettings::default();
    s.restore = KiroRestore::First;
    assert!(kiro_restore_argv(&s, 0, &state(Some("a"), None)).contains(&"--resume".to_string()));
    assert!(kiro_restore_argv(&s, 1, &state(Some("b"), None)).contains(&"--resume-picker".to_string()));
}

#[test]
fn none_never_resumes() {
    let mut s = KiroLaunchSettings::default();
    s.restore = KiroRestore::None;
    let argv = kiro_restore_argv(&s, 0, &state(Some("a"), None));
    assert!(!argv.iter().any(|a| a.starts_with("--resume")), "{argv:?}");
}
