//! Start restored Kiro tabs when used; retry one whose session is busy elsewhere.

use std::time::{Duration, Instant};

use txv_core::message::Message;
use txv_core::prelude::EventSink;
use txv_core::program::CommandContext;
use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::agent_kind::AgentKind;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_claude::wake_claude_tab;
use crate::kiro_session_list::Known;
use crate::session::kiro_restore_argv;
use crate::slots::SlotId;
use crate::term_settings::TermSettings;
use crate::views::kiro_dormant::KiroDormantView;
use crate::views::terminal::new_kiro_terminal_argv;

/// A busy session is tried this many times in all.
const MAX_ATTEMPTS: u32 = 5;
/// Pause before trying a busy session again.
const RETRY_AFTER: Duration = Duration::from_secs(3);
/// A resumed Kiro that exits this soon may have found its session busy.
const WATCH_FOR: Duration = Duration::from_secs(20);

/// CM_KIRO_WAKE: a placeholder was used.
pub(crate) fn handle_kiro_wake(ctx: &mut CommandContext, state: &mut AppState) {
    let Some(title) = ctx.data().as_ref().and_then(|d| d.downcast_ref::<String>()).cloned() else {
        return;
    };
    let now = Instant::now();
    state.kiro_restore_mut().request(&title, now, now, 1);
}

/// Every cycle: start the tabs that are due, retry busy ones.
pub(crate) fn process_kiro_wakes(ctx: &mut CommandContext, state: &mut AppState) {
    if state.kiro_restore().is_idle() {
        return;
    }
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    check_busy(desktop, state, &sink);
    for (title, attempt) in state.kiro_restore_mut().take_due(Instant::now()) {
        start_tab(desktop, state, &sink, &title, attempt);
    }
}

/// Index of tab `title` in the tools panel if it still holds a placeholder.
fn dormant_index(desktop: &mut TiledWorkspace, title: &str) -> Option<usize> {
    let panel = desktop.panel_mut(SlotId::Tools as usize)?;
    let idx = (0..panel.tab_count()).find(|&i| panel.tab_title(i) == Some(title))?;
    let view = panel.view_at_mut(idx)?;
    let any = view.as_any_mut()?;
    any.downcast_ref::<KiroDormantView>().map(|_| idx)
}

fn start_tab(desktop: &mut TiledWorkspace, state: &mut AppState, sink: &EventSink, title: &str, attempt: u32) {
    let Some(idx) = dormant_index(desktop, title) else {
        return;
    };
    if AgentKind::of_title(title) == Some(AgentKind::Claude) {
        return wake_claude_tab(desktop, state, sink, idx, title);
    }
    let Some(tab_id) = state.kiro_registry().tab_id_of(title).map(str::to_string) else {
        return;
    };
    let session = checked_session(state, sink, title, &tab_id);
    let registry = state.kiro_registry();
    let agent = registry.agent_of(&tab_id).map(str::to_string);
    let argv = kiro_restore_argv(
        state.settings().kiro(),
        registry.open_index(&tab_id),
        session.as_deref(),
        agent.as_deref(),
    );
    let term_settings = TermSettings::kiro(state.settings(), state.bindings());
    let term = new_kiro_terminal_argv(&argv, state.root_dir(), &term_settings, &tab_id, AgentKind::Kiro);
    if let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) {
        panel.replace_view(idx, term);
    }
    if session.is_some() {
        state.kiro_restore_mut().watch(title, attempt);
    }
}

/// The tab's session, unless Kiro's list says it is gone: then the tab starts fresh.
fn checked_session(state: &mut AppState, sink: &EventSink, title: &str, tab_id: &str) -> Option<String> {
    let session = state.kiro_registry().session_of(tab_id).map(str::to_string)?;
    if state.kiro_restore().list().knows(&session) != Known::No {
        return Some(session);
    }
    state.kiro_registry_mut().forget_session(tab_id);
    let text = format!("{title}: Kiro has no session {session} any more; starting a new conversation");
    report(sink, Message::warn("kiro", text));
    None
}

/// Resumed tabs whose Kiro exited at once because the session is busy elsewhere
/// go back to a placeholder and are tried again a little later.
fn check_busy(desktop: &mut TiledWorkspace, state: &mut AppState, sink: &EventSink) {
    for (title, started, attempt) in state.kiro_restore_mut().take_watched() {
        let Some(text) = exited_output(desktop, &title) else {
            if started.elapsed() < WATCH_FOR {
                state.kiro_restore_mut().put_watched((title, started, attempt));
            }
            continue;
        };
        if started.elapsed() >= WATCH_FOR || !says_session_busy(&text) {
            continue;
        }
        if attempt >= MAX_ATTEMPTS {
            report(
                sink,
                Message::warn("kiro", format!("{title}: the session stays busy elsewhere; giving up")),
            );
            continue;
        }
        retry_later(desktop, state, &title, attempt);
    }
}

fn retry_later(desktop: &mut TiledWorkspace, state: &mut AppState, title: &str, attempt: u32) {
    let registry = state.kiro_registry();
    let tab_id = registry.tab_id_of(title).unwrap_or_default();
    let note = format!(
        "The session is open in another process; trying again ({} of {MAX_ATTEMPTS}).",
        attempt + 1
    );
    let view = KiroDormantView::new(title, registry.session_of(tab_id), registry.agent_of(tab_id)).with_note(&note);
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    if let Some(idx) = (0..panel.tab_count()).find(|&i| panel.tab_title(i) == Some(title)) {
        panel.replace_view(idx, Box::new(view));
        let now = Instant::now();
        state
            .kiro_restore_mut()
            .request(title, now, now + RETRY_AFTER, attempt + 1);
    }
}

/// What the terminal of tab `title` shows, once its program has exited.
fn exited_output(desktop: &mut TiledWorkspace, title: &str) -> Option<String> {
    let panel = desktop.panel_mut(SlotId::Tools as usize)?;
    let idx = (0..panel.tab_count()).find(|&i| panel.tab_title(i) == Some(title))?;
    let view = panel.view_at_mut(idx)?;
    let any = view.as_any_mut()?;
    let pty = any.downcast_mut::<PtyTerminal>()?;
    pty.is_exited().then(|| pty.get_content(60).join("\n"))
}

/// Kiro's words for a session that another process has open (docs: "Session is
/// active in another process (PID …)"; after a kill, the agent "is still running").
pub fn says_session_busy(text: &str) -> bool {
    let lower = text.to_lowercase();
    lower.contains("another process") || lower.contains("still running") || lower.contains("in another terminal")
}

fn report(sink: &EventSink, message: Message) {
    sink.push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(message)));
}

#[cfg(test)]
mod tests {
    use super::says_session_busy;

    #[test]
    fn kiro_busy_messages_are_recognised_and_others_are_not() {
        assert!(says_session_busy(
            "Failed to start session: Session is active in another process (PID 123)"
        ));
        assert!(says_session_busy("The agent from a closed terminal is STILL RUNNING"));
        assert!(!says_session_busy("Error: Session 'x' not found"));
        assert!(!says_session_busy("Bye!"));
    }
}
