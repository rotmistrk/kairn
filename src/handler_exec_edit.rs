//! Edit/action handler functions for M-x dispatch.

use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::commands::*;
use crate::desktop::{focus_tab, next_tab_label, tab_key, SlotId};
use crate::handler::{downcast_desktop, AppState};
use crate::handler_evict::try_insert_tab;
use crate::handler_git_base::base_change_for;
use crate::handler_log::open_git_log;
use crate::handler_lsp_cmd::handle_lsp_command as handle_lsp_cmd;
use crate::handler_open::{handle_edit_file, open_as_csv, toggle_view_mode};
use crate::handler_save::request_save_focused;
use crate::handler_write_to::write_to_if_named;
use crate::lsp::config_commands::format_lsp_status;
use crate::root_paths::RootPaths;
use crate::scripting::hooks::HookEvent;
use crate::term_settings::TermSettings;
use crate::views::help::HelpView;
use crate::views::problems::ProblemsView;
use crate::views::terminal::new_shell_terminal_with_config;
use txv_widgets::TabLabel;

pub(crate) fn cmd_blame(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_BLAME, None);
}

pub(crate) fn cmd_build(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_BUILD, None);
}

pub(crate) fn cmd_close(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TAB_CLOSE, None);
}

pub(crate) fn cmd_code_action(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_CODE_ACTION, None);
}

pub(crate) fn cmd_diff(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    ctx.sink().push_command(CM_DIFF, Some(Box::new(arg.to_string())));
}

pub(crate) fn cmd_edit(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let sink = ctx.sink().clone();
    handle_edit_file(ctx.desktop_mut(), &sink, state, arg);
}

pub(crate) fn cmd_git_commit(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    ctx.sink().push_command(CM_GIT_COMMIT, Some(Box::new(arg.to_string())));
}

/// `:git-base [repo] <commit>`; with no argument, clears every baseline.
pub(crate) fn cmd_git_base(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let words: Vec<&str> = arg.split_whitespace().collect();
    let (repo, commit) = match words.as_slice() {
        [] => (None, None),
        [commit] => (None, Some(*commit)),
        [repo, commit, ..] => (Some(*repo), Some(*commit)),
    };
    match base_change_for(state, repo, commit) {
        Ok(change) => ctx.sink().push_command(CM_GIT_SET_BASE, Some(Box::new(change))),
        Err(e) => push_status(ctx, Message::warn("git", e)),
    }
}

pub(crate) fn cmd_git_stage(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    ctx.sink().push_command(CM_GIT_STAGE, Some(Box::new(arg.to_string())));
}

pub(crate) fn cmd_git_unstage(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    ctx.sink().push_command(CM_GIT_UNSTAGE, Some(Box::new(arg.to_string())));
}

pub(crate) fn cmd_git_untrack(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    ctx.sink().push_command(CM_GIT_UNTRACK, Some(Box::new(arg.to_string())));
}

pub(crate) fn cmd_replace(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    use crate::handler_replace;
    handler_replace::cmd_replace(ctx, state, arg);
}

pub(crate) fn cmd_help(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let topic = arg.trim();
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        if topic.is_empty() && focus_tab(desktop, SlotId::Center, &TabLabel::new("Help")) {
            return;
        }
        let help = HelpView::new(topic, state.bindings().clone());
        try_insert_tab(desktop, state, &sink, SlotId::Center, "Help".into(), Box::new(help));
    }
}

pub(crate) fn cmd_log(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    open_git_log(ctx, state, arg);
}

pub(crate) fn cmd_lsp(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let msg = handle_lsp_cmd(arg, state);
    push_status(ctx, Message::info("lsp", msg));
}

pub(crate) fn cmd_lsp_rename(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    ctx.sink().push_command(CM_LSP_RENAME, Some(Box::new(arg.to_string())));
}

pub(crate) fn cmd_lsp_status(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let status = format_lsp_status(state.lsp_sub().registry());
    ctx.sink().push_command(CM_SHELL_OUTPUT, Some(Box::new(status)));
}

pub(crate) fn cmd_messages(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_SHOW_MESSAGES, None);
}

