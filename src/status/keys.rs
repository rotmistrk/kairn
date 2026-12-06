//! Key items of the status bar: the `global` dispatcher and the key
//! labels. All keys come from the live bindings (`crate::keymap`), what
//! shows of them from `statusbar show`.

use txv_core::status_bar::{StatusBar, StatusSlot};

use super::global_keys::GlobalKeysView;
use super::keys_view::KeysView;
use crate::keymap::SharedBindings;

/// The key labels' place among the other status bar items: when the bar
/// is narrow they shrink (to `KEYS_MIN_WIDTH`) before the prompts, the
/// messages and most right-hand items are hidden. Within the labels,
/// `statusbar show -priority` decides which go first.
const KEYS_PRIORITY: u8 = 4;

/// Columns the labels keep before the bar hides them: when narrow, the
/// labels shrink (dropping their own low priorities) before they go.
const KEYS_MIN_WIDTH: u16 = 10;

/// The `global` dispatcher (first: it must see keys before the other
/// items), then the key labels.
pub fn add_keys(bar: &mut StatusBar, bindings: &SharedBindings) {
    bar.add(StatusSlot::new(Box::new(GlobalKeysView::new(bindings.clone()))));
    let labels = StatusSlot::new(Box::new(KeysView::new(bindings.clone())))
        .priority(KEYS_PRIORITY)
        .min_width(KEYS_MIN_WIDTH);
    bar.add(labels);
}
