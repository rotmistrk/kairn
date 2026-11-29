//! `:md-sort` — sort the rows of the table under the cursor.

use super::md_table_apply::apply_table_edit;
use super::EditorView;
use crate::md_table::cell_pos::CellPos;
use crate::md_table::ops_sort::sort_rows;
use crate::md_table::sort_args::SortArgs;

/// Sort the table at the cursor as `arg` says; the answer is what to tell
/// the user. The sort is one undo step.
pub(crate) fn sort_table(view: &mut EditorView, arg: &str) -> Result<String, String> {
    let args = SortArgs::parse(arg)?;
    if !view.delegate().is_markdown() {
        return Err("md-sort works on Markdown files only".to_string());
    }
    let (delegate, editor) = view.delegate_and_editor_mut();
    let ctx = delegate
        .md_tables
        .context(editor)
        .ok_or_else(|| "The cursor is not in a table".to_string())?;
    let pos = ctx.pos();
    let col = args.column().unwrap_or(pos.cell());
    let sorted = sort_rows(ctx.table(), col, args.descending())
        .ok_or_else(|| format!("The table has {} columns, not {}", ctx.table().ncols(), col + 1))?;
    let edit = ctx.edit(&sorted, CellPos::new(ctx.line(), pos.cell(), pos.offset()));
    apply_table_edit(editor, ctx.first(), ctx.lines(), &edit);
    view.mark_dirty();
    let way = if args.descending() {
        "descending"
    } else {
        "ascending"
    };
    Ok(format!(
        "Sorted {} rows by column {} ({way})",
        sorted.rows().len(),
        col + 1
    ))
}
