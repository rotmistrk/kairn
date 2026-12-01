//! Table keys that only move the cursor: h/l and the arrows step across
//! cells, j/k by screen row inside wrapped cells, Home/End and 0/$ to the
//! edges of the cell or row.

use txv_edit::editor::Editor;

use super::delegate::KairnDelegate;
use super::md_table_ctx::TableCtx;
use super::md_table_keys::{KeyEnv, Outcome};
use crate::md_table::cell_nav::{cell_end, cell_start, step_left, step_right};
use crate::md_table::cell_words::{word_move, WordMotion};
use crate::md_table::table_key::TableKey;

impl KairnDelegate {
    pub(super) fn move_key(&mut self, tk: TableKey, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv) -> Outcome {
        let steps = if env.insert {
            1
        } else {
            env.count
        };
        let here = (ctx.first() + ctx.line(), ctx.col());
        let target = self.motion_target(tk, ctx, editor, steps, env.insert);
        let vertical = matches!(tk, TableKey::Up | TableKey::Down);
        if target.is_none() && vertical {
            return Outcome::Pass;
        }
        if !env.insert {
            editor.keymap_mut().count();
        }
        let (line, col) = target.unwrap_or(here);
        editor.place_cursor(line, col);
        Outcome::Done
    }

    /// Where the motion `tk`, repeated `steps` times, takes the cursor
    /// (document line, column); None when it cannot move.
    pub(super) fn motion_target(
        &self,
        tk: TableKey,
        ctx: &TableCtx,
        editor: &Editor,
        steps: usize,
        insert: bool,
    ) -> Option<(usize, usize)> {
        match tk {
            TableKey::Left | TableKey::Right => self.step_cells(ctx, tk == TableKey::Right, steps, insert),
            TableKey::Up | TableKey::Down => self.step_rows(ctx, editor, tk == TableKey::Down, steps),
            TableKey::WordStart | TableKey::WordBack | TableKey::WordEnd => word_target(ctx, tk, steps),
            _ => Some((ctx.first() + ctx.line(), edge_col(tk, ctx, insert))),
        }
    }

    /// `steps` cells left or right along the row; None when not even one
    /// step is possible.
    fn step_cells(&self, ctx: &TableCtx, right: bool, steps: usize, insert: bool) -> Option<(usize, usize)> {
        let step = if right {
            step_right
        } else {
            step_left
        };
        let mut col = ctx.col();
        let mut moved = false;
        for _ in 0..steps {
            match step(ctx.text(), col, insert) {
                Some(next) => {
                    col = next;
                    moved = true;
                }
                None => break,
            }
        }
        moved.then_some((ctx.first() + ctx.line(), col))
    }

    /// `steps` screen rows up or down; None when the cursor cannot leave
    /// its row (the editor then moves out of the table as usual).
    fn step_rows(&self, ctx: &TableCtx, editor: &Editor, down: bool, steps: usize) -> Option<(usize, usize)> {
        let mut at = (ctx.first() + ctx.line(), ctx.col());
        let mut moved = false;
        for _ in 0..steps {
            let here = TableCtx::new(ctx.first(), ctx.lines().to_vec(), at.0 - ctx.first(), at.1)?;
            match self.md_tables.vertical(editor, &here, down) {
                Some(next) => {
                    at = next;
                    moved = true;
                }
                None => break,
            }
        }
        moved.then_some(at)
    }
}

/// The column Home/End/0/$ go to.
fn edge_col(tk: TableKey, ctx: &TableCtx, insert: bool) -> usize {
    let cell = ctx.pos().cell();
    let last_cell = ctx.table().ncols().saturating_sub(1);
    let (text, at_end) = (ctx.text(), matches!(tk, TableKey::CellEnd | TableKey::RowEnd));
    let k = match tk {
        TableKey::RowStart => 0,
        TableKey::RowEnd => last_cell,
        _ => cell,
    };
    if !at_end {
        return cell_start(text, k);
    }
    let end = cell_end(text, k);
    if insert {
        end
    } else {
        end.saturating_sub(1).max(cell_start(text, k))
    }
}

/// Where `steps` word motions take the cursor, in document coordinates;
/// None when the first one cannot move (end of the table).
fn word_target(ctx: &TableCtx, tk: TableKey, steps: usize) -> Option<(usize, usize)> {
    let motion = match tk {
        TableKey::WordBack => WordMotion::Back,
        TableKey::WordEnd => WordMotion::End,
        _ => WordMotion::Start,
    };
    let mut at = (ctx.line(), ctx.col());
    let mut moved = false;
    for _ in 0..steps {
        match word_move(ctx.lines(), at.0, at.1, motion) {
            Some(next) => {
                at = next;
                moved = true;
            }
            None => break,
        }
    }
    moved.then_some((ctx.first() + at.0, at.1))
}
