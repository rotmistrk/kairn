//! Key bindings: one live registry of classes (`global`, `csv`, `tree`, ...).
//!
//! Views of a class look their keys up in the registry on every press
//! (`KeyDispatch`), the `keymap` Tcl command changes it, and the help reads
//! it, so a binding is checked when made, runs at once, and shows in the help.

mod action_source;
mod bind_mode;
mod bind_spec;
mod bind_target;
mod class_bindings;
mod class_keys;
mod default_status;
mod defaults;
mod defaults_global;
mod dispatch;
mod editor_keys;
mod key_context;
mod key_settings;
mod key_step;
mod labels;
mod md_table_keys;
mod prefix_decl;
mod registry;
mod registry_prefix;
mod resolve;
mod shared;
mod shown;
mod shown_kind;
mod status_collect;
mod status_compose;
mod status_entry;
mod status_fold;
mod status_item;
mod status_label;
mod status_layout;
mod status_line;
mod terminal_keys;
mod verbosity;
mod view_actions;

#[cfg(test)]
mod status_tests;
#[cfg(test)]
mod tests;

pub use action_source::ActionSource;
pub use bind_mode::BindMode;
pub use bind_spec::BindSpec;
pub use bind_target::BindTarget;
pub use class_bindings::ClassBindings;
pub use class_keys::{ClassKeys, Outgoing};
pub use defaults::{default_registry, parse_action, GLOBAL};
pub use defaults_global::{tab_digit_keys, GLOBAL_KEYS};
pub use dispatch::{command_of, KeyDispatch};
pub use editor_keys::{target_of_token, BoundEditorKeys};
pub use key_context::KeyContext;
pub use key_settings::{apply_key_setting, setting_names, KEY_SETTINGS, PREFIX_SETTING};
pub use key_step::KeyStep;
pub use labels::Labels;
pub use md_table_keys::table_key;
pub use prefix_decl::{PrefixDecl, AUTO_PREFIX_PRIORITY};
pub use registry::BindingRegistry;
pub use registry_prefix::PrefixOptions;
pub use resolve::{is_kairn_command, resolve, TclLookup};
pub use shared::{default_bindings, SharedBindings};
pub use status_compose::compose;
pub use status_entry::{StatusEntry, DEFAULT_ENTRY_PRIORITY};
pub use status_item::StatusItem;
pub use status_layout::StatusLayout;
pub use status_line::StatusLine;
pub use terminal_keys::{BoundScrollKeys, TERMINAL};
pub use verbosity::{LabelForm, Verbosity, VERBOSITY_WORDS};
pub use view_actions::{action_metas, run_view_action, ViewAction};
