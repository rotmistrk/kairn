//! How restored editor tabs are opened.

use std::path::Path;

use crate::keymap::SharedBindings;
use crate::settings::EditorSettings;

/// The project root, editor settings, syntax theme and key bindings that
/// every restored editor tab opens with.
#[derive(Clone, Copy)]
pub struct EditorOpen<'a> {
    pub(crate) root_dir: &'a Path,
    pub(crate) defaults: &'a EditorSettings,
    pub(crate) theme: &'a str,
    pub(crate) keys: &'a SharedBindings,
}

impl<'a> EditorOpen<'a> {
    pub fn new(root_dir: &'a Path, defaults: &'a EditorSettings, theme: &'a str, keys: &'a SharedBindings) -> Self {
        Self {
            root_dir,
            defaults,
            theme,
            keys,
        }
    }
}
