//! Handler for :replace / :sed command — project-wide search and replace.
//!
//! The search runs in the background like `:grep`; the view shows matches as
//! they arrive and owns the search.

use regex::Regex;
use txv_core::message::Message;
use txv_core::program::CommandContext;

use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_evict::try_insert_tab;
use crate::handler_exec_edit::push_status;
use crate::handler_grep::start_search;
use crate::root_paths::RootPaths;
use crate::views::search_replace::SearchReplaceView;
use txv_widgets::TabLabel;

pub(crate) fn cmd_replace(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let Some((pattern, replacement)) = parse_replace_arg(arg) else {
        push_status(ctx, Message::warn("replace", "Usage: :replace /pattern/replacement/"));
        return;
    };
    // One regex for finding and replacing, so every listed line is changed.
    let started = Regex::new(&pattern)
        .map_err(|e| format!("Invalid regex: {e}"))
        .and_then(|re| start_search(state, re.clone()).map(|task| (re, task)));
    let (re, task) = match started {
        Ok(v) => v,
        Err(e) => {
            push_status(ctx, Message::warn("replace", e));
            return;
        }
    };
    let view = SearchReplaceView::new(
        &pattern,
        re,
        &replacement,
        RootPaths::from_roots(state.roots()),
        task,
        state.bindings().clone(),
    );
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        let label = TabLabel::named("replace", pattern);
        try_insert_tab(desktop, state, &sink, SlotId::Tools, label, Box::new(view));
        desktop.focus_panel(SlotId::Tools as usize);
    }
}

fn parse_replace_arg(arg: &str) -> Option<(String, String)> {
    let arg = arg.trim();
    if let Some(rest) = arg.strip_prefix('/') {
        let sep = rest.find('/')?;
        let pattern = rest[..sep].to_string();
        let after = &rest[sep + 1..];
        let replacement = after.trim_end_matches('/').to_string();
        Some((pattern, replacement))
    } else {
        let mut parts = arg.splitn(2, ' ');
        let next = parts.next()?;
        let pattern = next.to_string();
        let replacement = parts.next().unwrap_or("").to_string();
        if pattern.is_empty() {
            None
        } else {
            Some((pattern, replacement))
        }
    }
}
