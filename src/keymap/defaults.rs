//! The default registry: every class with its default bindings.

use txv_core::keymap::KeyBound;

use super::action_source::ActionSource;
use super::bind_target::BindTarget;
use super::class_bindings::ClassBindings;
use super::defaults_global::{tab_digit_keys, GLOBAL_KEYS};
use super::registry::BindingRegistry;
use crate::views::csv_view::CsvView;
use crate::views::tree::FileTreeView;

/// The class of the status bar and workspace keys.
pub const GLOBAL: &str = "global";

/// Every class with its defaults. Errors (a bad default) are returned, and
/// a test keeps the list empty.
pub fn default_registry() -> (BindingRegistry, Vec<String>) {
    let mut reg = BindingRegistry::new(vec![
        ClassBindings::new(GLOBAL, ActionSource::Commands),
        view_class::<CsvView>(),
        view_class::<FileTreeView>(),
    ]);
    let mut errors = Vec::new();
    let digits = tab_digit_keys();
    let global = GLOBAL_KEYS
        .iter()
        .copied()
        .chain(digits.iter().map(|(k, a)| (k.as_str(), a.as_str())));
    bind_all(&mut reg, GLOBAL, global, &mut errors);
    bind_view_defaults::<CsvView>(&mut reg, &mut errors);
    bind_view_defaults::<FileTreeView>(&mut reg, &mut errors);
    (reg, errors)
}

fn view_class<V: KeyBound>() -> ClassBindings {
    ClassBindings::new(V::binding_class(), ActionSource::View(V::actions()))
}

fn bind_view_defaults<V: KeyBound>(reg: &mut BindingRegistry, errors: &mut Vec<String>) {
    bind_all(reg, V::binding_class(), V::default_keys().iter().copied(), errors);
}

fn bind_all<'a>(
    reg: &mut BindingRegistry,
    class: &str,
    keys: impl Iterator<Item = (&'a str, &'a str)>,
    errors: &mut Vec<String>,
) {
    for (keys, action) in keys {
        if let Err(e) = reg.bind_target(class, keys, parse_action(action)) {
            errors.push(e);
        }
    }
}

/// `focus-panel 0` → action `focus-panel` with argument 0.
pub fn parse_action(text: &str) -> BindTarget {
    match text.split_once(' ') {
        Some((name, n)) => BindTarget::Action {
            name: name.to_string(),
            arg: n.trim().parse().ok(),
        },
        None => BindTarget::action(text),
    }
}
