//! Editing a Markdown table with the keys a user presses, and reading the
//! result back from the saved file.
#![allow(dead_code)]

use std::mem::take;

use txv_core::event::{KeyCode, KeyMod};

use crate::fixtures::keys::{escape, key, keys};
use crate::fixtures::session::Session;

pub fn tab(s: &mut Session) {
    key(&mut s.h, KeyCode::Tab, KeyMod::default());
}

pub fn back_tab(s: &mut Session) {
    key(&mut s.h, KeyCode::BackTab, KeyMod::default());
}

pub fn enter(s: &mut Session) {
    key(&mut s.h, KeyCode::Enter, KeyMod::default());
}

pub fn alt_enter(s: &mut Session) {
    key(&mut s.h, KeyCode::Enter, KeyMod::ALT);
}

pub fn backspace(s: &mut Session) {
    key(&mut s.h, KeyCode::Backspace, KeyMod::default());
}

pub fn delete(s: &mut Session) {
    key(&mut s.h, KeyCode::Delete, KeyMod::default());
}

pub fn ctrl_v(s: &mut Session) {
    key(&mut s.h, KeyCode::Char('v'), KeyMod::CTRL);
}

/// `n` Tab presses.
pub fn tabs(s: &mut Session, n: usize) {
    for _ in 0..n {
        tab(s);
    }
}

/// Insert `text` at the start of the cell under the cursor, then leave
/// insert mode.
pub fn type_at_cell_start(s: &mut Session, text: &str) {
    keys(&mut s.h, "I");
    keys(&mut s.h, text);
    escape(&mut s.h);
}

/// Append `text` to the cell under the cursor, then leave insert mode.
pub fn type_at_cell_end(s: &mut Session, text: &str) {
    keys(&mut s.h, "A");
    keys(&mut s.h, text);
    escape(&mut s.h);
}

/// The lines of the saved file that belong to a table.
pub fn saved_table(s: &mut Session) -> Vec<String> {
    s.saved()
        .lines()
        .filter(|l| l.starts_with('|'))
        .map(str::to_string)
        .collect()
}

/// Cells of a table line, trimmed; `\|` stays inside its cell.
pub fn cells(line: &str) -> Vec<String> {
    let mut done: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut chars = line.trim().trim_start_matches('|').chars();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' => {
                cell.push(ch);
                cell.extend(chars.next());
            }
            '|' => done.push(take(&mut cell)),
            _ => cell.push(ch),
        }
    }
    if !cell.trim().is_empty() {
        done.push(cell);
    }
    done.into_iter().map(|c| c.trim().to_string()).collect()
}
