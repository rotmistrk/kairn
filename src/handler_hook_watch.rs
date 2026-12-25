//! The hook watcher, run every tick: startup (the first tick), file-open
//! and file-close (the open files changed), tab-switched (the active tab
//! changed), and idle (no key for a while). Watching the tabs covers every
//! way a file opens or closes (keys, M-x, Tcl, MCP, session restore).

use std::path::PathBuf;
use std::time::Instant;

use txv_core::program::CommandContext;

use crate::app_state::AppState;
use crate::handler::downcast_desktop;
use crate::handler_script_util::{fire_hooks_for_event, run_hook_scripts};
use crate::open_files::{open_file_paths, view_file};
use crate::scripting::hooks::HookEvent;
use crate::slots::tab_key;

pub(crate) fn watch_hooks(ctx: &mut CommandContext, state: &mut AppState) {
    let now = Instant::now();
    if state.hook_watch_mut().start(now) {
        fire_hooks_for_event(state, &HookEvent::Startup, "", ctx);
    }
    let (files, active) = observe(ctx);
    let (opened, closed) = state.hook_watch_mut().files(files);
    for path in opened {
        fire_hooks_for_event(state, &HookEvent::FileOpen, &path.to_string_lossy(), ctx);
    }
    for path in closed {
        fire_hooks_for_event(state, &HookEvent::FileClose, &path.to_string_lossy(), ctx);
    }
    if let Some(tab) = state.hook_watch_mut().active(active) {
        fire_hooks_for_event(state, &HookEvent::TabSwitched, &tab, ctx);
    }
    run_idle_hooks(ctx, state, now);
}

/// The files open in center tabs, and the focused tab (its file, else its
/// title).
fn observe(ctx: &mut CommandContext) -> (Vec<PathBuf>, Option<String>) {
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return (Vec::new(), None);
    };
    let files = open_file_paths(desktop);
    let slot = desktop.focused_panel();
    let active = desktop.panel_mut(slot).and_then(|panel| {
        let file = panel.active_view_mut().and_then(view_file);
        file.map(|p| p.to_string_lossy().to_string())
            .or_else(|| panel.active_label().map(tab_key))
    });
    (files, active)
}

/// Idle hooks due after the time since the last key (once per idle period).
fn run_idle_hooks(ctx: &mut CommandContext, state: &mut AppState, now: Instant) {
    let last_key = state.bindings().context(|c| c.last_key()).flatten();
    let hooks = match state.scripting_mut().script_mut().hook_registry().lock() {
        Ok(reg) => reg.idle_hooks(),
        Err(e) => {
            log::error!("hook registry lock poisoned: {e}");
            return;
        }
    };
    if hooks.is_empty() {
        return;
    }
    let watch = state.hook_watch_mut();
    let idle_ms = watch.idle_ms(last_key, now);
    let thresholds: Vec<(usize, u64)> = hooks.iter().map(|(i, ms, _)| (*i, *ms)).collect();
    let due = watch.idle_due(&thresholds, idle_ms);
    let scripts: Vec<String> = hooks
        .into_iter()
        .filter(|(i, _, _)| due.contains(i))
        .map(|(_, _, body)| body)
        .collect();
    run_hook_scripts(state, &HookEvent::Idle, scripts, ctx);
}
