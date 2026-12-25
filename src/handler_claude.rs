//! `M-x claude`: start (or resume by name) a Claude Code session in a tab.

use std::path::PathBuf;

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::agent_kind::AgentKind;
use crate::claude::files::write_launch_files;
use crate::claude::launch::{build_argv, session_args};
use crate::claude::session_id::new_session_id;
use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_agent_name::{claim_name, report};
use crate::handler_evict::try_insert_tab;
use crate::handler_kiro::shell_words;
use crate::kiro_launch::LaunchArgs;
use crate::kiro_session::new_tab_id;
use crate::mcp::current_bin;
use crate::mcp::socket_path::socket_path;
use crate::slots::tab_key;
use crate::term_settings::TermSettings;
use crate::views::terminal::new_kiro_terminal_argv;
use txv_widgets::TabLabel;

/// The directory of the files handed to Claude (`--settings` and friends).
fn files_dir(state: &AppState) -> PathBuf {
    socket_path(state.root_dir()).with_extension("claude")
}

/// The terminal of Claude tab `tab_id`: resumes `resume`, else starts a
/// conversation under a new id. `extra` are the user's own arguments.
pub(crate) fn claude_terminal(
    state: &AppState,
    name: &str,
    tab_id: &str,
    resume: Option<&str>,
    extra: &[&str],
) -> Result<Box<dyn txv_core::view::View>, String> {
    let settings = state.settings().claude();
    let files = write_launch_files(&files_dir(state), &current_bin(), settings.sop())?;
    let session = session_args(extra, resume, &new_session_id());
    let argv = build_argv(settings.cmd(), &files, &session, name, extra);
    let term_settings = TermSettings::kiro(state.settings(), state.bindings());
    Ok(new_kiro_terminal_argv(
        &argv,
        state.root_dir(),
        &term_settings,
        tab_id,
        AgentKind::Claude,
    ))
}

pub(crate) fn cmd_claude(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let words = shell_words(arg);
    let launch = match LaunchArgs::parse(&words) {
        Ok(parsed) => parsed,
        Err(e) => return report(&sink, Message::error("claude", e)),
    };
    let Some(name) = claim_name(desktop, state, &sink, AgentKind::Claude, &launch, None) else {
        return;
    };
    start_tab(desktop, state, &sink, &name, &launch);
}

fn start_tab(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    sink: &txv_core::prelude::EventSink,
    name: &str,
    launch: &LaunchArgs,
) {
    let registry = state.claude_registry();
    let label = registry.label_of_name(name);
    let saved = registry.entry(name).filter(|e| !e.is_open() && !launch.fresh());
    let resume = saved.and_then(|e| e.session_id()).map(str::to_string);
    let tab_id = new_tab_id();
    let term = match claude_terminal(state, name, &tab_id, resume.as_deref(), launch.rest()) {
        Ok(term) => term,
        Err(e) => return report(sink, Message::error("claude", e)),
    };
    let title = tab_key(&label);
    try_insert_tab(desktop, state, sink, SlotId::Tools, label, term);
    state.claude_registry_mut().open(name, None, Some(&tab_id), None);
    let verb = if resume.is_some() {
        "Resumed"
    } else {
        "Started"
    };
    report(sink, Message::info("claude", format!("{verb}: {title}")));
}

/// Replace the placeholder at `idx` with the real Claude terminal of tab `label`.
pub(crate) fn wake_claude_tab(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    sink: &txv_core::prelude::EventSink,
    idx: usize,
    label: &TabLabel,
) {
    let registry = state.claude_registry();
    let (Some(tab_id), Some(name)) = (registry.tab_id_of(label), registry.name_in(label)) else {
        return;
    };
    let session = registry.session_of(tab_id);
    match claude_terminal(state, name, tab_id, session, &[]) {
        Ok(term) => {
            if let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) {
                panel.replace_view(idx, term);
            }
        }
        Err(e) => report(sink, Message::error("claude", format!("{}: {e}", tab_key(label)))),
    }
}
