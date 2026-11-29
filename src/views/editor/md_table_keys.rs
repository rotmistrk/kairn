//! Keys inside a rendered Markdown table: moving between cells, adding
//! rows and columns, merging columns. The editor's own keys handle
//! everything else.

use txv_core::event::{KeyCode, KeyEvent};
use txv_core::prelude::*;
use txv_edit::editor::keymap::EditorMode;
use txv_edit::editor::Editor;

use super::delegate::KairnDelegate;
use super::md_table_ctx::TableCtx;
use crate::md_table::table_key::{classify, TableKey};

/// What a table key handler did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    /// Not ours: the editor handles the key.
    Pass,
    /// Handled.
    Done,
}

/// Mode and pending state a key is handled in.
pub(super) struct KeyEnv {
    pub(super) insert: bool,
    /// The column whose left line the last key marked for merging.
    pub(super) merge: Option<usize>,
    /// The key before was Ctrl-V.
    pub(super) literal: bool,
    pub(super) count: usize,
}

impl KairnDelegate {
    pub(crate) fn handle_table_key(&mut self, key: &KeyEvent, editor: &mut Editor) -> Option<HandleResult> {
        if !self.is_markdown() || !self.md_tables.rendered() {
            return None;
        }
        let insert = match editor.mode() {
            EditorMode::Insert => true,
            EditorMode::Normal => false,
            _ => return None,
        };
        let env = self.take_key_env(insert, editor);
        let mods = key.modifiers();
        if !insert && (editor.keymap().has_pending_key() || count_digit(key, editor)) {
            return None;
        }
        let tk = classify(key.code(), mods.alt(), mods.ctrl(), insert)?;
        let ctx = self.md_tables.context(editor)?;
        let outcome = self.run_table_key(tk, &ctx, editor, &env);
        (outcome == Outcome::Done).then_some(HandleResult::Consumed)
    }

    /// Read and clear the merge mark and literal flag: any key but the
    /// one that confirms them cancels them.
    fn take_key_env(&mut self, insert: bool, editor: &Editor) -> KeyEnv {
        let merge = self.md_tables.merge_mark();
        if merge.is_some() {
            self.md_tables.set_merge_mark(None);
            self.dirty = true;
        }
        let literal = self.md_tables.literal();
        self.md_tables.set_literal(false);
        KeyEnv {
            insert,
            merge,
            literal,
            count: editor.keymap().peek_count().unwrap_or(1),
        }
    }

    fn run_table_key(&mut self, tk: TableKey, ctx: &TableCtx, editor: &mut Editor, env: &KeyEnv) -> Outcome {
        match tk {
            TableKey::NextCell | TableKey::PrevCell | TableKey::RowDown | TableKey::Break => {
                self.cell_key(tk, ctx, editor, env)
            }
            TableKey::Pipe | TableKey::Backspace | TableKey::Delete | TableKey::Literal | TableKey::Leave => {
                self.column_key(tk, ctx, editor, env)
            }
            TableKey::OpenBelow
            | TableKey::OpenAbove
            | TableKey::AppendCell
            | TableKey::InsertCell
            | TableKey::DeleteCell
            | TableKey::ChangeCell => self.normal_key(tk, ctx, editor),
            _ => self.move_key(tk, ctx, editor, env),
        }
    }
}

/// `0` after other digits belongs to a count, not to "row start".
fn count_digit(key: &KeyEvent, editor: &Editor) -> bool {
    key.code() == KeyCode::Char('0') && editor.keymap().peek_count().is_some()
}
