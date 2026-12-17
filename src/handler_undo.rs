//! Undo / redo in the focused view: editor, CSV table or JSON tree.
//!
//! `:undo` / `:u` and `:redo` / `:red` from M-x, and from the editor's ex
//! line (unknown ex commands reach the app). MCP undo/redo uses the same
//! per-view step.

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_core::view::View;

use crate::handler::{downcast_desktop, AppState};
use crate::handler_exec_edit::push_status;
use crate::views::csv_view::CsvView;
use crate::views::editor::{EditorView, EditorViewExt};
use crate::views::notes::NotesView;
use crate::views::struct_view::StructuredView;

/// Which way through a view's history.
#[derive(Clone, Copy, Debug)]
pub(crate) enum History {
    Undo,
    Redo,
}

impl History {
    pub(crate) fn label(self) -> &'static str {
        match self {
            History::Undo => "undo",
            History::Redo => "redo",
        }
    }
}

/// Undo or redo one step in `view`. Error if the view keeps no history.
pub(crate) fn undo_redo_view(view: &mut dyn View, step: History) -> Result<&'static str, String> {
    let no_history = || format!("Nothing to {} in this view", step.label());
    let any = view.as_any_mut().ok_or_else(no_history)?;
    if any.is::<NotesView>() || any.is::<EditorView>() {
        let Some(editor) = NotesView::editor_in(any) else {
            return Err(no_history());
        };
        match step {
            History::Undo => editor.undo(),
            History::Redo => editor.redo(),
        }
    } else if let Some(table) = any.downcast_mut::<CsvView>() {
        match step {
            History::Undo => table.apply_undo(),
            History::Redo => table.apply_redo(),
        }
    } else if let Some(tree) = any.downcast_mut::<StructuredView>() {
        match step {
            History::Undo => tree.apply_undo(),
            History::Redo => tree.apply_redo(),
        }
    } else {
        return Err(no_history());
    }
    Ok(step.label())
}

/// `:undo` — undo in the focused view.
pub(crate) fn cmd_undo(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    step_focused(ctx, History::Undo);
}

/// `:redo` — redo in the focused view.
pub(crate) fn cmd_redo(ctx: &mut CommandContext, _state: &mut AppState, _arg: &str) {
    step_focused(ctx, History::Redo);
}

fn step_focused(ctx: &mut CommandContext, step: History) {
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let slot = desktop.focused_panel();
    let result = desktop
        .panel_mut(slot)
        .and_then(|p| p.active_view_mut())
        .ok_or_else(|| format!("Nothing to {}", step.label()))
        .and_then(|view| undo_redo_view(view, step));
    if let Err(e) = result {
        push_status(ctx, Message::warn("undo", e));
    }
}
