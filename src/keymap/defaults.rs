//! The default registry: every class with its default bindings.

use txv_core::keymap::KeyBound;

use super::action_source::ActionSource;
use super::bind_target::BindTarget;
use super::class_bindings::ClassBindings;
use super::default_status::apply_default_prefixes;
use super::defaults_global::{tab_digit_keys, GLOBAL_KEYS};
use super::editor_keys::{editor_insert_class, editor_normal_class, editor_visual_class};
use super::md_table_keys::{md_table_insert_class, md_table_normal_class};
use super::registry::BindingRegistry;
use super::terminal_keys::{terminal_actions, TERMINAL, TERMINAL_KEYS};
use crate::views::clipboard_viewer::ClipboardViewer;
use crate::views::csv_view::CsvView;
use crate::views::diff_view::DiffView;
use crate::views::git_changes::GitChangesView;
use crate::views::git_log::GitLogView;
use crate::views::help::HelpView;
use crate::views::messages::MessagesView;
use crate::views::problems::ProblemsView;
use crate::views::results::ResultsView;
use crate::views::search_replace::SearchReplaceView;
use crate::views::struct_view::StructuredView;
use crate::views::todo_tree::TodoTreeView;
use crate::views::tree::FileTreeView;
use crate::views::welcome::WelcomeView;

/// The class of the status bar and workspace keys.
pub const GLOBAL: &str = "global";

/// A view class and its default keys.
type ViewClass = fn() -> (ClassBindings, &'static [(&'static str, &'static str)]);

/// Every bindable view class. Adding a `KeyBound` view: one line here.
const VIEW_CLASSES: &[ViewClass] = &[
    view_class::<CsvView>,
    view_class::<FileTreeView>,
    view_class::<StructuredView>,
    view_class::<TodoTreeView>,
    view_class::<GitChangesView>,
    view_class::<GitLogView>,
    view_class::<ResultsView>,
    view_class::<ProblemsView>,
    view_class::<MessagesView>,
    view_class::<HelpView>,
    view_class::<ClipboardViewer>,
    view_class::<DiffView>,
    view_class::<SearchReplaceView>,
    view_class::<WelcomeView>,
    terminal_class,
    editor_normal_class,
    editor_insert_class,
    editor_visual_class,
    md_table_normal_class,
    md_table_insert_class,
];

/// Every class with its defaults. Errors (a bad default) are returned, and
/// a test keeps the list empty.
pub fn default_registry() -> (BindingRegistry, Vec<String>) {
    let views: Vec<_> = VIEW_CLASSES.iter().map(|make| make()).collect();
    let mut classes = vec![ClassBindings::new(GLOBAL, ActionSource::Commands)];
    classes.extend(views.iter().map(|(class, _)| class.clone()));
    let mut reg = BindingRegistry::new(classes);
    let mut errors = Vec::new();
    let digits = tab_digit_keys();
    let global = GLOBAL_KEYS
        .iter()
        .copied()
        .chain(digits.iter().map(|(k, a)| (k.as_str(), a.as_str())));
    bind_all(&mut reg, GLOBAL, global, &mut errors);
    for (class, keys) in &views {
        bind_all(&mut reg, class.name(), keys.iter().copied(), &mut errors);
    }
    apply_default_prefixes(&mut reg, &mut errors);
    (reg, errors)
}

fn terminal_class() -> (ClassBindings, &'static [(&'static str, &'static str)]) {
    let class = ClassBindings::new(TERMINAL, ActionSource::Only(terminal_actions()));
    (class, TERMINAL_KEYS)
}

fn view_class<V: KeyBound>() -> (ClassBindings, &'static [(&'static str, &'static str)]) {
    let class = ClassBindings::new(V::binding_class(), ActionSource::View(V::actions()));
    (class, V::default_keys())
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
