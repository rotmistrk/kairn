//! Settings for launching Claude Code sessions.

/// How `M-x claude` starts Claude Code (`claude.cmd`, `claude.sop`).
#[derive(Debug, Clone)]
pub struct ClaudeSettings {
    /// Base command as argv (default `["claude"]`).
    pub(crate) cmd: Vec<String>,
    /// Give Claude the kairn agent SOP as an appended system prompt (`claude.sop`).
    pub(crate) sop: bool,
}

impl ClaudeSettings {
    pub fn cmd(&self) -> &[String] {
        &self.cmd
    }

    pub fn set_cmd(&mut self, cmd: Vec<String>) {
        self.cmd = cmd;
    }

    pub fn sop(&self) -> bool {
        self.sop
    }

    pub fn set_sop(&mut self, on: bool) {
        self.sop = on;
    }
}

impl Default for ClaudeSettings {
    fn default() -> Self {
        Self {
            cmd: vec!["claude".to_string()],
            sop: true,
        }
    }
}
