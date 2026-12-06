//! Declared prefixes and shadowed keys.

use std::mem;

use txv_core::keymap::{KeySeq, Lookup};

use super::defaults::GLOBAL;
use super::prefix_decl::PrefixDecl;
use super::registry::BindingRegistry;

/// `keymap prefix` options: `-id`, `-label`, `-short`, `-priority`.
#[derive(Clone, Debug, Default)]
pub struct PrefixOptions {
    pub(crate) id: Option<String>,
    pub(crate) label: Option<String>,
    pub(crate) short: Option<String>,
    pub(crate) priority: Option<i32>,
}

impl BindingRegistry {
    /// Declare the prefix `keys` of `class`: some binding must start with
    /// it, and an id names one prefix only.
    pub fn declare_prefix(&mut self, class: &str, keys: &str, opts: PrefixOptions) -> Result<(), String> {
        let seq = KeySeq::parse(keys).map_err(|e| e.to_string())?;
        if let Some(id) = &opts.id {
            self.check_prefix_id(id, class, &seq)?;
        }
        let entry = self.class_mut(class)?;
        if entry.table().continuations(seq.keys()).is_empty() {
            return Err(format!(
                "no binding of '{class}' starts with '{seq}' (bind its keys first)"
            ));
        }
        let mut decl = PrefixDecl::new(seq)
            .with_id(opts.id)
            .with_label(opts.label)
            .with_short(opts.short);
        if let Some(p) = opts.priority {
            decl = decl.with_priority(p);
        }
        entry.declare_prefix(decl);
        Ok(())
    }

    fn check_prefix_id(&self, id: &str, class: &str, seq: &KeySeq) -> Result<(), String> {
        for name in self.class_names() {
            let Ok(entry) = self.class(name) else {
                continue;
            };
            let taken = entry.prefixes().iter().find(|p| p.id() == Some(id));
            if let Some(p) = taken.filter(|p| !(name == class && p.seq() == seq)) {
                return Err(format!("prefix id '{id}' is taken by {name} {}", p.seq()));
            }
        }
        Ok(())
    }

    /// The prefix declared with `id`: (class, declaration).
    pub fn prefix_by_id(&self, id: &str) -> Option<(&str, &PrefixDecl)> {
        self.class_names().into_iter().find_map(|name| {
            let entry = self.class(name).ok()?;
            entry.prefixes().iter().find(|p| p.id() == Some(id)).map(|p| (name, p))
        })
    }

    /// `global` runs first: a view binding whose first key is a global key
    /// can never run. Say so (it is not an error: the global key may move).
    pub(super) fn warn_if_shadowed(&mut self, class: &str, seq: &KeySeq) {
        let local = self.class(class).is_ok_and(|c| c.is_local(seq));
        if class == GLOBAL || local {
            return;
        }
        let Some(first) = seq.keys().first() else {
            return;
        };
        let global = self.class(GLOBAL).map(|g| g.table().lookup(&[*first]));
        let taken = match global {
            Ok(Lookup::Action(target)) => Some(target.to_string()),
            Ok(Lookup::Prefix) => Some(String::from("a key sequence")),
            _ => None,
        };
        if let Some(what) = taken {
            let key = KeySeq::from_keys(&[*first]);
            self.warnings.push(format!(
                "keymap bind {class} {seq}: {key} is a global key ({what}) and runs first; \
                 this binding is never reached (keymap unbind global {key} frees it)"
            ));
        }
    }

    /// Mark the binding of `keys` in `class` local: it runs before a global
    /// key of the same name while the class is active.
    pub fn mark_local(&mut self, class: &str, keys: &str) -> Result<(), String> {
        let seq = KeySeq::parse(keys).map_err(|e| e.to_string())?;
        let entry = self.class_mut(class)?;
        if matches!(entry.table().lookup(seq.keys()), Lookup::None) {
            return Err(format!("'{seq}' is not bound in '{class}'"));
        }
        entry.set_local(&seq, true);
        Ok(())
    }

    /// Take the warnings collected since the last call.
    pub fn take_warnings(&mut self) -> Vec<String> {
        mem::take(&mut self.warnings)
    }
}
