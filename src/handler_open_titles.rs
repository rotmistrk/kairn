//! Immediate title sync for file open.

use std::collections::HashSet;

use txv_widgets::tab_panel::TabPanel;
use txv_widgets::tiled_workspace::TiledWorkspace;

use crate::handler_badges::disambiguate_panel;
use crate::slots::SlotId;

/// Disambiguate center tab titles now (same rules as the tick-based sync).
/// Titles are matched to tabs by index, so tabs without a file (CSV/JSON
/// views come first, Welcome, Help) never receive another tab's title.
pub(crate) fn sync_titles_immediate(desktop: &mut TiledWorkspace, root: &std::path::Path) {
    let Some(sp) = desktop.split_panel_mut(SlotId::Center as usize) else {
        return;
    };
    let mut open_set = HashSet::new();
    for child_idx in 0..sp.child_count() {
        let Some(panel) = sp
            .child_mut(child_idx)
            .and_then(|c| c.as_any_mut())
            .and_then(|a| a.downcast_mut::<TabPanel>())
        else {
            continue;
        };
        disambiguate_panel(panel, root, &mut open_set);
    }
}
