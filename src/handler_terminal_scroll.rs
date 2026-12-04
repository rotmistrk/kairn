//! Terminal scroll mode: `keys.scroll` (C-S-Up) and the M-x commands
//! `scroll` and `peek`.

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_widgets::PtyTerminal;

use crate::app_state::AppState;
use crate::commands::CM_PEEK;
use crate::handler::downcast_desktop;

/// Turn scroll mode on or off in the focused terminal tab.
pub(crate) fn toggle_terminal_scroll(ctx: &mut CommandContext, state: &mut AppState) {
    let mut toggled = None;
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        let slot = desktop.focused_panel();
        let term = desktop
            .panel_mut(slot)
            .and_then(|p| p.active_view_mut())
            .and_then(|v| v.as_any_mut())
            .and_then(|a| a.downcast_mut::<PtyTerminal>());
        if let Some(term) = term {
            term.toggle_scroll_mode();
            toggled = Some(term.in_scroll_mode());
        }
    }
    let msg = match toggled {
        Some(true) => Message::info("scroll", "Scroll mode: arrows, PgUp/PgDn, Home/End; Esc leaves"),
        Some(false) => Message::info("scroll", "Scroll mode off"),
        None => Message::warn("scroll", "Scroll mode works in terminal tabs"),
    };
    state.ui_mut().set_tab_titles_dirty(true);
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}

/// M-x `scroll`.
pub(crate) fn cmd_scroll(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    toggle_terminal_scroll(ctx, state);
}

/// M-x `peek`: show the terminal under kairn until a key is pressed. It
/// queues CM_PEEK like the key does; the wait for a key happens there, not
/// inside the command dispatch (which tests run for every command).
pub(crate) fn cmd_peek(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_PEEK, None);
}
