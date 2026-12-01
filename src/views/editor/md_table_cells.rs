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
            _ => return self.row_down_key(ctx, editor, env.insert),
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

    /// Enter: the same column of the next row. After the last row it opens
    /// a plain line under the table, as `o` does (a `|` first in that line
    /// makes it a row); in normal mode there the editor moves on as usual.
    fn row_down_key(&mut self, ctx: &TableCtx, editor: &mut Editor, insert: bool) -> Outcome {
        let cell = ctx.pos().cell();
        if let Some(next) = row_below(ctx.line(), ctx.lines().len()) {
            write_table(editor, ctx, ctx.table(), CellPos::new(next, cell, 0));
            return Outcome::Done;
        }
        if !insert {
            return Outcome::Pass;
        }
        write_table(editor, ctx, ctx.table(), ctx.pos());
        open_line_below(editor, ctx.first() + ctx.lines().len() - 1);
        Outcome::Done
    }
}

/// Write `table` aligned into the buffer with the cursor at `pos`.
pub(super) fn write_table(editor: &mut Editor, ctx: &TableCtx, table: &MdTable, pos: CellPos) {
    let edit = ctx.edit(table, pos);
    apply_table_edit(editor, ctx.first(), ctx.lines(), &edit);
}

/// A new empty line after document line `last`, with the cursor on it.
fn open_line_below(editor: &mut Editor, last: usize) {
    let len = editor.buf().line_len(last);
    let crlf = editor.buf().line(last).is_some_and(|l| l.ends_with('\r'));
    let eol = if crlf {
        "\r\n"
    } else {
        "\n"
    };
    let at = len - usize::from(crlf);
    editor.buf().insert_at(last, at, eol);
    editor.place_cursor(last + 1, 0);
}

/// Alt-Enter: a line break inside the cell.
fn insert_break(editor: &mut Editor) {
    const BREAK: &str = "<br>";
    let (line, col) = (editor.cursor_line(), editor.cursor_col());
    editor.buf().insert_at(line, col, BREAK);
    editor.place_cursor(line, col + BREAK.chars().count());
}
