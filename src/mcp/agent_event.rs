//! The `kairn/agent_event` JSON-RPC method: not an MCP tool, so the model never
//! sees it and the tool permission table does not apply.

use serde_json::Value;

use super::commands::{McpAction, McpCommandQueue};
use super::server::jsonrpc_error;
use super::server::jsonrpc_result;

fn text<'a>(params: Option<&'a Value>, key: &str) -> &'a str {
    params.and_then(|p| p.get(key)).and_then(Value::as_str).unwrap_or("")
}

/// Answer one `kairn/agent_event` request.
pub(super) fn agent_event_response(id: &Value, params: Option<&Value>, queue: Option<&McpCommandQueue>) -> Value {
    let tab = text(params, "tab");
    let session_id = text(params, "session_id");
    if tab.is_empty() || session_id.is_empty() {
        return jsonrpc_error(Some(id), -32602, "tab and session_id are required");
    }
    let Some(queue) = queue else {
        return jsonrpc_error(Some(id), -32000, "no command queue");
    };
    let action = McpAction::AgentEvent {
        tab: tab.to_string(),
        session_id: session_id.to_string(),
        event: text(params, "event").to_string(),
        detail: text(params, "detail").to_string(),
    };
    match queue.send(action) {
        Ok(result) => jsonrpc_result(id, &result),
        Err(e) => jsonrpc_error(Some(id), -32000, &e),
    }
}
