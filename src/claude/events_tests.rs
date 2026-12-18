// Marker for mcp-lint: #[cfg(test)]
use super::*;

fn phases(event: &str, detail: &str) -> Vec<TermSignal> {
    signals_for(event, detail)
}

#[test]
fn a_prompt_starts_work_and_stop_finishes_it() {
    assert_eq!(
        phases("UserPromptSubmit", ""),
        vec![TermSignal::AgentState(AgentPhase::Working)]
    );
    assert_eq!(phases("Stop", ""), vec![TermSignal::AgentState(AgentPhase::Done)]);
}

#[test]
fn a_tool_call_is_work_with_an_activity() {
    assert_eq!(
        phases("PreToolUse", "Edit a.rs"),
        vec![
            TermSignal::AgentState(AgentPhase::Working),
            TermSignal::AgentActivity("Edit a.rs".to_string())
        ]
    );
    assert_eq!(phases("PreToolUse", "").len(), 1);
}

#[test]
fn a_permission_request_blocks_on_permission_and_keeps_what_it_asks_for() {
    assert_eq!(
        phases("PermissionRequest", "Bash rm x"),
        vec![
            TermSignal::AgentActivity("Bash rm x".to_string()),
            TermSignal::AgentState(AgentPhase::Blocked(BlockedOn::Permission))
        ]
    );
}

#[test]
fn the_end_of_a_tool_call_is_work_again() {
    assert_eq!(
        phases("PostToolUse", "Edit a.rs"),
        vec![TermSignal::AgentState(AgentPhase::Working)]
    );
}

#[test]
fn session_start_and_end_are_idle() {
    for event in ["SessionStart", "SessionEnd"] {
        assert_eq!(phases(event, ""), vec![TermSignal::AgentState(AgentPhase::Idle)]);
    }
}

#[test]
fn unknown_events_change_nothing() {
    assert!(phases("Notification", "x").is_empty());
}
