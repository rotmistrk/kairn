//! Folding: commands that share a prefix show as the prefix.
//!
//! A command folds into a listed prefix it starts with. Otherwise two or
//! more commands whose next key is the same fold into that key (declared
//! with `keymap prefix` or not). A `-solo` command never folds.

use txv_core::keymap::KeySeq;

use super::registry::BindingRegistry;
use super::shown::Shown;
use super::shown_kind::ShownKind;

/// (class, prefix keys) of a group of commands.
type GroupKey = (String, KeySeq);

/// `items` with the commands folded, `typed` keys being pressed already.
/// A fold takes the place of its first command.
pub fn fold(reg: &BindingRegistry, items: Vec<Shown>, typed: usize) -> Vec<Shown> {
    let listed: Vec<GroupKey> = items
        .iter()
        .filter(|s| s.kind() == ShownKind::Prefix)
        .map(|s| (s.class().to_string(), s.seq().clone()))
        .collect();
    let groups: Vec<GroupKey> = items
        .iter()
        .filter(|s| !in_listed(&listed, s))
        .filter_map(|s| group_of(s, typed))
        .collect();
    let mut out = Vec::new();
    let mut folded: Vec<GroupKey> = Vec::new();
    for item in items {
        if in_listed(&listed, &item) {
            continue;
        }
        let group = group_of(&item, typed).filter(|g| groups.iter().filter(|x| *x == g).count() >= 2);
        let Some(group) = group else {
            out.push(item);
            continue;
        };
        if !folded.contains(&group) {
            if let Some(prefix) = prefix_item(reg, &group) {
                out.push(prefix);
            }
            folded.push(group);
        }
    }
    out
}

/// True for a command that a listed prefix starts.
fn in_listed(listed: &[GroupKey], item: &Shown) -> bool {
    foldable(item)
        && listed
            .iter()
            .any(|(class, seq)| class == item.class() && seq.is_strict_prefix_of(item.seq().keys()))
}

/// The group a command could fold into: its keys up to the next one.
fn group_of(item: &Shown, typed: usize) -> Option<GroupKey> {
    let keys = item.seq().keys();
    if !foldable(item) || keys.len() <= typed + 1 {
        return None;
    }
    let prefix = keys.get(..=typed)?;
    Some((item.class().to_string(), KeySeq::from_keys(prefix)))
}

fn foldable(item: &Shown) -> bool {
    item.kind() == ShownKind::Command && !item.is_solo()
}

fn prefix_item(reg: &BindingRegistry, group: &GroupKey) -> Option<Shown> {
    let (class, seq) = group;
    match reg.class(class) {
        Ok(entry) => Some(Shown::prefix(entry, seq)),
        Err(e) => {
            log::warn!("status bar: prefix {seq} of '{class}': {e}");
            None
        }
    }
}
