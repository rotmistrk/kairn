//! Config: memory and size limits, Log tab paging, MCP search and eval.
//!
//! Every value is a non-negative integer. A value that is not one is
//! reported (logged at WARN) and the default stays.

use std::time::Duration;

use rusticle::interpreter::Interpreter;

use crate::settings::{AppSettings, EvalLimits, LogPages, McpSearchSettings};

/// Read the limit settings set by the config script.
pub(crate) fn extract_limit_settings(interp: &Interpreter, settings: &mut AppSettings) {
    if let Some(n) = count(interp, "undo.memory-mb") {
        settings.undo_memory_mb = n as usize;
    }
    if let Some(n) = count(interp, "structured.max-file-mb") {
        settings.structured_max_mb = n;
    }
    let pages = settings.log_pages;
    settings.log_pages = LogPages::new(
        count(interp, "git.log-page").map_or(pages.first(), |n| n as usize),
        count(interp, "git.log-more").map_or(pages.more(), |n| n as usize),
    );
    let search = settings.mcp_search;
    settings.mcp_search = McpSearchSettings::new(
        count(interp, "mcp.search-wait-ms").map_or(search.wait(), Duration::from_millis),
        count(interp, "mcp.search-limit").map_or(search.reply_limit(), |n| n as usize),
        count(interp, "mcp.search-tasks").map_or(search.max_tasks(), |n| n as usize),
    );
    let eval = settings.mcp_eval;
    settings.mcp_eval = EvalLimits::new(
        count(interp, "mcp.eval-commands").unwrap_or(eval.commands()),
        count(interp, "mcp.eval-ms").map_or(eval.time(), Duration::from_millis),
    );
}

/// The value of `var` when it is set to a non-negative integer.
fn count(interp: &Interpreter, var: &str) -> Option<u64> {
    let val = interp.get_var(var)?;
    match val.as_int().ok().and_then(|n| u64::try_from(n).ok()) {
        Some(n) => Some(n),
        None => {
            log::warn!(
                "config: {var} must be a non-negative integer, got '{}'; using the default",
                val.as_str()
            );
            None
        }
    }
}

#[cfg(test)]
#[path = "config_limits_tests.rs"]
mod tests;
