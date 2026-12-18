//! The lines of a Markdown tab the editor does not draw as text: table rows
//! (framed, wrapped) and diagram blocks (one picture per block).

use txv_edit::editor::Editor;
use txv_edit::view::delegate::EditorViewDelegate;
use txv_edit::view::LineLayout;

use super::delegate::KairnDelegate;

impl KairnDelegate {
    /// True when some lines may be drawn by kairn: a Markdown tab with
    /// tables or diagrams rendered.
    pub(super) fn has_markdown_layouts(&self) -> bool {
        (self.md_tables.rendered() || self.md_diagrams.rendered()) && self.is_markdown()
    }

    /// The rows of `line` when it is a table row or in a diagram block.
    pub(super) fn markdown_line_layout(&self, editor: &Editor, line: usize, avail: usize) -> Option<LineLayout> {
        if !self.has_markdown_layouts() {
            return None;
        }
        if self.md_tables.rendered() {
            let cursor = self.cursor_render(editor.mode());
            if let Some(layout) = self.md_tables.line_layout(editor, line, avail, &cursor) {
                return Some(layout);
            }
        }
        self.md_diagrams.line_layout(editor, line, avail)
    }
}
