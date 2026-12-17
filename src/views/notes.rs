//! NotesView — dedicated view for todo item notes. Wraps EditorView.

use txv_core::prelude::*;

use super::editor::{build as editor_build, EditorView, EditorViewExt};
use crate::keymap::SharedBindings;

/// A notes editor, identifiable by type for lookup via `as_any_mut`.
pub struct NotesView {
    pub(crate) editor: EditorView,
}

impl NotesView {
    /// `keys`: the application's key bindings.
    pub fn new(content: &str, keys: &SharedBindings) -> Self {
        let mut editor = editor_build::from_text(content, keys);
        editor.set_file_ext("md");
        editor.set_display_title("Notes");
        Self { editor }
    }

    /// The `EditorView` behind a view's `as_any_mut`: the view itself for a
    /// plain editor tab, the wrapped one for a notes tab.
    pub fn editor_in(any: &mut dyn std::any::Any) -> Option<&mut EditorView> {
        if any.is::<NotesView>() {
            return any.downcast_mut::<NotesView>().map(|n| &mut n.editor);
        }
        any.downcast_mut::<EditorView>()
    }

    pub fn replace_content(&mut self, content: &str) {
        self.editor.editor_mut().replace_content(content);
        self.editor.mark_dirty();
    }

    pub fn content(&self) -> String {
        self.editor.editor().buf().content()
    }

    pub fn set_store(&mut self, store: Box<dyn crate::buffer_store::BufferStore>) {
        self.editor.set_store(store);
    }
}

impl View for NotesView {
    delegate_view!(editor, override { title, as_any_mut, cursor, group_state });

    fn title(&self) -> &str {
        "Notes"
    }

    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn cursor(&self) -> Option<txv_core::cursor::CursorRequest> {
        self.editor.cursor()
    }

    fn group_state(&self) -> Option<&txv_core::group::GroupState> {
        self.editor.group_state()
    }
}
