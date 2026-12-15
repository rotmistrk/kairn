//! What the status bar shows of the key bindings, from the layout
//! (`statusbar show`), the bindings and the dispatcher's state.
//!
//! No sequence typed: the listed commands and prefixes of the active
//! classes (`global` and the focused view's), folded by prefix.
//!
//! A sequence typed: its continuations, `%k` being the keys still to
//! press. A listed prefix opens as a menu of all its bindings with a
//! "win:" header; otherwise only listed commands show (all of them when
//! none is listed, so a sequence is never typed blind).

use txv_core::keymap::KeySeq;
use txv_core::prelude::KeyEvent;

use super::defaults::GLOBAL;
use super::key_context::KeyContext;
use super::registry::BindingRegistry;
use super::shown::Shown;
use super::status_collect::{listed, menu};
use super::status_fold::fold;
use super::status_item::StatusItem;
use super::status_layout::StatusLayout;
use super::status_line::StatusLine;
use super::verbosity::LabelForm;

/// The key labels to show now.
pub fn compose(reg: &BindingRegistry, layout: &StatusLayout, ctx: &KeyContext) -> StatusLine {
    match ctx.pending() {
        Some((class, typed)) => opened(reg, layout, class, typed),
        None => {
            let items = written(fold(reg, top_items(reg, layout, ctx), 0), 0);
            StatusLine::bar(items, layout.verbosity())
        }
    }
}

fn top_items(reg: &BindingRegistry, layout: &StatusLayout, ctx: &KeyContext) -> Vec<Shown> {
    let mut classes = vec![GLOBAL];
    classes.extend(ctx.view_classes().iter().map(String::as_str));
    listed(reg, layout, &classes, &[])
}

/// The menu of the half-typed `typed` in `class`.
fn opened(reg: &BindingRegistry, layout: &StatusLayout, class: &str, typed: &[KeyEvent]) -> StatusLine {
    let header = listed_prefix_id(reg, layout, class, typed);
    let mut items = match header {
        Some(_) => Vec::new(),
        None => listed(reg, layout, &[class], typed),
    };
    if items.is_empty() {
        items = menu(reg, layout, class, typed);
    }
    let items = written(fold(reg, items, typed.len()), typed.len());
    StatusLine::menu(header.map(|id| format!("{id}:")), items)
}

/// The id of the prefix `typed` of `class` when the layout lists it.
fn listed_prefix_id(reg: &BindingRegistry, layout: &StatusLayout, class: &str, typed: &[KeyEvent]) -> Option<String> {
    let seq = KeySeq::from_keys(typed);
    let entry = reg.class(class).ok()?;
    let prefix = entry.prefixes().iter().find(|p| *p.seq() == seq)?;
    let id = prefix.id()?;
    layout.entries().iter().any(|e| e.name() == id).then(|| id.to_string())
}

fn written(items: Vec<Shown>, typed: usize) -> Vec<StatusItem> {
    items
        .iter()
        .map(|s| {
            StatusItem::new(s.text(typed, LabelForm::Expanded), s.priority())
                .with_form(LabelForm::Compact, s.text(typed, LabelForm::Compact))
                .with_form(LabelForm::Abbr, s.text(typed, LabelForm::Abbr))
        })
        .collect()
}
