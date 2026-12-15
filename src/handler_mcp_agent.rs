//! `kairn/agent_event`: a hook inside an agent tells us what the agent did.

use serde_json::{json, Value};
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::handler::AppState;
use crate::kiro_context::prompt_context;
use crate::kiro_session_list::Known;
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
    refresh_if_new(state, session_id);
    if changed {
        save_now(desktop, state);
    }
    log::debug!("agent event {event}: tab {tab} known={known} changed={changed}");
    let mut reply = json!({"ok": true, "known": known, "changed": changed});
    if known && event == "UserPromptSubmit" && state.settings().kiro().context() {
        if let Some(text) = prompt_context(desktop, state) {
            reply["context"] = json!(text);
        }
    }
    Ok(reply)
}

/// A session Kiro's list does not have yet (a new conversation): read the list
/// again, so `kiro --resume-id=` offers it.
fn refresh_if_new(state: &AppState, session_id: &str) {
    let list = state.kiro_restore().list();
    if list.knows(session_id) == Known::No {
        list.refresh(state.settings().kiro().cmd(), state.root_dir());
    }
}
