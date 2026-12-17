//! Save the workspace state when something that belongs in it changed.

use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::handler::AppState;
use crate::session;

/// Write `.kairn.state` now (on exit, and when a Kiro tab is opened, closed,
/// renamed or learns its session). A failure is logged and shown nowhere
/// else: the next change tries again.
pub fn save_now(desktop: &mut TiledWorkspace, state: &AppState) {
    let roots = state.roots().paths();
    if let Err(e) = session::save_session(
        desktop,
        state.root_dir(),
        state.kiro_registry(),
        state.claude_registry(),
        &roots,
    ) {
        log::warn!("session save: {e}");
    }
}
