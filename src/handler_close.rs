//! Close and quit handlers — checks unsaved buffers before closing/quitting.

use txv_core::prelude::*;
use txv_core::program::CommandContext;
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::tiled_workspace::commands::CM_TW_CLOSE_SUBPANEL;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::app_state::AppState;
use crate::commands::*;
use crate::handler::downcast_desktop;
use crate::slots::SlotId;
use crate::views::editor::{EditorView, EditorViewExt};

/// Handle CM_APP_QUIT: always confirm before quitting.
pub(crate) fn handle_app_quit(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        let msg = if has_unsaved_buffers(desktop) {
            "Unsaved changes — quit?"
        } else {
            "Quit?"
        };
        state.pending_mut().set_confirm_context(Some(ConfirmContext::Quit));
        sink.push_command(CM_CONFIRM, Some(Box::new(msg.to_string())));
    }
}

/// Handle CM_TW_TAB_CLOSE / CM_TAB_CLOSE: check can_close, prompt if dirty.
pub(crate) fn handle_tab_close(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    let (can_close, focused) = {
        let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
            return;
        };
        let f = desktop.focused_panel();
        let cc = desktop
            .panel(f)
            .map(|p| p.can_close_tab(p.active_index()))
            .unwrap_or(CloseResult::Ok);
        (cc, f)
    };
    if can_close != CloseResult::Ok {
        if let Some(path) = active_editor_path(ctx, focused) {
            state
                .pending_mut()
                .set_confirm_context(Some(ConfirmContext::EditorClose(path)));
            sink.push_command(
                CM_CONFIRM,
                Some(Box::new("Save changes? [y]es [n]o [Esc]cancel".to_string())),
            );
            return;
        }
        // Left panel tabs (tree/git/todo) are never closeable
        if focused == SlotId::Left as usize {
            return;
        }
        // Terminal/kiro tabs: force close
        close_active_tab(ctx, focused);
        return;
    }
    // Save autosave-pending buffer before closing (race: tick may not have fired)
    save_active_if_dirty(ctx, focused);
    close_active_tab(ctx, focused);
}

fn active_editor_path(ctx: &mut CommandContext, panel_id: usize) -> Option<String> {
    let desktop = downcast_desktop(ctx.desktop_mut())?;
    let panel = desktop.panel_mut(panel_id)?;
    let view = panel.active_view_mut()?;
    let any = view.as_any_mut()?;
    let editor = any.downcast_ref::<EditorView>()?;
    Some(editor.path().to_string_lossy().to_string())
}

fn save_active_if_dirty(ctx: &mut CommandContext, panel_id: usize) {
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(panel_id) else {
        return;
    };
    let Some(view) = panel.active_view_mut() else {
        return;
    };
    let Some(any) = view.as_any_mut() else {
        return;
    };
    if let Some(editor) = any.downcast_mut::<EditorView>() {
        if editor.editor().buf().is_dirty() {
            editor.save_now();
        }
    }
}

fn close_active_tab(ctx: &mut CommandContext, panel_id: usize) {
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(panel_id) else {
        return;
    };
    let closed = closed_tab_at(panel, panel.active_index());
    panel.close_active();
    // If subpanel is now empty, close it
    if panel.tab_count() == 0 {
        sink.push_command(CM_TW_CLOSE_SUBPANEL, None);
    }
    sink.push_command(CM_FILE_CLOSED, Some(Box::new(closed)));
}

/// Describe tab `idx` before it is removed (see [`on_tab_removed`]).
pub(crate) fn closed_tab_at(panel: &mut TabPanel, idx: usize) -> ClosedTab {
    let title = panel.tab_title(idx).unwrap_or_default().to_string();
    let buffer = panel
        .view_at_mut(idx)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_ref::<EditorView>())
        .and_then(|ev| ev.buffer_id());
    ClosedTab::new(title, buffer)
}

/// Bookkeeping for a removed tab. Every code path that removes a tab calls
/// this exactly once (directly, or via CM_FILE_CLOSED).
pub(crate) fn on_tab_removed(state: &mut AppState, closed: &ClosedTab) {
    state.kiro_registry.remove(closed.title());
    state.ui_mut().set_tab_titles_dirty(true);
    if let Some(id) = closed.buffer() {
        state.workspace_mut().buffers_mut().release(id);
    }
}

/// Check if any editor tab in the center panel has unsaved changes.
pub fn has_unsaved_buffers(desktop: &TiledWorkspace) -> bool {
    let Some(panel) = desktop.panel(SlotId::Center as usize) else {
        return false;
    };
    for i in 0..panel.tab_count() {
        if panel.can_close_tab(i) != CloseResult::Ok {
            return true;
        }
    }
    false
}

/// Handle CM_SAVE_ALL: save all dirty editor tabs in the center panel.
pub(crate) fn handle_save_all(ctx: &mut CommandContext) {
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    save_all_dirty(desktop);
}

/// Save all dirty editor buffers in the center panel.
pub(crate) fn save_all_dirty(desktop: &mut TiledWorkspace) {
    let Some(panel) = desktop.panel_mut(SlotId::Center as usize) else {
        return;
    };
    for i in 0..panel.tab_count() {
        let Some(view) = panel.view_at_mut(i) else {
            continue;
        };
        let Some(any) = view.as_any_mut() else {
            continue;
        };
        let Some(editor) = any.downcast_mut::<EditorView>() else {
            continue;
        };
        if editor.editor().buf().is_dirty() {
            editor.save_now();
        }
    }
}

/// Handle CM_FILE_CLOSED: bookkeeping for the removed tab, Welcome if empty.
pub(crate) fn handle_file_closed(ctx: &mut CommandContext, state: &mut AppState) {
    use crate::slots::insert_tab;
    use crate::views::welcome::WelcomeView;

    let closed = ctx.data().as_ref().and_then(|b| b.downcast_ref::<ClosedTab>()).cloned();
    match closed {
        Some(closed) => on_tab_removed(state, &closed),
        None => log::warn!("CM_FILE_CLOSED without a ClosedTab payload"),
    }
    if let Some(desktop) = downcast_desktop(ctx.desktop_mut()) {
        let empty = desktop
            .panel(SlotId::Center as usize)
            .is_none_or(|p| p.tab_count() == 0);
        if empty {
            insert_tab(
                desktop,
                SlotId::Center,
                "Welcome",
                Box::new(WelcomeView::new(state.root_dir().clone())),
            );
        }
    }
}
