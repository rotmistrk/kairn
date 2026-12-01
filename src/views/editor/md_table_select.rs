//! Selecting in a rendered table: `v` stays inside a cell, `V` takes whole
//! rows, Ctrl-V takes whole columns. `d`, `y` and `p`/`P` act on them.

use txv_core::event::{KeyCode, KeyEvent};
use txv_edit::editor::command::Command;
use txv_edit::editor::Editor;

use super::delegate::KairnDelegate;
use super::md_col_select::ColSelect;
use super::md_table_apply::apply_table_edit;
use super::md_table_cells::write_table;
use super::md_table_ctx::TableCtx;
use super::md_table_keys::Outcome;
use crate::md_table::cell_nav::cell_start;
use crate::md_table::cell_pos::CellPos;
use crate::md_table::ops_select::{delete_columns, insert_columns, take_columns};
use crate::md_table::split::cell_spans;
use crate::md_table::table_edit::TableEdit;
use crate::md_table::table_key::{classify, TableKey};

/// Keys that act on the selection and so must see whole rows.
const ROW_OPERATORS: &str = "dyxcDXYsSCRpP";

impl KairnDelegate {
    /// `v`: motions stay inside the cell the selection started in.
    pub(super) fn stream_select_key(&mut self, key: &KeyEvent, editor: &mut Editor) -> Outcome {
        let mods = key.modifiers();
        let motion = classify(key.code(), mods.alt(), mods.ctrl(), false).filter(is_motion);
        let (Some(tk), Some((anchor_line, anchor_col))) = (motion, editor.visual_anchor()) else {
            return Outcome::Pass;
        };
        let Some(ctx) = self.md_tables.context(editor) else {
            return Outcome::Pass;
        };
        let line = editor.cursor_line();
        let steps = editor.keymap().peek_count().unwrap_or(1);
        editor.keymap_mut().count();
        let cell = CellPos::at(ctx.text(), ctx.line(), anchor_col).cell();
        let spans = cell_spans(ctx.text());
        let (Some(span), true) = (spans.get(cell), anchor_line == line) else {
            return Outcome::Done;
        };
        let target = self.motion_target(tk, &ctx, editor, steps, false);
        if let Some((target_line, col)) = target.filter(|(l, _)| *l == line) {
            let last = span.end.saturating_sub(1).max(span.start);
            editor.place_cursor(target_line, col.clamp(span.start, last));
        }
        Outcome::Done
    }

    /// `V`: before an operator, a selection that touches the header or the
    /// delimiter row grows to take both.
    pub(super) fn row_select_key(&mut self, key: &KeyEvent, editor: &mut Editor) -> Outcome {
        let KeyCode::Char(ch) = key.code() else {
            return Outcome::Pass;
        };
        if !ROW_OPERATORS.contains(ch) {
            return Outcome::Pass;
        }
        let (Some(ctx), Some((anchor_line, anchor_col))) = (self.md_tables.context(editor), editor.visual_anchor())
        else {
            return Outcome::Pass;
        };
        let (first, cursor) = (ctx.first(), editor.cursor_line());
        let last = first + ctx.lines().len() - 1;
        if anchor_line < first || anchor_line > last {
            return Outcome::Pass;
        }
        let (lo, hi) = (anchor_line.min(cursor) - first, anchor_line.max(cursor) - first);
        if lo > 1 {
            return Outcome::Pass;
        }
        let hi = hi.max(1) + first;
        let (new_anchor, new_cursor) = if anchor_line <= cursor {
            (first, hi)
        } else {
            (hi, first)
        };
        editor.set_visual_anchor(Some((new_anchor, anchor_col)));
        editor.place_cursor(new_cursor, editor.cursor_col());
        Outcome::Pass
    }

    /// Ctrl-V: start selecting columns at the cursor's column.
    pub(super) fn start_column_select(&mut self, ctx: &TableCtx, editor: &mut Editor) -> Outcome {
        self.md_tables
            .set_col_select(Some(ColSelect::new(ctx.first(), ctx.pos().cell())));
        editor.keymap_mut().count();
        self.status("COLUMNS: h l extend, d delete, y yank, Esc cancel");
        self.dirty = true;
        Outcome::Done
    }

