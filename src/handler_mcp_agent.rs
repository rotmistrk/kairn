//! `kairn/agent_event`: a hook inside an agent tells us what the agent did.

use serde_json::{json, Value};
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::handler::AppState;
use crate::session_persist::save_now;

/// Bind the session id an agent reported to its tab, and save when it is new.
pub(crate) fn mcp_agent_event(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    tab: &str,
    session_id: &str,
    event: &str,
) -> Result<Value, String> {
    let known = state.kiro_registry().title_of(tab).is_some();
    let changed = state.kiro_registry_mut().bind_session(tab, session_id);
    if changed {
        save_now(desktop, state);
        // Saved just now: the per-tick flush has nothing left to do.
        state.kiro_registry_mut().take_dirty();
    }
    log::debug!("agent event {event}: tab {tab} known={known} changed={changed}");
    Ok(json!({"ok": true, "known": known, "changed": changed}))
}
