//! `BindingRegistry` — the live bindings of every class.

use txv_core::keymap::{ActionMeta, KeyBindings, KeySeq};

use super::bind_spec::BindSpec;
use super::bind_target::BindTarget;
use super::class_bindings::ClassBindings;
use super::labels::Labels;
use super::resolve::{resolve, TclLookup};

/// All binding classes. Views read their class on every key, so a change
/// here applies at once.
#[derive(Clone, Debug, Default)]
pub struct BindingRegistry {
    classes: Vec<ClassBindings>,
    /// Problems that are not errors (a shadowed key), for the messages.
    pub(super) warnings: Vec<String>,
}

impl BindingRegistry {
    pub fn new(classes: Vec<ClassBindings>) -> Self {
        Self {
            classes,
            warnings: Vec::new(),
        }
    }

    pub fn class_names(&self) -> Vec<&str> {
        self.classes.iter().map(|c| c.name()).collect()
    }

    /// The class `name`, or an error listing the classes.
    pub fn class(&self, name: &str) -> Result<&ClassBindings, String> {
        self.classes
            .iter()
            .find(|c| c.name() == name)
            .ok_or_else(|| self.unknown_class(name))
    }

    pub(super) fn class_mut(&mut self, name: &str) -> Result<&mut ClassBindings, String> {
        let err = self.unknown_class(name);
        self.classes.iter_mut().find(|c| c.name() == name).ok_or(err)
    }

    fn unknown_class(&self, name: &str) -> String {
        format!(
            "unknown binding class '{name}' (classes: {})",
            self.class_names().join(", ")
        )
    }

    /// Bind keys to text (resolved now; errors say why it cannot run).
    /// Returns the target the keys had before, if any.
    /// A key that a `global` binding takes first is reported (warnings).
    pub fn bind(&mut self, spec: &BindSpec, has_tcl: TclLookup) -> Result<Option<BindTarget>, String> {
        let seq = KeySeq::parse(spec.keys).map_err(|e| e.to_string())?;
        let entry = self.class_mut(spec.class)?;
        let target = resolve(entry, spec.text, spec.mode, has_tcl)?;
        let before = entry.table_mut().bind(seq.clone(), target).map_err(|e| e.to_string())?;
        entry.set_labels(&seq, Labels::new(spec.label, spec.short));
        self.warn_if_shadowed(spec.class, &seq);
        Ok(before)
    }

    /// Bind a target directly (defaults; checked by tests, not resolved).
    pub fn bind_target(&mut self, class: &str, keys: &str, target: BindTarget) -> Result<(), String> {
        let seq = KeySeq::parse(keys).map_err(|e| format!("{class} {keys}: {e}"))?;
        let entry = self.class_mut(class)?;
        entry
            .table_mut()
            .bind(seq, target)
            .map_err(|e| format!("{class}: {e}"))?;
        Ok(())
    }

    /// Remove the binding of `keys` in `class`.
    pub fn unbind(&mut self, class: &str, keys: &str) -> Result<BindTarget, String> {
        let seq = KeySeq::parse(keys).map_err(|e| e.to_string())?;
        let entry = self.class_mut(class)?;
        let target = entry.table_mut().unbind(&seq).map_err(|e| format!("{class}: {e}"))?;
        entry.set_labels(&seq, Labels::default());
        Ok(target)
    }

    /// Put `new` where `old` is in `class` (same place in the help and the
    /// labels) when `old` runs `target`; otherwise add `new` → `target`.
    /// Whatever `new` was bound to before is replaced.
    pub fn move_key(&mut self, class: &str, old: &KeySeq, new: &KeySeq, target: &BindTarget) -> Result<(), String> {
        let entry = self.class_mut(class)?;
        let in_place = entry.table().keys_for(|t| t == target).contains(&old);
        let mut table = KeyBindings::new();
        for (seq, t) in entry.table().entries() {
            let seq = if in_place && seq == old {
                new
            } else {
                seq
            };
            if seq == new && t != target {
                continue;
            }
            table
                .bind(seq.clone(), t.clone())
                .map_err(|e| format!("{class}: {e}"))?;
        }
        if !in_place {
            table
                .bind(new.clone(), target.clone())
                .map_err(|e| format!("{class}: {e}"))?;
        }
        *entry.table_mut() = table;
        Ok(())
    }

    /// Move every sequence starting with `old` to start with `new` instead
    /// (`keys.subpanel_focus` moves the `C-w` menu). Returns how many moved.
    pub fn rename_prefix(&mut self, class: &str, old: &KeySeq, new: &KeySeq) -> Result<usize, String> {
        let entry = self.class_mut(class)?;
        let mut table = entry.table().clone();
        let moved: Vec<(KeySeq, BindTarget)> = table
            .continuations(old.keys())
            .into_iter()
            .map(|(s, t)| (s.clone(), t.clone()))
            .collect();
        for (seq, _) in &moved {
            table.unbind(seq).map_err(|e| format!("{class}: {e}"))?;
        }
        for (seq, target) in &moved {
            let rest = seq.keys().get(old.len()..).unwrap_or(&[]);
            let keys: Vec<_> = new.keys().iter().chain(rest).copied().collect();
            table
                .bind(KeySeq::from_keys(&keys), target.clone())
                .map_err(|e| format!("{class}: {e}"))?;
        }
        *entry.table_mut() = table;
        entry.move_prefixes(old, new);
        Ok(moved.len())
    }

    /// The actions `class` offers.
    pub fn actions(&self, class: &str) -> Result<Vec<ActionMeta>, String> {
        let entry = self.class(class)?;
        Ok(entry.actions().actions())
    }
}
