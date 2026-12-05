//! Key items of the status bar: the `global` dispatcher, the sequence hint
//! and the labels. All keys come from the live bindings (`crate::keymap`).

use txv_core::keymap::KeyBound;
use txv_core::status_bar::{StatusBar, StatusSlot};
use txv_widgets::FocusGatedGroup;

use super::bound_label::BoundLabel;
use super::global_keys::GlobalKeysView;
use super::key_hint::KeyHintView;
use crate::keymap::{SharedBindings, GLOBAL};
use crate::views::tree::{FileTreeView, DIRED_STATUS_GROUP};

/// (action, label, priority) of the visible `global` labels.
const APP_LABELS: &[(&str, &str, u8)] = &[
    ("help", "Help", 6),
    ("zoom", "Zoom", 5),
    ("messages", "Msg", 5),
    ("quit", "Quit", 9),
];

/// The `global` dispatcher (first: it must see keys before the other items)
/// and the hint shown while a key sequence is typed.
pub fn add_global_keys(bar: &mut StatusBar, bindings: &SharedBindings) {
    bar.add(StatusSlot::new(Box::new(GlobalKeysView::new(bindings.clone()))));
    bar.add(StatusSlot::new(Box::new(KeyHintView::new())).priority(10));
}

/// "F1:Help", "F5:Zoom", ... with the keys they are bound to now.
pub fn add_app_labels(bar: &mut StatusBar, bindings: &SharedBindings) {
    for (action, label, priority) in APP_LABELS {
        let view = BoundLabel::new(bindings.clone(), GLOBAL, (action, label));
        bar.add(StatusSlot::new(Box::new(view)).priority(*priority));
    }
}

/// "M-f:File" while the file tree has the focus (its file-operation prefix).
pub fn add_dired_label(bar: &mut StatusBar, bindings: &SharedBindings) {
    let label = BoundLabel::new(bindings.clone(), FileTreeView::binding_class(), ("new-file", "File"));
    let mut group = FocusGatedGroup::new(DIRED_STATUS_GROUP);
    group.add_child(Box::new(label));
    bar.add(StatusSlot::new(Box::new(group)).priority(8));
}
