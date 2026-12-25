//! M-x command dispatch — handles CM_EXECUTE_COMMAND via dispatch table.

use txv_core::program::CommandContext;

use crate::handler::AppState;

/// A dispatch table entry. The table IS the command list.
pub struct ExecEntry {
    /// Command names (first is canonical, rest are aliases).
    pub(crate) names: &'static [&'static str],
    /// Brief description for help system.
    pub(crate) description: &'static str,
    /// If true, the command requires a non-empty argument.
    pub(crate) requires_arg: bool,
    /// Handler function: receives context, state, and the argument string.
    pub(crate) handler: fn(&mut CommandContext, &mut AppState, &str),
}

/// The dispatch table — single source of truth for M-x commands.
impl ExecEntry {
    /// Command names (first is canonical, rest are aliases).
    pub fn names(&self) -> &'static [&'static str] {
        self.names
    }
}

/// The completer iterates this directly. No separate list to maintain.
pub fn dispatch_table() -> impl Iterator<Item = &'static ExecEntry> {
    crate::handler_exec_table1::TABLE_PART1
        .iter()
        .chain(crate::handler_exec_table2::TABLE_PART2.iter())
        .chain(crate::handler_exec_table_terminal::TABLE_TERMINAL.iter())
        .chain(crate::handler_exec_table_md::TABLE_MD.iter())
}

/// Handle the M-x command dispatch.
pub fn handle_execute_command(ctx: &mut CommandContext, state: &mut AppState) {
    let text = {
        let Some(boxed) = ctx.data().as_ref() else {
            return;
        };
        let Some(t) = boxed.downcast_ref::<String>() else {
            return;
        };
        t.clone()
    };
    log::debug!("execute_command: {:?}", text);

    let trimmed = text.trim().strip_prefix(':').unwrap_or(text.trim());
    let parts: Vec<&str> = trimmed.splitn(2, ' ').collect();
    let cmd = parts.first().copied().unwrap_or("");
    let arg = parts.get(1).copied().unwrap_or("").to_string();

    for entry in dispatch_table() {
        if entry.names.contains(&cmd) {
            if entry.requires_arg && arg.is_empty() {
                return;
            }
            (entry.handler)(ctx, state, &arg);
            return;
        }
    }

    execute_as_tcl(ctx, state, trimmed);
}

/// Run a Tcl script (`CM_EVAL_TCL`, a `keymap bind -tcl` target).
pub fn handle_eval_tcl(ctx: &mut CommandContext, state: &mut AppState) {
    let script = ctx.data().as_ref().and_then(|d| d.downcast_ref::<String>()).cloned();
    match script {
        Some(script) => execute_as_tcl(ctx, state, &script),
        None => log::error!("CM_EVAL_TCL without a script"),
    }
}

fn execute_as_tcl(ctx: &mut CommandContext, state: &mut AppState, text: &str) {
    if is_bare_word(text) && !state.scripting_mut().script_mut().has_command(text) {
        let msg = txv_core::message::Message::error("cmd", format!("Unknown command: {text}"));
        ctx.sink()
            .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
    } else {
        match state.scripting_mut().script_mut().eval(text) {
            Ok(result) => {
                crate::completer::refresh_commands(state.scripting().command_list(), state.scripting().script());
                let cmds = state.scripting_mut().script_mut().drain_commands();
                crate::handler_script::dispatch_script_commands(cmds, ctx, state);
                if !result.is_empty() {
                    let msg = txv_core::message::Message::info("tcl", result);
                    ctx.sink()
                        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
                }
            }
            Err(e) => {
                let msg = txv_core::message::Message::error("tcl", e);
                ctx.sink()
                    .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
            }
        }
    }
}

