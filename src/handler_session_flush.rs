//! Save `.kairn.state` soon after a Kiro or Claude tab opened, closed, was renamed or got a session.

use txv_core::program::CommandContext;

use crate::handler::{downcast_desktop, AppState};
use crate::session_persist::save_now;

/// Called every tick: write the state when the tab registry changed since the last time.
pub(crate) fn flush_session(ctx: &mut CommandContext, state: &mut AppState) {
    // Both are taken: a short-circuit would leave the second one dirty.
    let kiro = state.kiro_registry_mut().take_dirty();
    let claude = state.claude_registry_mut().take_dirty();
    if !kiro && !claude {
        return;
    }
    state.kiro_registry().publish_names();
    state.claude_registry().publish_names();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        save_now(desktop, state);
    }
}