    /// A key while columns are selected.
    pub(super) fn column_select_key(&mut self, key: &KeyEvent, editor: &mut Editor) -> Outcome {
        let Some(sel) = self.md_tables.col_select() else {
            return Outcome::Pass;
        };
        let ctx = self.md_tables.context(editor).filter(|c| c.first() == sel.first());
        let Some(ctx) = ctx else {
            self.md_tables.set_col_select(None);
            self.dirty = true;
            return Outcome::Pass;
        };
        let last = ctx.table().ncols().saturating_sub(1);
        let next = match (key.code(), key.modifiers().ctrl()) {
            (KeyCode::Esc, _) | (KeyCode::Char('v'), true) => None,
            (KeyCode::Left | KeyCode::Char('h' | 'b'), false) => Some(sel.with_cursor(sel.cursor().saturating_sub(1))),
            (KeyCode::Right | KeyCode::Char('l' | 'w' | 'e'), false) => {
                Some(sel.with_cursor((sel.cursor() + 1).min(last)))
            }
            (KeyCode::Home | KeyCode::Char('0'), false) => Some(sel.with_cursor(0)),
            (KeyCode::End | KeyCode::Char('$'), false) => Some(sel.with_cursor(last)),
            (KeyCode::Char('o'), false) => Some(sel.swapped()),
            (KeyCode::Char('y'), false) => return self.take_selected_columns(&ctx, sel, editor, false),
            (KeyCode::Char('d' | 'x' | 'c'), false) => return self.take_selected_columns(&ctx, sel, editor, true),
            _ => Some(sel),
        };
        self.md_tables.set_col_select(next);
        if let Some(sel) = next {
            let col = cell_start(ctx.text(), sel.cursor());
            editor.place_cursor(ctx.first() + ctx.line(), col);
        }
        self.dirty = true;
        Outcome::Done
    }

    /// `y` / `d` on the selected columns: keep them for `p`, and for `d`
    /// take them out of the table (the whole table goes with the last one).
    fn take_selected_columns(&mut self, ctx: &TableCtx, sel: ColSelect, editor: &mut Editor, cut: bool) -> Outcome {
        let (lo, hi) = sel.range();
        let clip = take_columns(ctx.table(), lo, hi);
        editor.set_register(clip.text(), false, false);
        let width = clip.width();
        self.md_tables.set_clip(Some(clip));
        self.md_tables.set_col_select(None);
        self.dirty = true;
        if cut {
            match delete_columns(ctx.table(), lo, hi) {
                Some(table) => {
                    let at = CellPos::new(ctx.line(), lo.min(table.ncols() - 1), 0);
                    write_table(editor, ctx, &table, at);
                }
                None => apply_table_edit(editor, ctx.first(), ctx.lines(), &TableEdit::new(Vec::new(), (0, 0))),
            }
        }
        let verb = if cut {
            "Deleted"
        } else {
            "Yanked"
        };
        self.status(&format!("{verb} {width} column(s); p pastes them right, P left"));
        Outcome::Done
    }

    /// `p` / `P` in a table: columns just yanked go right / left of the
    /// cursor's column; rows go under / above the row (never between the
    /// header and the delimiter row).
    pub(super) fn paste_key(&mut self, before: bool, ctx: &TableCtx, editor: &mut Editor) -> Outcome {
        let fresh = self.md_tables.clip().filter(|c| c.text() == editor.register()).cloned();
        if let Some(clip) = fresh {
            let at = ctx.pos().cell() + usize::from(!before);
            let table = insert_columns(ctx.table(), at, &clip);
            write_table(editor, ctx, &table, CellPos::new(ctx.line(), at, 0));
            self.status(&format!("Pasted {} column(s)", clip.width()));
            return Outcome::Done;
        }
        let into_head = (!before && ctx.line() < 2) || (before && ctx.line() == 1);
        if !editor.register_linewise() || !into_head {
            return Outcome::Pass;
        }
        editor.place_cursor(ctx.first() + 1, 0);
        editor.execute(Command::Paste);
        Outcome::Done
    }
}

/// Motions a stream selection may use.
fn is_motion(tk: &TableKey) -> bool {
    matches!(
        tk,
        TableKey::Left
            | TableKey::Right
            | TableKey::Up
            | TableKey::Down
            | TableKey::CellStart
            | TableKey::CellEnd
            | TableKey::RowStart
            | TableKey::RowEnd
            | TableKey::WordStart
            | TableKey::WordBack
            | TableKey::WordEnd
    )
}
