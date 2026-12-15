//! One binding class: its actions and its live table.

use txv_core::keymap::{KeyBindings, KeySeq, Lookup};
use txv_core::prelude::KeyEvent;

use super::action_source::ActionSource;
use super::bind_target::BindTarget;
use super::labels::Labels;
use super::prefix_decl::PrefixDecl;

/// A class with its default keys (for the default registry).
pub type ClassWithKeys = (ClassBindings, &'static [(&'static str, &'static str)]);

/// The bindings of one class (`global`, `csv`, `tree`, ...).
#[derive(Clone, Debug)]
pub struct ClassBindings {
    name: String,
    actions: ActionSource,
    table: KeyBindings<BindTarget>,
    /// Status bar labels of bindings (`keymap bind ... -label -short`).
    labels: Vec<(KeySeq, Labels)>,
    /// Declared prefixes (`keymap prefix`).
    prefixes: Vec<PrefixDecl>,
    /// Keys that run before a global key (`keymap bind ... -local`).
    locals: Vec<KeySeq>,
}

impl ClassBindings {
    pub fn new(name: &str, actions: ActionSource) -> Self {
        Self {
            name: name.to_string(),
            actions,
            table: KeyBindings::new(),
            labels: Vec::new(),
            prefixes: Vec::new(),
            locals: Vec::new(),
        }
    }

    /// True when `seq` runs here before a global key of the same name.
    pub fn is_local(&self, seq: &KeySeq) -> bool {
        self.locals.contains(seq)
    }

    /// Mark (or unmark) `seq` local.
    pub fn set_local(&mut self, seq: &KeySeq, local: bool) {
        self.locals.retain(|s| s != seq);
        if local {
            self.locals.push(seq.clone());
        }
    }

    /// The long label of the binding of `seq`, if one was given.
    pub fn label(&self, seq: &KeySeq) -> Option<&str> {
        self.labels_of(seq).and_then(Labels::long)
    }

    /// The labels of the binding of `seq` (`-label`, `-short`).
    pub fn labels_of(&self, seq: &KeySeq) -> Option<&Labels> {
        self.labels.iter().find(|(s, _)| s == seq).map(|(_, l)| l)
    }

    /// Set the labels of `seq` (empty: drop them).
    pub fn set_labels(&mut self, seq: &KeySeq, labels: Labels) {
        self.labels.retain(|(s, _)| s != seq);
        if !labels.is_empty() {
            self.labels.push((seq.clone(), labels));
        }
    }

    /// The declared prefixes.
    pub fn prefixes(&self) -> &[PrefixDecl] {
        &self.prefixes
    }

    /// Declare `decl`, replacing an earlier declaration of the same keys.
    pub fn declare_prefix(&mut self, decl: PrefixDecl) {
        self.prefixes.retain(|p| p.seq() != decl.seq());
        self.prefixes.push(decl);
    }

    /// The bindings under `old` moved to `new`: so do the declarations.
    pub fn move_prefixes(&mut self, old: &KeySeq, new: &KeySeq) {
        for decl in &mut self.prefixes {
            let Some(rest) = decl.seq().keys().strip_prefix(old.keys()) else {
                continue;
            };
            let keys: Vec<_> = new.keys().iter().chain(rest).copied().collect();
            *decl = decl.clone().with_seq(KeySeq::from_keys(&keys));
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn actions(&self) -> &ActionSource {
        &self.actions
    }

    pub fn table(&self) -> &KeyBindings<BindTarget> {
        &self.table
    }

    pub fn table_mut(&mut self) -> &mut KeyBindings<BindTarget> {
        &mut self.table
    }

    /// The first key sequence bound to action `name` (for labels and help).
    pub fn key_for(&self, name: &str) -> Option<&KeySeq> {
        self.table.keys_for(|t| t.is_action(name)).into_iter().next()
    }

    /// The action the single key `key` runs, if it is bound to an action.
    pub fn action_on(&self, key: &KeyEvent) -> Option<&str> {
        match self.table.lookup(&[*key]) {
            Lookup::Action(BindTarget::Action { name, .. }) => Some(name),
            _ => None,
        }
    }

    /// (keys, target, description) of every binding, for help and `keymap list`.
    pub fn describe(&self) -> Vec<(String, String, String)> {
        self.table
            .entries()
            .map(|(keys, target)| (keys.to_string(), target.to_string(), self.target_help(target)))
            .collect()
    }

    fn target_help(&self, target: &BindTarget) -> String {
        match target {
            BindTarget::Action { name, .. } => self.actions.description(name).unwrap_or_default(),
            BindTarget::Command(_) => String::from("command"),
            BindTarget::Tcl(_) => String::from("Tcl script"),
        }
    }
}
