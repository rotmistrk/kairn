//! Navigation/layout handler functions for M-x dispatch.

use txv_core::message::Message;
use txv_core::prelude::EventSink;

use crate::agent_kind::AgentKind;
use crate::kiro_name::sanitize_name;
use crate::kiro_registry::Renamed;
use txv_core::program::CommandContext;
use txv_widgets::tiled_workspace::commands::{
    CM_TW_CYCLE_SUBPANEL, CM_TW_FOCUS_DOWN, CM_TW_FOCUS_LEFT, CM_TW_FOCUS_RIGHT, CM_TW_FOCUS_UP, CM_TW_GROW_H,
    CM_TW_GROW_SUBPANEL, CM_TW_GROW_V, CM_TW_LAYOUT_CYCLE, CM_TW_LAYOUT_SET, CM_TW_MOVE_TAB_SUBPANEL, CM_TW_SHRINK_H,
    CM_TW_SHRINK_SUBPANEL, CM_TW_SHRINK_V, CM_TW_TAB_NEXT, CM_TW_TAB_PREV, CM_TW_TOGGLE_TOOLS, CM_TW_TOGGLE_TREE,
    CM_TW_ZOOM,
};
use txv_widgets::tiled_workspace::types::LayoutMode;

use crate::handler::{downcast_desktop, AppState};

pub(crate) fn cmd_cycle_subpanel(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_CYCLE_SUBPANEL, None);
}

pub(crate) fn cmd_focus_down(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_FOCUS_DOWN, None);
}

pub(crate) fn cmd_focus_left(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_FOCUS_LEFT, None);
}

pub(crate) fn cmd_focus_right(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_FOCUS_RIGHT, None);
}

pub(crate) fn cmd_focus_up(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_FOCUS_UP, None);
}

pub(crate) fn cmd_grow(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_GROW_H, None);
}

pub(crate) fn cmd_grow_subpanel(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_GROW_SUBPANEL, None);
}

pub(crate) fn cmd_grow_v(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_GROW_V, None);
}

pub(crate) fn cmd_layout(ctx: &mut CommandContext, _state: &mut AppState, arg: &str) {
    if arg.is_empty() {
        ctx.sink().push_command(CM_TW_LAYOUT_CYCLE, None);
        return;
    }
    let mode = parse_layout_mode(arg);
    if let Some(m) = mode {
        ctx.sink().push_command(CM_TW_LAYOUT_SET, Some(Box::new(m)));
    } else {
        ctx.sink().push_command(CM_TW_LAYOUT_CYCLE, None);
    }
}

fn parse_layout_mode(arg: &str) -> Option<LayoutMode> {
    let s = arg.trim().to_lowercase();
    if "auto".starts_with(&s) {
        Some(LayoutMode::Auto)
    } else if "wide".starts_with(&s) {
        Some(LayoutMode::Wide)
    } else if "tall".starts_with(&s) || "narrow".starts_with(&s) {
        Some(LayoutMode::Narrow)
    } else {
        None
    }
}

pub(crate) fn cmd_move_tab(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_MOVE_TAB_SUBPANEL, None);
}

pub(crate) fn cmd_shrink(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_SHRINK_H, None);
}

pub(crate) fn cmd_shrink_subpanel(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_SHRINK_SUBPANEL, None);
}

pub(crate) fn cmd_shrink_v(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_SHRINK_V, None);
}

pub(crate) fn cmd_tab_next(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_TAB_NEXT, None);
}

pub(crate) fn cmd_tab_prev(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_TAB_PREV, None);
}

pub(crate) fn cmd_toggle_tools(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_TOGGLE_TOOLS, None);
}

pub(crate) fn cmd_toggle_tree(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_TOGGLE_TREE, None);
}

pub(crate) fn cmd_zoom(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    ctx.sink().push_command(CM_TW_ZOOM, None);
}

pub(crate) fn cmd_tab_rename(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let slot = desktop.focused_panel();
    let old_title = desktop.panel(slot).and_then(|p| p.active_title().map(String::from));
    let kind = old_title
        .as_deref()
        .and_then(AgentKind::of_title)
        .filter(|k| state.registry(*k).contains(old_title.as_deref().unwrap_or("")));
    let new_part = if let Some(kind) = kind {
        match rename_agent(state, &sink, kind, old_title.as_deref().unwrap_or(""), arg) {
            Some(name) => name,
            None => return,
        }
    } else {
        arg.to_string()
    };
    if let Some(panel) = desktop.panel_mut(slot) {
        panel.rename_user_part(&new_part);
    }
}

/// Rename an agent tab's entry first: the name is cleaned up and must not be
/// open already. Returns the name to put in the title, `None` to stop.
fn rename_agent(state: &mut AppState, sink: &EventSink, kind: AgentKind, old_title: &str, arg: &str) -> Option<String> {
    let name = match sanitize_name(arg) {
        Ok(name) => name,
        Err(e) => {
            push_status(sink, Message::error("rename", e));
            return None;
        }
    };
    let new_title = state.registry(kind).title_of_name(name.as_str());
    match state.registry_mut(kind).rename(old_title, &new_title) {
        Err(e) => {
            push_status(sink, Message::error("rename", e));
            return None;
        }
        Ok(Renamed::ReplacedClosed) => {
            push_status(
                sink,
                Message::info("rename", format!("{new_title} replaces a closed tab of that name")),
            );
        }
        Ok(_) if name.changed() => push_status(sink, Message::info("rename", format!("tab name: {}", name.as_str()))),
        Ok(_) => {}
    }
    Some(name.into_name())
}

fn push_status(sink: &EventSink, message: Message) {
    sink.push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(message)));
}

/// Handle Ctrl+P / Ctrl+T submit — parse "path" or "path:line text" and open.
pub(crate) fn handle_file_finder_open(ctx: &mut CommandContext, state: &mut AppState) {
    use crate::commands::{OpenFileRequest, CM_OPEN_FILE_FOCUS};
    use std::path::Path;

    let Some(boxed) = ctx.data().as_ref() else {
        return;
    };
    let Some(text) = boxed.downcast_ref::<String>() else {
        return;
    };
    let primary = state
        .roots()
        .paths()
        .into_iter()
        .next()
        .unwrap_or(Path::new("."))
        .to_path_buf();
    let trimmed = text.trim();
    let (rel_path, line) = if let Some((p, rest)) = trimmed.split_once(':') {
        let ln = rest.split_once(' ').map(|(n, _)| n).unwrap_or(rest);
        (p, ln.parse::<u32>().ok())
    } else {
        (trimmed, None)
    };
    let path = primary.join(rel_path);
    if path.is_file() {
        let req = if let Some(ln) = line {
            OpenFileRequest::at(path, ln.saturating_sub(1), 0)
        } else {
            OpenFileRequest::new(path)
        };
        ctx.sink().push_command(CM_OPEN_FILE_FOCUS, Some(Box::new(req)));
    }
}
