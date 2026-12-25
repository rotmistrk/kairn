//! Report kairn's Kiro tabs to iTerm2, and pass focus changes of the terminal
//! kairn runs in on to iTerm2 reporting and to the programs in terminal tabs.

use std::env;
use std::time::Instant;

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tab_panel::TabPanel;

use crate::handler::{downcast_desktop, AppState};
use crate::handler_context::open_tty_for_title;
use crate::iterm_out::ItermOut;
use crate::kiro_registry::is_agent_label;
use crate::slots::tab_key;
use crate::slots::SlotId;

/// Start reporting when `terminal.iterm2` says so (never in tests).
pub(crate) fn start_iterm(state: &mut AppState) {
    if env::var("KAIRN_TEST").is_ok() || !state.settings().iterm2().enabled() {
        return;
    }
    let Some(tty) = open_tty_for_title() else {
        log::warn!("iterm2: no terminal to write to");
        return;
    };
    let tmux = env::var("TMUX").is_ok();
    *state.iterm_mut() = ItermOut::start(Some(Box::new(tty)), tmux);
    if tmux {
        let text = "iTerm2 status goes through tmux: it needs `set -g allow-passthrough on` \
                    (and `set -g focus-events on` for notifications)";
        if let Ok(mut ring) = state.messages().lock() {
            ring.push(Message::info("iterm2", text));
        }
    }
}

fn pty_at(panel: &mut TabPanel, i: usize) -> Option<&mut PtyTerminal> {
    let view = panel.view_at_mut(i)?;
    let any = view.as_any_mut()?;
    any.downcast_mut::<PtyTerminal>()
}

/// Every cycle: the states of the running Kiro tabs, to iTerm2.
pub(crate) fn sync_iterm(ctx: &mut CommandContext, state: &mut AppState) {
    if !state.iterm().is_on() {
        return;
    }
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    let mut tabs = Vec::new();
    for i in 0..panel.tab_count() {
        let Some(label) = panel.tab_label(i).filter(|l| is_agent_label(l)) else {
            continue;
        };
        let title = tab_key(label);
        let badge = pty_at(panel, i)
            .filter(|p| !p.is_exited())
            .and_then(|p| p.signal_badge());
        if let Some(badge) = badge {
            tabs.push((title, badge));
        }
    }
    state.iterm_mut().update(&tabs, Instant::now());
}

/// CM_FOCUS_CHANGED: remember it for notifications; tell the programs that asked.
pub(crate) fn handle_focus_changed(ctx: &mut CommandContext, state: &mut AppState) {
    let Some(focused) = ctx.data().as_ref().and_then(|d| d.downcast_ref::<bool>()).copied() else {
        return;
    };
    state.iterm_mut().set_focused(focused);
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    for i in 0..panel.tab_count() {
        if let Some(pty) = pty_at(panel, i) {
            pty.report_focus(focused);
        }
    }
}
