//! Table keys that change the columns: `|` splits a cell, Backspace and
//! Delete at a cell's edge merge two columns (the second press confirms),
//! and Esc aligns the table when insert mode ends.

use txv_core::message::Message;
use txv_edit::editor::Editor;
use txv_widgets::CM_STATUS_MESSAGE;

use super::delegate::KairnDelegate;
use super::md_table_cells::write_table;
use super::md_table_ctx::TableCtx;
use super::md_table_keys::{KeyEnv, Outcome};
use crate::md_table::ops_columns::{merge_columns, split_cell};
use crate::md_table::split::cell_spans;
use crate::md_table::table_key::TableKey;

impl KairnDelegate {
    pub(super) fn column_key(&mut self, tk: TableKey, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv) -> Outcome {
        match tk {
            TableKey::Pipe => self.pipe_key(ctx, editor, env),
            TableKey::Backspace => self.merge_key(ctx, editor, env, Edge::Start),
            TableKey::Delete => self.merge_key(ctx, editor, env, Edge::End),
            TableKey::Literal => {
                self.md_tables.set_literal(true);
                Outcome::Done
            }
            _ => {
                // Escape: align the table, then the editor leaves insert mode.
                write_table(editor, ctx, ctx.table(), ctx.pos());
                Outcome::Pass
            }
        }
    }

    /// `|`: split the cell at the cursor into two columns. After Ctrl-V, or
    /// right after a backslash, it is a pipe in the text.
    fn pipe_key(&mut self, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv) -> Outcome {
        let pos = ctx.pos();
        if env.literal {
            insert_text(editor, "\\|");
            return Outcome::Done;
        }
        let before = ctx.text().chars().nth(ctx.col().wrapping_sub(1));
        if before == Some('\\') || ctx.line() == 1 || typing_open_row(ctx) {
            return Outcome::Pass;
        }
        if let Some((table, at)) = split_cell(ctx.table(), pos) {
            write_table(editor, ctx, &table, at);
            return Outcome::Done;
        }
        Outcome::Pass
    }

    /// Backspace at a cell's start or Delete at its end: the first press
    /// marks the column line, the second merges the two columns.
    fn merge_key(&mut self, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv, edge: Edge) -> Outcome {
        if ctx.text().trim().chars().all(|c| c == '|') {
            // A new row that is only pipes: Backspace deletes a pipe.
            return Outcome::Pass;
        }
        let pos = ctx.pos();
        let spans = cell_spans(ctx.text());
        let Some(span) = spans.get(pos.cell()) else {
            return Outcome::Pass;
        };
        let at_edge = match edge {
            Edge::Start => pos.offset() == 0,
            Edge::End => pos.offset() >= span.len(),
        };
        if !at_edge {
            return Outcome::Pass;
        }
        let right = match edge {
            Edge::Start => pos.cell(),
            Edge::End => pos.cell() + 1,
        };
        if right == 0 || right >= ctx.table().ncols() {
            self.status("No column on that side to merge with");
            return Outcome::Done;
        }
        if env.merge == Some(right) {
            self.merge_columns_at(ctx, editor, right);
        } else {
            self.md_tables.set_merge_mark(Some(right));
            self.dirty = true;
            let key = if edge == Edge::Start {
                "Backspace"
            } else {
                "Delete"
            };
            self.status(&format!("{key} again merges the columns"));
        }
        Outcome::Done
    }

    fn merge_columns_at(&mut self, ctx: &TableCtx, editor: &mut Editor, right: usize) {
        if let Some((table, at)) = merge_columns(ctx.table(), right, ctx.line()) {
            write_table(editor, ctx, &table, at);
        }
    }

    pub(super) fn status(&mut self, text: &str) {
        let msg = Message::info("md-table", text);
        self.emit(CM_STATUS_MESSAGE, Some(Box::new(msg)));
    }
}

/// True when the cursor is at the end of a row that has no closing pipe yet:
/// the user is typing the row out (`| apples | 3 |`), so a pipe is part of
/// the text and does not split a column.
fn typing_open_row(ctx: &TableCtx) -> bool {
    let text = ctx.text();
    let at_end = ctx.col() >= text.chars().count();
    at_end && !text.trim_end().ends_with('|')
}

/// Which edge of the cell the key acts on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Start,
    End,
}

fn insert_text(editor: &mut Editor, text: &str) {
    let (line, col) = (editor.cursor_line(), editor.cursor_col());
    editor.buf().insert_at(line, col, text);
    editor.place_cursor(line, col + text.chars().count());
}
