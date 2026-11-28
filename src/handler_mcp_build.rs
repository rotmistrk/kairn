//! MCP build handlers — Tier 5 operations.

use txv_core::prelude::*;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::build_detect::detect;
use crate::handler::AppState;
use crate::handler_build::open_build_tab;
use crate::handler_build_errors::build_errors;

/// File locations in the latest build's results tab, relative to the primary root.
pub fn mcp_get_build_errors(desktop: &mut TiledWorkspace, state: &AppState) -> Result<serde_json::Value, String> {
    let root = state.root_dir();
    let errors: Vec<serde_json::Value> = build_errors(desktop, state)
        .iter()
        .map(|e| {
            serde_json::json!({
                "file": e.path.strip_prefix(root).unwrap_or(&e.path).to_string_lossy(),
                "line": e.line + 1,
                "col": e.col + 1,
                "message": e.text,
            })
        })
        .collect();
    Ok(serde_json::json!({"errors": errors}))
}

pub fn mcp_run_build(
    desktop: &mut TiledWorkspace,
    state: &mut AppState,
    sink: &EventSink,
    command: &str,
) -> Result<serde_json::Value, String> {
    let cmd = if command.is_empty() {
        detect(state.root_dir())
            .map(|bs| bs.build.to_string())
            .unwrap_or_else(|| "make".to_string())
    } else {
        command.to_string()
    };
    open_build_tab(desktop, state, sink, &cmd, "Build")?;
    sink.push_command(
        txv_widgets::CM_STATUS_MESSAGE,
        Some(Box::new(Message::info("build", format!("Running: {cmd}")))),
    );
    Ok(serde_json::json!({"started": cmd}))
}
