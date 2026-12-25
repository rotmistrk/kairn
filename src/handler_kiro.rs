//! Kiro session launch handler — builds argv from settings, patches agent, spawns terminal.

use txv_core::message::Message;
use txv_core::prelude::EventSink;
use txv_core::program::CommandContext;

use crate::agent_kind::AgentKind;
use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_agent_name::{claim_name, report};
use crate::handler_evict::try_insert_tab;
use crate::kiro_launch::LaunchArgs;
use crate::kiro_launch_plan::{option_value, LaunchPlan};
use crate::kiro_session::new_tab_id;
use crate::kiro_session_list::Known;
use crate::mcp::agent_patch::ensure_agent_patched;
use crate::slots::tab_key;
use crate::term_settings::TermSettings;
use crate::views::terminal::new_kiro_terminal_argv;

pub(crate) fn cmd_kiro(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let words = shell_words(arg);
    let launch = match LaunchArgs::parse(&words) {
        Ok(parsed) => parsed,
        Err(e) => return report(&sink, Message::error("kiro", e)),
    };
    let preferred = name_for_session(state, &launch);
    let Some(name) = claim_name(desktop, state, &sink, AgentKind::Kiro, &launch, preferred) else {
        return;
    };
    let label = state.kiro_registry().label_of_name(&name);
    let plan = plan_launch(state, &sink, &name, &launch);
    let patched_agent = match ensure_agent_patched(state.root_dir(), plan.agent()) {
        Ok(agent) => agent,
        Err(e) => return report(&sink, Message::error("kiro", e)),
    };
    let mut argv = build_kiro_argv(state.settings().kiro().cmd(), &patched_agent, launch.rest());
    argv.extend(plan.resume_args());
    let tab_id = new_tab_id();
    let term_settings = TermSettings::kiro(state.settings(), state.bindings());
    let term = new_kiro_terminal_argv(&argv, state.root_dir(), &term_settings, &tab_id, AgentKind::Kiro);
    try_insert_tab(desktop, state, &sink, SlotId::Tools, label.clone(), term);
    let registry = state.kiro_registry_mut();
    registry.open(&name, plan.resume(), Some(&tab_id), Some(&patched_agent));
    let verb = if plan.resume().is_some() {
        "Resumed"
    } else {
        "Started"
    };
    report(&sink, Message::info("kiro", format!("{verb}: {}", tab_key(&label))));
}

/// For `--resume-id X` without `--name`: the tab that has X keeps its name.
fn name_for_session(state: &AppState, launch: &LaunchArgs) -> Option<String> {
    let id = option_value(launch.rest(), "--resume-id")?;
    state.kiro_registry().name_of_session(&id).map(str::to_string)
}

/// What to start for `name`; a saved session Kiro no longer has is dropped.
fn plan_launch(state: &AppState, sink: &EventSink, name: &str, launch: &LaunchArgs) -> LaunchPlan {
    let mut plan = LaunchPlan::for_name(state.kiro_registry(), name, launch.fresh(), launch.rest());
    if let Some(id) = plan.saved_resume() {
        if state.kiro_restore().list().knows(id) == Known::No {
            let text = format!("Kiro has no session {id} any more; starting a new conversation");
            report(sink, Message::warn("kiro", text));
            plan.drop_saved_resume();
        }
    }
    plan
}

fn build_kiro_argv(base_cmd: &[String], agent: &str, extra_args: &[&str]) -> Vec<String> {
    let mut argv = base_cmd.to_vec();
    if !argv.iter().any(|a| a.starts_with("--agent")) {
        argv.push(format!("--agent={agent}"));
    }
    argv.extend(
        extra_args
            .iter()
            .filter(|a| !a.starts_with("--agent"))
            .map(|s| s.to_string()),
    );
    argv
}

/// Simple word splitting on whitespace.
pub(crate) fn shell_words(s: &str) -> Vec<&str> {
    s.split_whitespace().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_words_splits_on_whitespace() {
        let result = shell_words("--agent=foo --resume");
        assert_eq!(result, vec!["--agent=foo", "--resume"]);
    }

    #[test]
    fn shell_words_empty_string() {
        let result = shell_words("");
        assert!(result.is_empty());
    }

    #[test]
    fn shell_words_extra_whitespace() {
        let result = shell_words("  --tui   --agent=x  ");
        assert_eq!(result, vec!["--tui", "--agent=x"]);
    }
}
