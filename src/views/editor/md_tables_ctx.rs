//! Asking `MdTables` about the table under the cursor.

use txv_edit::editor::Editor;

use super::md_table_ctx::TableCtx;
use super::md_tables::MdTables;
use crate::md_table::vertical::vertical_move;

impl MdTables {
    /// The table the cursor is in, if any.
    pub(crate) fn context(&self, editor: &Editor) -> Option<TableCtx> {
        let mut cache = self.cache.borrow_mut();
        cache.sync(editor.buf().revision(), self.avail.get(), self.min_col, || {
            editor.buf().content()
        });
        let line = editor.cursor_line();
        let first = cache.table_start(line)?;
        let range = cache.table_range(first)?;
        let lines = range.filter_map(|l| cache.line(l).map(str::to_string)).collect();
        TableCtx::new(first, lines, line - first, editor.cursor_col())
    }

    /// Where one screen row down or up from the cursor is: (document line,
    /// column). None when the cursor leaves the table.
    pub(crate) fn vertical(&self, editor: &Editor, ctx: &TableCtx, down: bool) -> Option<(usize, usize)> {
        let mut cache = self.cache.borrow_mut();
        cache.sync(editor.buf().revision(), self.avail.get(), self.min_col, || {
            editor.buf().content()
        });
        let layout = cache.layout(ctx.first())?;
        let (idx, col, x) = vertical_move(layout, ctx.line(), ctx.col(), down, self.aim.get())?;
        self.aim.set(Some(x));
        Some((ctx.first() + idx, col))
    }
}
