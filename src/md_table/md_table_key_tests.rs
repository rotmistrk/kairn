// Marker for mcp-lint: #[cfg(test)]
//! The default table keys (classes `md-table.normal` / `md-table.insert`).

use txv_core::event::{KeyCode, KeyEvent, KeyMod};

use super::table_key::TableKey;
use crate::keymap::{default_bindings, table_key};

/// What `code` with `alt` / `ctrl` does by default, in insert mode or not.
fn classify(code: KeyCode, alt: bool, ctrl: bool, insert: bool) -> Option<TableKey> {
    let mods = if alt {
        KeyMod::ALT
    } else {
        KeyMod::NONE
    };
    let mods = if ctrl {
        mods.with_ctrl()
    } else {
        mods
    };
    table_key(&default_bindings(), &KeyEvent::new(code, mods), insert)
}

fn normal(ch: char) -> Option<TableKey> {
    classify(KeyCode::Char(ch), false, false, false)
}

fn insert(code: KeyCode) -> Option<TableKey> {
    classify(code, false, false, true)
}

#[test]
fn tab_and_enter_work_in_both_modes() {
    assert_eq!(classify(KeyCode::Tab, false, false, false), Some(TableKey::NextCell));
    assert_eq!(insert(KeyCode::BackTab), Some(TableKey::PrevCell));
    assert_eq!(insert(KeyCode::Enter), Some(TableKey::RowDown));
    assert_eq!(classify(KeyCode::Enter, false, false, false), Some(TableKey::RowDown));
}

#[test]
fn alt_enter_breaks_the_line_in_insert_mode_only() {
    assert_eq!(classify(KeyCode::Enter, true, false, true), Some(TableKey::Break));
    assert_eq!(classify(KeyCode::Enter, true, false, false), Some(TableKey::RowDown));
}

#[test]
fn letters_are_table_keys_in_normal_mode_only() {
    assert_eq!(normal('o'), Some(TableKey::OpenBelow));
    assert_eq!(normal('j'), Some(TableKey::Down));
    assert_eq!(normal('0'), Some(TableKey::RowStart));
    assert_eq!(insert(KeyCode::Char('o')), None);
    assert_eq!(insert(KeyCode::Char('j')), None);
    assert_eq!(normal('x'), None);
}

#[test]
fn pipe_and_literal_are_insert_keys() {
    assert_eq!(insert(KeyCode::Char('|')), Some(TableKey::Pipe));
    assert_eq!(classify(KeyCode::Char('v'), false, true, true), Some(TableKey::Literal));
    assert_eq!(normal('|'), None);
    assert_eq!(classify(KeyCode::Char('o'), false, true, false), None);
}

#[test]
fn backspace_delete_and_escape_are_insert_keys() {
    assert_eq!(insert(KeyCode::Backspace), Some(TableKey::Backspace));
    assert_eq!(insert(KeyCode::Delete), Some(TableKey::Delete));
    assert_eq!(insert(KeyCode::Esc), Some(TableKey::Leave));
    assert_eq!(classify(KeyCode::Esc, false, false, false), None);
}
