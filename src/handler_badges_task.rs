//! Running-search badges: spinner, elapsed time and matches / lines checked
//! on tool tabs whose view owns a background search (grep, replace).

use txv_core::program::CommandContext;
use txv_core::view::View;
use txv_widgets::tab_panel::TabPanel;

use crate::app_palette::app_palette;
use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::spinner::spinner_frame;
use crate::task_format::badge_text;
use crate::task_progress::TaskProgress;
use crate::views::results::ResultsView;
use crate::views::search_replace::SearchReplaceView;

/// Badge every tools tab whose search is running; clear it when the search ends.
pub fn sync_task_badges(ctx: &mut CommandContext, state: &AppState) {
    let spinner = spinner_frame(state.mcp().tick());
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    for i in 0..panel.tab_count() {
        let Some(progress) = panel.view_at_mut(i).and_then(task_progress_of) else {
            continue;
        };
        apply_task_badge(panel, i, &progress, spinner);
    }
}

fn apply_task_badge(panel: &mut TabPanel, i: usize, progress: &TaskProgress, spinner: char) {
    match badge_text(progress, spinner) {
        Some(text) => {
            let style = app_palette().badge().busy();
            panel.bar_mut().set_badge_styled(i, Some(text), Some(style));
        }
        None => panel.bar_mut().set_badge_styled(i, None, None),
    }
}

/// Progress of the search a view owns, if it is a view that owns one.
fn task_progress_of(view: &mut dyn View) -> Option<TaskProgress> {
    let any = view.as_any_mut()?;
    if let Some(rv) = any.downcast_ref::<ResultsView>() {
        return rv.task_progress();
    }
    any.downcast_ref::<SearchReplaceView>()
        .and_then(SearchReplaceView::task_progress)
}
