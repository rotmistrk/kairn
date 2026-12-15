//! The command line of a restored Kiro tab.

use crate::kiro_settings::KiroLaunchSettings;

use super::kiro_session_state::KiroSessionState;

/// argv for restored tab number `index`: the base command, the arguments that
/// make it resume its conversation, and `--agent=` (the tab's own agent, else kairn).
pub fn kiro_restore_argv(kiro: &KiroLaunchSettings, index: usize, session: &KiroSessionState) -> Vec<String> {
    let mut argv: Vec<String> = kiro.cmd().to_vec();
    argv.extend(kiro.restore_args(index, session.session_id()));
    if !argv.iter().any(|a| a.starts_with("--agent")) {
        argv.push(format!("--agent={}", session.agent().unwrap_or("kairn")));
    }
    argv
}

#[cfg(test)]
#[path = "kiro_restore_argv_tests.rs"]
mod tests;