/// A bare word is a single token with no Tcl syntax (no spaces, brackets, braces, quotes).
fn is_bare_word(s: &str) -> bool {
    !s.is_empty() && !s.contains(|c: char| c.is_whitespace() || "[]{}\"$;".contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::CM_EXECUTE_COMMAND;

    /// Verify every entry in the dispatch table is actually callable
    /// (not producing "Unknown command").
    #[test]
    fn dispatch_table_all_recognized() {
        let dir = std::env::temp_dir();
        let (mut program, sink, mut state) = setup_test_program(&dir);

        for entry in dispatch_table() {
            for &name in entry.names {
                verify_entry_recognized(name, entry, &mut program, &sink, &mut state);
            }
        }
    }

    fn setup_test_program(
        dir: &std::path::Path,
    ) -> (txv_core::program::Program, txv_core::prelude::EventSink, AppState) {
        let state = crate::handler::AppState::with_settings(dir.to_path_buf(), crate::settings::AppSettings::default());
        let desktop = crate::build_desktop::build_workspace(dir, state.bindings());
        let status = crate::status::build_status_bar(
            Box::new(crate::completer::AppCompleter::new(
                dir.to_path_buf(),
                crate::completer::new_command_list(),
            )),
            0,
            dir.to_path_buf(),
            crate::scan::limits::ScanLimits::default(),
            state.bindings(),
            txv_core::clipboard_ring::new_clipboard(50),
            txv_core::shared_history::SharedHistory::new(100),
        );
        let program = txv_core::program::Program::new(Box::new(status), Box::new(desktop));
        let sink = program.sink().clone();
        (program, sink, state)
    }

    fn verify_entry_recognized(
        name: &str,
        entry: &ExecEntry,
        program: &mut txv_core::program::Program,
        sink: &txv_core::prelude::EventSink,
        state: &mut AppState,
    ) {
        let text = if entry.requires_arg {
            format!("{name} test_arg")
        } else {
            name.to_string()
        };
        sink.push_command(CM_EXECUTE_COMMAND, Some(Box::new(text)));
        program.run_cycles(
            &mut txv_core::prelude::MockBackend::new(80, 24),
            &mut |ctx| {
                if ctx.command() == CM_EXECUTE_COMMAND {
                    handle_execute_command(ctx, state);
                }
            },
            1,
        );

        let events = sink.drain();
        let produced_unknown = events.iter().any(|ev| {
            if let txv_core::event::Event::Command { id, data, .. } = ev {
                if *id == txv_widgets::CM_STATUS_MESSAGE {
                    if let Some(msg) = data
                        .as_ref()
                        .and_then(|d| d.downcast_ref::<txv_core::message::Message>())
                    {
                        return msg.text().contains("Unknown command");
                    }
                }
            }
            false
        });
        assert!(
            !produced_unknown,
            "Dispatch table entry '{name}' produced 'Unknown command'. Bug in lookup logic."
        );
    }

    #[test]
    fn colon_prefix_stripped_from_command() {
        let dir = std::env::temp_dir();
        let (mut program, sink, mut state) = setup_test_program(&dir);

        // ":help" should dispatch the same as "help" (no "Unknown command")
        sink.push_command(CM_EXECUTE_COMMAND, Some(Box::new(":help".to_string())));
        program.run_cycles(
            &mut txv_core::prelude::MockBackend::new(80, 24),
            &mut |ctx| {
                if ctx.command() == CM_EXECUTE_COMMAND {
                    handle_execute_command(ctx, &mut state);
                }
            },
            1,
        );

        let events = sink.drain();
        let produced_unknown = events.iter().any(|ev| {
            if let txv_core::event::Event::Command { data, .. } = ev {
                if let Some(msg) = data
                    .as_ref()
                    .and_then(|d| d.downcast_ref::<txv_core::message::Message>())
                {
                    return msg.text().contains("Unknown command");
                }
            }
            false
        });
        assert!(!produced_unknown, "':help' should be recognized after stripping colon");
    }

    /// No command may wait inside the dispatch: `peek` (which waits for a
    /// key on the terminal) only queues CM_PEEK. Run in a real terminal, a
    /// blocking `peek` made dispatch_table_all_recognized hang.
    #[test]
    fn peek_queues_the_peek_command_instead_of_waiting() {
        let dir = std::env::temp_dir();
        let (mut program, sink, mut state) = setup_test_program(&dir);
        sink.push_command(CM_EXECUTE_COMMAND, Some(Box::new("peek".to_string())));
        let mut peeked = false;
        program.run_cycles(
            &mut txv_core::prelude::MockBackend::new(80, 24),
            &mut |ctx| match ctx.command() {
                CM_EXECUTE_COMMAND => handle_execute_command(ctx, &mut state),
                crate::commands::CM_PEEK => peeked = true,
                _ => {}
            },
            2,
        );
        assert!(peeked, "peek queued CM_PEEK");
    }
}
