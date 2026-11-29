//! Table keys that go to another cell or row: Tab, Shift-Tab, Enter and
//! Alt-Enter. Each one writes the table back aligned.

use txv_edit::editor::Editor;

use super::delegate::KairnDelegate;
use super::md_table_apply::apply_table_edit;
use super::md_table_ctx::TableCtx;
use super::md_table_keys::{KeyEnv, Outcome};
use crate::md_table::cell_nav::{next_cell, prev_cell, row_below};
use crate::md_table::cell_pos::CellPos;
use crate::md_table::ops_rows::add_row;
use crate::md_table::table::MdTable;
use crate::md_table::table_key::TableKey;

impl KairnDelegate {
    pub(super) fn cell_key(&mut self, tk: TableKey, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv) -> Outcome {
        match tk {
            TableKey::NextCell => self.next_cell_key(ctx, editor, env),
            TableKey::PrevCell => {
                let pos = ctx.pos();
                let target = prev_cell(ctx.line(), pos.cell(), ctx.table().ncols());
                let to = target.map_or(pos, |(line, cell)| CellPos::new(line, cell, 0));
                write_table(editor, ctx, ctx.table(), to);
            }
            TableKey::Break => insert_break(editor),
            _ => self.row_down_key(ctx, editor),
        }
        Outcome::Done
    }

    /// Tab: the next cell. After the last one, insert mode adds a row.
    fn next_cell_key(&mut self, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv) {
        let pos = ctx.pos();
        let nlines = ctx.lines().len();
        match next_cell(ctx.line(), pos.cell(), ctx.table().ncols(), nlines) {
            Some((line, cell)) => write_table(editor, ctx, ctx.table(), CellPos::new(line, cell, 0)),
            None if env.insert => {
                let (grown, at) = add_row(ctx.table(), ctx.table().rows().len());
                write_table(editor, ctx, &grown, CellPos::new(at.line(), 0, 0));
            }
            None => write_table(editor, ctx, ctx.table(), pos),
        }
    }

    /// Enter: the same column of the next row; a new row after the last.
    fn row_down_key(&mut self, ctx: &TableCtx, editor: &mut Editor) {
        let cell = ctx.pos().cell();
        match row_below(ctx.line(), ctx.lines().len()) {
            Some(next) => write_table(editor, ctx, ctx.table(), CellPos::new(next, cell, 0)),
            None => {
                let (grown, at) = add_row(ctx.table(), ctx.table().rows().len());
                write_table(editor, ctx, &grown, CellPos::new(at.line(), cell, 0));
            }
        }
    }
}

/// Write `table` aligned into the buffer with the cursor at `pos`.
pub(super) fn write_table(editor: &mut Editor, ctx: &TableCtx, table: &MdTable, pos: CellPos) {
    let edit = ctx.edit(table, pos);
    apply_table_edit(editor, ctx.first(), ctx.lines(), &edit);
}

/// Alt-Enter: a line break inside the cell.
fn insert_break(editor: &mut Editor) {
    const BREAK: &str = "<br>";
    let (line, col) = (editor.cursor_line(), editor.cursor_col());
    editor.buf().insert_at(line, col, BREAK);
    editor.place_cursor(line, col + BREAK.chars().count());
}
