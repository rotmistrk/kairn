//! Slot identifiers and workspace convenience functions.

use std::path::Path;

use txv_core::prelude::View;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::open_files::{file_key, focus_open_file};

pub use txv_widgets::tiled_workspace::types::LayoutMode;

/// Identifies one of the three panel slots.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
#[repr(usize)]
pub enum SlotId {
    Left = 0,
    Center = 1,
    Tools = 2,
}

pub const PANEL_COUNT: usize = 3;

pub fn slot_from(idx: usize) -> SlotId {
    match idx {
        0 => SlotId::Left,
        1 => SlotId::Center,
        _ => SlotId::Tools,
    }
}

pub fn find_view_mut<T: View + 'static>(ws: &mut TiledWorkspace, slot: SlotId) -> Option<&mut T> {
    let panel = ws.panel_mut(slot as usize)?;
    let count = panel.tab_count();
    let idx = (0..count).find(|&i| {
        panel
            .view_at_mut(i)
            .and_then(|v| v.as_any_mut())
            .is_some_and(|a| a.downcast_ref::<T>().is_some())
    })?;
    let panel = ws.panel_mut(slot as usize)?;
    let view = panel.view_at_mut(idx)?;
    let any = view.as_any_mut()?;
    any.downcast_mut::<T>()
}

pub fn focus_view_mut<T: View + 'static>(ws: &mut TiledWorkspace, slot: SlotId) -> Option<&mut T> {
    let panel = ws.panel_mut(slot as usize)?;
    let count = panel.tab_count();
    let idx = (0..count).find(|&i| {
        panel
            .view_at_mut(i)
            .and_then(|v| v.as_any_mut())
            .is_some_and(|a| a.downcast_ref::<T>().is_some())
    })?;
    let panel = ws.panel_mut(slot as usize)?;
    panel.set_active(idx);
    let view = panel.active_view_mut()?;
    let any = view.as_any_mut()?;
    any.downcast_mut::<T>()
}

pub fn insert_tab(ws: &mut TiledWorkspace, slot: SlotId, title: impl Into<String>, view: Box<dyn View>) {
    let id = slot as usize;
    ws.insert_tab(id, title, view);
    if ws.is_hidden(id) {
        ws.set_hidden(id, false);
    }
}

#[allow(deprecated)]
pub fn focus_tab_by_title(ws: &mut TiledWorkspace, slot: SlotId, title: &str) -> bool {
    ws.panel_mut(slot as usize).is_some_and(|p| p.focus_tab_by_title(title))
}

#[allow(deprecated)]
pub fn close_tab_by_title(ws: &mut TiledWorkspace, slot: SlotId, title: &str) -> bool {
    ws.panel_mut(slot as usize).is_some_and(|p| p.close_tab_by_title(title))
}

pub fn active_tab_title(ws: &TiledWorkspace, slot: SlotId) -> Option<&str> {
    let panel = ws.panel(slot as usize)?;
    panel.active_title()
}

/// `PREFIX:N` with the smallest N no tab of the panel uses.
pub fn next_tab_name(ws: &TiledWorkspace, slot: SlotId, prefix: &str) -> String {
    let lead = format!("{prefix}:");
    let used: Vec<usize> = ws.panel(slot as usize).map_or_else(Vec::new, |p| {
        (0..p.tab_count())
            .filter_map(|i| p.tab_title(i))
            .filter_map(|t| t.strip_prefix(lead.as_str()))
            .filter_map(|n| n.parse().ok())
            .collect()
    });
    let free = (0..).find(|n| !used.contains(n)).unwrap_or_default();
    format!("{lead}{free}")
}

/// Focus a center-panel tab whose EditorView has the given absolute path.
/// Returns true if found and focused.
/// Focus the tab holding `abs_path` (any view type, any center subpanel).
/// Paths are compared canonically. Returns false if the file is not open.
pub fn focus_editor_by_path(ws: &mut TiledWorkspace, abs_path: &str) -> bool {
    let key = file_key(Path::new(abs_path));
    focus_open_file(ws, &key)
}
