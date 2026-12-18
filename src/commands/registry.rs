//! Names and help of the kairn commands. A registered name is an action of
//! the `global` binding class (`keymap bind global F1 help`).

use txv_core::command_registry::{register, CommandMeta};
use txv_core::event::CommandId;
use txv_core::prelude::CM_REPAINT;

use super::*;

/// (id, name, label, help).
const APP_COMMANDS: &[(CommandId, &str, &str, &str)] = &[
    (CM_SHOW_HELP, "help", "Help", "Show the help window"),
    (CM_SHOW_MESSAGES, "messages", "Messages", "Show the messages window"),
    (CM_APP_QUIT, "quit", "Quit", "Exit the application"),
    (
        CM_SUSPEND,
        "suspend",
        "Suspend",
        "Suspend kairn to the shell (fg resumes)",
    ),
    (CM_DIFF, "diff", "Diff", "Show the changes of the current file"),
    (CM_REPAINT, "repaint", "Repaint", "Redraw the whole screen"),
    (
        CM_TERMINAL_SCROLL,
        "scroll",
        "Scroll mode",
        "Terminal tab: scroll mode on or off",
    ),
    (
        CM_PEEK,
        "peek",
        "Peek",
        "Show the terminal under kairn until a key is pressed",
    ),
    (
        CM_COMMAND_MODE,
        "command-mode",
        "Command line",
        "Open the M-x command line",
    ),
    (CM_FIND_FILE, "find-file", "Find file", "Open a file by fuzzy name"),
    (
        CM_DIAGRAM_FLIP,
        "diagram-flip",
        "Diagram",
        "Open the diagram under the cursor as text, or draw it again",
    ),
    (
        CM_FIND_SYMBOL,
        "find-symbol",
        "Find symbol",
        "Go to a symbol by fuzzy name",
    ),
];

/// Register kairn-specific commands with the command registry.
/// Called once at startup (after txv's register_commands).
pub fn register_commands() {
    for (id, name, label, help) in APP_COMMANDS {
        register(*id, CommandMeta::new(*name, *label, *help));
    }
}
