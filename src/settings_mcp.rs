//! The MCP settings of [`AppSettings`]: how `search_project` waits and pages,
//! and the limits of scripts agents send to `eval_tcl`.

use crate::scripting::eval_limits::EvalLimits;
use crate::settings::{AppSettings, McpSearchSettings};

impl AppSettings {
    pub fn mcp_search(&self) -> McpSearchSettings {
        self.mcp_search
    }
    pub fn set_mcp_search(&mut self, v: McpSearchSettings) {
        self.mcp_search = v;
    }
    /// Limits of a script an agent runs with MCP `eval_tcl`.
    pub fn mcp_eval(&self) -> EvalLimits {
        self.mcp_eval
    }
    pub fn set_mcp_eval(&mut self, v: EvalLimits) {
        self.mcp_eval = v;
    }
}
