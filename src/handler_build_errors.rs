//! Build errors: the file locations listed in the latest build's results tab,
//! and :next-error / :prev-error through them.

use txv_core::program::CommandContext;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::commands::{OpenFileRequest, CM_OPEN_FILE_FOCUS};
use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::views::results::{ResultEntry, ResultsView};

/// Direction through the error list.
#[derive(Clone, Copy)]
enum Step {
    Next,
    Prev,
}

/// Entries of the latest build's results tab that point at a file (other
/// output lines are context). Empty when that tab was closed.
pub(crate) fn build_errors(desktop: &mut TiledWorkspace, state: &AppState) -> Vec<ResultEntry> {
    let Some(title) = state.build().results_title() else {
        return Vec::new();
    };
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return Vec::new();
    };
    let idx = (0..panel.tab_count()).find(|&i| panel.tab_title(i) == Some(title));
    idx.and_then(|i| panel.view_at_mut(i))
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_ref::<ResultsView>())
        .map(|rv| {
            rv.entries()
                .iter()
                .filter(|e| !e.path.as_os_str().is_empty())
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Handle :next-error — jump to next error location.
pub fn handle_next_error(ctx: &mut CommandContext, state: &mut AppState) {
    step_error(ctx, state, Step::Next);
}

/// Handle :prev-error — jump to previous error location.
pub fn handle_prev_error(ctx: &mut CommandContext, state: &mut AppState) {
    step_error(ctx, state, Step::Prev);
}

fn step_error(ctx: &mut CommandContext, state: &mut AppState, step: Step) {
    let errors = match downcast_desktop(ctx.desktop_mut()) {
        Some(desktop) => build_errors(desktop, state),
        None => return,
    };
    if errors.is_empty() {
        return;
    }
    let last = errors.len() - 1;
    // The first jump goes to the first error.
    let idx = match (step, state.build().error_idx()) {
        (_, None) => 0,
        (Step::Next, Some(i)) => (i + 1).min(last),
        (Step::Prev, Some(i)) => i.saturating_sub(1).min(last),
    };
    state.build_mut().set_error_idx(idx);
    let err = &errors[idx];
    let req = OpenFileRequest::at(err.path.clone(), err.line, err.col);
    ctx.sink().push_command(CM_OPEN_FILE_FOCUS, Some(Box::new(req)));
}
