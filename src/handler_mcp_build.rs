//! MCP build/search handlers — Tier 5 operations.

use std::fs::read_to_string;
use std::path::Path;

use ignore::WalkBuilder;
use regex::RegexBuilder;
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

pub fn mcp_search_project(state: &AppState, pattern: &str, all_roots: bool) -> Result<serde_json::Value, String> {
    let re = RegexBuilder::new(pattern)
        .case_insensitive(false)
        .build()
        .map_err(|e| format!("Invalid regex: {e}"))?;
    let mut results = Vec::new();
    let dirs: Vec<&Path> = if all_roots && state.roots().len() > 1 {
        state.roots().all().iter().map(|r| r.path.as_path()).collect()
    } else {
        vec![state.root_dir().as_path()]
    };
    for dir in dirs {
        let walker = WalkBuilder::new(dir).hidden(true).git_ignore(true).build();
        for entry in walker.flatten() {
            if !entry.file_type().is_some_and(|ft| ft.is_file()) {
                continue;
            }
            let path = entry.path();
            let Ok(content) = read_to_string(path) else {
                continue;
            };
            if let Some(val) = search_file_lines(&re, path, &content, dir, &mut results) {
                return Ok(val);
            }
        }
    }
    Ok(serde_json::json!({"matches": results, "truncated": false}))
}

fn search_file_lines(
    re: &regex::Regex,
    path: &std::path::Path,
    content: &str,
    root: &std::path::Path,
    results: &mut Vec<serde_json::Value>,
) -> Option<serde_json::Value> {
    for (i, line) in content.lines().enumerate() {
        if !re.is_match(line) {
            continue;
        }
        let rel = path.strip_prefix(root).unwrap_or(path);
        results.push(serde_json::json!({
            "file": rel.to_string_lossy(),
            "line": i + 1,
            "text": line,
        }));
        if results.len() >= 200 {
            return Some(serde_json::json!({"matches": results, "truncated": true}));
        }
    }
    None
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
