//! M-x commands for terminal tabs.

use crate::handler_exec::ExecEntry;

pub static TABLE_TERMINAL: &[ExecEntry] = &[
    ExecEntry {
        names: &["scroll"],
        description: "Scroll mode on/off in the terminal tab (keys.scroll, default Ctrl-Shift-Up)",
        requires_arg: false,
        handler: crate::handler_terminal_scroll::cmd_scroll,
    },
    ExecEntry {
        names: &["peek"],
        description: "Show the terminal under kairn until a key is pressed",
        requires_arg: false,
        handler: crate::handler_terminal_scroll::cmd_peek,
    },
    ExecEntry {
        names: &["shell"],
        description: "Open new shell tab",
        requires_arg: false,
        handler: crate::handler_exec_edit::cmd_shell,
    },
];
