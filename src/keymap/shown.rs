//! `Shown` — one item the status bar shows of the bindings, before its
//! label is written out: a bound command, or a prefix that folds several.

use txv_core::keymap::KeySeq;

use super::class_bindings::ClassBindings;
use super::prefix_decl::AUTO_PREFIX_PRIORITY;
use super::shown_kind::ShownKind;
use super::status_entry::{StatusEntry, DEFAULT_ENTRY_PRIORITY};
use super::status_label::expand_label;

/// A command or prefix of one class, with the keys that reach it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    kind: ShownKind,
    class: String,
    seq: KeySeq,
    /// The command, or the prefix id ("" for an undeclared prefix).
    name: String,
    /// The label template; None: `ShownKind::default_label`.
    label: Option<String>,
    priority: i32,
    /// Not folded into its prefix (`statusbar show -solo`).
    solo: bool,
}

impl Shown {
    /// Command `name` of `class`, bound to `seq`.
    pub fn command(class: &str, seq: &KeySeq, name: &str) -> Self {
        Self {
            kind: ShownKind::Command,
            class: class.to_string(),
            seq: seq.clone(),
            name: name.to_string(),
            label: None,
            priority: DEFAULT_ENTRY_PRIORITY,
            solo: false,
        }
    }

    /// The prefix `seq` of `class`: its declaration (`keymap prefix`) gives
    /// the id, label and priority; an undeclared one gets the defaults.
    pub fn prefix(class: &ClassBindings, seq: &KeySeq) -> Self {
        let decl = class.prefixes().iter().find(|p| p.seq() == seq);
        Self {
            kind: ShownKind::Prefix,
            class: class.name().to_string(),
            seq: seq.clone(),
            name: decl.and_then(|d| d.id()).unwrap_or_default().to_string(),
            label: decl.map(|d| d.label().to_string()),
            priority: decl.map_or(AUTO_PREFIX_PRIORITY, |d| d.priority()),
            solo: false,
        }
    }

    /// The label and priority of `entry` override this item's own; its
    /// `-solo` keeps the item out of the fold.
    pub fn listed_as(self, entry: &StatusEntry) -> Self {
        Self {
            label: entry.label().map(str::to_string).or(self.label),
            priority: entry.priority().unwrap_or(self.priority),
            solo: entry.is_solo(),
            ..self
        }
    }

    /// Use `label` when no other label was given.
    pub fn or_label(self, label: Option<&str>) -> Self {
        Self {
            label: self.label.or_else(|| label.map(str::to_string)),
            ..self
        }
    }

    pub fn kind(&self) -> ShownKind {
        self.kind
    }

    pub fn class(&self) -> &str {
        &self.class
    }

    pub fn seq(&self) -> &KeySeq {
        &self.seq
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn priority(&self) -> i32 {
        self.priority
    }

    pub fn is_solo(&self) -> bool {
        self.solo
    }

    /// The label written out; `typed` keys were pressed already, so `%k`
    /// is the rest of the keys.
    pub fn text(&self, typed: usize) -> String {
        let rest = self.seq.keys().get(typed..).unwrap_or(&[]);
        let keys = KeySeq::from_keys(rest).to_string();
        let name = if self.name.is_empty() {
            keys.as_str()
        } else {
            self.name.as_str()
        };
        let template = self.label.as_deref().unwrap_or(self.kind.default_label());
        expand_label(template, &keys, name)
    }
}
