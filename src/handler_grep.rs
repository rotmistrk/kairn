//! Starting searches. `:grep`, the Tcl `grep` command and `:replace` all
//! start their search here, over every workspace root.

use std::path::PathBuf;

use regex::Regex;
use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_core::run::Waker;

use crate::desktop::SlotId;
use crate::grep::{grep_regex, parse_pattern};
use crate::handler::{downcast_desktop, AppState};
use crate::handler_evict::try_insert_tab;
use crate::handler_exec_edit::push_status;
use crate::root_paths::RootPaths;
use crate::slots::tab_key;
use crate::task_handle::TaskHandle;
use crate::task_progress::TaskKind;
use crate::views::results::ResultsView;
use txv_widgets::TabLabel;

/// Start a search for `re` over all workspace roots, owned by the returned handle.
pub(crate) fn start_search(state: &AppState, re: Regex) -> Result<TaskHandle, String> {
    let waker = state.ui().waker().clone().unwrap_or_else(Waker::noop);
    grep_regex(re, &search_roots(state), &state.scripting().scan_limits(), waker).map(TaskHandle::new)
}

/// `:grep` and Tcl `grep`: start a search and show it in a new results tab.
pub(crate) fn open_grep_tab(ctx: &mut CommandContext, state: &mut AppState, arg: &str) {
    let task = match parse_pattern(arg).and_then(|re| start_search(state, re)) {
        Ok(t) => t,
        Err(e) => {
            push_status(ctx, Message::warn("grep", e));
            return;
        }
    };
    let label = TabLabel::named("grep", arg.trim());
    let view = ResultsView::for_task(
        &tab_key(&label),
        RootPaths::from_roots(state.roots()),
        task,
        TaskKind::Search,
        state.bindings().clone(),
    );
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        try_insert_tab(desktop, state, &sink, SlotId::Tools, label, Box::new(view));
        desktop.focus_panel(SlotId::Tools as usize);
    }
}

fn search_roots(state: &AppState) -> Vec<PathBuf> {
    state.roots().all().iter().map(|r| r.path.clone()).collect()
}
