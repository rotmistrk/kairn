//! `:scan ...` — the Tcl `scan` command, with each output line its own message.

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::handler::AppState;

pub(crate) fn cmd_scan(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let arg = if arg.trim().is_empty() {
        "show"
    } else {
        arg
    };
    let messages: Vec<Message> = match state.scripting_mut().script_mut().eval(&format!("scan {arg}")) {
        Ok(text) => text.lines().map(|l| Message::info("scan", l.to_string())).collect(),
        Err(e) => vec![Message::warn("scan", e)],
    };
    for m in messages {
        ctx.sink()
            .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(m)));
    }
}
