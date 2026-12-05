//! Classes `md-table.normal` and `md-table.insert`: the keys that act on a
//! rendered Markdown table (cells, rows, columns). Keys they do not bind
//! are the editor's.

use std::sync::LazyLock;

use txv_core::keymap::{ActionMeta, Lookup};
use txv_core::prelude::KeyEvent;

use super::action_source::ActionSource;
use super::bind_target::BindTarget;
use super::class_bindings::{ClassBindings, ClassWithKeys};
use super::shared::SharedBindings;
use crate::md_table::table_key::{table_default_keys, table_key_named, TableKey, TABLE_ACTIONS};

pub const MD_TABLE_NORMAL: &str = "md-table.normal";
pub const MD_TABLE_INSERT: &str = "md-table.insert";

static NORMAL_KEYS: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| table_default_keys(false));
static INSERT_KEYS: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| table_default_keys(true));

fn table_actions() -> Vec<ActionMeta> {
    TABLE_ACTIONS.iter().map(|(n, h, _)| ActionMeta::new(*n, *h)).collect()
}

/// Table keys run only table actions: the editor handles everything else.
fn class(name: &str) -> ClassBindings {
    ClassBindings::new(name, ActionSource::Only(table_actions()))
}

pub fn md_table_normal_class() -> ClassWithKeys {
    (class(MD_TABLE_NORMAL), NORMAL_KEYS.as_slice())
}

pub fn md_table_insert_class() -> ClassWithKeys {
    (class(MD_TABLE_INSERT), INSERT_KEYS.as_slice())
}

/// What `key` does in a table, in insert or normal mode (live bindings).
pub fn table_key(bindings: &SharedBindings, key: &KeyEvent, insert: bool) -> Option<TableKey> {
    let class = if insert {
        MD_TABLE_INSERT
    } else {
        MD_TABLE_NORMAL
    };
    bindings
        .read(|reg| match reg.class(class).ok()?.table().lookup(&[*key]) {
            Lookup::Action(BindTarget::Action { name, .. }) => table_key_named(name),
            _ => None,
        })
        .flatten()
}
