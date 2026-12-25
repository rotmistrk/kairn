//! View creation helpers for file-open handlers.

use std::fs;
use std::path::Path;

use txv_core::prelude::*;

use crate::commands::*;
use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_close::{closed_tab_at, on_tab_removed};
use crate::handler_evict::try_insert_tab;
use crate::structured::json_doc::JsonDoc;
use crate::structured::jsonl_doc::JsonlDoc;
use crate::structured::StructuredDoc;
use crate::views::csv_view::CsvView;
use crate::views::editor::{build as editor_build, EditorViewDiffExt, EditorViewExt};
use crate::views::struct_view::StructuredView;
use txv_widgets::TabLabel;

pub(crate) fn open_editor_view(path: &Path, state: &mut AppState) -> Box<dyn View> {
    let syntax_theme = state.current_syntax_theme().to_string();
    let defaults = state.settings().editor_defaults().clone();
    let mut ed = editor_build::open_with_theme(path, &defaults, &syntax_theme, state.bindings())
        .unwrap_or_else(|_| editor_build::new_file(path, &defaults, state.bindings()));
    ed.set_root_dir(state.roots().root_for(path).path().to_path_buf());
    let cl = state.scripting().command_list().clone();
    let dm = ed.delegate_mut();
    dm.command_list = cl;
    dm.search_hist = Some(state.editor().search_history().clone());
    dm.cmd_hist = Some(state.editor().command_history().clone());
    ed.editor_mut().set_shared_state(
        state.editor().shared_register().clone(),
        state.editor().clipboard().clone(),
    );
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    ed.set_buffer_id(Some(state.workspace_mut().buffers_mut().register(Some(canon))));
    Box::new(ed)
}

/// Try to open as structured view (JSON/JSONC/JSONL/CSV/TSV).
/// Returns None (falls back to text editor) for files larger than
/// `structured.max-file-mb`.
pub(crate) fn try_open_structured(path: &Path, state: &AppState) -> Option<Box<dyn View>> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > state.settings().structured_max_bytes() {
        return None; // too large — fall back to text editor
    }
    let ext_os = path.extension()?;
    let ext = ext_os.to_str()?;
    let content = fs::read_to_string(path).ok()?;
    view_for_extension(path, ext, &content, state)
}

/// The table or tree view of `content` by file extension, if it parses.
fn view_for_extension(path: &Path, ext: &str, content: &str, state: &AppState) -> Option<Box<dyn View>> {
    let undo_budget = state.settings().undo_memory_bytes();
    let bindings = state.bindings().clone();
    let doc: Box<dyn StructuredDoc> = match ext {
        "json" => Box::new(JsonDoc::parse(content).ok()?),
        "jsonc" => Box::new(JsonDoc::parse_jsonc(content).ok()?),
        "jsonl" | "ndjson" => Box::new(JsonlDoc::parse(content).ok()?),
        "csv" | "tsv" | "tab" | "psv" => {
            let mut csv = CsvView::new(path, content, undo_budget, bindings);
            csv.set_clipboard(state.editor().clipboard().clone());
            return Some(Box::new(csv));
        }
        _ => return None,
    };
    Some(Box::new(StructuredView::new(path, doc, undo_budget, bindings)))
}

/// Open a file as an EditorView with optional goto/diff.
pub(crate) fn open_editor(path: &Path, state: &mut AppState, req: &OpenFileRequest) -> Box<dyn View> {
    let syntax_theme = state.current_syntax_theme().to_string();
    let defaults = state.settings().editor_defaults().clone();
    let mut editor = editor_build::open_with_theme(path, &defaults, &syntax_theme, state.bindings())
        .unwrap_or_else(|_| editor_build::new_file(path, &defaults, state.bindings()));
    editor.set_root_dir(state.roots().root_for(path).path().to_path_buf());
    let dm = editor.delegate_mut();
    dm.command_list = state.scripting().command_list().clone();
    dm.search_hist = Some(state.editor().search_history().clone());
    dm.cmd_hist = Some(state.editor().command_history().clone());
    editor.editor_mut().set_shared_state(
        state.editor().shared_register().clone(),
        state.editor().clipboard().clone(),
    );
    if let Some(line) = req.line {
        editor.goto(line, req.col.unwrap_or(0));
    }
    if req.diff {
        let args = req.diff_base().unwrap_or("");
        editor.toggle_diff(args);
    }
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let buf_id = state.workspace_mut().buffers_mut().register(Some(canon));
    editor.set_buffer_id(Some(buf_id));
    Box::new(editor)
}

/// Open the current file as a CSV table view.
pub(crate) fn open_as_csv(desktop: &mut dyn View, sink: &EventSink, state: &mut AppState) {
    use crate::views::editor::EditorView;
    let Some(d) = downcast_desktop(desktop) else {
        return;
    };
    let abs_path = d
        .panel_mut(SlotId::Center as usize)
        .and_then(|p| p.active_view_mut())
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_ref::<EditorView>())
        .map(|ev| ev.path().to_path_buf());
    let Some(path) = abs_path else {
        return;
    };
    if !path.is_file() {
        return;
    }
    let Ok(content) = fs::read_to_string(&path) else {
        return;
    };
    let title = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("untitled")
        .to_string();
    if let Some(p) = d.panel_mut(SlotId::Center as usize) {
        let closed = closed_tab_at(p, p.active_index());
        p.close_active();
        on_tab_removed(state, &closed);
    }
    let mut csv = CsvView::new(
        &path,
        &content,
        state.settings().undo_memory_bytes(),
        state.bindings().clone(),
    );
    csv.set_clipboard(state.editor().clipboard().clone());
    let view: Box<dyn View> = Box::new(csv);
    try_insert_tab(d, state, sink, SlotId::Center, TabLabel::new(title), view);
}
