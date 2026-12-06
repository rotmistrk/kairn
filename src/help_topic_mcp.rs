//! Help topic: the MCP server, its tools (listed from their definitions)
//! and the permission each gets.

use crate::mcp::permissions::is_write_tool;
use crate::mcp::tools_defs::tool_definitions;

const INTRO: &str = "\
─── MCP Server ─────────────────────────────────
  kairn exposes its state and actions to Kiro AI (and other MCP
  clients) via JSON-RPC over a Unix socket: $KAIRN_MCP_SOCKET.

─── Permissions ────────────────────────────────
  Reading tools run; writing tools (marked w) ask you first in the
  status bar (y/n). Change it in a config file:
    mcp-permission <tool> allow|confirm|deny
    mcp-permission *write allow     ;# every writing tool
    mcp-permission *read confirm    ;# every reading tool

─── Tools ───────────────────────────────
";

pub(crate) fn help_mcp() -> String {
    let mut s = String::from(INTRO);
    if let Some(tools) = tool_definitions().as_array() {
        for tool in tools {
            let name = tool.get("name").and_then(|n| n.as_str()).unwrap_or("?");
            let what = tool.get("description").and_then(|d| d.as_str()).unwrap_or("");
            let mark = if is_write_tool(name) {
                "w"
            } else {
                " "
            };
            s.push_str(&format!("  {mark} {name:<20} {what}\n"));
        }
    }
    s.push_str(
        "
  eval_tcl runs any Tcl command (:help tcl), so every kairn command is
  available to an agent.

See also:
  → :help tcl         Tcl scripting (eval_tcl)
  → :help commands    All M-x commands
  → :help             Back to overview
",
    );
    s
}
