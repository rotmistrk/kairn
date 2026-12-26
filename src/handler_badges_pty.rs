//! PTY activity badges — busy spinner, idle and exited markers on terminal tabs.

use std::time::{Duration, Instant};

use txv_core::cell::Style;

use txv_core::program::CommandContext;
use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::TabLabel;

use crate::app_palette::app_palette;
use crate::desktop::SlotId;
use crate::glyphs::glyphs;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_badges_signal::{forward_notifications, signal_badge};
use crate::kiro_registry::is_agent_label;
use crate::spinner::spinner_frame;

/// Sync PTY activity badges on terminal tabs in the tools panel.
/// Running: animated spinner (green), Idle: ○ (yellow), Exited: ● (red).
pub fn sync_pty_badges(ctx: &mut CommandContext, state: &mut AppState) {
    let idle_secs = state.settings().terminal_idle_timeout();
    let now = Instant::now();
    let idle_dur = Duration::from_secs(idle_secs);
    let spinner = spinner_frame();
    let sink = ctx.sink().clone();

    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    for i in 0..panel.tab_count() {
        if !is_pty_tab(panel, i) {
            continue;
        }
        update_pty_output_timestamp(panel, state, i, now);
        forward_notifications(panel, i, &sink);
        apply_pty_badge(panel, state, i, now, idle_dur, spinner);
    }
}

/// Activity badges belong to PTY terminals only; other tool tabs never get one.
fn is_pty_tab(panel: &mut TabPanel, i: usize) -> bool {
    panel
        .view_at_mut(i)
        .and_then(|v| v.as_any_mut())
        .is_some_and(|a| a.downcast_mut::<PtyTerminal>().is_some())
}

fn update_pty_output_timestamp(panel: &mut TabPanel, state: &mut AppState, i: usize, now: Instant) {
    let has_output = panel
        .view_at_mut(i)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<PtyTerminal>())
        .is_some_and(|pty| {
            let fresh = pty.has_fresh_output();
            pty.clear_output_flag();
            fresh
        });
    if has_output {
        state.ui_mut().record_pty_output(i, now);
    }
}

/// True once the program of terminal tab `i` has terminated.
pub(crate) fn pty_exited(panel: &mut TabPanel, i: usize) -> bool {
    panel
        .view_at_mut(i)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<PtyTerminal>())
        .is_some_and(|pty| pty.is_exited())
}

/// Kiro tabs write their state out (`kiro.tab-status word`, the default).
fn status_words(state: &AppState, label: Option<&TabLabel>) -> bool {
    label.is_some_and(is_agent_label) && state.settings().kiro().tab_status_words()
}

/// The scroll badge of tab `i`, if its terminal is in scroll mode.
fn scroll_badge(panel: &mut TabPanel, i: usize) -> Option<&'static str> {
    let pty = panel
        .view_at_mut(i)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<PtyTerminal>())?;
    let g = glyphs();
    match (pty.in_scroll_mode(), pty.scroll_has_new_output()) {
        (false, _) => None,
        (true, false) => Some(g.scroll),
        (true, true) => Some(g.scroll_new),
    }
}

/// Set tab `i`'s badge and, on agent tabs, its status word.
fn apply_pty_badge(panel: &mut TabPanel, state: &AppState, i: usize, now: Instant, idle_dur: Duration, spinner: char) {
    let words = status_words(state, panel.tab_label(i));
    let (badge, style, word) = match pty_badge(panel, state, i, (now, idle_dur), spinner) {
        Some((text, style, word)) => (Some(text), Some(style), word),
        // Neither busy nor idle yet: no badge (also clears a scroll badge).
        None => (None, None, ""),
    };
    panel.bar_mut().set_badge_styled(i, badge, style);
    // The word says what the badge shows, in the badge's colour.
    let word = if words {
        word
    } else {
        ""
    };
    panel.set_status(i, word);
    panel.bar_mut().set_status_style(i, style);
}

/// Badge glyph, style and state word of terminal tab `i`; `None`: no badge.
/// `idle` is now and how long without output counts as idle.
fn pty_badge(
    panel: &mut TabPanel,
    state: &AppState,
    i: usize,
    idle: (Instant, Duration),
    spinner: char,
) -> Option<(String, Style, &'static str)> {
    let palette = &app_palette();
    if let Some(badge) = scroll_badge(panel, i) {
        return Some((badge.to_string(), palette.badge().scroll(), ""));
    }
    if pty_exited(panel, i) {
        return Some(("●".to_string(), palette.badge().exited(), "exited"));
    }
    if let Some(found) = signal_badge(panel, i, spinner) {
        return Some(found);
    }
    let last = state.ui().pty_last_output().get(&i)?;
    if idle.0.duration_since(*last) <= idle.1 {
        Some((spinner.to_string(), palette.badge().busy(), ""))
    } else {
        Some(("○".to_string(), palette.badge().idle(), ""))
    }
}
