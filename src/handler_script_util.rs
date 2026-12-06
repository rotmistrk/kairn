//! Script utility functions: hook firing, slot lookup, LSP command dispatch.

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_widgets::CM_STATUS_MESSAGE;

use crate::app_state::AppState;
use crate::desktop::SlotId;
use crate::handler_lsp_cmd::handle_lsp_command as lsp_handle;
use crate::handler_script::dispatch_script_commands;
use crate::scripting::hooks::HookEvent;
use crate::scripting::ScriptCommand;

/// Slot name to SlotId conversion.
pub fn slot_from_name(name: &str) -> Option<SlotId> {
    match name {
        "left" => Some(SlotId::Left),
        "center" => Some(SlotId::Center),
        "right" => Some(SlotId::Tools),
        _ => None,
    }
}

/// Fire hooks for an event, eval resulting scripts, and dispatch their commands.
/// A script that fails is reported (status bar and messages), not dropped.
pub fn fire_hooks_for_event(state: &mut AppState, event: &HookEvent, context: &str, ctx: &mut CommandContext) {
    let scripts = if let Ok(reg) = state.scripting_mut().script_mut().hook_registry().lock() {
        reg.fire(event, context)
    } else {
        log::error!("hook registry lock poisoned; {} hooks not run", event.as_str());
        return;
    };
    run_hook_scripts(state, event, scripts, ctx);
}

/// Run hook bodies of `event`, dispatching what they do; a failing one is
/// reported (status bar and messages).
pub fn run_hook_scripts(state: &mut AppState, event: &HookEvent, scripts: Vec<String>, ctx: &mut CommandContext) {
    for script in scripts {
        match state.scripting_mut().script_mut().eval(&script) {
            Ok(_) => {
                let cmds = state.scripting_mut().script_mut().drain_commands();
                dispatch_script_commands(cmds, ctx, state);
            }
            Err(e) => {
                let msg = Message::error("hook", format!("{} hook: {e}", event.as_str()));
                ctx.sink().push_command(CM_STATUS_MESSAGE, Some(Box::new(msg)));
            }
        }
    }
}

pub fn lsp_cmd(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let msg = lsp_handle(arg, state);
    ctx.sink()
        .push_command(CM_STATUS_MESSAGE, Some(Box::new(Message::info("lsp", msg))));
}

/// Fire lsp-start hook for a language. Runs synchronously (no CommandContext needed).
pub fn fire_lsp_start_hook(state: &mut AppState, language_id: &str) {
    let scripts = if let Ok(reg) = state.scripting_mut().script_mut().hook_registry().lock() {
        reg.fire(&HookEvent::LspStart, language_id)
    } else {
        return;
    };
    for script in scripts {
        if let Err(e) = state.scripting_mut().script_mut().eval(&script) {
            log::warn!("lsp-start hook ({language_id}): {e}");
        }
        let cmds = state.scripting_mut().script_mut().drain_commands();
        apply_lsp_env_commands(cmds, state, language_id);
    }
}

fn apply_lsp_env_commands(cmds: Vec<ScriptCommand>, state: &mut AppState, language_id: &str) {
    for cmd in cmds {
        let ScriptCommand::LspEnv { pattern, key, value } = cmd else {
            continue;
        };
        if glob_match(&pattern, language_id) {
            state.lsp_sub_mut().registry_mut().set_env(language_id, key, value);
        }
    }
}

fn glob_match(pattern: &str, text: &str) -> bool {
    pattern == "*" || pattern == text
}
