//! Tabs whose file was deleted on disk.
//!
//! About once a second the open files are checked (every kind of tab that
//! holds a file: editor, table, tree, diff). A deleted file's tab is closed
//! when `editor.close-on-delete` is on (the default); a tab with unsaved
//! changes always stays open, with a warning, so nothing is lost.

use std::path::{Path, PathBuf};
use std::time::Instant;

use txv_core::message::Message;
use txv_core::program::CommandContext;
use txv_core::view::EventSink;
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::commands::CM_FILE_CLOSED;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_close::closed_tab_at;
use crate::open_files::{file_key, has_unsaved_changes, open_file_paths, with_open_file_tab};
use crate::root_paths::RootPaths;

/// What happened to the tab of a deleted file.
enum Outcome {
    Closed,
    KeptUnsaved,
    Kept,
}

/// On CM_TICK: close (or warn about) tabs whose file was deleted.
pub(crate) fn check_deleted_files(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let open: Vec<PathBuf> = open_file_paths(desktop);
    let tracker = state.ui_mut().deleted_files_mut();
    tracker.note_open(&open, Path::exists);
    if !tracker.due(Instant::now()) {
        return;
    }
    let deleted = tracker.check(&open, Path::exists);
    for path in deleted {
        let outcome = handle_deleted(desktop, &sink, &path, state.settings().close_tab_on_delete());
        report(&sink, state, &path, outcome);
    }
}

fn handle_deleted(desktop: &mut TiledWorkspace, sink: &EventSink, path: &Path, close: bool) -> Option<Outcome> {
    with_open_file_tab(desktop, &file_key(path), |panel, idx| {
        // Unsaved changes, not can_close: with autosave on, an editor may
        // close with changes (they are saved), but the file is gone here.
        if panel.view_at_mut(idx).is_some_and(has_unsaved_changes) {
            return Outcome::KeptUnsaved;
        }
        if !close {
            return Outcome::Kept;
        }
        close_tab(panel, idx, sink);
        Outcome::Closed
    })
}

/// Remove exactly this tab and report it, like any other tab close.
fn close_tab(panel: &mut TabPanel, idx: usize, sink: &EventSink) {
    let closed = closed_tab_at(panel, idx);
    if panel.remove_tab(idx).is_some() {
        sink.push_command(CM_FILE_CLOSED, Some(Box::new(closed)));
    }
}

fn report(sink: &EventSink, state: &AppState, path: &Path, outcome: Option<Outcome>) {
    let shown = RootPaths::from_roots(state.roots()).display(path);
    let msg = match outcome {
        Some(Outcome::Closed) => Message::info("file", format!("{shown} deleted on disk — tab closed")),
        Some(Outcome::KeptUnsaved) => Message::warn(
            "file",
            format!("{shown} deleted on disk — unsaved changes kept; :w writes it again"),
        ),
        Some(Outcome::Kept) => Message::info("file", format!("{shown} deleted on disk; :w writes it again")),
        None => return,
    };
    sink.push_command(txv_widgets::CM_STATUS_MESSAGE, Some(Box::new(msg)));
}
