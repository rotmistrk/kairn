//! Compatibility shim — re-exports from `crate::slots`.

pub use crate::slots::{
    active_tab_label, close_tab, find_tab_by_key, find_view_mut, focus_editor_by_path, focus_tab, focus_view_mut,
    insert_tab, next_tab_label, slot_from, tab_key, LayoutMode, SlotId, PANEL_COUNT,
};
