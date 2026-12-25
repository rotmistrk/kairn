//! Badge sync — dirty indicators, tab titles, root colors, exited terminals.
//!
//! PTY activity badges live in `handler_badges_pty`.

use crate::views::csv_view::CsvView;
use std::collections::{HashMap, HashSet};
use std::path::{PathBuf, MAIN_SEPARATOR};

use txv_core::disambiguate::{disambiguate, Side};
use txv_core::program::CommandContext;
use txv_widgets::tab_panel::TabPanel;
use txv_widgets::TabLabel;

use crate::commands::CM_OPEN_FILES_CHANGED;
use crate::desktop::SlotId;
use crate::handler::{downcast_desktop, AppState};
use crate::handler_badges_pty::pty_exited;
use crate::handler_close::{closed_tab_at, on_tab_removed};
use crate::open_files::{has_unsaved_changes, view_file};
use crate::views::diff_view::DiffView;
use crate::views::editor::EditorView;

/// Sync buffer dirty state to tab bar badges for center panel.
pub fn sync_dirty_badges(ctx: &mut CommandContext) {
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(sp) = desktop.split_panel_mut(SlotId::Center as usize) else {
        return;
    };
    for child_idx in 0..sp.child_count() {
        let Some(child) = sp.child_mut(child_idx) else {
            continue;
        };
        let Some(panel) = child.as_any_mut().and_then(|a| a.downcast_mut::<TabPanel>()) else {
            continue;
        };
        for i in 0..panel.tab_count() {
            let dirty = panel.view_at_mut(i).is_some_and(has_unsaved_changes);
            panel.set_dirty(i, dirty);
        }
    }
}

/// Auto-close exited terminal tabs in the tools panel.
pub fn auto_close_exited_terminals(ctx: &mut CommandContext, state: &mut AppState) {
    if !state.settings().terminal_auto_close() {
        return;
    }
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(panel) = desktop.panel_mut(SlotId::Tools as usize) else {
        return;
    };
    // From the end, so removing a tab does not shift the ones still to check.
    for i in (0..panel.tab_count()).rev() {
        if pty_exited(panel, i) {
            let closed = closed_tab_at(panel, i);
            panel.remove_tab(i);
            on_tab_removed(state, &closed);
        }
    }
}

/// Recompute disambiguated tab titles when the set of open files changes.
pub fn sync_tab_titles(ctx: &mut CommandContext, state: &mut AppState) {
    let sink = ctx.sink().clone();
    if !state.ui().tab_titles_dirty() {
        return;
    }
    state.ui_mut().set_tab_titles_dirty(false);

    let root = state.root_dir().clone();
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(sp) = desktop.split_panel_mut(SlotId::Center as usize) else {
        return;
    };
    let mut open_set: HashSet<PathBuf> = HashSet::new();
    for child_idx in 0..sp.child_count() {
        let Some(child) = sp.child_mut(child_idx) else {
            continue;
        };
        let Some(panel) = child.as_any_mut().and_then(|a| a.downcast_mut::<TabPanel>()) else {
            continue;
        };
        disambiguate_panel(panel, &root, &mut open_set);
    }
    sink.push_broadcast(CM_OPEN_FILES_CHANGED, Some(Box::new(open_set)));
}

/// Disambiguate tab titles within a single TabPanel.
pub(crate) fn disambiguate_panel(panel: &mut TabPanel, root: &std::path::Path, open_set: &mut HashSet<PathBuf>) {
    let rel_paths: Vec<String> = collect_rel_paths(panel, root, open_set);
    let unique: Vec<&str> = {
        let mut seen = HashSet::new();
        rel_paths
            .iter()
            .filter(|p| seen.insert(p.as_str()))
            .map(|p| p.as_str())
            .collect()
    };
    let labels = disambiguate(&unique, MAIN_SEPARATOR, Side::Right);
    let label_map: HashMap<&str, &str> = unique
        .iter()
        .zip(labels.iter())
        .map(|(&k, v)| (k, v.as_str()))
        .collect();
    for (i, rel) in rel_paths.iter().enumerate() {
        if let Some(&title) = label_map.get(rel.as_str()) {
            if !title.is_empty() {
                let label = if shows_query(panel, i) {
                    TabLabel::named("query", title)
                } else {
                    TabLabel::new(title)
                };
                panel.set_label(i, label);
            }
        }
    }
}

/// True when tab `i` is a CSV table showing a `:select` result.
fn shows_query(panel: &mut TabPanel, i: usize) -> bool {
    panel
        .view_at_mut(i)
        .and_then(|v| v.as_any_mut())
        .and_then(|a| a.downcast_mut::<CsvView>())
        .is_some_and(|csv| csv.in_query())
}

/// Collect relative paths for each tab, inserting absolute paths into open_set.
/// Tabs without a file (Welcome, Help, results) map to an empty string, so
/// index `i` in the result is always tab `i`.
fn collect_rel_paths(panel: &mut TabPanel, root: &std::path::Path, open_set: &mut HashSet<PathBuf>) -> Vec<String> {
    (0..panel.tab_count())
        .map(|i| {
            panel
                .view_at_mut(i)
                .and_then(view_file)
                .map(|p| {
                    open_set.insert(p.clone());
                    p.strip_prefix(root).unwrap_or(&p).to_string_lossy().to_string()
                })
                .unwrap_or_default()
        })
        .collect()
}

/// Sync root color badges on editor tabs (only when multi-root is active).
pub fn sync_root_badges(ctx: &mut CommandContext, state: &AppState) {
    use txv_core::cell::Style;

    if state.roots().len() <= 1 {
        return;
    }
    let Some(desktop) = downcast_desktop(ctx.desktop_mut()) else {
        return;
    };
    let Some(sp) = desktop.split_panel_mut(SlotId::Center as usize) else {
        return;
    };
    for child_idx in 0..sp.child_count() {
        let Some(child) = sp.child_mut(child_idx) else {
            continue;
        };
        let Some(panel) = child.as_any_mut().and_then(|a| a.downcast_mut::<TabPanel>()) else {
            continue;
        };
        for i in 0..panel.tab_count() {
            let color = panel
                .view_at_mut(i)
                .and_then(|v| v.as_any_mut())
                .and_then(|any| {
                    any.downcast_ref::<EditorView>()
                        .map(|ev| ev.path().to_path_buf())
                        .or_else(|| any.downcast_ref::<DiffView>().map(|dv| dv.path().clone()))
                })
                .map(|p| state.roots().root_for(&p).color());
            if let Some(c) = color {
                let style = Style::default().with_fg(c);
                panel.bar_mut().set_badge_styled(i, Some(" ●".to_string()), Some(style));
            }
        }
    }
}
