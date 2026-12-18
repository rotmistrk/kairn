// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn strings(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_new_tab_starts_a_conversation_with_our_id() {
    assert_eq!(session_args(&[], None, "ID-1"), strings(&["--session-id", "ID-1"]));
}

#[test]
fn a_saved_session_is_resumed() {
    assert_eq!(session_args(&[], Some("OLD"), "ID-1"), strings(&["--resume", "OLD"]));
}

#[test]
fn the_users_own_session_options_win() {
    for own in [["--resume", "X"], ["-c", ""], ["--session-id", "X"], ["-r", "X"]] {
        assert!(session_args(&own, Some("OLD"), "ID-1").is_empty(), "{own:?}");
    }
    assert!(session_args(&["--resume=X"], None, "ID-1").is_empty());
}

#[test]
fn the_id_is_read_back_from_the_arguments() {
    assert_eq!(session_in(&strings(&["--session-id", "ID-1"])), Some("ID-1"));
    assert_eq!(session_in(&strings(&["--resume", "OLD"])), Some("OLD"));
    assert_eq!(session_in(&[]), None);
}

#[test]
fn the_command_line_has_files_session_name_and_user_arguments_in_order() {
    let argv = build_argv(
        &strings(&["claude"]),
        &strings(&["--settings", "/s.json"]),
        &strings(&["--session-id", "ID-1"]),
        "2",
        &["--model", "opus"],
    );
    assert_eq!(
        argv,
        strings(&[
            "claude",
            "--settings",
            "/s.json",
            "--session-id",
            "ID-1",
            "--name",
            "2",
            "--model",
            "opus"
        ])
    );
}

#[test]
fn a_name_given_by_the_user_is_not_repeated() {
    let argv = build_argv(&strings(&["claude"]), &[], &[], "2", &["-n", "mine"]);
    assert_eq!(argv, strings(&["claude", "-n", "mine"]));
}
