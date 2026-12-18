//! Show a Claude Code tab's state from the hook events it reports.

use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::claude::events::signals_for;
use crate::slots::SlotId;

/// Feed the signals `event` stands for into the terminal of tab `title`.
pub(crate) fn apply_claude_event(desktop: &mut TiledWorkspace, title: &str, event: &str, detail: &str) {
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    let Some(idx) = (0..panel.tab_count()).find(|&i| panel.tab_title(i) == Some(title)) else {
        return;
    };
    let pty = panel
        .view_at_mut(idx)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<PtyTerminal>());
    let Some(pty) = pty else {
        log::debug!("claude event {event}: tab {title} has no terminal yet");
        return;
    };
    for signal in signals_for(event, detail) {
        pty.apply_signal(signal);
    }
}
