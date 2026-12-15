//! Open files are the tabs.
//!
//! There is no separate list of open files: a file is open exactly when a
//! center tab's view holds it. Every open path asks this module, so there is
//! no second record that can drift from the tabs (the cause of duplicate tabs
//! for the same file).
//!
//! Files are compared by [`file_key`], so `./src/x.rs`, `src/a/../x.rs`, and
//! symlinks to the same file are one file.

use std::path::{Component, Path, PathBuf};

use txv_core::view::View;
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::slots::SlotId;
use crate::views::csv_view::CsvView;
use crate::views::editor::EditorView;
use crate::views::struct_view::StructuredView;

/// Canonical identity of a file. Existing files resolve symlinks and `..`;
/// a file that does not exist yet keeps its name under its canonical parent.
pub fn file_key(path: &Path) -> PathBuf {
    if let Ok(canonical) = path.canonicalize() {
        return canonical;
    }
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        if let Ok(parent) = parent.canonicalize() {
            return parent.join(name);
        }
    }
    lexical_normalize(path)
}

fn lexical_normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// The file a tab's view holds, for every view type that holds one.
pub fn view_file(view: &mut dyn View) -> Option<PathBuf> {
    let any = view.as_any_mut()?;
    if let Some(editor) = any.downcast_ref::<EditorView>() {
        return Some(editor.path().to_path_buf());
    }
    if let Some(csv) = any.downcast_ref::<CsvView>() {
        return Some(csv.path().to_path_buf());
    }
    any.downcast_ref::<StructuredView>().map(|s| s.path.clone())
}

/// Whether a tab's view holds changes not written to its file yet
/// (editor buffer, CSV table, JSON tree).
pub fn has_unsaved_changes(view: &mut dyn View) -> bool {
    let Some(any) = view.as_any_mut() else {
        return false;
    };
    if let Some(editor) = any.downcast_ref::<EditorView>() {
        return editor.editor().buf().is_dirty();
    }
    if let Some(csv) = any.downcast_ref::<CsvView>() {
        return csv.has_unsaved();
    }
    any.downcast_ref::<StructuredView>().is_some_and(|s| s.dirty)
}

fn center_subpanel_count(ws: &mut TiledWorkspace) -> usize {
    ws.split_panel_mut(SlotId::Center as usize)
        .map_or(1, |sp| sp.child_count())
}

/// Run `f` on center subpanel `sub` (the center may be split).
fn with_center_panel<R>(ws: &mut TiledWorkspace, sub: usize, f: impl FnOnce(&mut TabPanel) -> R) -> Option<R> {
    if let Some(sp) = ws.split_panel_mut(SlotId::Center as usize) {
        let child = sp.child_mut(sub)?;
        let any = child.as_any_mut()?;
        let panel = any.downcast_mut::<TabPanel>()?;
        return Some(f(panel));
    }
    if sub == 0 {
        return ws.panel_mut(SlotId::Center as usize).map(f);
    }
    None
}

fn tab_index_of(panel: &mut TabPanel, key: &Path) -> Option<usize> {
    (0..panel.tab_count()).find(|&i| {
        panel
            .view_at_mut(i)
            .and_then(view_file)
            .is_some_and(|file| file_key(&file) == key)
    })
}

/// (center subpanel, tab index) of the tab holding the file, if any.
pub fn find_open_file(ws: &mut TiledWorkspace, key: &Path) -> Option<(usize, usize)> {
    (0..center_subpanel_count(ws)).find_map(|sub| {
        with_center_panel(ws, sub, |p| tab_index_of(p, key))
            .flatten()
            .map(|i| (sub, i))
    })
}

/// Run `f` on the center tab panel and tab index of the tab holding the file.
pub fn with_open_file_tab<R>(
    ws: &mut TiledWorkspace,
    key: &Path,
    f: impl FnOnce(&mut TabPanel, usize) -> R,
) -> Option<R> {
    let (sub, idx) = find_open_file(ws, key)?;
    with_center_panel(ws, sub, |panel| f(panel, idx))
}

/// Make the tab holding the file active (and its subpanel focused).
/// Returns false if the file is not open.
pub fn focus_open_file(ws: &mut TiledWorkspace, key: &Path) -> bool {
    let Some((sub, idx)) = find_open_file(ws, key) else {
        return false;
    };
    if let Some(sp) = ws.split_panel_mut(SlotId::Center as usize) {
        sp.switch_focus(sub);
    }
    with_center_panel(ws, sub, |p| p.set_active(idx));
    true
}

/// Every file open in a center tab, in tab order.
pub fn open_file_paths(ws: &mut TiledWorkspace) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for sub in 0..center_subpanel_count(ws) {
        with_center_panel(ws, sub, |p| {
            files.extend((0..p.tab_count()).filter_map(|i| p.view_at_mut(i).and_then(view_file)));
        });
    }
    files
}

/// The file in the active tab of the focused center subpanel.
pub fn active_file(ws: &mut TiledWorkspace) -> Option<PathBuf> {
    let panel = ws.panel_mut(SlotId::Center as usize)?;
    panel.active_view_mut().and_then(view_file)
}
