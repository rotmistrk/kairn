//! Real-tab inspection and tab actions for behavioral tests.
//! Assertions built on these check actual tabs (title + the file the view
//! holds), never internal bookkeeping.
#![allow(dead_code)]

use std::path::{Path, PathBuf};

use kairn::commands::{OpenFileRequest, CM_OPEN_FILE, CM_TAB_CLOSE};
use kairn::open_files::view_file;
use kairn::slots::SlotId;
use txv_core::event::{KeyCode, KeyMod};
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::helpers::TestHarness;
use kairn::slots::tab_key;

/// One center tab: its title and the file its view holds (if any).
#[derive(Debug, Clone)]
pub struct Tab {
    pub title: String,
    pub path: Option<PathBuf>,
}

pub fn desktop(h: &mut TestHarness) -> &mut TiledWorkspace {
    h.program
        .desktop_mut()
        .as_any_mut()
        .and_then(|a| a.downcast_mut::<TiledWorkspace>())
        .unwrap_or_else(|| panic!("desktop is a TiledWorkspace"))
}

/// All tabs of every center subpanel, in order.
pub fn center_tabs(h: &mut TestHarness) -> Vec<Tab> {
    let mut tabs = Vec::new();
    let Some(sp) = desktop(h).split_panel_mut(SlotId::Center as usize) else {
        return tabs;
    };
    for c in 0..sp.child_count() {
        let Some(panel) = sp
            .child_mut(c)
            .and_then(|v| v.as_any_mut())
            .and_then(|a| a.downcast_mut::<TabPanel>())
        else {
            continue;
        };
        for i in 0..panel.tab_count() {
            let title = panel.tab_label(i).map(tab_key).unwrap_or_default();
            let path = panel.view_at_mut(i).and_then(view_file);
            tabs.push(Tab { title, path });
        }
    }
    tabs
}

pub fn center_panel(h: &mut TestHarness) -> &mut TabPanel {
    desktop(h)
        .panel_mut(SlotId::Center as usize)
        .unwrap_or_else(|| panic!("center panel exists"))
}

/// Number of tabs holding `file`, comparing canonical paths.
pub fn tabs_for(tabs: &[Tab], file: &Path) -> usize {
    let want = file.canonicalize().unwrap_or_else(|_| file.to_path_buf());
    tabs.iter()
        .filter(|t| t.path.as_ref().and_then(|p| p.canonicalize().ok()).as_deref() == Some(want.as_path()))
        .count()
}

pub fn open(h: &mut TestHarness, file: &Path) {
    h.dispatch_command(CM_OPEN_FILE, Some(Box::new(OpenFileRequest::new(file.to_path_buf()))));
    h.run_cycles(3);
}

/// `:edit <arg>` through M-x, as a user types it.
pub fn edit(h: &mut TestHarness, arg: &str) {
    h.inject_key(KeyCode::Char('x'), KeyMod::ALT);
    h.run_cycles(1);
    h.inject_str(&format!("edit {arg}"));
    h.inject_key(KeyCode::Enter, KeyMod::default());
    h.run_cycles(3);
}

pub fn activate(h: &mut TestHarness, idx: usize) {
    center_panel(h).set_active(idx);
    h.run_cycles(2);
}

pub fn close_active(h: &mut TestHarness) {
    h.inject_key(KeyCode::F(3), KeyMod::default());
    h.run_cycles(1);
    h.dispatch_command(CM_TAB_CLOSE, None);
    h.run_cycles(3);
}

pub fn open_many(h: &mut TestHarness, root: &Path, rels: &[&str]) {
    for rel in rels {
        open(h, &root.join(rel));
    }
}

/// A title is right for a view when the view's path (relative to root) ends
/// with the title as whole path components: "open.rs", "handler/open.rs".
pub fn title_matches(root: &Path, tab: &Tab) -> bool {
    let Some(path) = &tab.path else {
        return true;
    };
    let rel = path.strip_prefix(root).unwrap_or(path);
    rel.ends_with(Path::new(tab.title.trim()))
}

pub fn assert_titles_match_views(h: &mut TestHarness, root: &Path) {
    let tabs = center_tabs(h);
    for tab in &tabs {
        assert!(
            title_matches(root, tab),
            "title {:?} does not match its view {:?}\nall tabs: {tabs:#?}",
            tab.title,
            tab.path
        );
    }
}

/// Activate the tab of `slot` whose key (`Kind` or `Kind:name`, built from
/// its label) is `key`. True when there was one.
pub fn focus_key(h: &mut TestHarness, slot: SlotId, key: &str) -> bool {
    let Some(panel) = desktop(h).panel_mut(slot as usize) else {
        return false;
    };
    match kairn::slots::find_tab_by_key(panel, key) {
        Some(idx) => {
            panel.set_active(idx);
            true
        }
        None => false,
    }
}
