//! Save `.kairn.state` soon after a Kiro tab opened, closed, was renamed or got a session.

use txv_core::program::CommandContext;

use crate::handler::{downcast_desktop, AppState};
use crate::session_persist::save_now;

/// Called every tick: write the state when the tab registry changed since the last time.
pub(crate) fn flush_session(ctx: &mut CommandContext, state: &mut AppState) {
    if !state.kiro_registry_mut().take_dirty() {
        return;
    }
    state.kiro_registry().publish_closed();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        save_now(desktop, state);
    }
}
