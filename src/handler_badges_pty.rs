//! PTY activity badges — busy spinner, idle and exited markers on terminal tabs.

use std::time::{Duration, Instant};

use txv_core::program::CommandContext;
use txv_widgets::pty_terminal::PtyTerminal;
use txv_widgets::tab_panel::TabPanel;

use crate::app_palette::app_palette;
use crate::desktop::SlotId;
use crate::glyphs::glyphs;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_badges_signal::{forward_notifications, signal_badge};
use crate::kiro_registry::TITLE_PREFIX;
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
fn status_words(state: &AppState, title: &str) -> bool {
    title.starts_with(TITLE_PREFIX) && state.settings().kiro().tab_status_words()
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

fn apply_pty_badge(panel: &mut TabPanel, state: &AppState, i: usize, now: Instant, idle_dur: Duration, spinner: char) {
    let palette = &app_palette();
    if let Some(badge) = scroll_badge(panel, i) {
        panel
            .bar_mut()
            .set_badge_styled(i, Some(format!(" {badge}")), Some(palette.badge().scroll()));
        return;
    }
    let title = panel.tab_title(i).unwrap_or_default().to_string();
    if pty_exited(panel, i) {
        let text = if status_words(state, &title) {
            " ● exited"
        } else {
            " ●"
        };
        panel
            .bar_mut()
            .set_badge_styled(i, Some(text.to_string()), Some(palette.badge().exited()));
    } else if let Some((text, style)) = signal_badge(panel, i, spinner, status_words(state, &title)) {
        panel.bar_mut().set_badge_styled(i, Some(text), Some(style));
    } else {
        let is_busy = state
            .ui()
            .pty_last_output()
            .get(&i)
            .is_some_and(|&last| now.duration_since(last) <= idle_dur);
        if is_busy {
            panel
                .bar_mut()
                .set_badge_styled(i, Some(format!(" {spinner}")), Some(palette.badge().busy()));
        } else if state.ui().pty_last_output().contains_key(&i) {
            panel
                .bar_mut()
                .set_badge_styled(i, Some(" ○".to_string()), Some(palette.badge().idle()));
        } else {
            // Neither busy nor idle yet: no badge (also clears a scroll badge).
            panel.bar_mut().set_badge_styled(i, None, None);
        }
    }
}
