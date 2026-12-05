//! One binding class: its actions and its live table.

use txv_core::keymap::{KeyBindings, KeySeq};

use super::action_source::ActionSource;
use super::bind_target::BindTarget;

/// A class with its default keys (for the default registry).
pub type ClassWithKeys = (ClassBindings, &'static [(&'static str, &'static str)]);

/// The bindings of one class (`global`, `csv`, `tree`, ...).
#[derive(Clone, Debug)]
pub struct ClassBindings {
    name: String,
    actions: ActionSource,
    table: KeyBindings<BindTarget>,
}

impl ClassBindings {
    pub fn new(name: &str, actions: ActionSource) -> Self {
        Self {
            name: name.to_string(),
            actions,
            table: KeyBindings::new(),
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
