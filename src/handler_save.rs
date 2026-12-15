//! Saving a document the user asked to save (`:w` in an editor, table or
//! tree, M-x save, Tcl `editor save`).
//!
//! The view asks (CM_SAVE_REQUEST with its path). The pre-save hooks run;
//! the commands they make (an edit, a format) are queued, and the write
//! (CM_SAVE_FILE) is queued after them, so it writes what they did. The
//! file-save hooks run after the write. Both get the path as filter text.

use std::path::PathBuf;

use txv_core::message::Message;
use txv_core::prelude::EventSink;
use txv_core::program::CommandContext;
use txv_core::view::View;
use txv_widgets::CM_STATUS_MESSAGE;

use crate::app_state::AppState;
use crate::commands::{CM_FS_CHANGED, CM_SAVE_FILE, CM_SAVE_REQUEST};
use crate::handler::downcast_desktop;
use crate::handler_script_util::fire_hooks_for_event;
use crate::open_files::{view_file, with_open_file_tab};
use crate::scripting::hooks::HookEvent;
use crate::views::csv_view::CsvView;
use crate::views::editor::{EditorView, EditorViewExt};
use crate::views::save_report::save_report;
use crate::views::struct_view::StructuredView;

/// Ask to save the document at `path` (hooks first, then the write).
pub(crate) fn request_save(sink: &EventSink, path: PathBuf) {
    sink.push_command(CM_SAVE_REQUEST, Some(Box::new(path)));
}

/// M-x save, Tcl `editor save`: save the focused tab's document.
pub(crate) fn request_save_focused(ctx: &mut CommandContext) {
    let sink = ctx.sink().clone();
    let path = downcast_desktop(ctx.desktop_mut()).and_then(|d| {
        let slot = d.focused_panel();
        let panel = d.panel_mut(slot)?;
        panel.active_view_mut().and_then(view_file)
    });
    match path {
        Some(path) => request_save(&sink, path),
        None => {
            let msg = Message::warn("save", "The focused tab has no file to save");
            sink.push_command(CM_STATUS_MESSAGE, Some(Box::new(msg)));
        }
    }
}

/// CM_SAVE_REQUEST: run the pre-save hooks, then queue the write.
pub(crate) fn handle_save_request(ctx: &mut CommandContext, state: &mut AppState) {
    let Some(path) = path_of(ctx) else {
        log::error!("CM_SAVE_REQUEST without a path");
        return;
    };
    fire_hooks_for_event(state, &HookEvent::PreSave, &path.to_string_lossy(), ctx);
    ctx.sink().push_command(CM_SAVE_FILE, Some(Box::new(path)));
}

/// CM_SAVE_FILE: write the document, report it, run the file-save hooks.
pub(crate) fn handle_save_file(ctx: &mut CommandContext, state: &mut AppState) {
    let Some(path) = path_of(ctx) else {
        log::error!("CM_SAVE_FILE without a path");
        return;
    };
    let sink = ctx.sink().clone();
    let saved = downcast_desktop(ctx.desktop_mut())
        .and_then(|d| with_open_file_tab(d, &path, |panel, idx| panel.view_at_mut(idx).and_then(save_as_w)))
        .flatten();
    let Some((source, result)) = saved else {
        let msg = Message::warn("save", format!("{} is not open", path.display()));
        sink.push_command(CM_STATUS_MESSAGE, Some(Box::new(msg)));
        return;
    };
    let ok = result.is_ok();
    sink.push_command(CM_STATUS_MESSAGE, Some(Box::new(save_report(source, &path, &result))));
    if ok {
        sink.push_broadcast(CM_FS_CHANGED, None);
        fire_hooks_for_event(state, &HookEvent::FileSave, &path.to_string_lossy(), ctx);
    }
}

fn path_of(ctx: &CommandContext) -> Option<PathBuf> {
    let data = ctx.data().as_ref()?;
    data.downcast_ref::<PathBuf>().cloned()
}

/// Write the view's document as its `:w` does; the message source names
/// the view kind.
fn save_as_w(view: &mut dyn View) -> Option<(&'static str, Result<(), String>)> {
    let any = view.as_any_mut()?;
    if let Some(editor) = any.downcast_mut::<EditorView>() {
        return Some(("editor", editor.save()));
    }
    if let Some(csv) = any.downcast_mut::<CsvView>() {
        return Some(("csv", csv.save()));
    }
    any.downcast_mut::<StructuredView>().map(|tree| ("struct", tree.save()))
}
