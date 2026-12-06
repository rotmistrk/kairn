//! Which bindings the status bar shows: the listed ones (`statusbar show`)
//! of the active classes, or every continuation of an opened menu.

use txv_core::keymap::KeySeq;
use txv_core::prelude::KeyEvent;

use super::bind_target::BindTarget;
use super::class_bindings::ClassBindings;
use super::registry::BindingRegistry;
use super::shown::Shown;
use super::shown_kind::ShownKind;
use super::status_entry::StatusEntry;
use super::status_layout::StatusLayout;

/// The listed commands and prefixes of `classes` that continue `typed`
/// (nothing typed: all of them), in the order of the layout.
pub fn listed(reg: &BindingRegistry, layout: &StatusLayout, classes: &[&str], typed: &[KeyEvent]) -> Vec<Shown> {
    let typed = KeySeq::from_keys(typed);
    let mut out = Vec::new();
    for entry in layout.entries() {
        if let Some(prefix) = listed_prefix(reg, entry, classes, &typed) {
            push_new(&mut out, prefix);
            continue;
        }
        for class in classes.iter().filter_map(|c| reg.class(c).ok()) {
            for shown in commands(class, entry, &typed) {
                push_new(&mut out, shown);
            }
        }
    }
    out
}

/// Every binding of `class` that continues `typed`, labelled as listed
/// when the layout lists it.
pub fn menu(reg: &BindingRegistry, layout: &StatusLayout, class: &str, typed: &[KeyEvent]) -> Vec<Shown> {
    let Ok(entry) = reg.class(class) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (seq, target) in entry.table().continuations(typed) {
        let name = target.to_string();
        let shown = Shown::command(class, seq, &name);
        let shown = match layout.entries().iter().find(|e| e.matches(&name)) {
            Some(listed) => shown.listed_as(listed),
            None => shown,
        };
        out.push(shown.or_labels(entry.labels_of(seq)));
    }
    out
}

/// The prefix whose id `entry` names, when its class is active, it
/// continues `typed` and some binding still starts with it.
fn listed_prefix(reg: &BindingRegistry, entry: &StatusEntry, classes: &[&str], typed: &KeySeq) -> Option<Shown> {
    let (class, decl) = reg.prefix_by_id(entry.name())?;
    if !classes.contains(&class) || !typed.is_strict_prefix_of(decl.seq().keys()) {
        return None;
    }
    let class = reg.class(class).ok()?;
    if class.table().continuations(decl.seq().keys()).is_empty() {
        return None;
    }
    Some(Shown::prefix(class, decl.seq()).listed_as(entry))
}

/// The bindings of `class` to commands `entry` matches (first key each).
fn commands(class: &ClassBindings, entry: &StatusEntry, typed: &KeySeq) -> Vec<Shown> {
    let mut out: Vec<Shown> = Vec::new();
    for (seq, target) in class.table().entries() {
        let Some(name) = command_name(target) else {
            continue;
        };
        if !entry.matches(name) || !typed.is_strict_prefix_of(seq.keys()) {
            continue;
        }
        let shown = Shown::command(class.name(), seq, name).listed_as(entry);
        push_new(&mut out, shown.or_labels(class.labels_of(seq)));
    }
    out
}

/// What a `statusbar show` entry names a binding by: its action, or the
/// M-x command line it runs (`build`, `help csv`). A Tcl script has no
/// name.
fn command_name(target: &BindTarget) -> Option<&str> {
    match target {
        BindTarget::Action { name, .. } => Some(name),
        BindTarget::Command(line) => Some(line),
        BindTarget::Tcl(_) => None,
    }
}

/// Add `shown` unless the same command (or prefix) of its class is there:
/// a command shows its first key only.
fn push_new(out: &mut Vec<Shown>, shown: Shown) {
    let same = |s: &Shown| {
        s.class() == shown.class()
            && s.kind() == shown.kind()
            && match shown.kind() {
                ShownKind::Command => s.name() == shown.name(),
                ShownKind::Prefix => s.seq() == shown.seq(),
            }
    };
    if !out.iter().any(same) {
        out.push(shown);
    }
}
