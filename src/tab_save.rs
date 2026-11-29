//! Saving or discarding the document a tab holds, whatever its view type
//! (text editor, CSV table, JSON tree). Used when a tab closes or kairn quits.

use txv_core::view::View;

use crate::open_files::has_unsaved_changes;
use crate::views::csv_view::CsvView;
use crate::views::editor::{EditorView, EditorViewExt};
use crate::views::struct_view::StructuredView;

/// Write the view's changes to its file. None when the view holds no
/// document.
pub fn save_document(view: &mut dyn View) -> Option<Result<(), String>> {
    let any = view.as_any_mut()?;
    if let Some(editor) = any.downcast_mut::<EditorView>() {
        return Some(editor.save());
    }
    if let Some(csv) = any.downcast_mut::<CsvView>() {
        return Some(csv.save_table());
    }
    any.downcast_mut::<StructuredView>().map(StructuredView::save)
}

/// Drop the view's unsaved changes, so its tab can close.
pub fn discard_document(view: &mut dyn View) {
    let Some(any) = view.as_any_mut() else {
        return;
    };
    if let Some(editor) = any.downcast_mut::<EditorView>() {
        editor.editor().buf().mark_saved();
    } else if let Some(csv) = any.downcast_mut::<CsvView>() {
        csv.discard_edits();
    } else if let Some(tree) = any.downcast_mut::<StructuredView>() {
        tree.dirty = false;
    }
}

/// Save the view if it has unsaved changes. Errors are logged and returned.
pub fn save_if_dirty(view: &mut dyn View) -> Result<(), String> {
    if !has_unsaved_changes(view) {
        return Ok(());
    }
    match save_document(view) {
        Some(Err(e)) => {
            log::error!("save failed: {e}");
            Err(e)
        }
        _ => Ok(()),
    }
}
