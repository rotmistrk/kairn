//! Normal-mode keys that work on a table cell instead of the line: `o` and
//! `O` add a row, `A` and `I` insert at the cell's edges, `D` and `C` act
//! to the end of the cell.

use txv_edit::editor::command::Command;
use txv_edit::editor::Editor;

use super::delegate::KairnDelegate;
use super::md_table_cells::write_table;
use super::md_table_ctx::TableCtx;
use super::md_table_keys::Outcome;
use crate::md_table::cell_nav::{cell_end, cell_start};
use crate::md_table::ops_rows::add_row;
use crate::md_table::table_key::TableKey;

impl KairnDelegate {
    pub(super) fn normal_key(&mut self, tk: TableKey, ctx: &TableCtx, editor: &mut Editor) -> Outcome {
        let cell = ctx.pos().cell();
        let (line, text) = (ctx.first() + ctx.line(), ctx.text());
        match tk {
            TableKey::OpenBelow | TableKey::OpenAbove => open_row(ctx, editor, tk == TableKey::OpenBelow),
            TableKey::AppendCell => {
                editor.execute(Command::EnterInsertMode);
                editor.place_cursor(line, cell_end(text, cell));
            }
            TableKey::InsertCell => {
                editor.execute(Command::EnterInsertMode);
                editor.place_cursor(line, cell_start(text, cell));
            }
            _ => delete_to_cell_end(ctx, editor, tk == TableKey::ChangeCell),
        }
        Outcome::Done
    }
}

/// `o`/`O`: a new empty row below or above the cursor's row and insert
/// mode in its first cell. On the header or delimiter row the new row is
/// the first body row.
fn open_row(ctx: &TableCtx, editor: &mut Editor, below: bool) {
    let index = match (ctx.line(), below) {
        (line, _) if line < 2 => 0,
        (line, true) => line - 1,
        (line, false) => line - 2,
    };
    editor.execute(Command::EnterInsertMode);
    let (grown, at) = add_row(ctx.table(), index);
    write_table(editor, ctx, &grown, at);
}

/// `D`: delete from the cursor to the end of the cell; `C` also enters
/// insert mode. The text goes to the register.
fn delete_to_cell_end(ctx: &TableCtx, editor: &mut Editor, change: bool) {
    let (line, col) = (editor.cursor_line(), editor.cursor_col());
    let end = cell_end(ctx.text(), ctx.pos().cell());
    if change {
        editor.execute(Command::EnterInsertMode);
    }
    if col < end {
        let gone: String = ctx.text().chars().skip(col).take(end - col).collect();
        editor.buf().delete_at(line, col, line, end);
        editor.set_register(gone, false, false);
    }
    editor.place_cursor(line, col);
}