pub(crate) fn cmd_clipboard(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let sink = ctx.sink().clone();
    use crate::desktop::SlotId;
    use crate::handler::downcast_desktop;
    use crate::handler_evict::try_insert_tab;
    use crate::views::clipboard_viewer::ClipboardViewer;
    if let Some(d) = downcast_desktop(ctx.desktop_mut()) {
        let view = ClipboardViewer::new(state.editor().clipboard().clone(), state.bindings().clone());
        try_insert_tab(d, state, &sink, SlotId::Tools, "Clipboard".into(), Box::new(view));
        d.focus_panel(SlotId::Tools as usize);
    }
}

pub(crate) fn cmd_problems(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        if !focus_tab(desktop, SlotId::Tools, &TabLabel::new("Problems")) {
            let problems = ProblemsView::new(state.root_dir(), state.bindings().clone())
                .with_roots(RootPaths::from_roots(state.roots()));
            try_insert_tab(
                desktop,
                state,
                &sink,
                SlotId::Tools,
                "Problems".into(),
                Box::new(problems),
            );
        }
        desktop.set_hidden(SlotId::Tools as usize, false);
        desktop.focus_panel(SlotId::Tools as usize);
    }
}

pub(crate) fn cmd_next_error(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_NEXT_ERROR, None);
}

pub(crate) fn cmd_noblame(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_NOBLAME, None);
}

pub(crate) fn cmd_paste(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    if let Ok(mut ring) = state.editor().clipboard().lock() {
        if let Some(text) = ring.paste() {
            let fired = HookFire::new(HookEvent::Paste, text.clone());
            ctx.sink().push_command(CM_CLIPBOARD_PASTE, Some(Box::new(text)));
            // After the paste: `hook add paste` scripts see the pasted text.
            ctx.sink().push_command(CM_HOOK_EVENT, Some(Box::new(fired)));
        }
    }
}

pub(crate) fn cmd_prev_error(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_PREV_ERROR, None);
}

pub(crate) fn cmd_quit(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_APP_QUIT, None);
}

pub(crate) fn cmd_run(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_RUN, None);
}

pub(crate) fn cmd_save(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    if write_to_if_named(ctx, state, arg, false) {
        return;
    }
    // The pre-save hooks, the write and the file-save hooks: handler_save.
    request_save_focused(ctx);
}

/// `:w! FILE` on a CSV table replaces FILE; anything else is a plain save.
pub(crate) fn cmd_save_force(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    if write_to_if_named(ctx, state, arg, true) {
        return;
    }
    cmd_save(ctx, state, "");
}

pub(crate) fn cmd_shell(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        let name = next_tab_label(desktop, SlotId::Tools, "Shell");
        let term = new_shell_terminal_with_config(&TermSettings::shell(state.settings(), state.bindings()));
        let shown = tab_key(&name);
        try_insert_tab(desktop, state, &sink, SlotId::Tools, name, term);
        sink.push_command(
            txv_widgets::CM_STATUS_MESSAGE,
            Some(Box::new(Message::info("shell", format!("Started: {shown}")))),
        );
    }
}

pub(crate) fn cmd_split(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    let req = SplitRequest {
        vertical: false,
        file: if arg.is_empty() {
            None
        } else {
            Some(arg.to_string())
        },
    };
    ctx.sink().push_command(CM_SPLIT, Some(Box::new(req)));
}

pub(crate) fn cmd_structured(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let sink = ctx.sink().clone();
    toggle_view_mode(ctx.desktop_mut(), &sink, state, true);
}

pub(crate) fn cmd_tab(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let sink = ctx.sink().clone();
    open_as_csv(ctx.desktop_mut(), &sink, state);
}

pub(crate) fn cmd_test(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TEST, None);
}

pub(crate) fn cmd_test_at_cursor(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TEST_AT_CURSOR, None);
}

pub(crate) fn cmd_test_file(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TEST_FILE, None);
}

pub(crate) fn cmd_text(ctx: &mut CommandContext, state: &mut AppState, _arg: &str) {
    let sink = ctx.sink().clone();
    toggle_view_mode(ctx.desktop_mut(), &sink, state, false);
}

pub(crate) fn push_status(ctx: &mut CommandContext, msg: Message) {
    ctx.sink()
        .push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}
