//! Classes `editor.normal`, `editor.insert`, `editor.visual`: the vim
//! editor's keys, read live by txv's `TableKeymap` through `BoundEditorKeys`.
//!
//! Editor actions come from txv (`action_table`); a key may also run an M-x
//! line or a Tcl script (e.g. an electric pair in insert mode).

use txv_core::keymap::{ActionMeta, Lookup};
use txv_core::prelude::KeyEvent;
use txv_edit::editor::action_table::actions;
use txv_edit::editor::default_keys::{INSERT_KEYS, NORMAL_KEYS, VISUAL_KEYS};
use txv_edit::editor::key_source::{EditorKeyClass, EditorKeySource, EditorLookup};

use super::action_source::ActionSource;
use super::bind_target::BindTarget;
use super::class_bindings::{ClassBindings, ClassWithKeys};
use super::shared::SharedBindings;

fn editor_actions() -> Vec<ActionMeta> {
    actions().map(|(name, help, _)| ActionMeta::new(*name, *help)).collect()
}

fn editor_class(class: EditorKeyClass, keys: &'static [(&'static str, &'static str)]) -> ClassWithKeys {
    (
        ClassBindings::new(class.name(), ActionSource::View(editor_actions())),
        keys,
    )
}

pub fn editor_normal_class() -> ClassWithKeys {
    editor_class(EditorKeyClass::Normal, NORMAL_KEYS)
}

pub fn editor_insert_class() -> ClassWithKeys {
    editor_class(EditorKeyClass::Insert, INSERT_KEYS)
}

pub fn editor_visual_class() -> ClassWithKeys {
    editor_class(EditorKeyClass::Visual, VISUAL_KEYS)
}

/// A non-action target as the editor's app token, and back.
pub fn app_token(target: &BindTarget) -> String {
    target.to_string()
}

/// The target an app token (from `app_token`) stands for.
pub fn target_of_token(token: &str) -> BindTarget {
    match token.strip_prefix("-tcl ") {
        Some(script) => BindTarget::Tcl(script.to_string()),
        None => BindTarget::Command(token.to_string()),
    }
}

/// The editor's keys from the live bindings.
#[derive(Clone, Debug)]
pub struct BoundEditorKeys {
    bindings: SharedBindings,
}

impl BoundEditorKeys {
    pub fn new(bindings: SharedBindings) -> Self {
        Self { bindings }
    }
}

impl EditorKeySource for BoundEditorKeys {
    fn lookup(&self, class: EditorKeyClass, keys: &[KeyEvent]) -> EditorLookup {
        let found = self.find(class, keys);
        let typed: &[KeyEvent] = if found == EditorLookup::Prefix {
            keys
        } else {
            &[]
        };
        self.bindings.context_mut(|c| c.set_pending(class.name(), typed));
        found
    }
}

impl BoundEditorKeys {
    fn find(&self, class: EditorKeyClass, keys: &[KeyEvent]) -> EditorLookup {
        self.bindings
            .read(|reg| match reg.class(class.name()).map(|c| c.table().lookup(keys)) {
                Ok(Lookup::Action(BindTarget::Action { name, .. })) => EditorLookup::Action(name.clone()),
                Ok(Lookup::Action(other)) => EditorLookup::App(app_token(other)),
                Ok(Lookup::Prefix) => EditorLookup::Prefix,
                _ => EditorLookup::None,
            })
            .unwrap_or(EditorLookup::None)
    }
}
