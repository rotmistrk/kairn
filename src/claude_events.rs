//! What a Claude Code hook event means for the tab's state.

use txv_render::termbuf::{AgentPhase, BlockedOn, TermSignal};

/// The signals for hook `event`. `detail` is what the tool call does (may be empty).
pub fn signals_for(event: &str, detail: &str) -> Vec<TermSignal> {
    let activity = || (!detail.is_empty()).then(|| TermSignal::AgentActivity(detail.to_string()));
    let mut out = Vec::new();
    match event {
        "UserPromptSubmit" | "PostToolUse" => out.push(TermSignal::AgentState(AgentPhase::Working)),
        "PreToolUse" => {
            out.push(TermSignal::AgentState(AgentPhase::Working));
            out.extend(activity());
        }
        "PermissionRequest" => {
            out.extend(activity());
            out.push(TermSignal::AgentState(AgentPhase::Blocked(BlockedOn::Permission)));
        }
        "Stop" => out.push(TermSignal::AgentState(AgentPhase::Done)),
        "SessionStart" | "SessionEnd" => out.push(TermSignal::AgentState(AgentPhase::Idle)),
        _ => {}
    }
    out
}

#[cfg(test)]
#[path = "claude_events_tests.rs"]
mod tests;
