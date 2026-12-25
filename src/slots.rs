//! Slot identifiers and workspace convenience functions.

use std::path::Path;

use txv_core::prelude::View;
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::tiled_workspace::TiledWorkspace;
use txv_widgets::TabLabel;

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

pub fn insert_tab(ws: &mut TiledWorkspace, slot: SlotId, label: TabLabel, view: Box<dyn View>) {
    let id = slot as usize;
    ws.insert_tab(id, label, view);
    if ws.is_hidden(id) {
        ws.set_hidden(id, false);
    }
}

/// Activate the tab labelled `label` in `slot`. True when there was one.
pub fn focus_tab(ws: &mut TiledWorkspace, slot: SlotId, label: &TabLabel) -> bool {
    ws.panel_mut(slot as usize).is_some_and(|p| p.focus_tab(label))
}

/// Close the tab labelled `label` in `slot`. True when there was one.
pub fn close_tab(ws: &mut TiledWorkspace, slot: SlotId, label: &TabLabel) -> bool {
    ws.panel_mut(slot as usize).is_some_and(|p| p.close_tab(label))
}

pub fn active_tab_label(ws: &TiledWorkspace, slot: SlotId) -> Option<&TabLabel> {
    ws.panel(slot as usize).and_then(|p| p.active_label())
}

/// `KIND` `N` with the smallest N no tab of the panel uses.
pub fn next_tab_label(ws: &TiledWorkspace, slot: SlotId, kind: &str) -> TabLabel {
    let panel = ws.panel(slot as usize);
    (0usize..)
        .map(|n| TabLabel::named(kind, n.to_string()))
        .find(|label| panel.is_none_or(|p| p.find_tab(label).is_none()))
        .unwrap_or_else(|| TabLabel::new(kind))
}

/// The key a caller outside the UI (MCP, Tcl) names a tab by: `KIND` or
/// `KIND:NAME`. Built from the label and compared whole, never split.
pub fn tab_key(label: &TabLabel) -> String {
    match label.name() {
        Some(name) => format!("{}:{name}", label.kind()),
        None => label.kind().to_string(),
    }
}

/// The tab of `panel` whose key is `key`.
pub fn find_tab_by_key(panel: &TabPanel, key: &str) -> Option<usize> {
    (0..panel.tab_count()).find(|&i| panel.tab_label(i).is_some_and(|l| tab_key(l) == key))
}

/// Focus a center-panel tab whose EditorView has the given absolute path.
/// Returns true if found and focused.
/// Focus the tab holding `abs_path` (any view type, any center subpanel).
/// Paths are compared canonically. Returns false if the file is not open.
pub fn focus_editor_by_path(ws: &mut TiledWorkspace, abs_path: &str) -> bool {
    let key = file_key(Path::new(abs_path));
    focus_open_file(ws, &key)
}
