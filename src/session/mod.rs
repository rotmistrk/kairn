//! Session persistence — save/restore workspace state.

mod editor_open;
mod editor_tab_state;
mod kiro_restore_argv;
mod kiro_session_state;
mod kiro_tab_state;
mod restore;
mod restore_split;
mod save;
pub mod schema;
mod session_state_builder;
mod split_state;

use std::fs;
use std::path::Path;

use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::kiro_registry::KiroTabRegistry;
use schema::{SessionState, SESSION_VERSION};

pub use editor_open::EditorOpen;
pub use kiro_restore_argv::kiro_restore_argv;
pub use restore::{restore_kiro_tabs, restore_session, restore_tabs};

const STATE_FILE: &str = ".kairn.state";

/// Collect current state from the desktop and save to `.kairn.state`.
/// Returns Err if serialization or write fails.
pub fn save_session(
    desktop: &mut TiledWorkspace,
    root_dir: &Path,
    kiro_registry: &KiroTabRegistry,
    claude_registry: &KiroTabRegistry,
    roots: &[&Path],
) -> Result<(), String> {
    let state = save::collect_state(desktop, root_dir, kiro_registry, claude_registry, roots);
    let no_agents = state.kiro_tabs.is_empty() && state.claude_tabs.is_empty();
    if state.editor_tabs.is_empty() && state.unfolded_dirs.is_empty() && no_agents {
        return Ok(());
    }
    let path = root_dir.join(STATE_FILE);
    let json = serde_json::to_string_pretty(&state).map_err(|e| format!("serialize: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("write {}: {e}", path.display()))
}

/// Load session state from `.kairn.state`. Returns None if missing/corrupt.
pub fn load_session(root_dir: &Path) -> Option<SessionState> {
    let path = root_dir.join(STATE_FILE);
    let content = fs::read_to_string(&path).ok()?;
    let state: SessionState = match serde_json::from_str(&content) {
        Ok(s) => s,
        Err(e) => {
            log::info!("session: ignoring corrupt state file: {e}");
            return None;
        }
    };
    if state.version != SESSION_VERSION && state.version != 1 {
        if state.version == 3 {
            // v3 had a save/restore order mismatch for proportions — clear them
            let mut state = state;
            state.wide_proportions.clear();
            state.narrow_proportions.clear();
            return Some(state);
        }
        log::info!("session: version mismatch (got {})", state.version);
        return None;
    }
    Some(state)
}
