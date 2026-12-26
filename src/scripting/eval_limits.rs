//! EvalLimits — how much a script an agent sends (MCP `eval_tcl`) may do:
//! commands run and wall time (settings `mcp.eval-commands`, `mcp.eval-ms`).
//! A script past a limit fails; kairn keeps running.

use std::time::Duration;

/// The most commands and the longest time one limited script may take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EvalLimits {
    commands: u64,
    time: Duration,
}

impl EvalLimits {
    /// Both at least 1 (a limit of zero would refuse every script).
    pub fn new(commands: u64, time: Duration) -> Self {
        Self {
            commands: commands.max(1),
            time: time.max(Duration::from_millis(1)),
        }
    }

    pub fn commands(&self) -> u64 {
        self.commands
    }

    pub fn time(&self) -> Duration {
        self.time
    }
}

impl Default for EvalLimits {
    /// A million commands, two seconds: far more than any real tool call
    /// needs, far less than a frozen editor.
    fn default() -> Self {
        Self::new(1_000_000, Duration::from_secs(2))
    }
}
